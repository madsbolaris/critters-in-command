package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTyrranaxRexTest extends CardTestPlayerBase {

    private static final String REX = "Tyrranax Rex";

    @Test
    public void cantBeCountered() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, REX);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, REX);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", REX, REX);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, REX, 1);
        assertGraveyardCount(playerA, REX, 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertTappedCount("Island", true, 2);
    }

    @Test
    public void hasteAttacksTheTurnItIsCast() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, REX);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, REX);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, REX);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, REX, 1);
        assertLife(playerB, 12);
        assertTappedCount(REX, true, 1);
    }

    @Test
    public void toxicGivesFourPoisonCounters() {
        addCard(Zone.BATTLEFIELD, playerA, REX);

        attack(1, playerA, REX);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 12);
        assertCounterCount(playerB, CounterType.POISON, 4);
    }

    @Test
    public void trampleOverBlockerStillPoisons() {
        addCard(Zone.BATTLEFIELD, playerA, REX);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        attack(1, playerA, REX);
        block(1, playerB, "Grizzly Bears", REX);
        // assign lethal (2) to the blocking Grizzly Bears; the rest tramples through
        setChoice(playerA, "X=2");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerA, REX, 1);
        assertLife(playerB, 14);
        assertCounterCount(playerB, CounterType.POISON, 4);
    }

    @Test
    public void wardFourDeclinedCountersSpell() {
        addCard(Zone.BATTLEFIELD, playerA, REX);
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 7);
        addCard(Zone.HAND, playerB, "Murder");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", REX);
        setChoice(playerB, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, REX, 1);
        assertGraveyardCount(playerA, REX, 0);
        assertGraveyardCount(playerB, "Murder", 1);
        assertTappedCount("Swamp", true, 3);
    }

    @Test
    public void wardFourPaidSpellResolves() {
        addCard(Zone.BATTLEFIELD, playerA, REX);
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 7);
        addCard(Zone.HAND, playerB, "Murder");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", REX);
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, REX, 0);
        assertGraveyardCount(playerA, REX, 1);
        assertGraveyardCount(playerB, "Murder", 1);
        assertTappedCount("Swamp", true, 7);
    }

    @Test
    public void noPoisonWithoutCombatDamage() {
        addCard(Zone.BATTLEFIELD, playerA, REX);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, REX, 1);
        assertTappedCount(REX, false, 1);
        assertLife(playerB, 20);
        assertCounterCount(playerB, CounterType.POISON, 0);
    }
}
