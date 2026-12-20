# Etali, Primal Conqueror: {5}{R}{R} Legendary Creature — Elder Dinosaur 7/7 (transforming double-faced). "Trample. When Etali, Primal Conqueror enters the battlefield, each player exiles cards from the top of their library until they exile a nonland card. You may cast any number of spells from among the nonland cards exiled this way without paying their mana costs. {9}{G/P}: Transform Etali. Activate only as a sorcery." Back face: Etali, Primal Sickness, Legendary Creature — Phyrexian Elder Dinosaur 11/11 (red and green). "Trample. Indestructible. Whenever Etali, Primal Sickness deals combat damage to a player, they get that many poison counters."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedEtaliPrimalConquerorTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, a `setStopAt(...)`, and `execute()`.
Never move, tap, untap, or edit permanents, mana, life, counters, the
library, or the stack directly after setup. No `runCode`. Every choice is an
explicit `setChoice`; never rely on AI defaults. Everything happens on turn 1
(player A's; no draw), so A never draws.

## Setup facts (read first)

`addCard(Zone.LIBRARY, ...)` puts each card on TOP of the library: the LAST
library card added is the top card. Methods that set up player B's library
call `removeAllCardsFromLibrary(playerB)` first.

Cards: "Mountain" (land, {R}); "Forest" (land); "Grizzly Bears" {1}{G} 2/2;
"Hill Giant" {3}{R} 3/3.

Cast Etali with exactly 7 "Mountain" on A's battlefield:
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Etali, Primal Conqueror")`.

How XMage asks the free casts (`CardUtil.castMultipleWithAttributeForFree`,
the test player takes the human path): while castable exiled cards remain, if
two or more are castable it first asks which card (a card choice:
`setChoice(playerA, "<card name>")`); with exactly one it picks it without
asking. Then it asks one yes/no "Cast spell without paying its mana cost
(...)?" (`setChoice(playerA, true)` casts it). If that is answered no while a
castable card remains, it asks "You can cast N more spells for free. Continue
casting?" (`setChoice(playerA, false)` stops). Choices are consumed in the
order queued.

Transform: `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"{9}{G/P}: Transform")`. XMage first asks "Pay 2 life instead of {G}?":
answer `setChoice(playerA, true)` (A has no green source). Use exactly 9
"Mountain" for the {9}. Playability: `checkPlayableAbility("<name>", 1,
PhaseStep.<step>, playerA, "{9}{G/P}: Transform", <bool>)`.

## Methods

1. `etaliExilesUntilNonlandAndCastsBothFree`: A battlefield 7 Mountain; hand
   Etali. A library (add in this order): 1 "Grizzly Bears", then 2 "Mountain"
   (Mountains on top). B library (after removing B's library): 1 "Hill
   Giant", then 1 "Forest" (Forest on top). Cast Etali; queue
   `setChoice(playerA, "Grizzly Bears")`, `setChoice(playerA, true)`,
   `setChoice(playerA, true)` (the Hill Giant is then the only castable card).
   Stop at `(1, PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA,
   "Etali, Primal Conqueror", 1)`, `assertPermanentCount(playerA, "Grizzly
   Bears", 1)`, `assertPermanentCount(playerA, "Hill Giant", 1)`,
   `assertPermanentCount(playerB, "Hill Giant", 0)`, `assertExileCount(playerA,
   "Mountain", 2)`, `assertExileCount(playerB, "Forest", 1)`,
   `assertLibraryCount(playerA, 0)`, `assertLibraryCount(playerB, 0)`,
   `assertTappedCount("Mountain", true, 7)`.
2. `etaliCastsOpponentsCardUnderYourControl`: A battlefield 7 Mountain; hand
   Etali. A library 2 "Mountain". B library (after removing B's library) 1
   "Hill Giant". Cast Etali; queue `setChoice(playerA, true)`. Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA, "Hill Giant",
   1)`, `assertPermanentCount(playerB, "Hill Giant", 0)`,
   `assertExileCount(playerA, "Mountain", 2)`, `assertLibraryCount(playerA,
   0)`, `assertLibraryCount(playerB, 0)`.
3. `etaliDeclinedCardStaysExiled`: A battlefield 7 Mountain; hand Etali. A
   library 1 "Grizzly Bears". B library empty (remove B's library). Cast
   Etali; queue `setChoice(playerA, false)` (decline the cast) then
   `setChoice(playerA, false)` (do not continue casting). Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertExileCount(playerA, "Grizzly Bears",
   1)`, `assertPermanentCount(playerA, "Grizzly Bears", 0)`,
   `assertPermanentCount(playerA, "Etali, Primal Conqueror", 1)`.
4. `transformPayingLifeMakesPrimalSickness`: A battlefield 1 Etali, Primal
   Conqueror and 9 Mountain. Activate the transform; `setChoice(playerA,
   true)`. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Etali, Primal Sickness", 1)`,
   `assertPermanentCount(playerA, "Etali, Primal Conqueror", 0)`,
   `assertPowerToughness(playerA, "Etali, Primal Sickness", 11, 11)`,
   `assertAbility(playerA, "Etali, Primal Sickness",
   IndestructibleAbility.getInstance(), true)`, `assertAbility(playerA,
   "Etali, Primal Sickness", TrampleAbility.getInstance(), true)`,
   `assertLife(playerA, 18)`, `assertTappedCount("Mountain", true, 9)`.
5. `transformIsSorcerySpeedOnly`: A battlefield 1 Etali, Primal Conqueror and
   9 Mountain. `checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA,
   "{9}{G/P}: Transform", false)` and `checkPlayableAbility("main", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "{9}{G/P}: Transform", true)`. Never
   activate. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Etali, Primal Conqueror", 1)`,
   `assertLife(playerA, 20)`.
6. `primalSicknessCombatDamageGivesPoison`: A battlefield 1 Etali, Primal
   Conqueror and 9 Mountain. Activate the transform (precombat main);
   `setChoice(playerA, true)`; then `attack(1, playerA, "Etali, Primal
   Sickness")`. B has no creatures. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertLife(playerB, 9)` and `assertCounterCount(playerB,
   CounterType.POISON, 11)` (B loses the game to poison; that is expected).
7. `etaliIsASevenSevenTrampler`: A battlefield 1 Etali, Primal Conqueror. Do
   nothing. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertPowerToughness(playerA, "Etali, Primal Conqueror", 7, 7)` and
   `assertAbility(playerA, "Etali, Primal Conqueror",
   TrampleAbility.getInstance(), true)`.

Imports: `mage.abilities.keyword.IndestructibleAbility`,
`mage.abilities.keyword.TrampleAbility`, `mage.constants.PhaseStep`,
`mage.constants.Zone`, `mage.counters.CounterType`, `org.junit.Test`.
