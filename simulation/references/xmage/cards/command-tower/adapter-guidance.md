Extend `org.mage.test.serverside.base.CardTestCommanderDuelBase`, as supplied in
the metadata. This creates a real 40-life Commander game and inherits the usual
card command APIs. Use `addCard(Zone.COMMAND, playerA, "<commander>", 1)` to
register the actual commander.

CRITICAL: CardTestCommanderDuelBase loads CommanderDuel.dck, whose default
commander is Ob Nixilis of the Black Oath. Adding a custom commander alone does
NOT remove that default: the color identity becomes a union and incorrectly
includes Black. Define a public no-argument constructor for the generated test
class, call `super()`, then set `deckNameA = "RB Aggro.dck"` and
`deckNameB = "RB Aggro.dck"` BEFORE the inherited test setup creates players.
These are protected harness configuration fields; this is setup, not game-state
mutation. The game remains CommanderDuel but has no default deck commander.
Each scenario adds exactly its intended commander through Zone.COMMAND.

Use a REAL commander registration in this pinned harness,
not a noncommander legendary creature on the battlefield and not a fabricated
color-choice state.
The test package is supplied in metadata. Use normal JUnit 4.

The five monocolored commander scenarios must each assert the correct single
mana color and zero off-identity colors. Use actual monocolored legendary
creatures. A single available color is auto-selected by XMage; do NOT queue
an extra `setChoice` in those scenarios. Enable strict choose mode.

For multicolor, use Bello, Bard of the Brambles as commander, produce Red on one
activation and Green after an ordinary Twiddle untap (fund Twiddle with a
separate Island). Upwelling preserves the two mana across steps. Identity colors
remain available even after the commander is cast/moves to the battlefield.
Assert no White, Blue, Black, or Colorless mana.

For a colorless commander, use Karn, Silver Golem and assert no mana in any pool.
The pinned engine allows activation of Tower even with no available colored
identity: it taps but produces no mana. Activate normally, do not queue a color
choice, and assert tapped plus all six mana colors equal zero. Do not assert the
ability is unplayable: that assertion was experimentally false.

For casting Bello before activating Tower, explicitly pre-produce {R}{G}{G}
with two Forests and one Mountain in separate mana-ability commands, then cast
Bello using that pool. Otherwise automatic payment may tap Tower to pay for
Bello and the later Tower activation fails. Assert Bello on the battlefield,
not in command zone, plus the later allowed Tower mana.

Useful APIs:
`assertManaPool(playerA, ManaType.GREEN, 1)`, `assertLife(playerA, 40)`,
`assertTappedCount("Command Tower", true, 1)`, `setStopAt(1,
PhaseStep.POSTCOMBAT_MAIN)`, `execute()`. Include Upwelling where mana persists.
Use `waitStackResolved(turn, step, player)` only, not global waits.
Twiddle's optional untap uses `setChoice(caster, true)`, NOT a string "Untap".
`checkPlayableAbility` takes six arguments: description, turn, step, player,
ability prefix, and expected boolean.

For Pithing Needle, resolve naming Command Tower before activation; the named
prohibition must not inhibit a mana ability. Every test must execute and assert
observable results independently establishing its semantic tags.
