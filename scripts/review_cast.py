"""Matched cast portraits, real-time motion and separate crowded-window timings."""
import argparse
import json
import math
import os
from pathlib import Path
import statistics
import struct
import subprocess
import sys
import tempfile

from review_art import ROOT, build, peak_mib

VIEWS = ("deployment", "orbit")
REVEALS = ("witness", "aperture", "hollow")
SCENES = ("orchard", *REVEALS)
ENSEMBLE = ("silt", "bulwark", "vatborn", "stoker", "borer", "husk", "shell",
            "murmuration", "patrol", "tallymen", "sumpers", "ferrymen", "quiet-hours",
            "old-garrison", *REVEALS)
VERSION = 1


def stills(key):
    return (75, 90, 120, 150, 180) if key not in REVEALS else (75, 105, 150, 158, 168, 190, 208)


def read_trace(raw, log):
    lines = raw.strip().splitlines()
    if not lines:
        raise ValueError("No cast measurement")
    tag, w, h = lines[0].split(",")
    if tag != "pixels" or min(int(w), int(h)) <= 0 or len(lines) != 241:
        raise ValueError("Expected a window size and 240 samples")
    intervals = []
    for i, line in enumerate(lines[1:]):
        tag, view, value = line.split(",")
        ms = float(value)
        if (tag, view) != ("sample", VIEWS[i // 120]) or not math.isfinite(ms) or ms <= 0:
            raise ValueError(f"Invalid cast sample at {i}")
        intervals.append(ms)
    return dict(pixels=[int(w), int(h)], ms=intervals, rss=peak_mib(log))


def summarize(runs):
    pixels = runs[0]["pixels"]
    if any(r["pixels"] != pixels for r in runs):
        raise ValueError("Display size changed between runs")
    values = sorted(t for run in runs for t in run["ms"])
    return dict(pixels=pixels, count=len(values), median=round(statistics.median(values), 2),
                p95=round(values[math.ceil(.95*len(values))-1], 2), worst=round(max(values), 2),
                missed=sum(v > 1000/30 for v in values),
                rss=round(statistics.median(r["rss"] for r in runs), 1))


def validate(folder, data):
    if data["version"] != VERSION:
        raise ValueError("Cast camera recipe changed")
    for key in ENSEMBLE if data.get("ensemble") else SCENES:
        for i in stills(key):
            path = folder / f"{key}-{i:03}.png"
            with path.open("rb") as stream:
                head = stream.read(24)
                stream.seek(-12, os.SEEK_END)
                if (not head.startswith(b"\x89PNG\r\n\x1a\n")
                        or list(struct.unpack(">II", head[16:])) != data["pixels"]
                        or stream.read()[4:8] != b"IEND"):
                    raise ValueError(f"Incomplete or mismatched portrait {path}")
        if not (folder / f"{key}.mp4").stat().st_size:
            raise ValueError(f"Missing movie for {key}")


def encode(source, dest, key):
    # Film captures every other 60 Hz game frame. Pipe only those frames,
    # even if extra stills share this directory.
    with subprocess.Popen([
        "ffmpeg", "-v", "error", "-f", "image2pipe", "-framerate", "30", "-i", "-",
        "-vf", "scale=1280:720", "-c:v", "libx264", "-crf", "16", "-pix_fmt", "yuv420p",
        "-movflags", "+faststart", "-y", dest / f"{key}.mp4",
    ], stdin=subprocess.PIPE) as proc:
        for i in range(90, 210, 2):
            proc.stdin.write((source / f"{key}-{i:03}.png").read_bytes())
        proc.stdin.close()
        if proc.wait():
            raise RuntimeError(f"Cannot encode {key}")


def publish(folder, runs, baseline=None, ensemble=False):
    data = dict(version=VERSION, ensemble=ensemble, **summarize(runs))
    validate(folder, data)
    previous = None
    if baseline:
        previous = json.loads((baseline / "cast.json").read_text())
        if previous.get("ensemble", False) != ensemble:
            raise ValueError("Different casts")
        validate(baseline, previous)
        if previous["pixels"] != data["pixels"] or previous["count"] != data["count"]:
            raise ValueError("Different resolution or number of runs")
    (folder / "cast.json").write_text(json.dumps(data, indent=2))
    payload = dict(now=data, old=previous, base=os.path.relpath(baseline, folder) if baseline else ".",
                   shots={key: stills(key) for key in (ENSEMBLE if ensemble else SCENES)})
    page = Path(__file__).with_suffix(".html").read_text()
    (folder / "index.html").write_text(page.replace("/*DATA*/", json.dumps(payload).replace("<", "\\u003c")))
    print(folder / "index.html")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out", type=Path, required=True)
    cli.add_argument("--baseline", type=Path)
    cli.add_argument("--runs", type=int, default=3)
    cli.add_argument("--ensemble", action="store_true", help="creatures, crews and mixed street timing")
    cli.add_argument("--720p", dest="small", action="store_true", help="request 1280 by 720 physical pixels")
    cli.add_argument("--timing-only", action="store_true", help="save traces and metrics without photos or video")
    args = cli.parse_args()
    if args.timing_only and args.baseline:
        cli.error("Compare full reports with --baseline")
    if args.runs < 1:
        cli.error("At least one run is required")
    folder = args.out.resolve()
    folder.mkdir(parents=True, exist_ok=False)
    binary = build("field_art")

    def capture(dest, scene, *options):
        cmd = [binary, dest, "cast", scene, *options]
        if args.small:
            cmd.append("--720p")
        if "--time" in options:
            cmd = ["/usr/bin/time", "-l" if sys.platform == "darwin" else "-v", *cmd]
        result = subprocess.run(cmd, cwd=ROOT, text=True, capture_output=True, timeout=180,
                                env={**os.environ, "LC_ALL": "C", "BEVY_ASSET_ROOT": str(ROOT / "crates/game")})
        if result.returncode or "ERROR" in result.stderr:
            raise RuntimeError(f"{scene} failed\n{result.stderr[-3000:]}")
        return result

    runs = []
    for i in range(args.runs):
        result = capture(folder, "lineup" if args.ensemble else "orchard", "--time")
        (folder / f"run-{i}.csv").write_text(result.stdout)
        (folder / f"run-{i}.log").write_text(result.stderr)
        runs.append(read_trace(result.stdout, result.stderr))
    if args.timing_only:
        summary = dict(scene="lineup" if args.ensemble else "orchard", **summarize(runs))
        (folder / "timing.json").write_text(json.dumps(summary, indent=2))
        print(summary)
        return
    for key in ENSEMBLE if args.ensemble else SCENES:
        if key in SCENES:
            capture(folder, key)
        with tempfile.TemporaryDirectory() as tmp:
            capture(tmp, key, "--film")
            if key not in SCENES:
                for frame in stills(key):
                    name = f"{key}-{frame:03}.png"
                    (folder / name).write_bytes((Path(tmp) / name).read_bytes())
            encode(Path(tmp), folder, key)
    publish(folder, runs, args.baseline, args.ensemble)


if __name__ == "__main__":
    main()
