"""Validate complete, matched first_act --city traces and summarize each policy."""
import csv
from collections import defaultdict
from statistics import median
import sys


def read(files):
    runs = defaultdict(dict)
    for path in files:
        with open(path, newline="") as stream:
            for row in csv.DictReader(stream):
                key = int(row["seed"]), row["policy"]
                day = int(row["day"])
                if day in runs[key] or None in row or None in row.values():
                    raise ValueError(f"duplicate or malformed row {key} day {day}")
                runs[key][day] = row
    seeds = sorted({seed for seed, _ in runs})
    if not seeds:
        raise ValueError("no campaigns")
    for seed in seeds:
        for policy in ("Pax", "Senate", "Allies"):
            run = runs[seed, policy]
            if set(run) != set(range(61)) or run[0]["site"] != "Glasshouse":
                raise ValueError(f"expected opening and 60 days for {seed} {policy}")
    if len(runs) != 3 * len(seeds):
        raise ValueError("unexpected policy")
    settings = {(row.get("lab_price"), row.get("lab_first"))
                for run in runs.values() for row in run.values()}
    if len(settings) != 1:
        raise ValueError("summarize each laboratory price and saving strategy separately")
    return runs


def summary(runs):
    for day in (30, 60):
        for policy in ("Pax", "Senate", "Allies", "All"):
            group = [r for (_, p), r in runs.items() if p == policy or policy == "All"]
            end = [r[day] for r in group]
            values = {key: [int(r[key]) for r in end]
                      for key in ("funds", "boards", "rooms", "projects", "hostile", "secrecy")}
            print(day, policy, len(group), "debt", sum(f < 0 for f in values["funds"]),
                  "medians", {k: median(v) for k, v in values.items()},
                  "all boards", values["boards"].count(3),
                  "zero secrecy", values["secrecy"].count(0),
                  "empty roster", sum(int(r["roster"]) == 0 for r in end),
                  "empty roster days", sum(int(r[i]["roster"]) == 0 for r in group
                                           for i in range(1, day + 1)),
                  "ever", {key: sum(any(int(r[i][key]) for i in range(day+1)) for r in group)
                           for key in ("staff", "leases", "captures", "defences", "trades", "screened")})
        rows = [r[i] for r in runs.values() for i in range(day+1)]
        if "lab_open" in rows[0]:
            print("lab price", rows[0]["lab_price"], "save for lab", rows[0]["lab_first"],
                  "open by day 10", sum(any(int(r[i]["lab_open"]) for i in range(11))
                                        for r in runs.values()),
                  "open by day", day, sum(any(int(r[i]["lab_open"]) for i in range(day+1))
                                          for r in runs.values()),
                  "staffed", sum(any(int(r[i]["lab_open"]) and int(r[i]["staff"])
                                     for i in range(day+1)) for r in runs.values()))
        if "stabilised" in rows[0]:
            print("stabilised", sum(int(r[day]["stabilised"]) for r in runs.values()))
        if "ward" in rows[0]:
            wards = [next(r[i] for i in range(day+1) if int(r[i]["ward"]))
                     for r in runs.values() if int(r[day]["ward"])]
            print("ward", len(wards), "wins", sum(r["result"] == "win" for r in wards),
                  "forced closures", sum(r["result"].startswith("withdraw") for r in wards),
                  {key: sum(int(r[key]) for r in wards)
                   for key in ("door", "transferred", "patients")})
        print("events", {key: sum(int(row[key]) for row in rows) for key in
                         ("questions", "statements", "issued", "attacks", "defences", "yielded",
                          "evictions", "board_standing", "offers", "volunteer", "ignored")})
        print("results", {v: sum(r["result"] == v for r in rows)
                          for v in sorted({r["result"] for r in rows})})


if __name__ == "__main__":
    summary(read(sys.argv[1:]))
