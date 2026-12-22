#!/usr/bin/env python3
"""Mechanically derive dual-land XMage verification bundles from proven templates.

Templates (do not edit the generator's inputs by hand):
  * Shocklands (9): Stomping Ground's bundle
    (simulation/references/xmage/cards/stomping-ground/ + its adapter
    simulation/xmage-adapter/src/CicGeneratedStompingGroundTest.java).
    Every shockland gets 26 required scenarios + the same 2 waived
    Blood Moon / Blood Sun scenarios (XMage diverges from CR 614.12,
    tracker https://github.com/magefree/mage/issues/4202).
  * Original duals (8: Badlands, Bayou, Plateau, Savannah, Scrubland,
    Tropical Island, Tundra, Volcanic Island): Taiga's bundle
    (8 scenarios, no waiver).

Per-card variation is substitution only: card name, mana colors, land
subtypes, and the scenario-specific support cards:
  * Forest shocklands keep the Nature's Lore scenario verbatim.
  * The 6 non-Forest shocklands replace it 1-for-1 with a Crop Rotation
    scenario (sacrifice a Forest, search any land, pay 2 on entry).
  * The fetch scenario uses the fetchland that can find the card:
    Wooded Foothills (Mountain/Forest), Marsh Flats (Plains/Swamp),
    Flooded Strand (Plains/Island).

Adapters are derived by method-scoped substitution on the proven adapter
text, never written from scratch. Every replacement asserts it matched,
so a template drift fails loudly instead of silently producing a wrong
adapter.

Usage:
    python3 simulation/copilot/generate_dual_land_bundles.py [slug ...]
    # no slugs: generate all 17 cards (9 shocklands + 8 original duals)
    # --mage-dir PATH: XMage checkout (default ~/workspace/mage)

Then verify each card with the live suite:
    CIC_MAVEN=~/workspace/mage-offline-populate/mvn-offline.sh \
      simulation/xmage-adapter/run.sh <slug> ~/workspace/mage
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

SIMULATION = Path(__file__).resolve().parent.parent
XMAGE_COMMIT = "9baa6fdd2c78aa525b21b42a637c418c272999c2"
WAIVER_REASON = (
    "Pinned XMage still offers the pay-2-life entry choice under Blood Sun, "
    "but CR 614.12 (Ixalan 2017) removes the entry replacement before it can "
    "apply, so no choice should be offered and the land enters untapped for "
    "free. Upstream XMage issue #4202, open since Nov 2017, no fix "
    "(architectural: XMage does not apply continuous effects to a permanent "
    "before it enters)."
)
WAIVER_TRACKER = "https://github.com/magefree/mage/issues/4202"

# letter -> (Capitalized word, lowercase word, ManaType, basic land, SubType)
COLORS = {
    "W": ("White", "white", "WHITE", "Plains", "PLAINS"),
    "U": ("Blue", "blue", "BLUE", "Island", "ISLAND"),
    "B": ("Black", "black", "BLACK", "Swamp", "SWAMP"),
    "R": ("Red", "red", "RED", "Mountain", "MOUNTAIN"),
    "G": ("Green", "green", "GREEN", "Forest", "FOREST"),
}

SHOCKLANDS = [
    dict(name="Blood Crypt", slug="blood-crypt", klass="BloodCrypt", pkg="mage.cards.b",
         subtypes=("Swamp", "Mountain"), colors=("B", "R"),
         farseek="Mountain", fetch="Wooded Foothills"),
    dict(name="Breeding Pool", slug="breeding-pool", klass="BreedingPool", pkg="mage.cards.b",
         subtypes=("Forest", "Island"), colors=("G", "U"),
         farseek="Island", fetch="Wooded Foothills"),
    dict(name="Godless Shrine", slug="godless-shrine", klass="GodlessShrine", pkg="mage.cards.g",
         subtypes=("Plains", "Swamp"), colors=("W", "B"),
         farseek="Plains", fetch="Marsh Flats"),
    dict(name="Hallowed Fountain", slug="hallowed-fountain", klass="HallowedFountain",
         pkg="mage.cards.h", subtypes=("Plains", "Island"), colors=("W", "U"),
         farseek="Plains", fetch="Flooded Strand"),
    dict(name="Overgrown Tomb", slug="overgrown-tomb", klass="OvergrownTomb", pkg="mage.cards.o",
         subtypes=("Swamp", "Forest"), colors=("B", "G"),
         farseek="Swamp", fetch="Wooded Foothills"),
    dict(name="Sacred Foundry", slug="sacred-foundry", klass="SacredFoundry", pkg="mage.cards.s",
         subtypes=("Mountain", "Plains"), colors=("R", "W"),
         farseek="Mountain", fetch="Wooded Foothills"),
    dict(name="Steam Vents", slug="steam-vents", klass="SteamVents", pkg="mage.cards.s",
         subtypes=("Island", "Mountain"), colors=("U", "R"),
         farseek="Island", fetch="Wooded Foothills"),
    dict(name="Temple Garden", slug="temple-garden", klass="TempleGarden", pkg="mage.cards.t",
         subtypes=("Forest", "Plains"), colors=("G", "W"),
         farseek="Plains", fetch="Wooded Foothills"),
    dict(name="Watery Grave", slug="watery-grave", klass="WateryGrave", pkg="mage.cards.w",
         subtypes=("Island", "Swamp"), colors=("U", "B"),
         farseek="Island", fetch="Flooded Strand"),
]

ORIGINALS = [
    dict(name="Badlands", slug="badlands", klass="Badlands", pkg="mage.cards.b",
         subtypes=("Swamp", "Mountain"), colors=("B", "R")),
    dict(name="Bayou", slug="bayou", klass="Bayou", pkg="mage.cards.b",
         subtypes=("Swamp", "Forest"), colors=("B", "G")),
    dict(name="Plateau", slug="plateau", klass="Plateau", pkg="mage.cards.p",
         subtypes=("Plains", "Mountain"), colors=("W", "R")),
    dict(name="Savannah", slug="savannah", klass="Savannah", pkg="mage.cards.s",
         subtypes=("Forest", "Plains"), colors=("G", "W")),
    dict(name="Scrubland", slug="scrubland", klass="Scrubland", pkg="mage.cards.s",
         subtypes=("Plains", "Swamp"), colors=("W", "B")),
    dict(name="Tropical Island", slug="tropical-island", klass="TropicalIsland",
         pkg="mage.cards.t", subtypes=("Forest", "Island"), colors=("G", "U")),
    dict(name="Tundra", slug="tundra", klass="Tundra", pkg="mage.cards.t",
         subtypes=("Plains", "Island"), colors=("W", "U")),
    dict(name="Volcanic Island", slug="volcanic-island", klass="VolcanicIsland",
         pkg="mage.cards.v", subtypes=("Island", "Mountain"), colors=("U", "R")),
]

ALL_CARDS = SHOCKLANDS + ORIGINALS


def sub(text: str, old: str, new: str, expect: int = 1) -> str:
    """Replace `old` with `new`, asserting it occurred exactly `expect` times."""
    count = text.count(old)
    if count != expect:
        raise ValueError(f"expected {expect} occurrence(s) of {old!r}, found {count}")
    return text.replace(old, new)


def sub_at_least(text: str, old: str, new: str, minimum: int = 1) -> str:
    count = text.count(old)
    if count < minimum:
        raise ValueError(f"expected at least {minimum} occurrence(s) of {old!r}, found {count}")
    return text.replace(old, new)


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def subtype_enum(basic_land_name: str) -> str:
    """SubType enum constant for a basic land name, e.g. "Swamp" -> "SWAMP"."""
    for vals in COLORS.values():
        if vals[3] == basic_land_name:
            return vals[4]
    raise ValueError(f"unknown basic land {basic_land_name!r}")
    return hashlib.sha256(path.read_bytes()).hexdigest()


def mage_source_path(mage_dir: Path, card: dict) -> Path:
    letter = card["pkg"].split(".")[-1]
    return mage_dir / "Mage.Sets" / "src" / "mage" / "cards" / letter / f"{card['klass']}.java"


def card_json(card: dict, source_sha: str) -> dict:
    return {
        "name": card["name"],
        "slug": card["slug"],
        "xmage_class": card["klass"],
        "xmage_package": card["pkg"],
        "xmage_test_package": "org.mage.test.cards.cic",
        "xmage_test_base_class": "CardTestPlayerBase",
        "xmage_commit": XMAGE_COMMIT,
        "source_sha256": source_sha,
        "generated_module": card["slug"].replace("-", "_"),
        "adapter_class": f"CicGenerated{card['name'].replace(' ', '')}Test",
    }


def split_adapter(text: str):
    """Split an adapter into (header, [(method_name, method_text)], trailer)."""
    first_test = text.index("    @Test")
    header, rest = text[:first_test], text[first_test:]
    starts = [m.start() for m in re.finditer(r"    @Test\n    public void (\w+)\(\) \{", rest)]
    names = [m.group(1) for m in re.finditer(r"    @Test\n    public void (\w+)\(\) \{", rest)]
    methods = []
    for i, start in enumerate(starts):
        end = starts[i + 1] if i + 1 < len(starts) else len(rest)
        methods.append((names[i], rest[start:end]))
    # The last method block ends with "    }\n" and the class closes with "}\n".
    last_name, last_text = methods[-1]
    if not last_text.endswith("    }\n}\n"):
        raise ValueError(f"unexpected adapter tail for {last_name}")
    methods[-1] = (last_name, last_text[: -len("}\n")])
    return header, methods, "}\n"


# ---------------------------------------------------------------------------
# Shocklands (from Stomping Ground)
# ---------------------------------------------------------------------------

CROP_ROTATION_METHOD = """    @Test
    public void CropRotationAllowsPaidUntappedEntry() {
        begin(20, 20);
        addCard(Zone.LIBRARY, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Crop Rotation");
        addCard(Zone.HAND, playerA, "Mountain");
        activateAbility(1, MAIN, playerA, TAP_G);
        castSpell(1, MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Forest");
        addTarget(playerA, GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("rotation paid", 1, MAIN, playerA, false, 18);
        checkLibraryCount("searched out", 1, MAIN, playerA, GROUND, 0);
        playLand(1, MAIN, playerA, "Mountain");
        checkPermanentCount("land play still available", 1, MAIN, playerA, "Mountain", 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Crop Rotation", 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Mountain", 0);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }
"""

CROP_ROTATION_SCENARIO = {
    "id": "crop-rotation",
    "method": "CropRotationAllowsPaidUntappedEntry",
    "semantics": [
        "real sacrifice search",
        "any land eligible",
        "two life paid",
        "untapped entry",
        "normal land play remains available",
    ],
}

CROP_ROTATION_GUIDANCE = (
    "For Crop Rotation put source in A's library, spell in hand, one Forest\n"
    "on battlefield; tap it to fund {G}, sacrifice it as the additional cost,\n"
    "select {name} and pay true. Source enters untapped and A18. Prove the\n"
    "search is not a land play by playing a Mountain from hand afterward,\n"
    "leaving both on battlefield."
)


def shockland_adapter(card: dict, template: str) -> str:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    header, methods, trailer = split_adapter(template)
    has_forest = "Forest" in card["subtypes"]

    header = sub(header, "CicGeneratedStompingGroundTest",
                 f"CicGenerated{card['name'].replace(' ', '')}Test")
    header = sub(header, '"Stomping Ground"', f'"{card["name"]}"')
    header = sub(header, '    private static final String TAP_W = "{T}: Add {W}";',
                 '    private static final String TAP_W = "{T}: Add {W}";\n'
                 '    private static final String TAP_B = "{T}: Add {B}";')
    header = sub(header, "FOOTHILLS", "FETCH")
    # checkNoModes: replace both lines as one block (sequential single-line
    # replaces would collide when a target color equals the other template color).
    header = sub(header,
                 'checkPlayableAbility(name + " red", turn, step, p, TAP_R, false);\n'
                 '        checkPlayableAbility(name + " green", turn, step, p, TAP_G, false);',
                 f'checkPlayableAbility(name + " {c1[1]}", turn, step, p, TAP_{card["colors"][0]}, false);\n'
                 f'        checkPlayableAbility(name + " {c2[1]}", turn, step, p, TAP_{card["colors"][1]}, false);')

    out_methods = []
    for name, text in methods:
        if name == "PaidEntryProducesExactlyOneRedImmediately":
            text = sub(text, name, f"PaidEntryProducesExactlyOne{c1[0]}Immediately")
            text = sub(text, "TAP_R", f"TAP_{card['colors'][0]}")
            text = sub(text, "ManaType.RED", f"ManaType.{c1[2]}")
            text = sub(text, '"after red"', f'"after {c1[1]}"')
        elif name == "PaidEntryProducesExactlyOneGreenImmediately":
            text = sub(text, name, f"PaidEntryProducesExactlyOne{c2[0]}Immediately")
            text = sub(text, "TAP_G", f"TAP_{card['colors'][1]}")
            text = sub(text, "ManaType.GREEN", f"ManaType.{c2[2]}")
            text = sub(text, '"after green"', f'"after {c2[1]}"')
        elif name == "OpponentCannotActivateYourSource":
            text = sub(text,
                       'checkPlayableAbility("owner red available", 1, MAIN, playerA, TAP_R, true);\n'
                       '        checkPlayableAbility("owner green available", 1, MAIN, playerA, TAP_G, true);',
                       f'checkPlayableAbility("owner {c1[1]} available", 1, MAIN, playerA, TAP_{card["colors"][0]}, true);\n'
                       f'        checkPlayableAbility("owner {c2[1]} available", 1, MAIN, playerA, TAP_{card["colors"][1]}, true);')
        elif name == "SourceHasMountainAndForestButIsNotBasic":
            text = sub(text, name, f"SourceHas{s1}{s2}ButIsNotBasic")
            # Single-pass: template asserts MOUNTAIN then FOREST; map by position.
            text = re.sub(r"SubType\.(MOUNTAIN|FOREST)",
                          lambda m: f"SubType.{subtype_enum(s1 if m.group(1) == 'MOUNTAIN' else s2)}",
                          text)
            text = re.sub(r'": (Mountain|Forest)"',
                          lambda m: f'": {s1 if m.group(1) == "Mountain" else s2}"',
                          text)
        elif name == "PithingNeedleDoesNotProhibitMana":
            text = sub(text, "TAP_R", f"TAP_{card['colors'][0]}")
            text = sub(text, "ManaType.RED", f"ManaType.{c1[2]}")
            text = sub(text, '"after red"', f'"after {c1[1]}"')
        elif name == "HasteEnablesNewAnimatedLand":
            text = sub(text, "TAP_G", f"TAP_{card['colors'][1]}")
            text = sub(text, "ManaType.GREEN", f"ManaType.{c2[2]}")
            text = sub(text, '"after green"', f'"after {c2[1]}"')
        elif name == "HumbleRemovesBothManaAbilities":
            text = sub(text,
                       'checkPlayableAbility("ready red", 1, MAIN, playerA, TAP_R, true);\n'
                       '        checkPlayableAbility("ready green", 1, MAIN, playerA, TAP_G, true);',
                       f'checkPlayableAbility("ready {c1[1]}", 1, MAIN, playerA, TAP_{card["colors"][0]}, true);\n'
                       f'        checkPlayableAbility("ready {c2[1]}", 1, MAIN, playerA, TAP_{card["colors"][1]}, true);')
        elif name == "NaturesLoreAllowsPaidUntappedEntry":
            if not has_forest:
                text = CROP_ROTATION_METHOD
        elif name == "WoodedFoothillsSearchPaysIndependentCosts":
            fetch_nospace = card["fetch"].replace(" ", "")
            text = sub(text, name, f"{fetch_nospace}SearchPaysIndependentCosts")
            text = sub_at_least(text, '"Wooded Foothills"', f'"{card["fetch"]}"', minimum=2)
            text = sub(text, "FOOTHILLS", "FETCH")
        out_methods.append((name, text))

    joined = "".join(text for _, text in out_methods)
    if "Stomping Ground" in joined or "StompingGround" in joined:
        raise ValueError("shockland adapter still references Stomping Ground")
    return header + joined + trailer


def shockland_scenarios(card: dict, template: dict) -> dict:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    has_forest = "Forest" in card["subtypes"]
    fetch_nospace = card["fetch"].replace(" ", "")
    required = []
    for entry in template["required_scenarios"]:
        entry = dict(entry, semantics=list(entry["semantics"]))
        sid = entry["id"]
        if sid == "red":
            entry["id"] = c1[1]
            entry["method"] = f"PaidEntryProducesExactlyOne{c1[0]}Immediately"
            entry["semantics"] = [s.replace("red", c1[1]) for s in entry["semantics"]]
        elif sid == "green":
            entry["id"] = c2[1]
            entry["method"] = f"PaidEntryProducesExactlyOne{c2[0]}Immediately"
            entry["semantics"] = [s.replace("green", c2[1]) for s in entry["semantics"]]
        elif sid == "types":
            entry["method"] = f"SourceHas{s1}{s2}ButIsNotBasic"
        elif sid == "needle":
            entry["semantics"] = [s.replace("red", c1[1]) for s in entry["semantics"]]
        elif sid == "haste":
            entry["semantics"] = [s.replace("green", c2[1]) for s in entry["semantics"]]
        elif sid in ("farseek-paid", "farseek-declined"):
            entry["semantics"] = [
                s.replace("Mountain", card["farseek"]) for s in entry["semantics"]
            ]
        elif sid == "nature-lore":
            if not has_forest:
                entry = dict(CROP_ROTATION_SCENARIO)
        elif sid == "fetch":
            entry["method"] = f"{fetch_nospace}SearchPaysIndependentCosts"
        required.append(entry)
    waived = []
    for entry in template["waived_scenarios"]:
        semantics = list(entry["semantics"])
        if entry["id"] == "blood-sun":
            # The template records one representative mana ability surviving.
            semantics = [s.replace("red", c1[1]) for s in semantics]
        elif entry["id"] == "blood-moon":
            # Blood Moon turns the land into a Mountain: every non-Mountain
            # subtype is lost (one for most shocklands, two for non-Mountain ones).
            lost = [s for s in card["subtypes"] if s != "Mountain"]
            lost_text = " and ".join(lost) + (" subtypes" if len(lost) > 1 else " subtype")
            semantics = [s.replace("Forest subtype", lost_text) for s in semantics]
        waived.append({
            "id": entry["id"],
            "method": entry["method"],
            "semantics": semantics,
            "reason": WAIVER_REASON,
            "tracker": WAIVER_TRACKER,
        })
    return {"card": card["name"], "xmage_commit": XMAGE_COMMIT,
            "required_scenarios": required, "waived_scenarios": waived}


def shockland_guidance(card: dict, template: str) -> str:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    has_forest = "Forest" in card["subtypes"]
    text = template
    text = sub(text, "StompingGround", card["name"].replace(" ", ""))
    text = sub_at_least(text, "Stomping Ground", card["name"])
    text = sub(text, "There are two distinct `{T}: Add {R}` and `{T}: Add {G}` abilities,",
               f"There are two distinct `{{T}}: Add {{{card['colors'][0]}}}` and "
               f"`{{T}}: Add {{{card['colors'][1]}}}` abilities,")
    text = sub(text, "Source is Mountain and Forest but NOT Basic,",
               f"Source is {s1} and {s2} but NOT Basic,")
    text = sub(text, "and produce G1, A18.", f"and produce {card['colors'][1]}1, A18.")
    text = sub(text, "then pay entry and produce red; assert R1",
               f"then pay entry and produce {c1[1]}; assert {card['colors'][0]}1")
    text = sub(text, "but source is eligible through\nMountain and enters tapped",
               f"but source is eligible through\n{card['farseek']} and enters tapped")
    text = sub_at_least(text, "Wooded Foothills", card["fetch"])
    if not has_forest:
        old_para = (
            "For Nature's Lore put source in A's library, spell in hand, two Forests\n"
            "on battlefield; preproduce GG to fund it, select Stomping Ground and pay true.\n"
            "Source enters untapped and A18. Prove the search is not a land play by playing\n"
            "a Mountain from hand afterward, leaving both on battlefield."
        )
        # The name substitution above already renamed the card inside this paragraph.
        old_para = old_para.replace("Stomping Ground", card["name"])
        text = sub(text, old_para, CROP_ROTATION_GUIDANCE.replace("{name}", card["name"]))
    if "Stomping Ground" in text or "StompingGround" in text:
        raise ValueError("shockland guidance still references Stomping Ground")
    return text


# ---------------------------------------------------------------------------
# Original duals (from Taiga)
# ---------------------------------------------------------------------------

def _mana_getter(letter: str) -> str:
    return {"W": "getWhite", "U": "getBlue", "B": "getBlack",
            "R": "getRed", "G": "getGreen"}[letter]


def _assert_pool_method(card: dict) -> str:
    c1, c2 = card["colors"]
    lines = [
        "    private void assertPool(UUID player, "
        f"int {COLORS[c1][1]}, int {COLORS[c2][1]}) {{",
    ]
    for letter in ("W", "U", "B", "R", "G"):
        expected = COLORS[c1][1] if letter == c1 else COLORS[c2][1] if letter == c2 else "0"
        lines.append(
            f"        assertEquals({expected}, currentGame.getPlayer(player)"
            f".getManaPool().{_mana_getter(letter)}());"
        )
    lines.append("        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());")
    lines.append("    }")
    return "\n".join(lines) + "\n"


def needle_funding_color(card: dict) -> str:
    """Color letter of the basic land that funds Pithing Needle.

    XMage's activateManaAbility(..., "{T}: Add {X}") taps the FIRST available
    permanent whose ability text matches; it cannot name a source. The Taiga
    template funds Needle with an Island ("{T}: Add {U}"), which is unambiguous
    only when the dual cannot itself add {U}. For blue duals the dual (added
    first) was tapped to fund Needle, so the post-Needle activation of the
    dual's other color found no untapped source ("Missing CAST/ACTIVATE def").
    Pick a basic whose color the dual cannot produce, so every funding
    activation can only tap the basic and every dual-color activation can only
    tap the dual.
    """
    if "U" not in card["colors"]:
        return "U"
    for letter in ("B", "R", "W", "G"):
        if letter not in card["colors"]:
            return letter
    raise ValueError(f"{card['slug']}: no basic land color outside {card['colors']}")


TAIGA_NEEDLE_FUNDING = (
    '        addCard(Zone.BATTLEFIELD, playerA, "Island");\n'
    '        addCard(Zone.BATTLEFIELD, playerB, "Island");\n'
    '        addCard(Zone.HAND, playerA, "Pithing Needle");\n'
    '        addCard(Zone.HAND, playerB, "Twiddle");\n'
    '        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);\n'
    '        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");\n'
)


def original_adapter(card: dict, template: str) -> str:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    nospace = card["name"].replace(" ", "")
    lower_camel = nospace[0].lower() + nospace[1:]
    funding = needle_funding_color(card)
    # Card name in identifiers first (no-space form): class, helpers, method
    # names. Multi-word names ("Tropical Island") would break Java identifiers
    # if the spaced name were substituted here, so identifiers are handled
    # before the literal/prose replacement below.
    text = template
    # Needle funding first, while the template's only "{T}: Add {U}" string is
    # still the funding activation (before color substitution can create more).
    if funding != "U":
        text = sub(text, TAIGA_NEEDLE_FUNDING, TAIGA_NEEDLE_FUNDING
                   .replace('playerA, "Island"', f'playerA, "{COLORS[funding][3]}"')
                   .replace('"{T}: Add {U}"', f'"{{T}}: Add {{{funding}}}"'))
    text = sub(text, "CicGeneratedTaigaTest", f"CicGenerated{nospace}Test")
    text = sub_at_least(text, "setupTaiga", f"setup{nospace}")
    text = sub_at_least(text, "taiga()", f"{lower_camel}()")
    text = sub(text, "opponentCannotActivateYourTaiga",
               f"opponentCannotActivateYour{nospace}")
    text = sub(text, "newlyPlayedTaigaEntersUntapped",
               f"newlyPlayed{nospace}EntersUntapped")
    text = sub(text, "taigaHasBothLandTypesAndIsNotBasic",
               f"{lower_camel}HasBothLandTypesAndIsNotBasic")
    # Remaining occurrences are string literals / prose: the real card name.
    text = text.replace("Taiga", card["name"])
    # Mana ability strings: the dual's two abilities only (funding uses {U}).
    text = sub_at_least(text, '"{T}: Add {G}"', f'"{{T}}: Add {{{card["colors"][0]}}}"')
    text = sub_at_least(text, '"{T}: Add {R}"', f'"{{T}}: Add {{{card["colors"][1]}}}"')
    # Method names for the two mana tests.
    text = sub(text, "tapProducesExactlyOneGreen", f"tapProducesExactlyOne{c1[0]}")
    text = sub(text, "tapProducesExactlyOneRed", f"tapProducesExactlyOne{c2[0]}")
    # Remaining bare color words are labels ("can produce green", ...).
    # This also renames assertPool's parameters; the regen below matches
    # the signature loosely on purpose, so it still finds the method.
    text = text.replace("green", c1[1]).replace("red", c2[1])
    # Regenerate assertPool with the card's two colors.
    pool_re = re.compile(
        r"    private void assertPool\(UUID player, int \w+, int \w+\) \{.*?\n    \}\n", re.S
    )
    text, n = pool_re.subn(_assert_pool_method(card), text, count=1)
    if n != 1:
        raise ValueError("Taiga assertPool method not found")
    # Subtypes: template asserts FOREST then MOUNTAIN; map by position, single-pass.
    text = re.sub(r"SubType\.(FOREST|MOUNTAIN)",
                  lambda m: f"SubType.{subtype_enum(s1 if m.group(1) == 'FOREST' else s2)}",
                  text)
    if "Taiga" in text:
        raise ValueError("original-dual adapter still references Taiga")
    # The only mana-ability strings left must be the card's own two colors
    # plus the needle funding basic's color.
    found = set(re.findall(r"\{T\}: Add \{(\w)\}", text))
    if found - {card["colors"][0], card["colors"][1], funding}:
        raise ValueError(f"original-dual adapter has stale ability strings: {sorted(found)}")
    # The funding activation must not be able to tap the dual itself.
    if funding in card["colors"]:
        raise ValueError(f"{card['slug']}: needle funding {{{funding}}} is ambiguous with the dual")
    return text


def original_scenarios(card: dict, template: dict) -> dict:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    nospace = card["name"].replace(" ", "")
    required = []
    for entry in template["required_scenarios"]:
        entry = dict(entry, semantics=list(entry["semantics"]))
        sid = entry["id"]
        if sid == "green":
            entry["id"] = c1[1]
            entry["method"] = f"tapProducesExactlyOne{c1[0]}"
            entry["semantics"] = [s.replace("green", c1[1]) for s in entry["semantics"]]
        elif sid == "red":
            entry["id"] = c2[1]
            entry["method"] = f"tapProducesExactlyOne{c2[0]}"
            entry["semantics"] = [s.replace("red", c2[1]) for s in entry["semantics"]]
        elif sid == "untap":
            entry["semantics"] = [s.replace("green then red", f"{c1[1]} then {c2[1]}")
                                  for s in entry["semantics"]]
        elif sid == "control":
            entry["method"] = f"opponentCannotActivateYour{nospace}"
        elif sid == "needle":
            entry["semantics"] = [s.replace("green and red", f"{c1[1]} and {c2[1]}")
                                  for s in entry["semantics"]]
        elif sid == "land-play":
            entry["method"] = f"newlyPlayed{nospace}EntersUntapped"
        elif sid == "types":
            entry["method"] = f"{card['name'][0].lower() + nospace[1:]}HasBothLandTypesAndIsNotBasic"
            entry["semantics"] = [
                s.replace("Forest", s1).replace("Mountain", s2) for s in entry["semantics"]
            ]
        required.append(entry)
    return {"card": card["name"], "xmage_commit": XMAGE_COMMIT,
            "required_scenarios": required}


def original_guidance(card: dict, template: str) -> str:
    c1, c2 = (COLORS[letter] for letter in card["colors"])
    s1, s2 = card["subtypes"]
    text = template
    text = text.replace("Taiga", card["name"])
    text = sub(text, "Mountain Forest", f"{s1} {s2}")
    text = sub_at_least(text, "{T}: Add {G}", f"{{T}}: Add {{{card['colors'][0]}}}")
    text = sub_at_least(text, "{T}: Add {R}", f"{{T}}: Add {{{card['colors'][1]}}}")
    text = sub(text, "For the green and red tests", f"For the {c1[1]} and {c2[1]} tests")
    text = sub(text, "After green activation, BOTH green and red abilities must be unplayable until",
               f"After {c1[1]} activation, BOTH {c1[1]} and {c2[1]} abilities must be unplayable until")
    text = sub(text, "then activate the red ability and assert one green plus one red.",
               f"then activate the {c2[1]} ability and assert one {c1[1]} plus one {c2[1]}.")
    text = sub(text, "then performs the\ngreen/Twiddle/red sequence.",
               f"then performs the\n{c1[1]}/Twiddle/{c2[1]} sequence.")
    funding = needle_funding_color(card)
    if funding != "U":
        f_word, f_land = COLORS[funding][1], COLORS[funding][3]
        text = sub(text, "For Pithing Needle playerA pre-produces blue with its separate Island, casts",
                   f"For Pithing Needle playerA pre-produces {f_word} with its separate {f_land}\n"
                   f"(NOT an Island: activateManaAbility taps the first permanent whose\n"
                   f"ability text matches, and {card['name']} can also add blue), casts")
    text = sub(text, "assert both SubType.FOREST and SubType.MOUNTAIN,",
               f"assert both SubType.{subtype_enum(s1)} "
               f"and SubType.{subtype_enum(s2)},")
    if "Taiga" in text:
        raise ValueError("original-dual guidance still references Taiga")
    found = set(re.findall(r"\{T\}: Add \{(\w)\}", text))
    if found - {card["colors"][0], card["colors"][1]}:
        raise ValueError(f"original-dual guidance has stale ability strings: {sorted(found)}")
    return text


# ---------------------------------------------------------------------------
# Driver
# ---------------------------------------------------------------------------

def generate(card: dict, mage_dir: Path) -> list[Path]:
    is_shock = card in SHOCKLANDS
    template_slug = "stomping-ground" if is_shock else "taiga"
    template_dir = SIMULATION / "references" / "xmage" / "cards" / template_slug
    card_dir = SIMULATION / "references" / "xmage" / "cards" / card["slug"]
    card_dir.mkdir(parents=True, exist_ok=True)

    source_path = mage_source_path(mage_dir, card)
    if not source_path.is_file():
        raise FileNotFoundError(f"missing XMage source {source_path}")
    source_sha = sha256_file(source_path)
    (card_dir / "source.java").write_bytes(source_path.read_bytes())
    (card_dir / "card.json").write_text(
        json.dumps(card_json(card, source_sha), indent=2) + "\n")

    template_scenarios = json.loads((template_dir / "scenarios.json").read_text())
    template_adapter = (
        SIMULATION / "xmage-adapter" / "src" /
        f"CicGenerated{template_dir.name.replace('-', ' ').title().replace(' ', '')}Test.java"
    ).read_text()
    template_guidance = (template_dir / "adapter-guidance.md").read_text()

    if is_shock:
        scenarios = shockland_scenarios(card, template_scenarios)
        adapter = shockland_adapter(card, template_adapter)
        guidance = shockland_guidance(card, template_guidance)
    else:
        scenarios = original_scenarios(card, template_scenarios)
        adapter = original_adapter(card, template_adapter)
        guidance = original_guidance(card, template_guidance)

    (card_dir / "scenarios.json").write_text(json.dumps(scenarios, indent=2) + "\n")
    (card_dir / "adapter-guidance.md").write_text(guidance)
    adapter_path = (
        SIMULATION / "xmage-adapter" / "src" /
        f"CicGenerated{card['name'].replace(' ', '')}Test.java"
    )
    adapter_path.write_text(adapter)

    # Manifest/adapter cross-check: every required method exists exactly once.
    methods = re.findall(r"public void (\w+)\(\)", adapter)
    required_methods = [s["method"] for s in scenarios["required_scenarios"]]
    if sorted(methods) != sorted(required_methods):
        raise ValueError(
            f"{card['slug']}: adapter methods {sorted(methods)} != "
            f"manifest methods {sorted(required_methods)}")
    waived = scenarios.get("waived_scenarios", [])
    for entry in waived:
        if entry["method"] in methods:
            raise ValueError(f"{card['slug']}: waived method {entry['method']} generated")
    return [card_dir / "card.json", card_dir / "source.java",
            card_dir / "scenarios.json", card_dir / "adapter-guidance.md",
            adapter_path]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("slugs", nargs="*", help="card slugs to generate (default: all 17)")
    parser.add_argument("--mage-dir", type=Path, default=Path.home() / "workspace" / "mage")
    args = parser.parse_args(argv)
    wanted = set(args.slugs)
    selected = [c for c in ALL_CARDS if not wanted or c["slug"] in wanted]
    if wanted and len(selected) != len(wanted):
        unknown = wanted - {c["slug"] for c in ALL_CARDS}
        raise SystemExit(f"unknown card slug(s): {sorted(unknown)}")
    for card in selected:
        paths = generate(card, args.mage_dir)
        print(f"{card['slug']}: wrote {len(paths)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
