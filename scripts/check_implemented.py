#!/usr/bin/env python3
"""Checks docs/design/implemented.md against the test sources.

Every row marked "Built" or "Partly" must name a test that exists as a #[test] function
in crates/. A row marked "Not built" must name no test. The check cannot tell whether a
test really proves its rule; that still needs review.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TABLE = ROOT / "docs" / "design" / "implemented.md"


def test_names() -> set[str]:
    names = set()
    for path in (ROOT / "crates").rglob("*.rs"):
        lines = path.read_text().splitlines()
        for i, line in enumerate(lines):
            if line.strip() == "#[test]":
                for follow in lines[i + 1 :]:
                    m = re.match(r"\s*(?:pub\s+)?fn\s+(\w+)", follow)
                    if m:
                        names.add(m.group(1))
                        break
                    if follow.strip() and not follow.strip().startswith("#["):
                        break
    return names


def rows() -> list[list[str]]:
    out = []
    for line in TABLE.read_text().splitlines():
        if not line.startswith("| 0"):
            continue
        out.append([c.strip() for c in line.strip().strip("|").split("|")])
    return out


def main() -> int:
    known = test_names()
    errors = []
    for cells in rows():
        if len(cells) != 6:
            errors.append(f"row has {len(cells)} cells, expected 6: {cells[0]}")
            continue
        rule_id, _rule, status, _code, test_cell, _checked = cells
        cited = re.findall(r"`([a-z_0-9]+)`", test_cell)
        if status in ("Built", "Partly"):
            if not cited:
                errors.append(f"{rule_id}: marked {status} but names no test")
            for name in cited:
                if name not in known:
                    errors.append(f"{rule_id}: test `{name}` is not a #[test] in crates/")
        elif status == "Not built":
            if cited:
                errors.append(f"{rule_id}: marked Not built but names a test")
        else:
            errors.append(f"{rule_id}: unknown status {status!r}")
    if errors:
        print("implemented.md is out of step with the tests:")
        for e in errors:
            print("  " + e)
        return 1
    print(f"implemented.md: {len(rows())} rows checked against {len(known)} tests")
    return 0


if __name__ == "__main__":
    sys.exit(main())
