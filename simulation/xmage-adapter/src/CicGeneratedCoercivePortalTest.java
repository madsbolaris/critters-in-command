package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCoercivePortalTest extends CardTestPlayerBase {

    private void setupPortal() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island", 5);
        addCard(Zone.BATTLEFIELD, playerA, "Coercive Portal");
    }

    @Test
    public void unanimousHomageDraws() {
        setupPortal();

        setChoice(playerA, false);
        setChoice(playerB, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Coercive Portal", 1);
        assertGraveyardCount(playerA, "Coercive Portal", 0);
        assertLibraryCount(playerA, 4);
    }

    @Test
    public void unanimousCarnageWipesNonlandPermanents() {
        setupPortal();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        setChoice(playerA, true);
        setChoice(playerB, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Coercive Portal", 0);
        assertGraveyardCount(playerA, "Coercive Portal", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Mountain", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 5);
    }

    @Test
    public void tieWithControllerCarnageDraws() {
        setupPortal();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setChoice(playerA, true);
        setChoice(playerB, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 4);
        assertPermanentCount(playerA, "Coercive Portal", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Coercive Portal", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void tieWithControllerHomageDraws() {
        setupPortal();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setChoice(playerA, false);
        setChoice(playerB, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 4);
        assertPermanentCount(playerA, "Coercive Portal", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Coercive Portal", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void indestructibleSurvivesCarnage() {
        setupPortal();
        addCard(Zone.BATTLEFIELD, playerA, "Darksteel Myr");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setChoice(playerA, true);
        setChoice(playerB, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Darksteel Myr", 1);
        assertGraveyardCount(playerA, "Darksteel Myr", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Coercive Portal", 0);
        assertGraveyardCount(playerA, "Coercive Portal", 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void opponentsUpkeepDoesNotVote() {
        setupPortal();

        setChoice(playerA, false);
        setChoice(playerB, false);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 4);
        assertPermanentCount(playerA, "Coercive Portal", 1);
        assertGraveyardCount(playerA, "Coercive Portal", 0);
    }
}
