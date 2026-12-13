package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCovetedJewelTest extends CardTestPlayerBase {

    @Test
    public void etbDrawsThreeCards() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 6);
        addCard(Zone.HAND, playerA, "Coveted Jewel");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Coveted Jewel");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Coveted Jewel", 1);
        assertHandCount(playerA, 3);
    }

    @Test
    public void tapsForThreeManaOfOneColor() {
        addCard(Zone.BATTLEFIELD, playerA, "Coveted Jewel");
        addCard(Zone.HAND, playerA, "Leatherback Baloth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Leatherback Baloth");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Leatherback Baloth", 1);
        assertHandCount(playerA, "Leatherback Baloth", 0);
        assertTappedCount("Coveted Jewel", true, 1);
    }

    @Test
    public void unblockedAttackerStealsJewel() {
        addCard(Zone.BATTLEFIELD, playerA, "Coveted Jewel");
        addCard(Zone.HAND, playerA, "Leatherback Baloth");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Leatherback Baloth");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(2, playerB, "Grizzly Bears", playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Leatherback Baloth", 1);
        assertPermanentCount(playerB, "Coveted Jewel", 1);
        assertPermanentCount(playerA, "Coveted Jewel", 0);
        assertTappedCount("Coveted Jewel", false, 1);
        assertHandCount(playerB, 4);
        assertLife(playerA, 18);
    }

    @Test
    public void blockedAttackerDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Coveted Jewel");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        attack(2, playerB, "Grizzly Bears", playerA);
        block(2, playerA, "Hill Giant", "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Coveted Jewel", 1);
        assertPermanentCount(playerB, "Coveted Jewel", 0);
        assertHandCount(playerB, 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void multipleUnblockedAttackersTriggerOnce() {
        addCard(Zone.BATTLEFIELD, playerA, "Coveted Jewel");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        attack(2, playerB, "Grizzly Bears", playerA);
        attack(2, playerB, "Hill Giant", playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Coveted Jewel", 1);
        assertPermanentCount(playerA, "Coveted Jewel", 0);
        assertHandCount(playerB, 4);
        assertLife(playerA, 15);
    }

    @Test
    public void stolenJewelTapsForNewController() {
        addCard(Zone.BATTLEFIELD, playerA, "Coveted Jewel");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Leatherback Baloth");

        attack(2, playerB, "Grizzly Bears", playerA);

        castSpell(2, PhaseStep.POSTCOMBAT_MAIN, playerB, "Leatherback Baloth");
        setChoice(playerB, "Green");
        waitStackResolved(2, PhaseStep.POSTCOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Coveted Jewel", 1);
        assertPermanentCount(playerA, "Coveted Jewel", 0);
        assertPermanentCount(playerB, "Leatherback Baloth", 1);
        assertTappedCount("Coveted Jewel", true, 1);
        assertHandCount(playerB, 4);
        assertHandCount(playerB, "Leatherback Baloth", 0);
    }
}
