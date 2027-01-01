# Critters in Command

Explore 16 animal-themed Commander decks, compare their cards, or test Bello
and Baylen in the Rust simulator.

[Decks](#the-decks) · [Card frequency](analysis/card-frequency.md) · [Simulator](simulation/README.md) · [Strategy and research](simulation/reports/README.md) · [DeckCheck sync](#syncing-from-deckcheck)

## The Decks

### Somebunny Is Having a Party

They all begin the same way—*somebunny’s having a party*—but no two parties end alike. One overruns the meadow with an adorable stampede. One drags her wedding guests around the world until their bank accounts empty. One serves a magnificent feast where the guests are also the ingredients.

* [Baylen, the Haymaker — *Somebunny Brought the Whole Warren*](decks/Somebunny%20Is%20Having%20a%20Party/Somebunny%20Brought%20the%20Whole%20Warren/README.md)
* [Finneas, Ace Archer — *Somebunny’s On the Menu*](decks/Somebunny%20Is%20Having%20a%20Party/Somebunny%E2%80%99s%20On%20the%20Menu/README.md)
* [Ms. Bumbleflower — *Somebunny Said I Do*](decks/Somebunny%20Is%20Having%20a%20Party/Somebunny%20Said%20I%20Do/README.md)

### Nuts About Capatalism

* [Camellia, the Seedmiser — *Nuts About Consumption*](decks/Nuts%20About%20Capatalism/Nuts%20About%20Consumption/README.md)
* [Chatterfang, Squirrel General — *Nuts About AI*](decks/Nuts%20About%20Capatalism/Nuts%20About%20AI/README.md)
* [Hazel of the Rootbloom — *Nuts About Replication*](decks/Nuts%20About%20Capatalism/Nuts%20About%20Replication/README.md)

### Dumpster Diving

* [Bello, Bard of the Brambles — *Dumpster Dig*](decks/Dumpster%20Diving/Dumpster%20Dig/README.md)
* [Muerra, Trash Tactician — *Dumpster Fire*](decks/Dumpster%20Diving/Dumpster%20Fire/README.md)

### Cold-Blooded Monsters

* [Clement, the Worrywort — *Cold-Blooded Calculations*](decks/Cold-Blooded%20Monsters/Cold-Blooded%20Calculations/README.md)
* [Gev, Scaled Scorch — *Cold-blooded Killers*](decks/Cold-Blooded%20Monsters/Cold-blooded%20Killers/README.md)

### Sky High Costs

* [Kastral, the Windcrested — *Sky High Fairs*](decks/Sky%20High%20Costs/Sky%20High%20Fairs/README.md)
* [Zinnia, Valley's Voice — *Sky High Military Spending*](decks/Sky%20High%20Costs/Sky%20High%20Military%20Spending/README.md)
* [Zoraline, Cosmos Caller — *Sky High Premiums*](decks/Sky%20High%20Costs/Sky%20High%20Premiums/README.md)

### Standalone decks

* [Lumra, Bellow of the Woods — *Unbearably Alone*](decks/Unbearably%20Alone/README.md)
* [Mabel, Heir to Cragflame — *Vermin in Vogue*](decks/Vermin%20in%20Vogue/README.md)
* [Vren, the Relentless — *Vermin in the Pantry*](decks/Vermin%20in%20the%20Pantry/README.md)

## Repository Layout

```
decks/
  <group>/
    <title>/
      README.md              # deck overview and local resources
      decklist.dck           # authoritative Forge decklist
      decklist.txt / decklist_moxfield.txt  # generated plain-text exports
      deck_mosaic.png / deck_mosaic_preview.jpg  # generated card mosaics
      party.toml             # optional mosaic and theme metadata
      theme_analysis.md      # optional per-card theme evaluation
      power_analysis.md      # optional strategy and power analysis
  <title>/                   # ungrouped decks sit directly under decks/
    ...
```

| Path | Description |
|------|-------------|
| [decks/](decks/) | Deck resources, exports and artwork |
| [analysis/](analysis/) | Cross-deck [frequency data](analysis/card-frequency.json), generated with `python3 scripts/card_frequency.py` |
| [simulation/](simulation/README.md) | Compiler, verification, benchmarks and opponent models |
| [simulation/reports/](simulation/reports/README.md) | Strategy guides, limitations, research and historical measurements |
| [scripts/generate_mosaic.py](scripts/generate_mosaic.py) | Generates mosaics for every deck (`python scripts/generate_mosaic.py [slug]`) |
| [scripts/dck_to_text.py](scripts/dck_to_text.py) | Exports decklists to plain text |
| [scripts/dck_to_moxfield.py](scripts/dck_to_moxfield.py) | Exports decklists to Moxfield/Archidekt set-code format |
| [card_images/](card_images/) | Shared cache of card images from Scryfall |
| [.github/workflows/update-mosaics.yml](.github/workflows/update-mosaics.yml) | Automatically regenerates and commits deck images on card changes |

## Syncing from DeckCheck

DeckCheck is the source of truth for deck membership and printings. Map each
stable slug to its grouped directory under `[paths]` and its public URL under
`[folders]` in [deckcheck.toml](deckcheck.toml):

```toml
[paths]
baylen = "Somebunny Is Having a Party/Somebunny Brought the Whole Warren"
lumra = "Unbearably Alone"

[folders]
baylen = "https://deckcheck.co/app/decklist/PUBLIC_ID"
```

`[mosaic_order]` lists featured cards in order after the commander. Include
every borderless, full-art and extended-art printing. Framed showcase cards
sort with regular cards unless explicitly listed. Generation fails if a
required card is missing or a listed card no longer qualifies.

`[image_language]` optionally overrides the language used for a selected
printing's mosaic image, for example `"set/collector" = "ja"`. Language-specific
images use cache names such as `card_images/set_collector_ja.jpg`; Forge decklists
remain language-neutral.

Preview or apply the sync with:

```bash
python3 scripts/sync_deckcheck.py --dry-run
python3 scripts/sync_deckcheck.py
python3 scripts/sync_deckcheck.py --deck dumpster-dig
```

The script uses DeckCheck's documented, keyless public-deck endpoint and writes
each deck directly to the grouped directory configured under `[paths]` in
[deckcheck.toml](deckcheck.toml) as `decklist.dck`. The exact card images
selected in DeckCheck are downloaded
to the shared `card_images/<set>_<collector>.jpg` cache unless `--no-images` is
passed. Text exports and mosaics are regenerated after a successful sync unless
`--no-artifacts` is passed. Fetch, configuration, deck size, visibility, format,
image, and artifact errors exit with status 2.

DeckCheck does not document a public profile or folder-list endpoint, and its
API policy disallows scraping. Consequently, newly published decks must be
added to [deckcheck.toml](deckcheck.toml) before the supported API can sync them.
