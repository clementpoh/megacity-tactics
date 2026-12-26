#!/usr/bin/env python3
"""Build the parts that turn a finished helmet into another one (ADR 0024).

Run from anywhere: python3 scripts/build_visors.py [models folder]
A flash or thermal visor is a plate over the patrol helmet's own visor, and the tunnel helmet's
mirrors hang from the ember helmet's brim. The game mounts them on top of those helmets, so the
shells and their textures ship once. It needs only the standard library.
"""

from math import cos, pi, sin
from pathlib import Path
import struct
import sys

from model_glb import read_glb, write_glb

MODELS = Path(__file__).resolve().parents[1] / "crates/game/assets/models"
MIDDLE = (0.0, 0.342, 0.0)  # The middle of the patrol visor, which faces +Z.


def material(name, colour, metallic, roughness, glow=None):
    out = {
        "name": name,
        "pbrMetallicRoughness": {
            "baseColorFactor": [*colour, 1.0],
            "metallicFactor": metallic,
            "roughnessFactor": roughness,
        },
    }
    if glow:
        out["emissiveFactor"] = glow
    return out


MIRROR = material("mirror", (0.30, 0.34, 0.40), 0.85, 0.12)
SILVER = material("mirror glass", (0.72, 0.80, 0.86), 0.55, 0.12)
RUBBER = material("dark composite", (0.017, 0.030, 0.047), 0.0, 0.65)
STEEL = material("lens ring", (0.10, 0.15, 0.22), 0.3, 0.4)
AMBER = material("amber lens", (0.85, 0.23, 0.02), 0.0, 0.18, [0.30, 0.08, 0.0])
BRASS = material("brass", (0.62, 0.38, 0.09), 0.5, 0.35)


def unit(v):
    size = sum(x * x for x in v) ** 0.5 or 1.0
    return tuple(x / size for x in v)


def patrol_visor(grow, forward):
    """The patrol helmet's own visor, a little larger and further out."""
    document, binary = read_glb(MODELS / "helmet-patrol.glb")
    mesh = next(n["mesh"] for n in document["nodes"] if n["name"] == "visor")
    part = document["meshes"][mesh]["primitives"][0]

    def read(index, kind, count):
        accessor = document["accessors"][index]
        view = document["bufferViews"][accessor["bufferView"]]
        at = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        step = view.get("byteStride", struct.calcsize(kind) * count)
        return [
            struct.unpack_from(f"<{count}{kind}", binary, at + i * step)
            for i in range(accessor["count"])
        ]

    points = [
        tuple(m + (p - m) * grow for p, m in zip(point, MIDDLE))
        for point in read(part["attributes"]["POSITION"], "f", 3)
    ]
    points = [(x, y, z + forward) for x, y, z in points]
    kind = {5123: "H", 5125: "I"}[document["accessors"][part["indices"]]["componentType"]]
    faces = [i for (i,) in read(part["indices"], kind, 1)]
    return points, read(part["attributes"]["NORMAL"], "f", 3), faces


def lathe(centre, profile, sides=28):
    """A round part about the Z axis. `profile` is (radius, z) from back to front, with a flat
    face between each pair."""
    points, normals, faces = [], [], []
    for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
        slope = unit((z1 - z0, 0.0, r0 - r1))
        start = len(points)
        for i in range(sides + 1):
            c, s = cos(2 * pi * i / sides), sin(2 * pi * i / sides)
            for r, z in ((r0, z0), (r1, z1)):
                points.append((centre[0] + r * c, centre[1] + r * s, centre[2] + z))
                normals.append((slope[0] * c, slope[0] * s, slope[2]))
        for i in range(sides):
            a = start + 2 * i
            faces += [a, a + 2, a + 1, a + 1, a + 2, a + 3]
    return points, normals, faces


def box(centre, half, turn=0.0):
    """A box turned about the Y axis."""
    points, normals, faces = [], [], []

    def place(v, move=True):
        x, y, z = v[0] * cos(turn) + v[2] * sin(turn), v[1], v[2] * cos(turn) - v[0] * sin(turn)
        return (x + centre[0], y + centre[1], z + centre[2]) if move else (x, y, z)

    for axis in range(3):
        for sign in (-1, 1):
            u, v = (axis + 1) % 3, (axis + 2) % 3
            normal = [0.0, 0.0, 0.0]
            normal[axis] = float(sign)
            start = len(points)
            for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                corner = [0.0, 0.0, 0.0]
                corner[axis], corner[u], corner[v] = sign * half[axis], a * half[u], b * half[v]
                points.append(place(corner))
                normals.append(place(normal, False))
            order = (0, 1, 2, 0, 2, 3) if sign > 0 else (0, 2, 1, 0, 3, 2)
            faces += [start + i for i in order]
    return points, normals, faces


def save(path, parts):
    """Each part is a name, a material and its geometry."""
    document = {
        "asset": {"version": "2.0", "generator": "build_visors.py"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(parts)))}],
        "nodes": [],
        "meshes": [],
        "materials": [],
        "accessors": [],
        "bufferViews": [],
    }
    binary = b""

    def store(data, target, **accessor):
        nonlocal binary
        view = {"buffer": 0, "byteOffset": len(binary), "byteLength": len(data), "target": target}
        document["bufferViews"].append(view)
        document["accessors"].append({"bufferView": len(document["bufferViews"]) - 1, **accessor})
        binary += data + b"\0" * (-len(data) % 4)
        return len(document["accessors"]) - 1

    def vectors(values, **bounds):
        data = b"".join(struct.pack("<3f", *v) for v in values)
        return store(data, 34962, componentType=5126, count=len(values), type="VEC3", **bounds)

    for name, paint, (points, normals, faces) in parts:
        if paint not in document["materials"]:
            document["materials"].append(paint)
        # The bounds must match the stored single precision, not Python's.
        single = [struct.unpack("<3f", struct.pack("<3f", *p)) for p in points]
        at = vectors(single, min=[min(a) for a in zip(*single)], max=[max(a) for a in zip(*single)])
        indices = store(
            struct.pack(f"<{len(faces)}H", *faces), 34963, componentType=5123, count=len(faces), type="SCALAR"
        )
        primitive = {
            "attributes": {"POSITION": at, "NORMAL": vectors(normals)},
            "indices": indices,
            "material": document["materials"].index(paint),
        }
        document["nodes"].append({"name": name, "mesh": len(document["meshes"])})
        document["meshes"].append({"name": name, "primitives": [primitive]})
    document["buffers"] = [{"byteLength": len(binary)}]
    write_glb(path, document, binary)
    print(f"{path.name} {path.stat().st_size} bytes")


def main(out):
    hinges = [
        (f"hinge_{side}", BRASS, lathe((s * 0.059, 0.374, 0.036), [(0.009, 0.0), (0.009, 0.012), (0.0, 0.014)]))
        for side, s in (("left", -1), ("right", 1))
    ]
    save(out / "visor-flash.glb", [("mirrored_visor", MIRROR, patrol_visor(1.06, 0.003)), *hinges])

    eye = (0.0, 0.345, 0.066)
    ring = [(0.031, 0.0), (0.031, 0.020), (0.027, 0.024), (0.022, 0.024), (0.022, 0.018)]
    glass = [(0.022, 0.018), (0.018, 0.023), (0.011, 0.027), (0.0, 0.028)]
    save(
        out / "visor-thermal.glb",
        [
            ("blind_visor", RUBBER, patrol_visor(1.05, 0.002)),
            ("lens_ring", STEEL, lathe(eye, ring)),
            ("lens", AMBER, lathe(eye, glass)),
        ],
    )

    mirrors = []
    for side, s in (("left", -1), ("right", 1)):
        at, turn = (s * 0.086, 0.318, 0.046), s * 0.45
        mirrors += [
            (f"mirror_arm_{side}", RUBBER, box((s * 0.077, 0.342, 0.042), (0.003, 0.020, 0.003))),
            (f"mirror_back_{side}", RUBBER, box(at, (0.017, 0.012, 0.003), turn)),
            (f"mirror_{side}", SILVER, box((at[0], at[1], at[2] + 0.0025), (0.0145, 0.0095, 0.002), turn)),
        ]
    save(out / "visor-mirrors.glb", mirrors)


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else MODELS)
