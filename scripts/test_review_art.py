"""Review checks run without Blender, ffmpeg or a graphics adapter."""

import json
import struct
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

import review_art as review
import review_atlas as atlas
import review_cast as cast


class CastTests(unittest.TestCase):
    def test_trace_requires_two_complete_ordered_views(self):
        log = "1048576 maximum resident set size"
        rows = ["pixels,1280,720"] + [
            f"sample,{view},12" for view in cast.VIEWS for _ in range(120)
        ]
        rows[-1] = "sample,orbit,51"
        run = cast.read_trace("\n".join(rows), log)
        summary = cast.summarize([run])
        self.assertEqual((summary["p95"], summary["worst"], summary["missed"]), (12, 51, 1))
        for bad in (rows[:-1], rows + rows[-1:], rows[:-1]+["sample,deployment,1"],
                    rows[:-1]+["sample,orbit,nan"]):
            with self.assertRaises(ValueError):
                cast.read_trace("\n".join(bad), log)
        with self.assertRaises(ValueError):
            cast.summarize([run, dict(run, pixels=[2560, 1440])])

    def test_ensemble_requires_every_view_and_a_matching_baseline(self):
        with TemporaryDirectory() as tmp:
            folder = Path(tmp)
            data = dict(version=cast.VERSION, pixels=[1280, 720], ensemble=True)
            for key in cast.ENSEMBLE:
                (folder / f"{key}.mp4").write_bytes(b"test")
                for frame in cast.stills(key):
                    path = folder / f"{key}-{frame:03}.png"
                    path.write_bytes(b"\x89PNG\r\n\x1a\n" + bytes(8) + struct.pack(">II",1280,720)
                                     + bytes(4) + b"IEND" + bytes(4))
            cast.validate(folder, data)
            (folder / "cast.json").write_text(json.dumps(dict(data, ensemble=False)))
            with self.assertRaisesRegex(ValueError, "Different casts"):
                cast.publish(folder,[dict(pixels=data["pixels"], ms=[10], rss=1)], folder, True)
            (folder / "shell-075.png").unlink()
            with self.assertRaises(FileNotFoundError):
                cast.validate(folder, data)

    def test_review_needs_every_still_and_both_camera_scales(self):
        with TemporaryDirectory() as tmp:
            folder = Path(tmp)
            data = dict(version=cast.VERSION, pixels=[1280, 720])
            for key in cast.SCENES:
                (folder / f"{key}.mp4").write_bytes(b"test")
                for frame in cast.stills(key):
                    path = folder / f"{key}-{frame:03}.png"
                    path.write_bytes(b"\x89PNG\r\n\x1a\n" + bytes(8) + struct.pack(">II", 1280,720)
                                     + bytes(4) + b"IEND" + bytes(4))
            cast.validate(folder, data)
            with self.assertRaises(ValueError):
                cast.validate(folder, dict(data, pixels=[2560, 1440]))
            (folder / "hollow-190.png").unlink()
            with self.assertRaises(FileNotFoundError):
                cast.validate(folder, data)


class AtlasTests(unittest.TestCase):
    def test_registry_needs_both_wings_and_distinct_keys(self):
        rows = [
            f"wing|{i}|key-{i}|Place {i // 2}|{['Front', 'Service'][i % 2]}|A|1"
            for i in range(60)
        ]
        self.assertEqual(len(atlas.registry(rows, None)), 60)
        self.assertEqual(atlas.registry(rows[:1], "key-0")[0][1], "Place 0")
        for last in [
            [],
            [rows[-1].replace("Service", "Front")],
            [rows[-1].replace("key-59", "key-58")],
        ]:
            with self.assertRaises(ValueError):
                atlas.registry(rows[:-1] + last, None)
        with self.assertRaises(ValueError):
            atlas.registry(rows[:1], "key-2")

    def test_match_phases_and_keep_long_frames(self):
        phases = ["city", "trouble", "dusk"]
        lines = [
            f"intervals,0,{phase},1280,720," + "11," * 39 + "100" for phase in phases
        ]
        size, values = atlas.intervals(lines, phases, 1)
        self.assertEqual(size, [1280, 720])
        self.assertEqual(atlas.summary(values[0]), [11, 11, 100, 1, 40])
        for bad in (
            lines[:-1],
            lines[::-1],
            lines + lines,
            [lines[0].replace("1280", "2560"), *lines[1:]],
            [lines[0][:-4], *lines[1:]],
            [lines[0].replace("100", "nan"), *lines[1:]],
        ):
            with self.assertRaises(ValueError):
                atlas.intervals(bad, phases, 1)


class ReviewTests(unittest.TestCase):
    def test_routes_match_the_playable_sections(self):
        for site, section, live, count in [
            ("market", "market", "market-live", 11),
            ("glasshouse", "amarant", "amarant", 8),
        ]:
            spec = review.recipe(site)
            self.assertEqual((spec["section"], spec["live"]), (section, live))
            self.assertEqual(len(spec["frames"]), count)
            self.assertEqual(spec["frames"][0], "Deployment")

    def test_different_site_or_camera_recipe_cannot_be_compared(self):
        with TemporaryDirectory() as temp:
            folder = Path(temp)
            for recipe in (
                review.recipe("market"),
                {**review.recipe("glasshouse"), "fps": 60},
            ):
                (folder / "review.json").write_text(json.dumps({"recipe": recipe}))
                with self.assertRaisesRegex(ValueError, "does not match"):
                    review.baseline(folder, review.recipe("glasshouse"))

    def test_frame_gaps_and_bad_dimensions_abort_the_review(self):
        with TemporaryDirectory() as temp:
            folder = Path(temp)
            path = folder / "0001.png"
            path.write_bytes(
                b"\x89PNG\r\n\x1a\n"
                + bytes(8)
                + struct.pack(">II", 320, 200)
                + bytes(4)
                + b"IEND"
                + bytes(4)
            )
            with self.assertRaisesRegex(ValueError, "consecutive"):
                review.check_frames(folder, 2)
            path.rename(folder / "0000.png")
            with self.assertRaisesRegex(ValueError, "resolution"):
                review.check_frames(folder, 1)

    def test_memory_units_and_alternating_order(self):
        self.assertEqual(review.peak_mib("1048576 maximum resident set size"), 1)
        self.assertEqual(review.peak_mib("Maximum resident set size (kbytes): 1024"), 1)
        self.assertEqual(list(review.schedule(["A", "B"], 3)), list("ABBAAB"))

    def test_one_hitch_must_remain_visible_even_when_p95_looks_good(self):
        with TemporaryDirectory() as temp:
            path = Path(temp) / "timing.csv"
            text = "run,peak_mib,view,frame,interval_ms\n" + "".join(
                f"1,204,{key},{i},16\n" for key in review.VIEWS for i in range(120)
            )
            path.write_text(text.replace("opening,4,16", "opening,4,1020"))
            result = review.saved_stats(path, 1)
            self.assertEqual(result["opening p95 (ms)"], 16)
            self.assertEqual(result["Worst frame (ms)"], 1020)
            self.assertEqual(result["Frames over 33.3 ms"], 1)
            path.write_text(text.replace("1,204,orbit,4,16\n", ""))
            with self.assertRaisesRegex(ValueError, "Incomplete"):
                review.saved_stats(path, 1)

    def test_intervals_and_run_medians(self):
        text = "".join(
            "pixels,1280,720\n" + "".join(f"sample,{key},{n}\n" for n in range(1, 121))
            for key in review.VIEWS
        )
        pixels, samples = review.parse_samples(text)
        self.assertEqual(pixels, [1280, 720])
        sample = {"rss": 8, **samples}
        outlier = {"rss": 50, **{key: [500] * 120 for key in review.VIEWS}}
        summary = review.stats([sample, outlier, sample])
        self.assertEqual(summary["Peak RSS (MiB)"], 8)
        self.assertEqual(summary["opening median (ms)"], 60.5)
        self.assertEqual(summary["orbit p95 (ms)"], 114)
        for bad in [
            text.replace("1280", "1440", 1),
            text.replace("sample,opening,1\n", ""),
            text.replace(",1\n", ",nan\n", 1),
        ]:
            with self.assertRaises(ValueError):
                review.parse_samples(bad)


if __name__ == "__main__":
    unittest.main()
