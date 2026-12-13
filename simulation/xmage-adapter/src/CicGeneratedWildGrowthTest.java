package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedWildGrowthTest extends CardTestPlayerBase {

    @Test
    public void enchantedLandAddsAdditionalGreen() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Wild Growth");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkManaPool("red from mountain", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "R", 1);
        checkManaPool("additional green", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "G", 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Wild Growth", 1);
        Permanent mountain = getPermanent("Mountain", playerA);
        Permanent wildGrowth = getPermanent("Wild Growth", playerA);
        Assert.assertNotNull("Mountain must be on the battlefield", mountain);
        Assert.assertNotNull("Wild Growth must be on the battlefield", wildGrowth);
        Assert.assertEquals("Wild Growth must be attached to Mountain", mountain.getId(), wildGrowth.getAttachedTo());
        Assert.assertTrue("Mountain must list Wild Growth as attachment", mountain.getAttachments().contains(wildGrowth.getId()));

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void opponentsEnchantedLandGivesOpponentMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Wild Growth");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}");
        checkManaPool("B red from mountain", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "R", 1);
        checkManaPool("B additional green", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "G", 1);
        checkManaPool("A gets no green", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Wild Growth", 1);
        assertPermanentCount(playerB, "Wild Growth", 0);
        Permanent mountain = getPermanent("Mountain", playerB);
        Permanent wildGrowth = getPermanent("Wild Growth", playerA);
        Assert.assertNotNull("B's Mountain must be on the battlefield", mountain);
        Assert.assertNotNull("Wild Growth must be on A's battlefield", wildGrowth);
        Assert.assertEquals("Wild Growth must be attached to B's Mountain", mountain.getId(), wildGrowth.getAttachedTo());

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertHandCount(playerB, "Grizzly Bears", 0);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void cannotEnchantCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Wild Growth");

        checkPlayableAbility("no land", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Wild Growth", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Wild Growth", 1);
        assertPermanentCount(playerA, "Wild Growth", 0);
        assertGraveyardCount(playerA, "Wild Growth", 0);
    }

    @Test
    public void auraGoesToGraveyardWhenLandDestroyed() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Wild Growth");
        addCard(Zone.HAND, playerA, "Stone Rain");
        addCard(Zone.BATTLEFIELD, playerB, "Stomping Ground");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Stomping Ground");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("aura attached", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", 1);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Stone Rain", "Stomping Ground");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Stomping Ground", 0);
        assertGraveyardCount(playerB, "Stomping Ground", 1);
        assertPermanentCount(playerA, "Wild Growth", 0);
        assertGraveyardCount(playerA, "Wild Growth", 1);
        assertGraveyardCount(playerB, "Wild Growth", 0);
        assertGraveyardCount(playerA, "Stone Rain", 1);
    }

    @Test
    public void twoWildGrowthsAddTwoAdditionalGreen() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Wild Growth", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "R", 1);
        checkManaPool("green", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "G", 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Wild Growth", 2);
        Permanent mountain = getPermanent("Mountain", playerA);
        Assert.assertNotNull("Mountain must be on the battlefield", mountain);
        Assert.assertEquals("Both Wild Growths must be attached to Mountain", 2, mountain.getAttachments().size());
        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void landProducingNoManaDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Gaea's Cradle");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Wild Growth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "Gaea's Cradle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G} for each");
        checkManaPool("nothing produced", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "G", 0);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Wild Growth", 1);
        Permanent cradle = getPermanent("Gaea's Cradle", playerA);
        Permanent wildGrowth = getPermanent("Wild Growth", playerA);
        Assert.assertNotNull("Gaea's Cradle must be on the battlefield", cradle);
        Assert.assertNotNull("Wild Growth must be on the battlefield", wildGrowth);
        Assert.assertEquals("Wild Growth must be attached to Gaea's Cradle", cradle.getId(), wildGrowth.getAttachedTo());
        assertTappedCount("Gaea's Cradle", true, 1);
        assertTappedCount("Forest", true, 1);
    }
}
