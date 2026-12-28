package org.mage.test.cards.cic;

import mage.abilities.keyword.DoubleStrikeAbility;
import mage.abilities.keyword.TrampleAbility;
import mage.abilities.keyword.VigilanceAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedJetmirNexusOfRevelsTest extends CardTestPlayerBase {

    private static final String JETMIR = "Jetmir, Nexus of Revels";
    private static final String BEARS = "Grizzly Bears";

    @Test
    public void twoCreaturesGetNothing() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerA, JETMIR, 5, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), false);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), false);
        assertAbility(playerA, BEARS, DoubleStrikeAbility.getInstance(), false);
        assertAbility(playerA, JETMIR, VigilanceAbility.getInstance(), false);
    }

    @Test
    public void threeCreaturesPlusOneAndVigilance() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 2);
        assertPowerToughness(playerA, BEARS, 3, 2);
        assertPowerToughness(playerA, JETMIR, 6, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true, 2);
        assertAbility(playerA, JETMIR, VigilanceAbility.getInstance(), true);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), false, 2);
        assertAbility(playerA, BEARS, DoubleStrikeAbility.getInstance(), false, 2);
    }

    @Test
    public void sixCreaturesPlusTwoAndTrample() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 5);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 5);
        assertPowerToughness(playerA, BEARS, 4, 2);
        assertPowerToughness(playerA, JETMIR, 7, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true, 5);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), true, 5);
        assertAbility(playerA, BEARS, DoubleStrikeAbility.getInstance(), false, 5);
    }

    @Test
    public void nineCreaturesPlusThreeAndDoubleStrike() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 8);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 8);
        assertPowerToughness(playerA, BEARS, 5, 2);
        assertPowerToughness(playerA, JETMIR, 8, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true, 8);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), true, 8);
        assertAbility(playerA, BEARS, DoubleStrikeAbility.getInstance(), true, 8);
    }

    @Test
    public void doubleStrikeUnblockedDealsDamageTwice() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 8);

        attack(1, playerA, BEARS);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerB, 10);
        assertLife(playerA, 20);
        assertTappedCount(BEARS, false, 8);
        assertPowerToughness(playerA, BEARS, 5, 2);
        assertAbility(playerA, BEARS, DoubleStrikeAbility.getInstance(), true, 8);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true, 8);
    }

    @Test
    public void vigilanceAttackerStaysUntapped() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 2);

        attack(1, playerA, BEARS);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerB, 17);
        assertTappedCount(BEARS, false, 2);
        assertPowerToughness(playerA, BEARS, 3, 2);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true, 2);
    }

    @Test
    public void opponentsCreaturesDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 1);
        addCard(Zone.BATTLEFIELD, playerB, BEARS, 5);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertPermanentCount(playerB, BEARS, 5);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerB, BEARS, 2, 2);
        assertPowerToughness(playerA, JETMIR, 5, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), false);
        assertAbility(playerB, BEARS, VigilanceAbility.getInstance(), false, 5);
    }

    @Test
    public void creatureTokensCountAndAreBoosted() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Raise the Alarm");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Raise the Alarm", 1);
        assertPermanentCount(playerA, "Soldier Token", 2);
        assertPowerToughness(playerA, "Soldier Token", 2, 1);
        assertAbility(playerA, "Soldier Token", VigilanceAbility.getInstance(), true, 2);
        assertAbility(playerA, "Soldier Token", TrampleAbility.getInstance(), false, 2);
        assertPowerToughness(playerA, JETMIR, 6, 4);
    }

    @Test
    public void bonusDropsWhenCreatureLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertPermanentCount(playerA, BEARS, 1);
        assertGraveyardCount(playerA, BEARS, 1);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), false);
        assertPowerToughness(playerA, JETMIR, 5, 4);
    }

    @Test
    public void noncreaturePermanentsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, JETMIR);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Forest", 3);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerA, JETMIR, 5, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), false);
    }
}
