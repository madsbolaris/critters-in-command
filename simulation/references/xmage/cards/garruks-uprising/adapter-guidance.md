# Garruk's Uprising: {2}{G} enchantment. When it enters, if you control a creature with power 4 or greater, draw a card. Creatures you control have trample. Whenever a creature with power 4 or greater you control enters, draw a card.

Use this exact header, JUnit 4, and all 9 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedGarruksUprisingTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, or the
stack directly after setup. There are no choices to queue in any method
(draws and triggers are mandatory); queue none.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... A does not
draw on turn 1; B draws on turn 2. "Rumbling Baloth" is a {2}{G}{G} 4/4
(no abilities). "Hill Giant" is 3/3, "Grizzly Bears" is 2/2, "Murder" is
{1}{B}{B} destroy target creature. Garruk's Uprising costs {2}{G}.
Drawn cards come from the default library; assert only hand counts and
named cards known to be in hand, never the identity of a drawn card.
Assert life 20/20 in every method.

## Methods

1. `ferociousEtbDraws`: A battlefield Rumbling Baloth and 3 Forests; A
   hand Garruk's Uprising and Grizzly Bears. Cast Garruk's Uprising turn 1
   precombat main. Ferocious is true (Baloth), so A draws. Assert Garruk's
   Uprising permanent count 1 for A, Grizzly Bears still in A's hand,
   A hand count 2. Stop end of turn 1.
2. `noFerociousNoDraw`: A battlefield Hill Giant and 3 Forests; A hand
   Garruk's Uprising and Grizzly Bears. Cast Garruk's Uprising turn 1
   precombat main. Power 3 is not ferocious: no draw. Assert Garruk's
   Uprising permanent 1, A hand count 1 (only Grizzly Bears). Stop end
   of turn 1.
3. `ferociousLostBeforeResolutionNoDraw`: A battlefield Rumbling Baloth,
   3 Forests, 2 Swamps; A hand Garruk's Uprising, Murder, Grizzly Bears.
   Cast Garruk's Uprising turn 1 precombat main; with its ETB trigger on
   the stack, cast Murder targeting Rumbling Baloth in response (same
   phase, queued after the Garruk cast). Murder resolves first; the
   intervening-if is now false, so no draw. Assert Rumbling Baloth in
   A's graveyard, Garruk's Uprising permanent 1, A hand count 1 (only
   Grizzly Bears). Stop end of turn 1.
4. `bigCreatureEntersDraws`: A battlefield Garruk's Uprising and 4
   Forests; A hand Rumbling Baloth and Grizzly Bears. Cast Rumbling
   Baloth turn 1 precombat main. Its entering triggers Garruk: A draws.
   Assert Rumbling Baloth permanent 1, A hand count 2 (Grizzly Bears plus
   the drawn card). Stop end of turn 1.
5. `smallCreatureEntersNoDraw`: A battlefield Garruk's Uprising and 3
   Forests; A hand Hill Giant and Grizzly Bears. Cast Hill Giant turn 1
   precombat main. Power 3 does not trigger: no draw. Assert Hill Giant
   permanent 1, A hand count 1. Stop end of turn 1.
6. `opponentsBigCreatureNoDraw`: A battlefield Garruk's Uprising; A hand
   Grizzly Bears. B battlefield 4 Forests; B hand Rumbling Baloth and
   Hill Giant. B casts Rumbling Baloth turn 2 precombat main. No draw
   for A. Assert Rumbling Baloth permanent 1 for B, A hand count 1,
   B hand count 2 (Hill Giant plus B's turn-2 draw). Stop end of turn 2.
7. `twoBigCreaturesDrawTwo`: A battlefield Garruk's Uprising and 8
   Forests; A hand two Rumbling Baloths and Grizzly Bears. Cast both
   Baloths turn 1 precombat main (queue both casts in that phase). Each
   entering triggers Garruk: A draws two cards total. Assert Rumbling
   Baloth permanent count 2, A hand count 3 (Grizzly Bears plus two
   drawn). Stop end of turn 1.
8. `creaturesYouControlHaveTrample`: A battlefield Garruk's Uprising and
   Grizzly Bears; B battlefield Hill Giant. No casts. Assert Grizzly
   Bears has trample (e.g. `assertAbility(playerA, "Grizzly Bears",
   TrampleAbility.class)` with import
   `mage.abilities.keyword.TrampleAbility`, or the harness equivalent),
   Hill Giant does not have trample (negative assertion equivalent), and
   Garruk's Uprising does not have trample. Stop end of turn 1.
9. `trampleEndsWhenGarrukLeaves`: A battlefield Garruk's Uprising,
   Grizzly Bears, and 2 Swamps; A hand Murder. Cast Murder turn 1
   precombat main targeting Garruk's Uprising. Assert Garruk's Uprising
   in A's graveyard and Grizzly Bears no longer has trample. Stop end
   of turn 1.
