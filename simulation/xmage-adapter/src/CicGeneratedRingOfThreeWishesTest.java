package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedRingOfThreeWishesTest extends CardTestPlayerBase {

    private static final String RING = "Ring of Three Wishes";
    private static final String RING_ABILITY = "{5}, {T}, Remove a wish counter";

    @Test
    public void castRingEntersWithThreeWishCounters() {
        addCard(Zone.HAND, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, RING, 1);
        assertTappedCount(RING, false, 1);
        assertCounterCount(playerA, RING, CounterType.WISH, 3);
        assertTappedCount("Island", true, 5);
        assertTappedCount("Island", false, 0);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void activateSearchesAnyCardToHand() {
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertCounterCount(playerA, RING, CounterType.WISH, 2);
        assertTappedCount(RING, true, 1);
        assertTappedCount("Island", true, 5);
        assertTappedCount("Island", false, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void searchCanFindLandCard() {
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.LIBRARY, playerA, "Forest");

        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Forest", 1);
        assertCounterCount(playerA, RING, CounterType.WISH, 2);
        assertTappedCount(RING, true, 1);
        assertTappedCount("Island", true, 5);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void threeActivationsExhaustCounters() {
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        // extra copies so random draws after shuffles cannot remove the last searchable copy
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion", 2);
        addCard(Zone.LIBRARY, playerA, "Hill Giant", 3);

        setStrictChooseMode(true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Silvercoat Lion");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(5, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Hill Giant");
        waitStackResolved(5, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("ring untapped turn 7", 7, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, false, 1);
        checkPermanentTapped("islands untapped turn 7", 7, PhaseStep.POSTCOMBAT_MAIN, playerA, "Island", false, 5);
        checkPlayableAbility("no wish counters left", 7, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_ABILITY, false);

        setStopAt(7, PhaseStep.END_TURN);
        execute();

        assertCounterCount(playerA, RING, CounterType.WISH, 0);
        assertHandCount(playerA, 6);
        assertTappedCount(RING, false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void ringCannotActivateWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        checkPlayableAbility("not enough mana", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertCounterCount(playerA, RING, CounterType.WISH, 3);
        assertTappedCount(RING, false, 1);
        assertTappedCount("Island", false, 4);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedRingCannotActivateAgain() {
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 10);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_ABILITY);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("five islands still untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Island", false, 5);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);
        checkPlayableAbility("ring tapped, no reactivation", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertCounterCount(playerA, RING, CounterType.WISH, 2);
        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertTappedCount(RING, true, 1);
        assertTappedCount("Island", true, 5);
        assertTappedCount("Island", false, 5);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourRing() {
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 5);

        setStrictChooseMode(true);
        checkPlayableAbility("opponent cannot activate", 2, PhaseStep.POSTCOMBAT_MAIN, playerB, RING_ABILITY, false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, RING, 1);
        assertCounterCount(playerA, RING, CounterType.WISH, 3);
        assertTappedCount(RING, false, 1);
        assertTappedCount("Island", false, 5);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleStopsRing() {
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 6);
        addCard(Zone.HAND, playerA, "Pithing Needle");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, RING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("five islands untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Island", false, 5);
        checkPlayableAbility("needle stops ring", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertCounterCount(playerA, RING, CounterType.WISH, 3);
        assertTappedCount(RING, false, 1);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
