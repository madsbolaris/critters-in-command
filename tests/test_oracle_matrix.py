from collections import Counter
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from scripts import oracle_matrix as matrix
from scripts import strategy_report as strategy
from scripts.append_report import append_batch


class OracleMatrixTests(unittest.TestCase):
    def test_report_matches_each_live_and_compiled_deck(self):
        cards = [json.loads(line) for line in strategy.CARDS.read_text().splitlines()]
        for deck, name in (("bello", "dumpster-dig"), ("baylen", "baylen")):
            compiled = Path(f"simulation/reports/{name}.compile.json")
            matrix.check_deck(matrix.DECKS[name], compiled)
            quantities = Counter()
            for card in json.loads(compiled.read_text())["cards"]:
                quantities[card["name"]] += card["quantity"]
            actual = [(c["name"], c["quantity"]) for c in cards if c["deck"] == deck]
            self.assertCountEqual(actual, quantities.items())
        for card in cards:
            self.assertTrue(card["strategy"] and card["implementation"], card["name"])
            self.assertIn(card["scope"], ("group", "card", "none"))
            self.assertEqual(bool(card["sources"]), card["scope"] != "none")
            self.assertTrue(set(card["sources"]) <= ({"T"} if card["deck"] == "baylen" else {"L", "G"}))
        for page, rendered in strategy.pages():
            self.assertEqual(page.read_text(), rendered, "Run python3 scripts/strategy_report.py")

    def test_published_history_is_readable(self):
        studies = [json.loads(line) for line in (strategy.ROOT / "studies.jsonl").read_text().splitlines()]
        ids = {study["id"] for study in studies}
        self.assertEqual(len(ids), len(studies))
        for study in studies:
            if "subset_of" in study:
                self.assertIn(study["subset_of"], ids)
        matrix.check_log()
        with matrix.RUNS.open() as log:
            for line in log:
                record = json.loads(line)
                self.assertIsInstance(record["metrics"], dict)
                self.assertTrue(record["params"]["seeds"] > 0 and record["recipe"])

    def test_preview_only_and_distinct_combinations(self):
        output = StringIO()
        argv = "matrix gap --kinds land,cast,land --salts 0,4 --seeds 2,3".split()
        with patch("sys.argv", argv), patch.object(matrix.subprocess, "run") as run, redirect_stdout(output):
            matrix.main()
        run.assert_not_called()
        lines = output.getvalue().splitlines()
        self.assertIn("8 arms, 20 seed runs", lines[0])
        self.assertEqual(len(set(line.split(": ")[1] for line in lines[1:])), 8)

    def test_ci_retries_do_not_duplicate_arms_but_repeat_experiments_are_distinct(self):
        with tempfile.TemporaryDirectory() as tmp:
            history = Path(tmp) / "runs.jsonl"
            history.touch()
            batch = Path(tmp) / "batch.jsonl"
            batch.write_text("".join(json.dumps({"revision": "1234567", "output": f"batch/{i}.json"}) + "\n"
                                     for i in (1, 2)))
            for artifact in (10, 10, 11):
                append_batch(history, batch, "12345678", 7, artifact)
            self.assertEqual([json.loads(line)["artifact_id"] for line in history.read_text().splitlines()],
                             [10, 10, 11, 11])

    def test_token_switches_and_seed_offset(self):
        args = matrix.parse_args("tokens --first 401 --draw spare,guarded --mana off".split())
        environments = [matrix.command_for(args, arm, "deck", "Baylen")[1]
                        for arm in matrix.permutations(args)]
        self.assertEqual([(e["CIC_SEED_OFFSET"], e["CIC_PLANNER_TOKENS"]) for e in environments], [
            ("400", "p24,pump=lethal,no-mana"),
            ("400", "p24,pump=lethal,draw-attackers,draw-guard,no-mana"),
        ])

    def test_reject_invalid_matrices(self):
        for flags in ("gap --kinds block", "gap --kinds all,cast", "mulligan --steps 9",
                      "tokens --first 0", "line --depth 0", "gap --kinds typo"):
            with self.subTest(flags=flags), redirect_stderr(StringIO()), self.assertRaises(SystemExit):
                matrix.parse_args(flags.split())

    def test_append_preserves_empty_and_census_results_and_rejects_truncated_log(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "result.jsonl"
            path.touch()
            log = Path(tmp) / "runs.jsonl"
            log.touch()
            with patch.object(matrix, "RUNS", log):
                matrix.record_run("gap", {"salts": 4}, 1, "rev", "gap", path)
                path.write_text('{"kind":"cast","options":[[0,"cast",[]],[1,"hold",[]]]}\n')
                matrix.record_run("gap", {"salts": 0}, 1, "rev", "gap --salts 0", path)
                empty, census = map(json.loads, log.read_text().splitlines())
                self.assertEqual(empty["metrics"]["rows"], 0)
                self.assertEqual((census["method"], census["metrics"]),
                                 ("census", {"rows": 1, "by_kind": {"cast": 1}, "options": 2}))
                log.write_text('{"partial":')
                with self.assertRaises(ValueError):
                    matrix.record_run("gap", {"salts": 4}, 1, "rev", "gap", path)
                self.assertEqual(log.read_text(), '{"partial":')
