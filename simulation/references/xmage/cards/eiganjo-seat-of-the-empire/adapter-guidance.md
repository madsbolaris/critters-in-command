# Eiganjo, Seat of the Empire: legendary land. "{T}: Add {W}. Channel — {2}{W}, Discard Eiganjo: It deals 4 damage to target attacking or blocking creature. This ability costs {1} less to activate for each legendary creature you control."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedEiganjoSeatOfTheEmpireTest extends CardTestPlayerBase {
```

Pinned source facts: `ChannelAbility("{2}{W}", new DamageTargetEffect(4, "it"))` with
`TargetAttackingOrBlockingCreature()` and `LegendaryCreatureCostAdjuster`; `WhiteManaAbility`.
The channel ability is activated from the hand with the ability-text prefix used by the
pinned Boseiju and Sokenzan adapters: `private static final String CHANNEL = "<i>Channel</i>
&mdash; {2}{W}";` (on one line) and `activateAbility(turn, step, playerA, CHANNEL, "<target
name>")`; `checkPlayableAbility` takes the same CHANNEL prefix. Plain "Channel" or
"{2}{W}, Discard" do not match the ability's rule text. Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`setStopAt(...)`, and `execute()`; never edit game objects, life, or zones directly after
setup. Player A's turns are 1, 3; player B's are 2, 4. Attack with
`attack(turn, player, "<creature>")`, block with `block(turn, player, "<blocker>", "<attacker>")`.

Card facts: "Grizzly Bears" {1}{G} 2/2; "Hill Giant" {3}{R} 3/3; "Enormous Baloth"
{6}{G}{G} 7/7; "Isamaru, Hound of Konda" {W} legendary 2/2; "Plains".

Methods:

1. `channelKillsAnAttackingCreature`: A: "Eiganjo, Seat of the Empire" in hand, 3 Plains on
   the battlefield. B: Grizzly Bears on the battlefield. B attacks A with Grizzly Bears on
   turn 2; A activates channel targeting Grizzly Bears in `PhaseStep.DECLARE_BLOCKERS` (no
   blocks). Stop at turn 2 END_TURN. Assert Grizzly Bears in B's graveyard, Eiganjo in A's
   graveyard, A life 20, `assertTappedCount("Plains", true, 3)` (may be checked before
   untap — stop on turn 2, so A's lands are still tapped).
2. `channelKillsABlockingCreature`: A: Eiganjo in hand, 3 Plains and Hill Giant on the
   battlefield. B: Grizzly Bears on the battlefield. On turn 3 A attacks with Hill Giant, B
   blocks it with Grizzly Bears; A activates channel targeting Grizzly Bears in
   `PhaseStep.DECLARE_BLOCKERS` (after blockers are declared, before damage). Stop at turn 3
   END_TURN. Assert Grizzly Bears in B's graveyard, Hill Giant on A's battlefield, B life 20
   (the Giant stayed blocked).
3. `creaturesNotInCombatAreNotTargets`: A: Eiganjo in hand, 3 Plains, Hill Giant on the
   battlefield. B: Grizzly Bears. No attacks. `checkPlayableAbility("main phase", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Channel", false)`. Stop at turn 1 END_TURN. Assert
   Eiganjo in A's hand.
4. `legendaryCreatureReducesTheCost`: A: Eiganjo in hand, exactly 2 Plains and "Isamaru,
   Hound of Konda" on the battlefield. B: Grizzly Bears. B attacks with Grizzly Bears on turn
   2; A channels targeting it in DECLARE_BLOCKERS. Stop at turn 2 END_TURN. Assert Grizzly
   Bears in B's graveyard and `assertTappedCount("Plains", true, 2)`.
5. `fourDamageDoesNotKillABigAttacker`: A: Eiganjo in hand, 3 Plains. B: Enormous Baloth on
   the battlefield. B attacks with Enormous Baloth on turn 2; A channels targeting it in
   DECLARE_BLOCKERS. Stop at turn 2 END_TURN. Assert Enormous Baloth on B's battlefield, A
   life 13, Eiganjo in A's graveyard.
6. `tapsForWhite`: A: "Eiganjo, Seat of the Empire" on the battlefield, "Isamaru, Hound of
   Konda" in hand. Cast Isamaru on turn 1 (paid by Eiganjo). Stop at turn 1 END_TURN. Assert
   Isamaru on A's battlefield.
