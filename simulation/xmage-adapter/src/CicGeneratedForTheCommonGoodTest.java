package org.mage.test.cards.cic;

import mage.abilities.keyword.IndestructibleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedForTheCommonGoodTest extends CardTestPlayerBase {

    private static final String FTCG = "For the Common Good";
    private static final String RAISE = "Raise the Alarm";
    private static final String STRIKE = "Strike It Rich";
    private static final String DOJ = "Day of Judgment";
    private static final String BEARS = "Grizzly Bears";
    private static final String SOLDIER = "Soldier Token";
    private static final String TREASURE = "Treasure Token";

    @Test
    public void copiesTargetTokenXTimes() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=2");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 4);
        assertLife(playerA, 24);
        assertGraveyardCount(playerA, FTCG, 1);
    }

    @Test
    public void xZeroStillProtectsAndGainsLife() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=0");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 2);
        assertLife(playerA, 22);
        assertAbility(playerA, SOLDIER, IndestructibleAbility.getInstance(), true, 2);
        assertGraveyardCount(playerA, FTCG, 1);
    }

    @Test
    public void indestructibleLastsThroughOpponentsTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 4);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);
        addCard(Zone.HAND, playerB, DOJ);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=1");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, DOJ);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, DOJ, 1);
        assertPermanentCount(playerA, SOLDIER, 3);
        assertPermanentCount(playerB, BEARS, 0);
        assertGraveyardCount(playerB, BEARS, 1);
        assertLife(playerA, 23);
    }

    @Test
    public void indestructibleEndsAtYourNextTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 4);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);
        addCard(Zone.HAND, playerB, DOJ);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=1");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        checkPermanentCount("three soldiers after FtCG", 1, PhaseStep.END_TURN, playerA, SOLDIER, 3);
        checkLife("life after FtCG", 1, PhaseStep.END_TURN, playerA, 23);

        castSpell(4, PhaseStep.PRECOMBAT_MAIN, playerB, DOJ);
        waitStackResolved(4, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(4, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, DOJ, 1);
        assertPermanentCount(playerA, SOLDIER, 0);
        assertPermanentCount(playerB, BEARS, 0);
        assertGraveyardCount(playerB, BEARS, 1);
    }

    @Test
    public void copiesAndProtectsNoncreatureTokens() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, STRIKE);
        addCard(Zone.HAND, playerA, FTCG);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STRIKE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=1");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, TREASURE);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 2);
        assertLife(playerA, 22);
        assertAbility(playerA, TREASURE, IndestructibleAbility.getInstance(), true, 2);
        assertGraveyardCount(playerA, FTCG, 1);
    }

    @Test
    public void opponentsTokensAreExcluded() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, RAISE);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, RAISE);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "X=1");
        castSpell(3, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(3, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertPermanentCount(playerB, SOLDIER, 2);
        assertLife(playerA, 23);
        assertLife(playerB, 20);
        assertAbility(playerA, SOLDIER, IndestructibleAbility.getInstance(), true, 3);
        assertAbility(playerB, SOLDIER, IndestructibleAbility.getInstance(), false, 2);
    }

    @Test
    public void parallelLivesDoublesTheBatchOnce() {
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, RAISE);
        addCard(Zone.HAND, playerA, FTCG);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("four soldiers before FtCG", 1, PhaseStep.BEGIN_COMBAT, playerA, SOLDIER, 4);
        setChoice(playerA, "X=2");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, SOLDIER);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 8);
        assertLife(playerA, 28);
    }

    @Test
    public void anointedProcessionDoublesNoncreatureCopies() {
        addCard(Zone.BATTLEFIELD, playerA, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, STRIKE);
        addCard(Zone.HAND, playerA, FTCG);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STRIKE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("two treasures before FtCG", 1, PhaseStep.BEGIN_COMBAT, playerA, TREASURE, 2);
        setChoice(playerA, "X=1");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, FTCG, TREASURE);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 4);
        assertLife(playerA, 24);
    }
}
