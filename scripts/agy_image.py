#!/usr/bin/env python3
"""Run one image generation or edit through the Antigravity CLI (`agy`, signed
in with a Google account, so it draws on that account's plan, not an API key),
and keep a record of it (see art/concepts/README.md):

    python3 scripts/agy_image.py PROMPT.txt OUT.png \\
        --image art/concepts/squad-sheet-v1-agy.jpg "appearance reference"

agy runs headless (`agy -p`) in an empty folder outside the repo, so it loads
no project files, and is asked to make exactly one generate_image call with
the prompt file verbatim and the input images in order (Image 1, Image 2,
...). Headless agy may not copy the image out itself, so the result is taken
from its conversation folder (~/.gemini/antigravity-cli/brain/<id>/): the one
image file that appeared there during the run, or the one agy names. If none
or several appeared, nothing is saved and the candidates are listed.

The image is saved exactly as agy made it, with the suffix its format calls
for. OUT.json is written beside it: the prompt, each input and its role, agy's
version and reply, whether the prompt was found verbatim in agy's
conversation files, the output size and the repository revision. Neither file
is ever overwritten.

Ends with an image_record.Exit status. When no image comes back, agy itself
still exits 0, so its output is read for the reason: QUOTA (8) for an HTTP 429,
the plan's image quota spent, with its reset time in the message; CAPACITY (7)
for an HTTP 503, no capacity for the model just now; otherwise NO_IMAGE (3).
TIMEOUT is 6, EXISTS 5, MISSING_INPUT 4. Needs Pillow (any Python with it installed). Each
call draws on the signed-in account's credit.
"""
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

import image_record
from image_record import Exit, ToolError, describe, rel, sha256

BRAIN = Path.home() / ".gemini" / "antigravity-cli" / "brain"
IMAGE_SUFFIXES = {".png", ".jpg", ".jpeg", ".webp"}
SUFFIX = {"PNG": ".png", "JPEG": ".jpg", "WEBP": ".webp"}
# What agy prints when the model refuses the call. A 429's message can also say "capacity" ("You have exhausted your
# capacity on this model"), so QUOTA is tested first. Taken from the messages agy gave in December 2026.
QUOTA = re.compile(r"HTTP 429|code 429|RESOURCE_EXHAUSTED|quota exceeded|exhausted your capacity", re.I)
CAPACITY = re.compile(r"HTTP 503|code 503|UNAVAILABLE|No capacity available", re.I)
RESET = re.compile(r"resets? after (\d+h)?(\d+m)?(\d+s)?")


def images_in(folder):
    if not folder.is_dir():
        return {}
    return {p: p.stat().st_mtime for p in folder.rglob("*") if p.is_file() and p.suffix.lower() in IMAGE_SUFFIXES}


def instruction(prompt, images):
    lines = ["Make exactly one generate_image call and nothing else. Read, write and run nothing, and do not rewrite the prompt."]
    if images:
        lines.append("Pass these images to it, in this order, as the images to edit or combine (Image 1 first): "
                     + json.dumps(images))
    lines += ["prompt: the text between <<<PROMPT and PROMPT>>>, verbatim, including its line breaks.",
              "<<<PROMPT", prompt.rstrip("\n"), "PROMPT>>>",
              "Then reply only with the path of the generated image."]
    return "\n".join(lines) + "\n"


def classify(text):
    """(Exit, reason) for a run that brought back no image, from agy's output."""
    if QUOTA.search(text):
        reset = next((m.group(0) for m in RESET.finditer(text) if any(m.groups())), None)
        return Exit.QUOTA, "the image quota is spent (HTTP 429)" + (f"; it {reset}" if reset else "")
    if CAPACITY.search(text):
        return Exit.CAPACITY, "no capacity for the model just now (HTTP 503); retry in a few minutes"
    return Exit.NO_IMAGE, "no image came back"


def prompt_found(prompt, folders):
    """Whether the prompt appears verbatim, raw or JSON-escaped, in any text
    file of agy's conversation folders: a check that it was not rewritten."""
    needles = [prompt.rstrip("\n"), json.dumps(prompt.rstrip("\n"))[1:-1]]
    for folder in folders:
        for p in folder.rglob("*"):
            if p.is_file() and p.suffix.lower() not in IMAGE_SUFFIXES and p.stat().st_size < 50_000_000:
                text = p.read_bytes().decode("utf-8", errors="ignore")
                if any(n in text for n in needles):
                    return True
    return False


def main():
    ap = image_record.parser(__doc__)
    ap.add_argument("--agy-arg", action="append", default=[], metavar="ARG",
                    help="pass an extra argument to agy, e.g. --agy-arg=--model=NAME (repeatable)")
    ap.add_argument("--brain", type=Path, default=BRAIN, help=f"agy's conversation folder (default {BRAIN})")
    ap.add_argument("--timeout", type=int, default=600)
    args = ap.parse_args()

    out = args.output.resolve()
    image_record.refuse_existing(out.with_suffix(s) for s in (*SUFFIX.values(), ".jpeg", ".json"))
    if shutil.which("agy") is None:
        raise ToolError(Exit.MISSING_INPUT, "agy is not on the PATH; install the Antigravity CLI and sign in")
    prompt = args.prompt.read_text()
    images = image_record.input_images(args.image)

    work = Path(tempfile.mkdtemp(prefix="agy-image-"))     # an empty cwd outside the repo, so agy loads no project files
    cmd = ["agy", "-p", instruction(prompt, images), "--output-format", "json", *args.agy_arg]
    version = subprocess.run(["agy", "--version"], capture_output=True, text=True).stdout.strip()
    record = {
        **image_record.started("Antigravity CLI " + version),
        "tool": "generate_image",
        **image_record.sources(args.prompt, prompt, args.image),
        "agy_args": ["-p", "<instruction>", *cmd[3:]],
        "repo": image_record.repo(),
    }

    before = images_in(args.brain)
    try:
        proc = subprocess.run(cmd, cwd=work, capture_output=True, text=True, timeout=args.timeout)
    except subprocess.TimeoutExpired:
        raise ToolError(Exit.TIMEOUT, f"timed out after {args.timeout}s (agy's folder: {work})")
    (work / "stdout.txt").write_text(proc.stdout)
    (work / "stderr.txt").write_text(proc.stderr)
    try:
        envelope = json.loads(proc.stdout)
    except json.JSONDecodeError:
        envelope = {}
    reply = envelope.get("response") if isinstance(envelope.get("response"), str) else None

    after = images_in(args.brain)
    new = sorted(p for p, m in after.items() if p not in before or m > before[p])
    conversation_id = envelope.get("conversation_id")
    extras = []
    if conversation_id:                                   # parallel runs share the brain folder: keep to our own conversation
        new = [p for p in new if (args.brain / conversation_id) in p.parents]
        if len(new) > 1:                                  # agy sometimes calls generate_image again; keep the last
            new.sort(key=lambda p: after[p])
            extras, new = new[:-1], new[-1:]
            print(f"note: agy made {len(extras) + 1} images; keeping the last", file=sys.stderr)
    new += sorted(p for p in images_in(work))
    named = [Path(m) for m in re.findall(r"file://(/[^\s\"'<>)]+|[A-Za-z]:[^\s\"'<>)]+)", proc.stdout)]
    named = [p for p in named if p.is_file() and p.suffix.lower() in IMAGE_SUFFIXES]
    inputs = {sha256(p) for p in images}                  # agy may copy the inputs into its folder
    candidates = [p for p in dict.fromkeys(new if conversation_id else named or new) if sha256(p) not in inputs]
    if len(candidates) != 1:
        found = "\n  ".join(str(p) for p in candidates) or "none"
        status, reason = classify(proc.stdout + proc.stderr) if not candidates else (Exit.NO_IMAGE, "several images")
        raise ToolError(status, f"{reason}; expected one new image, found: {found}\n"
                                f"(agy exit {proc.returncode}; its output is in {work})")
    src = candidates[0]

    with Image.open(src) as im:
        im.verify()
        fmt = im.format
    dest = out.with_suffix(SUFFIX.get(fmt or "", src.suffix.lower()))
    if dest.exists():
        raise ToolError(Exit.EXISTS, f"{rel(dest)} appeared during the run; nothing saved")
    dest.parent.mkdir(parents=True, exist_ok=True)
    image_record.copy_image(src, dest)
    print(f"saved {rel(dest)}", file=sys.stderr)
    if dest.suffix != out.suffix and out.suffix:
        print(f"note: agy made a {fmt}, so the suffix is {dest.suffix}", file=sys.stderr)

    conversation = src.parent if args.brain in src.parents else None
    record["output"] = {"path": rel(dest), "sha256": sha256(dest), **describe(dest)}
    record["agy"] = {
        "exit": proc.returncode,
        "status": envelope.get("status"),
        "conversation": envelope.get("conversation_id") or (conversation.name if conversation else None),
        "denied_actions": envelope.get("denied_actions"),
        "reply": reply if reply is not None else (proc.stdout.strip()[-2000:] or None),
        "source_file": str(src),
        "extra_images": [str(p) for p in extras] or None,
        "prompt_found_verbatim": prompt_found(prompt, [conversation]) if conversation else "not checked",
        "image_model": "not reported by agy",
        "watermark": "not checked; look at the corners",
    }
    image_record.write(record, out.with_suffix(".json"))
    shutil.rmtree(work, ignore_errors=True)
    if record["agy"]["prompt_found_verbatim"] is False:
        print("warning: the prompt was not found verbatim in agy's conversation; agy may have rewritten it", file=sys.stderr)


if __name__ == "__main__":
    image_record.cli(main)
