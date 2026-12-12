package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedQuicksilverAmuletTest extends CardTestPlayerBase {

    private static final String AMULET = "Quicksilver Amulet";
    private static final String ELVES = "Llanowar Elves";
    private static final String GIANT = "Hill Giant";
    private static final String MOUNTAIN = "Mountain";
    private static final String ABILITY = "{4}, {T}:";

    @Test
    public void putsCreatureFromHandOntoBattlefield() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 4);
        addCard(Zone.HAND, playerA, ELVES);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, true);
        setChoice(playerA, ELVES);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("elves sick", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, ELVES, 1);
        assertPermanentCount(playerB, ELVES, 0);
        assertHandCount(playerA, 0);
        assertHandCount(playerA, ELVES, 0);
        assertTappedCount(ELVES, false, 1);
        assertTappedCount(AMULET, true, 1);
        assertTappedCount(MOUNTAIN, true, 4);
        assertGraveyardCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void putsExactlyOneChosenCreature() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 4);
        addCard(Zone.HAND, playerA, ELVES);
        addCard(Zone.HAND, playerA, GIANT);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, true);
        setChoice(playerA, GIANT);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GIANT, 1);
        assertPermanentCount(playerA, ELVES, 0);
        assertHandCount(playerA, ELVES, 1);
        assertHandCount(playerA, GIANT, 0);
        assertHandCount(playerA, 1);
        assertTappedCount(AMULET, true, 1);
        assertTappedCount(MOUNTAIN, true, 4);
        assertGraveyardCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void declineLeavesCreatureInHand() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 4);
        addCard(Zone.HAND, playerA, ELVES);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, ELVES, 1);
        assertHandCount(playerA, 1);
        assertPermanentCount(playerA, ELVES, 0);
        assertTappedCount(AMULET, true, 1);
        assertTappedCount(MOUNTAIN, true, 4);
        assertGraveyardCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noncreatureCardsCannotBePut() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 4);
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Glorious Anthem");

        checkPlayableAbility("amulet playable without creature", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 2);
        assertHandCount(playerA, "Sol Ring", 1);
        assertHandCount(playerA, "Glorious Anthem", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Glorious Anthem", 0);
        assertTappedCount(AMULET, true, 1);
        assertTappedCount(MOUNTAIN, true, 4);
        assertGraveyardCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedAmuletCannotActivateAgain() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 8);
        addCard(Zone.HAND, playerA, ELVES);
        addCard(Zone.HAND, playerA, GIANT);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, true);
        setChoice(playerA, ELVES);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("four mountains untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, MOUNTAIN, false, 4);
        checkPlayableAbility("amulet tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, ELVES, 1);
        assertPermanentCount(playerA, GIANT, 0);
        assertHandCount(playerA, GIANT, 1);
        assertHandCount(playerA, 1);
        assertTappedCount(AMULET, true, 1);
        assertTappedCount(MOUNTAIN, true, 4);
        assertTappedCount(MOUNTAIN, false, 4);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void amuletNeedsFourMana() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 3);
        addCard(Zone.HAND, playerA, ELVES);

        checkPlayableAbility("three mana is not enough", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount(AMULET, false, 1);
        assertTappedCount(MOUNTAIN, false, 3);
        assertHandCount(playerA, ELVES, 1);
        assertPermanentCount(playerA, ELVES, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourAmulet() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerB, MOUNTAIN, 4);
        addCard(Zone.HAND, playerB, ELVES);

        checkPlayableAbility("opponent cannot activate", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount(AMULET, false, 1);
        assertTappedCount(MOUNTAIN, false, 4);
        assertHandCount(playerB, ELVES, 1);
        assertPermanentCount(playerB, ELVES, 0);
        assertPermanentCount(playerA, ELVES, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleStopsAmulet() {
        addCard(Zone.BATTLEFIELD, playerA, AMULET);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 5);
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerA, ELVES);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        setChoice(playerA, AMULET);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("four mountains untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, MOUNTAIN, false, 4);
        checkPlayableAbility("needle stops amulet", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount(AMULET, false, 1);
        assertTappedCount(MOUNTAIN, true, 1);
        assertTappedCount(MOUNTAIN, false, 4);
        assertHandCount(playerA, ELVES, 1);
        assertHandCount(playerA, 1);
        assertPermanentCount(playerA, ELVES, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
