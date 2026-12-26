#!/usr/bin/env python3
"""Bake the creature finishes into the Sculta GLBs."""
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
    value += 0.10*lip - 0.15*seam - 0.13*x**4
    return value+0.04, value, value-0.12*v+0.11*lip, 0.91-0.29*ridge+0.18*seam


def ivory(u, v, grain):
    # Long fibres in the mask and forearm, polished where the knuckles drag.
    streak = noise(32*u + 1.8*v*v, 3*v)
    ridge = line(abs(2*u - 1), 0.06, 0.23)
    wear = v*v * (0.6 + 0.4*streak)
    pore = line(noise(28*u, 20*v), -0.44, 0.065)
    # Ochre along the buried edges grades into a lighter central keel.
    root = abs(2*u - 1)**3
    value = 0.94 + 0.19*streak + 0.04*grain + 0.09*ridge - 0.13*pore - 0.23*root
    return value, value-0.06*wear-0.05*root, value-0.12*wear-0.09*root, 0.94-0.38*wear+0.06*root


def graft(u, v, grain):
    # Fibres stretch along the limb and bunch into creases at the ends.
    drift = noise(5*u, 3*v)
    strand = u + 0.13*sin(4*v) + 0.14*drift
    fibre = noise(56*strand+14, 9*v)
    mottling = noise(12*u, 14*v)
    tension = (2*v - 1)**2
    crease = noise(4*u+1, 18*v+1.7*drift+1)
    fold = line(crease, -0.24, 0.11) * tension
    value = 0.91 + 0.23*drift + 0.13*mottling + 0.12*fibre + 0.06*grain - 0.23*fold
    return value, value-0.09*tension, value+0.025-0.09*tension, 0.96+0.13*fold-0.14*fibre


def pelt(u, v, grain):
    # Dry skin: chalky dust settles in broad patches, and fine cracks cross it.
    patch = noise(4*u, 4*v) + 0.4*noise(11*u, 10*v)
    crack = line(noise(15*u+5, 13*v), -0.12, 0.035)
    dust = max(0, min(1, 0.5 + 1.1*patch))
    value = 0.76 + 0.24*dust + 0.07*grain - 0.16*crack
    return value, value+0.01*dust, value+0.05*dust, 0.92+0.08*dust


def stone(u, v, grain):
    # Split mineral faces, pale fracture edges and oxidised recesses.
    drift = noise(6*u, 7*v)
    fault = (4*v+1.7*u+0.62*drift+0.16*noise(18*u, 17*v)) % 1
    cut = line(fault, 0.24, 0.13)
    edge = line(fault, 0.42, 0.16)
    value = 0.83 + 0.26*drift + 0.10*grain - 0.24*cut + 0.18*edge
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
    if recipe in (scute, ivory):
        return x, 0.57*(1-y) + 0.43*z
    if recipe in (graft, pelt):
        return 0.67*x + 0.33*z, 1-y
    if recipe == membrane:
        return z, 0.55*x + 0.45*(1-y)
    return 0.62*x + 0.38*z, 0.75*(1-y) + 0.25*z


SURFACES = {
    "ivory": ivory, "worn bone": ivory, "graft": graft, "tendon": graft,
    "honey scute": scute, "amber edge": scute, "plum hide": graft, "sinew": graft,
    "basalt": stone, "split slate": stone, "clinker": stone, "heat organ": membrane,
    "crust": stone, "rubble": stone, "clay": graft, "alloy": ivory,
    "hide": pelt, "bone": ivory, "horn": ivory,
    "cream plumage": ivory, "teal plumage": ivory, "ochre plumage": ivory,
}


def bake(path, external=None):
    doc, data = read_glb(path)
    recipes = []
    for material in doc["materials"]:
        recipe = SURFACES.get(material["name"])
        recipes.append(recipe)
        if recipe in (stone, graft):
            # Preserve the value of charcoal and plum after modulation.
            rgb = material["pbrMetallicRoughness"]["baseColorFactor"]
            gain = 1.65 if recipe == stone else 1.22
            rgb[:3] = [min(1., c*gain) for c in rgb[:3]]
    bake_atlas(path, doc, data, recipes, project, external)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        bake(Path(filename))
