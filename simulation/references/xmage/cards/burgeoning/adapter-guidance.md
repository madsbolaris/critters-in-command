# Burgeoning: {G} enchantment. "Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBurgeoningTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup.

## Setup facts

Player A's turn is 1, B's turn is 2. Burgeoning starts on the battlefield in
every method (`addCard(Zone.BATTLEFIELD, ...)`). Play lands with
`playLand(turn, PhaseStep.PRECOMBAT_MAIN, player, "<land>")`, then
`waitStackResolved(turn, PhaseStep.PRECOMBAT_MAIN, player)` for the player who
played it.

Pinned source facts: `BurgeoningTriggeredAbility` listens for `LAND_PLAYED`
and triggers only if the played land's controller is an opponent of
Burgeoning's controller. On resolution `PutCardFromHandOntoBattlefieldEffect(
StaticFilters.FILTER_CARD_LAND_A)` first asks Burgeoning's controller
`chooseUse` ("Put a land card from your hand onto the battlefield?"), then, if
yes, has them `choose` one land card from their hand with a
`TargetCardInHand`; the land enters untapped. In the pinned `TestPlayer`, both
answers come from that player's choices queue, in order: `setChoice(playerA,
true)` then `setChoice(playerA, "<land name>")` (verify against `TestPlayer`
`chooseUse` and `makeChoose`); decline with `setChoice(playerA, false)`. In
strict mode an unexpected trigger or prompt fails the test, so methods without
a trigger must set no choices. Card facts: "Forest", "Plains", "Mountain",
"Island" (basic lands), "Grizzly Bears" ({1}{G} creature).

## Methods

1. `opponentPlaysLandYouPutLand`: A battlefield: Burgeoning. A hand: Forest.
   B hand: Mountain. `playLand(2, PhaseStep.PRECOMBAT_MAIN, playerB,
   "Mountain")`, `setChoice(playerA, true)`, `setChoice(playerA, "Forest")`,
   wait for playerB. `setStopAt(2, PhaseStep.END_TURN)`. Assert Forest on A's
   battlefield (count 1) and untapped (`assertTapped("Forest", false)`), A's
   hand count 0, Mountain on B's battlefield.
2. `mayDecline`: A battlefield: Burgeoning. A hand: Forest. B hand: Mountain.
   B plays Mountain on turn 2; `setChoice(playerA, false)`. `setStopAt(2,
   PhaseStep.END_TURN)`. Assert A has 0 Forest on the battlefield and Forest
   in A's hand (count 1).
3. `ownLandPlayDoesNotTrigger`: A battlefield: Burgeoning. A hand: Forest,
   Plains. `playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest")`, wait
   for playerA; no choices. `setStopAt(1, PhaseStep.END_TURN)`. Assert Forest
   on A's battlefield, Plains still in A's hand (count 1), A has 0 Plains on
   the battlefield.
4. `choosesOneLandCard`: A battlefield: Burgeoning. A hand: Grizzly Bears,
   Forest, Plains. B hand: Mountain. B plays Mountain on turn 2;
   `setChoice(playerA, true)`, `setChoice(playerA, "Plains")`. `setStopAt(2,
   PhaseStep.END_TURN)`. Assert Plains on A's battlefield, untapped; Forest and
   Grizzly Bears still in A's hand (A hand count 2); A has 0 Forest and 0
   Grizzly Bears on the battlefield.
5. `putLandIsNotPlayed`: A battlefield: Burgeoning. B battlefield: Burgeoning.
   A hand: Forest. B hand: Mountain, Island. B plays Mountain on turn 2: A's
   Burgeoning triggers; `setChoice(playerA, true)`, `setChoice(playerA,
   "Forest")`. A's Forest is put onto the battlefield, not played, so B's
   Burgeoning does not trigger (set no choice for playerB). `setStopAt(2,
   PhaseStep.END_TURN)`. Assert Forest on A's battlefield, Mountain on B's
   battlefield, Island still in B's hand (count 1), B has 0 Island on the
   battlefield.
6. `opponentsBurgeoningOnYourLandPlay`: B battlefield: Burgeoning. A hand:
   Forest. B hand: Island. `playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "Forest")`; B's Burgeoning triggers: `setChoice(playerB, true)`,
   `setChoice(playerB, "Island")`; wait for playerA. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Island on B's battlefield (B controls it), B
   hand count 0, Forest on A's battlefield.
