package org.mage.test.cards.cic;

import mage.abilities.keyword.FlyingAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;
import static org.junit.Assert.*;

public class CicGeneratedOrnithopterTest extends CardTestPlayerBase {
    private static final String SOURCE = "Ornithopter";

    private Game observedGame(Object first, Object second, Object third) {
        if (first instanceof Game) {
            return (Game) first;
        }
        if (second instanceof Game) {
            return (Game) second;
        }
        assertTrue("payload must supply the live game", third instanceof Game);
        return (Game) third;
    }

    private void lives() {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
    }

    @Test
    public void castsForZeroWithNoMana() {
        lives();
        addCard(Zone.HAND, playerA, SOURCE);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, SOURCE, 1);
        assertHandCount(playerA, SOURCE, 0);
        assertLife(playerA, 20);
    }

    @Test
    public void artifactCreatureThopterZeroTwo() {
        lives();
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        runCode("live characteristics", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertNotNull(permanent);
            assertTrue(permanent.getCardType(game).contains(CardType.ARTIFACT));
            assertTrue(permanent.getCardType(game).contains(CardType.CREATURE));
            assertEquals(2, permanent.getCardType(game).size());
            assertTrue(permanent.hasSubtype(SubType.THOPTER, game));
            assertTrue(permanent.getColor(game).isColorless());
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPowerToughness(playerA, SOURCE, 0, 2);
    }

    @Test
    public void hasFlyingKeyword() {
        lives();
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertAbility(playerA, SOURCE, FlyingAbility.getInstance(), true);
    }

    @Test
    public void groundCreatureCannotBlockIt() {
        lives();
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        attack(1, playerA, SOURCE);
        runCode("bears cannot block a flyer", 1, PhaseStep.DECLARE_BLOCKERS, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent thopter = getPermanent(SOURCE, playerA);
            Permanent bears = getPermanent("Grizzly Bears", playerB);
            assertFalse(bears.canBlock(thopter.getId(), game));
        });
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, SOURCE, 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertTapped("Grizzly Bears", false);
        assertLife(playerB, 20);
    }

    @Test
    public void reachCreatureCanBlockIt() {
        lives();
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerB, "Canopy Spider");
        attack(1, playerA, SOURCE);
        block(1, playerB, "Canopy Spider", SOURCE);
        runCode("thopter survives 1 damage", 1, PhaseStep.COMBAT_DAMAGE, playerA, (a, b, c) -> {
            Permanent thopter = getPermanent(SOURCE, playerA);
            assertNotNull(thopter);
            assertEquals(1, thopter.getDamage());
        });
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        assertPermanentCount(playerA, SOURCE, 1);
        assertPermanentCount(playerB, "Canopy Spider", 1);
        assertLife(playerB, 20);
    }

    @Test
    public void cannotAttackTheTurnItEnters() {
        lives();
        addCard(Zone.HAND, playerA, SOURCE);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("summoning sick", 3, PhaseStep.BEGIN_COMBAT, playerA, (a, b, c) -> {
            Permanent thopter = getPermanent(SOURCE, playerA);
            assertNotNull(thopter);
            assertTrue(thopter.hasSummoningSickness());
        });
        setStopAt(3, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, SOURCE, 1);
        assertTapped(SOURCE, false);
        assertLife(playerB, 20);
    }

    @Test
    public void unblockedAttackDealsNoDamage() {
        lives();
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        attack(1, playerA, SOURCE);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertTapped(SOURCE, true);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
