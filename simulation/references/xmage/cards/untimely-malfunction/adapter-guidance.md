# Untimely Malfunction: {1}{R} instant. "Choose one — • Destroy target artifact. • Change the target of target spell or ability with a single target. • One or two target creatures can't block this turn."

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedUntimelyMalfunctionTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1, player B's turn is 2, A's next turn is 3. A always has "Untimely Malfunction" in hand and two "Mountain" on the battlefield. Choose the mode BEFORE the cast with `setModeChoice(playerA, "1")` (destroy artifact), `"2"` (change the target), or `"3"` (can't block). Creatures added with `addCard(Zone.BATTLEFIELD, ...)` can attack and block on turn 1.

Change-the-target: B has three "Swamp" and "Murder" ({1}{B}{B} instant, destroy target creature) in hand. B casts it first: `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears")`; A responds `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Murder", "Murder")` (target, then spell-on-stack) and gives the new target with `addTarget(playerA, "<creature>")` — the change is forced, so there is no yes/no prompt. If the original target is the only legal target, XMage still asks for a target: answer `addTarget(playerA, "Grizzly Bears")` (it stays).

Can't block: cast mode 3 in precombat main with targets joined by `^` (`"Grizzly Bears^Silvercoat Lion"`), then `attack(1, playerA, "Craw Wurm")` (A's 6/4) and `block(1, playerB, "<blocker>", "Craw Wurm")`. A block by a creature that can't block is ignored by XMage (no error), so check damage: `assertLife(playerB, ...)` and whether the blocker died.

## Methods

1. `destroyModeDestroysArtifact`: B's battlefield "Sol Ring". Mode 1 targeting Sol Ring. `setStopAt(1, PhaseStep.END_TURN)`. Assert Sol Ring in B's graveyard 1, Untimely Malfunction in A's graveyard 1.
2. `destroyModeDestroysArtifactCreature`: B's battlefield "Ornithopter". Mode 1 targeting Ornithopter. Assert Ornithopter in B's graveyard 1.
3. `destroyModeIndestructibleSurvives`: B's battlefield "Darksteel Relic". Mode 1 targeting it. Assert Darksteel Relic on B's battlefield 1.
4. `changeModeRedirectsRemoval`: A's battlefield "Grizzly Bears"; B's battlefield "Silvercoat Lion"; Murder as above at Grizzly Bears; mode 2 targeting Murder; `addTarget(playerA, "Silvercoat Lion")`. `setStopAt(1, PhaseStep.END_TURN)`. Assert Silvercoat Lion in B's graveyard 1, Grizzly Bears on A's battlefield 1, Murder in B's graveyard 1.
5. `changeModeKeepsOnlyLegalTarget`: A's battlefield "Grizzly Bears" is the only creature on the battlefield. Murder at Grizzly Bears; mode 2 targeting Murder; `addTarget(playerA, "Grizzly Bears")`. Assert Grizzly Bears in A's graveyard 1, Untimely Malfunction and Murder in graveyards.
6. `cantBlockModeStopsTwoBlockers`: A's battlefield "Craw Wurm"; B's battlefield "Grizzly Bears" and "Silvercoat Lion". Mode 3 targeting "Grizzly Bears^Silvercoat Lion"; attack with Craw Wurm; `block(1, playerB, "Grizzly Bears", "Craw Wurm")` and `block(1, playerB, "Silvercoat Lion", "Craw Wurm")`. `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. Assert B's life 14, Grizzly Bears and Silvercoat Lion on B's battlefield (each 1), Craw Wurm on A's battlefield 1.
7. `cantBlockModeOtherCreatureStillBlocks`: same board. Mode 3 targeting only "Grizzly Bears"; attack with Craw Wurm; `block(1, playerB, "Silvercoat Lion", "Craw Wurm")`. `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. Assert B's life 20, Silvercoat Lion in B's graveyard 1, Grizzly Bears on B's battlefield 1.
8. `cantBlockEndsAtEndOfTurn`: A's battlefield "Craw Wurm"; B's battlefield "Grizzly Bears". Mode 3 targeting Grizzly Bears on turn 1 with no attack on turn 1; on turn 3 `attack(3, playerA, "Craw Wurm")` and `block(3, playerB, "Grizzly Bears", "Craw Wurm")`. `setStopAt(3, PhaseStep.POSTCOMBAT_MAIN)`. Assert B's life 20, Grizzly Bears in B's graveyard 1.
