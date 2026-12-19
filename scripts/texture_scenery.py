#!/usr/bin/env python3
"""Finish the tile kit while the staging directory contains only scenery."""

from functools import partial
from math import atan2, cos, hypot, sin, tau
from pathlib import Path
import sys

from model_glb import read_glb
from texture_atlas import atlas_layout, atlas_pixels, bake_atlas, line, noise, png


def stone(u, v, g):
    # Pale aggregate, scattered pits, a worn bevel and dirt at the expansion joint.
    border = min(u, v, 1-u, 1-v)
    mottling = 0.09*noise(u*4, v*4) + 0.055*noise(u*21, v*21)
    tone = 0.946 + mottling + 0.061*g - 0.11*(g < -0.478)
    tone += 0.06*line(border, 0.024, 0.009) - 0.17*line(border, 0, 0.022)
    return tone, tone, tone-0.018, 0.90 + 0.15*g


def promenade(u, v, g, junction=False):
    r, green, b, rough = stone(u, v, g)
    edge = min(abs(u-0.5), abs(v-0.5)) if junction else abs(u-0.5)
    if edge < 0.078:
        return 0.38*r, 0.74*green, 0.76*b, 0.63
    if abs(edge-0.108) < 0.013:
        return r, 0.72*green, 0.39*b, 0.57
    return r, green, b, rough


def mosaic(dx, dz, u, v, g):
    # One continuous glazed flower across nine cells. Only the centre,
    # east and south-east pieces are needed, the view rotates the rest.
    x, z = dx + (u-0.5)*0.981, dz + (v-0.5)*0.981
    radius, angle = hypot(x, z), atan2(z, x)
    petal = radius - 0.67 - 0.29*cos(angle*8)
    tone, _, _, rough = stone(u, v, g)
    if abs(radius-1.42) < 0.026 or abs(radius-1.06) < 0.02 or radius < 0.16:
        color = (1., 0.73, 0.37)
    elif 1.13 < radius < 1.35:
        color = (0.33, 0.64, 0.66) if cos(angle*32) < 0.93 else (0.85, 0.93, 0.9)
    elif abs(petal) < 0.029 or abs(radius-0.24) < 0.035:
        color = (0.38, 0.66, 0.65)
    elif petal < 0 and radius > 0.24:
        color = (0.68, 0.91, 0.84)
    else:
        return tone, tone, tone-0.018, rough
    return *(c*tone for c in color), 0.53 + 0.09*g


def ceramic(u, v, g):
    joint = min(u, v, 1-u, 1-v)
    shade = 0.96 + 0.045*g - 0.29*line(joint, 0, 0.034)
    return shade, shade, shade, 0.80 + 0.13*g


def panels(u, v, g):
    r, green, b, rough = ceramic(u, v, g)
    inset = min(u, 1-u, v, 1-v)
    rivet = hypot(min(u, 1-u)-0.096, min(v, 1-v)-0.096)
    depth = 0.30*line(inset, 0.054, 0.012) + 0.38*line(rivet, 0.017, 0.011)
    return r-depth, green-depth, b-depth, rough


def wood(u, v, g):
    bend = u + 0.022*sin(7*v+u*9) + 0.011*noise(8*u, 8*v)
    fiber = sin(tau*19*bend + 5*noise(15*u, 2*v))
    tone = 0.91 + 0.1*noise(41*u, 4*v) + 0.055*fiber + 0.065*g
    tone -= 0.21*line(min(u, v, 1-u, 1-v), 0, 0.038)
    return tone, tone-0.025, tone-0.06, 0.84+0.10*fiber


def brushed(u, v, g):
    sheen = 0.91 + 0.08*noise(u*4, v*89) + 0.055*g
    return sheen, sheen, sheen, 0.76 + 0.25*g


def cloth(u, v, g):
    fold = cos(tau*3*u)
    shade = 0.95 + 0.046*fold + 0.06*g - 0.22*line(min(u,1-u), 0, 0.044)
    return shade, shade, shade, 0.94 + 0.08*g


FLOORS = {
    "paving-flower": partial(mosaic, 0, 0),
    "paving-petal": partial(mosaic, 1, 0),
    "paving-arc": partial(mosaic, 1, 1),
    "paving-stripe": promenade,
    "paving-junction": partial(promenade, junction=True),
}
SURFACES = {
    "varnished wood": wood, "golden boards": wood, "timber": wood,
    "deck porcelain": panels, "service tile": panels,
    "cream ceramic": ceramic, "concrete": ceramic,
    "brushed steel": brushed, "cast metal": brushed, "utility enamel": brushed,
    "municipal teal enamel": brushed, "dyed canvas": cloth, "natural canvas": cloth,
}


def project(recipe, x, y, z):
    # glTF is Y-up. Keep floor motifs square. Oblique projection carries
    # the finer, non-directional finishes around the chamfered sides.
    if recipe == stone or recipe in FLOORS.values() or recipe in (panels, cloth):
        return x, z
    if recipe == wood:
        return 0.85*x + 0.15*y, 0.77*z + 0.23*(1-y)
    return 0.82*x + 0.18*z, 0.64*(1-y) + 0.36*z


# Key by the ordered UV layout. Panels change the colour of the ceramic
# patch but use the same roughness. Single-use maps stay inside the GLB.
SHARED = {
    (ceramic, brushed): "tile",
    (brushed, ceramic): "metal",
    (brushed, panels): "deck",
    (ceramic, brushed, stone): "border",
    (ceramic, stone): "limestone",
    (brushed, wood, ceramic): "shop",
}


def bake(path):
    doc, data = read_glb(path)
    recipes = [
        FLOORS.get(path.stem, stone) if m["name"] == "warm limestone paving"
        else SURFACES.get(m["name"]) for m in doc["materials"]
    ]
    if any(recipes):
        tiles, columns, rows = atlas_layout(recipes)
        name = SHARED.get(tuple(tiles))
        external = None
        if name:
            rough = "metal" if name == "deck" else name
            external = (f"{name}-color.png", f"{rough}-rough.png")
        bake_atlas(path, doc, data, recipes, project, external)
        if path.stem == "paving":
            # All motifs use the paving mesh and the same two UV patches.
            for stem, motif in FLOORS.items():
                decorated = [motif if r == stone else r for r in tiles]
                for channel, suffix in enumerate(("color", "rough")):
                    pixels = atlas_pixels(decorated, columns, rows, channel)
                    (path.parent / f"{stem}-{suffix}.png").write_bytes(png(pixels))


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        bake(Path(filename))
