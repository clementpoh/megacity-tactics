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
        "left_brow", "right_brow", "cap", "cap_peak", "hood", "mask", "lenses",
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
            if suffix in {"knee", "shin"}:
                return f"shin_{side}"
            if suffix in {"hand", "glove", "bracer"}:
                return f"forearm_{side}"
            if suffix == "plate":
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


def main(source, destination, helmet_socket):
    recipe = Path(__file__).resolve().parents[1] / "art/bonedry/walk.bd"
    with tempfile.TemporaryDirectory() as directory:
        prepared = Path(directory) / "input.glb"
        rigged = Path(directory) / "output.glb"
        document, binary = read_glb(source)
        turn_model(document, 1)
        write_glb(prepared, document, binary)
        subprocess.run(
            [os.environ.get("BONEDRY", "bonedry"), "eval", "--strict", "--in", str(prepared),
             "--out", str(rigged), str(recipe)],
            check=True,
        )
        document, binary = read_glb(rigged)
        if [clip["name"] for clip in document.get("animations", ())] != ["idle", "walk"]:
            raise ValueError(f"{source} is missing the idle or walk clip")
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
    main(**vars(parser.parse_args()))
