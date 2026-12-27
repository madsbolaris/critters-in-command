package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAnointedProcessionTest extends CardTestPlayerBase {

    @Test
    public void processionDoublesHalflingsAndFood() {
        addCard(Zone.BATTLEFIELD, playerA, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Anointed Procession", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
    }

    @Test
    public void processionDoublesXTwo() {
        addCard(Zone.BATTLEFIELD, playerA, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 4);
        assertPermanentCount(playerA, "Food Token", 4);
    }

    @Test
    public void twoProcessionsQuadruple() {
        addCard(Zone.BATTLEFIELD, playerA, "Anointed Procession", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        // the pinned engine asks once for the order of the two identical replacement effects
        setChoice(playerA, "Anointed Procession");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Anointed Procession", 2);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 4);
        assertPermanentCount(playerA, "Food Token", 4);
    }

    @Test
    public void opponentsProcessionDoesNotDouble() {
        addCard(Zone.BATTLEFIELD, playerB, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Anointed Procession", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
        assertPermanentCount(playerA, "Food Token", 1);
        assertPermanentCount(playerB, "Halfling Token", 0);
        assertPermanentCount(playerB, "Food Token", 0);
    }

    @Test
    public void processionInHandDoesNothing() {
        addCard(Zone.HAND, playerA, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Anointed Procession", 1);
        assertPermanentCount(playerA, "Anointed Procession", 0);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
        assertPermanentCount(playerA, "Food Token", 1);
    }
}
