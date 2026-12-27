package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedImpactTremorsTest extends CardTestPlayerBase {

    @Test
    public void creatureEntersDealsOneToOpponent() {
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 19);
    }

    @Test
    public void opponentsCreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 2);
        addCard(Zone.HAND, playerB, "Grizzly Bears");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noncreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Forest");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Forest", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void creatureTokensEachTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.HAND, playerA, "Farmer Cotton");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");
        // order Farmer Cotton's ETB trigger and Impact Tremors' trigger
        setChoice(playerA, "Whenever a creature you control enters");
        // order the two Impact Tremors triggers from the two Halfling tokens
        setChoice(playerA, "Whenever a creature you control enters");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 17);
    }

    @Test
    public void twoTremorsTriggerSeparately() {
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        // order the two Impact Tremors triggers
        setChoice(playerA, "Whenever a creature you control enters");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Impact Tremors", 2);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 18);
    }

    @Test
    public void tremorsInHandDoesNothing() {
        addCard(Zone.HAND, playerA, "Impact Tremors");
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Impact Tremors", 0);
        assertHandCount(playerA, "Impact Tremors", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
