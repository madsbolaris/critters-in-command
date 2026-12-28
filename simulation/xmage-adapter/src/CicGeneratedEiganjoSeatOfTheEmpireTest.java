package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedEiganjoSeatOfTheEmpireTest extends CardTestPlayerBase {

    private static final String EIGANJO = "Eiganjo, Seat of the Empire";
    private static final String CHANNEL = "<i>Channel</i> &mdash; {2}{W}";
    private static final String BEARS = "Grizzly Bears";
    private static final String GIANT = "Hill Giant";
    private static final String BALOTH = "Enormous Baloth";
    private static final String ISAMARU = "Isamaru, Hound of Konda";

    @Test
    public void channelKillsAnAttackingCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.HAND, playerA, EIGANJO);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        attack(2, playerB, BEARS);
        activateAbility(2, PhaseStep.DECLARE_BLOCKERS, playerA, CHANNEL, BEARS);
        waitStackResolved(2, PhaseStep.DECLARE_BLOCKERS, playerA);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, BEARS, 1);
        assertPermanentCount(playerB, BEARS, 0);
        assertGraveyardCount(playerA, EIGANJO, 1);
        assertHandCount(playerA, EIGANJO, 0);
        assertLife(playerA, 20);
        assertTappedCount("Plains", true, 3);
    }

    @Test
    public void channelKillsABlockingCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.HAND, playerA, EIGANJO);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, GIANT);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        attack(3, playerA, GIANT);
        block(3, playerB, BEARS, GIANT);
        activateAbility(3, PhaseStep.DECLARE_BLOCKERS, playerA, CHANNEL, BEARS);
        waitStackResolved(3, PhaseStep.DECLARE_BLOCKERS, playerA);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, BEARS, 1);
        assertPermanentCount(playerB, BEARS, 0);
        assertPermanentCount(playerA, GIANT, 1);
        assertGraveyardCount(playerA, EIGANJO, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void creaturesNotInCombatAreNotTargets() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.HAND, playerA, EIGANJO);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, GIANT);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        checkPlayableAbility("main phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, EIGANJO, 1);
        assertGraveyardCount(playerA, EIGANJO, 0);
        assertPermanentCount(playerB, BEARS, 1);
        assertPermanentCount(playerA, GIANT, 1);
        assertTappedCount("Plains", false, 3);
    }

    @Test
    public void legendaryCreatureReducesTheCost() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.HAND, playerA, EIGANJO);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, ISAMARU);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        attack(2, playerB, BEARS);
        activateAbility(2, PhaseStep.DECLARE_BLOCKERS, playerA, CHANNEL, BEARS);
        waitStackResolved(2, PhaseStep.DECLARE_BLOCKERS, playerA);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, BEARS, 1);
        assertPermanentCount(playerB, BEARS, 0);
        assertGraveyardCount(playerA, EIGANJO, 1);
        assertTappedCount("Plains", true, 2);
        assertLife(playerA, 20);
    }

    @Test
    public void fourDamageDoesNotKillABigAttacker() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.HAND, playerA, EIGANJO);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, BALOTH);

        attack(2, playerB, BALOTH);
        activateAbility(2, PhaseStep.DECLARE_BLOCKERS, playerA, CHANNEL, BALOTH);
        waitStackResolved(2, PhaseStep.DECLARE_BLOCKERS, playerA);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, BALOTH, 1);
        assertGraveyardCount(playerB, BALOTH, 0);
        assertLife(playerA, 13);
        assertGraveyardCount(playerA, EIGANJO, 1);
        assertTappedCount("Plains", true, 3);
    }

    @Test
    public void tapsForWhite() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, EIGANJO);
        addCard(Zone.HAND, playerA, ISAMARU);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ISAMARU);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, ISAMARU, 1);
        assertHandCount(playerA, ISAMARU, 0);
        assertTappedCount(EIGANJO, true, 1);
    }
}
