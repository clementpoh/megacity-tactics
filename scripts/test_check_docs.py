"""Regression tests for the repository documentation gate."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from check_docs import check


class DocumentationTests(unittest.TestCase):
    def setUp(self):
        self.pages = {
            "docs/design/README.md": "[Story](narrative/story.md#reveal-1)",
            "docs/design/narrative/story.md": (
                "[Guide](../README.md)\n## Reveal\n## Reveal\n"
                "[Record](../../decisions/0001-choice.md)\n"
                "![Art](../../../art/a%20b.png)"
            ),
            "docs/decisions/README.md": "[ADR](0001-choice.md)",
            "docs/decisions/0001-choice.md": "# Choice",
            "art/a b.png": "",
        }

    def run_check(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            for name, body in self.pages.items():
                path = root / name
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_text(body, encoding="utf-8")
            return check(root, set(map(Path, self.pages)))

    def test_nested_topics_repeated_headings_and_examples(self):
        self.pages["README.md"] = (
            "[site](https://example.org)\n`[sample](old.md)`\n"
            "```md\n[example](old.md)\n```\n[ref]: docs/design/README.md"
        )
        self.assertEqual(self.run_check(), (6, []))

    def test_broken_links_include_source_and_line(self):
        self.pages["README.md"] = "[old](docs/design/ux.md)\n[bad](docs/design/README.md#missing)"
        self.assertEqual(self.run_check()[1], [
            "README.md:1: missing target docs/design/ux.md",
            "README.md:2: unknown heading docs/design/README.md#missing",
        ])

    def test_missing_entries_and_backlink(self):
        self.pages["docs/design/narrative/arc.md"] = "# Arc"
        self.pages["docs/decisions/0002-next.md"] = "# Next"
        errors = self.run_check()[1]
        self.assertEqual(len(errors), 3)
        self.assertIn("docs/design/README.md: add a link to docs/design/narrative/arc.md", errors)
        self.assertIn("docs/design/narrative/arc.md: link back to docs/design/README.md", errors)
        self.assertIn("docs/decisions/README.md: add a link to docs/decisions/0002-next.md", errors)

    def test_duplicate_decision_number(self):
        self.pages["docs/decisions/0001-other.md"] = "# Other"
        self.pages["docs/decisions/README.md"] += " [Other](0001-other.md)"
        errors = self.run_check()[1]
        self.assertEqual(len(errors), 1)
        self.assertIn("duplicate ADR 0001", errors[0])


if __name__ == "__main__":
    unittest.main()
