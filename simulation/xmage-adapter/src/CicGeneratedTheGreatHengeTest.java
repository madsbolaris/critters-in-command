package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTheGreatHengeTest extends CardTestPlayerBase {

    @Test
    public void costReducedByGreatestPower() {
        addCard(Zone.BATTLEFIELD, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "The Great Henge");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Great Henge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The Great Henge", 1);
        assertTappedCount("Forest", true, 3);
    }

    @Test
    public void notCastableWithSmallReduction() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "The Great Henge");

        setStrictChooseMode(true);
        checkPlayableAbility("small", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast The Great Henge", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "The Great Henge", 1);
        assertPermanentCount(playerA, "The Great Henge", 0);
    }

    @Test
    public void reductionReadsBoostedPower() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 6);
        addCard(Zone.HAND, playerA, "The Great Henge");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Great Henge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The Great Henge", 1);
        assertTappedCount("Forest", true, 6);
    }

    @Test
    public void reductionNeverReducesGreen() {
        addCard(Zone.BATTLEFIELD, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "The Great Henge");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Great Henge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Craw Wurm", 7, 5);
        assertPermanentCount(playerA, "The Great Henge", 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void tapsForGreenGreenAndGainsTwoLife() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}{G}");
        checkManaPool("gg", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 2);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 22);
        assertTapped("The Great Henge", true);
    }

    @Test
    public void hengeManaCastsCreatureWhichTriggers() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}{G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
        assertCounterCount(playerA, "Grizzly Bears", CounterType.P1P1, 1);
        assertLife(playerA, 22);
        assertHandCount(playerA, 1);
    }

    @Test
    public void nontokenCreatureEntersGetsCounterAndDraws() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 6);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Craw Wurm");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craw Wurm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
        assertCounterCount(playerA, "Grizzly Bears", CounterType.P1P1, 1);
        assertPowerToughness(playerA, "Craw Wurm", 7, 5);
        assertCounterCount(playerA, "Craw Wurm", CounterType.P1P1, 1);
        assertHandCount(playerA, 2);
    }

    @Test
    public void creatureTokensDoNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Raise the Alarm");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 2);
        assertPowerToughness(playerA, "Soldier Token", 1, 1);
        assertCounterCount(playerA, CounterType.P1P1, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void opponentsCreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 2);
        addCard(Zone.HAND, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPowerToughness(playerB, "Grizzly Bears", 2, 2);
        assertCounterCount(playerB, "Grizzly Bears", CounterType.P1P1, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void creatureGoneBeforeResolutionStillDraws() {
        addCard(Zone.BATTLEFIELD, playerA, "The Great Henge");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Lightning Bolt");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly Bears",
                "Whenever a nontoken creature you control enters");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertCounterCount(playerA, CounterType.P1P1, 0);
        assertHandCount(playerA, 1);
    }
}
