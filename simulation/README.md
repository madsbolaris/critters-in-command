# Critters in Command Simulator

This directory contains the isolated Rust card-compiler and simulation work.
Baylen, the Haymaker and Bello, Bard of the Brambles prove this path across
activated, mana, static, continuous, layered, and triggered behavior:

1. Verify an exact, pinned XMage Java source snapshot.
2. Fail closed while extracting known semantic constructors into Card IR.
3. Reproducibly generate the compiled Rust card definition.
4. Generate feature and negative scenarios from reusable IR templates.
5. Generate an XMage JUnit adapter through the GitHub Copilot SDK.
6. Run every required behavioral scenario in a pinned XMage checkout.
7. Require every generated semantic mutation to be detected.
8. Benchmark the general IR interpreter.

XMage is a build-time and verification oracle only. Simulated games do not
start XMage, a JVM, or another process. Card behavior is compiled into Rust
definitions under `src/generated/` and executed by the local Rust engine.

Each card's pinned source and verification artifacts are kept together:

```text
references/xmage/cards/<card-slug>/
  card.json
  source.java
  scenarios.json
  adapter-guidance.md
  live.json
```

The XMage license remains shared at `references/xmage/LICENSE`.
Bundle slugs keep possessives together by omitting apostrophes, for example
`Nature's Lore` uses `natures-lore`; other word separators become hyphens.
Class lookup and slugs normalize Unicode diacritics, so `Lim-Dûl's Vault`
matches `LimDulsVault` and uses `lim-duls-vault`; display names remain intact.

The reusable native runtime now includes resolution-time land searches,
library shuffling, intrinsic keyword layers, and self-entry replacements.
Putting a searched land onto the battlefield does not consume a land play.
Entry replacements are not stack-using triggers or additional casting costs:
Mox Diamond's optional land discard is evaluated on each entry, while Spire
Garden checks its controller's active opponent count at entry.
Activated fetch searches pay tap, life, and sacrifice costs before their
counterable stack resolution; countering does not refund costs, and resolution
uses the captured controller after the source leaves or changes zones.
Mana planning evaluates alternative source modes against colored requirements
and tracks activation damage as well as life payments. Tap-symbol availability
is shared with fetch activations, including controller, abilities, and sickness.
Each-opponent life-gain effects enumerate active recipients rather than assuming
fixed seats or healing players who already left the game.
Optional shockland entry payments debit the entering controller only when
chosen and legal, never untap a land forced to enter tapped, and apply again
on reentry. Search resolution exposes entry choices and is transactional.
The goldfish policy declines payments that would lose the player or cannot
prevent a forced tapped entry; exact-life payments remain legal in the rules
layer. Source extraction distinguishes a land's explicit null mana cost from
a nonland card with no mana cost, which is not silently treated as a free spell.
The native `ConserveLife` entry policy evaluates each searched card against the
life remaining after previous entries. Multi-land searches therefore retain
their declared selection limit without suicidal or forced-tapped life payments.

Additional land-play permissions are recomputed from live battlefield sources
and their current controllers, separately from each player's base allowance.
Ability loss, departure, control changes, and reentry do not refund plays already
used. Land plays require the active player's main phase, an empty spell and
ability stack, and a land in that player's hand; failed entries are atomic.
The main-phase policy reevaluates permissions after resolving each permanent,
so casting Exploration can enable another land immediately. Searches put lands
onto the battlefield without consuming a land play.

Generic spell-cost reductions use live sources, current controller, spell type,
and intact abilities. They reduce neither colored symbols nor explicit
colorless symbols, and never change printed mana value (including Bello's
animation threshold). Mandatory reductions stack with independently selectable
optional reductions; missing, excessive, and unused explicit choices are errors.
Commander tax is included before discounting, only for command-zone casts.
Mana planning and actual casting share the derived cost. Sources in hand,
on the stack, or departed from the battlefield cannot discount themselves.
The importer selects the existing Commander-duel harness for these cards so
their independent live suites can exercise actual command-zone tax behavior.
These mechanics do not imply that every card in a deck is supported; the
compiler and runtime capability gates below remain mandatory.

Untap steps now use one shared native rules path for the deck player and
surviving opponents; eliminated players are skipped when advancing turns.
The untap API separates an actual new step from repeated evaluation of the
same step, including additional untap steps within one turn. It respects
resolved current card types and typed restrictions (controller's step, any
untap step, or any untap), and stun counters replace an untap attempt without
untapping the permanent. Multiple permissions do not duplicate the attempt.
Untapping neither uses the stack nor generates mana. The legacy wrapper also
rejects a genuinely pending noncard ability stack.

Unwinding Clock's native implementation and independent Rust regressions are
present, but the card remains outside the verified catalog until its complete
live XMage suite passes. Resolved type overrides and untap restrictions are
shared rules-state inputs, not a claim that every type-changing or restricting
card, the complete layer system, or passive-opponent draws/land plays is already
implemented. The live suite also checks extra beginning phases and redundant
permissions with stun counters; oracle discrepancies must not be disguised
by weakening those expectations.

## Scaling and deck audit

Audit every unique card in the repository against a pinned XMage checkout:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  audit-decks --xmage /path/to/mage
```

The audit writes `simulation/reports/card-coverage.json`, records every
supported, unsupported, missing, or ambiguous card, and aggregates unsupported
XMage constructors by frequency.

Import one currently supported card into a deterministic bundle and native Rust
module:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  import-xmage-card --xmage /path/to/mage "Sol Ring"
```

Compile a deck fail closed:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  compile-deck --xmage /path/to/mage \
  "decks/Dumpster Diving/Dumpster Dig/decklist.txt" \
  --output simulation/reports/dumpster-dig.compile.json
```

Unsupported cards retain their exact compiler error and never receive empty or
approximate behavior.
Deck compilation requires each card's pinned source bundle, reproducible native
Rust definition, nonempty generated behavioral suite, killed semantic mutations,
and complete live XMage fixture with matching provenance. Extraction coverage in
the repository audit is an earlier stage; it does not mean a card passed this
verification gate. A card with missing tests remains unsupported by deck
compilation even if its source can be extracted. The checkout's engine/card
sources must also be clean and at the pinned commit.
The compile command writes its diagnostic report even for an incomplete deck,
then exits unsuccessfully if any card remains unsupported.

### Strategy and oracle experiments

The [strategy index](reports/strategy-oracle.md) links to [Bello](reports/oracle/bello.md),
[Baylen](reports/oracle/baylen.md) and the [JSONL query guide](reports/oracle/README.md).
From the repo root, preview a matrix, then add `--run` to execute and record it:

```sh
python3 scripts/oracle_matrix.py gap --kinds land,cast --salts 4,12
python3 scripts/oracle_matrix.py mulligan --steps 0,1,2 --bottoms 0,1
python3 scripts/oracle_matrix.py line --depth 1,2 --beam 4,8
python3 scripts/oracle_matrix.py tokens --draw spare,attackers,guarded --pump always,lethal
```

The first three commands use Bello's legacy oracle. `tokens` compares fixed
Baylen policies in the verified planner. **Actions → Oracle matrix** runs
selected permutations on the Mac and records completed arms on `main`.
**Strategy reports** validates PRs and refreshes the guides on `main`.

### Goldfish PR reports

Goldfish runs on pushes to `main` and owner-authored PRs from this repository
touching simulator inputs, the two decklists or reporting code. Open **Actions → Goldfish → Summary**
to read the results or download the artifact. **Actions → Goldfish → Run workflow**
also runs it manually on `main`. Main runs update the [benchmark history](reports/oracle/benchmarks.jsonl).
The personal macOS runner plays Bello and Baylen against
passive opponents with the verified planner, seeds 1 through 9,999, capped at
40 own turns. The report uses the checked-out revision's compiled decks and
rejects stale decklists. Regenerate changed decks with `compile-deck` above.

The report runs `benchmark-planner --report-p59`. Every seed is attempted.
Only the three [documented P59 failures](reports/baylen-oracle-audit.md)
(Baylen seeds 2048, 4904 and 8291, with their exact Harvestrite Host stack
errors) can be reported separately. If they succeed, they count normally.
`games`, win rates, turn statistics, deck metrics and result hashes cover
valid games only. `failed_seeds` lists excluded seeds and reasons when present.
Wall time includes all attempts. Any other failure stops the job. Without
the flag, `benchmark-planner` still fails on every simulation error.

The runner caches each deck independently under
`~/Library/Caches/critters-in-command/goldfish`. Identical release executable,
compiler, compiled deck and planner arguments reuse the original measurements
(including timings). The planner runs with default policies and no inherited
`CIC_*` overrides. A changed executable invalidates both decks: even the
Baylen helpers participate in shared card coverage. Formatting the Python
report again costs no games.

The report compares against cached measurements for the PR base, the previous
`main` tip on push, or the first parent for manual runs. It includes each
available `*.base.json` in the artifact.
Cargo's release dependency list identifies source and embedded data inputs
for this lookup. Missing baselines are reported, never simulated separately.
For local reuse, add `--cache /path/to/cache --base <commit>` to the command
below after a clean build and checkout. Omit both for a fresh measurement.

The artifact contains `report.md` and the complete `benchmark-planner` outputs
`dumpster-dig.json` and `baylen.json`, including histograms, by-turn rates,
cards held by policy, timings and result hashes. To reproduce from the repo
root with a new output directory:

```bash
(cd simulation && cargo build --release --locked)
python3 scripts/goldfish_report.py goldfish-results --games 9999
```

### Goldfish performance gate

Run the deterministic goldfish performance gate only after every card compiled:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  benchmark-goldfish simulation/reports/dumpster-dig.compile.json \
  --commander "Bello, Bard of the Brambles" \
  --games 10000 --max-turns 100
```

The commander is selected explicitly; other legendary creatures remain in the
library. The command refuses any deck containing unsupported cards or compiled
semantics not yet executable by the goldfish runtime. Compiler acceptance alone
does not prove a complete game. Unsupported behavior is never avoided by silently
leaving its cards uncast. It reports median and p95 game latency, games per
second, a deterministic result hash, terminal outcome counts, completed-game
counts, and a histogram plus median/p95 of completed-game turn counts.
Runs of 10,000 or more games fail if any game reaches the turn limit: censored
games cannot satisfy the complete-game performance gate.

### Opponent-library profiles

The approved future opponent-library defaults are fixed EDHREC average-deck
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

### Versus mode (opponent turns, stage 1)

`benchmark-versus` plays the deck against the three profiles as agents
(`src/goldfish/versus.rs`, report `reports/opponent-turns.md`): 40 life each,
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
every named approximation (V1 to V9) is listed in `reports/shortcut-audit.md`.

Run the complete local gate:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- verify-phase1
```

Run the ordinary checks:

```bash
cargo fmt --manifest-path simulation/Cargo.toml --check
cargo clippy --manifest-path simulation/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path simulation/Cargo.toml
```

## Verification boundary

Each XMage source is pinned by commit and SHA-256. The generated adapters run
every scenario in each card's manifest through XMage's real JUnit game harness.
The Rust gate checks the source, shared and card-specific prompts,
adapter, commit, exact scenario IDs, methods, semantic coverage, and successful
XMage results. A partial fixture fails verification.
The live runner also checks the actual Surefire XML: every manifest method must
run exactly once and pass, with no missing, unexpected, failed, or skipped tests.
It removes the named prior report before running, so stale results cannot satisfy
the gate.

Generate the adapter with a locally authenticated Copilot SDK:

```bash
cd simulation/copilot
npm install
npm run generate -- --card baylen-the-haymaker --xmage /path/to/mage
npm run generate -- --card bello-bard-of-the-brambles --xmage /path/to/mage
```

Regenerate the live fixture from a pinned XMage checkout:

```bash
simulation/xmage-adapter/run.sh baylen-the-haymaker /path/to/mage
simulation/xmage-adapter/run.sh bello-bard-of-the-brambles /path/to/mage
```

Generate and verify together with bounded compiler/test-informed repair:

```bash
simulation/copilot/generate-and-verify.sh command-tower /path/to/mage
```

Test the exact JUnit coverage gate:

```bash
python3 -m unittest discover -s simulation/xmage-adapter -p 'test_*.py'
```

The bounded Copilot repair loop retries both generation/validation errors and
live build/test failures, always re-running the live suite after a repair.
The structured submission tool validates code before accepting it and returns
specific validation feedback for up to three candidates within each SDK session.
Only one valid adapter can be accepted; rejected candidates cannot overwrite it.
Its prompt includes actual harness signatures extracted from the same clean,
pinned checkout, including selected card, player, zone, and Commander-watcher
APIs with their declaring files and exact parameter types. The generation
session has no filesystem or command tools.
Generation and live verification fingerprint their inputs and reject concurrent
changes to metadata, source, manifest, prompts, or the tested adapter instead of
minting a fixture with misleading provenance.
On exhaustion it restores previous adapters and fixtures (or removes newly
created ones), logging the last generated candidate for diagnosis without
accepting it. Its retry and rollback paths are covered by automated tests.

The simulator is MIT-licensed. Reference material retains its upstream license;
see `NOTICE` and the license next to the XMage snapshot.
