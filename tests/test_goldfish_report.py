import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from scripts import goldfish_report as report
from scripts.append_report import append_batch


class BenchmarkHistoryTests(unittest.TestCase):
    def test_main_history_records_cached_revisions_once_and_rejects_mismatches(self):
        with tempfile.TemporaryDirectory() as tmp:
            history = Path(tmp) / "benchmarks.jsonl"
            history.touch()
            batch = Path(tmp) / "batch.jsonl"
            for revision in ("1234567", "7654321"):
                batch.write_text("".join(json.dumps({"deck": d, "status": "cached", "revision": revision}) + "\n"
                                         for d in ("baylen", "bello")))
                append_batch(history, batch, revision, 1, 2)
                append_batch(history, batch, revision, 3, 4)
            with self.assertRaisesRegex(ValueError, "revision"):
                append_batch(history, batch, "invalid", 5, 6)
            rows = [json.loads(line) for line in history.read_text().splitlines()]
            self.assertEqual([(r["revision"], r["deck"], r["artifact_id"]) for r in rows],
                             [(rev, deck, 2) for rev in ("1234567", "7654321") for deck in ("baylen", "bello")])

    def test_published_benchmarks_have_complete_game_counts(self):
        seen = set()
        with Path("simulation/reports/oracle/benchmarks.jsonl").open() as history:
            for line in history:
                row = json.loads(line)
                key = row["revision"], row["deck"]
                self.assertNotIn(key, seen)
                seen.add(key)
                self.assertEqual(row["games"] + len(row["failed_seeds"]), row["attempts"])
                self.assertEqual(sum(row["outcome_counts"].values()), row["games"])


class GoldfishCacheTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.cache = Path(directory.name)
        self.decks = [self.cache / name for name in report.DECKS]
        for deck in self.decks:
            deck.write_text(json.dumps([deck.name]))
        self.settings = {"games": 5, "max_turns": 40, "rustc": "test"}

    @patch("scripts.goldfish_report.subprocess.check_output")
    def test_per_deck_reuse_and_shared_changes(self, run):
        run.return_value = json.dumps({
            "games": 5, "max_turns": 40, "outcome_counts": {"opponents_defeated": 5},
        }).encode()

        def statuses(binary):
            return [report.measure(self.cache, binary, deck, deck.name, self.settings)[1]
                    for deck in self.decks]

        with patch.dict("os.environ", {"CIC_SEED_OFFSET": "42"}):
            self.assertEqual(statuses("original"), ["simulated", "simulated"])
        self.assertNotIn("CIC_SEED_OFFSET", run.call_args.kwargs["env"])
        self.decks[0].write_text(json.dumps([self.decks[0].name], indent=4))
        self.decks[1].write_text('["new deck"]')
        self.assertEqual(statuses("original"), ["cached", "simulated"])
        self.assertEqual(statuses("new engine"), ["simulated", "simulated"])
        self.decks[1].write_text(json.dumps([self.decks[1].name]))
        self.assertEqual(statuses("original"), ["cached", "cached"])
        self.assertEqual(run.call_count, 5)

    @patch("scripts.goldfish_report.subprocess.check_output")
    def test_excluded_seeds_account_for_attempts_but_not_outcomes(self, run):
        run.return_value = json.dumps({
            "games": 2047, "max_turns": 40, "outcome_counts": {"opponents_defeated": 2047},
            "failed_seeds": {"2048": "P59"},
        }).encode()
        settings = dict(self.settings, games=2048)
        args = (self.cache, "binary", self.decks[1], "Baylen, the Haymaker", settings)
        report.measure(*args)
        self.assertEqual(report.measure(*args), (run.return_value, "cached"))
        self.assertEqual(run.call_count, 1)

    @patch("scripts.goldfish_report.subprocess.check_output")
    def test_incomplete_output_never_cached(self, run):
        run.return_value = b'{"games":5,"max_turns":40,"outcome_counts":{"turn_limit":4}}'
        with self.assertRaisesRegex(ValueError, "Incomplete planner output"):
            report.measure(self.cache, "binary", self.decks[0], "Bello", self.settings)
        self.assertFalse(list(self.cache.glob("*.json")))
