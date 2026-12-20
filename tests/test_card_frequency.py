import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).parents[1] / "scripts" / "check_readmes.py"
SPEC = importlib.util.spec_from_file_location("check_readmes", SCRIPT)
check_readmes = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules[SPEC.name] = check_readmes
SPEC.loader.exec_module(check_readmes)

DCK = """[metadata]
Name=Test Deck
[Commander]
1 Unique Commander|TST|[1]
[main]
1 Unique Card|TST|[2]
1 Pair Card|TST|[3]
1 Trio Card|TST|[4]
1 Common Card|TST|[5]
1 Forest|TST|[6]
"""

COUNTS = {
    "unique commander": 1,
    "unique card": 1,
    "pair card": 2,
    "trio card": 3,
    "common card": 9,
    "forest": 10,
}


def readme(narrative: str) -> str:
    return (
        "# Unique Commander\n\n## Test Deck\n\n" + narrative + "\n\n## The Deck\n"
    )


class TierTests(unittest.TestCase):
    def test_boundaries(self):
        self.assertEqual(check_readmes.card_frequency_tier(1), "MUST")
        self.assertEqual(check_readmes.card_frequency_tier(2), "SHOULD")
        self.assertEqual(check_readmes.card_frequency_tier(3), "MAY")
        self.assertEqual(check_readmes.card_frequency_tier(4), "MAY")
        self.assertEqual(check_readmes.card_frequency_tier(5), "NEVER")
        self.assertEqual(check_readmes.card_frequency_tier(16), "NEVER")


class FrequencyGateTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        path = Path(tmp.name) / "decklist.dck"
        path.write_text(DCK, encoding="utf-8")
        self.cards = check_readmes.parse_decklist(path)

    def check(self, narrative):
        return check_readmes.check_card_frequency(readme(narrative), self.cards, COUNTS)

    def test_never_card_linked_is_hard_error(self):
        issues = self.check(
            "**[Unique Commander](https://scryfall.com/card/tst/1)** met "
            "[Unique Card](https://scryfall.com/card/tst/2) and "
            "[Common Card](https://scryfall.com/card/tst/5)."
        )
        errors = [i.message for i in issues if i.level == "ERROR"]
        self.assertEqual(len(errors), 1)
        self.assertIn("Common Card", errors[0])
        self.assertIn("NEVER", errors[0])

    def test_missing_must_card_is_hard_error(self):
        issues = self.check("**[Unique Commander](https://scryfall.com/card/tst/1)** alone.")
        errors = [i.message for i in issues if i.level == "ERROR"]
        self.assertEqual(len(errors), 1)
        self.assertIn("Unique Card", errors[0])
        self.assertIn("MUST", errors[0])

    def test_missing_should_card_is_warning_only(self):
        issues = self.check(
            "**[Unique Commander](https://scryfall.com/card/tst/1)** met "
            "[Unique Card](https://scryfall.com/card/tst/2)."
        )
        self.assertEqual([i.level for i in issues], ["WARNING"])
        self.assertIn("Pair Card", issues[0].message)

    def test_may_and_basic_land_are_exempt(self):
        issues = self.check(
            "**[Unique Commander](https://scryfall.com/card/tst/1)** met "
            "[Unique Card](https://scryfall.com/card/tst/2), "
            "[Pair Card](https://scryfall.com/card/tst/3), "
            "[Trio Card](https://scryfall.com/card/tst/4) in a "
            "[Forest](https://scryfall.com/card/tst/6)."
        )
        self.assertEqual(issues, [])

    def test_no_narrative_no_gate(self):
        issues = check_readmes.check_card_frequency("# Stub\n", self.cards, COUNTS)
        self.assertEqual(issues, [])


if __name__ == "__main__":
    unittest.main()
