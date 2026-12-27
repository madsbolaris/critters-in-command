package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedParallelLivesTest extends CardTestPlayerBase {

    @Test
    public void parallelLivesDoublesHalflings() {
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Parallel Lives", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPowerToughness(playerA, "Halfling Token", 1, 1);
    }

    @Test
    public void parallelLivesDoublesXTwo() {
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Parallel Lives", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 4);
    }

    @Test
    public void twoParallelLivesQuadruple() {
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        setChoice(playerA, "Parallel Lives");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Parallel Lives", 2);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 4);
    }

    @Test
    public void opponentsParallelLivesDoesNotDouble() {
        addCard(Zone.BATTLEFIELD, playerB, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Parallel Lives", 1);
        assertPermanentCount(playerA, "Parallel Lives", 0);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
        assertPermanentCount(playerB, "Halfling Token", 0);
    }

    @Test
    public void parallelLivesInHandDoesNothing() {
        addCard(Zone.HAND, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Parallel Lives", 1);
        assertPermanentCount(playerA, "Parallel Lives", 0);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
    }
}
