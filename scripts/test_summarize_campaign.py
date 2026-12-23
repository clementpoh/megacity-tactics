"""Campaign trial CSV invariants, including pre-extraction reports."""

import csv
from io import StringIO
import unittest

from summarize_campaign import FILING_POLICIES, POLICIES, RECIPIENT_POLICIES, cohorts


def sample(policies=POLICIES, **changes):
    # One colleague came back, another is still missing. The same patient
    # can be found on more than one dispatch.
    fields = dict(
        seed=1, days=4, stalls=0, wins=3, losses=1, grounded=0, skipped=0,
        variant="team", roster=3, missing=1, recruits=0, dead=0,
        left=2, found=3, returned=1, patient_deaths=0,
        pax_sent=2, pax_present=1, pax_listed=1, pax_fulfilled=0,
        listed=3, fulfilled=2,
    )
    stream = StringIO()
    writer = csv.DictWriter(stream, ["policy", *fields])
    writer.writeheader()
    for policy in policies:
        row = fields | changes if policy == "Discreet" else fields
        writer.writerow(dict(policy=policy, **row))
    stream.seek(0)
    return stream


class CampaignTests(unittest.TestCase):
    def test_matched_filings_exclude_different_dispatch_policies(self):
        self.assertEqual(tuple(cohorts(sample(reversed(FILING_POLICIES)))), FILING_POLICIES)
        for policies in [FILING_POLICIES[:-1], FILING_POLICIES + ("Political",)]:
            with self.assertRaises(ValueError):
                cohorts(sample(policies))

    def test_recipients_require_all_seven_policies_and_no_controls(self):
        self.assertEqual(tuple(cohorts(sample(reversed(RECIPIENT_POLICIES)))), RECIPIENT_POLICIES)
        for policies in [RECIPIENT_POLICIES[:-1], RECIPIENT_POLICIES + ("Selective",)]:
            with self.assertRaisesRegex(ValueError, "policy set"):
                cohorts(sample(policies))

    def test_historical_csv(self):
        stream = StringIO("seed,policy,days,stalls\n" + "".join(
            f"1,{policy},25,0\n" for policy in POLICIES
        ))
        self.assertEqual(list(cohorts(stream)), list(POLICIES))

    def test_missing_is_a_balance_and_patient_death_counts_once(self):
        self.assertEqual(cohorts(sample())["Discreet"][1]["missing"], 1)
        cohorts(sample(patient_deaths=1, dead=1, missing=0))
        for changes in [dict(missing=2), dict(dead=1), dict(returned=4)]:
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "roster"):
                cohorts(sample(**changes))

    def test_pax_and_other_contracts_must_both_balance(self):
        for changes in [dict(pax_present=3), dict(pax_fulfilled=2), dict(fulfilled=3)]:
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "cover"):
                cohorts(sample(**changes))

    def test_reject_mixed_controls_and_double_counted_days(self):
        with self.assertRaisesRegex(ValueError, "variant"):
            cohorts(sample(variant="first-out"))
        with self.assertRaisesRegex(ValueError, "days"):
            cohorts(sample(skipped=1))


if __name__ == "__main__":
    unittest.main()
