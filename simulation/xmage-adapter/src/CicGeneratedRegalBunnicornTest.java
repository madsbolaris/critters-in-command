package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedRegalBunnicornTest extends CardTestPlayerBase {

    @Test
    public void aloneIsOneOne() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Regal Bunnicorn", 1);
        assertPowerToughness(playerA, "Regal Bunnicorn", 1, 1);
    }

    @Test
    public void countsNonlandPermanents() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPowerToughness(playerA, "Regal Bunnicorn", 3, 3);
    }

    @Test
    public void landsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Forest", 3);
        assertPowerToughness(playerA, "Regal Bunnicorn", 1, 1);
    }

    @Test
    public void opponentsPermanentsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertPowerToughness(playerA, "Regal Bunnicorn", 1, 1);
    }

    @Test
    public void growsWhenPermanentEnters() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Sol Ring");

        checkPT("before Sol Ring", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Regal Bunnicorn", 1, 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPowerToughness(playerA, "Regal Bunnicorn", 2, 2);
    }

    @Test
    public void pumpAppliesOnTop() {
        addCard(Zone.BATTLEFIELD, playerA, "Regal Bunnicorn");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Giant Growth");

        checkPT("defined base before pump", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Regal Bunnicorn", 2, 2);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", "Regal Bunnicorn");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Giant Growth", 1);
        assertPowerToughness(playerA, "Regal Bunnicorn", 5, 5);
    }

    @Test
    public void castBunnicornSurvives() {
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Regal Bunnicorn");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Regal Bunnicorn");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Regal Bunnicorn", 1);
        assertGraveyardCount(playerA, "Regal Bunnicorn", 0);
        assertPowerToughness(playerA, "Regal Bunnicorn", 2, 2);
    }
}
