# Critters in Command Simulator

[All decks](../README.md) · [Strategy and research](reports/README.md) · [Oracle experiments](reports/oracle/README.md)

Run a small verified-planner game from the repository root:

```sh
(cd simulation && cargo build --release --locked)
simulation/target/release/cic-sim benchmark-planner simulation/reports/dumpster-dig.compile.json \
  --commander "Bello, Bard of the Brambles" --games 1 --max-turns 40
```

| Task | Guide |
|---|---|
| Understand the engine and card bundles | [Architecture](docs/architecture.md) |
| Import cards, compile decks and run tests | [Verification](docs/verification.md) and [XMage adapter](xmage-adapter/README.md) |
| Measure performance or compare results | [Benchmarking and metric definitions](docs/benchmarking.md) |
| Compare head-to-head, passive and versus games | [Opponent models](docs/opponents.md) |

## From card source to simulation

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

The simulator is MIT-licensed. Reference material retains its upstream license;
see `NOTICE` and the license next to the XMage snapshot.
