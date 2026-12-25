"""Compare proposed Senate votes on matched campaign_balance senate traces."""
import csv
from itertools import product
import sys

POLICIES = ("wait", "suppress", "publish", "senate", "cash", "skip_fourth",
            "loud_publish", "publish_loud", "wait_senate", "publish_senate")
SWITCHES = {"wait_senate": "wait", "publish_senate": "publish", "publish_loud": "publish"}
DAYS = (60, 90, 150, 180)
COUNTERS = ("day", "wins", "losses", "ignored", "debt_days", "stalls", "aid")


def read_traces(stream):
    rows = {}
    seeds = set()
    for raw in csv.DictReader(stream):
        if None in raw or None in raw.values():
            raise ValueError("inconsistent columns")
        policy = raw.pop("policy")
        row = {k: int(v) for k, v in raw.items()}
        seed = row["seed"]
        seeds.add(seed)
        key = seed, policy, row["day"]
        if key in rows:
            raise ValueError(f"duplicate checkpoint {key}")
        rows[key] = row
    if not seeds or set(rows) != set(product(seeds, POLICIES, DAYS)):
        raise ValueError("incomplete or unmatched campaign")
    traces = {}
    for seed, policy in product(sorted(seeds), POLICIES):
        group = [rows[seed, policy, day] for day in DAYS]
        if policy in SWITCHES:
            for row in group[:2]:
                if row != rows[seed, SWITCHES[policy], row["day"]]:
                    raise ValueError(f"unmatched first quarter for {seed} {policy}")
        previous = {}
        for row in group:
            delta = {k: row[k] - previous.get(k, 0) for k in COUNTERS}
            if (min(delta.values()) < 0 or delta["debt_days"] > delta["day"]
                    or delta["wins"] + delta["losses"] + delta["stalls"] > delta["day"]
                    or not 0 <= row["outbreaks"] <= row["districts"]
                    or row["hostile"] not in (0, 1) or row["alarm"] not in (0, 1)):
                raise ValueError(f"invalid daily counts for {seed} {policy}")
            previous = row
        # Both the forecast and the vote count only this quarter's work.
        traces[seed, policy] = group[:2] + [
            {**row, **{k: row[k] - group[1][k] for k in COUNTERS}} for row in group[2:]
        ]
    return traces


def politics(row):
    return bool(row["hostile"] and row["alarm"])


def adverse(row, minimum=(1, 3)):
    """Hostility needs a second concern and a shortfall in resolved cases."""
    concern = (row["alarm"] or 2 * row["debt_days"] > row["day"]
               or 2 * row["outbreaks"] > row["districts"])
    closed = row["wins"] + row["losses"] + row["ignored"]
    numerator, denominator = minimum
    return bool(row["hostile"] and concern and denominator * row["wins"] < numerator * closed)


def with_neglect(row):
    """Check whether a quarter without a win escapes scrutiny due to standing."""
    neglected = (row["wins"] == 0 and row["ignored"] > 0
                 and 2 * row["outbreaks"] > row["districts"])
    return neglected or adverse(row)


def outcome(trace, rule=adverse):
    # A forecast never counts as a vote. The first failure buys one full quarter.
    first, second = rule(trace[1]), rule(trace[3])
    if first:
        return "revoked" if second else "recovered"
    return "probation" if second else "clear"


def summarize(traces):
    print("policy runs warning60 probation90 warning150 recovered revoked new_probation "
          "politics_only revoked_25pct revoked_40pct with_neglect stalls")
    for policy in POLICIES:
        group = [trace for (_, p), trace in traces.items() if p == policy]
        results = [outcome(t) for t in group]
        print(policy, len(group), *(sum(adverse(t[i]) for t in group) for i in range(3)),
              *(results.count(r) for r in ("recovered", "revoked", "probation")),
              sum(outcome(t, politics) == "revoked" for t in group),
              *(sum(outcome(t, lambda r: adverse(r, threshold)) == "revoked" for t in group)
                for threshold in ((1, 4), (2, 5))),
              sum(outcome(t, with_neglect) == "revoked" for t in group),
              sum(t[1]["stalls"] + t[3]["stalls"] for t in group))
    unique = [t for (_, p), t in traces.items() if p not in SWITCHES]
    for i in (0, 2):
        failed = [t for t in unique if adverse(t[i + 1])]
        print("day", DAYS[i + 1], "fixed policies, adverse votes", len(failed),
              "without warning", sum(not adverse(t[i]) for t in failed))
    for switch, base in SWITCHES.items():
        pairs = [(outcome(traces[seed, base]), outcome(t))
                 for (seed, p), t in traces.items() if p == switch and adverse(t[1])]
        print(switch, "on probation", len(pairs), "saved by switch",
              pairs.count(("revoked", "recovered")), "lost by switch",
              pairs.count(("recovered", "revoked")))


if __name__ == "__main__":
    summarize(read_traces(sys.stdin))
