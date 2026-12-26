#!/usr/bin/env python3
"""Rebuild the Catalogue's and the case files' pictures from the reviewed concept paintings (Pillow).

The VIGIL mark in art/catalogue comes from art/ui/crests.svg.
"""
from pathlib import Path

from PIL import Image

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
    ("borer", "concepts/creatures/borer-v1-agy.jpg", 0.0, 0.0, 1.0),
    ("husk", "concepts/creatures/husk-v1-agy.jpg", 0.0, 0.0, 1.0),
    ("murmuration", "concepts/murmurations-v1-agy.jpg", 0.245, 0.165, 0.22),
    ("carbine", "equipment/daybook-guns-v1-agy.jpg", 0.0050, 0.0050, 0.49),
    ("marksman-rifle", "equipment/daybook-guns-v1-agy.jpg", 0.5050, 0.0050, 0.49),
    ("pistol", "equipment/daybook-guns-v1-agy.jpg", 0.0050, 0.5050, 0.49),
    ("suppressed-pistol", "equipment/daybook-guns-v1-agy.jpg", 0.5050, 0.5050, 0.49),
    # These four have torn paper edges, so the square stays inside them.
    ("knife", "equipment/daybook-tools-v1-agy.jpg", 0.0360, 0.0360, 0.434),
    ("baton", "equipment/daybook-tools-v1-agy.jpg", 0.5320, 0.0360, 0.434),
    ("steam-canister", "equipment/daybook-tools-v1-agy.jpg", 0.0360, 0.5350, 0.434),
    ("breaching-charge", "equipment/daybook-tools-v1-agy.jpg", 0.5320, 0.5350, 0.434),
    ("vest", "equipment/daybook-armour-v1-agy.jpg", 0.3373, 0.0040, 0.3253),
    ("plate", "equipment/daybook-armour-v1-agy.jpg", 0.6707, 0.0040, 0.3253),
    ("composite-vest", "equipment/daybook-armour-v1-agy.jpg", 0.0040, 0.3373, 0.3253),
    ("sealed-suit", "equipment/daybook-armour-v1-agy.jpg", 0.3373, 0.3373, 0.3253),
    ("bulwark-plate", "equipment/daybook-armour-v1-agy.jpg", 0.6707, 0.3373, 0.3253),
    ("water", "concepts/daybook/hazards-v1-agy.jpg", 0.0217, 0.0217, 0.29),
    ("live-water", "concepts/daybook/hazards-v1-agy.jpg", 0.3550, 0.0217, 0.29),
    ("fire", "concepts/daybook/hazards-v1-agy.jpg", 0.6883, 0.0217, 0.29),
    ("steam", "concepts/daybook/hazards-v1-agy.jpg", 0.0217, 0.3550, 0.29),
    ("oil", "concepts/daybook/hazards-v1-agy.jpg", 0.3550, 0.3550, 0.29),
    ("foam", "concepts/daybook/hazards-v1-agy.jpg", 0.6883, 0.3550, 0.29),
    ("gas", "concepts/daybook/hazards-v1-agy.jpg", 0.0217, 0.6883, 0.29),
    ("daymark", "concepts/calyx-eve-v3-local.png", 0.4375, 0.0, 0.5625),
    ("canopy", "concepts/calyx-eve-v3-local.png", 0.09, 0.0, 0.40),
    ("enclaves", "concepts/calyx-eve-v3-local.png", 0.14, 0.10, 0.25),
    ("hub", "concepts/hq-hub-v1-agy.jpg", 0.22, 0.0, 0.5625),
    ("reservoir", "concepts/daybook/city-life-v1-agy.jpg", 0.0117, 0.0117, 0.31),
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
    ("caisson", "concepts/caisson-depths/halls-v1-agy.jpg", 0.13, 0.03, 0.50),
    ("agents", "portraits/founders-v1-agy.jpg", 0.0, 0.0, 0.6667),
    ("squad-ready", "concepts/daybook/city-life-v1-agy.jpg", 0.6783, 0.0117, 0.31),
    ("street", "concepts/daybook/hazards-v1-agy.jpg", 0.6883, 0.6883, 0.29),
    ("vigil", "catalogue/vigil.png", 0.0, 0.0, 1.0),
    ("evenhand", "concepts/armed-groups/evenhand-branch-v1-agy.jpg", 0.2530, 0.0335, 0.4762),
    ("tallymen", "concepts/armed-groups/lineup-v1-agy.jpg", 0.0000, 0.1230, 0.22),
    ("sumpers", "concepts/armed-groups/lineup-v1-agy.jpg", 0.1935, 0.1230, 0.22),
    ("ferrymen", "concepts/armed-groups/lineup-v1-agy.jpg", 0.3772, 0.1230, 0.22),
    ("quiet-hours", "concepts/armed-groups/lineup-v1-agy.jpg", 0.5915, 0.1230, 0.22),
    ("old-garrison", "concepts/armed-groups/lineup-v1-agy.jpg", 0.7917, 0.1230, 0.22),
    ("expose", "concepts/daybook/city-life-v1-agy.jpg", 0.0117, 0.3450, 0.31),
    ("inquiry", "concepts/daybook/city-life-v1-agy.jpg", 0.3450, 0.3450, 0.31),
    ("laboratory", "concepts/vigil/restored-v1-agy.jpg", 0.17, 0.362, 0.19),
    ("returnees", "concepts/caisson/interrupted-shift-v1-agy.jpg", 0.05, 0.03, 0.53),
    ("residents", "concepts/morning-shift/residents-v1-agy.jpg", 0.21, 0.08, 0.46),
    ("faction-staff", "concepts/morning-shift/faction-staff-v1-agy.jpg", 0.42, 0.06, 0.47),
    ("contracts", "concepts/morning-shift/tactical-cutaway-v1-agy.jpg", 0.22, 0.0, 0.5625),
    ("ground", "concepts/daybook/city-life-v1-agy.jpg", 0.3450, 0.0117, 0.31),
    ("reports", "concepts/daybook/hazards-v1-agy.jpg", 0.3550, 0.6883, 0.29),
]

# Paintings of places for the case files, and how much of the width to trim as a paper border.
PLACES_OUT = ROOT / "crates/game/assets/places"
PLACES = [
    ("banking", "reserve/banking-v1-agy.jpg", 0),
    ("offices", "reserve/offices-v1-agy.jpg", 0),
    ("vault", "reserve/vault-v1-agy.jpg", 0),
    ("control", "wellspring/control-v1-agy.jpg", 0),
    ("substation", "wellspring/substation-v1-agy.jpg", 0),
    ("reservoir", "waterworks/reservoir-v1-agy.jpg", 0),
    ("treatment", "waterworks/treatment-v1-agy.jpg", 0),
    ("halls", "caisson-depths/halls-v1-agy.jpg", 0.03),
    ("tunnels", "caisson/descent-v1-agy.jpg", 0),
    ("factory", "factory/line-v1-agy.jpg", 0),
    ("hospital", "east-ward/gallery-v1-agy.jpg", 0),
    ("residence", "east-apartments/landing-v1-agy.jpg", 0),
    ("market", "pump-street/morning-v1-agy.jpg", 0.04),
]


def place(name, source, trim):
    with Image.open(ART / "concepts" / source) as image:
        w, h = image.size
        image = image.convert("RGB").crop(
            tuple(round(v) for v in (w * trim, h * trim, w * (1 - trim), h * (1 - trim)))
        )
    image = image.resize((640, 360), Image.Resampling.LANCZOS)
    image.quantize(256, method=Image.Quantize.MAXCOVERAGE).save(
        PLACES_OUT / f"{name}.png", optimize=True
    )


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
    tile = tile.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    # A palette keeps the whole set to a few megabytes.
    # The palette speckles the line-up's flat grey backdrop and dulls its patches of colour.
    if "lineup" not in source:
        tile = tile.quantize(256, method=Image.Quantize.MAXCOVERAGE)
    tile.save(OUT / f"{name}.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    for entry in CROPS:
        crop(*entry)
    PLACES_OUT.mkdir(exist_ok=True)
    for entry in PLACES:
        place(*entry)
