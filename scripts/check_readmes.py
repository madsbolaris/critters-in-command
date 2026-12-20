#!/usr/bin/env python3
"""
Validate every deck ``README.md`` against its authoritative ``decklist.dck``.

This is primarily a static, offline linter: it does not call the Scryfall
API, and every check besides one is derived purely from the two files
sitting next to each other in the repository, so it runs instantly and
never flakes on network access. The one exception is the foil-italics rule
below, which needs DeckCheck's live per-card finish data; use ``--offline``
to skip it (and every other check keeps working normally without network).

Checks performed for each ``README.md`` (paired with the ``decklist.dck`` in
the same folder):

* Every markdown link's URL is well-formed. Bare/unlinked URLs and stray
  ``[``/``]`` characters left over from a broken link (e.g. a stray space
  between ``]`` and ``(``) are reported as errors.
* Relative links (decklists, analysis files, mosaic images, "back to all
  decks", etc.) must resolve to a file that actually exists.
* ``scryfall.com`` links must be shaped like ``/card/<set>/<number>[/slug]``;
  ``/search?q=...`` links are a hard error, since they don't pin down a
  specific printing and can show the wrong art for the card the story means.
  Link directly to the card's own page instead.
* For ``/card/<set>/<number>`` links: if that exact printing (set + collector
  number) is used by a *different* card in the decklist, that's a hard
  error — it means the story text and the decklist disagree about what that
  Scryfall page actually is (a real bug, e.g. a copy/paste or collector
  number typo). Link text may be shortened to the card name's trailing
  word(s) (e.g. "Tutelage" for "Teferi's Tutelage") since the set/number
  already pins down the exact card unambiguously. Link text may also be
  shortened to just the character name before the comma (e.g. "Teferi" for
  "Teferi, Time Raveler") — unless another card in the decklist shares that
  same character name, in which case the shorthand is ambiguous and is a
  hard error even though the URL itself is unambiguous.
* Any external link outside of scryfall.com / deckcheck.co is flagged as a
  warning (not necessarily wrong, just worth a human look).
* A card named in the README that isn't found anywhere in the decklist (by
  name) is a hard error. Every card a story links to must actually be in the
  99 — fix the README (link the real card) or fix the decklist (the card
  belongs in the deck) rather than treating it as a harmless namedrop. This
  check also accepts the character-name shorthand described above (e.g. a
  link's text can be "Teferi" for "Teferi, Time Raveler"), with the same
  ambiguity error when more than one deck card shares that name.
* Every deck's featured "thematic borderless" cards — the ones pinned to the
  front of its generated mosaic via ``[mosaic_order]`` in ``deckcheck.toml``
  — must be **bolded** wherever the README links to them (e.g.
  ``**[Wedding Ring](...)**``). A matching link that isn't wrapped in ``**``
  is a hard error.
* The deck's commander(s) must likewise be **bolded** wherever the flavor
  narrative section (the ``## <Deck Name>`` section, up to ``## The Deck``)
  links to them by name (e.g. ``**[Finneas](...)**``). This does not apply
  to the plain ``# <Commander>`` title or the metadata table's Commander
  row, only to mentions within the story prose itself. A matching link
  there that isn't wrapped in ``**`` is a hard error.
* Every other README link to a card that DeckCheck's live API reports as
  foil (``isFoil``), whose printing isn't borderless, must be wrapped in
  *italics* (a single ``*...*``) — e.g. ``*[Grand Crescendo](...)*``. The
  commander(s) and the featured ``mosaic_order`` cards above are exempt
  (they use bold instead). A matching foil/non-borderless card missing
  italics, or a plain nonfoil/borderless card wrongly italicized, is a hard
  error. Unlike every other check in this file, this one needs a live
  network call to DeckCheck (plus the local Scryfall bulk cache for border
  colors); if that fetch isn't available for a deck (offline, deck no
  longer public, cache missing, ...) this check is silently skipped for
  that deck rather than guessing, and a note is printed to stderr.
* The README's overall layout must match the shared house style:
  - A ``# <Commander>`` title with just the commander's plain name (no
    flavor subtitle).
  - Immediately after, a metadata table with exactly these rows, in this
    order: **Commander**, **Colors**, **Archetype**, **Good against**,
    **Struggles against**.
  - A ``## <Deck Name>`` narrative section header whose text matches the
    deck's flavor name — the deck's folder name itself (e.g. "Somebunny
    Said I Do" for the folder "Somebunny Said I Do").
  - A ``## The Deck`` section containing the mosaic preview image, which
    must come before a final ``## Deck Resources`` section. The mosaic
    preview image must not appear anywhere else in the file.
  Any deviation from this layout is a hard error.

* Card-frequency selection (Matthew, Dec 20, 2026), by how many of the
  repo's decks run a card: 1 deck = MUST appear in the flavor narrative,
  2 = SHOULD (warning if missing), 3-4 = MAY, 5+ = NEVER (hard error if
  linked in the narrative — too common to say anything about this deck).
  Basic lands are exempt. See ``analysis/card-frequency.md``.

Also reported, as a non-fatal ``INFO`` diagnostic, is the reverse gap: cards
that are in the decklist but never get a mention in the README at all (basic
lands excluded). This never fails the run — it's just a coverage list to help
when writing or reworking a deck's flavor text. Each card is annotated with how
many *other* decks in the repository also play it, sorted fewest-shared-first,
so the cards most unique to this particular deck bubble to the top.

Every run also writes a per-deck ``readme_check_report.md`` (gitignored) next
to each README with the same information, so it can be referenced while
editing without re-running the script. In that report, the uncovered-card list
is also grouped by card type (Creature, Sorcery, Instant, Artifact,
Enchantment, Land) using a local Scryfall bulk-data cache
(``scripts/.cache/scryfall_default_cards.json``), if one happens to be
present. If that cache hasn't been populated, the list falls back to
ungrouped (still no network call from this script itself).

Usage:
    python scripts/check_readmes.py                  # every deck
    python scripts/check_readmes.py baylen bumbleflower  # by folder-name substring
    python scripts/check_readmes.py --strict          # warnings also fail the run
    python scripts/check_readmes.py --offline         # skip the live foil-italics check
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
import unicodedata
import urllib.parse
from dataclasses import dataclass
from pathlib import Path

REPO_DIR = Path(__file__).parent.parent
DECKS_DIR = REPO_DIR / "decks"
CACHE_DIR = REPO_DIR / "scripts" / ".cache"
BULK_FILE = CACHE_DIR / "scryfall_default_cards.json"
TYPE_INDEX_FILE = CACHE_DIR / "card_type_index.json"
DECKCHECK_CONFIG = REPO_DIR / "deckcheck.toml"

# scripts/ isn't necessarily on sys.path (e.g. tests load this file directly
# via importlib), so make sure the sibling sync_deckcheck module resolves.
_SCRIPTS_DIR = str(Path(__file__).parent)
if _SCRIPTS_DIR not in sys.path:
    sys.path.insert(0, _SCRIPTS_DIR)
import sync_deckcheck  # noqa: E402 (needs the sys.path shim above)

ALLOWED_EXTERNAL_DOMAINS = {"scryfall.com", "deckcheck.co"}

# [link text](url) — url has no whitespace/parens, which every link in these
# READMEs satisfies (Scryfall/deckcheck URLs and repo-relative paths alike).
LINK_RE = re.compile(r"\[([^\[\]]+)\]\(([^\s()]+)\)")
BARE_URL_RE = re.compile(r"https?://\S+")

# Forge .dck lines look like "1 Card Name|SET|[collector]" (set/collector optional).
DCK_CARD_LINE = re.compile(r"^\s*(\d+)\s+(.+?)\s*$")
DCK_SECTION = re.compile(r"^\s*\[([^\]]+)\]\s*$")
DCK_SECTIONS = {"commander", "main", "sideboard", "attractions"}

SCRYFALL_SET_RE = re.compile(r"^[a-z0-9]+$")

# Some printings (Secret Lair / Universes Beyond crossover treatments, mostly)
# carry an alternate "flavor name" printed on the card itself, distinct from
# the card's real (Oracle) name stored in the decklist. The README should use
# whichever name is actually printed on the physical card, so a link pinned to
# one of these exact (set, collector number) printings may use the flavor name
# in place of the deck name.
FLAVOR_NAMES: dict[tuple[str, str], str] = {
    ("sld", "2205"): "Cordyceps Rat King",  # Mycoloth's The Last of Us treatment
    ("ltc", "348"): "The Party Tree",       # The Great Henge's LotR Commander treatment
}

_QUOTE_MAP = str.maketrans({"\u2018": "'", "\u2019": "'", "\u201c": '"', "\u201d": '"'})


def normalize_name(name: str) -> str:
    """Fold smart quotes/whitespace so decklist and README spellings compare equal."""
    name = unicodedata.normalize("NFKC", name.translate(_QUOTE_MAP))
    return " ".join(name.split()).strip().lower()


def is_shortened_name_match(link_text: str, deck_name: str) -> bool:
    """Allow link text that's just the trailing word(s) of the real card name.

    e.g. "Tutelage" matches "Teferi's Tutelage". Only called once a /card/<set>/<num>
    link has already pinned the exact printing to one deck card, so there's no
    ambiguity about which card the shortened text refers to.
    """
    link_words = normalize_name(link_text).split(" ")
    deck_words = normalize_name(deck_name).split(" ")
    if not link_words or len(link_words) > len(deck_words):
        return False
    return deck_words[-len(link_words):] == link_words


def character_name(name: str) -> str:
    """The portion of a card name before the first comma, e.g. "Teferi" from "Teferi, Time Raveler"."""
    return name.split(",", 1)[0].strip()


def is_character_name_match(link_text: str, deck_name: str) -> bool:
    """True if link_text is exactly the character-name portion of deck_name (before the comma)."""
    if "," not in deck_name:
        return False
    return normalize_name(link_text) == normalize_name(character_name(deck_name))


def is_plural_match(link_text: str, deck_name: str) -> bool:
    """Allow link text that's the plain-English plural of the real card name,
    e.g. "Delighted Halflings" for "Delighted Halfling" (a wheelbarrow full of
    them). Only the regular +s / +es plural is recognized; irregular plurals
    still need the literal singular card name as link text.
    """
    normalized_link = normalize_name(link_text)
    normalized_deck = normalize_name(deck_name)
    return normalized_link in (normalized_deck + "s", normalized_deck + "es")


def is_flavor_name_match(link_text: str, set_code: str, collector: str) -> bool:
    """True if link_text is the alternate flavor name printed on this exact
    (set, collector number) printing, e.g. "Cordyceps Rat King" for Mycoloth's
    sld/2205 treatment. See FLAVOR_NAMES.
    """
    flavor = FLAVOR_NAMES.get((set_code.lower(), collector.lower()))
    return flavor is not None and normalize_name(link_text) == normalize_name(flavor)


def scryfall_card_printing(url: str) -> tuple[str, str] | None:
    """(set code, collector number) parsed from a scryfall.com /card/<set>/<num> URL, or None."""
    parsed = urllib.parse.urlparse(url)
    if parsed.netloc != "scryfall.com":
        return None
    path_parts = [p for p in parsed.path.split("/") if p]
    if len(path_parts) < 3 or path_parts[0] != "card":
        return None
    return (urllib.parse.unquote(path_parts[1]).lower(), urllib.parse.unquote(path_parts[2]).lower())


@dataclass(frozen=True)
class Issue:
    level: str  # "ERROR" or "WARNING"
    message: str


@dataclass(frozen=True)
class DeckCards:
    # normalized card name -> (raw name, set code, collector number)
    by_name: dict
    # (lowercase set code, lowercase collector number) -> (raw name, set code, collector number)
    by_printing: dict
    # normalized character name (before the comma) -> raw names of every card sharing it
    character_names: dict
    # raw name(s) of the card(s) in the decklist's [Commander] section, in declared order
    commander_names: list


def parse_decklist(path: Path) -> DeckCards:
    by_name: dict = {}
    by_printing: dict = {}
    character_names: dict = {}
    commander_names: list = []
    section = None
    for raw_line in path.read_text(encoding="utf-8").splitlines():
        header = DCK_SECTION.match(raw_line)
        if header:
            section = header.group(1).strip().lower()
            continue
        if section not in DCK_SECTIONS:
            continue
        match = DCK_CARD_LINE.match(raw_line)
        if not match:
            continue
        parts = match.group(2).split("|")
        name = parts[0].strip()
        if not name:
            continue
        set_code = parts[1].strip() if len(parts) > 1 else ""
        collector = parts[2].strip().strip("[]") if len(parts) > 2 else ""
        entry = (name, set_code, collector)
        by_name[normalize_name(name)] = entry
        if "," in name:
            character_names.setdefault(normalize_name(character_name(name)), []).append(name)
        if set_code and collector:
            by_printing[(set_code.lower(), collector.lower())] = entry
        if section == "commander":
            commander_names.append(name)
    return DeckCards(by_name=by_name, by_printing=by_printing, character_names=character_names,
                      commander_names=commander_names)


def require_in_deck(link_text: str, cards: DeckCards, issues: list[Issue]) -> None:
    normalized = normalize_name(link_text)
    if normalized in cards.by_name:
        return
    sharers = cards.character_names.get(normalized)
    if sharers:
        if len(set(sharers)) > 1:
            issues.append(Issue(
                "ERROR",
                f"Ambiguous character name: '{link_text}' could be any of "
                f"{', '.join(sorted(set(sharers)))} in this decklist. Use a fuller "
                "name (or the card's epithet) to say which one it is.",
            ))
        return
    issues.append(Issue(
        "ERROR",
        f"'{link_text}' is linked in the README but is not in the decklist. "
        "Every card the story references must actually be in the 99.",
    ))


def check_scryfall_link(link_text: str, url: str, parsed: urllib.parse.ParseResult,
                         cards: DeckCards) -> list[Issue]:
    issues: list[Issue] = []
    path_parts = [p for p in parsed.path.split("/") if p]

    if not path_parts:
        issues.append(Issue("ERROR", f"Malformed scryfall.com link (no path): {url}"))
        return issues

    matched_by_printing = False
    if path_parts[0] == "card":
        if len(path_parts) < 3:
            issues.append(Issue("ERROR", f"Malformed scryfall card link (missing set/number): {url}"))
            return issues
        set_code = urllib.parse.unquote(path_parts[1]).lower()
        number = urllib.parse.unquote(path_parts[2]).lower()
        if not SCRYFALL_SET_RE.match(set_code):
            issues.append(Issue("ERROR", f"Malformed scryfall set code '{set_code}' in link: {url}"))
        entry = cards.by_printing.get((set_code, number))
        if entry is not None:
            deck_name, deck_set, deck_number = entry
            if (normalize_name(link_text) == normalize_name(deck_name)
                    or is_shortened_name_match(link_text, deck_name)
                    or is_plural_match(link_text, deck_name)
                    or is_flavor_name_match(link_text, set_code, number)):
                matched_by_printing = True
            elif is_character_name_match(link_text, deck_name):
                sharers = cards.character_names.get(normalize_name(character_name(deck_name)), [])
                if len(set(sharers)) > 1:
                    issues.append(Issue(
                        "ERROR",
                        f"Ambiguous character name: [{link_text}]({url}) could be any of "
                        f"{', '.join(sorted(set(sharers)))} in this decklist. Use a fuller "
                        "name (or the card's epithet) to say which one it is.",
                    ))
                else:
                    matched_by_printing = True
            else:
                issues.append(Issue(
                    "ERROR",
                    f"Printing collision: [{link_text}]({url}) points to {set_code}/{number}, "
                    f"but the decklist has '{deck_name}' at that exact printing "
                    f"({deck_set} {deck_number}). Before editing anything, fetch "
                    f"https://api.scryfall.com/cards/{set_code}/{number} and check its "
                    f"'flavor_name' field: if it equals '{link_text}', the README was already "
                    "correct and this printing just needs to be added to FLAVOR_NAMES above. "
                    f"Only if 'flavor_name' does NOT match should you treat '{link_text}' as a "
                    f"mistaken name and rewrite the beat around '{deck_name}''s real identity "
                    "(name, art, printed flavor text) — never a same-slot word swap.",
                ))
    elif path_parts[0] == "search":
        issues.append(Issue(
            "ERROR",
            f"Scryfall search link not allowed: {url}. Link directly to the card's "
            "own page (/card/<set>/<number>) so the art shown matches the printing "
            "the story means.",
        ))
    else:
        issues.append(Issue("ERROR", f"Unrecognized scryfall.com link shape (expected /card/ or /search): {url}"))

    if not matched_by_printing:
        require_in_deck(link_text, cards, issues)
    return issues


def check_link(link_text: str, url: str, deck_dir: Path, cards: DeckCards) -> list[Issue]:
    parsed = urllib.parse.urlparse(url)

    if parsed.scheme in ("http", "https"):
        domain = parsed.netloc.lower()
        if domain == "scryfall.com":
            return check_scryfall_link(link_text, url, parsed, cards)
        if domain == "deckcheck.co":
            return []
        return [Issue("WARNING", f"Unexpected external domain '{domain}' in [{link_text}]({url})")]

    if parsed.scheme:
        return [Issue("WARNING", f"Unexpected URL scheme '{parsed.scheme}' in [{link_text}]({url})")]

    # Local, repo-relative link (decklist exports, analysis files, mosaic images, ...).
    rel_path = urllib.parse.unquote(parsed.path)
    if not rel_path:
        return [Issue("ERROR", f"Empty local link target in [{link_text}]({url})")]
    resolved = (deck_dir / rel_path).resolve()
    if not resolved.exists():
        return [Issue("ERROR", f"Broken local link [{link_text}]({url}) -> {resolved} does not exist")]
    return []


def load_mosaic_order() -> dict[Path, list[str]]:
    """Deck directory -> its featured card names, from ``[mosaic_order]`` in
    ``deckcheck.toml``. These are the deck's thematic borderless/showcase
    treatments pinned to the front of its generated mosaic, and every README
    mention of them must be bolded.
    """
    if not DECKCHECK_CONFIG.exists():
        return {}
    with DECKCHECK_CONFIG.open("rb") as config_file:
        config = tomllib.load(config_file)
    mosaic_order = config.get("mosaic_order", {})
    paths = config.get("paths", {})
    result: dict[Path, list[str]] = {}
    for slug, names in mosaic_order.items():
        relative = paths.get(slug)
        if not relative:
            continue
        result[DECKS_DIR / relative] = list(names)
    return result


def check_featured_cards_are_bold(text: str, featured_names: list[str],
                                   cards: DeckCards | None = None) -> list[Issue]:
    """Every README link to one of the deck's featured mosaic_order cards must be
    wrapped in ``**bold**`` (e.g. ``**[Wedding Ring](...)**``) so these thematic
    borderless treatments stand out from the rest of the story text.
    """
    issues: list[Issue] = []
    for match in LINK_RE.finditer(text):
        link_text = match.group(1)
        for name in featured_names:
            is_match = (normalize_name(link_text) == normalize_name(name)
                        or is_shortened_name_match(link_text, name)
                        or is_character_name_match(link_text, name))
            if not is_match and cards is not None:
                printing = scryfall_card_printing(match.group(2))
                if printing is not None:
                    entry = cards.by_printing.get(printing)
                    if (entry is not None and normalize_name(entry[0]) == normalize_name(name)
                            and is_flavor_name_match(link_text, *printing)):
                        is_match = True
            if not is_match:
                continue
            before = text[max(0, match.start() - 2):match.start()]
            after = text[match.end():match.end() + 2]
            if before != "**" or after != "**":
                issues.append(Issue(
                    "ERROR",
                    f"[{link_text}]({match.group(2)}) refers to '{name}', one of this deck's "
                    "featured cards (mosaic_order in deckcheck.toml) — wrap it in bold: "
                    f"**[{link_text}]({match.group(2)})**.",
                ))
            break
    return issues


def find_narrative_span(text: str) -> tuple[int, int] | None:
    """Start/end offsets of the flavor narrative section: from the second
    top-level heading (the "## <Deck Name>" header) up to the next level-2
    heading (normally "## The Deck"). ``None`` if the document doesn't have
    at least two headings.
    """
    headings = [(len(m.group(1)), m.group(2).strip(), m.start()) for m in HEADING_RE.finditer(text)]
    if len(headings) < 2:
        return None
    start = headings[1][2]
    end = len(text)
    for level, _title, pos in headings[2:]:
        if level == 2:
            end = pos
            break
    return start, end


def check_commander_is_bold(text: str, cards: DeckCards, span: tuple[int, int] | None) -> list[Issue]:
    """Every README link to the deck's commander(s), within the flavor narrative
    section only, must be wrapped in ``**bold**`` (e.g. ``**[Finneas](...)**``)
    so the commander stands out from the rest of the cast in the story itself.
    """
    issues: list[Issue] = []
    if span is None or not cards.commander_names:
        return issues
    start, end = span
    for match in LINK_RE.finditer(text, start, end):
        link_text = match.group(1)
        for name in cards.commander_names:
            is_match = (normalize_name(link_text) == normalize_name(name)
                        or is_shortened_name_match(link_text, name)
                        or is_character_name_match(link_text, name))
            if not is_match:
                printing = scryfall_card_printing(match.group(2))
                if printing is not None:
                    entry = cards.by_printing.get(printing)
                    if (entry is not None and normalize_name(entry[0]) == normalize_name(name)
                            and is_flavor_name_match(link_text, *printing)):
                        is_match = True
            if not is_match:
                continue
            before = text[max(0, match.start() - 2):match.start()]
            after = text[match.end():match.end() + 2]
            if before != "**" or after != "**":
                issues.append(Issue(
                    "ERROR",
                    f"[{link_text}]({match.group(2)}) refers to the commander '{name}' — wrap it in "
                    f"bold in the flavor narrative: **[{link_text}]({match.group(2)})**.",
                ))
            break
    return issues


# Required metadata-table rows, in order, right after the "# <Commander>" title.
LAYOUT_TABLE_LABELS = ["Commander", "Colors", "Archetype", "Good against", "Struggles against"]

HEADING_RE = re.compile(r"^(#{1,6})[ \t]+(.+?)[ \t]*$", re.MULTILINE)
TABLE_HEADER_SEP_RE = re.compile(r"^\|\s*\|\s*\|\s*$\n^\|[-\s]+\|[-\s]+\|\s*$", re.MULTILINE)
TABLE_ROW_LABEL_RE = re.compile(r"^\|\s*\*\*(.+?)\*\*\s*\|", re.MULTILINE)
IMAGE_RE = re.compile(r"!\[[^\]]*\]\([^)]+\)")


def deck_flavor_name(deck_dir: Path) -> str | None:
    """The deck's flavor title: its folder name (e.g. "Somebunny Said I Do"
    for the folder "Somebunny Said I Do"). ``None`` if the folder has no name
    (shouldn't happen in practice).
    """
    name = deck_dir.name.strip()
    return name or None


def load_foil_cards(deck_dirs: list[Path]) -> tuple[dict[Path, dict[str, tuple]], list[str]]:
    """Deck directory -> ``{normalized card name: (raw name, set code,
    collector number, border_color)}`` for every card DeckCheck's live API
    reports as foil (``entry["isFoil"]``), across both the commander and
    mainboard boards.

    This is the one live-network exception to this script otherwise being a
    static offline linter (see module docstring): only DeckCheck knows which
    specific printing/finish is actually in the deck, the decklist and
    README don't record it. Failures (missing config, deck no longer public,
    unreachable API, ...) are swallowed into the returned warning list
    instead of crashing the run — the italics check is simply skipped for
    that deck, same as when the Scryfall bulk cache is missing.

    ``border_color`` is looked up from the local Scryfall bulk-data cache and
    is ``None`` if that cache isn't populated or doesn't have that printing;
    callers should treat "unknown border" as "can't verify, don't flag".
    """
    warnings: list[str] = []
    result: dict[Path, dict[str, tuple]] = {}
    if not DECKCHECK_CONFIG.exists():
        return result, warnings
    try:
        sources = sync_deckcheck.load_sources(DECKCHECK_CONFIG)
    except sync_deckcheck.SyncError as error:
        warnings.append(f"Could not load {DECKCHECK_CONFIG.name} for live foil status: {error}")
        return result, warnings

    border_index: dict[tuple[str, str], str] | None = None
    if BULK_FILE.exists():
        with BULK_FILE.open(encoding="utf-8") as f:
            bulk_cards = json.load(f)
        border_index = {
            (card["set"].lower(), card["collector_number"].lower()): card["border_color"]
            for card in bulk_cards
            if card.get("set") and card.get("collector_number") and card.get("border_color")
        }

    by_dir = {(DECKS_DIR / source.directory).resolve(): source for source in sources}
    for deck_dir in deck_dirs:
        source = by_dir.get(deck_dir.resolve())
        if source is None:
            continue
        try:
            deck = sync_deckcheck.fetch_deck(source)
        except sync_deckcheck.SyncError as error:
            warnings.append(f"{source.slug}: could not fetch live foil status from DeckCheck: {error}")
            continue
        foil_cards: dict[str, tuple] = {}
        for board_name in ("commanders", "mainboard"):
            for entry in sync_deckcheck.board_entries(deck, board_name):
                if not entry.get("isFoil"):
                    continue
                card = entry.get("card", {})
                name = card.get("name")
                if not name:
                    continue
                set_code = card.get("setCode", "")
                collector = card.get("collectorNumber", "")
                border_color = None
                if border_index is not None and set_code and collector:
                    border_color = border_index.get((set_code.lower(), collector.lower()))
                foil_cards[normalize_name(name)] = (name, set_code, collector, border_color)
        result[deck_dir] = foil_cards
    return result, warnings


def check_foil_cards_are_italicized(text: str, foil_cards: dict[str, tuple] | None,
                                     cards: DeckCards, featured_names: list[str] | None) -> list[Issue]:
    """Every README link to a card DeckCheck's live API reports as foil, whose
    printing isn't borderless, must be wrapped in *italics* (a single pair of
    asterisks, e.g. ``*[Grand Crescendo](...)*``) — except the commander(s)
    and the deck's bold-only featured ``mosaic_order`` cards, which use bold
    instead. A matching foil/non-borderless card missing italics, or a plain
    nonfoil/borderless card that's wrongly italicized, is a hard error.
    ``foil_cards`` is ``None`` when the live DeckCheck fetch wasn't available
    for this deck (see ``load_foil_cards``); the check is skipped entirely in
    that case rather than guessing.
    """
    if foil_cards is None:
        return []
    excluded = {normalize_name(name) for name in cards.commander_names}
    excluded |= {normalize_name(name) for name in (featured_names or [])}

    issues: list[Issue] = []
    for match in LINK_RE.finditer(text):
        link_text = match.group(1)
        matched_name: str | None = None

        printing = scryfall_card_printing(match.group(2))
        if printing is not None:
            printing_entry = cards.by_printing.get(printing)
            if printing_entry is not None and (
                normalize_name(link_text) == normalize_name(printing_entry[0])
                or is_shortened_name_match(link_text, printing_entry[0])
                or is_character_name_match(link_text, printing_entry[0])
                or is_plural_match(link_text, printing_entry[0])
                or is_flavor_name_match(link_text, *printing)
            ):
                matched_name = normalize_name(printing_entry[0])

        if matched_name is None:
            name_entry = cards.by_name.get(normalize_name(link_text))
            if name_entry is not None:
                matched_name = normalize_name(name_entry[0])
            else:
                sharers = cards.character_names.get(normalize_name(link_text))
                if sharers and len(set(sharers)) == 1:
                    matched_name = normalize_name(sharers[0])

        if matched_name is None or matched_name in excluded:
            continue

        before1 = text[max(0, match.start() - 1):match.start()]
        before2 = text[max(0, match.start() - 2):match.start()]
        after1 = text[match.end():match.end() + 1]
        after2 = text[match.end():match.end() + 2]
        is_bold = before2 == "**" and after2 == "**"
        is_italic = not is_bold and before1 == "*" and after1 == "*"

        foil_entry = foil_cards.get(matched_name)
        if foil_entry is not None:
            raw_name, set_code, collector, border_color = foil_entry
            if border_color is None:
                continue  # cache doesn't know this printing's border; don't guess
            if border_color == "borderless":
                if is_italic:
                    issues.append(Issue(
                        "ERROR",
                        f"[{link_text}]({match.group(2)}) is foil but its printing "
                        f"({set_code}/{collector}) is borderless, which already stands out "
                        f"visually — remove the italics: [{link_text}]({match.group(2)}).",
                    ))
                continue
            if not is_italic:
                issues.append(Issue(
                    "ERROR",
                    f"[{link_text}]({match.group(2)}) refers to '{raw_name}', which DeckCheck "
                    f"reports as foil ({set_code}/{collector}, border_color={border_color}) — "
                    f"wrap it in italics: *[{link_text}]({match.group(2)})*.",
                ))
        elif is_italic:
            issues.append(Issue(
                "ERROR",
                f"[{link_text}]({match.group(2)}) is italicized but DeckCheck does not report "
                f"this printing as foil — remove the italics: [{link_text}]({match.group(2)}).",
            ))
    return issues


def check_readme_layout(text: str, deck_dir: Path, cards: DeckCards) -> list[Issue]:
    """Enforce the shared house layout: a plain "# <Commander>" title, a
    metadata table, a "## <Deck Name>" narrative header, and a "## The Deck"
    section (holding the mosaic preview image) before a final
    "## Deck Resources" section. See the module docstring for the full shape.
    """
    issues: list[Issue] = []
    headings = [(len(m.group(1)), m.group(2).strip(), m.start()) for m in HEADING_RE.finditer(text)]
    if not headings:
        issues.append(Issue("ERROR", "README has no headings at all; expected a '# <Commander>' title."))
        return issues

    title_level, title_text, title_pos = headings[0]
    commander_name = cards.commander_names[0] if cards.commander_names else None
    if title_level != 1:
        issues.append(Issue(
            "ERROR",
            f"README must start with a level-1 '# <Commander>' title; found '{'#' * title_level} {title_text}'.",
        ))
    elif commander_name and title_text != commander_name:
        issues.append(Issue(
            "ERROR",
            f"README title '# {title_text}' should be just the commander's plain name: '# {commander_name}'.",
        ))

    next_pos = headings[1][2] if len(headings) > 1 else len(text)
    table_block = text[title_pos:next_pos]
    if not TABLE_HEADER_SEP_RE.search(table_block):
        issues.append(Issue(
            "ERROR",
            "Missing metadata table (`| | |` header row + `|---|---|` separator) right after the title.",
        ))
    row_labels = TABLE_ROW_LABEL_RE.findall(table_block)
    if row_labels != LAYOUT_TABLE_LABELS:
        missing = [label for label in LAYOUT_TABLE_LABELS if label not in row_labels]
        if missing:
            issues.append(Issue(
                "ERROR",
                f"Metadata table is missing row(s): {', '.join(missing)}. "
                f"Expected rows in order: {', '.join(LAYOUT_TABLE_LABELS)}.",
            ))
        else:
            issues.append(Issue(
                "ERROR",
                f"Metadata table rows are out of order. Expected: {', '.join(LAYOUT_TABLE_LABELS)}; "
                f"found: {', '.join(row_labels)}.",
            ))

    if len(headings) < 2:
        issues.append(Issue(
            "ERROR", "README is missing a '## <Deck Name>' narrative header after the metadata table."
        ))
    else:
        narrative_level, narrative_text, _narrative_pos = headings[1]
        if narrative_level != 2:
            issues.append(Issue(
                "ERROR",
                "Expected a level-2 narrative header right after the metadata table; found "
                f"'{'#' * narrative_level} {narrative_text}'.",
            ))
        flavor_name = deck_flavor_name(deck_dir)
        if flavor_name and narrative_text != flavor_name:
            issues.append(Issue(
                "ERROR",
                f"Narrative header '## {narrative_text}' should match the deck's name: '## {flavor_name}'.",
            ))

    the_deck = next(((i, h) for i, h in enumerate(headings) if h[0] == 2 and h[1] == "The Deck"), None)
    deck_resources = next(
        ((i, h) for i, h in enumerate(headings) if h[0] == 2 and h[1] == "Deck Resources"), None
    )
    if the_deck is None:
        issues.append(Issue("ERROR", "Missing '## The Deck' section with the mosaic preview image."))
    if deck_resources is None:
        issues.append(Issue("ERROR", "Missing '## Deck Resources' section."))
    if the_deck is not None and deck_resources is not None and the_deck[1][2] > deck_resources[1][2]:
        issues.append(Issue("ERROR", "'## The Deck' must come before '## Deck Resources'."))

    the_deck_span = None
    if the_deck is not None:
        idx, (_level, _title, pos) = the_deck
        end = headings[idx + 1][2] if idx + 1 < len(headings) else len(text)
        the_deck_span = (pos, end)
        if not IMAGE_RE.search(text[pos:end]):
            issues.append(Issue(
                "ERROR",
                "'## The Deck' section must contain the mosaic preview image "
                "(e.g. ![Deck mosaic](deck_mosaic_preview.jpg)).",
            ))

    for image in IMAGE_RE.finditer(text):
        if the_deck_span is None or not (the_deck_span[0] <= image.start() < the_deck_span[1]):
            issues.append(Issue(
                "ERROR",
                f"Mosaic image {image.group(0)} found outside the '## The Deck' section; move it there.",
            ))

    return issues


BASIC_LAND_NAMES = {"plains", "island", "swamp", "mountain", "forest", "wastes"}


def card_frequency_tier(deck_count: int) -> str:
    """README selection tier by number of decks running the card."""
    if deck_count <= 1:
        return "MUST"
    if deck_count == 2:
        return "SHOULD"
    if deck_count <= 4:
        return "MAY"
    return "NEVER"


def _resolve_narrative_card(link_text: str, url: str, cards: DeckCards) -> str | None:
    """Deck card a narrative Scryfall link refers to, or None."""
    printing = scryfall_card_printing(url)
    if printing is not None and printing in cards.by_printing:
        return cards.by_printing[printing][0]
    normalized = normalize_name(link_text)
    if normalized in cards.by_name:
        return cards.by_name[normalized][0]
    matches = {
        raw for raw, _set, _num in cards.by_name.values()
        if is_shortened_name_match(link_text, raw)
        or is_character_name_match(link_text, raw)
        or is_plural_match(link_text, raw)
    }
    return matches.pop() if len(matches) == 1 else None


def check_card_frequency(text: str, cards: DeckCards,
                         global_card_counts: dict[str, int] | None) -> list[Issue]:
    """Hard MUST/NEVER card-frequency gate for the flavor narrative.

    1 deck: MUST appear. 2: SHOULD (warning). 3-4: MAY. 5+: NEVER.
    Basic lands exempt. No narrative section -> nothing to check.
    """
    if not global_card_counts:
        return []
    span = find_narrative_span(text)
    if span is None:
        return []
    start, end = span
    linked: set[str] = set()
    issues: list[Issue] = []
    for match in LINK_RE.finditer(text, start, end):
        if scryfall_card_printing(match.group(2)) is None:
            continue
        raw = _resolve_narrative_card(match.group(1), match.group(2), cards)
        if raw is None or normalize_name(raw) in BASIC_LAND_NAMES:
            continue
        linked.add(normalize_name(raw))
        count = global_card_counts.get(normalize_name(raw), 1)
        if card_frequency_tier(count) == "NEVER":
            issues.append(Issue(
                "ERROR",
                f"'{raw}' is linked in the narrative but {count} decks run it "
                f"(5+ = NEVER: too common to say anything about this deck).",
            ))
    for normalized, (raw, _set, _num) in sorted(cards.by_name.items()):
        if normalized in BASIC_LAND_NAMES or normalized in linked:
            continue
        tier = card_frequency_tier(global_card_counts.get(normalized, 1))
        if tier == "MUST":
            issues.append(Issue(
                "ERROR",
                f"'{raw}' is unique to this deck (1 deck = MUST) but is not "
                f"linked in the narrative.",
            ))
        elif tier == "SHOULD":
            issues.append(Issue(
                "WARNING",
                f"'{raw}' is in 2 decks (SHOULD) but is not linked in the narrative.",
            ))
    return issues


def check_readme(readme_path: Path, deck_dir: Path, cards: DeckCards,
                  featured_names: list[str] | None = None,
                  foil_cards: dict[str, tuple] | None = None,
                  global_card_counts: dict[str, int] | None = None) -> list[Issue]:
    issues: list[Issue] = []
    text = readme_path.read_text(encoding="utf-8")

    matches = list(LINK_RE.finditer(text))
    url_spans = [match.span(2) for match in matches]

    for bare in BARE_URL_RE.finditer(text):
        if not any(start <= bare.start() < end for start, end in url_spans):
            snippet = bare.group(0)[:80]
            issues.append(Issue("ERROR", f"Unlinked or malformed URL: {snippet}"))

    remainder = LINK_RE.sub("", text)
    for lineno, line in enumerate(remainder.splitlines(), start=1):
        if "[" in line or "]" in line:
            issues.append(Issue(
                "ERROR",
                f"Stray '[' or ']' outside a recognized markdown link (line {lineno}): {line.strip()[:100]}",
            ))

    for match in matches:
        issues.extend(check_link(match.group(1), match.group(2), deck_dir, cards))

    if featured_names:
        issues.extend(check_featured_cards_are_bold(text, featured_names, cards))

    issues.extend(check_commander_is_bold(text, cards, find_narrative_span(text)))

    issues.extend(check_foil_cards_are_italicized(text, foil_cards, cards, featured_names))

    issues.extend(check_readme_layout(text, deck_dir, cards))

    issues.extend(check_card_frequency(text, cards, global_card_counts))

    return issues



def build_global_card_counts(deck_dirs: list[Path]) -> dict[str, int]:
    """Normalized card name -> number of decks (repo-wide) that play it."""
    counts: dict[str, int] = {}
    for deck_dir in deck_dirs:
        cards = parse_decklist(deck_dir / "decklist.dck")
        for normalized in cards.by_name:
            counts[normalized] = counts.get(normalized, 0) + 1
    return counts


def find_uncovered_cards(readme_text: str, cards: DeckCards,
                          global_card_counts: dict[str, int] | None = None) -> list[tuple[str, int]]:
    """Decklist cards (basic lands excluded) that no README link mentions by name.

    Returns (card name, other-decks-playing-it count) pairs, sorted with the
    most deck-unique cards (fewest other decks) first.
    """
    global_card_counts = global_card_counts or {}
    covered_links = [(match.group(1), match.group(2)) for match in LINK_RE.finditer(readme_text)]
    covered_texts = [text for text, _url in covered_links]
    covered = {normalize_name(text) for text in covered_texts}
    uncovered = []
    for normalized, (raw_name, set_code, number) in cards.by_name.items():
        if normalized in BASIC_LAND_NAMES or normalized in covered:
            continue
        if any(is_shortened_name_match(text, raw_name) or is_character_name_match(text, raw_name)
               or is_plural_match(text, raw_name)
               for text in covered_texts):
            continue
        if set_code and number and any(
                scryfall_card_printing(url) == (set_code.lower(), number.lower())
                and is_flavor_name_match(text, set_code, number)
                for text, url in covered_links):
            continue
        uncovered.append((raw_name, global_card_counts.get(normalized, 1) - 1))
    uncovered.sort(key=lambda item: (item[1], item[0].lower()))
    return uncovered


def discover_decks() -> list[Path]:
    return sorted(
        {dck.parent for dck in DECKS_DIR.rglob("decklist.dck") if (dck.parent / "README.md").exists()}
    )


# Display order for the report's grouped uncovered-card section.
TYPE_GROUPS = ["Creature", "Sorcery", "Instant", "Artifact", "Enchantment", "Land"]
# Priority order for classifying a type_line that spans multiple of the above
# (e.g. "Artifact Creature", "Land Creature") — first match wins.
_TYPE_CLASSIFY_ORDER = ("Land", "Creature", "Artifact", "Enchantment", "Instant", "Sorcery")


def _build_type_index() -> dict[str, str]:
    with BULK_FILE.open(encoding="utf-8") as f:
        bulk_cards = json.load(f)
    index: dict[str, str] = {}
    for card in bulk_cards:
        name = card.get("name")
        type_line = card.get("type_line")
        if not name or not type_line:
            continue
        # Also index the front-face name, for split/DFC/adventure cards.
        for key in {normalize_name(name), normalize_name(name.split(" // ")[0])}:
            index.setdefault(key, type_line)
    return index


def load_type_index() -> dict[str, str] | None:
    """Normalized card name -> Scryfall ``type_line``, read from a local bulk-data
    cache, if one is present. Never calls the network; returns ``None`` if that
    cache hasn't been populated yet.

    The full ~600 MB bulk file is distilled into a small name->type_line
    side-car (``card_type_index.json``) so repeat runs stay fast.
    """
    if not BULK_FILE.exists():
        return None
    if TYPE_INDEX_FILE.exists() and TYPE_INDEX_FILE.stat().st_mtime >= BULK_FILE.stat().st_mtime:
        with TYPE_INDEX_FILE.open(encoding="utf-8") as f:
            return json.load(f)
    index = _build_type_index()
    TYPE_INDEX_FILE.write_text(json.dumps(index), encoding="utf-8")
    return index


def classify_card_type(type_line: str) -> str:
    for group in _TYPE_CLASSIFY_ORDER:
        if group in type_line:
            return group
    return "Other"


def group_uncovered_by_type(
    uncovered: list[tuple[str, int]], type_index: dict[str, str] | None
) -> list[tuple[str, list[tuple[str, int]]]] | None:
    """Bucket an already-sorted uncovered list by card type. ``None`` if types
    aren't available (no local bulk-data cache yet)."""
    if type_index is None:
        return None
    buckets: dict[str, list[tuple[str, int]]] = {}
    for name, count in uncovered:
        type_line = type_index.get(normalize_name(name), "")
        group = classify_card_type(type_line) if type_line else "Unknown"
        buckets.setdefault(group, []).append((name, count))
    order = TYPE_GROUPS + ["Other", "Unknown"]
    return [(group, buckets[group]) for group in order if group in buckets]


REPORT_FILENAME = "readme_check_report.md"


def render_report(rel: Path, errors: list[Issue], warnings: list[Issue],
                   uncovered: list[tuple[str, int]], type_index: dict[str, str] | None) -> str:
    lines = [
        f"# README check report — {rel.name}",
        "",
        "Generated by `scripts/check_readmes.py`. Gitignored; regenerated on every run.",
        "",
        f"Status: {'FAIL' if errors else 'OK'} "
        f"({len(errors)} error(s), {len(warnings)} warning(s), {len(uncovered)} uncovered card(s))",
        "",
    ]

    lines.append("## Errors" if errors else "## Errors\n\nNone.")
    for issue in errors:
        lines.append(f"- {issue.message}")
    lines.append("")

    lines.append("## Warnings" if warnings else "## Warnings\n\nNone.")
    for issue in warnings:
        lines.append(f"- {issue.message}")
    lines.append("")

    lines.append("## Cards not mentioned in the README (most deck-unique first)")
    if not uncovered:
        lines.append("None.")
        lines.append("")
        return "\n".join(lines)

    grouped = group_uncovered_by_type(uncovered, type_index)
    if grouped is None:
        lines.append("_Card-type grouping unavailable — no local Scryfall cache found at "
                      "`scripts/.cache/scryfall_default_cards.json`._")
        lines.append("")
        for name, count in uncovered:
            label = "deck" if count == 1 else "decks"
            lines.append(f"- {name} ({count} other {label})")
        lines.append("")
    else:
        for group, cards_in_group in grouped:
            lines.append(f"### {group}")
            for name, count in cards_in_group:
                label = "deck" if count == 1 else "decks"
                lines.append(f"- {name} ({count} other {label})")
            lines.append("")

    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("decks", nargs="*", help="Deck folder-name substrings to check (default: all).")
    parser.add_argument("--strict", action="store_true", help="Treat warnings as errors.")
    parser.add_argument("--offline", action="store_true",
                         help="Skip the live DeckCheck fetch used to enforce the foil-italics rule.")
    args = parser.parse_args()

    deck_dirs = discover_decks()
    if not deck_dirs:
        print("No decks with both README.md and decklist.dck found.", file=sys.stderr)
        return 1

    # Card-uniqueness counts always span the whole repo, independent of any --decks filter below.
    global_card_counts = build_global_card_counts(deck_dirs)
    mosaic_order = load_mosaic_order()

    type_index = load_type_index()
    if type_index is None:
        print("Note: scripts/.cache/scryfall_default_cards.json not found; the uncovered-card report "
              "section won't be grouped by type.",
              file=sys.stderr)

    foil_cards_by_deck: dict[Path, dict[str, tuple]] = {}
    if args.offline:
        print("Note: --offline set; skipping the foil-italics check (live DeckCheck fetch).", file=sys.stderr)
    else:
        foil_cards_by_deck, foil_warnings = load_foil_cards(deck_dirs)
        for warning in foil_warnings:
            print(f"Note: {warning} — foil-italics check skipped for that deck.", file=sys.stderr)

    if args.decks:
        wanted = [needle.lower() for needle in args.decks]
        deck_dirs = [d for d in deck_dirs if any(needle in d.name.lower() for needle in wanted)]
        if not deck_dirs:
            print("No decks matched the given filters.", file=sys.stderr)
            return 1

    had_errors = False
    for deck_dir in deck_dirs:
        cards = parse_decklist(deck_dir / "decklist.dck")
        readme_path = deck_dir / "README.md"
        issues = check_readme(readme_path, deck_dir, cards, mosaic_order.get(deck_dir),
                               foil_cards_by_deck.get(deck_dir), global_card_counts)
        uncovered = find_uncovered_cards(readme_path.read_text(encoding="utf-8"), cards, global_card_counts)

        errors = [i for i in issues if i.level == "ERROR"]
        warnings = [i for i in issues if i.level == "WARNING"]
        if args.strict:
            errors, warnings = errors + warnings, []

        rel = deck_dir.relative_to(REPO_DIR)
        print(f"\n{rel}")
        if not errors and not warnings:
            print("  OK")
        for issue in errors:
            print(f"  ERROR: {issue.message}")
        for issue in warnings:
            print(f"  WARNING: {issue.message}")
        if uncovered:
            formatted = [f"{name} ({count} other {'deck' if count == 1 else 'decks'})" for name, count in uncovered]
            print(f"  INFO: {len(uncovered)} deck card(s) not mentioned in the README "
                  f"(most deck-unique first): {', '.join(formatted)}")

        (deck_dir / REPORT_FILENAME).write_text(
            render_report(rel, errors, warnings, uncovered, type_index), encoding="utf-8"
        )

        had_errors = had_errors or bool(errors)

    return 1 if had_errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
