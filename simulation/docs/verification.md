# Compilation and verification

[Simulator](../README.md) · [Reports](../reports/README.md)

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

## Local checks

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
