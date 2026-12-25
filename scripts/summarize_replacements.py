"""Validate a replacements CSV on stdin and print the matched comparisons."""
import csv
from itertools import product
from statistics import median
import sys


def total(rows, key):
    return sum(int(r[key]) for r in rows)


def field(data, seeds):
    policies = ["quiet", "loud"]
    tasks = ["Rescue", "Investigation"]
    teams = ["veteran", "mixed", "new", "no_training"]
    rows = {(r["seed"], r["policy"], r["task"], r["team"]): r for r in data}
    if len(rows) != len(data) or set(rows) != set(product(seeds, policies, tasks, teams)):
        raise ValueError("duplicate or unmatched case")
    for seed, task in product(seeds, tasks):
        cases = [rows[seed, p, task, t] for p, t in product(policies, teams)]
        if len({(r["day"], r["site"], r["mission_seed"]) for r in cases}) != 1:
            raise ValueError(f"case changed for {seed} {task}")
    print("policy task team objective wins median_round dead missing withdrawals aim toughness")
    for policy, task in product(policies, tasks):
        for team in teams:
            group = [rows[s, policy, task, team] for s in seeds]
            print(policy, task, team, total(group, "objective"), total(group, "win"),
                  median(int(r["rounds"]) for r in group),
                  *(total(group, k) for k in ("dead", "missing", "withdrawn", "aim", "toughness")))
        pairs = [(rows[s, policy, task, "veteran"]["win"], rows[s, policy, task, "new"]["win"])
                 for s in seeds]
        print("Veterans alone won", pairs.count(("1", "0")), "new alone won", pairs.count(("0", "1")))


def milestone(runs, predicate):
    # Zero is the first morning. Retain never-recovered cases in the denominator.
    days = [next((i for i, row in enumerate(run) if predicate(row)), None) for run in runs]
    reached = [i for i in days if i is not None]
    return f"{len(reached)}/{len(days)}@{median(reached):g}" if reached else f"0/{len(days)}@-"


def recovery(data, seeds):
    offices = ["keep", "dismiss", "no_hire", "defer_workshop", "reserve", "missing"]
    policies = ["quiet", "loud"]
    rows = {(r["seed"], r["policy"], r["office"], int(r["elapsed"])): r for r in data}
    days = range(14)
    if len(rows) != len(data) or set(rows) != set(product(seeds, policies, offices, days)):
        raise ValueError("duplicate day or incomplete campaign")
    print("policy office start first_deployment first_win four_ready end_four debt median_funds "
          "wins aid paid wages ignored standing withdrawals net_payment cuts repeat_aid")
    for policy, office in product(policies, offices):
        runs = [[rows[s, policy, office, i] for i in days] for s in seeds]
        for run in runs:
            for before, after in zip(run, run[1:]):
                if before["funds"] != after["start"] or int(before["day"]) + 1 != int(after["day"]):
                    raise ValueError("broken daily trace")
        final = [run[-1] for run in runs]
        group = [r for run in runs for r in run]
        print(policy, office, median(int(run[0]["start"]) for run in runs),
              milestone(runs, lambda r: r["task"] != "wait"),
              milestone(runs, lambda r: r["win"] == "1"),
              milestone(runs, lambda r: int(r["ready"]) >= 4),
              sum(int(r["next_ready"]) >= 4 for r in final),
              sum(int(r["funds"]) < 0 for r in final), median(int(r["funds"]) for r in final),
              *(total(group, k) for k in ("win", "aid", "paid", "wages", "ignored", "standing", "withdrawn", "net_payment", "cuts")),
              sum(total(run, "aid") > 1 for run in runs))


if __name__ == "__main__":
    data = list(csv.DictReader(sys.stdin))
    if not data:
        raise ValueError("empty trace")
    if any(None in r or None in r.values() for r in data):
        raise ValueError("inconsistent CSV columns")
    seeds = {r["seed"] for r in data}
    print(len(seeds), "seeds")
    (field if "team" in data[0] else recovery)(data, seeds)
