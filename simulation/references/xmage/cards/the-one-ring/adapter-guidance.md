# The One Ring: {4} legendary artifact. "Indestructible. When The One Ring enters, if you cast it, you gain protection from everything until your next turn. At the beginning of your upkeep, you lose 1 life for each burden counter on The One Ring. {T}: Put a burden counter on The One Ring, then draw a card for each burden counter on The One Ring."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTheOneRingTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, a `setStopAt(...)`, and `execute()`.
Never move, tap, untap, or edit permanents, mana, life, counters, the
library, or the stack directly after setup. No `runCode`. Nothing in these
methods asks a choice (the Ring's triggers and ability have none): queue no
`setChoice` and no `addTarget`.

## Setup facts (read first)

Player A's turns are 1 and 3, player B's turns are 2 and 4. A does not draw on
turn 1; A draws one card in turn 3's draw step. Life starts at 20. Player B
keeps the test base's default library (never remove B's library), so B's draws
are harmless. Any method that reaches turn 3 must give A library cards
(`addCard(Zone.LIBRARY, playerA, "Island", n)`), or A would lose on the draw.

Cards: "Wastes" pays {C}; "Mountain" pays {R}; "Flame Rift" {1}{R} sorcery,
"Flame Rift deals 4 damage to each player" (no target); "Shatter" {1}{R}
instant, "Destroy target artifact"; "Island" is only library filler.

Cast the Ring with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The One
Ring")` (A has exactly 4 Wastes). B casts Flame Rift with `castSpell(<turn>,
PhaseStep.PRECOMBAT_MAIN, playerB, "Flame Rift")` and Shatter with
`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "The One Ring")`.
Activate the Ring with `activateAbility(<turn>, PhaseStep.PRECOMBAT_MAIN,
playerA, "{T}: Put a burden counter")` (prefix of its rule text). Counters are
asserted with `assertCounterCount(playerA, "The One Ring", CounterType.BURDEN,
n)`.

## Methods

1. `castRingProtectsFromDamage`: A battlefield 4 Wastes, hand The One Ring. B
   battlefield 2 Mountain, hand 1 Flame Rift. A casts the Ring on turn 1; B
   casts Flame Rift on turn 2. Stop at `(2, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "The One Ring", 1)`, `assertLife(playerA,
   20)`, `assertLife(playerB, 16)`, `assertGraveyardCount(playerB, "Flame
   Rift", 1)`.
2. `protectionEndsAtYourNextTurn`: A battlefield 4 Wastes, hand The One Ring,
   library 6 "Island". B battlefield 2 Mountain, hand 2 Flame Rift. A casts the
   Ring on turn 1; B casts Flame Rift on turn 2 and again on turn 4. Stop at
   `(4, PhaseStep.END_TURN)`. (A's turn-3 upkeep trigger finds no burden
   counter and loses nothing.) Assert `assertLife(playerA, 16)`,
   `assertLife(playerB, 12)`, `assertGraveyardCount(playerB, "Flame Rift", 2)`,
   `assertCounterCount(playerA, "The One Ring", CounterType.BURDEN, 0)`.
3. `ringPutOntoBattlefieldGivesNoProtection`: A battlefield The One Ring (added
   directly with `addCard(Zone.BATTLEFIELD, ...)`, so it was never cast). B
   battlefield 2 Mountain, hand 1 Flame Rift. B casts Flame Rift on turn 2.
   Stop at `(2, PhaseStep.END_TURN)`. Assert `assertLife(playerA, 16)`,
   `assertLife(playerB, 16)`, `assertPermanentCount(playerA, "The One Ring",
   1)`.
4. `tapAddsBurdenThenDrawsOne`: A battlefield The One Ring, library 5
   "Island". A activates the Ring on turn 1. Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertCounterCount(playerA, "The One Ring",
   CounterType.BURDEN, 1)`, `assertHandCount(playerA, "Island", 1)`,
   `assertHandCount(playerA, 1)`, `assertLibraryCount(playerA, 4)` (or
   `assertEquals(4, currentGame.getPlayer(playerA.getId()).getLibrary().size())`),
   `assertTapped("The One Ring", true)`, `assertLife(playerA, 20)`.
5. `secondActivationLosesLifeAndDrawsTwo`: A battlefield The One Ring, library
   10 "Island". A activates the Ring on turn 1 and again on turn 3 (precombat
   main, after the upkeep trigger and the draw). Turn 3's upkeep trigger
   loses 1 life (one burden counter); the turn-3 activation puts the second
   counter and draws two. Stop at `(3, PhaseStep.END_TURN)`. Assert
   `assertLife(playerA, 19)`, `assertCounterCount(playerA, "The One Ring",
   CounterType.BURDEN, 2)`, `assertHandCount(playerA, 4)` (1 + 1 drawn in the
   draw step + 2), library size 6.
6. `ringIsIndestructible`: A battlefield The One Ring. B battlefield 2
   Mountain, hand Shatter. B casts Shatter targeting The One Ring on turn 2.
   Stop at `(2, PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA,
   "The One Ring", 1)`, `assertGraveyardCount(playerB, "Shatter", 1)`,
   `assertGraveyardCount(playerA, "The One Ring", 0)`.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`,
`mage.counters.CounterType`, `org.junit.Test`, plus `static
org.junit.Assert.assertEquals` if you use the library-size form.
