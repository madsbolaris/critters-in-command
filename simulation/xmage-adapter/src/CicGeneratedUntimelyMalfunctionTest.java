package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedUntimelyMalfunctionTest extends CardTestPlayerBase {

    private void setupCaster() {
        addCard(Zone.HAND, playerA, "Untimely Malfunction");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
    }

    private void setupMurder() {
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 3);
        addCard(Zone.HAND, playerB, "Murder");
    }

    @Test
    public void destroyModeDestroysArtifact() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
    }

    @Test
    public void destroyModeDestroysArtifactCreature() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Ornithopter", 1);
        assertPermanentCount(playerB, "Ornithopter", 0);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
    }

    @Test
    public void destroyModeIndestructibleSurvives() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
    }

    @Test
    public void changeModeRedirectsRemoval() {
        setupCaster();
        setupMurder();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        setModeChoice(playerA, "2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Murder", "Murder");
        addTarget(playerA, "Silvercoat Lion");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Silvercoat Lion", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Murder", 1);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
    }

    @Test
    public void changeModeKeepsOnlyLegalTarget() {
        setupCaster();
        setupMurder();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        setModeChoice(playerA, "2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Murder", "Murder");
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
        assertGraveyardCount(playerB, "Murder", 1);
    }

    @Test
    public void cantBlockModeStopsTwoBlockers() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion");

        setModeChoice(playerA, "3");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction");
        addTarget(playerA, "Grizzly Bears");
        addTarget(playerA, "Silvercoat Lion");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(1, playerA, "Craw Wurm");
        block(1, playerB, "Grizzly Bears", "Craw Wurm");
        block(1, playerB, "Silvercoat Lion", "Craw Wurm");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
        assertLife(playerB, 14);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerA, "Craw Wurm", 1);
    }

    @Test
    public void cantBlockModeOtherCreatureStillBlocks() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion");

        setModeChoice(playerA, "3");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(1, playerA, "Craw Wurm");
        block(1, playerB, "Silvercoat Lion", "Craw Wurm");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Silvercoat Lion", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Craw Wurm", 1);
    }

    @Test
    public void cantBlockEndsAtEndOfTurn() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setModeChoice(playerA, "3");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Untimely Malfunction", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, "Craw Wurm");
        block(3, playerB, "Grizzly Bears", "Craw Wurm");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Craw Wurm", 1);
        assertGraveyardCount(playerA, "Untimely Malfunction", 1);
    }
}
