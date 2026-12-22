package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTritonShorestalkerTest extends CardTestPlayerBase {

    private static final String SHORESTALKER = "Triton Shorestalker";

    @Test
    public void castsForOneBlue() {
        addCard(Zone.HAND, playerA, SHORESTALKER);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, SHORESTALKER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        runCode("mana cost is {U}", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent permanent = getPermanent(SHORESTALKER, playerA);
            Assert.assertNotNull("Triton Shorestalker must be on the battlefield", permanent);
            Assert.assertEquals("mana cost must be {U}", "{U}", permanent.getManaCost().getText());
            Assert.assertEquals("mana value must be 1", 1, permanent.getManaValue());
        });

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SHORESTALKER, 1);
        assertHandCount(playerA, SHORESTALKER, 0);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void creatureCharacteristics() {
        addCard(Zone.BATTLEFIELD, playerA, SHORESTALKER);

        runCode("characteristics", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent permanent = getPermanent(SHORESTALKER, playerA);
            Assert.assertNotNull("Triton Shorestalker must be on the battlefield", permanent);
            Assert.assertEquals("must have exactly one card type", 1, permanent.getCardType(game).size());
            Assert.assertTrue("must be a creature", permanent.getCardType(game).contains(CardType.CREATURE));
            Assert.assertTrue("must be a Merfolk", permanent.getSubtype(game).contains(SubType.MERFOLK));
            Assert.assertTrue("must be a Rogue", permanent.getSubtype(game).contains(SubType.ROGUE));
            Assert.assertEquals("power must be 1", 1, permanent.getPower().getValue());
            Assert.assertEquals("toughness must be 1", 1, permanent.getToughness().getValue());
            Assert.assertTrue("must be blue", permanent.getColor(game).isBlue());
            Assert.assertFalse("must not be white", permanent.getColor(game).isWhite());
            Assert.assertFalse("must not be black", permanent.getColor(game).isBlack());
            Assert.assertFalse("must not be red", permanent.getColor(game).isRed());
            Assert.assertFalse("must not be green", permanent.getColor(game).isGreen());
        });

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, SHORESTALKER, 1, 1);
    }

    @Test
    public void groundCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, SHORESTALKER);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        attack(1, playerA, SHORESTALKER);

        runCode("bears cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent attacker = getPermanent(SHORESTALKER, playerA);
            Permanent bears = getPermanent("Grizzly Bears", playerB);
            Assert.assertNotNull(attacker);
            Assert.assertNotNull(bears);
            Assert.assertTrue("Triton Shorestalker must be attacking", attacker.isAttacking());
            Assert.assertFalse("Grizzly Bears must not be able to block Triton Shorestalker",
                    bears.canBlock(attacker.getId(), game));
        });

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, SHORESTALKER, 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void flyingOrReachCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, SHORESTALKER);
        addCard(Zone.BATTLEFIELD, playerB, "Canopy Spider");
        addCard(Zone.BATTLEFIELD, playerB, "Storm Crow");

        attack(1, playerA, SHORESTALKER);

        runCode("reach and flying cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent attacker = getPermanent(SHORESTALKER, playerA);
            Permanent spider = getPermanent("Canopy Spider", playerB);
            Permanent crow = getPermanent("Storm Crow", playerB);
            Assert.assertNotNull(attacker);
            Assert.assertNotNull(spider);
            Assert.assertNotNull(crow);
            Assert.assertTrue("Triton Shorestalker must be attacking", attacker.isAttacking());
            Assert.assertFalse("Canopy Spider (reach) must not be able to block Triton Shorestalker",
                    spider.canBlock(attacker.getId(), game));
            Assert.assertFalse("Storm Crow (flying) must not be able to block Triton Shorestalker",
                    crow.canBlock(attacker.getId(), game));
        });

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, SHORESTALKER, 1);
        assertPermanentCount(playerB, "Canopy Spider", 1);
        assertPermanentCount(playerB, "Storm Crow", 1);
    }

    @Test
    public void unblockedAttackDealsItsPower() {
        addCard(Zone.BATTLEFIELD, playerA, SHORESTALKER);

        attack(1, playerA, SHORESTALKER);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertLife(playerA, 20);
        assertTappedCount(SHORESTALKER, true, 1);
    }

    @Test
    public void cannotAttackTheTurnItEnters() {
        addCard(Zone.HAND, playerA, SHORESTALKER);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, SHORESTALKER);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        runCode("summoning sick", 3, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent permanent = getPermanent(SHORESTALKER, playerA);
            Assert.assertNotNull("Triton Shorestalker must be on the battlefield", permanent);
            Assert.assertTrue("must have summoning sickness", permanent.hasSummoningSickness());
            Assert.assertFalse("must not be able to attack the turn it enters",
                    permanent.canAttack(playerB.getId(), game));
        });

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SHORESTALKER, 1);
        assertTappedCount(SHORESTALKER, false, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void itCanStillBlock() {
        addCard(Zone.BATTLEFIELD, playerB, SHORESTALKER);
        addCard(Zone.BATTLEFIELD, playerA, "Memnite");

        attack(1, playerA, "Memnite");
        block(1, playerB, SHORESTALKER, "Memnite");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Memnite", 0);
        assertGraveyardCount(playerA, "Memnite", 1);
        assertPermanentCount(playerB, SHORESTALKER, 0);
        assertGraveyardCount(playerB, SHORESTALKER, 1);
    }
}
