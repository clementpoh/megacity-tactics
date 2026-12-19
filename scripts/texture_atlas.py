"""Deterministic GLB base color and roughness atlases for Sculta models."""

from functools import cache
from math import isqrt
import struct
import zlib

from model_glb import write_glb


# Each material gets one patch per model, shared by all matching parts.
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


def uv_stream(doc, binary, attrs, tile, columns, rows, recipe, project):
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
        u, v = project(recipe, x, y, z)
        data.extend(struct.pack("<2f", (origin_x+u*(SIZE-1))/(PATCH*columns),
                                (origin_y+v*(SIZE-1))/(PATCH*rows)))
    attrs["TEXCOORD_0"] = len(doc["accessors"])
    doc["accessors"].append({"bufferView": append_view(doc, binary, data), "componentType": 5126,
                             "count": pos["count"], "type": "VEC2"})


def atlas_layout(recipes):
    tiles = list(dict.fromkeys(r for r in recipes if r))
    columns = isqrt(len(tiles)-1) + 1
    rows = (len(tiles)+columns-1)//columns
    return tiles, columns, rows


def atlas_pixels(tiles, columns, rows, channel):
    pixels = [bytearray(columns*PATCH*3) for _ in range(rows*PATCH)]
    for i, recipe in enumerate(tiles):
        column = i % columns * PATCH * 3
        for y, line_data in enumerate(patch(recipe)[channel], i//columns*PATCH):
            pixels[y][column:column+PATCH*3] = line_data
    return pixels


def bake_atlas(path, doc, data, recipes, project, external=None):
    """Apply one recipe per material, using the model's local UV projection."""
    binary = bytearray(data)
    if doc.get("images") or doc.get("textures"):
        raise ValueError(f"{path} already contains textures")
    tiles, columns, rows = atlas_layout(recipes)
    doc["images"], doc["textures"] = [], []
    for channel, key in enumerate(("baseColorTexture", "metallicRoughnessTexture")):
        pixels = atlas_pixels(tiles, columns, rows, channel)
        image = {"name": key, "mimeType": "image/png"}
        if external:
            image["uri"] = external[channel]
            target = path.parent / image["uri"]
            payload = png(pixels)
            if target.exists() and target.read_bytes() != payload:
                raise ValueError(f"Conflicting atlas recipes for {target}")
            target.write_bytes(payload)
        else:
            image["bufferView"] = append_view(doc, binary, png(pixels))
        doc["images"].append(image)
        doc["textures"].append({"source": channel})
        for material, recipe in zip(doc["materials"], recipes):
            if recipe:
                material["pbrMetallicRoughness"][key] = {"index": channel}

    for mesh in doc["meshes"]:
        for part in mesh["primitives"]:
            recipe = recipes[part["material"]]
            if recipe:
                uv_stream(doc, binary, part["attributes"], tiles.index(recipe), columns,
                          rows, recipe, project)
    doc["buffers"][0]["byteLength"] = len(binary)
    write_glb(path, doc, binary)
