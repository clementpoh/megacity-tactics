#!/usr/bin/env python3
"""Build the Borer's model, a stone-crusted digger with two shovels and no face.

Run from anywhere: python3 scripts/model_borer.py
"""
from math import cos, pi, sin
from pathlib import Path
import random
import sys

from creature_shapes import Parts, axial, export, limb, loft, lump, scute

OUT = Path(__file__).resolve().parents[1] / "crates/game/assets/models/borer.glb"

# Linear colour, metallic, roughness.
MATERIALS = {
    "crust": ((0.235, 0.208, 0.168), 0.05, 0.78),
    "rubble": ((0.33, 0.31, 0.275), 0.0, 0.88),
    "clay": ((0.115, 0.057, 0.036), 0.0, 0.66),
    "alloy": ((0.47, 0.285, 0.105), 0.55, 0.38),
    "gullet": ((0.012, 0.006, 0.005), 0.0, 0.9),
}


def body():
    parts = Parts()
    add, pair = parts.add, parts.pair

    # A swollen soft body, held off the ground.
    add("torso", "belly", "clay", axial([
        (-0.49, 0, -0.17, 0.035, 0.03), (-0.44, 0, -0.145, 0.115, 0.10), (-0.32, 0, -0.10, 0.195, 0.165),
        (-0.15, 0, -0.065, 0.235, 0.205), (0.03, 0, -0.05, 0.245, 0.215), (0.17, 0, -0.045, 0.215, 0.195),
        (0.27, 0, -0.05, 0.165, 0.155), (0.31, 0, -0.05, 0.12, 0.12)]))
    # Five plates lap towards the tail. The first is the collar behind the head.
    plates = [
        (0.30, 0.045, 0.318, 0.306), (0.115, -0.105, 0.297, 0.278), (-0.045, -0.235, 0.27, 0.248),
        (-0.18, -0.355, 0.232, 0.208), (-0.30, -0.475, 0.176, 0.16),
    ]
    for i, (z0, z1, w, h) in enumerate(plates):
        y = -0.055 - 0.022*i
        add("torso", f"scute{i + 1}", "crust", scute(z0, z1, [
            (0., 0.80*w, 0.79*h), (0.12, 0.92*w, 0.92*h), (0.5, 0.985*w, 0.98*h),
            (0.86, 1.085*w, 1.10*h), (1., 1.08*w, 1.08*h)], y, 0.024))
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
    for z, r in ((0.335, 0.150), (0.365, 0.179), (0.405, 0.189), (0.428, 0.150), (0.425, 0.122), (0.36, 0.112)):
        lip.append([(r*cos(2*pi*i/24)*(1 + 0.095*cos(6*pi*i/12)), -0.06 + r*sin(2*pi*i/24)*(1 + 0.095*cos(6*pi*i/12)), z)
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


if __name__ == "__main__":
    export(Path(sys.argv[1]) if len(sys.argv) > 1 else OUT, "scripts/model_borer.py", MATERIALS, body())
