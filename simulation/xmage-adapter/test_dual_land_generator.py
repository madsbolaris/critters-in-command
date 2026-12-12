"""Regression tests for copilot/generate_dual_land_bundles.py (no files written)."""

import importlib.util
import re
import unittest
from pathlib import Path

SIMULATION = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location(
    "generate_dual_land_bundles",
    SIMULATION / "copilot" / "generate_dual_land_bundles.py",
)
generator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(generator)

TAIGA_ADAPTER = (SIMULATION / "xmage-adapter" / "src" / "CicGeneratedTaigaTest.java").read_text()
TAIGA_GUIDANCE = (
    SIMULATION / "references" / "xmage" / "cards" / "taiga" / "adapter-guidance.md"
).read_text()


def needle_method(adapter: str) -> str:
    start = adapter.index("public void pithingNeedleDoesNotStopEitherManaAbility()")
    return adapter[start:adapter.index("    @Test", start)]


class NeedleFundingTests(unittest.TestCase):
    def test_needle_funding_never_shares_a_mana_ability_with_the_dual(self):
        # XMage's activateManaAbility taps the FIRST permanent whose ability text
        # matches, so funding must use a color the dual cannot produce.
        for card in generator.ORIGINALS:
            funding = generator.needle_funding_color(card)
            self.assertNotIn(funding, card["colors"], card["name"])
            method = needle_method(generator.original_adapter(card, TAIGA_ADAPTER))
            land = generator.COLORS[funding][3]
            self.assertIn(f'addCard(Zone.BATTLEFIELD, playerA, "{land}");', method)
            first = re.search(r'activateManaAbility\([^;]*"\{T\}: Add \{(\w)\}"', method)
            self.assertEqual(first.group(1), funding, card["name"])
            # Each later activation names one of the dual's own colors, which the
            # funding basic cannot produce.
            later = re.findall(r'"\{T\}: Add \{(\w)\}"', method)[1:]
            self.assertTrue(later and set(later) <= set(card["colors"]), card["name"])

    def test_non_blue_duals_keep_the_proven_island_funding(self):
        for card in generator.ORIGINALS:
            if "U" in card["colors"]:
                continue
            self.assertEqual(generator.needle_funding_color(card), "U")
            self.assertIn(
                "pre-produces blue with its separate Island",
                generator.original_guidance(card, TAIGA_GUIDANCE),
            )

    def test_blue_dual_guidance_names_the_unambiguous_funding_land(self):
        for slug in ("tropical-island", "tundra", "volcanic-island"):
            card = next(card for card in generator.ORIGINALS if card["slug"] == slug)
            guidance = generator.original_guidance(card, TAIGA_GUIDANCE)
            self.assertIn("pre-produces black with its separate Swamp", guidance)
            self.assertNotIn("pre-produces blue with its separate Island", guidance)


if __name__ == "__main__":
    unittest.main()
