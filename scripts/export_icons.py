#!/usr/bin/env python3
"""Export the interface artwork in art/ui to the PNGs the game loads.

Run from anywhere: python3 scripts/export_icons.py
Needs Chrome or Chromium, because the symbols are cut out with SVG masks. Set CHROME
if the browser is not in a usual place.
"""

import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
import zlib

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates/game/assets"
BROWSERS = [
    os.environ.get("CHROME"),
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/opt/pw-browsers/chromium",
    "google-chrome",
    "chromium",
]
# Source, output and whether the game tints it (a white mask) or shows its own colours.
SHEETS = [
    ("tactical.svg", "ui/tactical.png", True),
    ("symbols.svg", "ui/symbols.png", True),
    ("crests.svg", "ui/crests.png", False),
    ("crews.svg", "ui/crews.png", False),
    ("commendations.svg", "ui/commendations.png", False),
    ("deadeye.svg", "knacks/deadeye.png", True),
    ("breacher.svg", "knacks/breacher.png", True),
    ("quiet-hands.svg", "knacks/quiet-hands.png", True),
    ("knifework.svg", "knacks/knifework.png", True),
    ("bouncer.svg", "knacks/bouncer.png", True),
    ("steady.svg", "knacks/steady.png", True),
    ("bearer.svg", "knacks/bearer.png", True),
    ("breakfall.svg", "knacks/breakfall.png", True),
    ("borrowed-eyes.svg", "knacks/borrowed-eyes.png", True),
    ("after-you.svg", "knacks/after-you.png", True),
    ("guardian.svg", "knacks/guardian.png", True),
    ("judo.svg", "knacks/judo.png", True),
    ("load-bearer.svg", "knacks/load-bearer.png", True),
    ("discretion.svg", "knacks/discretion.png", True),
    ("scrambler.svg", "knacks/scrambler.png", True),
    ("press-liaison.svg", "knacks/press-liaison.png", True),
    ("catfoot.svg", "knacks/catfoot.png", True),
    ("slipstream.svg", "knacks/slipstream.png", True),
    ("sidestep.svg", "knacks/sidestep.png", True),
    ("firemans-lift.svg", "knacks/firemans-lift.png", True),
    ("relay.svg", "knacks/relay.png", True),
    ("second-pair-of-hands.svg", "knacks/second-pair-of-hands.png", True),
    ("last-one-out.svg", "knacks/last-one-out.png", True),
    ("stay-with-me.svg", "knacks/stay-with-me.png", True),
    ("plumber.svg", "knacks/plumber.png", True),
    ("live-wire.svg", "knacks/live-wire.png", True),
    ("doorman.svg", "knacks/doorman.png", True),
    ("furniture-mover.svg", "knacks/furniture-mover.png", True),
    ("locksmith.svg", "knacks/locksmith.png", True),
    ("improviser.svg", "knacks/improviser.png", True),
    ("familiar-face.svg", "knacks/familiar-face.png", True),
    ("traffic-warden.svg", "knacks/traffic-warden.png", True),
    ("steady-voice.svg", "knacks/steady-voice.png", True),
    ("follow-through.svg", "knacks/follow-through.png", True),
    ("wrestler.svg", "knacks/wrestler.png", True),
    ("counterweight.svg", "knacks/counterweight.png", True),
    ("opportunist.svg", "knacks/opportunist.png", True),
    ("water-reader.svg", "knacks/water-reader.png", True),
    ("cold-reader.svg", "knacks/cold-reader.png", True),
    ("heat-sense.svg", "knacks/heat-sense.png", True),
    ("matador.svg", "knacks/matador.png", True),
    ("undertow.svg", "knacks/undertow.png", True),
    ("bad-feeling.svg", "knacks/bad-feeling.png", True),
    ("deja-vu.svg", "knacks/deja-vu.png", True),
    ("leapfrog.svg", "knacks/leapfrog.png", True),
    ("old-routine.svg", "knacks/old-routine.png", True),
    ("i-owe-you.svg", "knacks/i-owe-you.png", True),
    ("double-act.svg", "knacks/double-act.png", True),
    ("without-a-word.svg", "knacks/without-a-word.png", True),
]


def browser():
    for name in filter(None, BROWSERS):
        if found := shutil.which(name):
            return found
    raise SystemExit("No Chrome or Chromium found. Set CHROME to its path.")


def read_png(data):
    """Return width, height and RGBA rows of an 8-bit, non-interlaced PNG."""
    at, body = 8, b""
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at : at + 8])
        chunk = data[at + 8 : at + 8 + size]
        if kind == b"IHDR":
            width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
        elif kind == b"IDAT":
            body += chunk
        at += size + 12
    if (depth, colour, interlace) != (8, 6, 0):
        raise SystemExit("The browser did not write a transparent 8-bit PNG.")
    raw, stride, rows = zlib.decompress(body), width * 4, []
    above = bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        mode, row = raw[start], bytearray(raw[start + 1 : start + 1 + stride])
        for x in range(stride):
            left = row[x - 4] if x >= 4 else 0
            up, corner = above[x], above[x - 4] if x >= 4 else 0
            guess = left + up - corner
            paeth = min((left, up, corner), key=lambda v: abs(guess - v))
            row[x] = (row[x] + (0, left, up, (left + up) // 2, paeth)[mode]) & 255
        rows.append(row)
        above = row
    return width, height, rows


def write_png(path, width, height, rows):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    raw = b"".join(b"\0" + bytes(row) for row in rows)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def render(chrome, svg, folder):
    width, height = map(int, re.search(r'width="(\d+)" height="(\d+)"', svg).groups())
    page, shot = folder / "page.html", folder / "page.png"
    page.write_text(f'<body style="margin:0;overflow:hidden">{svg}</body>')
    # Headless windows can be shorter than asked, so leave room and crop.
    subprocess.run(
        [chrome, "--headless", "--no-sandbox", "--disable-gpu", "--hide-scrollbars",
         "--force-device-scale-factor=1", "--default-background-color=00000000",
         f"--user-data-dir={folder / 'profile'}", f"--screenshot={shot}",
         f"--window-size={max(width, 600)},{height + 200}", page.as_uri()],
        check=True, capture_output=True, timeout=60,
    )
    _, _, rows = read_png(shot.read_bytes())
    return width, height, [row[: width * 4] for row in rows[:height]]


def main():
    chrome = browser()
    for source, target, mask in SHEETS:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            svg = (ROOT / "art/ui" / source).read_text()
            width, height, rows = render(chrome, svg, Path(folder))
        for row in rows if mask else []:
            # Stay white at zero alpha, so linear filtering has no dark fringe.
            for x in range(0, len(row), 4):
                row[x : x + 3] = b"\xff\xff\xff"
        write_png(ASSETS / target, width, height, rows)
        print(f"{source} -> {target} ({width} x {height})")


if __name__ == "__main__":
    main()
