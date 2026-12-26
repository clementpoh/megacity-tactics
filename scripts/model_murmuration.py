#!/usr/bin/env python3
"""Build the Murmuration's model: one ornamental bird, drawn once for each hit point.

Every bird is three nodes, so that the game can fly it and beat its wings. They share meshes.
Run from anywhere: python3 scripts/model_murmuration.py
"""
from math import cos, pi, sin
from pathlib import Path
import sys

from creature_shapes import Parts, axial, export, limb
from model_glb import read_glb, write_glb

OUT = Path(__file__).resolve().parents[1] / "crates/game/assets/models"
BIRDS = 5

# Linear colour, metallic, roughness.
MATERIALS = {
    "cream plumage": ((0.66, 0.61, 0.49), 0.0, 0.78),
    "teal plumage": ((0.013, 0.123, 0.144), 0.0, 0.55),
    "ochre plumage": ((0.50, 0.23, 0.06), 0.0, 0.70),
    "horn": ((0.035, 0.026, 0.022), 0.0, 0.40),
}


def feather(root, tip, width, thick=0.0035):
    """A flat vane from root to tip, widest past the middle."""
    def at(t, dip=0.):
        x, y, z = (a + (b - a)*t for a, b in zip(root, tip))
        return x, y + dip, z
    return [(*at(0.), thick, 0.35*width), (*at(0.35, 0.004), thick, 0.8*width),
            (*at(0.75, 0.004), thick, width), (*at(1.), 0.001, 0.15*width)]


def bird():
    parts = Parts()
    add, pair = parts.add, parts.pair
    # Leaning forward, with the neck stretched at whoever it is flying at.
    add("bird1", "body", "cream plumage", axial([
        (-0.115, 0, 0.006, 0.012, 0.010), (-0.07, 0, 0.0, 0.034, 0.030), (0.0, 0, -0.006, 0.047, 0.045),
        (0.055, 0, 0.002, 0.040, 0.041), (0.09, 0, 0.014, 0.024, 0.027)], 14, 1.0, 3))
    add("bird1", "breast", "ochre plumage", axial([
        (-0.02, 0, -0.020, 0.030, 0.026), (0.03, 0, -0.017, 0.040, 0.036), (0.072, 0, 0.000, 0.030, 0.030),
        (0.092, 0, 0.010, 0.012, 0.014)], 12, 1.0, 3))
    add("bird1", "neck", "teal plumage", limb([
        (0, 0.004, 0.060, 0.034, 0.034), (0, 0.022, 0.100, 0.024, 0.026), (0, 0.036, 0.138, 0.017, 0.018)], 12, 3))
    add("bird1", "face", "cream plumage", axial([
        (0.122, 0, 0.040, 0.013, 0.013), (0.142, 0, 0.043, 0.023, 0.022), (0.166, 0, 0.040, 0.019, 0.018),
        (0.180, 0, 0.036, 0.008, 0.008)], 12, 1.0, 3))
    add("bird1", "beak", "horn", axial([
        (0.174, 0, 0.035, 0.009, 0.009), (0.196, 0, 0.030, 0.006, 0.006), (0.214, 0, 0.022, 0.001, 0.001)], 8, 1.0, 2))
    pair("bird1", "eye", "horn", axial([
        (0.154, 0.018, 0.047, 0.002, 0.002), (0.160, 0.0195, 0.047, 0.0055, 0.0055),
        (0.166, 0.018, 0.047, 0.002, 0.002)], 8, 1.0, 2))
    for i in range(4):
        add("bird1", f"crest{i + 1}", "cream plumage", limb([
            (0, 0.058, 0.150 - 0.008*i, 0.004, 0.005), (0.004*(i - 1.5), 0.082 + 0.004*i, 0.136 - 0.014*i, 0.003, 0.005),
            (0.008*(i - 1.5), 0.109 + 0.004*i, 0.102 - 0.026*i, 0.001, 0.001)], 6, 2))
    # A long fan of a tail.
    for i in range(5):
        # Two long outer streamers leave daylight between the tips.
        spread = (i - 2)*0.036
        length = (0.323, 0.237, 0.200, 0.237, 0.323)[i]
        add("bird1", f"tail{i + 1}", ("teal plumage", "ochre plumage")[i % 2], limb([
            (0.10*spread, 0.006, -0.095, 0.007, 0.003), (0.58*spread, 0.002, -0.165, 0.019, 0.003),
            (1.34*spread, 0.014 - 0.46*abs(spread), -length, 0.004, 0.001)], 8, 3))
    pair("bird1", "leg", "horn", limb([
        (0.018, -0.040, -0.030, 0.004, 0.004), (0.020, -0.052, -0.070, 0.003, 0.003),
        (0.021, -0.050, -0.105, 0.001, 0.001)], 6, 2))

    # Wings are out flat in the bind pose. The shoulder is at x = 0.03.
    pair("bird1_wing_?", "coverts", "teal plumage", limb([
        (0.022, 0.014, 0.030, 0.007, 0.030), (0.070, 0.018, 0.040, 0.007, 0.034),
        (0.115, 0.016, 0.032, 0.005, 0.024), (0.150, 0.012, 0.018, 0.002, 0.008)], 10, 3))
    for i in range(5):
        x = 0.036 + 0.019*i
        pair("bird1_wing_?", f"secondary{i + 1}", "teal plumage", limb(feather(
            (x, 0.013, 0.025), (x + 0.012 + 0.006*i, 0.008, -0.075 + 0.004*i), 0.013), 6, 2))
    for i in range(6):
        a = (0.62 - 0.115*i)*pi
        reach = 0.105 + 0.006*i - 0.010*max(0, i - 4)
        root = (0.112 + 0.007*i, 0.013, 0.022 + 0.002*i)
        pair("bird1_wing_?", f"primary{i + 1}", ("ochre plumage", "teal plumage")[i % 2], limb(feather(
            root, (root[0] + reach*sin(a), 0.010, root[2] + reach*cos(a) - 0.030), 0.011), 6, 2))
    return parts


def flock(path):
    """Repeat the first bird's nodes without repeating its meshes."""
    doc, data = read_glb(path)
    first = list(doc["scenes"][0]["nodes"])
    for n in range(2, BIRDS + 1):
        for i in first:
            source = doc["nodes"][i]
            children = []
            for child in source["children"]:
                children.append(len(doc["nodes"]))
                doc["nodes"].append(dict(doc["nodes"][child]))
            doc["scenes"][0]["nodes"].append(len(doc["nodes"]))
            doc["nodes"].append({"name": source["name"].replace("bird1", f"bird{n}"), "children": children})
    write_glb(path, doc, data)


if __name__ == "__main__":
    out = (Path(sys.argv[1]) if len(sys.argv) > 1 else OUT) / "murmuration.glb"
    export(out, "scripts/model_murmuration.py", MATERIALS, bird())
    flock(out)
