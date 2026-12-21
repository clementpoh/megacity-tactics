#!/usr/bin/env python3
"""Check repository-local Markdown links, topic indexes and decision numbers.

Supports inline links, images, reference definitions and ATX headings as used
here. External URLs are never fetched. Read the working tree so a new document
can be checked before staging it.
"""
import os
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent
DESIGN = Path("docs/design")
DECISIONS = Path("docs/decisions")
LINK = re.compile(r'(?:\]\(\s*|^ {0,3}\[[^\]]+\]:\s*)(?:<([^>]+)>|((?:[^\s()]|\([^()]*\))+))')


def markdown(text):
    """Yield source line numbers and Markdown outside fenced code blocks."""
    fence = None
    for number, line in enumerate(text.splitlines(), 1):
        if fence:
            if re.fullmatch(r" {0,3}" + fence + r"\s*", line):
                fence = None
            continue
        marker = re.match(r" {0,3}(`{3,}|~{3,})", line)
        if marker:
            run = marker[1]
            fence = run[0] + "{%d,}" % len(run)
            continue
        yield number, line


def headings(lines):
    seen = set()
    for _, line in lines:
        match = re.match(r" {0,3}#{1,6}\s+(.+)", line)
        if not match:
            continue
        title = re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", match[1].strip())
        title = re.sub(r"\s+#+$", "", title)
        base = re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-")
        slug = base
        i = 0
        while slug in seen:
            i += 1
            slug = f"{base}-{i}"
        seen.add(slug)
    return seen


def check(root, files):
    # Compare spellings even on a case-insensitive development filesystem.
    targets = files | {parent for path in files for parent in path.parents}
    pages = {
        p: list(markdown((root / p).read_text(encoding="utf-8")))
        for p in sorted(files) if p.suffix == ".md"
    }
    anchors = {p: headings(lines) for p, lines in pages.items()}
    links = {p: set() for p in pages}
    errors = []
    count = 0
    for page, lines in pages.items():
        for number, line in lines:
            prose = re.sub(r"(`+).*?\1", "code", line)
            for match in LINK.finditer(prose):
                href = match[1] or match[2]
                url = urlsplit(href)
                if url.scheme or url.netloc:
                    continue
                count += 1
                path = unquote(url.path)
                target = Path(os.path.normpath(page.parent / path)) if path else page
                if target not in targets:
                    errors.append(f"{page}:{number}: missing target {href}")
                elif url.fragment and target in anchors and unquote(url.fragment) not in anchors[target]:
                    errors.append(f"{page}:{number}: unknown heading {href}")
                else:
                    links[page].add(target)

    for folder in (DESIGN, DECISIONS):
        index = folder / "README.md"
        if index not in pages:
            errors.append(f"missing index {index}")
            continue
        for page in pages:
            if page == index or folder not in page.parents:
                continue
            if page not in links[index]:
                errors.append(f"{index}: add a link to {page}")
            if folder == DESIGN and index not in links[page]:
                errors.append(f"{page}: link back to {index}")

    numbers = {}
    for page in pages:
        if page.parent == DECISIONS and re.match(r"\d{4}-", page.name):
            number = page.name[:4]
            if number in numbers:
                errors.append(f"duplicate ADR {number}: {numbers[number]} and {page}")
            numbers[number] = page
    return count, errors


def main():
    names = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT
    )
    files = {Path(os.fsdecode(name)) for name in names.split(b"\0") if name}
    count, errors = check(ROOT, {p for p in files if (ROOT / p).is_file()})
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"Checked {count} local Markdown links, design and decision indexes and ADR numbers")
    return 0


if __name__ == "__main__":
    sys.exit(main())
