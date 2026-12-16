#!/usr/bin/env python3
"""Rig a Sculta figure with BoneDry and restore its facing for Bevy."""

import argparse
import json
import math
import os
from pathlib import Path
import struct
import subprocess
import tempfile


# A small hip drop, in tile units, keeps the planted leg from locking straight.
WALK_HIP_DROP = 0.004


def read_glb(path):
    data = path.read_bytes()
    magic, version, _, length, kind = struct.unpack_from("<4sIII4s", data)
    if (magic, version, kind) != (b"glTF", 2, b"JSON"):
        raise ValueError(f"{path} is not a GLB 2.0 model")
    binary_at = 20 + length
    document = json.loads(data[20:binary_at])
    binary_length, binary_kind = struct.unpack_from("<I4s", data, binary_at)
    if binary_kind != b"BIN\0":
        raise ValueError(f"{path} has no GLB binary chunk")
    return document, data[binary_at + 8:binary_at + 8 + binary_length]


def write_glb(path, document, binary):
    json_data = json.dumps(document, separators=(",", ":")).encode()
    json_data += b" " * (-len(json_data) % 4)
    header = struct.pack(
        "<4sIII4s", b"glTF", 2, 28 + len(json_data) + len(binary), len(json_data), b"JSON"
    )
    path.write_bytes(header + json_data + struct.pack("<I4s", len(binary), b"BIN\0") + binary)


def turn_model(document, direction):
    # Sculta's figures face +Z in glTF. BoneDry's walk generator expects +X.
    scene = document["scenes"][document.get("scene", 0)]
    nodes = document["nodes"]
    roots = scene["nodes"]
    scene["nodes"] = [len(nodes)]
    q = math.sqrt(0.5)
    nodes.append({"name": "Facing", "rotation": [0, direction * q, 0, q], "children": roots})


def attachment(part):
    if part in {
        "head", "helmet", "helmet_chin", "visor", "visor_seal", "visor_reflection",
        "left_receiver", "right_receiver", "hair", "nose", "left_ear", "right_ear",
        "left_brow", "right_brow", "cap", "cap_peak", "hood", "mask", "lenses", "intake",
    }:
        return "head"
    if part in {
        "hip", "belt", "buckle", "left_pack", "right_pack", "left_waist_plate",
        "right_waist_plate", "satchel", "satchel_flap", "belt_kit",
    }:
        return "pelvis"
    for prefix, side in (("left_", "L"), ("right_", "R")):
        if part.startswith(prefix):
            suffix = part[len(prefix):]
            if suffix in {"shoe", "sole"}:
                return f"foot_{side}"
            if suffix in {"thigh_band", "thigh_kit"}:
                return f"thigh_{side}"
            if suffix in {"knee", "shin"}:
                return f"shin_{side}"
            if suffix in {"hand", "glove", "thumb", "bracer"}:
                return f"forearm_{side}"
            if suffix in {"plate", "status_plate"}:
                return f"upper_arm_{side}"
    return "chest"


def inverse_bind(document, binary, skin, bone):
    accessor = document["accessors"][skin["inverseBindMatrices"]]
    view = document["bufferViews"][accessor["bufferView"]]
    offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    offset += skin["joints"].index(bone) * view.get("byteStride", 64)
    return struct.unpack_from("<16f", binary, offset)


def attach_rigid_parts(document, binary):
    # Cloth deforms. Solid equipment follows one joint using the same inverse bind
    # transform as the exported skin, which also keeps it in place in the rest pose.
    flexible = {"left_leg", "right_leg", "left_sleeve", "right_sleeve", "jacket", "outer_coat", "neck"}
    nodes = document["nodes"]
    bones = {node["name"]: i for i, node in enumerate(nodes) if "mesh" not in node}
    parents = {child: i for i, node in enumerate(nodes) for child in node.get("children", ())}
    for i, node in enumerate(nodes):
        if "skin" not in node or node["name"] in flexible:
            continue
        bone = bones[attachment(node["name"])]
        skin = document["skins"][node.pop("skin")]
        node["matrix"] = inverse_bind(document, binary, skin, bone)
        for field in ("translation", "rotation", "scale"):
            node.pop(field, None)
        nodes[parents[i]]["children"].remove(i)
        nodes[bone].setdefault("children", []).append(i)
        for primitive in document["meshes"][node["mesh"]]["primitives"]:
            for field in ("JOINTS_0", "WEIGHTS_0"):
                primitive["attributes"].pop(field)
    used = sorted({node["skin"] for node in nodes if "skin" in node})
    skin_ids = {old: new for new, old in enumerate(used)}
    for node in nodes:
        if "skin" in node:
            node["skin"] = skin_ids[node["skin"]]
    document["skins"] = [document["skins"][index] for index in used]


def add_helmet_socket(document, binary):
    nodes = document["nodes"]
    skin = document["skins"][0]
    head = next(joint for joint in skin["joints"] if nodes[joint]["name"] == "head")
    # BoneDry's mesh inverse bind already maps Sculta's export space into the
    # head joint, including the facing transform applied before rigging.
    matrix = inverse_bind(document, binary, skin, head)
    nodes[head].setdefault("children", []).append(len(nodes))
    nodes.append({"name": "helmet_socket", "matrix": matrix})


def offset_along(point, direction, distance):
    return tuple(p + d * distance for p, d in zip(point, direction))


def normalized(vector):
    length = math.hypot(*vector)
    return tuple(v / length for v in vector)


def cross(a, b):
    x, y, z = a
    u, v, w = b
    return (y * w - z * v, z * u - x * w, x * v - y * u)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def aim_bone(rotation, previous, current):
    """Rotate with the joint's change of direction, preserving its axial twist."""
    previous, current = normalized(previous), normalized(current)
    axis = cross(previous, current)
    w = 1.0 + dot(previous, current)
    vector, scalar = rotation[:3], rotation[3]
    perpendicular = cross(axis, vector)
    rotated = tuple(w * a + scalar * b + c for a, b, c in zip(vector, axis, perpendicular))
    return normalized((*rotated, w * scalar - dot(axis, vector)))


def joint_tracks(document, binary, clip_name):
    clip = next(clip for clip in document["animations"] if clip["name"] == clip_name)
    nodes = document["nodes"]
    parents = {child: i for i, node in enumerate(nodes) for child in node.get("children", ())}
    # BoneDry bakes its joint tracks as siblings in one figure coordinate frame.
    if len({parents[channel["target"]["node"]] for channel in clip["channels"]}) != 1:
        raise ValueError(f"{clip_name} joints must share the same parent")

    tracks = {}
    for channel in clip["channels"]:
        target = channel["target"]
        if target["path"] not in {"translation", "rotation"}:
            continue
        sampler = clip["samplers"][channel["sampler"]]
        accessor = document["accessors"][sampler["output"]]
        dimension = 3 if target["path"] == "translation" else 4
        if (accessor["componentType"], accessor["type"], sampler.get("interpolation", "LINEAR")) != (
            5126, f"VEC{dimension}", "LINEAR"
        ):
            raise ValueError(f"{clip_name} joint tracks must use linear float vectors")
        view = document["bufferViews"][accessor["bufferView"]]
        base = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        vector = struct.Struct(f"<{dimension}f")
        stride = view.get("byteStride", vector.size)
        offsets = range(base, base + accessor["count"] * stride, stride)
        name = nodes[target["node"]]["name"]
        values = [vector.unpack_from(binary, i) for i in offsets]
        tracks[name, target["path"]] = vector, offsets, values
    return tracks


def write_tracks(binary, tracks):
    for vector, offsets, values in tracks.values():
        for index, value in zip(offsets, values, strict=True):
            vector.pack_into(binary, index, *value)


def solve_joint(origin, endpoint, upper_length, lower_length, pole):
    reach = offset_along(endpoint, origin, -1.0)
    distance = math.hypot(*reach)
    direction = normalized(reach)
    bend = normalized(offset_along(pole, direction, -dot(pole, direction)))
    along = (upper_length**2 + distance**2 - lower_length**2) / (2.0 * distance)
    height = math.sqrt(max(0.0, upper_length**2 - along**2))
    return offset_along(offset_along(origin, direction, along), bend, height)


def flex_walk_knees(document, binary):
    """Lower the moving body slightly and re-solve the legs with fixed ankles."""
    tracks = joint_tracks(document, binary, "walk")

    for side in ("L", "R"):
        thigh, shin, foot = (f"{name}_{side}" for name in ("thigh", "shin", "foot"))
        hips, knees, ankles = (tracks[name, "translation"][2] for name in (thigh, shin, foot))
        thigh_rotations, shin_rotations = (tracks[name, "rotation"][2] for name in (thigh, shin))
        for i, (hip, knee, ankle) in enumerate(zip(hips, knees, ankles, strict=True)):
            upper = offset_along(knee, hip, -1.0)
            lower = offset_along(ankle, knee, -1.0)
            upper_length, lower_length = math.hypot(*upper), math.hypot(*lower)
            hip = (hip[0], hip[1] - WALK_HIP_DROP, hip[2])
            # +X is forward in BoneDry's baked figure. Bend the knee in that plane.
            knee = solve_joint(hip, ankle, upper_length, lower_length, (1.0, 0.0, 0.0))
            knees[i] = knee
            thigh_rotations[i] = aim_bone(thigh_rotations[i], upper, offset_along(knee, hip, -1.0))
            shin_rotations[i] = aim_bone(shin_rotations[i], lower, offset_along(ankle, knee, -1.0))

    for (name, channel), (_, _, values) in tracks.items():
        if channel == "translation" and not name.startswith(("shin_", "foot_")):
            values[:] = [(x, y - WALK_HIP_DROP, z) for x, y, z in values]
    write_tracks(binary, tracks)


def aim_melee_strike(document, binary):
    """Keep BoneDry's torso motion and give the fist a forward path at contact."""
    tracks = joint_tracks(document, binary, "attack")
    upper = "upper_arm_R"
    lower = "forearm_R"
    bones = {node["name"]: node for node in document["nodes"] if "mesh" not in node}
    rest_shoulder = bones[upper]["translation"]
    rest_elbow = bones[lower]["translation"]
    # The forearm's tail in walk.bd, expressed in glTF's Y-up figure space.
    rest_wrist = (0.042, -0.080, -0.104)
    rest_upper = offset_along(rest_elbow, rest_shoulder, -1.0)
    rest_lower = offset_along(rest_wrist, rest_elbow, -1.0)
    upper_length, lower_length = math.hypot(*rest_upper), math.hypot(*rest_lower)
    rest = offset_along(rest_wrist, rest_shoulder, -1.0)
    windup = (-0.11, -0.13, -0.15)
    extend = (0.30, -0.05, 0.01)
    recovery = (0.27, -0.07, 0.065)
    keys = [(0.0, rest), (0.27, windup), (0.46, extend), (0.55, recovery), (1.0, rest)]
    shoulders = tracks[upper, "translation"][2]
    elbows = tracks[lower, "translation"][2]
    upper_rotations, lower_rotations = (tracks[bone, "rotation"][2] for bone in (upper, lower))
    for i, shoulder in enumerate(shoulders):
        phase = i / (len(shoulders) - 1)
        for (start, a), (end, b) in zip(keys, keys[1:]):
            if phase <= end:
                t = (phase - start) / (end - start)
                reach = offset_along(a, offset_along(b, a, -1.0), t * t * (3.0 - 2.0 * t))
                break
        wrist = offset_along(shoulder, reach, 1.0)
        elbow = solve_joint(shoulder, wrist, upper_length, lower_length, (0.0, -1.0, -0.5))
        elbows[i] = elbow
        upper_rotations[i] = aim_bone(bones[upper]["rotation"], rest_upper, offset_along(elbow, shoulder, -1.0))
        lower_rotations[i] = aim_bone(bones[lower]["rotation"], rest_lower, offset_along(wrist, elbow, -1.0))
    write_tracks(binary, tracks)


def ranged_grip(phase):
    # Forward, height, lateral offset and pitch in the baked figure frame.
    # The flash in the Bevy preview starts at the trigger key (44%).
    keys = (
        (0.00, (0.108, 0.106, -0.061, -21.0)),
        (0.32, (0.141, 0.153, -0.060, 2.0)),
        (0.44, (0.146, 0.151, -0.059, 0.0)),
        (0.49, (0.120, 0.169, -0.059, 9.0)),
        (0.66, (0.146, 0.151, -0.059, 0.0)),
        (1.00, (0.108, 0.106, -0.061, -21.0)),
    )
    for (start, first), (end, last) in zip(keys, keys[1:]):
        if phase <= end:
            t = (phase - start) / (end - start)
            w = t * t * (3.0 - 2.0 * t)
            return offset_along(first, offset_along(last, first, -1.0), w)
    raise ValueError("ranged phase must be between zero and one")


def append_animation_track(document, binary, clip, node, path, values):
    component_count = len(values[0])
    offset = len(binary)
    vector = struct.Struct(f"<{component_count}f")
    binary.extend(b"".join(vector.pack(*value) for value in values))
    document["buffers"][0]["byteLength"] = len(binary)
    view = len(document["bufferViews"])
    document["bufferViews"].append({"buffer": 0, "byteOffset": offset, "byteLength": len(binary) - offset})
    output = len(document["accessors"])
    document["accessors"].append({
        "bufferView": view, "componentType": 5126,
        "type": f"VEC{component_count}", "count": len(values),
    })
    sampler = len(clip["samplers"])
    clip["samplers"].append({"input": clip["samplers"][0]["input"], "output": output})
    clip["channels"].append({"sampler": sampler, "target": {"node": node, "path": path}})


def pose_ranged(document, binary):
    """Keep both gloves on points of the same prop as it raises and recoils."""
    tracks = joint_tracks(document, binary, "ranged")
    nodes = document["nodes"]
    bones = {node["name"]: node for node in nodes if "mesh" not in node}
    frames = len(tracks["chest", "translation"][2])
    poses = [ranged_grip(i / (frames - 1)) for i in range(frames)]
    grips = [pose[:3] for pose in poses]
    angles = [math.radians(pose[3]) for pose in poses]
    supports = [
        # The support grip is forward of, below and to the left of the firing glove.
        (x + 0.111 * math.cos(p) + 0.01 * math.sin(p),
         y + 0.111 * math.sin(p) - 0.01 * math.cos(p), z + 0.024)
        for (x, y, z), p in zip(grips, angles, strict=True)
    ]
    for side, hands, lateral in (("R", grips, -1.0), ("L", supports, 1.0)):
        upper, lower = f"upper_arm_{side}", f"forearm_{side}"
        rest_shoulder = bones[upper]["translation"]
        rest_elbow = bones[lower]["translation"]
        # Centre of the authored glove, in BoneDry's +X-forward, Y-up figure frame.
        rest_hand = (0.038, -0.085, lateral * 0.153)
        rest_upper = offset_along(rest_elbow, rest_shoulder, -1.0)
        rest_lower = offset_along(rest_hand, rest_elbow, -1.0)
        upper_length, lower_length = math.hypot(*rest_upper), math.hypot(*rest_lower)
        shoulders = tracks[upper, "translation"][2]
        elbows = tracks[lower, "translation"][2]
        upper_rotations, lower_rotations = (tracks[bone, "rotation"][2] for bone in (upper, lower))
        for i, (shoulder, hand) in enumerate(zip(shoulders, hands, strict=True)):
            distance = math.dist(shoulder, hand)
            if not abs(upper_length - lower_length) < distance < upper_length + lower_length:
                raise ValueError(f"ranged grip is out of {side} arm reach at frame {i}")
            elbow = solve_joint(shoulder, hand, upper_length, lower_length, (0.0, -1.0, lateral * 0.55))
            elbows[i] = elbow
            upper_rotations[i] = aim_bone(bones[upper]["rotation"], rest_upper, offset_along(elbow, shoulder, -1.0))
            lower_rotations[i] = aim_bone(bones[lower]["rotation"], rest_lower, offset_along(hand, elbow, -1.0))
    write_tracks(binary, tracks)

    # The weapon is authored +Z-forward in glTF. Turn it into the frame's +X
    # before applying the pitch about Z. The socket is a sibling of the bones.
    socket = len(nodes)
    rotations = []
    q = math.sqrt(0.5)
    for pitch in angles:
        tilt, level = q * math.sin(pitch / 2), q * math.cos(pitch / 2)
        rotations.append((-tilt, level, tilt, level))
    clip = next(clip for clip in document["animations"] if clip["name"] == "ranged")
    joint = clip["channels"][0]["target"]["node"]
    parent = next(node for node in nodes if joint in node.get("children", ()))
    parent["children"].append(socket)
    nodes.append({"name": "carbine_socket", "translation": grips[0], "rotation": rotations[0]})
    append_animation_track(document, binary, clip, socket, "translation", grips)
    append_animation_track(document, binary, clip, socket, "rotation", rotations)


def main(source, destination, helmet_socket, combat, ranged):
    recipes = Path(__file__).resolve().parents[1] / "art/bonedry"
    clips = ["idle", "walk"]
    recipe = (recipes / "walk.bd").read_text()
    if combat:
        recipe += (recipes / "combat.bd").read_text()
        clips.extend(("attack", "hit"))
    if ranged:
        recipe += (recipes / "ranged.bd").read_text()
        clips.append("ranged")
    recipe += f"\npack = pack_clips([{', '.join(clips)}])\n"
    with tempfile.TemporaryDirectory() as directory:
        prepared = Path(directory) / "input.glb"
        rigged = Path(directory) / "output.glb"
        script = Path(directory) / "figure.bd"
        script.write_text(recipe)
        document, binary = read_glb(source)
        turn_model(document, 1)
        write_glb(prepared, document, binary)
        subprocess.run(
            [os.environ.get("BONEDRY", "bonedry"), "eval", "--strict", "--in", str(prepared),
             "--out", str(rigged), str(script)],
            check=True,
        )
        document, binary = read_glb(rigged)
        if [clip["name"] for clip in document.get("animations", ())] != clips:
            raise ValueError(f"{source} did not export the expected clips: {', '.join(clips)}")
        binary = bytearray(binary)
        flex_walk_knees(document, binary)
        if combat:
            aim_melee_strike(document, binary)
        if ranged:
            pose_ranged(document, binary)
        attach_rigid_parts(document, binary)
        if helmet_socket:
            add_helmet_socket(document, binary)
        turn_model(document, -1)
        write_glb(destination, document, binary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--helmet-socket", action="store_true")
    parser.add_argument("--combat", action="store_true")
    parser.add_argument("--ranged", action="store_true")
    main(**vars(parser.parse_args()))
