package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedChordOfCallingTest extends CardTestPlayerBase {

    @Test
    public void xTwoFindsTwoDrop() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Centaur Courser");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling");
        setChoice(playerA, "X=2");
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Centaur Courser", 0);
        assertTappedCount("Forest", true, 5);
        assertGraveyardCount(playerA, "Chord of Calling", 1);
    }

    @Test
    public void xTwoCannotFindThreeDrop() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Centaur Courser");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling");
        setChoice(playerA, "X=2");
        addTarget(playerA, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Centaur Courser", 0);
        assertLibraryCount(playerA, "Centaur Courser", 1);
        assertGraveyardCount(playerA, "Chord of Calling", 1);
    }

    @Test
    public void noncreatureNotFound() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling");
        setChoice(playerA, "X=1");
        addTarget(playerA, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 0);
        assertLibraryCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Chord of Calling", 1);
    }

    @Test
    public void convokeWithCreaturesOnly() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 4);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling");
        setChoice(playerA, "X=1");
        addTarget(playerA, "Grizzly Bears");
        addTarget(playerA, "Grizzly Bears");
        addTarget(playerA, "Grizzly Bears");
        addTarget(playerA, "Grizzly Bears");
        addTarget(playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertGraveyardCount(playerA, "Chord of Calling", 1);
        assertTappedCount("Grizzly Bears", true, 4);
    }

    @Test
    public void convokeWhiteCannotPayGreen() {
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion", 3);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");

        setStrictChooseMode(true);

        checkPlayableAbility("cast", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Chord of Calling", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Chord of Calling", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
        assertTappedCount("Silvercoat Lion", false, 3);
    }

    @Test
    public void castOnOpponentTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Chord of Calling");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        setStrictChooseMode(true);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling");
        setChoice(playerA, "X=2");
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Chord of Calling", 1);
    }
}
