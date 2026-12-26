"""Compare a complete section registry or the strategic map in an offline gallery."""

import argparse
import datetime
import json
import math
import os
import platform
import shutil
from pathlib import Path
from statistics import median

from review_art import ROOT, WINDOW, build, check_frames, peak_mib, run

CITY = [
    "Overview",
    "Senate",
    "Wellspring",
    "Founders’ Reserve",
    "Conservancy",
    "Amarant",
    "Pax",
    "Panorama",
    "Skyward",
    "Caisson",
    "Dossier",
    "District conditions",
    "Night",
    "Daybreak",
]
WING = [
    "Deployment",
    "Reverse",
    "Floor up",
    "Revealed",
    "Reception",
    "Damaged",
    "Tile cursor",
]
PHASES = {
    "atlas-city-time": ["city", "trouble", "dusk"],
    "atlas-time": ["entry", "orbit", "overview"],
}
BUDGET = 1000 / 30


def modes(scope):
    return (
        ["atlas-city-time", "atlas-city"]
        if scope == "city"
        else ["atlas-time", "atlas", "atlas-detail", "atlas-preview"]
    )


def registry(lines, key):
    rows = []
    for line in lines:
        if line.startswith("wing|"):
            _, index, code, area, side, address, levels = line.split("|")
            if (
                int(index) != len(rows)
                or not all([code, area, address])
                or int(levels) < 1
                or side not in ("Front", "Service")
            ):
                raise ValueError(f"Invalid wing {line}")
            rows.append([code, area, side, address, int(levels)])
    if key:
        if len(rows) != 1 or rows[0][0].lower() != key.lower():
            raise ValueError("Wrong wing")
    else:
        # The Rust example independently checks the actual registry and both wings.
        areas = {r[1] for r in rows}
        if (
            len(areas) != 30
            or len(rows) != 60
            or len({r[0] for r in rows}) != len(rows)
            or {(r[1], r[2]) for r in rows}
            != {(area, side) for area in areas for side in ("Front", "Service")}
        ):
            raise ValueError("Incomplete section registry")
    return rows


def intervals(lines, phases, count):
    pixels = None
    values = []
    for line in lines:
        if line.startswith("intervals,"):
            _, index, phase, w, h, *raw = line.split(",")
            size = [int(w), int(h)]
            if min(size) <= 0 or pixels and pixels != size:
                raise ValueError("Window size changed")
            pixels = size
            ms = list(map(float, raw))
            row = len(values)
            if (
                int(index) != row // len(phases)
                or phase != phases[row % len(phases)]
                or len(ms) != 40
                or any(not math.isfinite(x) or x <= 0 for x in ms)
            ):
                raise ValueError("Bad interval row")
            values.append(ms)
    if len(values) != len(phases) * count:
        raise ValueError("Incomplete timing run")
    return pixels, values


def summary(ms):
    return [
        round(n, 2)
        for n in (median(ms), sorted(ms)[math.ceil(0.95 * len(ms)) - 1], max(ms))
    ] + [sum(n > BUDGET for n in ms), len(ms)]


def inspect(folder, scope, key):
    timed, *stills = modes(scope)
    for mode in modes(scope):
        stderr = (folder / (mode + ".err")).read_text()
        if "ERROR" in stderr or "panicked" in stderr:
            raise ValueError(f"Renderer errors in {mode}")
    log = (folder / (timed + ".log")).read_text().splitlines()
    rows = []
    if scope == "atlas":
        rows = registry(log, key)
        preview = (folder / "atlas-preview.log").read_text().splitlines()
        if [line for line in preview if line.startswith("scenario|")] != [
            f"scenario|{i}|{row[0]}" for i, row in enumerate(rows)
        ]:
            raise ValueError("Cursor captures use different locations")
        if registry((folder / "atlas.log").read_text().splitlines(), key) != rows:
            raise ValueError("Timing and picture locations differ")
    phases = PHASES[timed]
    pixels, values = intervals(log, phases, len(rows) or 1)
    rss = peak_mib((folder / (timed + ".err")).read_text())
    if rss <= 0:
        raise ValueError("Missing peak memory")
    for name in stills:
        count = {
            "atlas-city": len(CITY),
            "atlas": 4 * len(rows),
            "atlas-detail": 2 * len(rows),
            "atlas-preview": len(rows),
        }[name]
        check_frames(folder / name, count, WINDOW)
    return {
        "recipe": {
            "version": 1,
            "scope": scope,
            "rows": rows,
            "views": CITY if scope == "city" else WING,
            "size": list(WINDOW),
            "pixels": pixels,
            "phases": phases,
        },
        "rss": round(rss, 1),
        "stats": [summary(ms) for ms in values],
        "overall": summary([x for ms in values for x in ms]),
    }


def compare(folder, scope, key, recipe):
    saved = json.loads((folder / "atlas.json").read_text())
    actual = inspect(folder, scope, key)
    if actual != saved or actual["recipe"] != recipe:
        raise ValueError("Baseline recipe, timing or resolution does not match")
    return actual


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("scope", choices=("atlas", "city"))
    ap.add_argument("--key", help="one location key, e.g. Archives-service")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--binary", type=Path)
    ap.add_argument("--baseline", type=Path)
    ap.add_argument(
        "--from-captures",
        type=Path,
        help="import existing raw logs and numbered stills",
    )
    args = ap.parse_args()
    if args.key and args.scope == "city":
        ap.error("--key selects a tactical wing")
    if args.binary and args.from_captures:
        ap.error("select a binary or an existing capture")
    stamp = datetime.datetime.now(datetime.UTC).strftime("%Y%m%dT%H%M%S%fZ")
    folder = (args.out or ROOT / "playtests/art" / (stamp + "-" + args.scope)).resolve()
    folder.mkdir(parents=True, exist_ok=False)
    source = args.from_captures
    if source:
        inspect(source, args.scope, args.key)
        for mode in modes(args.scope):
            if mode not in PHASES:
                shutil.copytree(source / mode, folder / mode)
            for ext in (".err", ".log"):
                shutil.copyfile(source / (mode + ext), folder / (mode + ext))
    else:
        binary = args.binary.resolve() if args.binary else build()
        for mode in modes(args.scope):
            extra = [args.key] if args.key else []
            proc = run(
                binary,
                mode,
                folder / mode,
                *extra,
                timing=mode in PHASES,
                size=WINDOW,
                timeout=3600,
            )
            (folder / (mode + ".log")).write_text(proc.stdout)
            (folder / (mode + ".err")).write_text(proc.stderr)
    data = inspect(folder, args.scope, args.key)
    previous = None
    relative = None
    if args.baseline:
        previous = compare(args.baseline, args.scope, args.key, data["recipe"])
        relative = Path(os.path.relpath(args.baseline.resolve(), folder)).as_posix()
    payload = json.dumps(
        {"data": data, "previous": previous, "relative": relative}, ensure_ascii=False
    ).replace("<", r"\u003c")
    page = Path(__file__).with_suffix(".html").read_text().replace("__ATLAS__", payload)
    (folder / "index.html").write_text(page)
    (folder / "atlas.json").write_text(json.dumps(data, indent=2, ensure_ascii=False))
    print(
        platform.platform(), folder / "index.html", data["overall"], data["rss"], "MiB"
    )


if __name__ == "__main__":
    main()
