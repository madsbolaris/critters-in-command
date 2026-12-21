package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.players.Player;
import org.mage.test.player.TestPlayer;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;
import static org.junit.Assert.*;

public class CicGeneratedTalismanOfDominanceTest extends CardTestPlayerBase {
    private static final String SOURCE = "Talisman of Dominance";
    private static final String C = "{T}: Add {C}";
    private static final String U = "{T}: Add {U}";
    private static final String B = "{T}: Add {B}";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private void setup(Zone zone) {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
        addCard(zone, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void pools(Player player, int c, int u, int b) {
        assertManaPool(player, ManaType.COLORLESS, c);
        assertManaPool(player, ManaType.BLUE, u);
        assertManaPool(player, ManaType.BLACK, b);
        assertManaPool(player, ManaType.WHITE, 0);
        assertManaPool(player, ManaType.RED, 0);
        assertManaPool(player, ManaType.GREEN, 0);
    }

    private void result(int life, boolean tapped, int c, int u, int b) {
        assertPermanentCount(playerA, SOURCE, 1);
        assertTappedCount(SOURCE, tapped, 1);
        assertLife(playerA, life);
        assertLife(playerB, 20);
        pools(playerA, c, u, b);
        pools(playerB, 0, 0, 0);
    }

    private void unavailable(TestPlayer player, String reason) {
        checkPlayableAbility(reason + " colorless", 1, MAIN, player, C, false);
        checkPlayableAbility(reason + " blue", 1, MAIN, player, U, false);
        checkPlayableAbility(reason + " black", 1, MAIN, player, B, false);
    }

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

    @Test
    public void colorlessManaWithoutDamage() {
        setup(Zone.BATTLEFIELD);
        activateAbility(1, MAIN, playerA, C);
        execute();
        result(20, true, 1, 0, 0);
    }

    @Test
    public void blueManaWithImmediateDamage() {
        setup(Zone.BATTLEFIELD);
        activateAbility(1, MAIN, playerA, U);
        checkLife("damage with blue", 1, MAIN, playerA, 19);
        checkManaPool("blue immediately", 1, MAIN, playerA, "U", 1);
        execute();
        result(19, true, 0, 1, 0);
    }

    @Test
    public void blackManaWithImmediateDamage() {
        setup(Zone.BATTLEFIELD);
        activateAbility(1, MAIN, playerA, B);
        checkLife("damage with black", 1, MAIN, playerA, 19);
        checkManaPool("black immediately", 1, MAIN, playerA, "B", 1);
        execute();
        result(19, true, 0, 0, 1);
    }

    @Test
    public void tappedSourceCannotActivateAnyMode() {
        setup(Zone.BATTLEFIELD);
        activateAbility(1, MAIN, playerA, C);
        waitStackResolved(1, MAIN, playerA);
        unavailable(playerA, "tapped source");
        execute();
        result(20, true, 1, 0, 0);
    }

    @Test
    public void coloredManaAndDamageDoNotUseStack() {
        setup(Zone.BATTLEFIELD);
        activateAbility(1, MAIN, playerA, U);
        runCode("mana and damage resolved without the stack", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            assertTrue(game.getStack().isEmpty());
            assertEquals(19, game.getPlayer(playerA.getId()).getLife());
            assertEquals(1, game.getPlayer(playerA.getId()).getManaPool().getBlue());
        });
        execute();
        result(19, true, 0, 1, 0);
    }

    @Test
    public void opponentCannotActivateYourSource() {
        setup(Zone.BATTLEFIELD);
        unavailable(playerB, "opponent");
        execute();
        result(20, false, 0, 0, 0);
    }

    @Test
    public void castForTwoThenTapImmediately() {
        setup(Zone.HAND);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        checkPlayableAbility("castable for two generic", 1, MAIN, playerA,
                "Cast " + SOURCE, true);
        castSpell(1, MAIN, playerA, SOURCE);
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, U);
        execute();
        assertTappedCount("Wastes", true, 2);
        result(19, true, 0, 1, 0);
    }

    @Test
    public void realUntapAllowsSecondColoredActivation() {
        setup(Zone.BATTLEFIELD);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        activateAbility(1, MAIN, playerA, U);
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, "{T}: Add {U}");
        castSpell(1, MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, B);
        execute();
        assertGraveyardCount(playerA, "Twiddle", 1);
        // Talisman's {U} remains (Upwelling); the Island's {U} paid for Twiddle.
        result(18, true, 0, 1, 1);
    }

    @Test
    public void opponentOwnedSourceDamagesItsCurrentController() {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerB, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Steal Artifact");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        for (int i = 0; i < 4; i++) {
            activateAbility(1, MAIN, playerA, "{T}: Add {U}");
            waitStackResolved(1, MAIN, playerA);
        }
        castSpell(1, MAIN, playerA, "Steal Artifact", SOURCE);
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, U);
        execute();
        assertPermanentCount(playerA, SOURCE, 1);
        assertPermanentCount(playerB, SOURCE, 0);
        assertTappedCount(SOURCE, true, 1);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        pools(playerA, 0, 1, 0);
        pools(playerB, 0, 0, 0);
    }

    @Test
    public void artifactDestroyedLeavesNoManaAbility() {
        setup(Zone.BATTLEFIELD);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Shatter");
        activateAbility(1, MAIN, playerA, "{T}: Add {R}");
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, "{T}: Add {R}");
        waitStackResolved(1, MAIN, playerA);
        castSpell(1, MAIN, playerA, "Shatter", SOURCE);
        waitStackResolved(1, MAIN, playerA);
        unavailable(playerA, "destroyed source");
        execute();
        assertPermanentCount(playerA, SOURCE, 0);
        assertGraveyardCount(playerA, SOURCE, 1);
        assertGraveyardCount(playerA, "Shatter", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        pools(playerA, 0, 0, 0);
    }
}
