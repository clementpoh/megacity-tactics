#!/usr/bin/env python3
"""Validate matched first-act traces and print a Markdown comparison."""
import csv
import statistics
import sys
from collections import defaultdict

GROUPS = [(p, "Retain") for p in ("Suppress", "Pax", "Panorama", "Senate", "Publish", "Allies")]
GROUPS.append(("Allies", "Return"))


def compare(rows):
    runs = defaultdict(dict)
    seeds = set()
    for row in rows:
        seed, day = int(row["seed"]), int(row["day"])
        key = row["policy"], row["custody"]
        if key not in GROUPS or day in runs[key, seed]:
            raise ValueError(f"unknown policy or duplicate day {key} {seed} {day}")
        runs[key, seed][day] = row
        seeds.add(seed)
    if not seeds:
        raise ValueError("empty trace")
    last = max(max(run) for run in runs.values())
    if last < 1:
        raise ValueError("missing first city day")
    for key in GROUPS:
        for seed in seeds:
            log = runs[key, seed]
            if set(log) != set(range(last + 1)) or log[0]["site"] != "Glasshouse":
                raise ValueError(f"incomplete campaign {key} seed {seed}")
    yield f"{len(seeds)} seeds × {len(GROUPS)} strategies, opening plus {last} days"
    yield ""
    yield "| Filing | Body | Funds | Debt | Secrecy | Friendly | Hostile | HQ complete | U3 | Warned | Assessment | U8 | Withdrawals |"
    yield "| --- | --- |" + " ---: |" * 11
    for key in GROUPS:
        logs = [runs[key, seed] for seed in sorted(seeds)]
        final = [log[last] for log in logs]
        all_days = [r for log in logs for r in log.values()]

        def median(name):
            return f"{statistics.median(int(r[name]) for r in final):g}"

        def total(name):
            return sum(int(r[name]) for r in final)

        metrics = [
            *key, median("funds"), sum(int(r["funds"]) < 0 for r in final),
            median("secrecy"), median("friendly"), median("hostile"),
            sum(int(r["rooms"]) == 4 for r in final), total("u3"),
            sum(int(r["warned"]) for r in all_days), total("assessment"), total("u8"),
            sum(r["result"].startswith("withdraw") for r in all_days),
        ]
        yield "| " + " | ".join(map(str, metrics)) + " |"


if __name__ == "__main__":
    print("\n".join(compare(csv.DictReader(sys.stdin))))
