package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedGhaltaStampedeTyrantTest extends CardTestPlayerBase {

    private static final String GHALTA = "Ghalta, Stampede Tyrant";
    private static final String BEARS = "Grizzly Bears";
    private static final String GIANT = "Hill Giant";

    @Test
    public void entersPutsSeveralCreaturesFromHand() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.HAND, playerA, GIANT);
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);
        setChoice(playerA, BEARS + "^" + GIANT);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, BEARS, 1);
        assertPermanentCount(playerA, GIANT, 1);
        assertTappedCount(BEARS, false, 1);
        assertTappedCount(GIANT, false, 1);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertHandCount(playerA, 2);
        assertHandCount(playerA, BEARS, 0);
        assertHandCount(playerA, GIANT, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void mayPutZeroCreatures() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.HAND, playerA, GIANT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);
        setChoice(playerA, TestPlayer.CHOICE_SKIP);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, BEARS, 0);
        assertPermanentCount(playerA, GIANT, 0);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, GIANT, 1);
        assertHandCount(playerA, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void mayPutSubsetOfCreatures() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.HAND, playerA, GIANT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);
        setChoice(playerA, BEARS);
        setChoice(playerA, TestPlayer.CHOICE_SKIP);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, BEARS, 1);
        assertTappedCount(BEARS, false, 1);
        assertPermanentCount(playerA, GIANT, 0);
        assertHandCount(playerA, GIANT, 1);
        assertHandCount(playerA, BEARS, 0);
        assertHandCount(playerA, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noCreatureCardsInHandPutsNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, "Forest", 8);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertHandCount(playerA, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void sourceLeavingBeforeResolutionStillPuts() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 3);
        addCard(Zone.HAND, playerB, "Murder");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", GHALTA);
        setChoice(playerA, BEARS);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 0);
        assertGraveyardCount(playerA, GHALTA, 1);
        assertGraveyardCount(playerB, "Murder", 1);
        assertPermanentCount(playerA, BEARS, 1);
        assertTappedCount(BEARS, false, 1);
        assertHandCount(playerA, BEARS, 0);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentsHandUnaffected() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);
        addCard(Zone.HAND, playerA, GIANT);
        addCard(Zone.HAND, playerB, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);
        setChoice(playerA, GIANT);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, GIANT, 1);
        assertTappedCount(GIANT, false, 1);
        assertHandCount(playerA, GIANT, 0);
        assertHandCount(playerB, BEARS, 1);
        assertPermanentCount(playerA, BEARS, 0);
        assertPermanentCount(playerB, BEARS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void hasTrampleAndEntersUntapped() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, GHALTA);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GHALTA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertTappedCount(GHALTA, false, 1);
        assertAbility(playerA, GHALTA, TrampleAbility.getInstance(), true);
        assertPowerToughness(playerA, GHALTA, 12, 12);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noTriggerWhileAlreadyOnBattlefield() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.BATTLEFIELD, playerA, GHALTA);
        addCard(Zone.HAND, playerA, BEARS);

        checkPermanentCount("t1 upkeep no bears", 1, PhaseStep.UPKEEP, playerA, BEARS, 0);
        checkPermanentCount("t1 main no bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS, 0);
        checkPermanentCount("t3 upkeep no bears", 3, PhaseStep.UPKEEP, playerA, BEARS, 0);
        checkPermanentCount("t3 main no bears", 3, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS, 0);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GHALTA, 1);
        assertPermanentCount(playerA, BEARS, 0);
        assertHandCount(playerA, BEARS, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
