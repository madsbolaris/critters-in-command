# Mana Vault: {1} artifact. Doesn't untap during your untap step. At the beginning of your upkeep, you may pay {4}; if you do, untap it. At the beginning of your draw step, if it's tapped, it deals 1 damage to you. {T}: Add {C}{C}{C}.

Use this exact header, JUnit 4, and all 9 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedManaVaultTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`.
Never move, tap, untap, or edit permanents, mana, life, or the stack directly
after setup; a tapped starting Vault comes only from
`addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true)` at setup.

## Turn structure and choices (from XMage's own DoIfCostPaidTest)

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... The upkeep
trigger fires on A's upkeep EVERY A turn, tapped or not, and asks an optional
pay choice: `setChoice(playerA, true)` pays {4}, `setChoice(playerA, false)`
declines. Queue one `setChoice` per A upkeep the game passes through, in
order, before `execute()`. The {4} is auto-paid from untapped mana sources
(e.g. 4 Islands get tapped). If A cannot pay (no other untapped sources; the
tapped Vault itself cannot fund it), no pay choice is offered — queue no
choice for that upkeep.
The draw-step trigger needs no choice; it deals 1 damage to A if the Vault
is tapped when it triggers and still tapped when it resolves.
Use `checkPermanentTapped("msg", turn, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true/false, 1)`
and `checkLife("msg", turn, PhaseStep.PRECOMBAT_MAIN, playerA, n)` for
mid-game assertions, plus final `assertLife` / `assertTapped` /
`assertManaPool(playerA, ManaType.COLORLESS, n)` (import
`mage.constants.ManaType`) after `execute()` where the pool survives (same
step; add `Upwelling` to A's battlefield if asserting a pool after a step
change). Mana ability prefix: `"{T}: Add {C}"` matches (XMage's own test
uses it); activate with
`activateManaAbility(turn, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}")`.

## Methods

1. `manaAbilityAddsThreeColorless`: A has Mana Vault (untapped) and Upwelling,
   no lands. Queue `setChoice(playerA, false)` for the turn-1 upkeep. Turn 1
   precombat main: activate the Vault's mana ability. Assert pool is exactly
   3 colorless, Vault tapped, life A 20 / B 20. Stop turn 1 postcombat main
   (Upwelling keeps the pool) or end of turn 1.
2. `doesNotUntapDuringUntapStep`: A has tapped Mana Vault and 4 Islands.
   Decline on turn 1 and turn 3 upkeeps (`setChoice(playerA, false)` twice).
   `checkPermanentTapped` true at turn 1 and turn 3 precombat main (it did
   not untap in either untap step); life A 18 by turn 3 main (1 draw damage
   each A turn). Stop turn 3 end.
3. `upkeepPayFourUntapsVault`: A has tapped Mana Vault and 4 Islands.
   `setChoice(playerA, true)` turn 1. Vault untapped at turn 1 precombat
   main, all 4 Islands tapped (`assertTappedCount("Island", true, 4)` or
   equivalent), life A 20 (no draw damage). Stop turn 1 end.
4. `upkeepDeclineLeavesVaultTappedAndDrawDamages`: A has tapped Mana Vault
   and 4 Islands. `setChoice(playerA, false)`. Vault still tapped at turn 1
   main, Islands untapped, life A 19, B 20. Stop turn 1 end.
5. `upkeepCannotPayLeavesVaultTapped`: A has tapped Mana Vault and NO other
   permanents/mana sources. Queue NO choice (payment cannot be made, so none
   is offered). Vault tapped at turn 1 main, life A 19. Stop turn 1 end.
6. `drawStepNoDamageWhenUntapped`: A has untapped Mana Vault and 4 Islands.
   `setChoice(playerA, false)` (trigger still fires and asks). Vault
   untapped, Islands untapped, life A 20. Stop turn 1 end.
7. `upkeepPayingWhileUntappedIsAllowed`: A has untapped Mana Vault and 4
   Islands. `setChoice(playerA, true)`. All 4 Islands tapped (payment made),
   Vault still untapped, life A 20. Stop turn 1 end.
8. `drawTriggerRechecksTappedOnResolution`: A has tapped Mana Vault, Voltaic
   Key, and 1 Island. `setChoice(playerA, false)` for upkeep. In turn 1 draw
   step, with the damage trigger on the stack, activate Voltaic Key targeting
   the Vault: `activateAbility(1, PhaseStep.DRAW, playerA, "{1}, {T}:", "Mana Vault")`
   (the {1} auto-pays from the Island), then
   `waitStackResolved(1, PhaseStep.DRAW, playerA)`. The intervening-if is now
   false, so no damage: life A 20, Vault untapped, Key tapped at turn 1
   precombat main. Stop turn 1 end.
9. `noTriggersOnOpponentsTurn`: A has tapped Mana Vault and 4 Islands.
   Decline turn 1 (`setChoice(playerA, false)`); life A 19 at turn 1 main.
   During B's turn 2 there is no upkeep choice and no damage:
   `checkLife` A 19 at turn 2 precombat main (playerB), Vault still tapped.
   Decline again turn 3; life A 18 at turn 3 main. Stop turn 3 end.
