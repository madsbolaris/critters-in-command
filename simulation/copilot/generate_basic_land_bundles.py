#!/usr/bin/env python3
"""Mechanically derive basic-land XMage verification bundles from Plains's proven bundle.

Template (do not edit the generator's inputs by hand): Plains
(simulation/references/xmage/cards/plains/ + its adapter
simulation/xmage-adapter/src/CicGeneratedPlainsTest.java, 6 required scenarios).

Per-card variation is substitution only: card name, mana color, and the funding land of
the Twiddle and Pithing Needle scenarios. Plains funds them with an Island; a blue basic
(Island itself) is funded with a Plains instead, because XMage's activateAbility taps the
first permanent whose ability text matches, so the funding land must never share the
tested land's mana ability. Every replacement asserts it matched, so template drift fails
loudly instead of silently producing a wrong adapter.

Usage:
    python3 simulation/copilot/generate_basic_land_bundles.py [slug ...]
    # no slugs: generate Island and Swamp
    # --mage-dir PATH: XMage checkout (default ~/workspace/mage)

Then verify each card with the live suite:
    CIC_MAVEN=~/workspace/mage-offline-populate/mvn-offline.sh \
      simulation/xmage-adapter/run.sh <slug> ~/workspace/mage
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

SIMULATION = Path(__file__).resolve().parent.parent

# name, slug, color letter, Capitalized color, lowercase color, ManaType
CARDS = [
    dict(name="Island", slug="island", letter="U", color="Blue", lower="blue", mana="BLUE"),
    dict(name="Swamp", slug="swamp", letter="B", color="Black", lower="black", mana="BLACK"),
]


def sub(text: str, old: str, new: str, minimum: int = 1) -> str:
    count = text.count(old)
    if count < minimum:
        raise ValueError(f"template drift: {old!r} matched {count} times, expected >= {minimum}")
    return text.replace(old, new)


def adapter(card: dict, template: str) -> str:
    name = card["name"]
    text = template
    # The funding land first (it must never share the tested land's mana ability).
    if card["letter"] == "U":
        text = sub(text, 'private static final String ISLAND = "Island";',
                   'private static final String FUNDING = "Plains";')
        text = sub(text, 'private static final String BLUE_ABILITY = "{T}: Add {U}";',
                   'private static final String FUNDING_ABILITY = "{T}: Add {W}";')
    else:
        text = sub(text, 'private static final String ISLAND = "Island";',
                   'private static final String FUNDING = "Island";')
        text = sub(text, 'private static final String BLUE_ABILITY = "{T}: Add {U}";',
                   'private static final String FUNDING_ABILITY = "{T}: Add {U}";')
    text = sub(text, "playerA, ISLAND, 1)", "playerA, FUNDING, 1)", 2)
    text = sub(text, "playerA, BLUE_ABILITY)", "playerA, FUNDING_ABILITY)", 2)
    text = sub(text, "assertTappedCount(ISLAND, true, 1)", "assertTappedCount(FUNDING, true, 1)", 2)
    if card["letter"] == "U":
        # Twiddle costs {U}, which a Plains cannot pay, and every other blue land shares the
        # tested ability text: the untap scenario is funded by Birds of Paradise's distinct
        # "any color" ability with a real Blue choice (proven in Birds of Paradise's suite).
        text = sub(text, '    private static final String UPWELLING = "Upwelling";',
                   '    private static final String TWIDDLE_FUNDING = "Birds of Paradise";\n'
                   '    private static final String TWIDDLE_FUNDING_ABILITY = '
                   '"{T}: Add one mana of any color";\n'
                   '    private static final String UPWELLING = "Upwelling";')
        start = text.index("public void untapAllowsSecondManaActivation()")
        end = text.index("    @Test", start)
        method = text[start:end]
        method = sub(method, "playerA, FUNDING, 1)", "playerA, TWIDDLE_FUNDING, 1)")
        method = sub(method, "playerA, FUNDING_ABILITY);",
                     'playerA, TWIDDLE_FUNDING_ABILITY);\n        setChoice(playerA, "Blue");')
        method = sub(method, "assertTappedCount(FUNDING, true, 1)",
                     "assertTappedCount(TWIDDLE_FUNDING, true, 1)")
        text = text[:start] + method + text[end:]
    # The tested land.
    text = sub(text, "CicGeneratedPlainsTest", f"CicGenerated{name}Test")
    text = sub(text, 'private static final String PLAINS = "Plains";',
               f'private static final String TESTED = "{name}";')
    text = sub(text, "PLAINS", "TESTED", 5)
    text = sub(text, 'WHITE_ABILITY = "{T}: Add {W}"', f'OWN_ABILITY = "{{T}}: Add {{{card["letter"]}}}"')
    text = sub(text, "WHITE_ABILITY", "OWN_ABILITY", 5)
    text = sub(text, "ManaType.WHITE", f"ManaType.{card['mana']}", 4)
    # assertNoNonWhite: the tested color's zero assertion becomes White's.
    text = sub(text, f"assertManaPool(player, ManaType.{card['mana']}, 0);",
               "assertManaPool(player, ManaType.WHITE, 0);")
    text = sub(text, "assertNoNonWhite", f"assertNoNon{card['color']}", 2)
    text = sub(text, "tapProducesExactlyOneWhite", f"tapProducesExactlyOne{card['color']}")
    text = sub(text, "tappedPlainsCannotActivateAgain", f"tapped{name}CannotActivateAgain")
    text = sub(text, "opponentCannotActivateYourPlains", f"opponentCannotActivateYour{name}")
    text = sub(text, "newlyPlayedPlainsCanProduceMana", f"newlyPlayed{name}CanProduceMana")
    lower = name.lower()
    text = sub(text, '"plains ', f'"{lower} ')
    text = sub(text, " plains ", f" {lower} ")
    if "Plains" in text.replace('"Plains"', ""):
        raise ValueError("template drift: a Plains reference survived substitution")
    return text


def scenarios(card: dict, template: dict) -> dict:
    text = json.dumps(template)
    text = sub(text, '"card": "Plains"', f'"card": "{card["name"]}"')
    text = sub(text, "tapProducesExactlyOneWhite", f"tapProducesExactlyOne{card['color']}")
    text = sub(text, "tappedPlainsCannotActivateAgain", f"tapped{card['name']}CannotActivateAgain")
    text = sub(text, "opponentCannotActivateYourPlains", f"opponentCannotActivateYour{card['name']}")
    text = sub(text, "newlyPlayedPlainsCanProduceMana", f"newlyPlayed{card['name']}CanProduceMana")
    text = sub(text, "white mana", f"{card['lower']} mana", 3)
    return json.loads(text)


def guidance(card: dict) -> str:
    name, letter, lower = card["name"], card["letter"], card["lower"]
    funding, funding_letter, funding_color = (
        ("Plains", "W", "white") if letter == "U" else ("Island", "U", "blue"))
    return (
        "Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.\n"
        f"{name} is a basic Land - {name}, not a creature. Its ability prefix is\n"
        f"`{{T}}: Add {{{letter}}}`. Each activation adds exactly ONE {lower} mana and no other color.\n"
        "Use Upwelling in mana assertions and strict choices in every test.\n"
        f"For Twiddle, its controller chooses boolean true to untap a tapped {name}.\n"
        + (f"Twiddle costs {{U}}: fund it with a separate Birds of Paradise's\n"
           "`{T}: Add one mana of any color` and a real Blue choice; do not auto-pay with\n"
           f"{name}.\n" if letter == "U" else
           f"Fund Twiddle with a separate {funding}; do not auto-pay with {name}.\n")
        + 
        f"For Pithing Needle, playerA pre-produces {funding_color} from a separate {funding}, then\n"
        f"casts Needle on playerA's main phase naming {name}, and only then activates\n"
        f"{name}. Pithing Needle is a sorcery-speed artifact, not an instant.\n"
        f"The funding land is never {'an' if name[0] in 'AEIOU' else 'a'} {name}: XMage taps the first permanent whose\n"
        f"ability text matches, so it must not share `{{T}}: Add {{{letter}}}`"
        f" (it adds {{{funding_letter}}}).\n"
        f"For the new-land test put {name} in hand and use the real `playLand` command.\n"
        f"Assert mana using `assertManaPool(playerA, ManaType.{card['mana']}, 1)` (2 after retap),\n"
        "plus tapped count, unchanged life 20, and zero other colors.\n"
        "Use player-specific stack waits and stop at turn 1 POSTCOMBAT_MAIN.\n"
        f"Derived mechanically from Plains's proven bundle by\n"
        "`simulation/copilot/generate_basic_land_bundles.py`.\n"
    )


def generate(card: dict, mage_dir: Path) -> list[Path]:
    template_dir = SIMULATION / "references" / "xmage" / "cards" / "plains"
    card_dir = SIMULATION / "references" / "xmage" / "cards" / card["slug"]
    card_dir.mkdir(parents=True, exist_ok=True)
    source_path = mage_dir / "Mage" / "src" / "main" / "java" / "mage" / "cards" / "basiclands" / f"{card['name']}.java"
    if not source_path.is_file():
        raise FileNotFoundError(f"missing XMage source {source_path}")
    source = source_path.read_bytes()
    metadata = json.loads((template_dir / "card.json").read_text())
    metadata.update(
        name=card["name"],
        slug=card["slug"],
        xmage_class=card["name"],
        source_sha256=hashlib.sha256(source).hexdigest(),
        generated_module=card["slug"],
        adapter_class=f"CicGenerated{card['name']}Test",
    )
    (card_dir / "source.java").write_bytes(source)
    (card_dir / "card.json").write_text(json.dumps(metadata, indent=2) + "\n")
    manifest = scenarios(card, json.loads((template_dir / "scenarios.json").read_text()))
    (card_dir / "scenarios.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (card_dir / "adapter-guidance.md").write_text(guidance(card))
    template = (SIMULATION / "xmage-adapter" / "src" / "CicGeneratedPlainsTest.java").read_text()
    adapter_text = adapter(card, template)
    adapter_path = SIMULATION / "xmage-adapter" / "src" / f"CicGenerated{card['name']}Test.java"
    adapter_path.write_text(adapter_text)
    import re
    methods = sorted(re.findall(r"public void (\w+)\(\)", adapter_text))
    required = sorted(s["method"] for s in manifest["required_scenarios"])
    if methods != required:
        raise ValueError(f"{card['slug']}: adapter methods {methods} != manifest {required}")
    return [card_dir / "card.json", card_dir / "source.java", card_dir / "scenarios.json",
            card_dir / "adapter-guidance.md", adapter_path]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("slugs", nargs="*", help="card slugs (default: island swamp)")
    parser.add_argument("--mage-dir", type=Path, default=Path.home() / "workspace" / "mage")
    args = parser.parse_args(argv)
    wanted = set(args.slugs)
    selected = [card for card in CARDS if not wanted or card["slug"] in wanted]
    if wanted and len(selected) != len(wanted):
        raise SystemExit(f"unknown card slug(s): {sorted(wanted - {c['slug'] for c in CARDS})}")
    for card in selected:
        print(f"{card['slug']}: wrote {len(generate(card, args.mage_dir))} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
