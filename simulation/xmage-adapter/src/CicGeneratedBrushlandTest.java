package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBrushlandTest extends CardTestPlayerBase {

    private static final String SOURCE = "Brushland";
    private static final String MODE_C = "{T}: Add {C}";
    private static final String MODE_G = "{T}: Add {G}";
    private static final String MODE_W = "{T}: Add {W}";

    private void baseLife() {
        setLife(playerA, 20);
        setLife(playerB, 20);
        setStrictChooseMode(true);
    }

    private void assertPool(Player player, int c, int w, int g, int u) {
        assertManaPool(player, ManaType.COLORLESS, c);
        assertManaPool(player, ManaType.WHITE, w);
        assertManaPool(player, ManaType.GREEN, g);
        assertManaPool(player, ManaType.BLUE, u);
        assertManaPool(player, ManaType.BLACK, 0);
        assertManaPool(player, ManaType.RED, 0);
    }

    private void checkAllModes(String prefix, int turn, PhaseStep step, Boolean mustHave) {
        checkPlayableAbility(prefix + " C", turn, step, playerA, MODE_C, mustHave);
        checkPlayableAbility(prefix + " G", turn, step, playerA, MODE_G, mustHave);
        checkPlayableAbility(prefix + " W", turn, step, playerA, MODE_W, mustHave);
    }

    private void zeroLifeFixture() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setLife(playerA, 20);
        setLife(playerB, 20);
        setLife(playerA, 1);
        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "Blue");
        checkLife("zero life reached", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        checkPermanentTapped("source ready at zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);
    }

    @Test
    public void colorlessManaWithoutDamage() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C);
        checkManaPool("colorless in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkLife("no damage in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 1, 0, 0, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void whiteManaWithImmediateDamage() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkManaPool("white in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        checkLife("damage in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void greenManaWithImmediateDamage() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);
        checkManaPool("green in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkLife("damage in phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 0, 1, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedSourceCannotActivateAnyMode() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C);
        checkPermanentTapped("source tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, true, 1);
        checkAllModes("tapped unavailable", 1, PhaseStep.PRECOMBAT_MAIN, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 1, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void twiddleTapProducesNoManaOrDamage() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Twiddle");
        baseLife();

        checkPermanentTapped("source initially untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkLife("no tap damage", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertPool(playerA, 0, 0, 0, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void coloredManaAndDamageDoNotUseStack() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        runCode("immediate resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Assert.assertEquals("damage already dealt", 19, player.getLife());
            Assert.assertTrue("mana ability must not use the stack", game.getStack().isEmpty());
        });
        checkManaPool("white already in pool", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourSource() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        baseLife();

        checkPlayableAbility("B no C", 1, PhaseStep.PRECOMBAT_MAIN, playerB, MODE_C, false);
        checkPlayableAbility("B no G", 1, PhaseStep.PRECOMBAT_MAIN, playerB, MODE_G, false);
        checkPlayableAbility("B no W", 1, PhaseStep.PRECOMBAT_MAIN, playerB, MODE_W, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, SOURCE, 1);
        assertTappedCount(SOURCE, false, 1);
        assertPool(playerA, 0, 0, 0, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleExemptsAllThreeManaAbilities() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerA, "Twiddle", 2);
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkPermanentTapped("source untouched by plains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);
        checkLife("plains no damage", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, SOURCE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle in play", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle", 1);
        checkPermanentTapped("source untapped before modes", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertGraveyardCount(playerA, "Twiddle", 2);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 1, 1, 1, 0);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void lifePaymentProhibitionDoesNotProhibitDamageMode() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        baseLife();

        checkPlayableAbility("white playable under Angel", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("damage dealt under Angel", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void whiteDamageCanBePreventedWithoutPreventingMana() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkManaPool("white produced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        checkLife("damage prevented", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void greenDamageCanBePreventedWithoutPreventingMana() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);
        checkManaPool("green produced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkLife("damage prevented", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 0, 1, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void oneLifeCanActivateColoredManaWithPlatinumAngel() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();
        setLife(playerA, 1);

        checkLife("starts at one", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 1);
        checkPlayableAbility("white playable at one", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("reduced to zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        checkPlayerInGame("still in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, true);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 0);
        assertLife(playerB, 20);
        Assert.assertTrue("player A must remain in the game", playerA.isInGame());
    }

    @Test
    public void zeroLifeCanActivateRedManaWithPlatinumAngel() {
        zeroLifeFixture();

        checkPlayableAbility("white playable at zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("negative life", 1, PhaseStep.PRECOMBAT_MAIN, playerA, -1);
        checkPlayerInGame("still in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, true);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 1);
        assertLife(playerA, -1);
        assertLife(playerB, 20);
        Assert.assertTrue("player A must remain in the game", playerA.isInGame());
    }

    @Test
    public void zeroLifeCanActivateColorlessWithoutDamage() {
        zeroLifeFixture();

        checkPlayableAbility("colorless playable at zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C);
        checkLife("still zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 1, 0, 0, 1);
        assertLife(playerA, 0);
        assertLife(playerB, 20);
        Assert.assertTrue("player A must remain in the game", playerA.isInGame());
    }

    @Test
    public void negativeLifeCanActivateColorlessWithoutDamage() {
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        zeroLifeFixture();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("negative life", 1, PhaseStep.PRECOMBAT_MAIN, playerA, -1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("source untapped by Twiddle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);
        checkPlayableAbility("colorless playable at negative", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_C);
        checkLife("still negative", 1, PhaseStep.PRECOMBAT_MAIN, playerA, -1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 1, 1, 0, 1);
        assertLife(playerA, -1);
        assertLife(playerB, 20);
        Assert.assertTrue("player A must remain in the game", playerA.isInGame());
    }

    @Test
    public void newlyPlayedAnimatedLandCannotPayTapSymbolCosts() {
        addCard(Zone.HAND, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        baseLife();

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE);
        checkPermanentCount("source played", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, 1);
        runCode("animated and sick", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(SOURCE, playerA);
            Assert.assertTrue("must be a creature", p.isCreature(game));
            Assert.assertTrue("must still be a land", p.isLand(game));
            Assert.assertTrue("must have summoning sickness", p.hasSummoningSickness());
        });
        checkAllModes("sick unavailable", 1, PhaseStep.PRECOMBAT_MAIN, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, SOURCE, 1);
        assertHandCount(playerA, SOURCE, 0);
        Permanent source = getPermanent(SOURCE, playerA);
        Assert.assertTrue(source.isCreature(currentGame));
        Assert.assertTrue(source.isLand(currentGame));
        assertTappedCount(SOURCE, false, 1);
        assertPool(playerA, 0, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void hasteAllowsNewlyPlayedAnimatedLandMana() {
        addCard(Zone.HAND, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        baseLife();

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE);
        runCode("animated new land", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(SOURCE, playerA);
            Assert.assertTrue("must be a creature", p.isCreature(game));
            Assert.assertTrue("must still be a land", p.isLand(game));
        });
        checkPlayableAbility("green playable with haste", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);
        checkLife("damage dealt", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Permanent source = getPermanent(SOURCE, playerA);
        Assert.assertTrue(source.isCreature(currentGame));
        Assert.assertTrue(source.isLand(currentGame));
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 0, 1, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void removedAbilitiesPreventAllThreeManaModes() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        baseLife();

        checkAllModes("ready before Humble", 1, PhaseStep.PRECOMBAT_MAIN, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Humble", SOURCE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        checkPT("humbled", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, 0, 1);
        checkAllModes("humbled unavailable", 1, PhaseStep.POSTCOMBAT_MAIN, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Humble", 1);
        assertPermanentCount(playerA, SOURCE, 1);
        assertPowerToughness(playerA, SOURCE, 0, 1);
        Permanent source = getPermanent(SOURCE, playerA);
        Assert.assertTrue(source.isCreature(currentGame));
        Assert.assertTrue(source.isLand(currentGame));
        assertTappedCount(SOURCE, false, 1);
        assertPool(playerA, 0, 0, 0, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void zoneReentryRestoresPrintedManaAbilities() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Momentary Blink");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        baseLife();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Humble", SOURCE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        final int[] before = new int[1];
        checkPT("humbled", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, 0, 1);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, MODE_W);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, MODE_W);
        checkPermanentTapped("humbled source untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, false, 1);
        checkAllModes("humbled unavailable", 1, PhaseStep.POSTCOMBAT_MAIN, false);
        runCode("capture old object", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(SOURCE, playerA);
            before[0] = p.getZoneChangeCounter(game);
        });

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Momentary Blink", SOURCE);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        runCode("new object", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(SOURCE, playerA);
            Assert.assertTrue("source must be a new zone object", p.getZoneChangeCounter(game) > before[0]);
            Assert.assertTrue("returned land is animated", p.isCreature(game));
            Assert.assertTrue("returned land is still a land", p.isLand(game));
        });
        checkPT("Humble gone, Nature's Revolt 2/2", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, 2, 2);
        checkPlayableAbility("white restored", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, MODE_W, true);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, MODE_W);
        checkLife("restored damage", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, 19);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Momentary Blink", 1);
        assertPermanentCount(playerA, SOURCE, 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void manaAndDamageRemainAfterSourceDeparts() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 3);
        addCard(Zone.HAND, playerB, "Stone Rain");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("damage dealt", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        checkManaPool("white produced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Stone Rain", SOURCE);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        checkPermanentCount("source gone", 2, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, 0);
        checkGraveyardCount("source in graveyard", 2, PhaseStep.POSTCOMBAT_MAIN, playerA, SOURCE, 1);
        checkAllModes("departed unavailable", 2, PhaseStep.POSTCOMBAT_MAIN, false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOURCE, 0);
        assertGraveyardCount(playerA, SOURCE, 1);
        assertGraveyardCount(playerB, "Stone Rain", 1);
        assertPool(playerA, 0, 1, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentOwnedSourceDamagesItsCurrentController() {
        addCard(Zone.BATTLEFIELD, playerB, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Annex");
        baseLife();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Annex", SOURCE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("control changed not owner", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(SOURCE, playerA);
            Assert.assertEquals("owner stays B", playerB.getId(), p.getOwnerId());
            Assert.assertEquals("controller is A", playerA.getId(), p.getControllerId());
            Assert.assertEquals("game controller is A", playerA.getId(), game.getControllerId(p.getId()));
        });
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);
        checkLife("A damaged", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        checkLife("B undamaged", 1, PhaseStep.PRECOMBAT_MAIN, playerB, 20);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Annex", 1);
        assertPermanentCount(playerA, SOURCE, 1);
        assertPermanentCount(playerB, SOURCE, 0);
        Permanent source = getPermanent(SOURCE, playerA);
        Assert.assertEquals(playerB.getId(), source.getOwnerId());
        Assert.assertEquals(playerA.getId(), source.getControllerId());
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 0, 1, 0);
        assertPool(playerB, 0, 0, 0, 0);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void realUntapAllowsSecondColoredActivation() {
        addCard(Zone.BATTLEFIELD, playerA, SOURCE);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Twiddle");
        baseLife();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_W);
        checkLife("first damage", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SOURCE);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("untapped by Twiddle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, SOURCE, false, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MODE_G);
        checkLife("second damage", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 18);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount(SOURCE, true, 1);
        assertPool(playerA, 0, 1, 1, 0);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }
}
