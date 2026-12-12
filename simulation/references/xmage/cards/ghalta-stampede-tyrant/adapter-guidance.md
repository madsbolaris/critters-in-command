# Ghalta, Stampede Tyrant: {5}{G}{G}{G} legendary creature — Elder Dinosaur 12/12. Trample. When Ghalta enters the battlefield, put any number of creature cards from your hand onto the battlefield.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedGhaltaStampedeTyrantTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, or the
stack directly after setup.

## Casting Ghalta and the choice

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Give A 8
Forests on the battlefield and Ghalta in hand; cast it turn 1 precombat
main: `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ghalta, Stampede Tyrant")`.
The ETB trigger then asks A to choose any number (including zero) of
creature cards in A's hand. Queue the selection with `addTarget` using
`^` between card names for several cards, e.g.
`addTarget(playerA, "Grizzly Bears^Hill Giant")`, before `execute()`.
Choosing zero: queue an empty/no selection for that choice (the trigger
is not optional, but its target range starts at 0). Put creatures enter
untapped under A's control; they were not cast. Assert with
`assertPermanentCount(player, "Name", n)`, `assertHandCount(player, "Name", n)`
(or total hand count), `assertTapped`/`assertUntapped` equivalents, and
life 20/20. Stop end of turn 1 unless stated.

## Methods

1. `entersPutsSeveralCreaturesFromHand`: A battlefield 8 Forests; A hand
   Ghalta, Grizzly Bears, Hill Giant, Forest, Lightning Bolt. Cast Ghalta,
   choose both creatures. Assert Ghalta, Grizzly Bears, Hill Giant each
   1 on A's battlefield and untapped; Forest and Lightning Bolt still in
   A's hand (hand count 2). Stop end of turn 1.
2. `mayPutZeroCreatures`: as (1) but A hand Ghalta, Grizzly Bears, Hill
   Giant; choose zero. Assert Ghalta on battlefield, both creatures still
   in hand, no Grizzly Bears/Hill Giant permanent. Stop end of turn 1.
3. `mayPutSubsetOfCreatures`: A hand Ghalta, Grizzly Bears, Hill Giant;
   choose only Grizzly Bears. Assert Bears on battlefield untapped, Hill
   Giant still in hand. Stop end of turn 1.
4. `noCreatureCardsInHandPutsNothing`: A hand Ghalta, Forest, Lightning
   Bolt. Cast Ghalta; no eligible cards, nothing is put (queue no target
   if none is offered). Assert Ghalta on battlefield, hand count 2. Stop
   end of turn 1.
5. `sourceLeavingBeforeResolutionStillPuts`: A battlefield 8 Forests and
   3 Swamps; A hand Ghalta, Grizzly Bears, Murder. Cast Ghalta turn 1
   precombat main; with its ETB trigger on the stack, cast Murder
   targeting Ghalta in response
   (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Murder", "Ghalta, Stampede Tyrant")`),
   then choose Grizzly Bears for the trigger. Murder resolves first and
   destroys Ghalta, but the trigger still resolves: assert Ghalta in A's
   graveyard (`assertGraveyardCount(playerA, "Ghalta, Stampede Tyrant", 1)`),
   Grizzly Bears on A's battlefield untapped. Stop end of turn 1.
6. `opponentsHandUnaffected`: A hand Ghalta, Hill Giant; B hand Grizzly
   Bears. Cast Ghalta, choose Hill Giant. Assert Hill Giant on A's
   battlefield, Grizzly Bears still in B's hand and not on any
   battlefield. Stop end of turn 1.
7. `hasTrampleAndEntersUntapped`: A hand only Ghalta (8 Forests in play).
   Cast it, choose zero/nothing. Assert Ghalta untapped on A's
   battlefield and that it has trample (e.g.
   `assertAbility(playerA, "Ghalta, Stampede Tyrant", TrampleAbility.class)`
   with import `mage.abilities.keyword.TrampleAbility`, or the harness's
   equivalent). Stop end of turn 1.
8. `noTriggerWhileAlreadyOnBattlefield`: Ghalta starts on A's battlefield
   (setup), A hand Grizzly Bears, A battlefield also 8 Forests. No casts.
   Through turn 1 upkeep/main and turn 3 upkeep/main nothing is put:
   assert Grizzly Bears still in A's hand, no Bears permanent, at end of
   turn 3. Queue no choices.
