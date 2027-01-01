# Opponent models

[Simulator](../README.md) · [Reports](../reports/README.md)

The verified goldfish benchmarks play against three passive opponents.
They untap and resolve beginning-of-step triggers. Use head-to-head to
compare two verified decks, or the legacy versus mode for three opponent profiles.

## Verified head-to-head

Two compiled decks, each played by its own planner, in one two-player game on the verified
engine (40 life each, the first player skips its first draw, commander damage is lethal at 21,
and the first seat alternates with the seed). Each seat uses its goldfish policy
with duel-specific changes to combat and token spending. See the
[duel limitations](../reports/shortcut-audit.md#head-to-head).

## Opponent-library profiles

The legacy opponent-library defaults are fixed EDHREC average-deck
snapshots under `opponents/`: The Ur-Dragon Dragons, Yuriko Ninjas, and Atraxa
Superfriends. Each contains exactly 100 cards including its commander.
`profiles.json` records source URLs, snapshot date, source and decklist hashes,
and the intended passive 40-life policy with normal turns, draws, and one legal
land play from hand each turn, but no casting spells, attacking, or blocking.
All 231 distinct card names were independently checked against Scryfall for
Commander legality, color identity, and singleton/basic-land allowances on the
snapshot date. Local tests protect the exact lists, quantities, and commander
placement; online legality can change and is not re-fetched during tests.
The approved Atraxa curation replaces Sanctum Lurker, absent from the pinned
XMage source, with Djeru, With Eyes Open. Its Commander legality and white
color identity were checked independently. The manifest retains the original
source hashes and records the substitution separately from the curated-list
hash; this does not change the player's deck or admit unverified semantics.

These profiles are the goldfish runtime's opponent libraries for Etali, Primal
Conqueror (`src/goldfish/etali_saga.rs`): each is shuffled from its own seeded
stream, with opening hands and draws taken from the top. Land / nonland comes
from `opponents/library-types.json`, extracted from the pinned XMage source:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  opponent-library-types --xmage /path/to/mage
```
Casting a card stolen from an opponent still requires complete, verified
native semantics; these lists do not bypass the compiler or runtime gates.

## Versus mode (opponent turns, stage 1)

`benchmark-versus` plays the deck against the three profiles as agents
(`src/goldfish/versus.rs`, report [historical measurements](../reports/archive/opponent-turns.md)): 40 life each,
real turns with draws, one supported land drop, casts of supported permanents,
land searches and Demonic Tutor, attacks on the deck player, and blocks, both
chosen by the opponent predictor over outcomes resolved by the real combat
code. Same seeds as `benchmark-goldfish`, which stays the passive benchmark
with an unchanged result hash:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  benchmark-versus simulation/reports/dumpster-dig.compile.json --games 2000
```

In versus mode Bello also casts its interaction cards (Abrade, Beast Within,
Chaos Warp, Krosan Grip, Force of Vigor, Vandalblast, Untimely Malfunction,
Subterranean Tremors, Burgeoning) with predictor targeting
(`src/goldfish/versus/interaction.rs`); the passive benchmark still holds them.
It reports win rate, the win-turn distribution, losses, and the agents' event
counts. Opponent cards without verified semantics are dead in hand and counted;
every named approximation (V1 to V9) is listed in [the legacy audit](../reports/archive/legacy-shortcuts.md).
