# Commune with Dinosaurs: {G} sorcery. Look at the top five cards of your library. You may reveal a Dinosaur or land card from among them and put it into your hand. Put the rest on the bottom of your library in any order.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCommuneWithDinosaursTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `removeAllCardsFromLibrary(playerA)`
during setup (then adds A's library cards as stated), `setStopAt(1,
PhaseStep.END_TURN)` and `execute()`. Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1 (no draw). A has Commune with Dinosaurs in hand and
exactly 1 Forest on the battlefield; cast it on turn 1 precombat main with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Commune with Dinosaurs")` and
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`.

The pinned test setup puts each `addCard(Zone.LIBRARY, playerA, ...)` on top of
the library in call order, so **the last card added is the top card**. This
guidance lists every library top card first; add them in the reverse order.
Libraries contain only the cards listed.

Card facts: "Raptor Hatchling" ({1}{R} Dinosaur creature), "Colossal Dreadmaw"
({4}{G}{G} Dinosaur creature), "Grizzly Bears" (non-Dinosaur creature), "Giant
Spider" and "Llanowar Elves" (non-Dinosaur creatures), "Sol Ring" (artifact),
"Lightning Bolt" (instant), "Mountain" and "Plains" (lands).

Choices XMage asks, in order: the optional "Put ... into your hand?" (answer
with `setChoice(playerA, true)` or `setChoice(playerA, false)`; it is only
asked when a looked-at card is a Dinosaur or land), the pick with
`addTarget(playerA, "<card name>")` (a target choice), then the order of the
rest on the bottom ("last one chosen will be bottommost"). **The bottom order
is a card *choice*, not a target: answer each pick with
`setChoice(playerA, "<card name>")`, never `addTarget`** (the pinned
`TestPlayer.choose` consumes the choices queue; using `addTarget` fails with
"Missing CHOICE def"). The last remaining card is not asked and goes lowest.
Queue the yes/no `setChoice` first, then the `addTarget` pick, then the bottom
order `setChoice` calls, all before `execute()`. Order and counts may be
asserted read-only after `execute()` through `playerA.getLibrary().getCards(currentGame)`
(index 0 is the top) and `assertLibraryCount` / `assertHandCount`. Check the
actual API against the pinned checkout.

## Methods

1. `revealsDinosaurFromTopFiveIntoHand`: library top first: Grizzly Bears,
   Raptor Hatchling, Sol Ring, Lightning Bolt, Giant Spider, then Colossal
   Dreadmaw. Choose true, pick Raptor Hatchling, bottom order Grizzly Bears,
   Sol Ring, Lightning Bolt, Giant Spider. Assert Raptor Hatchling in A's hand
   (hand count 1), 5 cards in A's library, Colossal Dreadmaw the top card,
   Giant Spider the bottom card.
2. `revealsLandFromTopFiveIntoHand`: library top first: Grizzly Bears, Sol Ring,
   Lightning Bolt, Giant Spider, Mountain (fifth), then Colossal Dreadmaw.
   Choose true, pick Mountain, bottom order Grizzly Bears, Sol Ring, Lightning
   Bolt, Giant Spider. Assert Mountain in A's hand, 5 cards in the library,
   Colossal Dreadmaw on top.
3. `declinesRevealAndPutsAllFiveOnBottom`: library top first: Grizzly Bears,
   Raptor Hatchling, Sol Ring, Lightning Bolt, Plains, then Colossal Dreadmaw.
   Choose false, bottom order Grizzly Bears, Raptor Hatchling, Sol Ring,
   Lightning Bolt, Plains. Assert A's hand has no Raptor Hatchling or Plains
   (hand count 0), the library has 6 cards, Colossal Dreadmaw on top, Plains
   the bottom card.
4. `sixthCardIsNotLookedAt`: library top first: Grizzly Bears, Sol Ring,
   Lightning Bolt, Giant Spider, Llanowar Elves, then Colossal Dreadmaw and
   Mountain (sixth and seventh). No matching card is among the top five so no
   reveal choice is asked; queue only the bottom order Grizzly Bears, Sol
   Ring, Lightning Bolt, Giant Spider, Llanowar Elves. Assert hand count 0,
   Colossal Dreadmaw on top of the library, 7 cards in the library, Llanowar
   Elves the bottom card.
5. `fewerThanFiveCardsLooksAtAll`: library top first: Grizzly Bears, Mountain,
   Sol Ring. Choose true, pick Mountain, bottom order Grizzly Bears (then Sol
   Ring is last). Assert Mountain in A's hand, 2 cards in the library, Sol Ring
   the bottom card and Grizzly Bears on top.
6. `bottomOrderIsChosen`: library top first: Grizzly Bears, Sol Ring, Lightning
   Bolt, Giant Spider, Llanowar Elves, then Colossal Dreadmaw. No matching
   card is among the top five. Queue the bottom order Llanowar Elves, Giant
   Spider, Lightning Bolt, Sol Ring (Grizzly Bears last). Assert the library
   top-to-bottom is Colossal Dreadmaw, Llanowar Elves, Giant Spider, Lightning
   Bolt, Sol Ring, Grizzly Bears.
