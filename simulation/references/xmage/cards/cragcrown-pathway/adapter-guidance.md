# Cragcrown Pathway // Timbercrown Pathway: modal double-faced land. Front "Cragcrown Pathway" (Land, {T}: Add {R}); back "Timbercrown Pathway" (Land, {T}: Add {G}).

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCragcrownPathwayTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, then
`addCard(Zone.LIBRARY, playerA, "Swamp", 5)` (so later turns can draw; Swamp
makes neither {R} nor {G}), a `setStopAt(...)`, and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup. No `runCode` beyond what is listed here.

## Face choice (read first)

In the pinned XMage a modal double-faced card in hand has one play ability per
face. The face is chosen by the name passed to `playLand`:
`playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cragcrown Pathway")` plays the
front; `playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Timbercrown Pathway")`
plays the back. Both names are added to hand with `addCard(Zone.HAND, playerA,
"Cragcrown Pathway")` (the card's name; never add "Timbercrown Pathway" as a
card). On the battlefield only the chosen face's name exists, so assert with
`assertPermanentCount(playerA, "Cragcrown Pathway", n)` /
`assertPermanentCount(playerA, "Timbercrown Pathway", n)`; in hand it is always
`assertHandCount(playerA, "Cragcrown Pathway", n)`.

Playability strings (`checkPlayableAbility`, prefix match): `"Play Cragcrown
Pathway"`, `"Play Timbercrown Pathway"`, `"Cast Lightning Bolt"`, `"Cast
Llanowar Elves"`. Mana abilities are never listed as playable, so prove the
color by whether a one-mana spell is castable and by casting it.

Setup facts: player A's turns are 1 and 3, B's is 2; life starts at 20.
"Lightning Bolt" {R} instant, 3 damage to any target (cast as
`castSpell(t, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB)`).
"Llanowar Elves" {G} 1/1 creature. "Boomerang" {U}{U} instant, return target
permanent to its owner's hand. "Island" pays {U}.

## Methods

1. `bothFacesArePlayableFromHand`: A's hand is exactly one "Cragcrown Pathway";
   nothing on A's battlefield. `checkPlayableAbility` true for both "Play
   Cragcrown Pathway" and "Play Timbercrown Pathway" at turn 1 precombat main;
   stop at `setStopAt(1, PhaseStep.PRECOMBAT_MAIN)`, then
   `assertEquals(2, playerA.getPlayable(currentGame, true).size())`.
2. `frontFaceEntersUntappedAndTapsForRed`: hand Cragcrown Pathway, Lightning
   Bolt, Llanowar Elves. Play "Cragcrown Pathway"; after it
   (`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`) check "Cast Lightning
   Bolt" true and "Cast Llanowar Elves" false, then cast Lightning Bolt at
   playerB in precombat main (one `execute()` per method). Stop at
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Cragcrown Pathway permanent 1,
   Timbercrown Pathway permanent 0, B's life 17, Llanowar Elves still in hand
   (1), Lightning Bolt in graveyard (1), and `assertTapped("Cragcrown Pathway",
   true)` (it paid for the Bolt, proving it entered untapped).
3. `backFaceEntersUntappedAndTapsForGreen`: same hand. Play "Timbercrown
   Pathway"; check "Cast Llanowar Elves" true and "Cast Lightning Bolt" false;
   cast Llanowar Elves. Stop at turn 1 END_TURN. Assert Timbercrown Pathway
   permanent 1, Cragcrown Pathway permanent 0, Llanowar Elves permanent 1,
   Lightning Bolt in hand 1, B's life 20, `assertTapped("Timbercrown Pathway",
   true)`.
4. `eitherFaceUsesTheSingleLandDrop`: hand two Cragcrown Pathway
   (`addCard(Zone.HAND, playerA, "Cragcrown Pathway", 2)`). Play "Timbercrown
   Pathway"; then (after `waitStackResolved`) check "Play Cragcrown Pathway"
   false and "Play Timbercrown Pathway" false. Stop at turn 1 END_TURN. Assert
   Timbercrown Pathway permanent 1, Cragcrown Pathway permanent 0, Cragcrown
   Pathway in hand 1.
5. `neitherFaceIsPlayableDuringCombat`: hand one Cragcrown Pathway. Check
   "Play Cragcrown Pathway" false and "Play Timbercrown Pathway" false at
   `(1, PhaseStep.BEGIN_COMBAT)` and at `(1, PhaseStep.DECLARE_ATTACKERS)`, and
   for playerA at `(2, PhaseStep.PRECOMBAT_MAIN)` (B's turn); check both true at
   `(1, PhaseStep.POSTCOMBAT_MAIN)` but do not play. Stop at
   `setStopAt(2, PhaseStep.END_TURN)`. Assert Cragcrown Pathway in hand 1 and
   no Pathway permanent.
6. `bouncedBackFaceCanReturnAsFrontFace`: A's battlefield 2 "Island"; hand
   Cragcrown Pathway, Boomerang, Lightning Bolt. Turn 1: play "Timbercrown
   Pathway", then `castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA,
   "Boomerang", "Timbercrown Pathway")`. Turn 3: check "Play Cragcrown Pathway"
   true and "Play Timbercrown Pathway" true at precombat main, play "Cragcrown
   Pathway", cast Lightning Bolt at playerB (Islands cannot pay {R}). Stop at
   `setStopAt(3, PhaseStep.END_TURN)`. Assert Cragcrown Pathway permanent 1,
   Timbercrown Pathway permanent 0, Boomerang in graveyard 1, B's life 17.
7. `twoCopiesChooseDifferentFaces`: hand 2 Cragcrown Pathway, Lightning Bolt,
   Llanowar Elves. Turn 1 play "Cragcrown Pathway". Turn 3 play "Timbercrown
   Pathway", then cast Lightning Bolt at playerB and Llanowar Elves (both in
   turn 3 precombat main, the Bolt first with `waitStackResolved` after it).
   Stop at turn 3 END_TURN. Assert Cragcrown Pathway permanent 1, Timbercrown
   Pathway permanent 1, Llanowar Elves permanent 1, B's life 17.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
and static `org.junit.Assert.assertEquals` (method 1 only).
