#!/usr/bin/env python3
"""Rebuild the Catalogue's pictures from the reviewed concept paintings (Pillow).

The carbine and the hazards have no painting yet. Their stills in art/catalogue come from
`cargo run --example calyx_landmarks_check -- <dir> 1000 1000 exhibits`, and with `spills`
in its place for fire, steam, oil, gas and foam. vigil.png there is the VIGIL mark from
art/ui/crests.svg.
"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "art"
OUT = ROOT / "crates/game/assets/catalogue"
SIZE = 384

# Name, source, then the left, top and side of a square, as fractions of the source width.
CROPS = [
    ("silt", "concepts/silt-v1-agy.jpg", 0.055, 0.115, 0.40),
    ("window", "concepts/window-single-eye-v1-local.png", 0.3335, 0.02, 0.333),
    ("stoker", "concepts/creatures/stoker-states-v1-agy.jpg", 0.008, 0.115, 0.335),
    ("bulwark", "concepts/creatures/bulwark-gold-v1-local.png", 0.07, 0.015, 0.545),
    ("vatborn", "concepts/creatures/vatborn-v1-agy.jpg", 0.635, 0.095, 0.415),
    ("carbine", "catalogue/carbine.jpg", 0.11, 0.02, 0.76),
    ("water", "catalogue/water.jpg", 0.0, 0.15, 0.85),
    ("live-water", "catalogue/live-water.jpg", 0.10, 0.20, 0.80),
    ("fire", "catalogue/fire.jpg", 0.05, 0.15, 0.85),
    ("steam", "catalogue/steam.jpg", 0.08, 0.15, 0.85),
    ("oil", "catalogue/oil.jpg", 0.0, 0.15, 0.85),
    ("foam", "catalogue/foam.jpg", 0.08, 0.15, 0.85),
    ("gas", "catalogue/gas.jpg", 0.0, 0.1, 0.85),
    ("daymark", "concepts/calyx-eve-v3-local.png", 0.4375, 0.0, 0.5625),
    ("canopy", "concepts/calyx-eve-v3-local.png", 0.09, 0.0, 0.40),
    ("enclaves", "concepts/calyx-eve-v3-local.png", 0.14, 0.10, 0.25),
    ("hub", "concepts/hq-hub-v1-agy.jpg", 0.22, 0.0, 0.5625),
    ("reservoir", "concepts/hq-corporate-v1-agy.jpg", 0.03, 0.0, 0.5625),
    ("terrace", "concepts/east-apartments/landing-v1-agy.jpg", 0.0, 0.0, 0.5625),
    ("market", "concepts/pump-street/morning-v1-agy.jpg", 0.36, 0.02, 0.52),
    ("undercity", "concepts/caisson/descent-v1-agy.jpg", 0.36, 0.0, 0.5625),
    ("founding-day", "concepts/morning-shift/lift-queue-v1-agy.jpg", 0.4375, 0.0, 0.5625),
    ("founding", "concepts/hq-margins-v2-agy.jpg", 0.0, 0.0, 0.5625),
    ("senate", "concepts/hq-hub-v1-agy.jpg", 0.12, 0.13, 0.37),
    ("wellspring", "concepts/hq-hub-v1-agy.jpg", 0.32, 0.02, 0.36),
    ("reserve", "concepts/hq-hub-v1-agy.jpg", 0.56, 0.16, 0.34),
    ("conservancy", "concepts/hq-gardens-v2-agy.jpg", 0.07, 0.06, 0.42),
    ("amarant", "concepts/hq-gardens-v2-agy.jpg", 0.55, 0.08, 0.40),
    ("pax", "concepts/hq-corporate-v1-agy.jpg", 0.05, 0.16, 0.40),
    ("panorama", "concepts/hq-corporate-v1-agy.jpg", 0.51, 0.01, 0.49),
    ("skyward", "concepts/hq-margins-v2-agy.jpg", 0.51, 0.0, 0.42),
    ("caisson", "concepts/hq-margins-v2-agy.jpg", 0.24, 0.3125, 0.25),
    ("agents", "portraits/founders-v1-agy.jpg", 0.0, 0.0, 0.6667),
    ("squad-ready", "concepts/caisson/tactical-cutaway-v1-agy.jpg", 0.13, 0.15, 0.40),
    ("street", "concepts/morning-shift/orchard-row-v1-agy.jpg", 0.02, 0.0, 0.5625),
    ("vigil", "catalogue/vigil.png", 0.0, 0.0, 1.0),
    ("expose", "concepts/morning-shift/faction-staff-v1-agy.jpg", 0.6448, 0.1116, 0.124),
    ("inquiry", "concepts/morning-shift/faction-staff-v1-agy.jpg", 0.3311, 0.0918, 0.1178),
    ("laboratory", "concepts/vigil/restored-v1-agy.jpg", 0.17, 0.362, 0.19),
    ("returnees", "concepts/caisson/interrupted-shift-v1-agy.jpg", 0.05, 0.03, 0.53),
    ("residents", "concepts/morning-shift/residents-v1-agy.jpg", 0.21, 0.08, 0.46),
    ("faction-staff", "concepts/morning-shift/faction-staff-v1-agy.jpg", 0.42, 0.06, 0.47),
    ("contracts", "concepts/morning-shift/tactical-cutaway-v1-agy.jpg", 0.22, 0.0, 0.5625),
    ("ground", "concepts/pump-street-v1-agy.jpg", 0.10, 0.0, 0.5625),
    ("reports", "concepts/pump-street/scale-v1-agy.jpg", 0.40, 0.03, 0.50),
]

# Neighbours to paint out of a group portrait, as outlines in fractions of the square.
COVER = {
    "expose": [
        [(0, 0.3), (0.06, 0.36), (0.1, 0.52), (0.112, 0.8), (0.112, 1), (0, 1)],
        [(1, 0.3), (0.93, 0.5), (0.89, 0.69), (0.898, 0.8), (0.911, 0.86), (0.93, 0.9), (0.958, 1), (1, 1)],
    ],
}


def cover(tile, image, x, outlines):
    """Fill each outline with the plain backdrop above everyone's heads."""
    n, up = tile.width, 4
    height = round(0.09 * image.width)
    clean = image.crop((x, 0, x + n, height))
    backdrop = Image.new("RGB", tile.size)
    for i, top in enumerate(range(0, n, height)):
        flip = clean.transpose(Image.Transpose.FLIP_TOP_BOTTOM) if i % 2 else clean
        backdrop.paste(flip, (0, top))
    mask = Image.new("L", (n * up, n * up))
    for outline in outlines:
        ImageDraw.Draw(mask).polygon([(a * n * up, b * n * up) for a, b in outline], fill=255)
    tile.paste(backdrop, (0, 0), mask.resize(tile.size, Image.Resampling.LANCZOS))


def crop(name, source, left, top, side):
    with Image.open(ART / source) as image:
        image = image.convert("RGB")
        x, y, n = (round(v * image.width) for v in (left, top, side))
        # Continue a plain studio backdrop where the square runs past the painting.
        spare = max(0, x + n - image.width)
        tile = Image.new("RGB", (n, n))
        tile.paste(image.crop((x, y, x + n - spare, y + n)))
        if spare:
            edge = tile.crop((n - spare - 1, 0, n - spare, n))
            tile.paste(edge.resize((spare, n)), (n - spare, 0))
        if name in COVER:
            cover(tile, image, x, COVER[name])
    tile = tile.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    # A palette keeps the whole set to a few megabytes.
    tile.quantize(256, method=Image.Quantize.MAXCOVERAGE).save(OUT / f"{name}.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    for entry in CROPS:
        crop(*entry)
