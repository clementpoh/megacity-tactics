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
        "left_brow", "right_brow", "left_eye", "right_eye", "mouth", "left_temple", "right_temple",
        "cap", "cap_peak", "hood", "mask", "lenses", "intake", "left_filter", "right_filter",
    }:
        return "head"
    if part in {
        "hip", "belt", "buckle", "left_pack", "right_pack",
        "satchel", "satchel_flap", "satchel_clasp", "hem", "belt_kit",
    }:
        return "pelvis"
    for prefix, side in (("left_", "L"), ("right_", "R")):
        if part.startswith(prefix):
            suffix = part[len(prefix):]
            if suffix in {"shoe", "sole"}:
                return f"foot_{side}"
            if suffix in {"thigh_band", "thigh_kit"}:
                return f"thigh_{side}"
            if suffix in {"knee", "shin", "knee_seal", "shin_seal"}:
                return f"shin_{side}"
            if suffix in {"hand", "glove", "thumb", "bracer", "wrist", "knuckle"}:
                return f"forearm_{side}"
            if suffix in {"plate", "status_plate", "shoulder_seal", "armband"}:
                return f"upper_arm_{side}"
    return "chest"


def inverse_bind(document, binary, skin, bone):
    accessor = document["accessors"][skin["inverseBindMatrices"]]
    view = document["bufferViews"][accessor["bufferView"]]
    offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    offset += skin["joints"].index(bone) * view.get("byteStride", 64)
    return struct.unpack_from("<16f", binary, offset)


def smoothstep(t):
    t = min(1., max(0., t))
    return t * t * (3. - 2. * t)


def fit_cloth(document, binary, node):
    """Blend across the seams of this garment only, even when limbs touch."""
    skin = document["skins"][node["skin"]]
    joints = {document["nodes"][joint]["name"]: i for i, joint in enumerate(skin["joints"])}
    part = node["name"]
    side = "L" if part.startswith("left_") else "R"
    # Each band gives its lower and upper joint, centre and half-width in
    # Sculta's rest pose. BoneDry exports these vertices in glTF's Y-up space.
    if part.endswith("_leg"):
        bands = [(f"shin_{side}", f"thigh_{side}", -0.200, 0.045),
                 (f"thigh_{side}", "pelvis", -0.012, 0.034)]
    elif part.endswith("_sleeve"):
        bands = [(f"forearm_{side}", f"upper_arm_{side}", 0.063, 0.039),
                 (f"upper_arm_{side}", "chest", 0.231, 0.023)]
    elif part == "neck":
        bands = [("chest", "head", 0.267, 0.020)]
    else:
        bands = [("pelvis", "spine", 0.081, 0.050), ("spine", "chest", 0.161, 0.029)]

    for primitive in document["meshes"][node["mesh"]]["primitives"]:
        attributes = primitive["attributes"]

        def stream(key, component, fmt):
            accessor = document["accessors"][attributes[key]]
            if (accessor["componentType"], accessor["type"]) != (component, "VEC" + fmt[0]):
                raise ValueError(f"Unexpected {key} format on {part}")
            view = document["bufferViews"][accessor["bufferView"]]
            start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
            stride = view.get("byteStride", struct.calcsize("<" + fmt))
            return range(start, start + stride * accessor["count"], stride)

        for pos, ids, weights in zip(stream("POSITION", 5126, "3f"),
                                     stream("JOINTS_0", 5123, "4H"),
                                     stream("WEIGHTS_0", 5126, "4f"), strict=True):
            height = struct.unpack_from("<f", binary, pos + 4)[0]
            for lower, upper, centre, width in bands:
                if height <= centre + width:
                    break
            blend = smoothstep(0.5 + (height - centre) / (2 * width))
            struct.pack_into("<4H", binary, ids, joints[lower], joints[upper], 0, 0)
            struct.pack_into("<4f", binary, weights, 1 - blend, blend, 0, 0)


def attach_rigid_parts(document, binary):
    # Cloth deforms. Solid equipment follows one joint using the same inverse bind
    # transform as the exported skin, which also keeps it in place in the rest pose.
    flexible = {"left_leg", "right_leg", "left_sleeve", "right_sleeve", "jacket", "outer_coat", "neck"}
    nodes = document["nodes"]
    bones = {node["name"]: i for i, node in enumerate(nodes) if "mesh" not in node}
    parents = {child: i for i, node in enumerate(nodes) for child in node.get("children", ())}
    for i, node in enumerate(nodes):
        if "skin" not in node:
            continue
        if node["name"] in flexible:
            fit_cloth(document, binary, node)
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


def breathe(document, binary, clip, alert):
    """Two breaths and a quick look to one side. Legs stay planted throughout."""
    tracks = joint_tracks(document, binary, clip)
    rotations = tracks["head", "rotation"][2]
    for i, rest in enumerate(rotations):
        t = i / (len(rotations) - 1)
        # A quicker intake, slower release, and a pause between breaths.
        cycle = (2 * t) % 1.
        lift = smoothstep(cycle / 0.35) * smoothstep((0.93 - cycle) / 0.58)
        glance = smoothstep((t - 0.28) / 0.09) * smoothstep((0.68 - t) / 0.18)
        yaw = glance * (0.29 if alert else -0.21)
        rotations[i] = aim_bone(rest, (1., 0., 0.), (math.cos(yaw), -0.035 * lift, math.sin(yaw)))
        # The baked joints are siblings, so propagate the ribcage movement
        # to the arms and neck before solving any hand targets.
        for name in ("spine", "chest", "head", "upper_arm_L", "upper_arm_R", "forearm_L", "forearm_R"):
            positions = tracks[name, "translation"][2]
            amplitude = lift * (0.4 if name == "spine" else 1.)
            positions[i] = offset_along(positions[i], (0.003, 0.005, 0.0), amplitude)
    write_tracks(binary, tracks)


def flex_walk_knees(document, binary, clip="walk"):
    """Lower the moving body slightly and re-solve the legs with fixed ankles."""
    tracks = joint_tracks(document, binary, clip)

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


def aim_melee_strike(document, binary, clip="attack"):
    """Keep BoneDry's torso motion and give the fist a forward path at contact."""
    tracks = joint_tracks(document, binary, clip)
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


def pose_arms(binary, bones, tracks, targets, clip, hand_forward=0.038, hand_width=0.153):
    for side, hands in targets.items():
        lateral = -1.0 if side == "R" else 1.0
        upper, lower = f"upper_arm_{side}", f"forearm_{side}"
        rest_shoulder = bones[upper]["translation"]
        rest_elbow = bones[lower]["translation"]
        # Centre of the authored glove, in BoneDry's +X-forward, Y-up figure frame.
        rest_hand = (hand_forward, -0.085, lateral * hand_width)
        rest_upper = offset_along(rest_elbow, rest_shoulder, -1.0)
        rest_lower = offset_along(rest_hand, rest_elbow, -1.0)
        upper_length, lower_length = math.hypot(*rest_upper), math.hypot(*rest_lower)
        shoulders = tracks[upper, "translation"][2]
        elbows = tracks[lower, "translation"][2]
        upper_rotations, lower_rotations = (tracks[bone, "rotation"][2] for bone in (upper, lower))
        for i, (shoulder, hand) in enumerate(zip(shoulders, hands, strict=True)):
            distance = math.dist(shoulder, hand)
            if not abs(upper_length - lower_length) < distance < upper_length + lower_length:
                raise ValueError(f"{clip}: prop grip is out of {side} arm reach at frame {i} ({distance:.3f} vs {upper_length + lower_length:.3f})")
            elbow = solve_joint(shoulder, hand, upper_length, lower_length, (0.0, -1.0, lateral * 0.55))
            elbows[i] = elbow
            upper_rotations[i] = aim_bone(bones[upper]["rotation"], rest_upper, offset_along(elbow, shoulder, -1.0))
            lower_rotations[i] = aim_bone(bones[lower]["rotation"], rest_lower, offset_along(hand, elbow, -1.0))
    write_tracks(binary, tracks)

def pose_socket(document, joint, name, **transform):
    nodes = document["nodes"]
    socket = len(nodes)
    parent = next(node for node in nodes if joint in node.get("children", ()))
    parent["children"].append(socket)
    nodes.append({"name": name, **transform})
    return socket


CARRY_CLIPS = ("carry_idle", "carry_walk", "carry_attack", "carry_hit")


def pose_carbine(document, binary):
    """Keep the support glove on the weapon through carry, fire, and melee."""
    bones = {node["name"]: node for node in document["nodes"] if "mesh" not in node}
    socket = None
    for clip in document["animations"]:
        name = clip["name"]
        if name != "ranged" and name not in CARRY_CLIPS:
            continue
        tracks = joint_tracks(document, binary, name)
        anchor = "upper_arm_L" if name == "carry_attack" else "chest"
        rest_anchor = bones[anchor]["translation"]
        anchors = tracks[anchor, "translation"][2]
        poses = [
            ranged_grip(i / (len(anchors) - 1) if name == "ranged" else 0.)
            for i in range(len(anchors))
        ]
        grips = [
            offset_along(pose[:3], offset_along(position, rest_anchor, -1.), 1.)
            for pose, position in zip(poses, anchors, strict=True)
        ]
        angles = [math.radians(pose[3]) for pose in poses]
        supports = [
            (x + 0.111 * math.cos(p) + 0.01 * math.sin(p),
             y + 0.111 * math.sin(p) - 0.01 * math.cos(p), z + 0.024)
            for (x, y, z), p in zip(grips, angles, strict=True)
        ]
        hands = {"L": supports}
        if name != "carry_attack":
            hands["R"] = grips
        pose_arms(binary, bones, tracks, hands, name)

        # Turn the weapon from +Z to +X before pitching it about Z.
        q = math.sqrt(0.5)
        rotations = [
            (-q * math.sin(p / 2), q * math.cos(p / 2),
             q * math.sin(p / 2), q * math.cos(p / 2))
            for p in angles
        ]
        if socket is None:
            socket = pose_socket(
                document, clip["channels"][0]["target"]["node"], "carbine_socket",
                translation=grips[0], rotation=rotations[0],
            )
        append_animation_track(document, binary, clip, socket, "translation", grips)
        append_animation_track(document, binary, clip, socket, "rotation", rotations)


def pose_press_camera(document, binary):
    nodes = document["nodes"]
    bones = {node["name"]: node for node in nodes if "mesh" not in node}
    rest = (0.073, 0.144, 0.042)
    raised = (0.089, 0.325, 0.012)
    witness = next(clip for clip in document["animations"] if clip["name"] == "witness")
    socket = pose_socket(document, witness["channels"][0]["target"]["node"], "camera_socket",
                         translation=rest)
    parents = {child: node for node in nodes for child in node.get("children", ())}
    for index, node in enumerate(nodes):
        if node["name"] in {"camera", "hood", "lens", "viewfinder", "camera_strap"}:
            parents[index]["children"].remove(index)
            nodes[socket].setdefault("children", []).append(index)
            # Restore the source model's orientation in the baked frame and move
            # its geometry into the socket's local space.
            node["matrix"] = [0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0,
                              *(-value for value in rest), 1]

    for clip in document["animations"]:
        tracks = joint_tracks(document, binary, clip["name"])
        chests = tracks["chest", "translation"][2]
        if clip is witness:
            blend = [min(1.0, i / (0.8 * (len(chests) - 1))) for i in range(len(chests))]
            # Clear the chin on a short arc before drawing the camera to the eye.
            positions = [
                offset_along(offset_along(rest, offset_along(raised, rest, -1.), smoothstep(t)),
                             (0.051, 0., 0.), math.sin(math.pi * t)**2)
                for t in blend
            ]
            # Reach for the sides of the camera as it comes up to the eye.
            pose_arms(binary, bones, tracks, {
                "R": [(x - 0.006, y - 0.020, z - 0.046) for x, y, z in positions],
                "L": [(x + 0.021, y - 0.024, z + 0.042) for x, y, z in positions],
            }, "witness", hand_forward=0.037, hand_width=0.103)
        else:
            positions = [
                offset_along(rest, offset_along(chest, bones["chest"]["translation"], -1.), 1.)
                for chest in chests
            ]
        append_animation_track(document, binary, clip, socket, "translation", positions)


def pose_witness(document, binary):
    bones = {node["name"]: node for node in document["nodes"] if "mesh" not in node}
    tracks = joint_tracks(document, binary, "witness")
    hands = {}
    for side, lateral in (("L", 1.), ("R", -1.)):
        shoulder = f"upper_arm_{side}"
        relative_rest = offset_along((0.037, -0.085, lateral * 0.103),
                                     bones[shoulder]["translation"], -1.)
        raised = (0.19, -0.025 if side == "R" else -0.065, lateral * 0.10)
        shoulders = tracks[shoulder, "translation"][2]
        positions = []
        for i, position in enumerate(shoulders):
            phase = i / (len(shoulders) - 1)
            flinch = math.sin(math.pi * phase**0.65) ** 1.5
            reach = offset_along(relative_rest, offset_along(raised, relative_rest, -1.), flinch)
            positions.append(offset_along(position, reach, 1.))
        hands[side] = positions
    pose_arms(binary, bones, tracks, hands, "witness", hand_forward=0.037, hand_width=0.103)


def pose_falls(document, binary, armed):
    bones = {node["name"]: node for node in document["nodes"] if "mesh" not in node}
    for name, hip_drop, feet, hands in (
        ("brace_pose", 0.071, ((0.055, 0.030, 0.035), (-0.086, 0.035, -0.017)),
         {"L": (0.098, 0.054, 0.109), "R": (0.219, 0.055, -0.127)}),
        ("defeat_pose", 0.045, ((0.016, 0.006, 0.062), (0.030, 0.027, -0.042)),
         {"L": (0.042, -0.026, 0.268), "R": (0.052, -0.013, -0.278)}),
    ):
        tracks = joint_tracks(document, binary, name)
        frames = len(tracks["chest", "translation"][2])
        for (bone, channel), (_, _, values) in tracks.items():
            if channel == "translation" and not bone.startswith(("shin_", "foot_")):
                values[:] = [(x, y - hip_drop, z) for x, y, z in values]
        for side, offset in zip(("L", "R"), feet, strict=True):
            thigh, shin, foot = (f"{part}_{side}" for part in ("thigh", "shin", "foot"))
            rest_hip, rest_knee, rest_foot = (bones[part]["translation"] for part in (thigh, shin, foot))
            upper = offset_along(rest_knee, rest_hip, -1.)
            lower = offset_along(rest_foot, rest_knee, -1.)
            hip = tracks[thigh, "translation"][2][0]
            ankle = offset_along(rest_foot, offset, 1.)
            knee = solve_joint(hip, ankle, math.hypot(*upper), math.hypot(*lower), (1., 0., 0.))
            tracks[shin, "translation"][2][:] = [knee] * frames
            tracks[foot, "translation"][2][:] = [ankle] * frames
            tracks[thigh, "rotation"][2][:] = [
                aim_bone(bones[thigh]["rotation"], upper, offset_along(knee, hip, -1.))
            ] * frames
            tracks[shin, "rotation"][2][:] = [
                aim_bone(bones[shin]["rotation"], lower, offset_along(ankle, knee, -1.))
            ] * frames

        if armed:
            # The left hand keeps hold of the foregrip. The right arm is free to brace.
            socket = next(i for i, node in enumerate(document["nodes"]) if node["name"] == "carbine_socket")
            clip = next(clip for clip in document["animations"] if clip["name"] == name)
            hand = hands["L"]
            pitch = math.radians(-48.)
            grip = (hand[0] - 0.111 * math.cos(pitch) - 0.01 * math.sin(pitch),
                    hand[1] - 0.111 * math.sin(pitch) + 0.01 * math.cos(pitch), hand[2] - 0.024)
            tilt, level = math.sin(pitch / 2) / math.sqrt(2), math.cos(pitch / 2) / math.sqrt(2)
            append_animation_track(document, binary, clip, socket, "translation", [grip] * frames)
            append_animation_track(document, binary, clip, socket, "rotation", [(-tilt, level, tilt, level)] * frames)
        pose_arms(binary, bones, tracks, {side: [hand] * frames for side, hand in hands.items()},
                  name, hand_width=0.153 if armed else 0.103)


def main(source, destination, helmet_socket, combat, ranged, civilian, press):
    recipes = Path(__file__).resolve().parents[1] / "art/bonedry"
    clips = ["idle", "walk"]
    recipe = (recipes / "walk.bd").read_text()
    if combat:
        recipe += (recipes / "combat.bd").read_text()
        clips.extend(("attack", "hit"))
    if ranged:
        recipe += (recipes / "ranged.bd").read_text()
        clips.extend(("ranged", *CARRY_CLIPS))
    if combat:
        clips.extend(("brace_pose", "defeat_pose"))
    if civilian:
        recipe += (recipes / "civilian.bd").read_text()
        clips.extend(("hurry", "witness"))
    if press:
        recipe += (recipes / "press.bd").read_text()
        clips.append("witness")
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
        breathe(document, binary, "idle", combat)
        flex_walk_knees(document, binary)
        if combat:
            aim_melee_strike(document, binary)
        if ranged:
            breathe(document, binary, "carry_idle", combat)
            flex_walk_knees(document, binary, "carry_walk")
            aim_melee_strike(document, binary, "carry_attack")
            pose_carbine(document, binary)
        if combat:
            pose_falls(document, binary, ranged)
        if civilian:
            flex_walk_knees(document, binary, "hurry")
            pose_witness(document, binary)
        attach_rigid_parts(document, binary)
        if press:
            pose_press_camera(document, binary)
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
    parser.add_argument("--civilian", action="store_true")
    parser.add_argument("--press", action="store_true")
    main(**vars(parser.parse_args()))
