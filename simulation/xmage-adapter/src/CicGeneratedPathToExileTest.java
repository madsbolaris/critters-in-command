package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedPathToExileTest extends CardTestPlayerBase {

    @Test
    public void exilesACreatureAndItsControllerFetchesABasicTapped() {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Path to Exile");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Path to Exile", "Grizzly Bears");
        setChoice(playerA, true);
        addTarget(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertExileCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Path to Exile", 1);
        assertHandCount(playerB, "Path to Exile", 0);

        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0);
        assertLibraryCount(playerA, "Forest", 0);
        assertTappedCount("Forest", true, 1);

        assertTappedCount("Plains", true, 1);
        assertPermanentCount(playerB, "Plains", 1);
    }

    @Test
    public void controllerMayDeclineTheSearch() {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Path to Exile");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Path to Exile", "Grizzly Bears");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Forest", 0);
        assertPermanentCount(playerB, "Forest", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, 0);
        assertGraveyardCount(playerB, "Path to Exile", 1);
    }

    @Test
    public void exilingYourOwnCreatureLetsYouSearch() {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerB, "Forest");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Path to Exile");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Path to Exile", "Grizzly Bears");
        setChoice(playerB, true);
        addTarget(playerB, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertExileCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);

        assertPermanentCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, "Forest", 0);
        assertTappedCount("Forest", true, 1);

        assertPermanentCount(playerA, "Forest", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertGraveyardCount(playerB, "Path to Exile", 1);
    }

    @Test
    public void noLifeIsGained() {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Path to Exile");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Path to Exile", "Grizzly Bears");
        setChoice(playerA, true);
        addTarget(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Forest", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void notCastableWithoutACreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.HAND, playerB, "Path to Exile");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        checkPlayableAbility("no creature target", 1, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Path to Exile", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerB, "Path to Exile", 1);
        assertGraveyardCount(playerB, "Path to Exile", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertExileCount(playerA, 0);
        assertTappedCount("Plains", false, 1);
    }
}
