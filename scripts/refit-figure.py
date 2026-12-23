#!/usr/bin/env python3
"""Swap resculpted parts into a rigged figure without running BoneDry.

The skeleton and clips stay exactly as shipped. Heads, hair and other solid parts
only follow one joint, so a new Sculta export of the same figure can replace
them. A garment can change shape on the same skeleton: its weights are blended
again as in the full build. New garments, joints and poses need BoneDry.
"""

import argparse
import importlib.util
from pathlib import Path
import struct

from model_glb import read_glb, write_glb

_spec = importlib.util.spec_from_file_location(
    "rig_figure", Path(__file__).with_name("rig-figure.py"))
rig_figure = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rig_figure)

FORMATS = {5121: "B", 5123: "H", 5125: "I", 5126: "f"}
IDENTITY = (1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.)
WIDTHS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


class Source:
    """A GLB whose accessors can be copied out one at a time."""

    def __init__(self, path):
        self.doc, self.binary = read_glb(path)

    def data(self, index):
        accessor = self.doc["accessors"][index]
        view = self.doc["bufferViews"][accessor["bufferView"]]
        size = struct.calcsize(self.format(accessor))
        stride = view.get("byteStride", size)
        start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        return b"".join(self.binary[start + i*stride:start + i*stride + size]
                        for i in range(accessor["count"]))

    @staticmethod
    def format(accessor):
        return f"<{WIDTHS[accessor['type']]}{FORMATS[accessor['componentType']]}"

    def values(self, index):
        # BoneDry widens indices and drops negative zeros. Compare numbers.
        return list(struct.iter_unpack(self.format(self.doc["accessors"][index]), self.data(index)))

    def parts(self):
        return {n["name"]: n["mesh"] for n in self.doc["nodes"] if "mesh" in n}

    def shape(self, mesh):
        return [(self.values(p["attributes"]["POSITION"]), self.values(p["indices"]))
                for p in self.doc["meshes"][mesh]["primitives"]]


class Writer:
    """Collect only the streams still in use, dropping old maps and meshes."""

    def __init__(self):
        self.accessors, self.views, self.binary, self.copied = [], [], bytearray(), {}

    def copy(self, source, index):
        key = (id(source), index)
        if key not in self.copied:
            data = source.data(index)
            accessor = {k: v for k, v in source.doc["accessors"][index].items() if k != "byteOffset"}
            accessor["bufferView"] = len(self.views)
            self.views.append({"buffer": 0, "byteOffset": len(self.binary), "byteLength": len(data)})
            self.binary.extend(data + b"\0" * (-len(data) % 4))
            self.copied[key] = len(self.accessors)
            self.accessors.append(accessor)
        return self.copied[key]

    def blank(self, component, count):
        """Reserve one VEC4 per vertex, for the joint blend to fill in."""
        size = struct.calcsize(FORMATS[component]) * 4 * count
        self.accessors.append({"bufferView": len(self.views), "componentType": component,
                               "count": count, "type": "VEC4"})
        self.views.append({"buffer": 0, "byteOffset": len(self.binary), "byteLength": size})
        self.binary.extend(bytes(size))
        return len(self.accessors) - 1


def plain(material):
    """Undo the texture bake. Its paint is taken from the new export."""
    pbr = {k: v for k, v in material.get("pbrMetallicRoughness", {}).items()
           if not k.endswith("Texture")}
    return {**material, "pbrMetallicRoughness": pbr}


def placement(node):
    """Sculta shares one mesh between mirrored parts and places the copy."""
    x, y, z, w = node.get("rotation", (0., 0., 0., 1.))
    if "scale" in node or "matrix" in node:
        raise ValueError(f"Unexpected scale on {node['name']}")
    return (1 - 2*(y*y + z*z), 2*(x*y + z*w), 2*(x*z - y*w), 0.,
            2*(x*y - z*w), 1 - 2*(x*x + z*z), 2*(y*z + x*w), 0.,
            2*(x*z + y*w), 2*(y*z - x*w), 1 - 2*(x*x + y*y), 0.,
            *node.get("translation", (0., 0., 0.)), 1.)


def multiply(a, b):
    # glTF matrices are stored by column.
    return [sum(a[4*k + row]*b[4*column + k] for k in range(4))
            for column in range(4) for row in range(4)]


def close(a, b):
    return all(abs(x - y) < 1e-5 for x, y in zip(a, b, strict=True))


def refit(rigged, scene):
    doc, nodes = rigged.doc, rigged.doc["nodes"]
    old, new = rigged.parts(), scene.parts()
    bones = {n["name"]: i for i, n in enumerate(nodes) if "mesh" not in n}
    parents = {child: i for i, n in enumerate(nodes) for child in n.get("children", ())}
    skinned = {n["name"] for n in nodes if "skin" in n}
    # Every part on a joint starts from that joint's inverse bind matrix.
    binds = {}
    for skin in doc["skins"]:
        for joint in skin["joints"]:
            bind = rig_figure.inverse_bind(doc, rigged.binary, skin, joint)
            if not close(binds.setdefault(doc["nodes"][joint]["name"], bind), bind):
                raise ValueError(f"Skins disagree on the bind pose of {doc['nodes'][joint]['name']}")
    places = {n["name"]: placement(n) for n in scene.doc["nodes"] if "mesh" in n}
    matrices = {name: multiply(binds[rig_figure.attachment(name)], place)
                for name, place in places.items() if name not in skinned}
    # Props posed on a socket (such as the press camera) have their own frame.
    posed = {n["name"] for i, n in enumerate(nodes) if "mesh" in n and "skin" not in n
             and parents[i] != bones[rig_figure.attachment(n["name"])]}
    rests = {n["name"]: n["matrix"] for n in nodes if "mesh" in n and n["name"] not in skinned | posed}
    changed = {name for name in new
               if name not in old or scene.shape(new[name]) != rigged.shape(old[name])
               or name in rests and not close(rests[name], matrices[name])}
    # glTF ignores a skinned node's own transform, so the export must not have one.
    reshaped = {name for name in skinned & changed & new.keys() if close(places[name], IDENTITY)}
    if blocked := (skinned | posed) & (changed | (old.keys() - new.keys())) - reshaped:
        raise ValueError(f"Skinned or posed parts changed, rebuild with BoneDry: {sorted(blocked)}")

    writer, meshes, materials = Writer(), [], []
    for name, index in new.items():
        source, mesh = (scene, index) if name in changed else (rigged, old[name])
        primitives = []
        for part, painted in zip(source.doc["meshes"][mesh]["primitives"],
                                 scene.doc["meshes"][index]["primitives"], strict=True):
            streams = {k: writer.copy(source, v) for k, v in part["attributes"].items()
                       if not k.startswith("TEXCOORD")}
            if name in reshaped:
                count = source.doc["accessors"][part["attributes"]["POSITION"]]["count"]
                streams.update(JOINTS_0=writer.blank(5123, count), WEIGHTS_0=writer.blank(5126, count))
            primitives.append({"attributes": streams, "indices": writer.copy(source, part["indices"]),
                               "material": len(materials)})
            # Each part keeps its own material, as BoneDry exports them.
            materials.append(plain(scene.doc["materials"][painted["material"]]))
        meshes.append({"name": name, "primitives": primitives})

    slots = {name: i for i, name in enumerate(new)}
    dropped = {i for i, n in enumerate(nodes) if "mesh" in n and n["name"] not in slots}
    for i, node in enumerate(nodes):
        if "mesh" in node and i not in dropped:
            node["mesh"] = slots[node["name"]]
            if node["name"] in changed - skinned:
                node["matrix"] = matrices[node["name"]]
    for i in dropped:
        # Leave an empty node so that the clips' node indices stay valid.
        nodes[parents[i]]["children"].remove(i)
        nodes[i] = {"name": f"unused {nodes[i]['name']}"}
    for name in new.keys() - old.keys():
        bone = bones[rig_figure.attachment(name)]
        nodes[bone].setdefault("children", []).append(len(nodes))
        nodes.append({"mesh": slots[name], "name": name, "matrix": matrices[name]})

    for skin in doc["skins"]:
        skin["inverseBindMatrices"] = writer.copy(rigged, skin["inverseBindMatrices"])
    for clip in doc["animations"]:
        for sampler in clip["samplers"]:
            for key in ("input", "output"):
                sampler[key] = writer.copy(rigged, sampler[key])
    for key in ("images", "textures"):
        doc.pop(key, None)
    doc.update(meshes=meshes, materials=materials, accessors=writer.accessors,
               bufferViews=writer.views, buffers=[{"byteLength": len(writer.binary)}])
    for node in nodes:
        if node["name"] in reshaped:
            rig_figure.fit_cloth(doc, writer.binary, node)
    return doc, bytes(writer.binary), sorted(changed), sorted(old.keys() - new.keys())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rigged", type=Path, help="the shipped, rigged GLB")
    parser.add_argument("scene", type=Path, help="a fresh Sculta export, replaced with the result")
    args = parser.parse_args()
    document, binary, swapped, removed = refit(Source(args.rigged), Source(args.scene))
    write_glb(args.scene, document, binary)
    print(f"Refitted {args.scene.stem}: swapped {swapped or 'nothing'}, removed {removed or 'nothing'}")
