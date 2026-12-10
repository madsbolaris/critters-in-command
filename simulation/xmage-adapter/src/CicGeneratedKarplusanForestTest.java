package org.mage.test.cards.cic;

import java.util.UUID;
import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;
import static org.junit.Assert.*;

public class CicGeneratedKarplusanForestTest extends CardTestPlayerBase {
    private static final String SOURCE = "Karplusan Forest";
    private static final String C = "{T}: Add {C}";
    private static final String R = "{T}: Add {R}";
    private static final String G = "{T}: Add {G}";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private void setup(boolean sourceInHand) {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
        addCard(sourceInHand ? Zone.HAND : Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void activate(String mode) {
        activateAbility(1, MAIN, playerA, mode);
    }

    private void pools(Player player, int c, int r, int g, int w, int u) {
        assertManaPool(player, ManaType.COLORLESS, c);
        assertManaPool(player, ManaType.RED, r);
        assertManaPool(player, ManaType.GREEN, g);
        assertManaPool(player, ManaType.WHITE, w);
        assertManaPool(player, ManaType.BLUE, u);
        assertManaPool(player, ManaType.BLACK, 0);
    }

    private void result(int life, boolean tapped, int c, int r, int g, int w) {
        assertPermanentCount(playerA, SOURCE, 1);
        assertTappedCount(SOURCE, tapped, 1);
        assertLife(playerA, life);
        assertLife(playerB, 20);
        pools(playerA, c, r, g, w, 0);
        pools(playerB, 0, 0, 0, 0, 0);
    }

    private void unavailable(boolean opponent) {
        checkPlayableAbility("colorless tap unavailable", 1, MAIN,
                opponent ? playerB : playerA, C, false);
        checkPlayableAbility("red tap unavailable", 1, MAIN,
                opponent ? playerB : playerA, R, false);
        checkPlayableAbility("green tap unavailable", 1, MAIN,
                opponent ? playerB : playerA, G, false);
    }

    private void twiddle() {
        activateAbility(1, MAIN, playerA, "{T}: Add {U}");
        castSpell(1, MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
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

    private void checkAnimated() {
        runCode("live animated land types", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertNotNull(permanent);
            assertTrue(permanent.getCardType(game).contains(CardType.LAND));
            assertTrue(permanent.getCardType(game).contains(CardType.CREATURE));
        });
    }

    private void zeroFixture() {
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("actual zero before Forest activation", 1, MAIN, playerA, 0);
        checkManaPool("Confluence produced white", 1, MAIN, playerA, "W", 1);
    }

    private void humble() {
        // A's zero-cost spell opens a priority window for B. A waits for
        // that stack, including B's responding Humble, before inspecting the land.
        addCard(Zone.HAND, playerA, "Memnite");
        castSpell(1, MAIN, playerA, "Memnite");
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerB, "{T}: Add {W}");
        activateAbility(1, MAIN, playerB, "{T}: Add {W}");
        castSpell(1, MAIN, playerB, "Humble", SOURCE);
        waitStackResolved(1, MAIN, playerB);
    }

    @Test
    public void colorlessManaWithoutDamage() {
        setup(false);
        activate(C);
        execute();
        result(20, true, 1, 0, 0, 0);
    }

    @Test
    public void redManaWithImmediateDamage() {
        setup(false);
        activate(R);
        checkLife("damage resolved with red mana", 1, MAIN, playerA, 19);
        checkManaPool("red resolved immediately", 1, MAIN, playerA, "R", 1);
        execute();
        result(19, true, 0, 1, 0, 0);
    }

    @Test
    public void greenManaWithImmediateDamage() {
        setup(false);
        activate(G);
        checkLife("damage resolved with green mana", 1, MAIN, playerA, 19);
        checkManaPool("green resolved immediately", 1, MAIN, playerA, "G", 1);
        execute();
        result(19, true, 0, 0, 1, 0);
    }

    @Test
    public void tappedSourceCannotActivateAnyMode() {
        setup(false);
        activate(C);
        unavailable(false);
        execute();
        result(20, true, 1, 0, 0, 0);
    }

    @Test
    public void twiddleTapProducesNoManaOrDamage() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        twiddle();
        execute();
        result(20, true, 0, 0, 0, 0);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void coloredManaAndDamageDoNotUseStack() {
        setup(false);
        activate(R);
        runCode("mana and damage are one immediate resolution", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            assertEquals(19, game.getPlayer(playerA.getId()).getLife());
            pools(playerA, 0, 1, 0, 0, 0);
            assertTrue("no damage trigger or mana ability on stack", game.getStack().isEmpty());
            assertTrue(getPermanent(SOURCE, playerA).isTapped());
        });
        execute();
        result(19, true, 0, 1, 0, 0);
    }

    @Test
    public void opponentCannotActivateYourSource() {
        setup(false);
        unavailable(true);
        execute();
        result(20, false, 0, 0, 0, 0);
    }

    @Test
    public void pithingNeedleExemptsAllThreeManaAbilities() {
        setup(false);
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Twiddle", 2);
        activateAbility(1, MAIN, playerA, "{T}: Add {W}");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, SOURCE);
        waitStackResolved(1, MAIN, playerA);
        activate(C);
        twiddle();
        activate(R);
        checkLife("first colored activation under Needle", 1, MAIN, playerA, 19);
        twiddle();
        activate(G);
        execute();
        result(18, true, 1, 1, 1, 0);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertGraveyardCount(playerA, "Twiddle", 2);
        assertTappedCount("Island", true, 2);
        assertTappedCount("Plains", true, 1);
    }

    @Test
    public void lifePaymentProhibitionDoesNotProhibitDamageMode() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        activate(R);
        execute();
        result(19, true, 0, 1, 0, 0);
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
    }

    @Test
    public void redDamageCanBePreventedWithoutPreventingMana() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        activate(R);
        execute();
        result(20, true, 0, 1, 0, 0);
        assertPermanentCount(playerA, "Urza's Armor", 1);
    }

    @Test
    public void greenDamageCanBePreventedWithoutPreventingMana() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        activate(G);
        execute();
        result(20, true, 0, 0, 1, 0);
        assertPermanentCount(playerA, "Urza's Armor", 1);
    }

    @Test
    public void oneLifeCanActivateColoredManaWithPlatinumAngel() {
        setup(false);
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        activate(R);
        execute();
        result(0, true, 0, 1, 0, 0);
        assertPermanentCount(playerA, "Platinum Angel", 1);
    }

    @Test
    public void zeroLifeCanActivateRedManaWithPlatinumAngel() {
        setup(false);
        zeroFixture();
        activate(R);
        execute();
        result(-1, true, 0, 1, 0, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount("Mana Confluence", true, 1);
    }

    @Test
    public void zeroLifeCanActivateColorlessWithoutDamage() {
        setup(false);
        zeroFixture();
        activate(C);
        execute();
        result(0, true, 1, 0, 0, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount("Mana Confluence", true, 1);
    }

    @Test
    public void negativeLifeCanActivateColorlessWithoutDamage() {
        setup(false);
        zeroFixture();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        activate(R);
        checkLife("negative before untapping", 1, MAIN, playerA, -1);
        twiddle();
        checkLife("negative before colorless activation", 1, MAIN, playerA, -1);
        activate(C);
        execute();
        result(-1, true, 1, 1, 0, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void newlyPlayedAnimatedLandCannotPayTapSymbolCosts() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        playLand(1, MAIN, playerA, SOURCE);
        checkAnimated();
        unavailable(false);
        execute();
        result(20, false, 0, 0, 0, 0);
        assertPowerToughness(playerA, SOURCE, 2, 2);
        assertHandCount(playerA, SOURCE, 0);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
    }

    @Test
    public void hasteAllowsNewlyPlayedAnimatedLandMana() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        playLand(1, MAIN, playerA, SOURCE);
        checkAnimated();
        activate(G);
        execute();
        result(19, true, 0, 0, 1, 0);
        assertPowerToughness(playerA, SOURCE, 2, 2);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertPermanentCount(playerA, "Fervor", 1);
    }

    @Test
    public void removedAbilitiesPreventAllThreeManaModes() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        humble();
        checkAnimated();
        unavailable(false);
        execute();
        result(20, false, 0, 0, 0, 0);
        assertPowerToughness(playerA, SOURCE, 0, 1);
        assertGraveyardCount(playerB, "Humble", 1);
        assertTappedCount("Plains", true, 2);
        assertPermanentCount(playerA, "Memnite", 1);
    }

    @Test
    public void zoneReentryRestoresPrintedManaAbilities() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Momentary Blink");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        final UUID[] oldId = new UUID[1];
        final int[] oldCounter = new int[1];
        humble();
        unavailable(false);
        checkPT("Humble applies before Blink", 1, MAIN, playerA, SOURCE, 0, 1);
        runCode("capture pre-Blink object", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertNotNull(permanent);
            oldId[0] = permanent.getId();
            oldCounter[0] = permanent.getZoneChangeCounter(game);
            assertFalse(permanent.isTapped());
        });
        activateAbility(1, MAIN, playerA, "{T}: Add {W}");
        activateAbility(1, MAIN, playerA, "{T}: Add {W}");
        castSpell(1, MAIN, playerA, "Momentary Blink", SOURCE);
        waitStackResolved(1, MAIN, playerA);
        runCode("returned land is a new zone object", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertNotNull(oldId[0]);
            assertNotNull(permanent);
            assertTrue(!oldId[0].equals(permanent.getId())
                    || permanent.getZoneChangeCounter(game) > oldCounter[0]);
            assertTrue(permanent.getCardType(game).contains(CardType.CREATURE));
            assertTrue(permanent.getCardType(game).contains(CardType.LAND));
            assertFalse(permanent.isTapped());
        });
        checkPlayableAbility("returned red ability usable with haste", 1, MAIN, playerA, R, true);
        activate(R);
        execute();
        result(19, true, 0, 1, 0, 0);
        assertPowerToughness(playerA, SOURCE, 2, 2);
        assertPermanentCount(playerA, "Fervor", 1);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertGraveyardCount(playerA, "Momentary Blink", 1);
        assertGraveyardCount(playerB, "Humble", 1);
        assertTappedCount("Plains", true, 4);
        assertPermanentCount(playerA, "Memnite", 1);
    }

    @Test
    public void manaAndDamageRemainAfterSourceDeparts() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 3);
        // Stone Rain is a sorcery: Orrery permits B to respond during A's turn.
        addCard(Zone.BATTLEFIELD, playerB, "Vedalken Orrery");
        addCard(Zone.HAND, playerB, "Stone Rain");
        addCard(Zone.HAND, playerA, "Memnite");
        activate(R);
        checkLife("damage before destruction", 1, MAIN, playerA, 19);
        checkManaPool("mana before destruction", 1, MAIN, playerA, "R", 1);
        castSpell(1, MAIN, playerA, "Memnite");
        waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerB, "{T}: Add {R}");
        activateAbility(1, MAIN, playerB, "{T}: Add {R}");
        activateAbility(1, MAIN, playerB, "{T}: Add {R}");
        castSpell(1, MAIN, playerB, "Stone Rain", SOURCE);
        waitStackResolved(1, MAIN, playerB);
        unavailable(false);
        execute();
        assertPermanentCount(playerA, SOURCE, 0);
        assertPermanentCount(playerB, SOURCE, 0);
        assertGraveyardCount(playerA, SOURCE, 1);
        assertGraveyardCount(playerB, "Stone Rain", 1);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        pools(playerA, 0, 1, 0, 0, 0);
        pools(playerB, 0, 0, 0, 0, 0);
        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerB, "Vedalken Orrery", 1);
        assertTappedCount("Mountain", true, 3);
    }

    @Test
    public void opponentOwnedSourceDamagesItsCurrentController() {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        addCard(Zone.BATTLEFIELD, playerB, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Annex");
        for (int i = 0; i < 4; i++) {
            activateAbility(1, MAIN, playerA, "{T}: Add {U}");
        }
        castSpell(1, MAIN, playerA, "Annex", SOURCE);
        waitStackResolved(1, MAIN, playerA);
        runCode("Annex changes controller but not owner", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertNotNull(permanent);
            assertEquals(playerB.getId(), permanent.getOwnerId());
            assertEquals(playerA.getId(), game.getControllerId(permanent.getId()));
            assertFalse(permanent.isTapped());
        });
        activate(G);
        runCode("owner remains B after activation", 1, MAIN, playerA, (a, b, c) -> {
            Game game = observedGame(a, b, c);
            Permanent permanent = getPermanent(SOURCE, playerA);
            assertEquals(playerB.getId(), permanent.getOwnerId());
            assertEquals(playerA.getId(), game.getControllerId(permanent.getId()));
        });
        execute();
        result(19, true, 0, 0, 1, 0);
        assertPermanentCount(playerB, SOURCE, 0);
        assertPermanentCount(playerA, "Annex", 1);
        assertEquals(playerB.getId(), getPermanent(SOURCE, playerA).getOwnerId());
        assertTappedCount("Island", true, 4);
    }

    @Test
    public void realUntapAllowsSecondColoredActivation() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        activate(R);
        checkLife("first colored damage", 1, MAIN, playerA, 19);
        checkManaPool("first colored mana retained", 1, MAIN, playerA, "R", 1);
        twiddle();
        runCode("Twiddle really untapped the land", 1, MAIN, playerA, (a, b, c) -> {
            assertFalse(getPermanent(SOURCE, playerA).isTapped());
        });
        activate(G);
        checkLife("second colored damage", 1, MAIN, playerA, 18);
        execute();
        result(18, true, 0, 1, 1, 0);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount("Island", true, 1);
    }
}
