package org.mage.test.cards.cic;

import mage.abilities.keyword.VigilanceAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedPollenShieldHareTest extends CardTestPlayerBase {

    private static final String HARE = "Pollen-Shield Hare";
    private static final String RAISING = "Hare Raising";
    private static final String BEARS = "Grizzly Bears";
    private static final String LION = "Silvercoat Lion";
    private static final String ALARM = "Raise the Alarm";
    private static final String TOKEN = "Soldier Token";
    private static final String BOLT = "Lightning Bolt";

    private void baseSetup() {
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, LION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, LION);
    }

    @Test
    public void hareRaisingBoostsByCreaturesYouControl() {
        baseSetup();
        addCard(Zone.HAND, playerA, HARE);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISING, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, BEARS, 4, 4);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), true);
        assertPowerToughness(playerA, LION, 2, 2);
        assertPowerToughness(playerB, LION, 2, 2);
        assertExileCount(playerA, HARE, 1);
        assertGraveyardCount(playerA, HARE, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void hareRaisingEndsAtEndOfTurn() {
        baseSetup();
        addCard(Zone.HAND, playerA, HARE);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISING, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("boosted this turn", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, BEARS, 4, 4);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertPowerToughness(playerA, BEARS, 2, 2);
        assertAbility(playerA, BEARS, VigilanceAbility.getInstance(), false);
        assertExileCount(playerA, HARE, 1);
    }

    @Test
    public void castHareFromExileAfterAdventure() {
        baseSetup();
        addCard(Zone.HAND, playerA, HARE);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISING, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HARE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, HARE, 1);
        assertPowerToughness(playerA, HARE, 2, 2);
        assertExileCount(playerA, HARE, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, HARE, 0);
        assertPowerToughness(playerA, BEARS, 4, 4);
    }

    @Test
    public void hareRaisingWithIllegalTargetGoesToGraveyard() {
        baseSetup();
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, HARE);
        addCard(Zone.HAND, playerA, BOLT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, RAISING, BEARS);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, BEARS, RAISING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, BEARS, 0);
        assertGraveyardCount(playerA, BEARS, 1);
        assertGraveyardCount(playerA, BOLT, 1);
        assertGraveyardCount(playerA, HARE, 1);
        assertExileCount(playerA, HARE, 0);
        assertPermanentCount(playerA, HARE, 0);
    }

    @Test
    public void anthemBoostsCreatureTokensYouControl() {
        baseSetup();
        addCard(Zone.BATTLEFIELD, playerA, HARE);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, TOKEN, 2);
        assertPowerToughness(playerA, TOKEN, 2, 2);
        assertPowerToughness(playerA, HARE, 2, 2);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerA, LION, 2, 2);
    }

    @Test
    public void opponentsHareDoesNotBoostYourTokens() {
        baseSetup();
        addCard(Zone.BATTLEFIELD, playerB, HARE);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, HARE, 1);
        assertPermanentCount(playerA, TOKEN, 2);
        assertPowerToughness(playerA, TOKEN, 1, 1);
    }

    @Test
    public void twoHaresGiveTokensPlusTwo() {
        baseSetup();
        addCard(Zone.BATTLEFIELD, playerA, HARE, 2);
        addCard(Zone.HAND, playerA, ALARM);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ALARM);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, HARE, 2);
        assertPermanentCount(playerA, TOKEN, 2);
        assertPowerToughness(playerA, TOKEN, 3, 3);
    }
}
