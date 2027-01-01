from collections import Counter
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from scripts import oracle_matrix as matrix


class OracleMatrixTests(unittest.TestCase):
    def test_report_matches_each_live_and_compiled_deck(self):
        text = matrix.REPORT.read_text()
        matrix.check_log()
        for title, name in (("Bello", "dumpster-dig"), ("Baylen", "baylen")):
            compiled = Path(f"simulation/reports/{name}.compile.json")
            matrix.check_deck(matrix.DECKS[name], compiled)
            quantities = Counter()
            for card in json.loads(compiled.read_text())["cards"]:
                quantities[card["name"]] += card["quantity"]
            section = text.split(f"\n## {title}\n")[1].split("\n## ")[0]
            actual = []
            for line in section.splitlines():
                if line.startswith("| ") and line[2].isdigit():
                    qty, card, play, status, evidence = (cell.strip() for cell in line.split("|")[1:-1])
                    self.assertTrue(play and status and evidence, card)
                    actual.append((card, int(qty)))
            self.assertCountEqual(actual, quantities.items())

    def test_preview_only_and_distinct_combinations(self):
        output = StringIO()
        argv = "matrix gap --kinds land,cast,land --salts 0,4 --seeds 2,3".split()
        with patch("sys.argv", argv), patch.object(matrix.subprocess, "run") as run, redirect_stdout(output):
            matrix.main()
        run.assert_not_called()
        lines = output.getvalue().splitlines()
        self.assertIn("8 arms, 20 seed runs", lines[0])
        self.assertEqual(len(set(line.split(": ")[1] for line in lines[1:])), 8)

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

    def test_no_evidence_for_empty_or_census_only_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "result.jsonl"
            path.touch()
            self.assertEqual(matrix.observed("gap", path, {"salts": 4}), "No matching decisions")
            path.write_text('{"kind":"cast","options":[[0,"cast",[]],[1,"hold",[]]]}\n')
            self.assertIn("Census only", matrix.observed("gap", path, {"salts": 0}))
            with patch.object(matrix, "REPORT", path), self.assertRaises(ValueError):
                matrix.check_log()
