"""What the image tool (agy_image.py) needs:
the command line they start from and the record each keeps beside its image
(see art/concepts/README.md), and how they fail: a ToolError carries
an Exit, the status the command ends with, so a batch script branches on the
number rather than on the wording of a message.
"""
import argparse
import datetime
import enum
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent


class Exit(enum.IntEnum):
    """How an image tool ended. 1 is anything else (a crash, or a failure not classified here); 2 is argparse's."""
    OK = 0
    NO_IMAGE = 3         # the run ended without exactly one new image, for no reason given below
    MISSING_INPUT = 4    # an input image or the tool itself is not there
    EXISTS = 5           # the output or its record exists: choose a new versioned name
    TIMEOUT = 6          # the run took longer than --timeout
    CAPACITY = 7         # HTTP 503 / UNAVAILABLE: no capacity for the model now; retry in minutes
    QUOTA = 8            # HTTP 429 / RESOURCE_EXHAUSTED: the plan's quota is spent; retry after its reset


class ToolError(Exception):
    """A failure with the status the command should end with."""
    def __init__(self, exit, message):
        super().__init__(message)
        self.exit = Exit(exit)


def cli(main):
    """Run a tool's main(), turning a ToolError into its message and exit status."""
    try:
        main()
    except ToolError as e:
        print(e, file=sys.stderr)
        sys.exit(e.exit)


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def describe(path):
    with Image.open(path) as im:
        return {"width": im.width, "height": im.height, "format": im.format}


def rel(path):
    path = Path(path).resolve()
    return str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True).stdout.strip()


def parser(doc, output_help="where to save the image; the record goes beside it as .json"):
    """The prompt, the output and the --image pairs; each tool adds its own options."""
    ap = argparse.ArgumentParser(description=doc.split("\n\n")[0])
    ap.add_argument("prompt", type=Path, help="prompt file, sent verbatim")
    ap.add_argument("output", type=Path, help=output_help)
    ap.add_argument("--image", nargs=2, action="append", default=[], metavar=("PATH", "ROLE"),
                    help="an input image and its role, in order: Image 1, Image 2, ...")
    return ap


def refuse_existing(paths):
    for p in paths:
        if p.exists():
            raise ToolError(Exit.EXISTS, f"{rel(p)} exists; choose a new versioned name")


def copy_image(src, dest):
    """Keep a generated image without replacing a concurrently saved version."""
    with Path(src).open("rb") as source, Path(dest).open("xb") as target:
        shutil.copyfileobj(source, target)


def input_images(pairs):
    """The --image paths, resolved, each checked to exist."""
    images = [str(Path(p).resolve()) for p, _ in pairs]
    for p in images:
        if not Path(p).is_file():
            raise ToolError(Exit.MISSING_INPUT, f"no such image: {p}")
    return images


def started(generator):
    """The opening of a record."""
    return {
        "created": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "status": "generated study, not reviewed",
        "generator": generator,
    }


def sources(prompt_path, prompt, pairs):
    """The prompt and each input image with its role."""
    return {
        "prompt_file": rel(prompt_path), "prompt_sha256": sha256(prompt_path), "prompt": prompt,
        "inputs": [{"image": n, "path": rel(p), "role": role, "sha256": sha256(p), **describe(p)}
                   for n, (p, role) in enumerate(pairs, 1)],
    }


def repo():
    return {"commit": git("rev-parse", "HEAD"), "branch": git("branch", "--show-current"),
            "dirty": bool(git("status", "--porcelain"))}


def write(record, path):
    # Another run may have created this name since the preflight check.
    with path.open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(record, indent=2, ensure_ascii=False) + "\n")
    print(f"recorded {rel(path)}", file=sys.stderr)
