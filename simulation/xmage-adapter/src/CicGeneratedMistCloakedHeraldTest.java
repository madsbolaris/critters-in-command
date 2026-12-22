package org.mage.test.cards.cic;

import java.util.Collections;
import java.util.UUID;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMistCloakedHeraldTest extends CardTestPlayerBase {

    private static final String HERALD = "Mist-Cloaked Herald";

    private static Permanent findPermanent(Game game, String name, UUID controllerId) {
        for (Permanent permanent : game.getBattlefield().getAllActivePermanents()) {
            if (permanent.getName().equals(name) && permanent.getControllerId().equals(controllerId)) {
                return permanent;
            }
        }
        return null;
    }

    @Test
    public void castsForOneBlue() {
        addCard(Zone.HAND, playerA, HERALD);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HERALD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HERALD, 1);
        assertHandCount(playerA, HERALD, 0);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void creatureCharacteristics() {
        addCard(Zone.BATTLEFIELD, playerA, HERALD);

        setStrictChooseMode(true);
        runCode("check characteristics", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent herald = findPermanent(game, HERALD, player.getId());
            Assert.assertNotNull("Herald must be on the battlefield", herald);
            Assert.assertEquals(Collections.singletonList(CardType.CREATURE), herald.getCardType(game));
            Assert.assertTrue("must be Merfolk", herald.getSubtype(game).contains(SubType.MERFOLK));
            Assert.assertTrue("must be Warrior", herald.getSubtype(game).contains(SubType.WARRIOR));
            Assert.assertEquals(2, herald.getSubtype(game).size());
            Assert.assertEquals(1, herald.getPower().getValue());
            Assert.assertEquals(1, herald.getToughness().getValue());
            Assert.assertTrue("must be blue", herald.getColor(game).isBlue());
            Assert.assertEquals("must be mono-blue", 1, herald.getColor(game).getColorCount());
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, HERALD, 1, 1);
    }

    @Test
    public void groundCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, HERALD);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        attack(1, playerA, HERALD);
        runCode("bears cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent herald = findPermanent(game, HERALD, playerA.getId());
            Permanent bears = findPermanent(game, "Grizzly Bears", playerB.getId());
            Assert.assertNotNull(herald);
            Assert.assertNotNull(bears);
            Assert.assertTrue("Herald must be attacking", herald.isAttacking());
            Assert.assertFalse("Grizzly Bears must not be able to block Herald", bears.canBlock(herald.getId(), game));
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, HERALD, 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void flyingOrReachCreatureCannotBlockIt() {
        addCard(Zone.BATTLEFIELD, playerA, HERALD);
        addCard(Zone.BATTLEFIELD, playerB, "Canopy Spider");
        addCard(Zone.BATTLEFIELD, playerB, "Storm Crow");

        setStrictChooseMode(true);
        attack(1, playerA, HERALD);
        runCode("flier and reach cannot block", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (info, player, game) -> {
            Permanent herald = findPermanent(game, HERALD, playerA.getId());
            Permanent spider = findPermanent(game, "Canopy Spider", playerB.getId());
            Permanent crow = findPermanent(game, "Storm Crow", playerB.getId());
            Assert.assertNotNull(herald);
            Assert.assertNotNull(spider);
            Assert.assertNotNull(crow);
            Assert.assertTrue("Herald must be attacking", herald.isAttacking());
            Assert.assertFalse("Canopy Spider (reach) must not be able to block Herald", spider.canBlock(herald.getId(), game));
            Assert.assertFalse("Storm Crow (flying) must not be able to block Herald", crow.canBlock(herald.getId(), game));
        });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertPermanentCount(playerA, HERALD, 1);
        assertPermanentCount(playerB, "Canopy Spider", 1);
        assertPermanentCount(playerB, "Storm Crow", 1);
    }

    @Test
    public void unblockedAttackDealsItsPower() {
        addCard(Zone.BATTLEFIELD, playerA, HERALD);

        setStrictChooseMode(true);
        attack(1, playerA, HERALD);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20 - 1);
        assertLife(playerA, 20);
        assertTappedCount(HERALD, true, 1);
    }

    @Test
    public void cannotAttackTheTurnItEnters() {
        addCard(Zone.HAND, playerA, HERALD);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);

        setStrictChooseMode(true);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, HERALD);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("summoning sick", 3, PhaseStep.DECLARE_ATTACKERS, playerA, (info, player, game) -> {
            Permanent herald = findPermanent(game, HERALD, playerA.getId());
            Assert.assertNotNull(herald);
            Assert.assertTrue("Herald must have summoning sickness", herald.hasSummoningSickness());
            Assert.assertFalse("Herald must not be able to attack", herald.canAttack(playerB.getId(), game));
        });

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HERALD, 1);
        assertTappedCount(HERALD, false, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void itCanStillBlock() {
        addCard(Zone.BATTLEFIELD, playerB, HERALD);
        addCard(Zone.BATTLEFIELD, playerA, "Memnite");

        setStrictChooseMode(true);
        attack(1, playerA, "Memnite");
        block(1, playerB, HERALD, "Memnite");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 20);
        assertPermanentCount(playerB, HERALD, 0);
        assertPermanentCount(playerA, "Memnite", 0);
        assertGraveyardCount(playerB, HERALD, 1);
        assertGraveyardCount(playerA, "Memnite", 1);
    }
}
