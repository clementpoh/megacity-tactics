"""Shapes and the GLB export shared by the creature models that a script builds.

The part names and the bind pose match the Sculta creatures, so the same gait drives them.
Y is up, +Z is forward and the floor is at -0.40. The rig's left is -X.
"""
from math import cos, hypot, pi, sin
import struct

from model_glb import write_glb
import texture_creatures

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


class Parts(list):
    """(joint, name, material, faces) for each piece."""

    def add(self, group, name, material, faces):
        self.append((group, name, material, faces))

    def pair(self, group, name, material, faces):
        self.add(group.replace("?", "r"), f"{name}_r", material, faces)
        self.add(group.replace("?", "l"), f"{name}_l", material, mirror(faces))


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


def export(path, generator, materials, parts, external=None):
    """Materials are linear colour, metallic and roughness by name. Models that share a
    pair of images name them in `external`."""
    doc = {"asset": {"version": "2.0", "generator": generator}, "accessors": [],
           "bufferViews": [], "buffers": [{"byteLength": 0}], "meshes": [], "nodes": [], "materials": []}
    names = list(materials)
    for name, (color, metallic, roughness) in materials.items():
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

    if any(owner == "head" for owner, *_ in parts):
        group("torso")
        group("head")
        group("torso").append(groups["head"])
    # Only the joint moves. Bake feathers, teeth and scales of the same
    # finish together, so one bird doesn't cost a mesh entity per feather.
    batches = {}
    # Keep the leading part's name. In particular the Husk swaps its
    # barrel for sheet1 when it rises, although both use the hide finish.
    for owner, name, material, faces in parts:
        _, batch = batches.setdefault((owner, material), (name, []))
        batch.extend(faces)
    for (owner, material), (name, faces) in batches.items():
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
    texture_creatures.bake(path, external)
