import csv
import unittest

from summarize_knacks import analyse


class Study(unittest.TestCase):
    def test_prior_work_and_newly_open_veteran_slot(self):
        rows = ["seed,style,day,result,agent,partner,returned,uncanny_cap,prior_ordinary,"
                "ordinary/A/2,uncanny/B/2,uncanny/C/2"]
        for style in ("discreet", "loud"):
            rows.extend([
                f"1,{style},0,win,1,0,1,1,A,2,2,1",
                f"1,{style},1,loss,1,0,1,2,A,2,2,1",
                f"1,{style},2,win,1,0,1,2,A,2,2,2",
            ])
        result = analyse(csv.reader(rows))["all"]
        self.assertEqual(result["veterans"], 2)
        self.assertEqual(result["second_uncanny"]["count"], 2)
        self.assertEqual(result["trained_deployed"], {"A": 2})
        self.assertEqual(result["catalogue"][0]["from_deeds"], 0)
        self.assertEqual(result["catalogue"][2]["converted"], 2)
        rows[-1] = rows[-1].replace("2,A", "1,A")
        with self.assertRaisesRegex(ValueError, "slots"):
            analyse(csv.reader(rows))

    def test_returnees_and_pairs_across_two_campaigns(self):
        header = ("seed,style,day,result,agent,partner,returned,ordinary/A/2,ordinary/B/2,"
                  "ordinary/C/2,ordinary/D/2,uncanny/E/2,pair/F/2")
        rows = [header]
        for style in ("discreet", "loud"):
            rows.extend([
                f"1,{style},0,win,1,0,1,1,0,0,0,0,0",
                f"1,{style},0,win,2,0,1,0,0,0,0,0,0",
                f"1,{style},0,win,1,2,1,0,0,0,0,0,1",
                f"1,{style},1,wait,0,0,0,0,0,0,0,0,0",
                f"1,{style},2,loss,2,0,1,0,0,0,0,0,0",
                f"1,{style},2,loss,1,0,1,2,2,2,1,1,0",
                f"1,{style},2,loss,1,2,1,0,0,0,0,0,2",
                f"1,{style},3,loss,1,0,0,0,0,0,0,0,0",
            ])
        study = analyse(csv.reader(rows))
        both = study["all"]
        self.assertEqual((both["returned"], both["pairs"]), (4, 2))
        self.assertEqual(both["all_ordinary"]["median_return"], 2)
        self.assertEqual(both["all_ordinary"]["median_day"], 2)
        self.assertEqual(both["all_ordinary"]["cumulative"], [0, 0, 2, 2])
        self.assertEqual(both["ordinary_slots"], [2, 0, 0, 2])
        self.assertEqual(both["sole_first_ordinary"], {})
        self.assertEqual(both["triples"], [dict(knacks=("A", "B", "C"), count=2)])
        self.assertEqual([r["one_away"] for r in both["catalogue"]], [2, 0, 0, 0, 2, 2])
        self.assertEqual([r["converted"] for r in both["catalogue"]], [2, 0, 0, 0, 0, 2])
        self.assertEqual(study["loud"]["first_ordinary"]["count"], 1)
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            analyse(csv.reader(rows[:-1]))
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            analyse(csv.reader(rows + rows[-1:]))


if __name__ == "__main__":
    unittest.main()
