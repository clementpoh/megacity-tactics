#!/usr/bin/env python3
"""Build the Husk's two models: the starved animal, and the shell that walks on when it dies.

Run from anywhere: python3 scripts/model_husk.py
"""
from math import cos, pi, sin
from pathlib import Path
import sys

from creature_shapes import Parts, axial, export, limb, scute

OUT = Path(__file__).resolve().parents[1] / "crates/game/assets/models"

# Both models use the same two images.
IMAGES = ("husk-color.png", "husk-rough.png")
# Linear colour, metallic, roughness.
LIVING = {
    "hide": ((0.105, 0.098, 0.088), 0.0, 0.82),
    "bone": ((0.46, 0.40, 0.31), 0.0, 0.55),
    "horn": ((0.050, 0.040, 0.034), 0.0, 0.42),
}
SHELL = {
    "hide": ((0.155, 0.137, 0.108), 0.0, 0.92),
    "bone": ((0.56, 0.53, 0.47), 0.0, 0.7),
    "horn": ((0.13, 0.12, 0.11), 0.0, 0.7),
    "hollow": ((0.010, 0.009, 0.011), 0.0, 0.95),
}

# z, y of the spine, then the width and depth of the barrel under it.
BARREL = [
    (0.27, 0.135, 0.075, 0.10), (0.18, 0.15, 0.118, 0.20), (0.08, 0.145, 0.132, 0.225),
    (-0.03, 0.13, 0.122, 0.19), (-0.14, 0.125, 0.088, 0.125), (-0.24, 0.13, 0.090, 0.12),
    (-0.33, 0.115, 0.060, 0.09),
]


def rib(z, y, w, h):
    """One rib, from the spine round to an open tip under the belly."""
    rows = []
    for i in range(7):
        a = pi/2 - (0.06 + 0.80*i/6)*pi
        thin = 0.014 - 0.0011*i
        rows.append((w*cos(a), y - h/2 + (h/2)*sin(a), z + 0.022*sin(pi*i/6) - 0.004*i, thin, thin*1.35))
    return limb(rows, 8, 3)


def body(shell):
    parts = Parts()
    add, pair = parts.add, parts.pair
    if shell:
        # Nothing is left inside. A dry sheet of hide hangs from the spine over open ribs.
        for i, (z0, z1, w, h) in enumerate(((0.275, 0.10, 0.128, 0.125), (0.11, -0.05, 0.138, 0.13),
                                            (-0.04, -0.19, 0.112, 0.105), (-0.18, -0.34, 0.096, 0.095))):
            add("torso", f"sheet{i + 1}", "hide", scute(z0, z1, [
                (0., 0.90*w, 0.92*h), (0.5, w, h), (1., 0.96*w, 0.97*h)], 0.045 - 0.008*i, 0.009, 0.05*(i % 2)))
        add("torso", "hollow", "hollow", axial([
            (0.22, 0, 0.055, 0.05, 0.06), (0.08, 0, 0.045, 0.085, 0.085), (-0.10, 0, 0.055, 0.07, 0.06),
            (-0.28, 0, 0.06, 0.04, 0.04)]))
    else:
        add("torso", "barrel", "hide", axial([
            (z, 0, y - h/2, 0.96*w, 0.96*h/2) for z, y, w, h in sorted(BARREL)]))
        pair("torso", "shoulder", "hide", limb([
            (0.055, 0.165, 0.17, 0.03, 0.04), (0.105, 0.09, 0.185, 0.042, 0.062), (0.125, 0.02, 0.17, 0.035, 0.05)]))
        pair("torso", "haunch", "hide", limb([
            (0.05, 0.145, -0.25, 0.03, 0.045), (0.095, 0.08, -0.255, 0.045, 0.072), (0.115, 0.01, -0.265, 0.036, 0.05)]))
    for i in range(6):
        z = 0.215 - 0.056*i
        # Read the barrel's size between its rows.
        (za, ya, wa, ha), (zb, yb, wb, hb) = next(
            (a, b) for a, b in zip(BARREL, BARREL[1:]) if a[0] >= z >= b[0])
        t = (za - z)/(za - zb)
        y, w, h = ya + (yb - ya)*t, wa + (wb - wa)*t, ha + (hb - ha)*t
        pair("torso", f"rib{i + 1}", "bone" if shell else "hide", rib(z, y, (1.20 if shell else 1.05)*w, 1.06*h))
    for i in range(11):
        z = 0.25 - 0.056*i
        tall = 0.030 + (0.066 if shell else 0.048)*sin(pi*min(1., (i + 1.5)/7))
        y = 0.135 if i > 5 else 0.148
        add("torso", f"vertebra{i + 1}", "bone", limb([
            (0, y - 0.012, z, 0.018, 0.020), (0, y + 0.3*tall, z - 0.006, 0.015, 0.018),
            (0, y + tall, z - 0.022, 0.004, 0.006)], 8, 2))
    add("torso", "tail", "bone", limb([
        (0, 0.115, -0.31, 0.022, 0.022), (0, 0.075, -0.385, 0.017, 0.017), (0, 0.0, -0.43, 0.011, 0.011),
        (0, -0.07, -0.44, 0.003, 0.003)], 8))

    # The dead head hangs. The living one is carried high.
    fall = 0.15 if shell else 0.

    def drop(rows):
        return [(x, y - fall*min(1., max(0., (z - 0.20)/0.14)), z, w, d) for x, y, z, w, d in rows]
    add("head", "neck", "bone" if shell else "hide", limb(drop([
        (0, 0.10, 0.20, 0.052, 0.068), (0, 0.155, 0.26, 0.043, 0.058), (0, 0.225, 0.315, 0.036, 0.047),
        (0, 0.275, 0.35, 0.036, 0.040)]) if not shell else drop([
            (0, 0.12, 0.21, 0.020, 0.024), (0, 0.17, 0.27, 0.022, 0.026), (0, 0.24, 0.32, 0.020, 0.024),
            (0, 0.28, 0.35, 0.022, 0.024)])))
    y = 0.285 - fall
    # A long smooth skull. There are no sockets for eyes.
    add("head", "skull", "bone", axial([
        (0.305, 0, y - 0.004, 0.022, 0.026), (0.335, 0, y + 0.004, 0.056, 0.050), (0.375, 0, y, 0.058, 0.049),
        (0.425, 0, y - 0.020, 0.040, 0.034), (0.475, 0, y - 0.040, 0.029, 0.023), (0.50, 0, y - 0.050, 0.013, 0.012)], 18))
    gape = 0.055 if shell else 0.012
    pair("head", "jaw", "bone", limb([
        (0.040, y - 0.030, 0.350, 0.010, 0.016), (0.036, y - 0.052 - 0.5*gape, 0.395, 0.009, 0.013),
        (0.022, y - 0.062 - gape, 0.450, 0.007, 0.010), (0.004, y - 0.066 - 1.2*gape, 0.482, 0.005, 0.007)], 8))
    pair("head", "horn", "horn", limb([
        (0.034, y + 0.034, 0.330, 0.016, 0.018), (0.076, y + 0.087, 0.285, 0.019, 0.018),
        (0.128, y + 0.132, 0.215, 0.013, 0.014),
        (0.153, y + 0.136, 0.139, 0.007, 0.009), (0.145, y + 0.168, 0.105, 0.002, 0.003)], 8))
    for i in range(4):
        pair("head", f"tooth{i + 1}", "horn", limb([
            (0.030 - 0.004*i, y - 0.040 - 0.006*i, 0.415 + 0.020*i, 0.005, 0.006),
            (0.029 - 0.004*i, y - 0.068 - 0.004*i, 0.419 + 0.020*i, 0.001, 0.001)], 6, 1))

    # Long legs. The shell's are bare bone.
    flesh = "bone" if shell else "hide"
    k = 0.62 if shell else 1.
    pair("front_?", "arm", flesh, limb([
        (0.110, 0.075, 0.175, 0.034*k, 0.046*k), (0.128, -0.01, 0.150, 0.030*k, 0.040*k),
        (0.142, -0.115, 0.110, 0.021*k, 0.025*k)]))
    pair("front_?_lower", "shin", flesh, limb([
        (0.142, -0.095, 0.108, 0.021*k, 0.025*k), (0.147, -0.19, 0.140, 0.019*k, 0.021*k),
        (0.150, -0.33, 0.190, 0.014, 0.016)]))
    pair("front_?_lower", "elbow", "bone", limb([
        (0.143, -0.090, 0.112, 0.015, 0.016), (0.142, -0.105, 0.078, 0.013, 0.014), (0.141, -0.094, 0.052, 0.003, 0.004)], 8))
    pair("back_?", "thigh", flesh, limb([
        (0.100, 0.070, -0.250, 0.036*k, 0.054*k), (0.125, -0.02, -0.235, 0.032*k, 0.046*k),
        (0.145, -0.110, -0.215, 0.021*k, 0.026*k)]))
    pair("back_?_lower", "hock", flesh, limb([
        (0.145, -0.095, -0.212, 0.020*k, 0.024*k), (0.148, -0.165, -0.285, 0.016*k + 0.003, 0.019*k + 0.003),
        (0.150, -0.215, -0.330, 0.015, 0.018), (0.150, -0.33, -0.290, 0.012, 0.014)]))
    for limb_name, z in (("front", 0.19), ("back", -0.29)):
        for i, (dx, dz) in enumerate(((-0.042, 0.055), (0.0, 0.078), (0.042, 0.055))):
            pair(f"{limb_name}_?_foot", f"{limb_name}_toe{i + 1}", "horn", limb([
                (0.150, -0.320, z, 0.013, 0.014), (0.150 + 0.6*dx, -0.362, z + 0.6*dz, 0.012, 0.012),
                (0.150 + dx, -0.397, z + dz, 0.003, 0.003)], 8))
    return parts


if __name__ == "__main__":
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    export(folder / "husk.glb", "scripts/model_husk.py", LIVING, body(False), IMAGES)
    export(folder / "husk-shell.glb", "scripts/model_husk.py", SHELL, body(True), IMAGES)
