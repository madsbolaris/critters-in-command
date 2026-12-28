package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.filter.Filter;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCaretakersTalentTest extends CardTestPlayerBase {

    private static final String TALENT = "Caretaker's Talent";
    private static final String ALARM = "Raise the Alarm";
    private static final String SOLDIER = "Soldier Token";
    private static final String BEARS = "Grizzly Bears";

    @Test
    public void tokenEntryDrawsACard() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 2);
        assertHandCount(playerA, 1);
    }

    @Test
    public void onlyOnceEachTurn() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, ALARM, 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 4);
        assertHandCount(playerA, 1);
    }

    @Test
    public void againNextTurn() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, ALARM, 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 4);
        assertHandCount(playerA, 3);
    }

    @Test
    public void nontokenCreatureDoesNotDraw() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void opponentsTokensDoNotDraw() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, ALARM);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, ALARM);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, SOLDIER, 2);
        assertHandCount(playerA, 0);
    }

    @Test
    public void levelTwoCopiesTargetToken() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{W}");
        addTarget(playerA, SOLDIER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertHandCount(playerA, 1);
    }

    @Test
    public void levelTwoCopyDrawsNextTurn() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{W}");
        addTarget(playerA, SOLDIER);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertHandCount(playerA, 3);
    }

    @Test
    public void levelTwoDoesNotBoost() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{W}");
        addTarget(playerA, SOLDIER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertPowerToughness(playerA, SOLDIER, 1, 1, Filter.ComparisonScope.All);
    }

    @Test
    public void levelThreeBoostsCreatureTokens() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 7);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{W}");
        addTarget(playerA, SOLDIER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}{W}");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertPowerToughness(playerA, SOLDIER, 3, 3, Filter.ComparisonScope.All);
        assertPowerToughness(playerA, BEARS, 2, 2);
    }

    @Test
    public void parallelLivesDoublesTheCopy() {
        addCard(Zone.BATTLEFIELD, playerA, TALENT);
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{W}");
        addTarget(playerA, SOLDIER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 6);
        assertHandCount(playerA, 1);
    }
}
