# Vaultborn Tyrant: {5}{G}{G} creature — Dinosaur 6/6. "Trample. Whenever Vaultborn Tyrant or another creature with power 4 or greater you control enters, you gain 3 life and draw a card. When Vaultborn Tyrant dies, if it's not a token, create a token that's a copy of it, except it's an artifact in addition to its other types."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedVaultbornTyrantTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`
(method 4: `setStopAt(2, PhaseStep.END_TURN)`), and `execute()`. Do NOT clear
player B's library (B draws on turn 2). Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.
Player A's turn is 1 (no draw for A on turn 1); life totals start at 20.

## Setup facts

A Vaultborn Tyrant put on the battlefield with `addCard(Zone.BATTLEFIELD,
...)` does not trigger its own enters ability. Unless stated otherwise A's
library is exactly 2 "Forest" (`addCard(Zone.LIBRARY, playerA, "Forest",
2)`), so a draw is visible as hand and library counts. Every spell is cast
with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, ...)` (a second spell in
`PhaseStep.POSTCOMBAT_MAIN`) followed by `waitStackResolved` for that step
(it resolves the spell and the triggers it causes; at most one trigger is
on the stack at a time, so no trigger-order choice is needed).

Card facts: "Ravenous Baloth" {2}{G}{G} 4/4 (its sacrifice ability is never
used); "Hill Giant" {3}{R} 3/3; "Murder" {1}{B}{B} instant, destroy target
creature; "Unsummon" {U} instant, return target creature to its owner's hand.

## Methods

1. `enteringTriggersItself`: A battlefield: 7 Forest; A hand: Vaultborn
   Tyrant. Cast it and wait. Assert `assertPermanentCount(playerA,
   "Vaultborn Tyrant", 1)`, `assertLife(playerA, 23)`,
   `assertHandCount(playerA, 1)`, `assertLibraryCount(playerA, 1)`.
2. `anotherPowerFourCreatureTriggers`: A battlefield: Vaultborn Tyrant, 4
   Forest; A hand: Ravenous Baloth. Cast the Baloth and wait. Assert
   `assertLife(playerA, 23)`, `assertHandCount(playerA, 1)`,
   `assertLibraryCount(playerA, 1)`, `assertPermanentCount(playerA,
   "Ravenous Baloth", 1)`.
3. `powerThreeCreatureDoesNotTrigger`: A battlefield: Vaultborn Tyrant, 4
   Mountain; A hand: Hill Giant. Cast Hill Giant and wait. Assert
   `assertLife(playerA, 20)`, `assertHandCount(playerA, 0)`,
   `assertLibraryCount(playerA, 2)`.
4. `opponentsCreatureDoesNotTrigger`: A battlefield: Vaultborn Tyrant. B
   battlefield: 4 Forest; B hand: Ravenous Baloth. `castSpell(2,
   PhaseStep.PRECOMBAT_MAIN, playerB, "Ravenous Baloth")` and wait. Stop at
   turn 2 END_TURN. Assert `assertPermanentCount(playerB, "Ravenous Baloth",
   1)`, `assertLife(playerA, 20)`, `assertLife(playerB, 20)`,
   `assertHandCount(playerA, 0)`, `assertLibraryCount(playerA, 2)`.
5. `diesCreatesAnArtifactTokenCopy`: A battlefield: Vaultborn Tyrant, 3
   Swamp; A hand: Murder. Cast Murder targeting Vaultborn Tyrant and wait
   (the dies trigger creates the token; the token's own enters trigger
   resolves too). Assert `assertGraveyardCount(playerA, "Vaultborn Tyrant",
   1)`, `assertPermanentCount(playerA, "Vaultborn Tyrant", 1)`,
   `assertPowerToughness(playerA, "Vaultborn Tyrant", 6, 6)`,
   `assertAbility(playerA, "Vaultborn Tyrant", TrampleAbility.getInstance(),
   true)`, `assertLife(playerA, 23)`, `assertHandCount(playerA, 1)`; and on
   `getPermanent("Vaultborn Tyrant", playerA)`: it is a token
   (`instanceof PermanentToken`), `isArtifact(currentGame)` and
   `isCreature(currentGame)` are true, and it has subtype Dinosaur.
6. `tokenCopyDyingCreatesNothing`: A battlefield: Vaultborn Tyrant, 6 Swamp;
   A hand: 2 Murder. Murder Vaultborn Tyrant in precombat main (wait), then
   Murder the token copy ("Vaultborn Tyrant") in postcombat main (wait).
   Assert `assertPermanentCount(playerA, "Vaultborn Tyrant", 0)`,
   `assertGraveyardCount(playerA, "Vaultborn Tyrant", 1)`,
   `assertLife(playerA, 23)`, `assertHandCount(playerA, 1)` (the one draw
   from the token's entry), `assertGraveyardCount(playerA, "Murder", 2)`.
7. `bouncedTyrantCreatesNothing`: A battlefield: Vaultborn Tyrant, 1 Island;
   A hand: Unsummon. Cast Unsummon targeting Vaultborn Tyrant and wait.
   Assert `assertPermanentCount(playerA, "Vaultborn Tyrant", 0)`,
   `assertHandCount(playerA, "Vaultborn Tyrant", 1)`,
   `assertGraveyardCount(playerA, "Vaultborn Tyrant", 0)`,
   `assertLife(playerA, 20)`, `assertLibraryCount(playerA, 2)`.
