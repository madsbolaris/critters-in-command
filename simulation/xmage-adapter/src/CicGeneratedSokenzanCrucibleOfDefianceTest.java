package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.filter.Filter;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSokenzanCrucibleOfDefianceTest extends CardTestPlayerBase {

    private static final String SOKENZAN = "Sokenzan, Crucible of Defiance";
    private static final String CHANNEL = "<i>Channel</i> &mdash; {3}{R}";
    private static final String SPIRIT = "Spirit Token";

    private void assertSpiritTokens(int expected) {
        int count = 0;
        for (Permanent permanent : currentGame.getBattlefield().getAllActivePermanents(playerA.getId())) {
            if (SPIRIT.equals(permanent.getName())) {
                count++;
                Assert.assertTrue("Spirit must be a token", permanent.isToken());
                Assert.assertTrue("Spirit must be a creature", permanent.isCreature(currentGame));
                Assert.assertTrue("Spirit must be colorless", permanent.getColor(currentGame).isColorless());
                Assert.assertTrue("Spirit must have subtype Spirit", permanent.hasSubtype(SubType.SPIRIT, currentGame));
                Assert.assertEquals("Spirit power", 1, permanent.getPower().getValue());
                Assert.assertEquals("Spirit toughness", 1, permanent.getToughness().getValue());
            }
        }
        Assert.assertEquals("Spirit token count", expected, count);
        assertPermanentCount(playerA, SPIRIT, expected);
    }

    @Test
    public void channelMakesTwoHastySpirits() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, SOKENZAN);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(1, playerA, SPIRIT);
        attack(1, playerA, SPIRIT);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertSpiritTokens(2);
        assertPowerToughness(playerA, SPIRIT, 1, 1, Filter.ComparisonScope.All);
        assertHandCount(playerA, SOKENZAN, 0);
        assertGraveyardCount(playerA, SOKENZAN, 1);
        assertTappedCount("Mountain", true, 4);
        assertTappedCount(SPIRIT, true, 2);
        assertLife(playerB, 18);
        assertLife(playerA, 20);
    }

    @Test
    public void oneLegendaryCreatureReducesCost() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.HAND, playerA, SOKENZAN);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertSpiritTokens(2);
        assertHandCount(playerA, SOKENZAN, 0);
        assertGraveyardCount(playerA, SOKENZAN, 1);
        assertTappedCount("Mountain", true, 3);
        assertTappedCount("Isamaru, Hound of Konda", false, 1);
    }

    @Test
    public void twoLegendaryCreaturesReduceCost() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerA, "Thalia, Guardian of Thraben");
        addCard(Zone.HAND, playerA, SOKENZAN);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertSpiritTokens(2);
        assertTappedCount("Mountain", true, 2);
        assertHandCount(playerA, SOKENZAN, 0);
        assertGraveyardCount(playerA, SOKENZAN, 1);
    }

    @Test
    public void coloredCostNotReduced() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerA, "Thalia, Guardian of Thraben");
        addCard(Zone.HAND, playerA, SOKENZAN);

        checkPlayableAbility("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, SOKENZAN, 1);
        assertGraveyardCount(playerA, SOKENZAN, 0);
        assertPermanentCount(playerA, SPIRIT, 0);
        assertTappedCount("Plains", false, 3);
    }

    @Test
    public void nonlegendaryCreatureDoesNotReduce() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, SOKENZAN);

        checkPlayableAbility("not reduced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, SOKENZAN, 1);
        assertGraveyardCount(playerA, SOKENZAN, 0);
        assertPermanentCount(playerA, SPIRIT, 0);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void channelAtInstantSpeedOnOpponentsTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, SOKENZAN);

        activateAbility(2, PhaseStep.BEGIN_COMBAT, playerA, CHANNEL);
        waitStackResolved(2, PhaseStep.BEGIN_COMBAT, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertSpiritTokens(2);
        assertPermanentCount(playerB, SPIRIT, 0);
        assertHandCount(playerA, SOKENZAN, 0);
        assertGraveyardCount(playerA, SOKENZAN, 1);
        assertTappedCount("Mountain", true, 4);
    }

    @Test
    public void tapsForRed() {
        addCard(Zone.BATTLEFIELD, playerA, SOKENZAN);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount(SOKENZAN, true, 1);
        assertTappedCount("Plains", false, 1);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertLife(playerB, 17);
    }
}
