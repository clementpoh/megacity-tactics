"""The trial must measure consecutive votes and the chance to change course."""
import io
import unittest

from summarize_senate import DAYS, POLICIES, adverse, outcome, politics, read_traces, with_neglect


def record(**changes):
    return dict(dict(hostile=1, alarm=1, day=90, debt_days=0, outbreaks=0,
                     districts=4, wins=29, losses=31, ignored=30), **changes)


class SenateTests(unittest.TestCase):
    def test_politics_alone_cannot_close_a_productive_bureau(self):
        productive = record(wins=30, losses=30)
        self.assertTrue(politics(productive))
        self.assertFalse(adverse(productive))
        self.assertTrue(adverse(record()))
        self.assertFalse(adverse(record(wins=0, losses=0, ignored=0)))

    def test_requires_hostility_and_a_second_concern(self):
        self.assertFalse(adverse(record(hostile=0, debt_days=90, outbreaks=4)))
        self.assertFalse(adverse(record(alarm=0, debt_days=45, outbreaks=2)))
        self.assertTrue(adverse(record(alarm=0, debt_days=46)))
        self.assertTrue(adverse(record(alarm=0, outbreaks=3)))

    def test_neglect_check_still_requires_two_votes(self):
        idle = record(wins=0, losses=0, hostile=0, alarm=0, outbreaks=4)
        self.assertFalse(adverse(idle))
        self.assertTrue(with_neglect(idle))
        self.assertFalse(with_neglect(dict(idle, ignored=0)))
        self.assertFalse(with_neglect(dict(idle, wins=1)))
        self.assertEqual(outcome([idle] * 4, with_neglect), "revoked")

    def test_only_consecutive_failed_votes_revoke_the_charter(self):
        bad, good = record(), record(hostile=0)
        self.assertEqual(outcome([bad, good, bad, good]), "clear")
        self.assertEqual(outcome([bad, good, bad, bad]), "probation")
        self.assertEqual(outcome([bad, bad, bad, good]), "recovered")
        self.assertEqual(outcome([good, bad, good, bad]), "revoked")

    def test_second_quarter_can_recover_after_waiting(self):
        header = ("seed,policy,day,hostile,alarm,wins,losses,ignored,debt_days,"
                  "outbreaks,districts,stalls,aid\n")
        rows = [f"1,{p},{d},1,1,{max(0, d-90)},0,90,0,0,4,0,0\n"
                for p in POLICIES for d in DAYS]
        trace = read_traces(io.StringIO(header + "".join(rows)))[1, "wait_senate"]
        self.assertEqual([r["day"] for r in trace], [60, 90, 60, 90])
        self.assertEqual(trace[2]["ignored"], 0)
        self.assertEqual(outcome(trace), "recovered")
        for invalid in (rows[:-1], rows + rows[:1],
                        [r.replace("wait_senate,90,1", "wait_senate,90,0") for r in rows]):
            with self.assertRaises(ValueError):
                read_traces(io.StringIO(header + "".join(invalid)))


if __name__ == "__main__":
    unittest.main()
