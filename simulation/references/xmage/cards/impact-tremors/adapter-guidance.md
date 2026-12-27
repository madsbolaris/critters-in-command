# Impact Tremors: {1}{R} enchantment. Whenever a creature you control enters, Impact Tremors deals 1 damage to each opponent.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedImpactTremorsTest extends CardTestPlayerBase {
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

Grizzly Bears is a {1}{G} 2/2 creature; Sol Ring is a {1} noncreature
artifact. Impact Tremors is set up with
`addCard(Zone.BATTLEFIELD, <player>, "Impact Tremors")`.

Farmer Cotton ({X}{G}{W} legendary 1/1): "When Farmer Cotton enters, create X
1/1 white Halfling creature tokens and X Food tokens." Cast it with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton")` and announce
X with `setChoice(playerA, "X=<n>")` right after the cast command. Give A
exactly 1 Forest, 1 Plains, and X Wastes (each Wastes taps for {C}). Token
names are "Halfling Token" and "Food Token". Stop at
`setStopAt(1, PhaseStep.END_TURN)` unless stated (every spell and trigger has
resolved by then).

## Methods

Assert life with `assertLife(playerA, n)` and `assertLife(playerB, n)`.

1. `creatureEntersDealsOneToOpponent`: A battlefield Impact Tremors and 2
   Forests; A hand Grizzly Bears; cast it turn 1. Assert
   `assertPermanentCount(playerA, "Grizzly Bears", 1)`, A life 20, B life 19.
2. `opponentsCreatureDoesNotTrigger`: A battlefield Impact Tremors; B
   battlefield 2 Forests, B hand Grizzly Bears; B casts it on turn 2
   (`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears")`);
   `setStopAt(2, PhaseStep.END_TURN)`. Assert B controls Grizzly Bears, A life
   20, B life 20.
3. `noncreatureDoesNotTrigger`: A battlefield Impact Tremors and 1 Mountain; A
   hand Sol Ring and Forest. Turn 1: `playLand(1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Forest")` and cast Sol Ring. Assert Sol Ring and Forest on A's
   battlefield, A life 20, B life 20.
4. `creatureTokensEachTrigger`: A battlefield Impact Tremors, Forest, Plains,
   2 Wastes; hand Farmer Cotton; X=2. Assert Halfling Token 2, Food Token 2,
   A life 20, B life 17.
5. `twoTremorsTriggerSeparately`: A battlefield two Impact Tremors and 2
   Forests; hand Grizzly Bears; cast it turn 1. Assert A life 20, B life 18.
6. `tremorsInHandDoesNothing`: A hand Impact Tremors (never cast) and Grizzly
   Bears; battlefield 2 Forests; cast Grizzly Bears turn 1. Assert B life 20
   and `assertHandCount(playerA, "Impact Tremors", 1)`.
