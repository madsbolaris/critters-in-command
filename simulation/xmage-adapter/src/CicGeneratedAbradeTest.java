package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAbradeTest extends CardTestPlayerBase {

    private void setupCaster() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Abrade");
    }

    @Test
    public void damageModeKillsThreeToughness() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Hill Giant", 0);
        assertGraveyardCount(playerB, "Hill Giant", 1);
        assertGraveyardCount(playerA, "Abrade", 1);
    }

    @Test
    public void damageModeDealsExactlyThree() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Giant Spider");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Giant Spider");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Giant Spider", 1);
        assertGraveyardCount(playerB, "Giant Spider", 0);
        assertDamageReceived(playerB, "Giant Spider", 3);
        assertGraveyardCount(playerA, "Abrade", 1);
    }

    @Test
    public void damageModeIndestructibleSurvives() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Myr");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Darksteel Myr");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Myr", 1);
        assertGraveyardCount(playerB, "Darksteel Myr", 0);
        assertDamageReceived(playerB, "Darksteel Myr", 3);
        assertGraveyardCount(playerA, "Abrade", 1);
    }

    @Test
    public void destroyModeDestroysArtifact() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        setModeChoice(playerA, "2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Abrade", 1);
    }

    @Test
    public void destroyModeDestroysArtifactCreature() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");

        setModeChoice(playerA, "2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Ornithopter", 0);
        assertGraveyardCount(playerB, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Abrade", 1);
    }

    @Test
    public void destroyModeIndestructibleArtifactSurvives() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");

        setModeChoice(playerA, "2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrade", "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerA, "Abrade", 1);
    }
}
