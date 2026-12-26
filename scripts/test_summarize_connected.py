"""Check debt spells against daily balances, including recoveries at exactly zero."""
import unittest

from summarize_connected import COSTS, INCOME, debt


def campaign(*balances):
    run = {0: {"funds": "10", "therapy_unfunded": "0"}}
    for day in range(1, 61):
        balance = balances[min(day, len(balances)) - 1]
        change = balance - int(run[day - 1]["funds"])
        row = dict.fromkeys(INCOME + COSTS, "0")
        row.update(seed="1", policy="Pax", funds=str(balance), payments=str(max(change, 0)),
                   disclosure=str(max(-change, 0)), therapy_unfunded="0", switched="0")
        run[day] = row
    return run


class DebtTests(unittest.TestCase):
    def test_continuous_debt_and_reentry(self):
        relapsed = campaign(-5, -3, 0, -1, 1)
        relapsed[1]["therapy_unfunded"] = relapsed[2]["therapy_unfunded"] = "1"
        stats, flows = debt([campaign(-1), relapsed, campaign(0)])
        self.assertEqual(stats, dict(ever=2, recurring=1, spells=3, days=63,
                                     majority=1, therapy_blocked=1, switched=0))
        self.assertEqual(flows["payments"], 7)
        self.assertEqual(flows["disclosure"], 37)

    def test_refuses_an_unexplained_payment(self):
        run = campaign(0)
        run[8]["payments"] = "1"
        with self.assertRaisesRegex(ValueError, "Pax day 8"):
            debt([run])


if __name__ == "__main__":
    unittest.main()
