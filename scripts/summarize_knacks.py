#!/usr/bin/env python3
"""Summarise first_act --knacks snapshots. Each career or pair counts once per run."""
import csv
import json
import sys
from collections import Counter, defaultdict
from itertools import accumulate
from statistics import median


# Keep these aligned with soldiers/knacks.rs. Shared Knacks have no cap.
CAPS = {"ordinary": 3, "uncanny": 1}


def summarise(rows, catalogue, service=False):
    days = {}
    people, pairs = set(), set()
    returns, peak = Counter(), Counter()
    started, near, earned = [defaultdict(set) for _ in range(3)]
    full, first, uncanny, second = {}, {}, {}, {}
    trained, veterans = {}, set()
    debut, solo, triples = Counter(), Counter(), Counter()
    previous = {}
    for seed, style, day, result, agent, partner, back, *counts in rows:
        run = seed, style
        key = run, agent, partner
        if int(day) <= previous.get(key, -1):
            raise ValueError("Duplicate or out-of-order snapshot")
        previous[key] = int(day)
        if days.setdefault((run, int(day)), result) != result:
            raise ValueError("Conflicting outcomes for one mission")
        if agent == "0":
            continue
        caps = CAPS
        if service:
            cap, prior, *counts = counts
            if partner == "0" and key not in people and prior:
                trained[key] = prior
            if partner == "0" and back == "1":
                if int(cap) not in (1, 2):
                    raise ValueError("Invalid uncanny capacity")
                caps = dict(CAPS, uncanny=int(cap))
                if int(cap) == 2:
                    veterans.add(key)
        (people if partner == "0" else pairs).add(key)
        if back != "1":
            continue
        returns[key] += 1
        if len(counts) != len(catalogue):
            raise ValueError("Wrong number of Knack columns")
        progress = [(kind, name, int(n), goal) for (kind, name, goal), n in zip(catalogue, counts)
                    if n != "0"]
        slots = Counter(kind for kind, _, n, goal in progress if n == goal)
        when = int(day), returns[key]
        if any(slots[k] > limit for k, limit in caps.items()):
            raise ValueError("Unexpected number of slots in use")
        if partner == "0":
            peak[key] = max(peak[key], slots["ordinary"])
        if slots["ordinary"] and key not in first:
            first[key] = when
            names = [name for kind, name, n, goal in progress if kind == "ordinary" and n == goal]
            debut.update(names)
            if len(names) == 1:
                solo.update(names)
        if slots["ordinary"] == CAPS["ordinary"] and key not in full:
            full[key] = when
            names = sorted(name for kind, name, n, goal in progress if kind == "ordinary" and n == goal)
            triples[tuple(names)] += 1
        if slots["uncanny"]:
            uncanny.setdefault(key, when)
        if slots["uncanny"] == 2:
            second.setdefault(key, when)
        for kind, name, n, goal in progress:
            if n > goal or (kind == "pair") != (partner != "0"):
                raise ValueError(f"Invalid progress for {name}")
            started[name].add(key)
            if n == goal:
                earned[name].add(key)
            elif n == goal - 1 and (kind == "pair" or slots[kind] < caps[kind]):
                near[name].add(key)

    horizon = max(day for _, day in days)

    def timing(events):
        daily = Counter(day for day, _ in events.values())
        return dict(count=len(events),
                    cumulative=list(accumulate(daily[d] for d in range(horizon + 1))),
                    median_day=median(d for d, _ in events.values()) if events else None,
                    median_return=median(n for _, n in events.values()) if events else None,
                    by_day_15=sum(d <= 15 for d, _ in events.values()))

    outcomes = Counter(days.values())
    distribution = Counter(peak.values())
    by_knack = [dict(name=name, kind=kind, threshold=goal, progressed=len(started[name]),
                     one_away=len(near[name]), converted=len(near[name] & earned[name]),
                     earned=len(earned[name]), from_job=sum(trained.get(k) == name for k in earned[name]),
                     from_deeds=sum(trained.get(k) != name for k in earned[name]))
                for kind, name, goal in catalogue]
    return dict(campaigns=len({run for run, _ in days}), outcomes=outcomes,
                agents=len(people), returned=len(people.intersection(returns)), pairs=len(pairs),
                veterans=len(veterans), second_uncanny=timing(second),
                trained_deployed=Counter(trained.values()),
                trained_returned=sum(k in returns for k in trained),
                ordinary_slots=[distribution[n] for n in range(CAPS["ordinary"] + 1)],
                five_returns=sum(returns[k] >= 5 for k in people),
                full_among_five=sum(returns[k] >= 5 for k in full),
                first_ordinary=timing(first), all_ordinary=timing(full), uncanny=timing(uncanny),
                on_first_ordinary=debut, sole_first_ordinary=solo,
                triples=[dict(knacks=group, count=n) for group, n in triples.most_common()],
                catalogue=by_knack)


def analyse(reader):
    header = next(reader)
    service = header[7:9] == ["uncanny_cap", "prior_ordinary"]
    catalogue = [(kind, name, int(goal)) for kind, name, goal in
                 (s.split("/") for s in header[9 if service else 7:])]
    rows = list(reader)
    if not rows:
        raise ValueError("Empty study")
    runs = defaultdict(set)
    for row in rows:
        runs[row[0], row[1]].add(int(row[2]))
    horizon = max(max(days) for days in runs.values())
    if any(days != set(range(horizon + 1)) for days in runs.values()) or any(
        (seed, style) not in runs for seed, _ in runs for style in ("discreet", "loud")
    ):
        raise ValueError("Incomplete matched runs")
    output = {"days_after_opening": horizon, "all": summarise(rows, catalogue, service)}
    for style in ("discreet", "loud"):
        output[style] = summarise((row for row in rows if row[1] == style), catalogue, service)
    return output


if __name__ == "__main__":
    json.dump(analyse(csv.reader(sys.stdin)), sys.stdout, indent=2, ensure_ascii=False)
    print()
