# Branchloft Pathway // Boulderloft Pathway: modal double-faced land. Front "Branchloft Pathway" (Land, {T}: Add {G}); back "Boulderloft Pathway" (Land, {T}: Add {W}).

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBranchloftPathwayTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, then
`addCard(Zone.LIBRARY, playerA, "Swamp", 5)` (so later turns can draw; Swamp
makes neither {G} nor {W}), a `setStopAt(...)`, and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup. No `runCode` beyond what is listed here.

## Face choice (read first)

In the pinned XMage a modal double-faced card in hand has one play ability per
face. The face is chosen by the name passed to `playLand`:
`playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Branchloft Pathway")` plays the
front; `playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boulderloft Pathway")`
plays the back. Both names are added to hand with `addCard(Zone.HAND, playerA,
"Branchloft Pathway")` (the card's name; never add "Boulderloft Pathway" as a
card). On the battlefield only the chosen face's name exists, so assert with
`assertPermanentCount(playerA, "Branchloft Pathway", n)` /
`assertPermanentCount(playerA, "Boulderloft Pathway", n)`; in hand it is always
`assertHandCount(playerA, "Branchloft Pathway", n)`.

Playability strings (`checkPlayableAbility`, prefix match): `"Play Branchloft
Pathway"`, `"Play Boulderloft Pathway"`, `"Cast Llanowar Elves"`, `"Cast
Savannah Lions"`. Mana abilities are never listed as playable, so prove the
color by whether a one-mana spell is castable and by casting it.

Setup facts: player A's turns are 1 and 3, B's is 2; life starts at 20.
"Llanowar Elves" {G} 1/1 creature (cast as
`castSpell(t, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves")`).
"Savannah Lions" {W} 2/1 creature. "Boomerang" {U}{U} instant, return target
permanent to its owner's hand. "Island" pays {U}.

## Methods

1. `bothFacesArePlayableFromHand`: A's hand is exactly one "Branchloft Pathway";
   nothing on A's battlefield. `checkPlayableAbility` true for both "Play
   Branchloft Pathway" and "Play Boulderloft Pathway" at turn 1 precombat main;
   stop at `setStopAt(1, PhaseStep.PRECOMBAT_MAIN)`, then
   `assertEquals(2, playerA.getPlayable(currentGame, true).size())`.
2. `frontFaceEntersUntappedAndTapsForGreen`: hand Branchloft Pathway, Llanowar
   Elves, Savannah Lions. Play "Branchloft Pathway"; after it
   (`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`) check "Cast Llanowar
   Elves" true and "Cast Savannah Lions" false, then cast Llanowar Elves in
   precombat main (one `execute()` per method). Stop at
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Branchloft Pathway permanent 1,
   Boulderloft Pathway permanent 0, Llanowar Elves permanent 1, Savannah Lions
   still in hand (1), and `assertTapped("Branchloft Pathway", true)` (it paid
   for the Elves, proving it entered untapped).
3. `backFaceEntersUntappedAndTapsForWhite`: same hand. Play "Boulderloft
   Pathway"; check "Cast Savannah Lions" true and "Cast Llanowar Elves" false;
   cast Savannah Lions. Stop at turn 1 END_TURN. Assert Boulderloft Pathway
   permanent 1, Branchloft Pathway permanent 0, Savannah Lions permanent 1,
   Llanowar Elves in hand 1, `assertTapped("Boulderloft Pathway", true)`.
4. `eitherFaceUsesTheSingleLandDrop`: hand two Branchloft Pathway
   (`addCard(Zone.HAND, playerA, "Branchloft Pathway", 2)`). Play "Boulderloft
   Pathway"; then (after `waitStackResolved`) check "Play Branchloft Pathway"
   false and "Play Boulderloft Pathway" false. Stop at turn 1 END_TURN. Assert
   Boulderloft Pathway permanent 1, Branchloft Pathway permanent 0, Branchloft
   Pathway in hand 1.
5. `neitherFaceIsPlayableDuringCombat`: hand one Branchloft Pathway. Check
   "Play Branchloft Pathway" false and "Play Boulderloft Pathway" false at
   `(1, PhaseStep.BEGIN_COMBAT)` and at `(1, PhaseStep.DECLARE_ATTACKERS)`, and
   for playerA at `(2, PhaseStep.PRECOMBAT_MAIN)` (B's turn); check both true at
   `(1, PhaseStep.POSTCOMBAT_MAIN)` but do not play. Stop at
   `setStopAt(2, PhaseStep.END_TURN)`. Assert Branchloft Pathway in hand 1 and
   no Pathway permanent.
6. `bouncedBackFaceCanReturnAsFrontFace`: A's battlefield 2 "Island"; hand
   Branchloft Pathway, Boomerang, Llanowar Elves. Turn 1: play "Boulderloft
   Pathway", then `castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA,
   "Boomerang", "Boulderloft Pathway")`. Turn 3: check "Play Branchloft
   Pathway" true and "Play Boulderloft Pathway" true at precombat main, play
   "Branchloft Pathway", cast Llanowar Elves (Islands cannot pay {G}). Stop at
   `setStopAt(3, PhaseStep.END_TURN)`. Assert Branchloft Pathway permanent 1,
   Boulderloft Pathway permanent 0, Boomerang in graveyard 1, Llanowar Elves
   permanent 1.
7. `twoCopiesChooseDifferentFaces`: hand 2 Branchloft Pathway, Llanowar Elves,
   Savannah Lions. Turn 1 play "Branchloft Pathway". Turn 3 play "Boulderloft
   Pathway", then cast Llanowar Elves and Savannah Lions (both in turn 3
   precombat main, the Elves first with `waitStackResolved` after it). Stop at
   turn 3 END_TURN. Assert Branchloft Pathway permanent 1, Boulderloft Pathway
   permanent 1, Llanowar Elves permanent 1, Savannah Lions permanent 1.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
and static `org.junit.Assert.assertEquals` (method 1 only).
