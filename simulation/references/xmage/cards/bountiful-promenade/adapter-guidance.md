Extend `org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll`
exactly, as specified in metadata. This pinned class creates four actual players
at 20 life, unlimited range, in turn order A -> D -> C -> B. Do not substitute
the duel base or the range-ONE multiplayer base. Use JUnit 4. All manifest
methods must independently execute the game and assert their observable results.
No engine, card, or test harness modifications; no fabricated condition state.
The SDK supplies pinned API signatures; no files or tools are available to you.

## Exact semantics and fixtures

The condition is
`game.getOpponents(source.getControllerId(), true).stream()
.map(game::getPlayer).filter(Objects::nonNull).count() >= 2`.
The boolean `true` excludes players that left immediately, not at the next turn.
The entry replacement taps only when that condition is false. It does not
actively untap an object when true, does not use the stack, and is reapplied on
every zone entry. Green and white are two separate `{T}` mana abilities.

Use `addCard(Zone.HAND, playerA, "Bountiful Promenade", 1)` and real
`playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Bountiful Promenade")`.
Do not initialize the source on the battlefield when testing entry.
For exactly two opponents queue `concede(1, PhaseStep.PRECOMBAT_MAIN, playerB)`
before the land play. For exactly one, queue concessions for B and C, leaving
A and D. Check departures using `checkPlayerInGame` before the entry; assert the
land tapped/untapped immediately in the same phase with `checkPermanentTapped`.
Never concede the final opponent: the game ends and cannot test another entry.
For same-phase elimination, ensure both concessions precede the land play
without advancing the turn. For player-C cases, play on turn 3; concede B alone
for two opponents, or A and B for one opponent (leaving C and D). No assumption
that turn 2 belongs to B is valid in this harness.

For green/white mana, put Upwelling on the battlefield so mana persists through the
stop phase. Play the source first, activate exactly one corresponding ability
using prefix `{T}: Add {G}` or `{T}: Add {W}`, then assert one chosen mana and
zero all five other mana types. Fixed-color abilities require no color choice.
Check both prefixes unplayable after tapped entry. Do not issue an activation
that is expected to fail; use `checkPlayableAbility` instead.

For flicker: play Promenade with three opponents, check untapped entry, eliminate B
and C, and cast Ghostly Flicker targeting `"Bountiful Promenade^Island"` using three
separate Islands. Preproduce the blue mana to avoid auto-payment tapping Promenade.
Check the returning Promenade tapped in the same turn. It must still be owned and
controlled by A. Ghostly Flicker is an instant costing {2}{U} and returns its
targets under its caster's control.

For Crop Rotation, put Promenade in A's library, Forest on the battlefield, and
Crop Rotation in A's hand. Produce green from Forest before casting, choose that
Forest for the sacrifice cost, select Promenade from the library. With B and C
conceded Promenade must enter tapped. To prove no land play was consumed, play a
Mountain from hand after the search and assert both lands on the battlefield.
Do not add another eligible library land that would make the choice ambiguous.

For Pithing Needle, cast it from hand using a separate prepaid mana source,
choose `"Bountiful Promenade"`, resolve, then play and activate Promenade. Named mana
abilities are not prohibited. For Root Maze, initialize the real enchantment
and play Promenade with all opponents active: Root Maze still forces tapped entry.

For borrowed entry, A initially plays Promenade, then C casts Confiscate on turn 3
targeting it, funded with six separate Islands. Resolve and check C controls
Promenade. C subsequently casts Ghostly Flicker targeting Promenade and C's Island,
funded with a separately prepaid {U}{U}{U}. The Confiscate aura falls off during
flicker, but the returning land is controlled by the flicker caster C, not owner
A. Concede B and D before reentry (leave A and C) and assert C's Promenade tapped;
assert A has no Promenade permanent. Never directly overwrite owner or controller.

## Pinned harness APIs

Imports: `mage.constants.Zone`, `PhaseStep`, `ManaType`,
`org.junit.Test`, and the exact base above.

```java
addCard(Zone zone, TestPlayer player, String name, int count);
playLand(int turn, PhaseStep step, TestPlayer player, String name);
concede(int turn, PhaseStep step, TestPlayer player);
checkPlayerInGame(String label, int turn, PhaseStep step, TestPlayer observer,
                 TestPlayer checkedPlayer, Boolean inGame);
checkPermanentTapped(String label, int turn, PhaseStep step, TestPlayer observer,
                     TestPlayer controller, String name, Boolean tapped, Integer count);
checkPlayableAbility(String label, int turn, PhaseStep step, TestPlayer player,
                     String abilityStartText, Boolean playable);
activateManaAbility(int turn, PhaseStep step, TestPlayer player, String prefix);
castSpell(int turn, PhaseStep step, TestPlayer player, String name, String targets);
waitStackResolved(int turn, PhaseStep step, TestPlayer player);
setChoice(TestPlayer player, String choice);
setChoice(TestPlayer player, boolean choice);
assertPermanentCount(Player player, String name, int count);
assertTappedCount(String name, boolean tapped, int count);
assertManaPool(Player player, ManaType color, int amount);
assertGraveyardCount(Player player, String name, int count);
```

Use `setStrictChooseMode(true)`, `setStopAt(1,
PhaseStep.POSTCOMBAT_MAIN)` (turn 3 for C), then `execute()`. Use player-specific
waits, not global waits. ManaType constants are WHITE, BLUE, BLACK, RED, GREEN,
COLORLESS; color-name strings are not valid `assertManaPool` arguments. A
protected helper may assert all six colors but must not become an extra @Test.
Do not assertTappedCount for an absent permanent.
