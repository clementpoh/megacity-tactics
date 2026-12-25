#!/usr/bin/env python3
"""Checks the rules and art ledgers against the test sources.

Every row marked "Built" or "Partly" must name a test that exists as a #[test] function
in crates/. A row marked "Not built" must name no test. The check cannot tell whether a
test really proves its rule; that still needs review.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TABLE = ROOT / "docs" / "design" / "implemented.md"


# ADRs that are records of a choice, not of rules in code, and so have no row. Each needs a reason.
WAIVED: dict[str, str] = {
    "0001": "a tooling choice (Rust and Bevy): its decision is the choice itself, with no rule for code to check",
    "0030": "art direction: a visual record, with no rule in code",
    "0031": "landmark art direction: a visual record; its individual designs are provisional and not rules in code",
    "0051": "story direction: what the writing may explain, with no rule in code",
}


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


def rows(table=TABLE, prefix="0") -> list[list[str]]:
    out = []
    for line in table.read_text().splitlines():
        if not line.startswith("| " + prefix):
            continue
        out.append([c.strip() for c in line.strip().strip("|").split("|")])
    return out


def adr_ids() -> list[str]:
    decisions = ROOT / "docs" / "decisions"
    return sorted(p.name[:4] for p in decisions.glob("[0-9][0-9][0-9][0-9]-*.md"))


INDEX = ROOT / "docs" / "design" / "open-questions.md"


def proposed_adrs() -> set[str]:
    out = set()
    for path in (ROOT / "docs" / "decisions").glob("[0-9][0-9][0-9][0-9]-*.md"):
        m = re.search(r"^- Status: (.*)$", path.read_text(), flags=re.M)
        if m and "proposed" in m.group(1).lower():
            out.add(path.name[:4])
    return out


def indexed_adrs() -> set[str]:
    return set(re.findall(r"^\| (\d{4}) \|", INDEX.read_text(), flags=re.M))


def main() -> int:
    known = test_names()
    errors = []
    # Every ADR must be tracked by at least one row, so the table cannot go stale when a new
    # decision lands. An ADR may be explicitly waived in WAIVED below, with a reason.
    tracked = {cells[0].split(".")[0] for cells in rows()}
    for adr in adr_ids():
        if adr not in tracked and adr not in WAIVED:
            errors.append(f"ADR {adr} has no rows in implemented.md (add rows, or waive it with a reason)")
    art = rows(TABLE.with_name("art-coverage.md"), "art.")
    if not art:
        errors.append("art-coverage.md has no art rows")
    for cells in rows() + art:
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
    for adr in sorted(proposed_adrs() - indexed_adrs()):
        errors.append(f"ADR {adr} is proposed but not listed in open-questions.md's index")
    for adr in sorted(indexed_adrs() - proposed_adrs()):
        errors.append(f"open-questions.md lists ADR {adr}, which is no longer proposed; remove it")
    if errors:
        print("Design ledgers and decision index are out of step with the records:")
        for e in errors:
            print("  " + e)
        return 1
    print(f"{len(rows())} rules and {len(art)} art rows checked against {len(known)} tests")
    return 0


if __name__ == "__main__":
    sys.exit(main())
