package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedPanharmoniconTest extends CardTestPlayerBase {

    @Test
    public void cottonTriggersTwice() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Panharmonicon");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        // order the two identical Farmer Cotton enters triggers
        setChoice(playerA, "When");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Panharmonicon", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
    }

    @Test
    public void twoPanharmoniconsThreeTimes() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Panharmonicon", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        // order the two identical Panharmonicon replacement effects
        setChoice(playerA, "Panharmonicon");
        // order the three identical Farmer Cotton enters triggers
        setChoice(playerA, "When", 2);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Panharmonicon", 2);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 3);
        assertPermanentCount(playerA, "Food Token", 3);
    }

    @Test
    public void opponentsPanharmoniconDoesNothing() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerB, "Panharmonicon");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Panharmonicon", 1);
        assertPermanentCount(playerA, "Panharmonicon", 0);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
        assertPermanentCount(playerA, "Food Token", 1);
    }

    @Test
    public void panharmoniconInHandDoesNothing() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Panharmonicon");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Panharmonicon", 1);
        assertPermanentCount(playerA, "Panharmonicon", 0);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 1);
        assertPermanentCount(playerA, "Food Token", 1);
    }

    @Test
    public void creatureEntersTremorsTriggersTwice() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Panharmonicon");
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        // order the two identical Impact Tremors triggers
        setChoice(playerA, "When");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Panharmonicon", 1);
        assertPermanentCount(playerA, "Impact Tremors", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 18);
    }

    @Test
    public void tokensEnteringTriggerTremorsTwice() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Panharmonicon");
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");
        // order 2 Farmer Cotton + 2 Impact Tremors triggers (3 choices),
        // then 2 Impact Tremors triggers for each of the 2 Halfling tokens (1 choice each)
        setChoice(playerA, "When", 5);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Panharmonicon", 1);
        assertPermanentCount(playerA, "Impact Tremors", 1);
        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 14);
    }
}
