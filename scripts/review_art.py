"""Capture a matched tactical art review and time the window separately."""

import argparse
import csv
import datetime
import json
import math
import os
import platform
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1]
SITES = {
    "glasshouse": ("amarant", "amarant", ["Walk", "Gallery", "Overview"]),
    "market": (
        "market",
        "market-live",
        ["Arcade", "Stalls", "Dial", "Overview", "Entrance", "Aisle"],
    ),
}
VIEWS = ("opening", "orbit", "revealed")
SIZE = (1440, 810)
WINDOW = (1280, 720)
MOVIES = {"orbit": 90, "break": 60}


def recipe(site):
    section, live, details = SITES[site]
    return {
        "version": 1,
        "site": site,
        "section": section,
        "live": live,
        "size": list(SIZE),
        "frames": [
            "Deployment",
            "Upper floors",
            "Entry floor",
            *details,
            "Intact",
            "Broken",
        ],
        "movies": MOVIES,
        "fps": 30,
        "window": list(WINDOW),
        "views": list(VIEWS),
        "samples": 120,
    }


def check_frames(folder, count, size=SIZE):
    files = [folder / f"{i:04}.png" for i in range(count)]
    if sorted(folder.glob("*.png")) != files:
        raise ValueError(f"{folder} needs {count} consecutive frames starting at 0000")
    for path in files:
        with path.open("rb") as stream:
            head = stream.read(24)
            stream.seek(-12, os.SEEK_END)
            end = stream.read()
        if (
            not head.startswith(b"\x89PNG\r\n\x1a\n")
            or struct.unpack(">II", head[16:]) != size
            or end[4:8] != b"IEND"
        ):
            raise ValueError(f"Incomplete frame or wrong resolution in {path}")
    return files


def parse_samples(output):
    rows = {key: [] for key in VIEWS}
    pixels = []
    for line in output.splitlines():
        if line.startswith("pixels,"):
            pixels.append([int(n) for n in line.split(",")[1:]])
        if line.startswith("sample,"):
            _, key, value = line.split(",")
            ms = float(value)
            if not math.isfinite(ms) or ms <= 0:
                raise ValueError("Invalid interval")
            rows[key].append(ms)
    if len(pixels) != len(VIEWS) or any(
        len(p) != 2 or min(p) <= 0 or p != pixels[0] for p in pixels
    ):
        raise ValueError("Missing window dimensions or window resized")
    if any(len(values) != 120 for values in rows.values()):
        raise ValueError("Expected 120 samples for each view")
    return pixels[0], rows


def peak_mib(stderr):
    mac = re.search(r"(\d+)\s+maximum resident set size", stderr)
    linux = re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", stderr)
    if mac:
        return int(mac[1]) / (1024 * 1024)
    if linux:
        return int(linux[1]) / 1024
    raise ValueError("Cannot read peak memory from /usr/bin/time")


def stats(runs):
    def middle(values):
        return round(median(values), 2)

    result = {"Peak RSS (MiB)": middle(r["rss"] for r in runs)}
    for key in VIEWS:
        result[key + " median (ms)"] = middle(median(r[key]) for r in runs)
        result[key + " p95 (ms)"] = middle(
            sorted(r[key])[math.ceil(0.95 * len(r[key])) - 1] for r in runs
        )
    intervals = [ms for r in runs for key in VIEWS for ms in r[key]]
    result["Worst frame (ms)"] = round(max(intervals), 2)
    result["Frames over 33.3 ms"] = sum(ms > 1000 / 30 for ms in intervals)
    return result


def saved_stats(path, count):
    """Recompute from the raw trace so a partial baseline cannot pass."""
    runs = [{key: [] for key in VIEWS} for _ in range(count)]
    with path.open(newline="") as stream:
        trace = csv.DictReader(stream)
        for run_id, sample in enumerate(runs, 1):
            for key in VIEWS:
                for frame in range(120):
                    row = next(trace, None)
                    if not row or (row["run"], row["view"], row["frame"]) != (
                        str(run_id),
                        key,
                        str(frame),
                    ):
                        raise ValueError(f"Incomplete or out-of-order trace in {path}")
                    rss, ms = float(row["peak_mib"]), float(row["interval_ms"])
                    if (
                        not all(math.isfinite(v) and v > 0 for v in (rss, ms))
                        or sample.setdefault("rss", rss) != rss
                    ):
                        raise ValueError(f"Invalid measurement in {path}")
                    sample[key].append(ms)
        if next(trace, None):
            raise ValueError(f"Extra timing samples in {path}")
    return stats(runs)


def build(example="calyx_landmarks_check"):
    subprocess.run(
        ["cargo", "build", "--locked", "--example", example],
        cwd=ROOT,
        check=True,
    )
    meta = subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version=1"], cwd=ROOT
    )
    return (
        Path(json.loads(meta)["target_directory"])
        / "debug/examples" / example
    )


def run(binary, mode, dest, *args, timing=False, size=SIZE, timeout=180):
    size = WINDOW if timing else size
    cmd = [binary, dest, *map(str, size), mode, *args]
    if timing:
        cmd = ["/usr/bin/time", "-l" if sys.platform == "darwin" else "-v", *cmd]
    print("Recording", mode, *args, flush=True)
    proc = subprocess.run(
        cmd,
        check=False,
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=timeout,
        env={**os.environ, "LC_ALL": "C"},
    )
    if proc.returncode or "ERROR" in proc.stderr:
        raise RuntimeError(f"{mode} failed\n{proc.stderr[-3000:]}")
    return proc


def measure(binary, folder, section):
    proc = run(binary, "profile-window", folder, section, timing=True)
    pixels, samples = parse_samples(proc.stdout)
    return {"pixels": pixels, "rss": peak_mib(proc.stderr), **samples}


def schedule(binaries, repeats):
    # Reverse the order on alternate pairs to balance warm-up and drift.
    for i in range(repeats):
        yield from binaries[::-1] if i % 2 else binaries


def capture(binary, folder, spec, runs):
    if any(r["pixels"] != runs[0]["pixels"] for r in runs):
        raise ValueError("Display scale changed during review")
    with (folder / "timing.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["run", "peak_mib", "view", "frame", "interval_ms"])
        for i, sample in enumerate(runs):
            for key in VIEWS:
                writer.writerows(
                    (i + 1, sample["rss"], key, n, ms)
                    for n, ms in enumerate(sample[key])
                )
    for mode in (spec["live"], spec["site"]):
        run(binary, mode, folder / mode)
    for name, count in MOVIES.items():
        with tempfile.TemporaryDirectory(dir=folder) as scratch:
            if name == "orbit":
                run(binary, name, scratch, spec["section"])
            else:
                run(binary, spec["site"] + "-break", scratch)
            check_frames(Path(scratch), count)
            subprocess.run(
                [
                    "ffmpeg",
                    "-v",
                    "error",
                    "-xerror",
                    "-framerate",
                    "30",
                    "-i",
                    f"{scratch}/%04d.png",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:v",
                    "libx264",
                    "-crf",
                    "17",
                    folder / f"{name}.mp4",
                ],
                check=True,
            )
    check_movies(folder)
    return {"runs": len(runs), "pixels": runs[0]["pixels"], "stats": stats(runs)}


def stills(folder, spec):
    return check_frames(folder / spec["live"], 3) + check_frames(
        folder / spec["site"], len(spec["frames"]) - 3
    )


def baseline(folder, spec):
    data = json.loads((folder / "review.json").read_text())
    if data["recipe"] != spec:
        raise ValueError("Baseline location, camera set or timing does not match")
    stills(folder, spec)
    check_movies(folder)
    data["stats"] = saved_stats(folder / "timing.csv", data["runs"])
    return data


def check_movies(folder):
    for name, expected in MOVIES.items():
        stream = json.loads(
            subprocess.check_output(
                [
                    "ffprobe",
                    "-v",
                    "error",
                    "-select_streams",
                    "v:0",
                    "-show_entries",
                    "stream=width,height,nb_frames,avg_frame_rate",
                    "-of",
                    "json",
                    folder / f"{name}.mp4",
                ]
            )
        )["streams"][0]
        if (
            int(stream["nb_frames"]) != expected
            or (stream["width"], stream["height"]) != SIZE
            or stream["avg_frame_rate"] != "30/1"
        ):
            raise ValueError("Mismatched baseline movie")


def publish(folder, data, previous=None, old=None):
    spec = data["recipe"]
    paths = stills(folder, spec)
    if old:
        (folder / "before").mkdir()
        for i, path in enumerate(stills(previous, spec)):
            shutil.copyfile(path, folder / f"before/{i}.png")
        for name in MOVIES:
            shutil.copyfile(previous / f"{name}.mp4", folder / f"before/{name}.mp4")
        shutil.copyfile(previous / "timing.csv", folder / "before/timing.csv")
        data["baseline"] = old["id"]
        data["previous_stats"] = old["stats"]
        data["changed"] = [
            path.read_bytes() != (folder / f"before/{i}.png").read_bytes()
            for i, path in enumerate(paths)
        ]
    payload = dict(data, paths=[str(p.relative_to(folder)) for p in paths])
    template = Path(__file__).with_name("review_art.html").read_text()
    (folder / "index.html").write_text(
        template.replace("__REVIEW__", json.dumps(payload).replace("<", "\\u003c"))
    )
    (folder / "verdict.md").write_text(
        "# Review\n\n## Improved\n\n## Regressed\n\n## Preserve\n\n## Decision and hardware tested\n"
    )
    (folder / "review.json").write_text(json.dumps(data, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("site", choices=SITES)
    parser.add_argument("--out", type=Path, help="new review directory")
    comparison = parser.add_mutually_exclusive_group()
    comparison.add_argument(
        "--alternate",
        type=Path,
        help="also capture this baseline binary with alternating timing runs",
    )
    comparison.add_argument(
        "--baseline", type=Path, help="previous complete review to compare"
    )
    parser.add_argument("--binary", type=Path, help="prebuilt capture example")
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("use at least one timing run")
    spec = recipe(args.site)
    stamp = datetime.datetime.now(datetime.UTC).strftime("%Y%m%dT%H%M%S%fZ")
    dest = args.out or ROOT / "playtests/art" / args.site / stamp
    if dest.exists():
        parser.error(f"review already exists at {dest}")
    old = baseline(args.baseline, spec) if args.baseline else None
    machine = [platform.system(), platform.machine(), platform.node()]
    if old and (old["machine"] != machine or old["runs"] != args.runs):
        parser.error("use the same machine and run count for a matched review")
    binary = args.binary.resolve() if args.binary else build()
    binaries = [binary]
    if args.alternate:
        binaries.insert(0, args.alternate.resolve())
        if binaries[0] == binary:
            parser.error("provide distinct baseline and current binaries")
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        folder = Path(tmp) / "review"
        folder.mkdir()
        samples = {b: [] for b in binaries}
        for b in schedule(binaries, args.runs):
            samples[b].append(measure(b, folder, spec["section"]))
        context = {
            "recipe": spec,
            "machine": machine,
            "id": stamp,
            "checkout": subprocess.check_output(
                ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
            ).strip(),
            "dirty": bool(
                subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT)
            ),
        }
        previous = args.baseline
        if args.alternate:
            previous = Path(tmp) / "original"
            previous.mkdir()
            ref = binaries[0]
            old = {
                **context,
                "id": stamp + "-original",
                "binary": ref.name,
                **capture(ref, previous, spec, samples[ref]),
            }
        info = capture(binary, folder, spec, samples[binary])
        if old and info["pixels"] != old["pixels"]:
            parser.error("baseline window has different physical dimensions")
        data = {
            **context,
            **info,
            "binary": binary.name,
            "alternating": bool(args.alternate),
        }
        publish(folder, data, previous, old)
        if old:
            (folder / "before/review.json").write_text(json.dumps(old, indent=2) + "\n")
        folder.rename(dest)
    print(dest.resolve() / "index.html", info["stats"])


if __name__ == "__main__":
    main()
