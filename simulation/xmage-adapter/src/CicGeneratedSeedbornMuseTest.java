package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSeedbornMuseTest extends CardTestPlayerBase {

    @Test
    public void untapsAllYourPermanentsOnOpponentsUntap() {
        addCard(Zone.BATTLEFIELD, playerA, "Seedborn Muse");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Giant Growth");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, "Grizzly Bears");

        checkPermanentTapped("bears tapped after attack", 1, PhaseStep.END_TURN, playerA, "Grizzly Bears", true, 1);
        checkPermanentTapped("forest tapped after paying", 1, PhaseStep.END_TURN, playerA, "Forest", true, 1);

        checkPermanentTapped("bears untapped in B upkeep", 2, PhaseStep.UPKEEP, playerA, "Grizzly Bears", false, 1);
        checkPermanentTapped("forest untapped in B upkeep", 2, PhaseStep.UPKEEP, playerA, "Forest", false, 1);

        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertLife(playerB, 15);
        assertGraveyardCount(playerA, "Giant Growth", 1);
        assertTappedCount("Grizzly Bears", false, 1);
        assertTappedCount("Forest", false, 1);
    }

    @Test
    public void tappedSeedbornStillUntaps() {
        addCard(Zone.BATTLEFIELD, playerA, "Seedborn Muse");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setStrictChooseMode(true);

        attack(1, playerA, "Seedborn Muse");
        attack(1, playerA, "Grizzly Bears");

        checkPermanentTapped("muse tapped after attack", 1, PhaseStep.END_TURN, playerA, "Seedborn Muse", true, 1);
        checkPermanentTapped("bears tapped after attack", 1, PhaseStep.END_TURN, playerA, "Grizzly Bears", true, 1);

        checkPermanentTapped("muse untapped in B upkeep", 2, PhaseStep.UPKEEP, playerA, "Seedborn Muse", false, 1);
        checkPermanentTapped("bears untapped in B upkeep", 2, PhaseStep.UPKEEP, playerA, "Grizzly Bears", false, 1);

        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertLife(playerB, 16);
        assertTappedCount("Seedborn Muse", false, 1);
        assertTappedCount("Grizzly Bears", false, 1);
    }

    @Test
    public void opponentsPermanentsStayTapped() {
        addCard(Zone.BATTLEFIELD, playerA, "Seedborn Muse");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);

        attack(2, playerB, "Grizzly Bears");

        checkPermanentTapped("B bears tapped after attack", 2, PhaseStep.END_TURN, playerB, "Grizzly Bears", true, 1);
        checkPermanentTapped("B bears still tapped in A upkeep", 3, PhaseStep.UPKEEP, playerB, "Grizzly Bears", true, 1);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertLife(playerA, 18);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertTappedCount("Grizzly Bears", true, 1);
    }

    @Test
    public void seedbornInHandDoesNothing() {
        addCard(Zone.HAND, playerA, "Seedborn Muse");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setStrictChooseMode(true);

        attack(1, playerA, "Grizzly Bears");

        checkPermanentTapped("bears still tapped in B upkeep", 2, PhaseStep.UPKEEP, playerA, "Grizzly Bears", true, 1);

        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, "Seedborn Muse", 1);
        assertPermanentCount(playerA, "Seedborn Muse", 0);
        assertLife(playerB, 18);
        assertTappedCount("Grizzly Bears", true, 1);
    }
}
