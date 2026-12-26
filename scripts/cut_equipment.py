#!/usr/bin/env python3
"""Cut the picked paintings in art/equipment into the sheets the game loads (Pillow, NumPy).

Run from anywhere: python3 scripts/cut_equipment.py
Each painting is a grid of items on flat magenta. The order here must match `Gear` and
`figure` in crates/game/src/symbols.rs. Tests there check the sizes and the empty gutters.
"""
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageOps
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "art/equipment"
OUT = ROOT / "crates/game/assets/ui"
GUTTER = 2
OUTLINE = 233  # Height an empty slot's shape is drawn at, before it is fitted to its cell.

# Painting, columns, rows, cell, and how much of the game's cell the item may fill.
ITEMS = [
    ("guns-v1-agy.jpg", 2, 2, 0, 0.94),  # Carbine
    ("guns-v1-agy.jpg", 2, 2, 1, 1.0),  # MarksmanRifle
    ("cells-v1-agy.jpg", 2, 1, 0, 0.94),  # CellCarbine
    ("range-v1-agy.jpg", 3, 3, 0, 0.94),  # Shotgun
    ("friends-v2-local.png", 3, 3, 0, 1.0),  # HeavyGun
    ("secrets-v1-local.png", 4, 2, 3, 0.98),  # GarrisonRifle
    ("kit-v1-agy.jpg", 4, 2, 4, 0.9),  # Knife
    ("kit-v1-agy.jpg", 4, 2, 5, 0.92),  # Baton
    ("guns-v1-agy.jpg", 2, 2, 2, 0.6),  # Pistol
    ("guns-v1-agy.jpg", 2, 2, 3, 0.94),  # SuppressedPistol
    ("range-v1-agy.jpg", 3, 3, 1, 0.96),  # Hammer
    ("range-v1-agy.jpg", 3, 3, 2, 0.88),  # Loudhailer
    ("friends-v2-local.png", 3, 3, 1, 0.94),  # RiotShield
    ("friends-v2-local.png", 3, 3, 2, 0.72),  # SedativePistol
    ("armour-v1-agy.jpg", 3, 2, 0, 0.96),  # NoArmour
    ("armour-v1-agy.jpg", 3, 2, 1, 0.96),  # Vest
    ("armour-v1-agy.jpg", 3, 2, 2, 1.0),  # Plate
    ("armour-v1-agy.jpg", 3, 2, 3, 0.96),  # Composite
    ("armour-v1-agy.jpg", 3, 2, 4, 1.0),  # SealedSuit
    ("armour-v1-agy.jpg", 3, 2, 5, 1.0),  # BulwarkPlate
    ("range-v1-agy.jpg", 3, 3, 3, 1.0),  # WatchersCoat
    ("kit-v1-agy.jpg", 4, 2, 6, 0.8),  # EmptyBelt, drawn as an outline
    ("kit-v1-agy.jpg", 4, 2, 6, 0.8),  # SteamCanister
    ("kit-v1-agy.jpg", 4, 2, 7, 0.8),  # BreachingCharge
    ("cells-v1-agy.jpg", 2, 1, 1, 0.8),  # FieldStim
    ("range-v1-agy.jpg", 3, 3, 4, 0.8),  # FoamCanister
    ("range-v1-agy.jpg", 3, 3, 5, 0.8),  # FlashCanister
    ("range-v1-agy.jpg", 3, 3, 6, 0.88),  # DecoySpeaker
    ("range-v1-agy.jpg", 3, 3, 7, 0.84),  # SpareCell
    ("range-v1-agy.jpg", 3, 3, 8, 0.86),  # Tonic
    ("friends-v2-local.png", 3, 3, 3, 0.88),  # GagOrder
    ("friends-v2-local.png", 3, 3, 4, 0.8),  # GasCanister
    ("friends-v2-local.png", 3, 3, 5, 0.8),  # WaterCanister
    ("friends-v2-local.png", 3, 3, 6, 0.86),  # ShapedCharge
    ("friends-v2-local.png", 3, 3, 7, 0.84),  # WardingChalk
    ("secrets-v1-local.png", 4, 2, 0, 0.88),  # CrowdStunner
    ("secrets-v1-local.png", 4, 2, 1, 0.88),  # MainsKey
    ("secrets-v1-local.png", 4, 2, 2, 0.88),  # KeystoneCharge
    ("secrets-v1-local.png", 4, 2, 4, 0.88),  # MasterSeal
    ("secrets-v1-local.png", 4, 2, 5, 0.88),  # DaylightLamp
    ("secrets-v1-local.png", 4, 2, 6, 0.88),  # StandInProjector
    ("secrets-v1-local.png", 4, 2, 7, 0.88),  # Litany
    ("packs-v1-agy.jpg", 2, 1, 0, 0.9),  # EmptyBackpack, drawn as an outline
    ("packs-v1-agy.jpg", 2, 1, 0, 0.98),  # MedicalPack
    ("packs-v1-agy.jpg", 2, 1, 1, 1.0),  # Jammer
    ("friends-v2-local.png", 3, 3, 8, 0.94),  # SpotterDrone
    ("helmets-v1-local.png", 3, 2, 0, 0.96),  # StandardHelmet
    ("helmets-v1-local.png", 3, 2, 1, 0.96),  # RangeVisor
    ("helmets-v1-local.png", 3, 2, 2, 0.96),  # TunnelHelmet
    ("helmets-v1-local.png", 3, 2, 3, 0.96),  # FlashVisor
    ("helmets-v1-local.png", 3, 2, 4, 0.96),  # ListeningHeadset
    ("helmets-v1-local.png", 3, 2, 5, 0.96),  # ThermalVisor
]


# A row for each main weapon, a figure for each armour. The cell carbine, the
# shotgun and the heavy gun have no row of their own yet.
FIGURES = ["figures-carbine-v1-agy.jpg", "figures-rifle-v1-agy.jpg"]
ARMOURS = 6
SEALED_SUIT = 4  # The Watcher's coat has no figure yet, so it is this one dyed.
BARE_ARMS = {0, 1, 3}  # The shirt and the two vests.

# Every figure is painted in the standard helmet. The others are drawn over it, so this part of
# each cell in their sheet lands on `Head` in symbols.rs.
HELMETS = ("helmets-v1-local.png", 3, 2)
HEAD = (70, 24, 378, 304)


def keyed(name):
    """The painting with its magenta made transparent and taken out of the edges."""
    rgb = np.asarray(Image.open(ART / name).convert("RGB")).astype(float) / 255
    red, green, blue = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    spill = np.minimum(red, blue) - green
    alpha = 1 - np.clip((spill - 0.12) / 0.68, 0, 1)
    solid = np.maximum(alpha, 1e-3)[..., None]
    clean = np.clip((rgb - (1 - solid) * np.array([1.0, 0.0, 1.0])) / solid, 0, 1)
    # Compression smears the magenta over the outline, so no edge may stay pinker than grey.
    excess = np.clip(np.minimum(clean[..., 0], clean[..., 2]) - clean[..., 1], 0, 1)
    clean[..., 0] -= excess
    clean[..., 2] -= excess
    alpha[alpha < 0.06] = 0
    out = np.dstack([clean, alpha])
    return Image.fromarray((out * 255).round().astype("uint8"), "RGBA")


def sleeved(image):
    """Paint bare arms as navy sleeves, because one figure stands for every agent."""
    pixels = np.asarray(image).astype(float)
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    skin = (red > 120) & (red - green > 32) & (green - blue > 8) & (blue > 70)
    # Take in the soft rim between the skin and its outline.
    grown = np.asarray(Image.fromarray((skin * 255).astype("uint8")).filter(ImageFilter.MaxFilter(5))) > 0
    skin |= grown & (red - green > 14) & (green > blue)
    light = pixels[..., :3].mean(-1, keepdims=True) / 190
    pixels[..., :3] = np.where(skin[..., None], light * np.array([58.0, 70.0, 94.0]), pixels[..., :3])
    return Image.fromarray(np.clip(pixels, 0, 255).astype("uint8"), "RGBA")


def dyed(image):
    """The yellow suit as a dark green coat."""
    pixels = np.asarray(image).astype(float)
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    # The ivory gun and knee pads are far less yellow than the suit.
    cloth = (red - blue > 62) & (green > blue + 40)
    light = pixels[..., :3].mean(-1, keepdims=True) / 190
    pixels[..., :3] = np.where(cloth[..., None], light * np.array([72.0, 92.0, 82.0]), pixels[..., :3])
    return Image.fromarray(np.clip(pixels, 0, 255).astype("uint8"), "RGBA")


def cell(image, columns, rows, index):
    """One item, trimmed. It fails if the item runs into the next cell."""
    w, h = image.width / columns, image.height / rows
    x, y = index % columns, index // columns
    tile = image.crop(tuple(round(v) for v in (x * w, y * h, (x + 1) * w, (y + 1) * h)))
    solid = tile.getchannel("A").point(lambda a: 255 if a > 100 else 0)
    box = solid.getbbox()
    if box is None:
        raise SystemExit(f"cell {index} is empty")
    if box[0] == 0 or box[1] == 0 or box[2] == tile.width or box[3] == tile.height:
        raise SystemExit(f"the item in cell {index} touches the edge of its cell: {box}")
    return tile.crop((box[0] - 1, box[1] - 1, box[2] + 1, box[3] + 1))


def resized(image, size):
    """Premultiplied, so clear pixels do not darken or tint the edge."""
    return image.convert("RGBa").resize(size, Image.Resampling.LANCZOS).convert("RGBA")


def outline(image):
    """The item's shape as a faint line, for a slot with nothing in it."""
    # One size for every item, so the lines come out equally heavy.
    image = resized(image, (round(image.width * OUTLINE / image.height), OUTLINE))
    shape = image.getchannel("A").point(lambda a: 255 if a > 100 else 0)
    shape = ImageOps.expand(shape, 4)
    line = ImageChops.subtract(shape, shape.filter(ImageFilter.MinFilter(7)))
    out = Image.new("RGBA", line.size, (58, 70, 94, 0))
    out.putalpha(line.point(lambda a: a * 150 // 255))
    return out


def sheet(pictures, columns, size, path):
    """Each picture is an image and the share of the cell it may fill, centred."""
    rows = -(-len(pictures) // columns)
    step = tuple(v + 2 * GUTTER for v in size)
    out = Image.new("RGBA", (columns * step[0], rows * step[1]))
    for i, (image, fill) in enumerate(pictures):
        scale = min(size[0] / image.width, size[1] / image.height) * fill
        fitted = tuple(max(1, min(limit, round(v * scale))) for v, limit in zip(image.size, size))
        at = [(i % columns) * step[0], (i // columns) * step[1]]
        at = tuple(a + GUTTER + (s - f) // 2 for a, s, f in zip(at, size, fitted))
        out.paste(resized(image, fitted), at)
    out.save(path, optimize=True)
    print(f"{path.relative_to(ROOT)} {out.width} x {out.height}")


def figures(names, size, path):
    """Every figure at one scale, its feet on the floor of the cell and its helmet in the middle."""
    cut = []
    for name in names:
        image = keyed(name)
        mask = image.getchannel("A").point(lambda a: 255 if a > 100 else 0)
        solid = np.asarray(mask) > 0
        rows = np.flatnonzero(solid.any(1))
        # Helmets stand clear of each other where elbows and barrels may not. Each figure is
        # everything joined to its helmet.
        band = solid[rows[0] : rows[0] + (rows[-1] - rows[0]) // 10]
        columns = np.flatnonzero(band.any(0))
        helmets = np.split(columns, np.flatnonzero(np.diff(columns) > 1) + 1)
        helmets = [run for run in helmets if len(run) > 20]
        if len(helmets) != ARMOURS:
            raise SystemExit(f"{name} has {len(helmets)} figures, not {ARMOURS}")
        for armour, helmet in enumerate(helmets):
            middle = int(helmet[0] + helmet[-1]) // 2
            whole = mask.copy()
            ImageDraw.floodfill(whole, (middle, int(rows[0]) + len(band) // 2), 128)
            whole = whole.point(lambda v: 255 if v == 128 else 0)
            box = whole.getbbox()
            if any(box[0] <= run[0] and run[-1] < box[2] for run in helmets if run is not helmet):
                raise SystemExit(f"two figures touch in {name}")
            # A soft edge belongs to the figure it borders.
            near = whole.filter(ImageFilter.MaxFilter(5))
            alone = image.copy()
            alone.putalpha(ImageChops.multiply(image.getchannel("A"), near))
            alone = alone.crop(box)
            cut.append((sleeved(alone) if armour in BARE_ARMS else alone, middle - box[0]))
        suit, middle = cut[SEALED_SUIT - ARMOURS]
        cut.append((dyed(suit), middle))
    across = ARMOURS + 1
    step = tuple(v + 2 * GUTTER for v in size)
    out = Image.new("RGBA", (across * step[0], len(names) * step[1]))
    for i, (image, middle) in enumerate(cut):
        scale = size[1] / image.height
        fitted = (round(image.width * scale), size[1])
        shift = round(size[0] / 2 - middle * scale)
        if shift < 0 or shift + fitted[0] > size[0]:
            print(f"figure {i} is too wide to centre: moved to fit")
            shift = min(max(shift, 0), size[0] - fitted[0])
        if shift < 0:
            raise SystemExit(f"figure {i} is {fitted[0]} wide, more than its cell")
        x, y = (i % across) * step[0], (i // across) * step[1]
        out.paste(resized(image, fitted), (x + GUTTER + shift, y + GUTTER))
    out.save(path, optimize=True)
    print(f"{path.relative_to(ROOT)} {out.width} x {out.height}")


def heads(size, path):
    """Every helmet but the standard one, all at one scale and one height."""
    name, across, down = HELMETS
    image = keyed(name)
    w, h = image.width // across, image.height // down
    out = Image.new("RGBA", ((across * down - 1) * (size[0] + 2 * GUTTER), size[1] + 2 * GUTTER))
    for i in range(1, across * down):
        x, y = i % across * w, i // across * h
        head = image.crop((x + HEAD[0], y + HEAD[1], x + HEAD[2], y + HEAD[3]))
        out.paste(resized(head, size), ((i - 1) * (size[0] + 2 * GUTTER) + GUTTER, GUTTER))
    out.save(path, optimize=True)
    print(f"{path.relative_to(ROOT)} {out.width} x {out.height}")


def main():
    paintings = {name: keyed(name) for name in dict.fromkeys(entry[0] for entry in ITEMS)}
    pictures = [(cell(paintings[n], c, r, i), fill) for n, c, r, i, fill in ITEMS]
    for empty in (21, 42):
        pictures[empty] = (outline(pictures[empty][0]), pictures[empty][1])
    sheet(pictures, 4, (256, 192), OUT / "equipment.png")
    # The research list shows them at icon size, where the big sheet would shimmer.
    sheet(pictures, 4, (64, 48), OUT / "equipment-small.png")
    figures(FIGURES, (208, 384), OUT / "figure.png")
    heads((88, 80), OUT / "helmets.png")


if __name__ == "__main__":
    main()
