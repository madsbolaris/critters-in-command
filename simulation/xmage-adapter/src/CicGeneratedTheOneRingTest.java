package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTheOneRingTest extends CardTestPlayerBase {

    @Test
    public void castRingProtectsFromDamage() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 4);
        addCard(Zone.HAND, playerA, "The One Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Flame Rift");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The One Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Flame Rift");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The One Ring", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 16);
        assertGraveyardCount(playerB, "Flame Rift", 1);
    }

    @Test
    public void protectionEndsAtYourNextTurn() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 4);
        addCard(Zone.HAND, playerA, "The One Ring");
        addCard(Zone.LIBRARY, playerA, "Island", 6);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Flame Rift", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The One Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Flame Rift");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        castSpell(4, PhaseStep.PRECOMBAT_MAIN, playerB, "Flame Rift");
        waitStackResolved(4, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(4, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 16);
        assertLife(playerB, 12);
        assertGraveyardCount(playerB, "Flame Rift", 2);
        assertCounterCount(playerA, "The One Ring", CounterType.BURDEN, 0);
    }

    @Test
    public void ringPutOntoBattlefieldGivesNoProtection() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "The One Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Flame Rift");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Flame Rift");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 16);
        assertLife(playerB, 16);
        assertPermanentCount(playerA, "The One Ring", 1);
    }

    @Test
    public void tapAddsBurdenThenDrawsOne() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "The One Ring");
        addCard(Zone.LIBRARY, playerA, "Island", 5);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Put a burden counter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertCounterCount(playerA, "The One Ring", CounterType.BURDEN, 1);
        assertHandCount(playerA, "Island", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 4);
        assertTappedCount("The One Ring", true, 1);
        assertLife(playerA, 20);
    }

    @Test
    public void secondActivationLosesLifeAndDrawsTwo() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "The One Ring");
        addCard(Zone.LIBRARY, playerA, "Island", 10);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Put a burden counter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Put a burden counter");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 19);
        assertCounterCount(playerA, "The One Ring", CounterType.BURDEN, 2);
        assertHandCount(playerA, 4);
        assertLibraryCount(playerA, 6);
    }

    @Test
    public void ringIsIndestructible() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "The One Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Shatter");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "The One Ring");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The One Ring", 1);
        assertGraveyardCount(playerB, "Shatter", 1);
        assertGraveyardCount(playerA, "The One Ring", 0);
    }
}
