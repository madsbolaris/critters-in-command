package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedClaimJumperTest extends CardTestPlayerBase {

    private void setupCaster(int forests) {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Claim Jumper");
        addCard(Zone.LIBRARY, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", forests);
    }

    @Test
    public void fetchesTwoPlainsWhenFarBehind() {
        setupCaster(5);
        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Claim Jumper");
        setChoice(playerA, true);
        addTarget(playerA, "Plains");
        setChoice(playerA, true);
        addTarget(playerA, "Plains");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Plains", 5);
        assertTappedCount("Plains", true, 5);
        assertLibraryCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Claim Jumper", 1);
    }

    @Test
    public void fetchesOnePlainsWhenOneBehind() {
        setupCaster(4);
        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Claim Jumper");
        setChoice(playerA, true);
        addTarget(playerA, "Plains");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Plains", 4);
        assertTappedCount("Plains", true, 4);
        assertLibraryCount(playerA, "Plains", 2);
    }

    @Test
    public void noTriggerWhenEqualLands() {
        setupCaster(3);
        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Claim Jumper");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Plains", 3);
        assertLibraryCount(playerA, "Plains", 3);
        assertPermanentCount(playerA, "Claim Jumper", 1);
    }

    @Test
    public void declineDoesNothing() {
        setupCaster(5);
        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Claim Jumper");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Plains", 3);
        assertLibraryCount(playerA, "Plains", 3);
    }

    @Test
    public void declineSecondSearch() {
        setupCaster(5);
        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Claim Jumper");
        setChoice(playerA, true);
        addTarget(playerA, "Plains");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Plains", 4);
        assertLibraryCount(playerA, "Plains", 2);
    }

    @Test
    public void hasVigilance() {
        addCard(Zone.BATTLEFIELD, playerA, "Claim Jumper");
        setStrictChooseMode(true);

        attack(1, playerA, "Claim Jumper");

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTapped("Claim Jumper", false);
        assertLife(playerB, 17);
    }
}
