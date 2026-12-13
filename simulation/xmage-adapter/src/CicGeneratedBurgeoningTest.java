package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBurgeoningTest extends CardTestPlayerBase {

    @Test
    public void opponentPlaysLandYouPutLand() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, "Burgeoning");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Mountain");

        playLand(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Mountain");
        setChoice(playerA, true);
        setChoice(playerA, "Forest");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertTapped("Forest", false);
        assertHandCount(playerA, 0);
        assertHandCount(playerA, "Forest", 0);
        assertPermanentCount(playerB, "Mountain", 1);
    }

    @Test
    public void mayDecline() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, "Burgeoning");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Mountain");

        playLand(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Mountain");
        setChoice(playerA, false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest", 0);
        assertHandCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Mountain", 1);
    }

    @Test
    public void ownLandPlayDoesNotTrigger() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, "Burgeoning");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Plains");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Plains", 0);
    }

    @Test
    public void choosesOneLandCard() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, "Burgeoning");
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Plains");
        addCard(Zone.HAND, playerB, "Mountain");

        playLand(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Mountain");
        setChoice(playerA, true);
        setChoice(playerA, "Plains");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Plains", 1);
        assertTapped("Plains", false);
        assertHandCount(playerA, 2);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void putLandIsNotPlayed() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, "Burgeoning");
        addCard(Zone.BATTLEFIELD, playerB, "Burgeoning");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Island");

        playLand(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Mountain");
        setChoice(playerA, true);
        setChoice(playerA, "Forest");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Mountain", 1);
        assertHandCount(playerB, "Island", 1);
        assertPermanentCount(playerB, "Island", 0);
    }

    @Test
    public void opponentsBurgeoningOnYourLandPlay() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerB, "Burgeoning");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Island");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        setChoice(playerB, true);
        setChoice(playerB, "Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerA, "Island", 0);
        assertHandCount(playerB, 0);
        assertPermanentCount(playerA, "Forest", 1);
    }
}
