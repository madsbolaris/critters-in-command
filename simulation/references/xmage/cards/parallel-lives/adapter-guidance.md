# Parallel Lives: {3}{G} enchantment. If an effect would create one or more creature tokens under your control, it creates twice that many of those tokens instead.

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedParallelLivesTest extends CardTestPlayerBase {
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

## Scope

These methods verify creature-token doubling only. Do NOT assert any Food
Token count in any method: Parallel Lives' oracle text doubles creature
tokens only, but the pinned XMage `ParallelLives` reuses the unfiltered
`CreateTwiceThatManyTokensEffect` and doubles Food too (a known divergence
recorded with the coordinator; the simulator follows the oracle). Assert
only Halfling Token counts (and the other listed facts).

## Methods

Parallel Lives is set up with `addCard(Zone.BATTLEFIELD, <player>, "Parallel Lives")`
(or `Zone.HAND` for method 5). Assert with
`assertPermanentCount(<player>, "Halfling Token", n)`.

1. `parallelLivesDoublesHalflings`: A battlefield Parallel Lives, Forest,
   Plains, 1 Wastes; X=1. Assert A Halfling Token 2,
   `assertPowerToughness(playerA, "Halfling Token", 1, 1)`, and
   `assertPermanentCount(playerA, "Farmer Cotton", 1)`.
2. `parallelLivesDoublesXTwo`: as 1 with 2 Wastes and X=2. Assert Halfling
   Token 4.
3. `twoParallelLivesQuadruple`: A battlefield two Parallel Lives (`addCard(Zone.BATTLEFIELD,
   playerA, "Parallel Lives", 2)`), Forest, Plains, 1 Wastes; X=1. Right after
   `setChoice(playerA, "X=1")` queue EXACTLY ONE `setChoice(playerA, "Parallel Lives")`
   (the order of the two identical replacement effects; the pinned engine asks
   once: zero choices fails with "Missing CHOICE def", two leave one unused).
   Assert Halfling Token 4.
4. `opponentsParallelLivesDoesNotDouble`: B battlefield Parallel Lives; A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 1 and B
   Halfling Token 0.
5. `parallelLivesInHandDoesNothing`: A hand Parallel Lives (never cast); A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 1 and
   `assertHandCount(playerA, "Parallel Lives", 1)`.
