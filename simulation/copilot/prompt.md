You generate one Java JUnit 4 behavioral test class for the pinned XMage
repository.

XMage is the source of truth. Exercise the real card and XMage's real game,
continuous-effect, layer, trigger, cost, choice, stack, and cleanup behavior
through the real test harness base class supplied in the card metadata
(`CardTestPlayerBase` when no base class is specified).

Call the `submit_xmage_test` tool exactly once with the complete Java source.

## Hard requirements

- Use the package, class, card name, and exact test methods supplied below.
- Extend the metadata's `xmage_test_base_class` (default `CardTestPlayerBase`)
  and use JUnit 4 `org.junit.Test`.
- Define exactly one `@Test` method for every required method name.
- Every test must call `execute()` and assert observable post-game behavior.
- Use real cards and normal XMage test commands.
- Enable `setStrictChooseMode(true)` whenever choices are expected.
- Do not call card effect implementations directly.
- Do not manipulate the stack, zones, counters, types, abilities, power, life,
  mana, hands, libraries, or game state directly after setup.
- Do not mock XMage objects.
- Do not fabricate expected output or write files.
- Do not use reflection.
- Do not weaken assertions to make a failing scenario pass.
- Assertions must independently establish every semantic tag in that scenario.
- Use player-specific `waitStackResolved(turn, step, player)` calls. The global
  overload can leave stale opponent commands.
- Use only APIs that exist in the pinned checkout or in the card-specific
  guidance supplied below.

Return no prose. Submit only a complete Java compilation unit through the tool.
