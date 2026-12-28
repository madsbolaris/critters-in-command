package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCleverConcealmentTest extends CardTestPlayerBase {

    private void setupWrath() {
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 4);
        addCard(Zone.HAND, playerB, "Day of Judgment");
    }

    private void respondToWrath(String targets) {
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Day of Judgment");
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Clever Concealment", targets, "Day of Judgment");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
    }

    @Test
    public void phasedOutSurvivesWrath() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        respondToWrath("Grizzly Bears");

        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Clever Concealment", 1);
        assertGraveyardCount(playerB, "Day of Judgment", 1);
    }

    @Test
    public void untargetedCreatureDies() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        respondToWrath("Grizzly Bears");

        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Silvercoat Lion", 1);
        assertGraveyardCount(playerA, "Clever Concealment", 1);
        assertGraveyardCount(playerB, "Day of Judgment", 1);
    }

    @Test
    public void anyNumberOfTargets() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        respondToWrath("Grizzly Bears^Silvercoat Lion");

        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Silvercoat Lion", 0);
        assertGraveyardCount(playerA, "Clever Concealment", 1);
        assertGraveyardCount(playerB, "Day of Judgment", 1);
    }

    @Test
    public void phasesInOnControllersUntap() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        respondToWrath("Grizzly Bears");

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertTapped("Grizzly Bears", false);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void phasedInCanAttack() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        respondToWrath("Grizzly Bears");

        attack(3, playerA, "Grizzly Bears");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 18);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void phasedOutAnthemStops() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Clever Concealment", "Glorious Anthem");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertGraveyardCount(playerA, "Clever Concealment", 1);
    }

    @Test
    public void anthemAppliesAgainAfterPhaseIn() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Clever Concealment", "Glorious Anthem");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Glorious Anthem", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
    }

    @Test
    public void phaseInDoesNotTriggerEnters() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Elvish Visionary");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Clever Concealment", "Elvish Visionary");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Elvish Visionary", 1);
        assertHandCount(playerA, 1);
    }

    @Test
    public void tokenSurvivesPhasedOut() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.HAND, playerA, "Clever Concealment");
        setupWrath();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        respondToWrath("Soldier Token");

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 1);
        assertGraveyardCount(playerB, "Day of Judgment", 1);
    }

    @Test
    public void convokePays() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion", 4);
        addCard(Zone.HAND, playerA, "Clever Concealment");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Clever Concealment", "Silvercoat Lion");
        addTarget(playerA, "Silvercoat Lion");
        addTarget(playerA, "Silvercoat Lion");
        addTarget(playerA, "Silvercoat Lion");
        addTarget(playerA, "Silvercoat Lion");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Clever Concealment", 1);
        assertHandCount(playerA, "Clever Concealment", 0);
    }
}
