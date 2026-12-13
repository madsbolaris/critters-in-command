package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedChaosWarpTest extends CardTestPlayerBase {

    @Test
    public void onlyCardInLibraryReturns() {
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
        assertHandCount(playerA, "Chaos Warp", 0);
    }

    @Test
    public void landRevealedFromAllLandLibrary() {
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Island", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 1);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 3);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
    }

    @Test
    public void nonpermanentRevealedStaysInLibrary() {
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Lightning Bolt", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);
        addCard(Zone.HAND, playerA, "Beast Within", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Beast Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Beast Token", 0);
        assertPermanentCount(playerB, 0);
        assertLibraryCount(playerB, "Lightning Bolt", 3);
        assertLibraryCount(playerB, 3);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
    }

    @Test
    public void ownPermanentGoesToOwnLibrary() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring", 1);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, 4);
        assertPermanentCount(playerA, "Mountain", 3);
        assertLibraryCount(playerA, 3);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
    }

    @Test
    public void revealedCreatureEntersAndTriggers() {
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Elvish Visionary", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);
        addCard(Zone.HAND, playerA, "Beast Within", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Beast Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Elvish Visionary", 1);
        assertPermanentCount(playerB, "Beast Token", 0);
        assertHandCount(playerB, 1);
        assertHandCount(playerB, "Elvish Visionary", 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
    }

    @Test
    public void targetGoneSpellDoesNothing() {
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Island", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, "Chaos Warp", 1);
        addCard(Zone.HAND, playerA, "Lightning Bolt", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", "Grizzly Bears", "Chaos Warp", StackClause.WHILE_ON_STACK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, 0);
        assertLibraryCount(playerB, 3);
        assertLibraryCount(playerB, "Island", 3);
        assertLibraryCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Chaos Warp", 1);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
    }
}
