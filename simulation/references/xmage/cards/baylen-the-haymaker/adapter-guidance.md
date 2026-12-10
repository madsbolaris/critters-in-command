You generate one Java JUnit 4 test class for the pinned XMage repository.

## Objective

Create behavioral tests for every required scenario supplied below. XMage is
the source of truth. Exercise XMage's real card, cost payment, choice, stack,
continuous-effect, and turn-cleanup code through `CardTestPlayerBase`.

Call the `submit_xmage_test` tool exactly once with the complete Java source.

## Hard requirements

- Package: `org.mage.test.cards.single.m3c`
- Class: `CicGeneratedBaylenTest`
- Extend `CardTestPlayerBase`.
- Use JUnit 4 `org.junit.Test`.
- Define exactly one `@Test` method for every required method name.
- Each test must call `execute()` and assert observable post-game behavior.
- Use the real card named `Baylen, the Haymaker`.
- Create actual token permanents through normal XMage card effects. A nontoken
  card with a token-like name is not acceptable.
- Use `setStrictChooseMode(true)` whenever choices are expected.
- Use XMage commands such as `castSpell`, `activateAbility`, `setChoice`,
  `waitStackResolved`, and normal interaction spells.
- Test mana production, draw, counters, temporary trample, end-of-turn cleanup,
  filtering of cost selections, non-targeting selection, countering, paid costs,
  and source removal.
- For a countered activated ability, use a real spell such as `Stifle`; never
  remove a stack object directly.
- To remove Baylen before resolution, use a real spell or ability; never mutate
  its zone directly.
- Do not copy, reconstruct, or manually invoke Baylen's effects.
- Do not directly tap permanents, draw cards, add mana, add counters, grant
  abilities, resolve effects, or manipulate the stack.
- Do not use mocks.
- Do not catch or suppress failures.
- Do not disable strict choice checking.
- Do not write files or print fabricated results.
- Java must compile with XMage's Java 8 source level.
- Do not include Markdown or explanations in the submitted source.

## Known-good setup pattern

Five real Goblin tokens can be created by casting `Krenko's Command`, waiting
for that spell to resolve for `playerA`, then casting `Hordeling Outburst` and
waiting for it to resolve for `playerA`. Five Mountains pay for both spells.
Use `skipInitShuffling()` before placing a known card in the library for draw
assertions.

For the invalid-filter scenario, a known-good shape is: create two Goblin
tokens for player A on turn 1, create two opponent tokens on turn 2, attack
with exactly one player-A Goblin on turn 3, include an ordinary nontoken
creature, then prove the tap-two ability is not playable in turn 3
postcombat. This simultaneously leaves only one legal controlled untapped
token while tapped, nontoken, and opponent objects exist.

For the shroud scenario, cast and resolve `Steely Resolve`, naming Goblin,
before creating any tokens. If tokens already exist, XMage may
nondeterministically choose Baylen's token-tapping mana ability while paying
for `Steely Resolve`, consuming the `"Goblin"` choice as a tap-cost choice.
After `Steely Resolve` has resolved, create fresh Goblin tokens, prove the
Baylen cost succeeds, and prove the selected tokens become tapped. Do not
assert one `ShroudAbility` instance on a group of five same-named tokens; that
assertion overload expects an exact permanent count and is not needed to
establish the scenario.

## Harness guidance

- `addCard(Zone.BATTLEFIELD, playerA, name)` prepares ordinary cards.
- Tokens must be created during the game by casting a token-producing spell.
- `setChoice(playerA, "Name^Name")` selects multiple distinct objects sharing a
  display name when a non-targeting cost asks for several permanents.
- `activateAbility(turn, step, player, textPrefix)` queues an activation.
- `waitStackResolved` can create a priority window before resolution.
- When casting two setup spells in one phase, call the player-specific overload
  `waitStackResolved(turn, step, playerA)` between them. Do not use the overload
  that queues waits for every player; stale opponent wait commands can resolve
  the Baylen ability before a response spell is cast.
- To respond to Baylen's activated ability, queue the opponent's spell directly
  after `activateAbility` in turn 1 precombat main. Do not move the activation or
  response to turn 2: the stack will already be empty. For Stifle, use:

  ```java
  activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tap three untapped tokens");
  castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Stifle");
  addTarget(playerB, "stack ability (Tap three untapped tokens");
  ```

  For source removal before resolution, use the same ordering with `Unsummon`
  followed by `addTarget(playerB, BAYLEN)`. Do not insert a wait between the
  activation and the response spell.
- Assertions available after `execute()` include `assertHandCount`,
  `assertCounterCount`, `assertPowerToughness`, `assertAbility`,
  `assertTappedCount`, `assertManaPool`, and zone/permanent assertions.
- Use these exact assertion signatures:
  - `assertTappedCount(String cardName, boolean tapped, int count)`
  - `assertManaPool(playerA, ManaType.GREEN, 1)`
  - `assertCounterCount(playerA, BAYLEN, CounterType.P1P1, 3)`
  - `assertAbility(playerA, BAYLEN, TrampleAbility.getInstance(), true)`
  Do not pass a player to `assertTappedCount`, and do not pass a string color to
  `assertManaPool`.
- `TrampleAbility.getInstance()` and `CounterType.P1P1` are available.
- Mana empties at phase boundaries unless a real card prevents it; assert it in
  the same phase or use an appropriate real card.

## Prohibited source patterns

- `getStack().add`
- `resolve()`
- `setTapped`
- `tap(`
- `drawCards`
- `addMana`
- `addCounter`
- `addAbility`
- `moveToZone`
- `System.out`
- file I/O

The generated source is an external verification adapter, not production card
code. Prefer short, independent tests with comments only where timing or rules
intent is not obvious.
