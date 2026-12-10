package org.mage.test.cards.cic;

import org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll;
import org.mage.test.player.TestPlayer;
import mage.counters.CounterType;
import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Test;
import java.util.UUID;
import static org.junit.Assert.*;

public class CicGeneratedGroveOfTheBurnwillowsTest extends CardTestMultiPlayerBaseWithRangeAll {
    private static final String GROVE = "Grove of the Burnwillows";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep POST = PhaseStep.POSTCOMBAT_MAIN;
    private static final String[] COLORS = {"C", "R", "G", "W", "U", "B"};
    private static final ManaType[] TYPES = {ManaType.COLORLESS, ManaType.RED, ManaType.GREEN, ManaType.WHITE, ManaType.BLUE, ManaType.BLACK};

    private void setup(boolean ready) {
        setStrictChooseMode(true);
        for (TestPlayer p : new TestPlayer[]{playerA, playerB, playerC, playerD}) {
            setLife(p, 20);
        }
        addCard(ready ? Zone.BATTLEFIELD : Zone.HAND, playerA, GROVE);
    }

    private void libraries() {
        for (TestPlayer p : new TestPlayer[]{playerA, playerB, playerC, playerD}) {
            removeAllCardsFromLibrary(p);
            addCard(Zone.LIBRARY, p, "Plains", 10);
        }
    }

    private void retain() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
    }

    private void activate(int turn, PhaseStep step, TestPlayer p, String color) {
        activateAbility(turn, step, p, "{T}: Add {" + color + "}");
    }

    private void pool(int turn, PhaseStep step, TestPlayer p, int c, int r, int g, int w, int u, int b) {
        int[] amounts = {c, r, g, w, u, b};
        for (int i = 0; i < COLORS.length; i++) {
            checkManaPool("exact " + COLORS[i], turn, step, p, COLORS[i], amounts[i]);
        }
    }

    private void finalPool(TestPlayer p, int c, int r, int g, int w, int u, int b) {
        int[] amounts = {c, r, g, w, u, b};
        for (int i = 0; i < TYPES.length; i++) {
            assertManaPool(p, TYPES[i], amounts[i]);
        }
    }

    private void unavailable(int turn, PhaseStep step, TestPlayer p) {
        for (String color : new String[]{"C", "R", "G"}) {
            checkPlayableAbility("unavailable " + color, turn, step, p, "{T}: Add {" + color + "}", false);
        }
    }

    private void lives(int a, int b, int c, int d) {
        assertLife(playerA, a);
        assertLife(playerB, b);
        assertLife(playerC, c);
        assertLife(playerD, d);
    }

    private void ordinary(String color) {
        activate(1, MAIN, playerA, color);
        pool(1, MAIN, playerA, color.equals("C") ? 1 : 0, color.equals("R") ? 1 : 0, color.equals("G") ? 1 : 0, 0, 0, 0);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void twiddle(int turn, PhaseStep step) {
        activate(turn, step, playerA, "U");
        castSpell(turn, step, playerA, "Twiddle", GROVE);
        setChoice(playerA, true);
        waitStackResolved(turn, step, playerA);
    }

    private void creatureLand(int turn, PhaseStep step, int power, int toughness) {
        checkPT("animated stats", turn, step, playerA, GROVE, power, toughness);
        runCode("creature land", turn, step, playerA, (info, player, game) -> {
            Permanent source = getPermanent(GROVE, player);
            assertTrue(source.getCardType(game).contains(CardType.CREATURE));
            assertTrue(source.getCardType(game).contains(CardType.LAND));
        });
    }

    @Test
    public void colorlessManaDoesNotGainAnyLife() {
        setup(true);
        ordinary("C");
        execute();
        lives(20, 20, 20, 20);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void redManaGainsOneLifeForEachOfThreeOpponents() {
        setup(true);
        ordinary("R");
        execute();
        lives(20, 21, 21, 21);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void greenManaGainsOneLifeForEachOfThreeOpponents() {
        setup(true);
        ordinary("G");
        execute();
        lives(20, 21, 21, 21);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void twiddleTapProducesNoManaOrLifeGain() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        twiddle(1, MAIN);
        pool(1, MAIN, playerA, 0, 0, 0, 0, 0, 0);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 20, 20, 20);
        assertTappedCount(GROVE, true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void tappedSourceCannotActivateAnyMode() {
        setup(true);
        activate(1, MAIN, playerA, "C");
        unavailable(1, MAIN, playerA);
        pool(1, MAIN, playerA, 1, 0, 0, 0, 0, 0);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 20, 20, 20);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void manaAndLifeGainResolveImmediatelyWithoutStack() {
        setup(true);
        ordinary("R");
        runCode("immediate mana and life", 1, MAIN, playerA, (info, player, game) -> {
            assertManaPool(player, ManaType.RED, 1);
            assertEquals(20, player.getLife());
            assertEquals(21, game.getPlayer(playerB.getId()).getLife());
            assertEquals(21, game.getPlayer(playerC.getId()).getLife());
            assertEquals(21, game.getPlayer(playerD.getId()).getLife());
            assertTrue(game.getStack().isEmpty());
        });
        execute();
        lives(20, 21, 21, 21);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void pithingNeedleDoesNotStopAnyManaMode() {
        setup(true);
        retain();
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerA, "Twiddle", 2);
        activate(1, MAIN, playerA, "W");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, GROVE);
        waitStackResolved(1, MAIN, playerA);
        activate(1, MAIN, playerA, "C");
        pool(1, MAIN, playerA, 1, 0, 0, 0, 0, 0);
        twiddle(1, MAIN);
        activate(1, MAIN, playerA, "R");
        pool(1, MAIN, playerA, 1, 1, 0, 0, 0, 0);
        twiddle(1, MAIN);
        activate(1, MAIN, playerA, "G");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        finalPool(playerA, 1, 1, 1, 0, 0, 0);
        lives(20, 22, 22, 22);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertGraveyardCount(playerA, "Twiddle", 2);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void opponentCannotActivateYourGrove() {
        setup(true);
        unavailable(1, MAIN, playerB);
        pool(1, MAIN, playerB, 0, 0, 0, 0, 0, 0);
        pool(1, MAIN, playerA, 0, 0, 0, 0, 0, 0);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 20, 20, 20);
        assertPermanentCount(playerA, GROVE, 1);
        assertTappedCount(GROVE, false, 1);
        finalPool(playerB, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void borrowedSourceUsesCurrentControllerOpponents() {
        setup(true);
        libraries();
        retain();
        addCard(Zone.BATTLEFIELD, playerC, "Island", 6);
        addCard(Zone.HAND, playerC, "Confiscate");
        castSpell(3, MAIN, playerC, "Confiscate", GROVE);
        waitStackResolved(3, MAIN, playerC);
        activate(3, MAIN, playerC, "R");
        runCode("owner versus controller", 3, MAIN, playerC, (info, player, game) -> {
            Permanent source = getPermanent(GROVE, player);
            assertNotNull(source);
            assertEquals(playerA.getId(), source.getOwnerId());
            assertEquals(playerC.getId(), game.getControllerId(source.getId()));
            assertSame(source, game.getPermanent(source.getId()));
        });
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(21, 21, 20, 21);
        finalPool(playerC, 0, 1, 0, 0, 0, 0);
        finalPool(playerA, 0, 0, 0, 0, 0, 0);
        assertPermanentCount(playerC, GROVE, 1);
        assertPermanentCount(playerA, GROVE, 0);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void manaAndLifeGainRemainAfterSourceDeparts() {
        setup(true);
        libraries();
        retain();
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 3);
        addCard(Zone.HAND, playerB, "Stone Rain");
        activate(1, MAIN, playerA, "R");
        pool(1, MAIN, playerA, 0, 1, 0, 0, 0, 0);
        castSpell(4, MAIN, playerB, "Stone Rain", GROVE);
        waitStackResolved(4, MAIN, playerB);
        unavailable(4, PhaseStep.BEGIN_COMBAT, playerA);
        pool(4, PhaseStep.BEGIN_COMBAT, playerA, 0, 1, 0, 0, 0, 0);
        checkGraveyardCount("destroyed source", 4, PhaseStep.BEGIN_COMBAT, playerA, GROVE, 1);
        setStopAt(4, PhaseStep.END_COMBAT);
        execute();
        lives(20, 21, 21, 21);
        finalPool(playerA, 0, 1, 0, 0, 0, 0);
        assertPermanentCount(playerA, GROVE, 0);
        assertGraveyardCount(playerA, GROVE, 1);
        assertGraveyardCount(playerB, "Stone Rain", 1);
    }

    @Test
    public void redAndGreenAfterRealUntapGainTwoLifeEach() {
        setup(true);
        retain();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        activate(1, MAIN, playerA, "R");
        checkPermanentTapped("first tap", 1, MAIN, playerA, GROVE, true, 1);
        twiddle(1, MAIN);
        checkPermanentTapped("real untap", 1, MAIN, playerA, GROVE, false, 1);
        activate(1, MAIN, playerA, "G");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 22, 22, 22);
        finalPool(playerA, 0, 1, 1, 0, 0, 0);
        assertTappedCount(GROVE, true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void eliminatedOpponentIsExcluded() {
        setup(true);
        retain();
        concede(1, MAIN, playerB);
        checkPlayerInGame("B departed", 1, PhaseStep.BEGIN_COMBAT, playerA, playerB, false);
        activate(1, PhaseStep.BEGIN_COMBAT, playerA, "G");
        runCode("two gain recipients", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            assertEquals(2, game.getOpponents(player.getId(), true).size());
            assertTrue(game.getOpponents(player.getId(), true).contains(playerC.getId()));
            assertTrue(game.getOpponents(player.getId(), true).contains(playerD.getId()));
        });
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        assertLife(playerA, 20);
        assertLife(playerC, 21);
        assertLife(playerD, 21);
        finalPool(playerA, 0, 0, 1, 0, 0, 0);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void onlyRemainingOpponentGainsLife() {
        setup(true);
        retain();
        concede(1, MAIN, playerB);
        concede(1, MAIN, playerC);
        checkPlayerInGame("B departed", 1, PhaseStep.BEGIN_COMBAT, playerA, playerB, false);
        checkPlayerInGame("C departed", 1, PhaseStep.BEGIN_COMBAT, playerA, playerC, false);
        activate(1, PhaseStep.BEGIN_COMBAT, playerA, "R");
        runCode("one gain recipient", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            assertEquals(1, game.getOpponents(player.getId(), true).size());
            assertTrue(game.getOpponents(player.getId(), true).contains(playerD.getId()));
        });
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        assertLife(playerA, 20);
        assertLife(playerD, 21);
        finalPool(playerA, 0, 1, 0, 0, 0, 0);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void secondActivationReevaluatesOpponentDepartures() {
        setup(true);
        retain();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        activate(1, MAIN, playerA, "R");
        checkLife("first B gain", 1, MAIN, playerB, 21);
        checkLife("first C gain", 1, MAIN, playerC, 21);
        checkLife("first D gain", 1, MAIN, playerD, 21);
        concede(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayerInGame("B gone before second", 1, POST, playerA, playerB, false);
        twiddle(1, POST);
        activate(1, POST, playerA, "G");
        runCode("remaining recipients", 1, POST, playerA, (info, player, game) -> {
            assertEquals(2, game.getOpponents(player.getId(), true).size());
        });
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertLife(playerA, 20);
        assertLife(playerC, 22);
        assertLife(playerD, 22);
        finalPool(playerA, 0, 1, 1, 0, 0, 0);
        assertTappedCount(GROVE, true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void lifeGainProducesRealOpponentTriggeredAbility() {
        setup(true);
        retain();
        addCard(Zone.BATTLEFIELD, playerB, "Ajani's Pridemate");
        activate(1, MAIN, playerA, "R");
        pool(1, MAIN, playerA, 0, 1, 0, 0, 0, 0);
        waitStackResolved(1, MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 21, 21, 21);
        assertCounterCount(playerB, "Ajani's Pridemate", CounterType.P1P1, 1);
        finalPool(playerA, 0, 1, 0, 0, 0, 0);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void taintedRemedyReplacesEachOpponentLifeGain() {
        setup(true);
        addCard(Zone.HAND, playerA, "Tainted Remedy");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 3);
        activate(1, MAIN, playerA, "B");
        activate(1, MAIN, playerA, "B");
        activate(1, MAIN, playerA, "B");
        castSpell(1, MAIN, playerA, "Tainted Remedy");
        waitStackResolved(1, MAIN, playerA);
        checkLife("A before rider", 1, MAIN, playerA, 20);
        checkLife("B before rider", 1, MAIN, playerB, 20);
        checkLife("C before rider", 1, MAIN, playerC, 20);
        checkLife("D before rider", 1, MAIN, playerD, 20);
        ordinary("G");
        execute();
        lives(20, 19, 19, 19);
        assertPermanentCount(playerA, "Tainted Remedy", 1);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void livingZeroLifeOpponentStillGainsLife() {
        setup(true);
        retain();
        setLife(playerB, 1);
        addCard(Zone.BATTLEFIELD, playerB, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerB, "Mana Confluence");
        activateAbility(1, MAIN, playerB, "{T}, Pay 1 life: Add");
        setChoice(playerB, "White");
        checkLife("paid to zero", 1, MAIN, playerB, 0);
        pool(1, MAIN, playerB, 0, 0, 0, 1, 0, 0);
        checkPlayerInGame("Angel keeps B alive", 1, PhaseStep.BEGIN_COMBAT, playerA, playerB, true);
        activate(1, PhaseStep.BEGIN_COMBAT, playerA, "R");
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        lives(20, 1, 21, 21);
        finalPool(playerA, 0, 1, 0, 0, 0, 0);
        finalPool(playerB, 0, 0, 0, 1, 0, 0);
        assertPermanentCount(playerB, "Platinum Angel", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void lifeGainProhibitionIsAppliedPerRecipient() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerB, "Erebos, God of the Dead");
        ordinary("G");
        execute();
        lives(20, 21, 20, 20);
        assertPermanentCount(playerB, "Erebos, God of the Dead", 1);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void newlyPlayedAnimatedSourceCannotPayTapCosts() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        playLand(1, MAIN, playerA, GROVE);
        unavailable(1, MAIN, playerA);
        creatureLand(1, MAIN, 2, 2);
        pool(1, MAIN, playerA, 0, 0, 0, 0, 0, 0);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        lives(20, 20, 20, 20);
        assertPermanentCount(playerA, GROVE, 1);
        assertTappedCount(GROVE, false, 1);
        finalPool(playerA, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void hasteEnablesNewlyPlayedAnimatedSource() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        playLand(1, MAIN, playerA, GROVE);
        creatureLand(1, MAIN, 2, 2);
        ordinary("G");
        execute();
        lives(20, 21, 21, 21);
        assertPermanentCount(playerA, "Fervor", 1);
        assertTappedCount(GROVE, true, 1);
    }

    @Test
    public void removedAbilitiesPreventManaAndLifeGain() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        castSpell(1, MAIN, playerB, "Humble", GROVE);
        waitStackResolved(1, MAIN, playerB);
        unavailable(1, PhaseStep.BEGIN_COMBAT, playerA);
        creatureLand(1, PhaseStep.BEGIN_COMBAT, 0, 1);
        pool(1, PhaseStep.BEGIN_COMBAT, playerA, 0, 0, 0, 0, 0, 0);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        lives(20, 20, 20, 20);
        assertPowerToughness(playerA, GROVE, 0, 1);
        assertTappedCount(GROVE, false, 1);
        assertGraveyardCount(playerB, "Humble", 1);
        finalPool(playerA, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void zoneReentryRestoresManaAndLifeGain() {
        setup(true);
        retain();
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerA, "Momentary Blink");
        addCard(Zone.HAND, playerB, "Humble");
        final UUID[] originalId = new UUID[1];
        final int[] originalZcc = new int[1];
        castSpell(1, MAIN, playerB, "Humble", GROVE);
        waitStackResolved(1, MAIN, playerB);
        unavailable(1, PhaseStep.BEGIN_COMBAT, playerA);
        creatureLand(1, PhaseStep.BEGIN_COMBAT, 0, 1);
        runCode("old object snapshot", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent source = getPermanent(GROVE, player);
            originalId[0] = source.getId();
            originalZcc[0] = source.getZoneChangeCounter(game);
        });
        activate(1, POST, playerA, "W");
        activate(1, POST, playerA, "W");
        castSpell(1, POST, playerA, "Momentary Blink", GROVE);
        waitStackResolved(1, POST, playerA);
        activate(1, POST, playerA, "R");
        creatureLand(1, POST, 2, 2);
        pool(1, POST, playerA, 0, 1, 0, 0, 0, 0);
        runCode("new object after return", 1, POST, playerA, (info, player, game) -> {
            Permanent source = getPermanent(GROVE, player);
            assertNotNull(originalId[0]);
            assertEquals(originalId[0], source.getId());
            assertTrue(source.getZoneChangeCounter(game) > originalZcc[0]);
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(source.getId()));
            assertEquals(playerA.getId(), source.getOwnerId());
            assertEquals(playerA.getId(), game.getControllerId(source.getId()));
            assertTrue(source.isTapped());
        });
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        lives(20, 21, 21, 21);
        finalPool(playerA, 0, 1, 0, 0, 0, 0);
        assertPowerToughness(playerA, GROVE, 2, 2);
        assertTappedCount(GROVE, true, 1);
        assertPermanentCount(playerA, GROVE, 1);
        assertPermanentCount(playerA, "Fervor", 1);
        assertGraveyardCount(playerA, "Momentary Blink", 1);
        assertGraveyardCount(playerB, "Humble", 1);
    }
}
