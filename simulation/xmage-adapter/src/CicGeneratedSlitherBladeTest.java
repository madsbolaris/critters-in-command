package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSlitherBladeTest extends CardTestPlayerBase {

    @Test
    public void castsForOneBlue() {
        addCard(Zone.HAND, playerA, "Slither Blade");
        addCard(Zone.BATTLEFIELD, playerA, "Island");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Slither Blade");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Slither Blade", 1);
        assertHandCount(playerA, "Slither Blade", 0);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void creatureCharacteristics() {
        addCard(Zone.BATTLEFIELD, playerA, "Slither Blade");

        setStrictChooseMode(true);
        runCode("check characteristics", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent blade = getPermanent("Slither Blade", playerA);
            Assert.assertNotNull("Slither Blade must be on the battlefield", blade);
            Assert.assertEquals("only one card type", 1, blade.getCardType(game).size());
            Assert.assertTrue("must be a creature", blade.getCardType(game).contains(CardType.CREATURE));
            Assert.assertTrue("must be a Snake", blade.getSubtype(game).contains(SubType.SNAKE));
            Assert.assertTrue("must be a Rogue", blade.getSubtype(game).contains(SubType.ROGUE));
            Assert.assertEquals("power", 1, blade.getPower().getValue());
            Assert.assertEquals("toughness", 2, blade.getToughness().getValue());
            Assert.assertTrue("must be blue", blade.getColor(game).isBlue());
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Slither Blade", 1, 2);
    }

    @Test
    public void groundCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, "Slither Blade");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        attack(1, playerA, "Slither Blade");
        runCode("bears cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent blade = getPermanent("Slither Blade", playerA);
            Permanent bears = getPermanent("Grizzly Bears", playerB);
            Assert.assertNotNull(blade);
            Assert.assertNotNull(bears);
            Assert.assertFalse("Grizzly Bears must not be able to block Slither Blade",
                    bears.canBlock(blade.getId(), game));
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, "Slither Blade", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void flyingOrReachCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, "Slither Blade");
        addCard(Zone.BATTLEFIELD, playerB, "Canopy Spider");
        addCard(Zone.BATTLEFIELD, playerB, "Storm Crow");

        setStrictChooseMode(true);
        attack(1, playerA, "Slither Blade");
        runCode("flier and reach cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent blade = getPermanent("Slither Blade", playerA);
            Permanent spider = getPermanent("Canopy Spider", playerB);
            Permanent crow = getPermanent("Storm Crow", playerB);
            Assert.assertNotNull(blade);
            Assert.assertNotNull(spider);
            Assert.assertNotNull(crow);
            Assert.assertFalse("Canopy Spider (reach) must not be able to block Slither Blade",
                    spider.canBlock(blade.getId(), game));
            Assert.assertFalse("Storm Crow (flying) must not be able to block Slither Blade",
                    crow.canBlock(blade.getId(), game));
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, "Slither Blade", 1);
        assertPermanentCount(playerB, "Canopy Spider", 1);
        assertPermanentCount(playerB, "Storm Crow", 1);
    }

    @Test
    public void unblockedAttackDealsItsPower() {
        addCard(Zone.BATTLEFIELD, playerA, "Slither Blade");

        setStrictChooseMode(true);
        attack(1, playerA, "Slither Blade");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertLife(playerA, 20);
        assertTappedCount("Slither Blade", true, 1);
    }

    @Test
    public void cannotAttackTheTurnItEnters() {
        addCard(Zone.HAND, playerA, "Slither Blade");
        addCard(Zone.BATTLEFIELD, playerA, "Island");

        setStrictChooseMode(true);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Slither Blade");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("summoning sick", 3, PhaseStep.DECLARE_ATTACKERS, playerA, (info, player, game) -> {
            Permanent blade = getPermanent("Slither Blade", playerA);
            Assert.assertNotNull(blade);
            Assert.assertTrue("must have summoning sickness", blade.hasSummoningSickness());
            Assert.assertFalse("must not be able to attack the turn it enters",
                    blade.canAttack(playerB.getId(), game));
        });

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Slither Blade", 1);
        assertTappedCount("Slither Blade", false, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void itCanStillBlock() {
        addCard(Zone.BATTLEFIELD, playerA, "Memnite");
        addCard(Zone.BATTLEFIELD, playerB, "Slither Blade");

        setStrictChooseMode(true);
        attack(1, playerA, "Memnite");
        block(1, playerB, "Slither Blade", "Memnite");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20);
        assertGraveyardCount(playerA, "Memnite", 1);
        assertPermanentCount(playerB, "Slither Blade", 1);
    }
}
