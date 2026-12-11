package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
import org.mage.test.player.TestPlayer;
import java.util.UUID;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
public class CicGeneratedSacredFoundryTest extends CardTestPlayerBase {

    private static final String GROUND = "Sacred Foundry";
    private static final String TAP_R = "{T}: Add {R}";
    private static final String TAP_G = "{T}: Add {G}";
    private static final String TAP_U = "{T}: Add {U}";
    private static final String TAP_W = "{T}: Add {W}";
    private static final String TAP_B = "{T}: Add {B}";
    private static final String CONFLUENCE = "{T}, Pay 1 life: Add";
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final ManaType[] ALL_MANA = {
            ManaType.WHITE, ManaType.BLUE, ManaType.BLACK,
            ManaType.RED, ManaType.GREEN, ManaType.COLORLESS
    };

    private void begin(int lifeA, int lifeB) {
        setStrictChooseMode(true);
        setLife(playerA, lifeA);
        setLife(playerB, lifeB);
    }

    private void assertPool(TestPlayer p, ManaType only, int amount) {
        for (ManaType t : ALL_MANA) {
            assertManaPool(p, t, t == only ? amount : 0);
        }
    }

    private void checkStackEmpty(String name, int turn, PhaseStep step, TestPlayer p) {
        runCode(name, turn, step, p, (info, player, game) ->
                Assert.assertTrue(info + ": stack must be empty", game.getStack().isEmpty()));
    }

    private void checkGround(String name, int turn, PhaseStep step, TestPlayer p, boolean tapped, int life) {
        checkPermanentTapped(name + " tap state", turn, step, p, GROUND, tapped, 1);
        checkLife(name + " life", turn, step, p, life);
    }

    private void checkNoModes(String name, int turn, PhaseStep step, TestPlayer p) {
        checkPlayableAbility(name + " red", turn, step, p, TAP_R, false);
        checkPlayableAbility(name + " white", turn, step, p, TAP_W, false);
    }

    private void snapshot(String name, int turn, TestPlayer p, final TestPlayer controller,
                          final UUID[] ids, final int[] zcc, final int idx) {
        runCode(name, turn, MAIN, p, (info, player, game) -> {
            Permanent perm = getPermanent(GROUND, controller);
            Assert.assertNotNull(info + ": source on battlefield", perm);
            ids[idx] = perm.getId();
            zcc[idx] = perm.getZoneChangeCounter(game);
            Assert.assertEquals(info + ": owner", playerA.getId(), perm.getOwnerId());
            Assert.assertEquals(info + ": controller", controller.getId(), game.getControllerId(perm.getId()));
        });
    }

    private void playPaid(int turn, TestPlayer p) {
        playLand(turn, MAIN, p, GROUND);
        setChoice(p, true);
    }

    @Test
    public void PaidEntryIsUntappedAndNotAStackTrigger() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkStackEmpty("paid entry", 1, MAIN, playerA);
        checkGround("paid entry", 1, MAIN, playerA, false, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertHandCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
        assertPool(playerA, null, 0);
    }

    @Test
    public void DeclinedEntryIsTappedWithoutLifePayment() {
        begin(20, 20);
        addCard(Zone.HAND, playerA, GROUND);
        playLand(1, MAIN, playerA, GROUND);
        setChoice(playerA, false);
        checkStackEmpty("declined entry", 1, MAIN, playerA);
        checkGround("declined entry", 1, MAIN, playerA, true, 20);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void OneLifeCannotPayEntryCost() {
        begin(1, 20);
        addCard(Zone.HAND, playerA, GROUND);
        playLand(1, MAIN, playerA, GROUND);
        checkGround("one life", 1, MAIN, playerA, true, 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void ExactlyTwoLifeCanBePaidWithPlatinumAngel() {
        begin(2, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("exact two", 1, MAIN, playerA, false, 0);
        checkPlayerInGame("angel keeps A", 1, MAIN, playerA, playerA, true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 0);
        assertLife(playerB, 20);
    }

    @Test
    public void LivingZeroLifeCannotPayTwo() {
        begin(1, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        activateAbility(1, MAIN, playerA, CONFLUENCE);
        setChoice(playerA, "White");
        checkLife("zero after confluence", 1, MAIN, playerA, 0);
        checkPlayerInGame("angel keeps A at zero", 1, MAIN, playerA, playerA, true);
        playLand(1, MAIN, playerA, GROUND);
        checkGround("zero life entry", 1, MAIN, playerA, true, 0);
        checkPlayerInGame("A still in game", 1, MAIN, playerA, playerA, true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPool(playerA, ManaType.WHITE, 1);
        assertLife(playerA, 0);
        assertLife(playerB, 20);
    }

    @Test
    public void PlatinumEmperionPreventsEntryLifePayment() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Emperion");
        addCard(Zone.HAND, playerA, GROUND);
        playLand(1, MAIN, playerA, GROUND);
        checkGround("emperion", 1, MAIN, playerA, true, 20);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Platinum Emperion", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void AngelOfJubilationDoesNotProhibitEntryPayment() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Angel of Jubilation");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkStackEmpty("jubilation entry", 1, MAIN, playerA);
        checkGround("jubilation entry", 1, MAIN, playerA, false, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Angel of Jubilation", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void LifeGainProhibitionDoesNotPreventPayment() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerB, "Erebos, God of the Dead");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("erebos entry", 1, MAIN, playerA, false, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerB, "Erebos, God of the Dead", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void PaidEntryProducesExactlyOneRedImmediately() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("ready", 1, MAIN, playerA, false, 18);
        activateAbility(1, MAIN, playerA, TAP_R);
        checkGround("after red", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTappedCount(GROUND, true, 1);
        assertPool(playerA, ManaType.RED, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void PaidEntryProducesExactlyOneWhiteImmediately() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("ready", 1, MAIN, playerA, false, 18);
        activateAbility(1, MAIN, playerA, TAP_W);
        checkGround("after white", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTappedCount(GROUND, true, 1);
        assertPool(playerA, ManaType.WHITE, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void TappedSourceCannotActivateEitherMode() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        playLand(1, MAIN, playerA, GROUND);
        setChoice(playerA, false);
        checkGround("declined", 1, MAIN, playerA, true, 20);
        checkNoModes("tapped", 1, MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTappedCount(GROUND, true, 1);
        assertPool(playerA, null, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void OpponentCannotActivateYourSource() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("paid", 1, MAIN, playerA, false, 18);
        checkPlayableAbility("owner red available", 1, MAIN, playerA, TAP_R, true);
        checkPlayableAbility("owner white available", 1, MAIN, playerA, TAP_W, true);
        checkNoModes("opponent", 2, MAIN, playerB);
        checkLife("B unchanged", 2, MAIN, playerB, 20);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, GROUND, 1);
        assertPermanentCount(playerB, GROUND, 0);
        assertTappedCount(GROUND, false, 1);
        assertPool(playerA, null, 0);
        assertPool(playerB, null, 0);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void SourceHasMountainPlainsButIsNotBasic() {
        begin(20, 20);
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        runCode("characteristics", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(GROUND, playerA);
            Assert.assertTrue(info + ": Mountain", p.getSubtype(game).contains(SubType.MOUNTAIN));
            Assert.assertTrue(info + ": Plains", p.getSubtype(game).contains(SubType.PLAINS));
            Assert.assertEquals(info + ": exactly two subtypes", 2, p.getSubtype(game).size());
            Assert.assertFalse(info + ": not Basic", p.getSuperType(game).contains(SuperType.BASIC));
            Assert.assertTrue(info + ": land", p.isLand(game));
            Assert.assertFalse(info + ": not creature", p.isCreature(game));
            Assert.assertTrue(info + ": no mana cost", p.getManaCost().isEmpty());
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, GROUND, 1);
        assertLife(playerA, 18);
    }

    @Test
    public void TwiddleTapDoesNotGenerateManaOrPayLife() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, GROUND);
        addCard(Zone.HAND, playerA, "Twiddle");
        playPaid(1, playerA);
        checkGround("paid", 1, MAIN, playerA, false, 18);
        activateAbility(1, MAIN, playerA, TAP_U);
        castSpell(1, MAIN, playerA, "Twiddle", GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkStackEmpty("after twiddle", 1, MAIN, playerA);
        checkGround("twiddled", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount(GROUND, true, 1);
        assertTappedCount("Island", true, 1);
        assertPool(playerA, null, 0);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void PithingNeedleDoesNotProhibitMana() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerA, GROUND);
        activateAbility(1, MAIN, playerA, TAP_W);
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, GROUND);
        waitStackResolved(1, MAIN, playerA);
        checkPermanentCount("needle in play", 1, MAIN, playerA, "Pithing Needle", 1);
        playPaid(1, playerA);
        checkGround("paid", 1, MAIN, playerA, false, 18);
        activateAbility(1, MAIN, playerA, TAP_R);
        checkGround("after red", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount(GROUND, true, 1);
        assertPool(playerA, ManaType.RED, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void NewAnimatedLandCannotPayTapCost() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("paid", 1, MAIN, playerA, false, 18);
        checkPT("animated", 1, MAIN, playerA, GROUND, 2, 2);
        runCode("new creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(GROUND, playerA);
            Assert.assertTrue(info + ": creature", p.isCreature(game));
            Assert.assertTrue(info + ": land", p.isLand(game));
            Assert.assertTrue(info + ": summoning sick", p.hasSummoningSickness());
        });
        checkNoModes("sick", 1, MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPowerToughness(playerA, GROUND, 2, 2);
        assertTappedCount(GROUND, false, 1);
        assertPool(playerA, null, 0);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void HasteEnablesNewAnimatedLand() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.HAND, playerA, GROUND);
        playPaid(1, playerA);
        checkGround("paid", 1, MAIN, playerA, false, 18);
        checkPT("animated", 1, MAIN, playerA, GROUND, 2, 2);
        activateAbility(1, MAIN, playerA, TAP_W);
        checkGround("after white", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPowerToughness(playerA, GROUND, 2, 2);
        assertTappedCount(GROUND, true, 1);
        assertPool(playerA, ManaType.WHITE, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void HumbleRemovesBothManaAbilities() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        // initialization entry replacement prompt: decline explicitly, no life paid
        setChoice(playerA, false);
        checkGround("ready fixture", 1, MAIN, playerA, false, 20);
        checkPT("animated", 1, MAIN, playerA, GROUND, 2, 2);
        checkPlayableAbility("ready red", 1, MAIN, playerA, TAP_R, true);
        checkPlayableAbility("ready white", 1, MAIN, playerA, TAP_W, true);
        castSpell(2, MAIN, playerB, "Humble", GROUND);
        waitStackResolved(2, MAIN, playerB);
        checkGraveyardCount("humble resolved", 2, MAIN, playerB, "Humble", 1);
        checkNoModes("humbled", 2, PhaseStep.BEGIN_COMBAT, playerA);
        checkPT("humbled", 2, PhaseStep.BEGIN_COMBAT, playerA, GROUND, 0, 1);
        setStopAt(2, PhaseStep.END_COMBAT);
        execute();
        assertGraveyardCount(playerB, "Humble", 1);
        assertPowerToughness(playerA, GROUND, 0, 1);
        assertTappedCount(GROUND, false, 1);
        assertPool(playerA, null, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void FlickerPaysAgainAndCreatesFreshUntappedObject() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, GROUND);
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.HAND, playerA, "Ghostly Flicker");
        final UUID[] ids = new UUID[2];
        final int[] zcc = new int[2];
        playPaid(1, playerA);
        checkGround("initial paid", 1, MAIN, playerA, false, 18);
        snapshot("before flicker", 1, playerA, playerA, ids, zcc, 0);
        activateAbility(1, MAIN, playerA, TAP_U);
        castSpell(1, MAIN, playerA, "Twiddle", GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("twiddle tapped", 1, MAIN, playerA, true, 18);
        activateAbility(1, MAIN, playerA, TAP_U);
        activateAbility(1, MAIN, playerA, TAP_U);
        activateAbility(1, MAIN, playerA, TAP_U);
        castSpell(1, MAIN, playerA, "Ghostly Flicker", GROUND + "^Island");
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("returned paid", 1, MAIN, playerA, false, 16);
        snapshot("after flicker", 1, playerA, playerA, ids, zcc, 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertPermanentCount(playerA, "Island", 4);
        assertTappedCount(GROUND, false, 1);
        Assert.assertEquals("stable card UUID", ids[0], ids[1]);
        Assert.assertTrue("fresh incarnation", zcc[1] > zcc[0]);
        Assert.assertEquals("owner A", playerA.getId(), getPermanent(GROUND, playerA).getOwnerId());
        assertLife(playerA, 16);
        assertLife(playerB, 20);
    }

    @Test
    public void FlickerCanDeclineSecondPayment() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);
        addCard(Zone.HAND, playerA, GROUND);
        addCard(Zone.HAND, playerA, "Ghostly Flicker");
        final UUID[] ids = new UUID[2];
        final int[] zcc = new int[2];
        playPaid(1, playerA);
        checkGround("initial paid", 1, MAIN, playerA, false, 18);
        snapshot("before flicker", 1, playerA, playerA, ids, zcc, 0);
        activateAbility(1, MAIN, playerA, TAP_U);
        activateAbility(1, MAIN, playerA, TAP_U);
        activateAbility(1, MAIN, playerA, TAP_U);
        castSpell(1, MAIN, playerA, "Ghostly Flicker", GROUND + "^Island");
        setChoice(playerA, false);
        waitStackResolved(1, MAIN, playerA);
        checkGround("returned declined", 1, MAIN, playerA, true, 18);
        snapshot("after flicker", 1, playerA, playerA, ids, zcc, 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        Assert.assertEquals("stable card UUID", ids[0], ids[1]);
        Assert.assertTrue("fresh incarnation", zcc[1] > zcc[0]);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void CropRotationAllowsPaidUntappedEntry() {
        begin(20, 20);
        addCard(Zone.LIBRARY, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Crop Rotation");
        addCard(Zone.HAND, playerA, "Mountain");
        activateAbility(1, MAIN, playerA, TAP_G);
        castSpell(1, MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Forest");
        addTarget(playerA, GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("rotation paid", 1, MAIN, playerA, false, 18);
        checkLibraryCount("searched out", 1, MAIN, playerA, GROUND, 0);
        playLand(1, MAIN, playerA, "Mountain");
        checkPermanentCount("land play still available", 1, MAIN, playerA, "Mountain", 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Crop Rotation", 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Mountain", 0);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }
    @Test
    public void FarseekStillEntersTappedAfterPayment() {
        begin(20, 20);
        addCard(Zone.LIBRARY, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Farseek");
        activateAbility(1, MAIN, playerA, TAP_G);
        activateAbility(1, MAIN, playerA, TAP_G);
        castSpell(1, MAIN, playerA, "Farseek");
        addTarget(playerA, GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("farseek paid", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Farseek", 1);
        assertLibraryCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void FarseekCanDeclineUselessLifePayment() {
        begin(20, 20);
        addCard(Zone.LIBRARY, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Farseek");
        activateAbility(1, MAIN, playerA, TAP_G);
        activateAbility(1, MAIN, playerA, TAP_G);
        castSpell(1, MAIN, playerA, "Farseek");
        addTarget(playerA, GROUND);
        setChoice(playerA, false);
        waitStackResolved(1, MAIN, playerA);
        checkGround("farseek declined", 1, MAIN, playerA, true, 20);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Farseek", 1);
        assertLibraryCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void WoodedFoothillsSearchPaysIndependentCosts() {
        begin(20, 20);
        addCard(Zone.LIBRARY, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerA, "Wooded Foothills");
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, GROUND);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        checkGround("fetched paid", 1, MAIN, playerA, false, 17);
        checkGraveyardCount("fetch sacrificed", 1, MAIN, playerA, "Wooded Foothills", 1);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Wooded Foothills", 1);
        assertPermanentCount(playerA, "Wooded Foothills", 0);
        assertLibraryCount(playerA, GROUND, 0);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, false, 1);
        assertLife(playerA, 17);
        assertLife(playerB, 20);
    }

    @Test
    public void RootMazeStillForcesTappedAfterPayment() {
        begin(20, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.HAND, playerA, GROUND);
        playLand(1, MAIN, playerA, GROUND);
        setChoice(playerA, "Root Maze");
        setChoice(playerA, true);
        checkGround("root maze paid", 1, MAIN, playerA, true, 18);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, GROUND, 1);
        assertTappedCount(GROUND, true, 1);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void BorrowedReentryPaysControllerNotOwner() {
        begin(20, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerA, "Plains", 10);
        addCard(Zone.LIBRARY, playerB, "Plains", 10);
        addCard(Zone.HAND, playerA, GROUND);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 7);
        addCard(Zone.HAND, playerB, "Annex");
        addCard(Zone.HAND, playerB, "Ghostly Flicker");
        final UUID[] ids = new UUID[2];
        final int[] zcc = new int[2];
        playPaid(1, playerA);
        checkGround("owner paid", 1, MAIN, playerA, false, 18);
        for (int i = 0; i < 7; i++) {
            activateAbility(2, MAIN, playerB, TAP_U);
        }
        castSpell(2, MAIN, playerB, "Annex", GROUND);
        waitStackResolved(2, MAIN, playerB);
        checkPermanentCount("B controls source", 2, MAIN, playerB, GROUND, 1);
        checkLife("B before return", 2, MAIN, playerB, 20);
        snapshot("annexed", 2, playerB, playerB, ids, zcc, 0);
        castSpell(2, MAIN, playerB, "Ghostly Flicker", GROUND + "^Island");
        setChoice(playerB, true);
        waitStackResolved(2, MAIN, playerB);
        checkPermanentTapped("returned untapped", 2, MAIN, playerB, GROUND, false, 1);
        checkLife("B paid", 2, MAIN, playerB, 18);
        snapshot("returned", 2, playerB, playerB, ids, zcc, 1);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerB, "Annex", 1);
        assertGraveyardCount(playerB, "Ghostly Flicker", 1);
        assertPermanentCount(playerB, GROUND, 1);
        assertPermanentCount(playerA, GROUND, 0);
        assertTappedCount(GROUND, false, 1);
        Permanent borrowed = getPermanent(GROUND, playerB);
        Assert.assertEquals("owner retained", playerA.getId(), borrowed.getOwnerId());
        Assert.assertEquals("stable card UUID", ids[0], ids[1]);
        Assert.assertTrue("fresh incarnation", zcc[1] > zcc[0]);
        assertLife(playerA, 18);
        assertLife(playerB, 18);
    }
}
