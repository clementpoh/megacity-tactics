#!/usr/bin/env python3
"""Bake the creature finishes into the two Sculta GLBs."""
from math import sin
from pathlib import Path
import sys

from model_glb import read_glb
from texture_atlas import bake_atlas, line, noise


def scute(u, v, grain):
    # Nested growth lines and pale, polished ridges along the horns.
    x = abs(2*u - 1)
    fibre = noise(24*u, 4*v)
    bend = v + 0.27*x*x + 0.05*fibre
    band = (bend*4.2) % 1
    seam = line(band, 0.20, 0.093)
    lip = line(band, 0.34, 0.14)
    ridge = line(x, 0.03, 0.22)
    value = 0.99 - 0.18*v + 0.17*fibre + 0.07*grain + 0.10*ridge
    value += 0.12*lip - 0.19*seam - 0.13*x**4
    return value+0.04, value, value-0.12*v+0.11*lip, 0.91-0.29*ridge+0.18*seam


def hide(u, v, grain):
    # Soft, branching plum folds following the major muscle groups.
    warp = noise(5*u, 4*v)
    fold = v + 0.17*sin(4*u) + 0.13*warp
    groove = (fold*5) % 1
    value = 0.92 + 0.16*warp + 0.13*noise(16*u, 12*v) + 0.065*grain
    value += 0.09*line(groove, 0.55, 0.27) - 0.14*line(groove, 0.27, 0.13)
    return value, value-0.075*v, value+0.025, 0.91+0.12*warp


def stone(u, v, grain):
    # Split mineral faces, pale fracture edges and oxidised recesses.
    drift = noise(6*u, 7*v)
    fault = (4*v+1.7*u+0.62*drift+0.16*noise(18*u, 17*v)) % 1
    cut = line(fault, 0.24, 0.13)
    edge = line(fault, 0.42, 0.16)
    value = 0.83 + 0.28*drift + 0.16*grain - 0.28*cut + 0.21*edge
    return value+0.08*v, value, value+0.045, 0.88+0.20*cut-0.32*edge


def membrane(u, v, grain):
    # The same veins modulate reflected light and the organ's own glow.
    cell = noise(6*u, 5*v) + 0.35*noise(16*u, 12*v)
    vein = line(cell, 0.04, 0.082)
    value = 0.93 + 0.34*cell - 0.39*vein - 0.14*v + 0.045*grain
    return value, value, value, 0.77+0.18*vein


def project(recipe, x, y, z):
    # Sculta exports Y up and +Z forward. Blend the top and side views
    # so markings continue over a plate and around the rib cage.
    if recipe == scute:
        return x, 0.57*(1-y) + 0.43*z
    if recipe == membrane:
        return z, 0.55*x + 0.45*(1-y)
    return 0.62*x + 0.38*z, 0.75*(1-y) + 0.25*z


SURFACES = {
    "honey scute": scute, "amber edge": scute, "plum hide": hide, "sinew": hide,
    "basalt": stone, "split slate": stone, "clinker": stone, "heat organ": membrane,
}


def bake(path):
    doc, data = read_glb(path)
    recipes = []
    for material in doc["materials"]:
        recipe = SURFACES.get(material["name"])
        recipes.append(recipe)
        if recipe in (stone, hide):
            # Preserve the value of charcoal and plum after modulation.
            rgb = material["pbrMetallicRoughness"]["baseColorFactor"]
            gain = 1.65 if recipe == stone else 1.22
            rgb[:3] = [min(1., c*gain) for c in rgb[:3]]
    bake_atlas(path, doc, data, recipes, project)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        bake(Path(filename))
