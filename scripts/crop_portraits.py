#!/usr/bin/env python3
"""Rebuild HQ and tactical portraits from the reviewed sheets (Pillow)."""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "art/portraits"
OUT = ROOT / "crates/game/assets/portraits"


def crop(filename, columns, names):
    with Image.open(SOURCE / filename) as image:
        width, height = image.width / columns, image.height / (len(names) // columns)
        # Leave the joins outside the crop, including the uneven lower row.
        side = round(min(width, height) * 0.94)
        for index, name in enumerate(names):
            if name is None:
                continue
            row, col = divmod(index, columns)
            x = round((col + 0.5) * width - side / 2)
            y = round((row + 0.5) * height - side / 2)
            icon = image.crop((x, y, x + side, y + side)).convert("RGB")
            icon.resize((96, 96), Image.Resampling.LANCZOS).save(OUT / f"{name}.png")


if __name__ == "__main__":
    crop("founders-v1-agy.jpg", 3, ["f001", "f002", "f003", "f004", "f005", "f006"])
    crop("recruits-a-v1-agy.jpg", 2, ["05", "06", "07", "08"])
    crop("recruits-b-v1-agy.jpg", 2, ["09", "10", "11", "12"])

    # The bareheaded retouch supersedes two cells in the original masters.
    crop("recruits-c-v1-agy.jpg", 3, ["13", "14", "15", None, "17", "18"])
    crop("recruits-d-v1-agy.jpg", 3, ["19", None, "21", "22", "23", "24"])
    crop("recruits-e-v1-agy.jpg", 3, ["25", "26", "27", "28", "29", "30"])
    crop("recruits-16-20-v2-local.png", 2, ["16", "20"])
    for sheet, first in [("f", 31), ("g", 37), ("h", 43)]:
        crop(f"recruits-{sheet}-v1-agy.jpg", 3, [str(i) for i in range(first, first + 6)])
