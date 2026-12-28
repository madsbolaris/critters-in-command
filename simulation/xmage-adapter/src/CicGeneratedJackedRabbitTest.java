package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedJackedRabbitTest extends CardTestPlayerBase {

    private void setupBase() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 8);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Jacked Rabbit");
    }

    @Test
    public void xZeroEntersWithNoCounters() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 1, 2);
        assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void xThreeEntersWithThreeCounters() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 4, 5);
        assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, 3);
        assertHandCount(playerA, 0);
    }

    @Test
    public void xFourDoesNotDraw() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=4");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 5, 6);
        assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, 4);
        assertHandCount(playerA, 0);
    }

    @Test
    public void xFiveDrawsACard() {
        setupBase();
        addCard(Zone.LIBRARY, playerA, "Plains", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=5");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 6, 7);
        assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, 5);
        assertHandCount(playerA, 1);
    }

    @Test
    public void attackCreatesRabbitsEqualToPower() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, "Jacked Rabbit");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_COMBAT);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 3, 4);
        assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, 2);
        assertPermanentCount(playerA, "Rabbit Token", 3);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1, mage.filter.Filter.ComparisonScope.All);
    }

    @Test
    public void attackWithXZeroCreatesOneRabbit() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, "Jacked Rabbit");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_COMBAT);
        execute();

        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertPowerToughness(playerA, "Jacked Rabbit", 1, 2);
        assertPermanentCount(playerA, "Rabbit Token", 1);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1);
    }

    @Test
    public void otherCreatureAttackingDoesNotTrigger() {
        setupBase();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_COMBAT);
        execute();

        assertLife(playerB, 18);
        assertPermanentCount(playerA, "Rabbit Token", 0);
        assertPermanentCount(playerA, "Jacked Rabbit", 1);
        assertTappedCount("Jacked Rabbit", false, 1);
    }
}
