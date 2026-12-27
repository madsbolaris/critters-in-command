# Anointed Procession: {3}{W} enchantment. If an effect would create one or more tokens under your control, it creates twice that many of those tokens instead.

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedAnointedProcessionTest extends CardTestPlayerBase {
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

## Methods

Anointed Procession is set up with `addCard(Zone.BATTLEFIELD, <player>, "Anointed Procession")`
(or `Zone.HAND` for method 5). Assert token counts with
`assertPermanentCount(<player>, "Halfling Token", n)` and
`assertPermanentCount(<player>, "Food Token", n)`.

1. `processionDoublesHalflingsAndFood`: A battlefield Anointed Procession,
   Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 2, Food Token 2,
   `assertPermanentCount(playerA, "Farmer Cotton", 1)`.
2. `processionDoublesXTwo`: as 1 with 2 Wastes and X=2. Assert Halfling Token
   4 and Food Token 4.
3. `twoProcessionsQuadruple`: A battlefield two Anointed Processions (two
   `addCard` calls or count 2), Forest, Plains, 1 Wastes; X=1. Assert Halfling
   Token 4 and Food Token 4.
4. `opponentsProcessionDoesNotDouble`: B battlefield Anointed Procession; A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 1, Food
   Token 1; B Halfling Token 0 and Food Token 0.
5. `processionInHandDoesNothing`: A hand Anointed Procession (never cast); A
   battlefield Forest, Plains, 1 Wastes; X=1. Assert A Halfling Token 1, Food
   Token 1, and `assertHandCount(playerA, "Anointed Procession", 1)`.
