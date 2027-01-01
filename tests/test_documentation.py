from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib
import unittest
from urllib.parse import unquote, urlsplit

from scripts import research_report as research


def local_links(text):
    # Examples in the editorial skills include placeholder URLs and images.
    prose = re.sub(r"^ *```.*?^ *```[^\n]*|`[^`\n]+`", "", text, flags=re.MULTILINE | re.DOTALL)
    for match in re.finditer(r"\]\((<[^>]+>|[^)\n]+)\)", prose):
        url = urlsplit(match[1].strip("<>"))
        if not url.scheme and not url.netloc:
            yield unquote(url.path), unquote(url.fragment)


class DocumentationTests(unittest.TestCase):
    def test_link_examples_are_not_dependencies(self):
        text = "   ```\n[Name](scryfall link)\n   ```\n`[sample](...)` [Deck](<a b.md#deck>)"
        self.assertEqual(list(local_links(text)), [("a b.md", "deck")])

    def test_relative_links(self):
        files = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                                        text=True).split("\0")
        broken = []
        for name in files:
            page = Path(name)
            if page.suffix.lower() != ".md":
                continue
            for link, anchor in local_links(page.read_text()):
                target = page.parent / link if link else page
                if not target.exists():
                    broken.append(f"{page}: {link}")
                elif anchor and target.suffix == ".md":
                    headings = re.findall(r"^#+ (.+)$", target.read_text(), re.MULTILINE)
                    if anchor not in {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}:
                        broken.append(f"{page}: {link}#{anchor}")
        self.assertEqual(broken, [])

    def test_deck_navigation(self):
        config = tomllib.loads(Path("deckcheck.toml").read_text())
        index = Path("README.md").read_text()
        links = {path for path, _ in local_links(index)}
        decks = Path("decks")
        self.assertCountEqual(config["paths"].values(),
                              [str(p.parent.relative_to(decks)) for p in decks.rglob("decklist.dck")])
        for slug, path in config["paths"].items():
            folder = decks / path
            page = folder / "README.md"
            with self.subTest(deck=slug):
                self.assertIn(str(page), links)
                text = page.read_text()
                commander = (folder / "decklist.dck").read_text().split("[Commander]\n")[1].splitlines()[0]
                commander = commander.split("|")[0].split(" ", 1)[1]
                self.assertEqual((folder / "decklist.txt").read_text().splitlines()[0], "1 " + commander)
                self.assertIn(text.splitlines()[0], (f"# {commander}", f"# {commander} — {folder.name}"))
                self.assertIn(folder.name, text)
                self.assertIn(config["folders"][slug], text)
                for analysis in folder.glob("*_analysis.md"):
                    self.assertIn(folder.name, analysis.read_text().splitlines()[0])

    def test_research_and_card_coverage(self):
        self.assertEqual((research.REPORTS / "findings.md").read_text(), research.findings())
        self.assertEqual((research.REPORTS / "shortcut-audit.md").read_text(), research.limitations())
        cards = [json.loads(line) for line in (research.DATA / "cards.jsonl").read_text().splitlines()]
        coverage = [json.loads(line) for line in (research.DATA / "coverage.jsonl").read_text().splitlines()]
        self.assertEqual(Counter((r["deck"], r["name"]) for r in cards),
                         Counter((r["deck"], r["name"]) for r in coverage))
        for item in coverage:
            self.assertIn(item["status"], ("supported", "held", "unsupported"))
            self.assertEqual(item["status"] == "held", bool(item["held"]))
            self.assertEqual(item["status"] == "unsupported", bool(item["unsupported"]))

    def test_research_ids_and_descriptions_are_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "limits.jsonl"
            path.write_text('{"id":"P2","description":"Timing"}\n' * 2)
            with self.assertRaisesRegex(ValueError, "duplicate P2"):
                list(research.records(path, ["description"]))
            path.write_text('{"id":"P2","description":""}\n')
            with self.assertRaisesRegex(ValueError, "missing or empty"):
                list(research.records(path, ["description"]))
