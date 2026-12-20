"""Print comparable campaign cohorts as Markdown. Read campaign_balance CSV on stdin."""

import csv
import statistics
import sys

POLICIES = ("Passive", "Aggressive", "Discreet", "Transparent", "Political")


def cohorts(stream):
    groups = {name: {} for name in POLICIES}
    days = set()
    schedules = set()
    for row in csv.DictReader(stream):
        schedules.add(row.pop("cohort", "historical"))
        group = groups[row.pop("policy")]
        numbers = {key: int(value) for key, value in row.items()}
        seed = numbers["seed"]
        if seed in group:
            raise ValueError(f"duplicate policy and seed {seed}")
        if sum(value for key, value in numbers.items() if key.startswith("stall_")) != numbers["stalls"]:
            raise ValueError(f"inconsistent stalls at seed {seed}")
        if "secrecy" in numbers:
            if not 0 <= numbers["secrecy"] <= 100 or not (
                0 <= numbers["worst_spread"] <= numbers["peak_spread"] <= 100
            ):
                raise ValueError(f"out-of-range secrecy or spread at seed {seed}")
            if not 0 <= numbers["aid"] <= numbers["recruits"]:
                raise ValueError(f"invalid aid count at seed {seed}")
        if "conflicts" in numbers and not (
            0 <= numbers["conflicts"] <= numbers["days"]
            and 0 <= numbers["alarm_wins"] <= numbers["wins"]
        ):
            raise ValueError(f"invalid deadline or payment counts at seed {seed}")
        days.add(numbers["days"])
        group[seed] = numbers
    if len(schedules) > 1:
        raise ValueError("expected one pacing cohort")
    if len(days) != 1 or any(g.keys() != groups["Passive"].keys() for g in groups.values()):
        raise ValueError("expected one horizon and the same nonempty seed set for every policy")
    return groups


def summary(groups):
    print("| Policy | Runs | Median funds | In debt | HQ complete | Mean standing | Mean heat | Inquiries | Wins | Defeats | Stalls | Dead | Wounded |")
    print("| --- |" + " ---: |" * 12)
    for policy, group in groups.items():
        def values(key):
            return [r[key] for r in group.values()]

        funds = values("funding")
        cells = [
            policy, len(group), f"{statistics.median(funds):g}",
            sum(n < 0 for n in funds), sum(day > 0 for day in values("hq_day")),
            f'{statistics.mean(values("standing")):.2f}',
            f'{statistics.mean(values("heat")):.2f}',
            *(sum(values(k)) for k in ("inquiries", "wins", "losses", "stalls", "dead", "wounded")),
        ]
        print("| " + " | ".join(map(str, cells)) + " |")

    # Historical comparisons predate citywide secrecy and local spread.
    if "secrecy" not in next(iter(groups["Passive"].values())):
        return
    print()
    print("| Policy | Mean secrecy | Public | Mean spread | Reached 10 | Reached 20 | Reached 30 | Payments | Suppression | Cuts | Paid hires | Aid hires |")
    print("| --- |" + " ---: |" * 11)
    for policy, group in groups.items():
        rows = list(group.values())
        cells = [
            policy, f'{statistics.mean(r["secrecy"] for r in rows):.2f}',
            sum(r["secrecy"] == 0 for r in rows),
            f'{statistics.mean(r["spread"] for r in rows):.2f}',
            *(sum(r["peak_spread"] >= n for r in rows) for n in (10, 20, 30)),
            *(sum(r[k] for r in rows) for k in ("payments", "suppression", "cuts")),
            sum(r["recruits"] - r["aid"] for r in rows),
            sum(r["aid"] for r in rows),
        ]
        print("| " + " | ".join(map(str, cells)) + " |")

    if "conflicts" in next(iter(groups["Passive"].values())):
        print()
        print("| Policy | Days with competing deadlines | Expired | Wins under alarm |")
        print("| --- | ---: | ---: | ---: |")
        for policy, group in groups.items():
            totals = [sum(r[k] for r in group.values()) for k in ("conflicts", "ignored", "alarm_wins")]
            print("| " + " | ".join(map(str, [policy, *totals])) + " |")


if __name__ == "__main__":
    try:
        summary(cohorts(sys.stdin))
    except (ValueError, TypeError, KeyError) as error:
        sys.exit(f"Invalid campaign CSV – {error}")
