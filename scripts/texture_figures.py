#!/usr/bin/env python3
"""Bake base color and roughness atlases for the Sculta cast, after rigging."""

from functools import cache
from math import cos, hypot, isqrt, sin, tau
from pathlib import Path
import struct
import sys
import zlib

from model_glb import read_glb, write_glb


# Each material gets one patch per figure, shared by all matching parts.
# Keep a gutter on all sides so linear sampling cannot pick up a neighbour.
SIZE = 128
GUTTER = 4
PATCH = SIZE + 2 * GUTTER


def line(x, center, width):
    return max(0., 1. - abs(x - center) / width)


def grain(x, y):
    # Deterministic two-dimensional hash, independent of Python's random seed.
    n = (x * 1597334677 + y * 3812015801) & 0xffffffff
    n = ((n ^ (n >> 16)) * 2246822519) & 0xffffffff
    return (n ^ (n >> 13)) / 4294967296. - 0.5


def noise(x, y):
    i, j = int(x), int(y)
    u, v = x - i, y - j
    a = grain(i, j) * (1 - u) + grain(i + 1, j) * u
    b = grain(i, j + 1) * (1 - u) + grain(i + 1, j + 1) * u
    return a * (1 - v) + b * v


# All recipes modulate the authored paint. The fourth channel multiplies
# roughness in linear space. Metal content stays with the original material.
def enamel(u, v, g):
    # The bottom return follows the chamfer at each corner of the shell.
    edge = min(u, 1-u, v, 1-v, (min(u, 1-u) + min(v, 1-v) - 0.088) * 0.72)
    value = 0.98 - 0.135*v + 0.028*g
    value -= 0.50 * max(0., 1 - edge * 15) + 0.34 * line(edge, 0.082, 0.014)
    value += 0.13 * line(edge, 0.104, 0.020)
    return value, value, value + 0.025*v, 0.78 + 0.15*g


def visor(u, v, g):
    # A cool sky band above a dark horizon and two narrow reflected windows.
    horizon = v + 0.20*(u-0.5)**2
    sky = min(1., max(0., (0.61-horizon)*10))
    streak = line(u+0.19*v, 0.38, 0.078) + 0.5*line(u+0.19*v, 0.49, 0.020)
    streak += 0.53 * line(u+0.19*v, 0.86, 0.061)
    value = 0.33 + 0.52*sky + 0.51*streak + 0.23*line(horizon, 0.82, 0.22)
    return value-0.12, value, value+0.16, 0.66


def eye(u, v, g):
    # A dark upper lid, a chestnut iris and a catchlight on the cornea.
    radius = hypot(2.6*(u-0.5), v-0.5)
    if v < 0.19 or v > 0.91:
        return 0.17, 0.105, 0.09, 1.
    if hypot(2.6*(u-0.44), v-0.37) < 0.105:
        return 1., 1., 0.98, 0.5
    if radius < 0.25:
        return 0.09, 0.06, 0.06, 0.65
    if radius < 0.49:
        return 0.34, 0.22, 0.12, 0.63
    return 0.76, 0.69, 0.62, 0.81


def canvas(u, v, g):
    # Flap seam and short broken stitches on the field pouches.
    fold = 0.36 + 0.065*line(u, 0.5, 0.5)
    flap = line(v, fold, 0.034)
    stitch = line(v, fold-0.054, 0.016)*max(0., sin(tau*10*u))
    value = 0.83 + 0.13*g - 0.36*flap + 0.19*stitch + (0.11 if v < fold else 0.)
    return value, value, value-0.025, 0.94


def twill(u, v, g):
    # Diagonal twill over wider, soft dye variations and a doubled hem.
    thread = 0.026*sin(tau*(31*u+22*v)) + 0.016*cos(tau*(43*v-15*u))
    edge = min(v, 1-v)
    seam = 0.25*line(edge, 0.067, 0.017) - 0.14*line(edge, 0.087, 0.012)
    value = 0.93 + thread + 0.059*g + 0.10*noise(u*6, v*10) - seam - 0.10*v
    return value, value, value+0.018, 0.98 + 0.15*g


def leather(u, v, g):
    edge = min(u, 1-u, v, 1-v)
    stitch = line(edge, 0.10, 0.018) * max(0., sin(tau*13*(u+v)))
    value = 0.83 + 0.16*noise(u*19, v*19) + 0.16*g + 0.28*stitch
    value -= 0.24*line(edge, 0.06, 0.024)
    return value, value*0.97, value*0.92, 0.83 + 0.24*g


def gasket(u, v, g):
    value = 0.69 + 0.092*sin(tau*12*v) + 0.045*g
    return value, value, value, 0.90 + 0.12*g


def complexion(u, v, g):
    cheek = line(abs(u-0.5), 0.26, 0.25)*line(v, 0.56, 0.18)
    value = 0.97 - 0.16*v*v + 0.034*g
    return value + 0.06*cheek, value-0.16*cheek, value-0.12*cheek, 0.97


def hair(u, v, g):
    lock = u + 0.18*v*v + 0.018*sin(15*u+4*v)
    value = 0.81 + 0.10*sin(tau*9*lock) + 0.08*sin(tau*32*lock) + 0.06*g
    return value, value, value, 0.92


def marbled(u, v, g):
    cloud = noise(7*u, 10*v)
    veins = line(u + 0.15*cloud + 0.055*sin(v*10), 0.38, 0.024)
    veins += line(u + 0.13*cloud - 0.08*sin(v*8), 0.70, 0.014)
    value = 0.91 + 0.25*cloud + 0.055*g
    return value-0.15*veins, value-0.08-0.26*veins, value-0.07*veins, 0.78 + cloud*0.24


def chitin(u, v, g):
    striation = sin(64*(u+0.21*v) + 3*sin(9*v))
    value = 0.77 + 0.13*striation + 0.13*g
    return value, value-0.09, value+0.075, 0.55 + 0.22*striation


def hide(u, v, g):
    # Cold pools of pigment beneath a warm, flecked surface.
    spot = noise(14*u, 11*v)
    pool = noise(5*u, 5*v)
    value = 0.80 + 0.38*pool + 0.29*spot + 0.14*g
    return value+0.14*spot, value, value-0.24*pool, 0.78+0.30*spot


def shell(u, v, g):
    # A pale growing rim, dark crease and clusters of mineral deposits.
    mottling = 0.35*noise(11*u, 7*v) + 0.23*noise(27*u, 18*v)
    rim = v + 0.034*sin(16*u) + 0.05*mottling
    band = line(rim, 0.84, 0.095)
    value = 0.88 + mottling + 0.12*g - 0.39*line(rim, 0.715, 0.035)
    return value+0.24*band, value+0.14*band, value-0.10*band, 0.76 + mottling


def iris(u, v, g):
    r = hypot(u-0.5, v-0.5)
    value = 0.95 - 0.48*line(r, 0.30, 0.079) - 0.14*line(r, 0., 0.15)
    return value-0.055, value, value+0.045, 0.52


FINISHES = {
    enamel: ("cream armor", "armor enamel", "patrol enamel", "recon enamel", "patrol stripe",
             "salvaged shoulder plating", "worn ceramic respirator"),
    visor: ("pale face shield", "smoked visor", "lens"),
    twill: ("trousers", "uniform", "field webbing", "canvas webbing", "role and status"),
    leather: ("boot leather", "satchel", "satchel flap"),
    gasket: ("dark composite", "rubber sole"),
    complexion: ("skin",),
    hair: ("hair",),
    marbled: ("pale skin",),
    chitin: ("chitin",),
    shell: ("overlapping olive shell",),
    hide: ("silt-stained hide", "sand-colored folds"),
    iris: ("clouded eye",),
}
SURFACES = {name: recipe for recipe, names in FINISHES.items() for name in names}


def png(rows):
    """Encode RGB8 without an image-library dependency."""
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind+data))

    header = struct.pack(">IIBBBBB", len(rows[0])//3, len(rows), 8, 2, 0, 0, 0)
    pixels = b"".join(b"\0" + row for row in rows)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(pixels, 9)) + chunk(b"IEND", b""))


@cache
def patch(recipe):
    color, roughness = [], []
    for y in range(SIZE):
        rgb, linear = bytearray(), bytearray()
        for x in range(SIZE):
            sample = recipe(x/(SIZE-1), y/(SIZE-1), grain(x, y))
            r, g, b, rough = (round(255*min(1., max(0., f))) for f in sample)
            rgb.extend((r, g, b))
            linear.extend((255, rough, 255))
        for rows, row in ((color, rgb), (roughness, linear)):
            rows.append(row[:3]*GUTTER + row + row[-3:]*GUTTER)
    return [[rows[0]]*GUTTER + rows + [rows[-1]]*GUTTER for rows in (color, roughness)]


def append_view(doc, binary, data):
    index = len(doc["bufferViews"])
    doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(data)})
    binary.extend(data)
    binary.extend(b"\0" * (-len(binary) % 4))
    return index


def uv_stream(doc, binary, attrs, tile, columns, rows, recipe):
    # Work in bind space, so a sleeve's weave stays on the cloth as the
    # skeleton moves. Project through the part without splitting skin vertices.
    pos = doc["accessors"][attrs["POSITION"]]
    if (pos["type"], pos["componentType"]) != ("VEC3", 5126) or "TEXCOORD_0" in attrs:
        raise ValueError("Expected untextured float positions")
    view = doc["bufferViews"][pos["bufferView"]]
    start = view.get("byteOffset", 0) + pos.get("byteOffset", 0)
    extent = [max(1e-8, hi-lo) for lo, hi in zip(pos["min"], pos["max"])]
    origin_x = (tile % columns)*PATCH + GUTTER + 0.5
    origin_y = (tile // columns)*PATCH + GUTTER + 0.5
    data = bytearray()
    for i in range(pos["count"]):
        point = struct.unpack_from("<3f", binary, start + i*view.get("byteStride", 12))
        x, y, z = ((a-b)/length for a, b, length in zip(point, pos["min"], extent))
        if recipe == shell:
            u, v = x, 0.73*z + 0.27*(1-y)
        elif recipe == hide:
            u, v = 0.84*x + 0.16*y, 0.54*z + 0.46*(1-y)
        elif recipe in (twill, leather, chitin, marbled):
            u, v = 0.76*x + 0.24*z, 1-y
        else:
            u, v = x, 1-y
        data.extend(struct.pack("<2f", (origin_x+u*(SIZE-1))/(PATCH*columns),
                                (origin_y+v*(SIZE-1))/(PATCH*rows)))
    attrs["TEXCOORD_0"] = len(doc["accessors"])
    doc["accessors"].append({"bufferView": append_view(doc, binary, data), "componentType": 5126,
                             "count": pos["count"], "type": "VEC2"})


def bake(path):
    doc, data = read_glb(path)
    binary = bytearray(data)
    if doc.get("images") or doc.get("textures"):
        raise ValueError(f"{path} already contains textures")
    recipes = [SURFACES.get(m["name"]) for m in doc["materials"]]
    # BoneDry gives the eyes the same pigment as the brows and the enemy
    # goggles the same pigment as the boots. Use their own glass finishes.
    for mesh in doc["meshes"]:
        for part in mesh["primitives"]:
            index = part["material"]
            pbr = doc["materials"][index]["pbrMetallicRoughness"]
            if mesh["name"] in ("left_eye", "right_eye"):
                recipes[index] = eye
                pbr.update(baseColorFactor=[1., 1., 1., 1.], roughnessFactor=0.35)
            elif mesh["name"] in ("left_pack", "right_pack", "pack"):
                recipes[index] = canvas
            elif mesh["name"] == "lenses":
                recipes[index] = visor
                pbr.update(baseColorFactor=[0.051, 0.093, 0.10, 1.], roughnessFactor=0.31)
    for material in doc["materials"]:
        if material["name"] in ("smoked visor", "pale face shield"):
            pbr = material["pbrMetallicRoughness"]
            gain = 3.4 if material["name"] == "smoked visor" else 1.42
            pbr["baseColorFactor"][:3] = [min(1., c*gain) for c in pbr["baseColorFactor"][:3]]
    tiles = list(dict.fromkeys(r for r in recipes if r))
    columns = isqrt(len(tiles)-1) + 1
    rows = (len(tiles)+columns-1)//columns
    doc["images"], doc["textures"] = [], []
    for channel, key in enumerate(("baseColorTexture", "metallicRoughnessTexture")):
        pixels = [bytearray(columns*PATCH*3) for _ in range(rows*PATCH)]
        for i, recipe in enumerate(tiles):
            column = i % columns * PATCH * 3
            for y, line_data in enumerate(patch(recipe)[channel], i//columns*PATCH):
                pixels[y][column:column+PATCH*3] = line_data
        doc["images"].append({"name": key, "mimeType": "image/png",
                              "bufferView": append_view(doc, binary, png(pixels))})
        doc["textures"].append({"source": channel})
        for material, recipe in zip(doc["materials"], recipes):
            if recipe:
                material["pbrMetallicRoughness"][key] = {"index": channel}

    for mesh in doc["meshes"]:
        for part in mesh["primitives"]:
            recipe = recipes[part["material"]]
            if recipe:
                uv_stream(doc, binary, part["attributes"], tiles.index(recipe), columns,
                          rows, recipe)
    doc["buffers"][0]["byteLength"] = len(binary)
    write_glb(path, doc, binary)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        bake(Path(filename))
