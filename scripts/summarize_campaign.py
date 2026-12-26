"""Print comparable campaign cohorts as Markdown. Read campaign_balance CSV on stdin."""

import csv
import statistics
import sys

POLICIES = ("Passive", "Aggressive", "Discreet", "Transparent", "Political")
RECIPIENT_POLICIES = ("Suppress", "Pax", "Panorama", "Senate", "Publish", "RoutedCash", "RoutedConfidential")
FILING_POLICIES = ("Discreet", "Selective", "Transparent", "Cash", "Confidential")


def check_field(row):
    seed = row["seed"]
    settled = row["wins"] + row["losses"]
    if settled + row["stalls"] + row["grounded"] + row["skipped"] > row["days"]:
        raise ValueError(f"more orders than days at seed {seed}")
    if not (
        0 <= row["returned"] <= row["returned"] + row["patient_deaths"] <= row["found"] <= settled
        and 0 <= row["patient_deaths"] <= row["dead"]
        and 0 <= row["missing"] == row["left"] - row["returned"] - row["patient_deaths"]
        and 0 <= row["roster"]
        and row["roster"] + row["missing"] + row["dead"] == 4 + row["recruits"]
    ):
        raise ValueError(f"inconsistent roster at seed {seed}")
    other_listed = row["listed"] - row["pax_listed"]
    other_fulfilled = row["fulfilled"] - row["pax_fulfilled"]
    if not (
        0 <= row["pax_present"] <= min(row["pax_sent"], settled)
        and 0 <= row["pax_fulfilled"] <= row["pax_listed"] <= row["pax_present"]
        and 0 <= other_fulfilled <= other_listed <= settled - row["pax_present"]
    ):
        raise ValueError(f"inconsistent cover at seed {seed}")


def cohorts(stream):
    groups = {}
    days = set()
    schedules = set()
    variants = set()
    for row in csv.DictReader(stream):
        schedules.add(row.pop("cohort", "historical"))
        variant = row.pop("variant", None)
        variants.add(variant)
        group = groups.setdefault(row.pop("policy"), {})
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
        if variant is not None or "missing" in numbers:
            if variant not in ("team", "first-out", "skip-fourth", "pre-cover", "pre-teams", "pre-escape", "pre-guns", "pre-unrest", "pre-loadouts", "pre-issue", "pre-spread", "pre-collapse", "pre-spills", "pre-goods", "pre-signature", "research", "sharing", "licensing", "bureau", "captives", "raids", "tallymen", "sumpers", "ferrymen", "quiet-hours", "old-garrison", "raid-gear", "raid-papers", "raid-weekly", "packs", "loans"):
                raise ValueError(f"unknown variant {variant}")
            check_field(numbers)
        days.add(numbers["days"])
        group[seed] = numbers
    if len(variants) > 1:
        raise ValueError("expected one trial variant")
    if len(schedules) > 1:
        raise ValueError("expected one pacing cohort")
    policies = next((names for names in (POLICIES, FILING_POLICIES, RECIPIENT_POLICIES)
                     if groups.keys() == set(names)), None)
    if not policies:
        raise ValueError("expected a complete campaign or filing policy set")
    if len(days) != 1 or any(g.keys() != groups[policies[0]].keys() for g in groups.values()):
        raise ValueError("expected one horizon and the same nonempty seed set for every policy")
    return {policy: groups[policy] for policy in policies}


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
    first_group = next(iter(groups.values()))
    first = next(iter(first_group.values()))
    if "secrecy" not in first:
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

    if "conflicts" in first:
        print()
        print("| Policy | Days with competing deadlines | Expired | Wins under alarm |")
        print("| --- | ---: | ---: | ---: |")
        for policy, group in groups.items():
            totals = [sum(r[k] for r in group.values()) for k in ("conflicts", "ignored", "alarm_wins")]
            print("| " + " | ".join(map(str, [policy, *totals])) + " |")

    if "missing" in first:
        tables = [
            ("extracted", "secured", "left", "found", "returned", "patient_deaths", "missing", "grounded"),
            ("pax_sent", "pax_present", "listed", "fulfilled", "pax_listed", "pax_fulfilled"),
            ("skipped", "witness_filings", "hire_cost", "construction", "debt_days"),
        ]
        if "lead_heat" in first:
            tables.append(("lead_heat", "witness_credit", "senate_cover", "stipends"))
        for columns in tables:
            print()
            print("| Policy | " + " | ".join(k.replace("_", " ").capitalize() for k in columns) + " |")
            print("| --- |" + " ---: |" * len(columns))
            for policy, group in groups.items():
                totals = [sum(r[k] for r in group.values()) for k in columns]
                print("| " + " | ".join(map(str, [policy, *totals])) + " |")


if __name__ == "__main__":
    try:
        summary(cohorts(sys.stdin))
    except (ValueError, TypeError, KeyError) as error:
        sys.exit(f"Invalid campaign CSV – {error}")
