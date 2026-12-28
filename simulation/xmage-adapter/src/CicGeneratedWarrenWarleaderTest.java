package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.filter.Filter;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedWarrenWarleaderTest extends CardTestPlayerBase {

    private static final String WARLEADER = "Warren Warleader";
    private static final String BEARS = "Grizzly Bears";
    private static final String PARALLEL_LIVES = "Parallel Lives";
    private static final String RABBIT = "Rabbit Token";

    @Test
    public void castWithoutOffspringMakesNoCopy() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, WARLEADER);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, WARLEADER);
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, WARLEADER, 1);
        assertTokenCount(playerA, WARLEADER, 0);
        assertPowerToughness(playerA, WARLEADER, 4, 4);
    }

    @Test
    public void castWithOffspringMakesOneOneCopy() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        addCard(Zone.HAND, playerA, WARLEADER);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, WARLEADER);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, WARLEADER, 2);
        assertTokenCount(playerA, WARLEADER, 1);
        assertPowerToughness(playerA, WARLEADER, 1, 1, Filter.ComparisonScope.Any);
        assertPowerToughness(playerA, WARLEADER, 4, 4, Filter.ComparisonScope.Any);
    }

    @Test
    public void putOntoBattlefieldMakesNoCopy() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, WARLEADER, 1);
        assertTokenCount(playerA, WARLEADER, 0);
    }

    @Test
    public void rabbitModeCreatesTappedAttackingRabbit() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        attack(1, playerA, BEARS);
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, RABBIT, 1);
        assertTappedCount(RABBIT, true, 1);
        assertPowerToughness(playerA, RABBIT, 1, 1);
        assertLife(playerB, 17);
    }

    @Test
    public void boostModeBoostsAttackingCreatures() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        attack(1, playerA, BEARS);
        setModeChoice(playerA, "2");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, BEARS, 3, 3);
        assertPowerToughness(playerA, WARLEADER, 4, 4);
        assertLife(playerB, 17);
        assertPermanentCount(playerA, RABBIT, 0);
    }

    @Test
    public void boostEndsAtEndOfTurn() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        attack(1, playerA, BEARS);
        setModeChoice(playerA, "2");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertPowerToughness(playerA, BEARS, 2, 2);
        assertLife(playerB, 17);
    }

    @Test
    public void triggersOncePerCombat() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        attack(1, playerA, WARLEADER);
        attack(1, playerA, BEARS);
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, RABBIT, 1);
        assertLife(playerB, 13);
    }

    @Test
    public void offspringCopyHasAttackTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.HAND, playerA, WARLEADER);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, WARLEADER);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, BEARS);
        setChoice(playerA, "Whenever you attack");
        setModeChoice(playerA, "1");
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTokenCount(playerA, WARLEADER, 1);
        assertPermanentCount(playerA, RABBIT, 2);
        assertLife(playerB, 16);
    }

    @Test
    public void parallelLivesDoublesAttackingRabbit() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, PARALLEL_LIVES);

        attack(1, playerA, BEARS);
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, RABBIT, 2);
        assertTappedCount(RABBIT, true, 2);
        assertLife(playerB, 16);
    }

    @Test
    public void opponentAttackDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, WARLEADER);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        attack(2, playerB, BEARS);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 18);
        assertPermanentCount(playerA, RABBIT, 0);
        assertPermanentCount(playerB, RABBIT, 0);
    }
}
