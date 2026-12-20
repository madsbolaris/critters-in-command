package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedPlainsTest extends CardTestPlayerBase {

    private static final String PLAINS = "Plains";
    private static final String ISLAND = "Island";
    private static final String UPWELLING = "Upwelling";
    private static final String TWIDDLE = "Twiddle";
    private static final String NEEDLE = "Pithing Needle";
    private static final String WHITE_ABILITY = "{T}: Add {W}";
    private static final String BLUE_ABILITY = "{T}: Add {U}";

    private void assertNoNonWhite(Player player) {
        assertManaPool(player, ManaType.GREEN, 0);
        assertManaPool(player, ManaType.BLUE, 0);
        assertManaPool(player, ManaType.BLACK, 0);
        assertManaPool(player, ManaType.RED, 0);
        assertManaPool(player, ManaType.COLORLESS, 0);
    }

    @Test
    public void tapProducesExactlyOneWhite() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        checkPlayableAbility("plains can tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);
        checkPermanentTapped("plains tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS, true, 1);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PLAINS, true, 1);
        assertManaPool(playerA, ManaType.WHITE, 1);
        assertNoNonWhite(playerA);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedPlainsCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);
        checkPermanentTapped("plains tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS, true, 1);
        checkPlayableAbility("tapped plains cannot pay tap cost again", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, false);
        checkPlayableAbility("still cannot activate later", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, WHITE_ABILITY, false);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PLAINS, true, 1);
        assertManaPool(playerA, ManaType.WHITE, 1);
        assertNoNonWhite(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, ISLAND, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.HAND, playerA, TWIDDLE, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);
        checkPermanentTapped("plains tapped first", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS, true, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, BLUE_ABILITY);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, TWIDDLE, PLAINS);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("plains untapped by twiddle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS, false, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, TWIDDLE, 1);
        assertTappedCount(PLAINS, true, 1);
        assertTappedCount(ISLAND, true, 1);
        assertManaPool(playerA, ManaType.WHITE, 2);
        assertNoNonWhite(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void opponentCannotActivateYourPlains() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        checkPlayableAbility("controller can activate", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, true);
        checkPlayableAbility("opponent cannot activate", 1, PhaseStep.PRECOMBAT_MAIN, playerB, WHITE_ABILITY, false);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, PLAINS, 1);
        assertPermanentCount(playerB, PLAINS, 0);
        assertTappedCount(PLAINS, false, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertNoNonWhite(playerB);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, ISLAND, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.HAND, playerA, NEEDLE, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, BLUE_ABILITY);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, NEEDLE);
        setChoice(playerA, PLAINS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle in play", 1, PhaseStep.PRECOMBAT_MAIN, playerA, NEEDLE, 1);
        checkPlayableAbility("plains still playable under needle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, NEEDLE, 1);
        assertTappedCount(PLAINS, true, 1);
        assertTappedCount(ISLAND, true, 1);
        assertManaPool(playerA, ManaType.WHITE, 1);
        assertNoNonWhite(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void newlyPlayedPlainsCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, PLAINS, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS);
        checkPermanentCount("plains played", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PLAINS, 1);
        checkPlayableAbility("new plains can tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, PLAINS, 0);
        assertPermanentCount(playerA, PLAINS, 1);
        assertTappedCount(PLAINS, true, 1);
        assertManaPool(playerA, ManaType.WHITE, 1);
        assertNoNonWhite(playerA);
        assertLife(playerA, 20);
    }
}
