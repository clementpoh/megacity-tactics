#!/usr/bin/env python3
"""Build the Borer's model, a stone-crusted digger with two shovels and no face.

Run from anywhere: python3 scripts/model_borer.py
The part names and the bind pose match the other creatures, so the same gait drives it.
Y is up, +Z is forward and the floor is at -0.40.
"""
from math import cos, hypot, pi, sin
from pathlib import Path
import random
import struct
import sys

from model_glb import write_glb
import texture_creatures

OUT = Path(__file__).resolve().parents[1] / "crates/game/assets/models/borer.glb"

# Linear colour, metallic, roughness.
MATERIALS = {
    "crust": ((0.235, 0.208, 0.168), 0.05, 0.78),
    "rubble": ((0.33, 0.31, 0.275), 0.0, 0.88),
    "clay": ((0.115, 0.057, 0.036), 0.0, 0.66),
    "alloy": ((0.47, 0.285, 0.105), 0.55, 0.38),
    "gullet": ((0.012, 0.006, 0.005), 0.0, 0.9),
}
CREASE = cos(46 * pi / 180)


def sub(a, b):
    return tuple(p - q for p, q in zip(a, b))


def cross(a, b):
    return (a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0])


def dot(a, b):
    return sum(p*q for p, q in zip(a, b))


def unit(a):
    length = dot(a, a) ** 0.5
    return tuple(p / length for p in a) if length > 1e-12 else (0., 1., 0.)


def loft(rings):
    """Skin a stack of rings with the same number of points and close both ends."""
    n = len(rings[0])
    faces = []
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            faces += [(a[i], a[j], b[j]), (a[i], b[j], b[i])]
    for ring, flip in ((rings[0], True), (rings[-1], False)):
        middle = tuple(sum(p[k] for p in ring) / n for k in range(3))
        for i in range(n):
            tri = (middle, ring[i], ring[(i + 1) % n])
            faces.append(tri[::-1] if flip else tri)
    volume = sum(dot(a, cross(b, c)) for a, b, c in faces)
    return faces if volume >= 0 else [f[::-1] for f in faces]


def spline(rows, steps=4):
    """Smooth a table of measurements, keeping every row."""
    out = []
    for i in range(len(rows) - 1):
        p = [rows[max(0, min(len(rows) - 1, i + k))] for k in (-1, 0, 1, 2)]
        for s in range(steps):
            t = s / steps
            out.append(tuple(
                0.5 * (2*b + (c - a)*t + (2*a - 5*b + 4*c - d)*t*t + (3*b - a - 3*c + d)*t**3)
                for a, b, c, d in zip(*p)))
    return out + [tuple(rows[-1])]


def axial(rows, n=20, power=1.0, steps=4):
    """Rows of z, x, y, width and height, from tail to snout."""
    def ring(z, x, y, w, h):
        points = []
        for i in range(n):
            a = 2*pi*i/n
            c, s = cos(a), sin(a)
            points.append((x + w*abs(c)**power*(1 if c >= 0 else -1),
                           y + h*abs(s)**power*(1 if s >= 0 else -1), z))
        return points
    return loft([ring(*row) for row in spline(rows, steps)])


def limb(rows, n=14, steps=4):
    """Rows of x, y, z, width and depth along a bone. The section follows the bone."""
    rows = spline(rows, steps)
    rings = []
    for i, (x, y, z, w, d) in enumerate(rows):
        ahead, behind = rows[min(i + 1, len(rows) - 1)], rows[max(i - 1, 0)]
        along = unit(sub(ahead[:3], behind[:3]))
        front = (0., 0., 1.) if abs(along[2]) < 0.8 else (0., 1., 0.)
        across = unit(cross(along, front))
        deep = cross(across, along)
        rings.append([tuple(c + w*cos(a)*u + d*sin(a)*v for c, u, v in zip((x, y, z), across, deep))
                      for a in (2*pi*k/n for k in range(n))])
    return loft(rings)


def scute(z0, z1, rows, y, thickness, dip=0.18, n=22):
    """An arched plate across the back. Rows run front to back: share of depth, width, height."""
    rings = []
    for t, w, h in spline(rows, 3):
        z = z0 + (z1 - z0)*t
        outer, inner = [], []
        for i in range(n + 1):
            a = -dip*pi + (1 + 2*dip)*pi*i/n
            # A low keel and an uneven rim, so that the arch is not a clean tube.
            keel = 1 + 0.05*max(0., 1 - abs(a - pi/2)/0.28) - 0.018*sin(5*a + 40*z0)
            rim = z - 0.016*cos(6*a + 60*z0)*t
            outer.append((w*cos(a)*keel, y + h*sin(a)*keel, rim))
            inner.append(((w - thickness)*cos(a), y + (h - thickness)*sin(a), rim))
        rings.append(outer + inner[::-1])
    return loft(rings)


def lump(rng, x, y, z, r):
    """A chip of masonry pressed into the crust."""
    squash = [r*rng.uniform(0.7, 1.15) for _ in range(3)]
    rings = []
    for k in range(1, 4):
        polar = pi*k/4
        rings.append([(x + squash[0]*sin(polar)*cos(a)*w, y + squash[1]*cos(polar),
                       z + squash[2]*sin(polar)*sin(a)*w)
                      for a, w in ((2*pi*i/6 + 0.4*k, rng.uniform(0.82, 1.1)) for i in range(6))])
    return loft(rings)


def mirror(faces):
    return [tuple((-x, y, z) for x, y, z in reversed(face)) for face in faces]


def body():
    parts = []

    def add(group, name, material, faces):
        parts.append((group, name, material, faces))

    def pair(group, name, material, faces):
        # The rig's left is -X.
        add(group.replace("?", "r"), f"{name}_r", material, faces)
        add(group.replace("?", "l"), f"{name}_l", material, mirror(faces))

    # A swollen soft body, held off the ground.
    add("torso", "belly", "clay", axial([
        (-0.49, 0, -0.17, 0.035, 0.03), (-0.44, 0, -0.145, 0.115, 0.10), (-0.32, 0, -0.10, 0.195, 0.165),
        (-0.15, 0, -0.065, 0.235, 0.205), (0.03, 0, -0.05, 0.245, 0.215), (0.17, 0, -0.045, 0.215, 0.195),
        (0.27, 0, -0.05, 0.165, 0.155), (0.31, 0, -0.05, 0.12, 0.12)]))
    # Five plates lap towards the tail. The first is the collar behind the head.
    plates = [
        (0.30, 0.045, 0.275, 0.262), (0.115, -0.105, 0.285, 0.272), (-0.045, -0.235, 0.27, 0.248),
        (-0.18, -0.355, 0.232, 0.208), (-0.30, -0.475, 0.176, 0.16),
    ]
    for i, (z0, z1, w, h) in enumerate(plates):
        y = -0.055 - 0.022*i
        add("torso", f"scute{i + 1}", "crust", scute(z0, z1, [
            (0., 0.80*w, 0.79*h), (0.12, 0.92*w, 0.92*h), (0.5, 0.985*w, 0.98*h),
            (0.86, 1.045*w, 1.05*h), (1., 1.03*w, 1.03*h)], y, 0.024))
    rng = random.Random(59)
    for i, (z0, z1, w, h) in enumerate(plates[:4]):
        for k in range(3):
            a = pi*(0.24 + 0.26*k + rng.uniform(-0.07, 0.07))
            z = z0 + (z1 - z0)*rng.uniform(0.45, 0.8)
            add("torso", f"chip{3*i + k + 1}", "rubble",
                lump(rng, 1.0*w*cos(a), -0.055 - 0.022*i + 1.0*h*sin(a), z, rng.uniform(0.026, 0.05)))

    # The head is a socket of grinding plates. There are no eyes.
    add("head", "muzzle", "clay", axial([
        (0.20, 0, -0.045, 0.13, 0.13), (0.29, 0, -0.05, 0.158, 0.156), (0.365, 0, -0.056, 0.15, 0.148),
        (0.405, 0, -0.06, 0.128, 0.126)]))
    lip = []
    for z, r in ((0.335, 0.150), (0.365, 0.169), (0.405, 0.172), (0.428, 0.150), (0.425, 0.122), (0.36, 0.112)):
        lip.append([(r*cos(2*pi*i/24)*(1 + 0.03*cos(6*pi*i/12)), -0.06 + r*sin(2*pi*i/24)*(1 + 0.03*cos(6*pi*i/12)), z)
                    for i in range(24)])
    add("head", "lip", "crust", loft(lip))
    add("head", "gullet", "gullet", axial([(0.37, 0, -0.06, 0.125, 0.125), (0.417, 0, -0.06, 0.122, 0.122)], 20, steps=1))
    for ring, (count, r, size, reach) in enumerate(((9, 0.108, 0.034, 0.075), (5, 0.052, 0.026, 0.05))):
        for i in range(count):
            a = 2*pi*(i + 0.5*ring)/count + pi/2
            c, s = cos(a), sin(a)
            def section(z, radius, wide, thick):
                return [(radius*c + wide*u*-s + thick*v*c, -0.06 + radius*s + wide*u*c + thick*v*s, z)
                        for u, v in ((1, 0.35), (0.55, 1), (-0.55, 1), (-1, 0.35), (-0.7, -0.8), (0.7, -0.8))]
            add("head", f"plate{ring}{i}", "alloy", loft([
                section(0.40, r, size, 0.020), section(0.425, r, 1.04*size, 0.021),
                section(0.425 + 0.7*reach, 0.80*r, 0.66*size, 0.013), section(0.425 + reach, 0.68*r, 0.22*size, 0.005)]))

    # Digging arms. The forearm widens into a shovel with four claws.
    pair("torso", "shoulder", "clay", limb([
        (0.13, -0.05, 0.10, 0.10, 0.12), (0.215, -0.05, 0.14, 0.098, 0.115), (0.275, -0.025, 0.18, 0.06, 0.07)]))
    pair("front_?", "upper", "clay", limb([
        (0.235, -0.06, 0.145, 0.05, 0.06), (0.275, -0.025, 0.18, 0.079, 0.087),
        (0.335, 0.03, 0.235, 0.075, 0.08), (0.375, 0.055, 0.265, 0.04, 0.045)]))
    pair("front_?", "guard", "crust", limb([
        (0.29, 0.075, 0.15, 0.025, 0.03), (0.335, 0.095, 0.20, 0.072, 0.034),
        (0.385, 0.085, 0.26, 0.066, 0.034), (0.415, 0.04, 0.30, 0.018, 0.014)]))
    pair("front_?_lower", "fore", "clay", limb([
        (0.37, 0.07, 0.255, 0.04, 0.045), (0.375, 0.02, 0.285, 0.066, 0.07),
        (0.36, -0.10, 0.345, 0.082, 0.066), (0.345, -0.21, 0.39, 0.055, 0.05)]))
    pair("front_?_lower", "shield", "crust", limb([
        (0.392, 0.075, 0.30, 0.03, 0.02), (0.392, 0.01, 0.342, 0.086, 0.03),
        (0.376, -0.11, 0.394, 0.118, 0.03), (0.358, -0.215, 0.425, 0.098, 0.022)]))
    pair("front_?_foot", "palm", "crust", limb([
        (0.35, -0.185, 0.40, 0.07, 0.035), (0.347, -0.24, 0.42, 0.125, 0.045),
        (0.342, -0.295, 0.44, 0.128, 0.036), (0.34, -0.325, 0.45, 0.105, 0.022)]))
    for i in range(4):
        x = 0.248 + 0.063*i
        spread = 0.012*(i - 1.5)
        pair("front_?_foot", f"claw{i + 1}", "alloy", limb([
            (x, -0.275, 0.435, 0.026, 0.024), (x + spread, -0.325, 0.468, 0.03, 0.026),
            (x + 1.6*spread, -0.372, 0.49, 0.022, 0.018), (x + 2*spread, -0.397, 0.497, 0.004, 0.003)], 8))

    # Short hind legs that push.
    pair("torso", "haunch", "clay", limb([
        (0.10, -0.12, -0.20, 0.08, 0.09), (0.19, -0.115, -0.235, 0.075, 0.085), (0.235, -0.10, -0.26, 0.045, 0.05)]))
    pair("back_?", "thigh", "clay", limb([
        (0.175, -0.13, -0.225, 0.035, 0.04), (0.215, -0.105, -0.245, 0.058, 0.066),
        (0.29, -0.05, -0.29, 0.05, 0.056), (0.33, -0.025, -0.315, 0.026, 0.03)]))
    pair("back_?_lower", "shin", "crust", limb([
        (0.325, -0.005, -0.305, 0.022, 0.026), (0.332, -0.05, -0.325, 0.05, 0.054),
        (0.345, -0.18, -0.36, 0.04, 0.044), (0.352, -0.295, -0.385, 0.026, 0.028)]))
    for i, (dx, dz) in enumerate(((-0.035, 0.05), (0.04, 0.035), (0.005, -0.055))):
        pair("back_?_foot", f"spur{i + 1}", "alloy", limb([
            (0.352, -0.275, -0.385, 0.024, 0.024), (0.352 + 0.5*dx, -0.34, -0.385 + 0.5*dz, 0.024, 0.022),
            (0.352 + dx, -0.397, -0.385 + dz, 0.004, 0.004)], 8))
    return parts


def weld(faces):
    """Share corners that lie within the crease angle and give each one a normal."""
    faces = [f for f in faces if hypot(*cross(sub(f[1], f[0]), sub(f[2], f[0]))) > 1e-10]
    key = lambda p: tuple(round(c, 6) for c in p)
    flat = [cross(sub(b, a), sub(c, a)) for a, b, c in faces]
    around = {}
    for face, normal in zip(faces, flat):
        for p in face:
            around.setdefault(key(p), []).append(normal)
    points, normals, index, seen = [], [], [], {}
    for face, normal in zip(faces, flat):
        facing = unit(normal)
        for p in face:
            near = [n for n in around[key(p)] if dot(unit(n), facing) >= CREASE]
            smooth = unit(tuple(map(sum, zip(*near))))
            corner = key(p) + tuple(round(c, 3) for c in smooth)
            if corner not in seen:
                seen[corner] = len(points)
                points.append(p)
                normals.append(smooth)
            index.append(seen[corner])
    return points, normals, index


def export(path):
    doc = {"asset": {"version": "2.0", "generator": "scripts/model_borer.py"}, "accessors": [],
           "bufferViews": [], "buffers": [{"byteLength": 0}], "meshes": [], "nodes": [], "materials": []}
    names = list(MATERIALS)
    for name, (color, metallic, roughness) in MATERIALS.items():
        doc["materials"].append({"name": name, "pbrMetallicRoughness": {
            "baseColorFactor": [*color, 1.], "metallicFactor": metallic, "roughnessFactor": roughness}})
    binary = bytearray()

    def accessor(rows, layout, kind, component, bounds=False):
        data = b"".join(struct.pack(layout, *row) for row in rows)
        entry = {"bufferView": len(doc["bufferViews"]), "componentType": component,
                 "count": len(rows), "type": kind}
        if bounds:
            packed = [struct.unpack(layout, struct.pack(layout, *row)) for row in rows]
            entry |= {"min": list(map(min, zip(*packed))), "max": list(map(max, zip(*packed)))}
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(data)})
        binary.extend(data + b"\0" * (-len(data) % 4))
        doc["accessors"].append(entry)
        return len(doc["accessors"]) - 1

    groups = {}

    def group(name):
        if name not in groups:
            groups[name] = len(doc["nodes"])
            doc["nodes"].append({"name": name, "children": []})
        return doc["nodes"][groups[name]]["children"]

    group("torso")
    group("head")
    group("torso").append(groups["head"])
    for owner, name, material, faces in body():
        points, normals, index = weld(faces)
        attributes = {"POSITION": accessor(points, "<3f", "VEC3", 5126, True),
                      "NORMAL": accessor(normals, "<3f", "VEC3", 5126)}
        indices = accessor([(i,) for i in index], "<H", "SCALAR", 5123)
        group(owner).append(len(doc["nodes"]))
        doc["nodes"].append({"name": name, "mesh": len(doc["meshes"])})
        doc["meshes"].append({"name": name, "primitives": [
            {"attributes": attributes, "indices": indices, "material": names.index(material), "mode": 4}]})
    doc["scenes"] = [{"nodes": [i for name, i in groups.items() if name != "head"]}]
    doc["scene"] = 0
    doc["buffers"][0]["byteLength"] = len(binary)
    write_glb(path, doc, bytes(binary))
    texture_creatures.bake(path)


if __name__ == "__main__":
    export(Path(sys.argv[1]) if len(sys.argv) > 1 else OUT)
