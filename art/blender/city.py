"""Civic metalwork and cloth. Coordinates follow hub.rs and landmarks.rs before rim rotation."""

import sys
from math import cos, sin, tau
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mesh import Model

GOLD, CREAM, INK = 0xFFC45D, 0xFFF4CB, 0x172E47


def pennant(m, x, d, top, w, length, dye, angle=0):
    """A folded, lined swallowtail with a bright seam and a shaded return."""

    def point(t, drop, fold=0):
        return (
            x + w * (t * cos(angle) + fold * sin(angle)),
            d + w * (fold * cos(angle) - t * sin(angle)),
            top - drop * length,
        )

    m.rod(point(-0.62, 0), point(0.62, 0), w * 0.055, GOLD)
    for s in (-1, 1):
        for a, b, fa, fb, tint in [(0, 0.41, 0.18, 0, dye), (0.41, 0.5, 0, 0.03, GOLD)]:
            pts = [
                point(s * a, 0),
                point(s * b, 0),
                point(s * b, 0.84 + 0.32 * b, fb),
                point(s * a, 0.84 + 0.32 * a, fa),
            ]
            m.face(pts, [tint, tint, tint, CREAM if not a else tint], s < 0)
            m.face(pts, tint, s > 0)


def wheel(m, x, d, h, radius, count, rim, face):
    def p(a, r):
        return (x + radius * r * sin(a), d, h + radius * r * cos(a))

    for j in range(count):
        a, b = tau * j / count, tau * (j + 1) / count
        m.rod(p(a, 1), p(b, 1), radius * 0.055, rim)
        if face:
            m.face([p(0, 0), p(b, 1), p(a, 1)], [CREAM, face, face], reverse=True)
        m.rod(p(a, 0.36), p(a, 0.94 if j % 2 == 0 else 0.65), radius * 0.025, rim)


def centre():
    m = Model("daymark-landmarks")
    # Senate. Keep the axial bays clear on all four sides.
    for i in range(20):
        if i % 5 in (1, 3):
            a = tau * (i + 0.5) / 20
            pennant(
                m,
                -1.94 + 1.35 * sin(a),
                0.63 + 1.35 * cos(a),
                4.13,
                0.29,
                1.06,
                0xA41238,
                a,
            )
    # Wellspring. Two annular rows of amber fins under the flowering crown.
    for j in range(12):
        a = tau * (j + 0.5) / 12

        def fin(r, h, a=a):
            return (r * sin(a), -1.7 + r * cos(a), h + 2.55)

        m.rod(fin(0.76, 1.81), fin(0.69, 3.52), 0.043, 0xFF9A1F)
        m.rod(fin(0.63, 4.5), fin(0.93, 5.18), 0.047, GOLD)
        m.rod(fin(0.93, 5.18), fin(0.62, 5.38), 0.033, CREAM)
    # Reserve's black bond ribbons and gilded keystone.
    for s in (-1, 1):
        pennant(m, 1.89 + s * 1.24, 1.60, 5.16, 0.55, 1.84, 0x171729)
    m.box((1.89, 1.69, 5.29), (0.23, 0.11, 0.34), GOLD)
    m.box((1.89, 1.76, 5.29), (0.11, 0.045, 0.21), INK)
    for s in (-1, 1):
        # Conservancy aqueduct. Repeated lapis standards above the arches.
        pennant(m, -10.4 + s * 1.42, -0.67, 3.08, 0.46, 1.73, 0x146FA6)
        for j in range(3):
            pennant(
                m,
                -10.4 + s * 2.49,
                -0.56 + 1.12 * j,
                2.58,
                0.59,
                1.26,
                0x146FA6,
                s * tau / 4,
            )
        # Pax. Inclined enamel panels follow the two sloping shoulders.
        x = -17.1 + s * 1.82
        for w, offset, color in [(0.59, 0, INK), (0.46, 0.018, 0x22437B)]:
            m.face(
                [
                    (x - w, -2.86 + offset, 1.12),
                    (x + w, -2.86 + offset, 1.12),
                    (x + w, -3.42 + offset, 2.74),
                    (x - w, -3.42 + offset, 2.74),
                ],
                color,
                reverse=True,
            )
        for j, c in enumerate((0xC57E48, 0xC5DFEE, GOLD)):
            m.box(
                (x, -2.84 - 0.095 * j, 1.31 + 0.27 * j),
                (0.54 + 0.12 * j, 0.11, 0.105),
                c,
            )
        # Amarant. A gilded fanlight in both glazed ends of the barrel.
        for j in range(1, 10):
            a = tau * j / 20
            m.rod(
                (10.5 + 2.32 * s, -2.1, 3.84),
                (10.5 + 2.32 * s, -2.1 + 1.39 * cos(a), 3.84 + 1.39 * sin(a)),
                0.031,
                GOLD,
            )
        pennant(m, 10.5 + 1.84 * s, -0.58, 3.85, 0.57, 1.47, 0x962356)
    wheel(m, 10.5, -0.55, 3.71, 0.44, 12, GOLD, 0x9C1858)
    # Panorama. Tapered turquoise braces stop below the moving displays.
    for h in (2.47, 4.89, 7.31):
        for j in range(8):
            a = tau * j / 8
            m.rod(
                (19.82 + 0.29 * sin(a), -5.36 + 0.29 * cos(a), h - 0.72),
                (19.82 + 1.18 * sin(a), -5.36 + 1.18 * cos(a), h + 0.33),
                0.061,
                0x35E2F5,
            )
    return m


def rim():
    m = Model("daymark-rim")
    # Skyward. Suspended brass orrery, open through to the ribs and canopy.
    wheel(m, 0, -52.8, 5.65, 2.23, 32, GOLD, None)
    wheel(m, 0, -52.8, 5.65, 0.78, 16, CREAM, 0x358AA0)
    for s in (-1, 1):
        m.rod((s * 1.58, -52.8, 7.23), (s * 1.7, -52.8, 9.06), 0.039, GOLD)
        for j in range(12):

            def lid(i, s=s):
                a = tau * i / 24
                return (3.86 * cos(a), -52.8, 5.65 + s * 1.24 * sin(a))

            m.rod(lid(j), lid(j + 1), 0.104, CREAM)
        # Three painted piles beneath the load line of each Caisson shift board.
        x = s * 2.22
        m.box((x, -52.039, -3.48), (0.58, 0.105, 1.56), INK)
        m.box((x, -51.96, -2.90), (0.64, 0.063, 0.17), GOLD)
        for i in (-1, 0, 1):
            m.box((x + i * 0.16, -51.96, -3.56), (0.096, 0.063, 0.91), 0xFFAB39)
    return m


if __name__ == "__main__":
    bpy.ops.wm.read_factory_settings(use_empty=True)
    dest = Path(sys.argv[sys.argv.index("--") + 1])
    centre().export(dest, 2200)
    rim().export(dest, 1600)
