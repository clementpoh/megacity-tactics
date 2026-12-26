"""Amarant nursery. Reuse the vault's fanlight and the six petals on its flags."""

import itertools
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mesh import Model

TEAL, BRASS, IVORY = 0x165456, 0xFFC267, 0xFFF1CA


def case():
    m = Model("nursery-case")
    m.box((0, 0, 0.09), (1, 1, 0.18), 0xD4BD9F)
    m.box((0, 0, 0.75), (0.93, 0.93, 1.14), TEAL)
    for z, h, color in [(0.23, 0.14, TEAL), (1.02, 0.042, IVORY), (1.28, 0.076, TEAL)]:
        m.box((0, 0, z), (0.998, 0.998, h), color)
    m.box((0, 0, 1.331), (0.89, 0.89, 0.026), 0x3B9699)
    for i in range(4):
        a = i * pi / 2

        def at(x, y, d, a=a):
            return (cos(a) * x + sin(a) * d, -sin(a) * x + cos(a) * d, y)

        m.box(at(0.46, 0.76, 0.46), (0.072, 0.072, 1.06), IVORY)

        # The opaque pane and its inlay sit behind the moving reflection at .475.
        def pane(x, z, d=0.468):
            return at(x, z, d)

        def panel(x, y, w, h, depth, low, high):
            m.face(
                [
                    at(x - w, y - h, depth),
                    at(x - w, y + h, depth),
                    at(x + w, y + h, depth),
                    at(x + w, y - h, depth),
                ],
                [low, high, high, low],
            )

        panel(0, 0.66, 0.42, 0.34, 0.467, 0x062F39, 0x56C9BF)
        panel(0, 1.14, 0.42, 0.10, 0.47, 0x60BEC0, 0xD0F3DC)
        for sign in (-1, 1):
            panel(0.385 * sign, 0.66, 0.012, 0.34, 0.471, TEAL, BRASS)
            panel(0.29 * sign, 1.14, 0.012, 0.10, 0.472, IVORY, IVORY)
        for j in range(12):

            def fan(k, scale, d):
                t = pi * k / 12
                return pane(0.36 * cos(t) * scale, 0.33 + 0.49 * sin(t) * scale, d)

            m.face(
                [pane(0, 0.33), fan(j + 1, 1, 0.468), fan(j, 1, 0.468)],
                [TEAL, 0x88D9B8 if j % 2 else 0x35918E, 0x2C797C],
            )
            m.face(
                [
                    fan(j, 0.94, 0.47),
                    fan(j + 1, 0.94, 0.47),
                    fan(j + 1, 1, 0.47),
                    fan(j, 1, 0.47),
                ],
                BRASS,
            )
            m.face(
                [
                    fan(j, 0.13, 0.471),
                    fan(j + 0.18, 0.13, 0.471),
                    fan(j + 0.16, 1, 0.471),
                    fan(j, 1, 0.471),
                ],
                BRASS,
            )
            m.face(
                [pane(0, 0.33, 0.472), fan(j + 1, 0.26, 0.472), fan(j, 0.26, 0.472)],
                0xFFE6A0,
            )
        # Beads at the cold edge, each a flat diamond.
        for j in range(18):
            x = 0.041 * j - 0.35
            y = 0.95 - 0.012 * ((j * 7 + i) % 9)
            m.face(
                [
                    pane(x, 0.998, 0.472),
                    pane(x + 0.008, y, 0.472),
                    pane(x, y - 0.008, 0.472),
                    pane(x - 0.008, y, 0.472),
                ],
                [0x66B5AF, IVORY, 0xB4EAE1, 0x9DD5D1],
            )
        # Folded leaves under the lid radiate from the brass centre.
        for sign in (-1, 1):
            p = [
                at(x * sign, 1.3442, d)
                for x, d in [(0, 0.055), (0.175, 0.185), (0.18, 0.383), (0.035, 0.305)]
            ]
            m.face(p, [TEAL, 0x63CFC0, 0xBDFAD7, 0x7BE3C0], reverse=sign < 0)
        m.box(
            at(0, 1.35, 0.22),
            (0.026, 0.442, 0.012) if i % 2 == 0 else (0.442, 0.026, 0.012),
            BRASS,
        )
    return m


def plant(index):
    m = Model(f"nursery-leaves-{index}")
    long = index >= 2
    height = [0.84, 1.03, 0.45, 0.55][index]
    up = Vector((0, 0, 1))
    for x in [-0.21, 0.21] if long else [0]:
        base = Vector((x, 0, 0.533 if long else 0.46))
        for j in range(12):
            a = j * 2.4 + index * 0.72 + x * 4
            reach = (0.232 if long else 0.432) * (1 - (j % 4) * 0.166)
            length = height * (0.49 + 0.14 * (j % 4))
            along = Vector((cos(a), sin(a), 0))
            across = Vector((-sin(a), cos(a), 0))
            ridge = []
            for t, w in [(0, 0), (0.35, 0.225), (0.72, 0.304), (1, 0)]:
                p = base + along * (reach * t) + up * (length * t * (2.3 - 1.53 * t))
                side = reach * w
                ridge.append(
                    [
                        p + across * (k * side) - up * (abs(k) * side * 0.46)
                        for k in (-1, 0, 1)
                    ]
                )
            light = [0xA8DD58, 0x55C695, 0xC8E767][(j + index) % 3]
            for row, (start, end) in enumerate(itertools.pairwise(ridge)):
                for k in (0, 1):
                    pts = [start[k], end[k], end[k + 1], start[k + 1]]
                    colors = [0x0D473A, 0x207557, light, 0x559640]
                    if k:
                        colors.reverse()
                    if row == 0:
                        pts, colors = pts[:3], [0x112F27, *colors[1:3]]
                    elif row == 2:
                        pts, colors = (
                            [pts[0], pts[1], pts[3]],
                            [colors[0], light, colors[3]],
                        )
                    m.face(pts, colors)
                    m.face(pts, 0x195341, reverse=True)
        if index % 2:
            continue
        for j in range(3):
            a = j * tau / 3
            tip = (
                base + Vector((cos(a) * 0.17, sin(a) * 0.17, 0.88 + 0.085 * j)) * height
            )
            m.rod(base, tip, 0.011, 0x428053, 4)
            for k in range(6):
                angle = k * tau / 6 + j
                u = Vector((cos(angle), sin(angle), 0)) * height * 0.149
                v = Vector((-u.y, u.x, 0))
                pts = [
                    tip,
                    tip + 0.65 * u - 0.435 * v + up * 0.018,
                    tip + u + up * 0.06,
                    tip + 0.65 * u + 0.435 * v + up * 0.018,
                ]
                shade = 0xBA2257 if not long else 0xEA611C
                m.face(pts, [0xFFE05D, shade, 0xFFE2B2 if long else 0xFF89A0, shade])
                m.face(pts, shade, reverse=True)
            m.box(tip + up * 0.021, (0.05, 0.05, 0.04), 0xFFBF37)
    return m


if __name__ == "__main__":
    bpy.ops.wm.read_factory_settings(use_empty=True)
    dest = Path(sys.argv[sys.argv.index("--") + 1])
    case().export(dest, 1000)
    for index in range(4):
        plant(index).export(dest, [600, 480, 1200, 960][index])
