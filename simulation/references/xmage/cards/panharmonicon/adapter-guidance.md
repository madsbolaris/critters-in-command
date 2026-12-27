# Panharmonicon: {4} artifact. If an artifact or creature entering the battlefield causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedPanharmoniconTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Life totals start
at 20. Cast creature spells with `castSpell(<turn>, PhaseStep.PRECOMBAT_MAIN,
playerX, "<name>")`. If the pinned engine asks the controller to choose the
order of simultaneous identical triggers or identical replacement effects,
queue exactly the choice it asks for with `setChoice` (strict mode reports
the missing choice); do not queue choices it never asks for.

Farmer Cotton ({X}{G}{W} legendary 1/1): "When Farmer Cotton enters, create X
1/1 white Halfling creature tokens and X Food tokens." Cast it with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton")` and announce
X with `setChoice(playerA, "X=<n>")` right after the cast command. Give A
exactly 1 Forest, 1 Plains, and X Wastes (each Wastes taps for {C}). Token
names are "Halfling Token" and "Food Token". Stop at
`setStopAt(1, PhaseStep.END_TURN)` unless stated (every spell and trigger has
resolved by then).

Grizzly Bears is a {1}{G} 2/2 creature. Impact Tremors ({1}{R} enchantment):
"Whenever a creature you control enters, Impact Tremors deals 1 damage to
each opponent." Panharmonicon and Impact Tremors are set up with
`addCard(Zone.BATTLEFIELD, <player>, "<name>")`.

## Methods

1. `cottonTriggersTwice`: A battlefield Panharmonicon, Forest, Plains, 1
   Wastes; X=1. Assert A Halfling Token 2 and Food Token 2.
2. `twoPanharmoniconsThreeTimes`: A battlefield two Panharmonicons, Forest,
   Plains, 1 Wastes; X=1. Assert Halfling Token 3 and Food Token 3.
3. `opponentsPanharmoniconDoesNothing`: B battlefield Panharmonicon; A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 1 and
   Food Token 1.
4. `panharmoniconInHandDoesNothing`: A hand Panharmonicon (never cast); A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert Halfling Token 1, Food
   Token 1, `assertHandCount(playerA, "Panharmonicon", 1)`.
5. `creatureEntersTremorsTriggersTwice`: A battlefield Panharmonicon, Impact
   Tremors, 2 Forests; hand Grizzly Bears; cast it turn 1. Assert A life 20,
   B life 18.
6. `tokensEnteringTriggerTremorsTwice`: A battlefield Panharmonicon, Impact
   Tremors, Forest, Plains, 1 Wastes; hand Farmer Cotton; X=1. Assert
   Halfling Token 2, Food Token 2, A life 20, B life 14.
