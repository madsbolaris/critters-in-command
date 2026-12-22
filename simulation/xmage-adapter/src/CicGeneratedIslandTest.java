package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedIslandTest extends CardTestPlayerBase {

    private static final String TESTED = "Island";
    private static final String FUNDING = "Plains";
    private static final String TWIDDLE_FUNDING = "Birds of Paradise";
    private static final String TWIDDLE_FUNDING_ABILITY = "{T}: Add one mana of any color";
    private static final String UPWELLING = "Upwelling";
    private static final String TWIDDLE = "Twiddle";
    private static final String NEEDLE = "Pithing Needle";
    private static final String OWN_ABILITY = "{T}: Add {U}";
    private static final String FUNDING_ABILITY = "{T}: Add {W}";

    private void assertNoNonBlue(Player player) {
        assertManaPool(player, ManaType.GREEN, 0);
        assertManaPool(player, ManaType.WHITE, 0);
        assertManaPool(player, ManaType.BLACK, 0);
        assertManaPool(player, ManaType.RED, 0);
        assertManaPool(player, ManaType.COLORLESS, 0);
    }

    @Test
    public void tapProducesExactlyOneBlue() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        checkPlayableAbility("island can tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);
        checkPermanentTapped("island tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED, true, 1);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(TESTED, true, 1);
        assertManaPool(playerA, ManaType.BLUE, 1);
        assertNoNonBlue(playerA);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedIslandCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);
        checkPermanentTapped("island tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED, true, 1);
        checkPlayableAbility("tapped island cannot pay tap cost again", 1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY, false);
        checkPlayableAbility("still cannot activate later", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, OWN_ABILITY, false);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(TESTED, true, 1);
        assertManaPool(playerA, ManaType.BLUE, 1);
        assertNoNonBlue(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, TWIDDLE_FUNDING, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.HAND, playerA, TWIDDLE, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);
        checkPermanentTapped("island tapped first", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED, true, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TWIDDLE_FUNDING_ABILITY);
        setChoice(playerA, "Blue");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, TWIDDLE, TESTED);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("island untapped by twiddle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED, false, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, TWIDDLE, 1);
        assertTappedCount(TESTED, true, 1);
        assertTappedCount(TWIDDLE_FUNDING, true, 1);
        assertManaPool(playerA, ManaType.BLUE, 2);
        assertNoNonBlue(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void opponentCannotActivateYourIsland() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        checkPlayableAbility("controller can activate", 1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY, true);
        checkPlayableAbility("opponent cannot activate", 1, PhaseStep.PRECOMBAT_MAIN, playerB, OWN_ABILITY, false);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, TESTED, 1);
        assertPermanentCount(playerB, TESTED, 0);
        assertTappedCount(TESTED, false, 1);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertNoNonBlue(playerB);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, FUNDING, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.HAND, playerA, NEEDLE, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FUNDING_ABILITY);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, NEEDLE);
        setChoice(playerA, TESTED);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle in play", 1, PhaseStep.PRECOMBAT_MAIN, playerA, NEEDLE, 1);
        checkPlayableAbility("island still playable under needle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, NEEDLE, 1);
        assertTappedCount(TESTED, true, 1);
        assertTappedCount(FUNDING, true, 1);
        assertManaPool(playerA, ManaType.BLUE, 1);
        assertNoNonBlue(playerA);
        assertLife(playerA, 20);
    }

    @Test
    public void newlyPlayedIslandCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, TESTED, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED);
        checkPermanentCount("island played", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TESTED, 1);
        checkPlayableAbility("new island can tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, OWN_ABILITY);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, TESTED, 0);
        assertPermanentCount(playerA, TESTED, 1);
        assertTappedCount(TESTED, true, 1);
        assertManaPool(playerA, ManaType.BLUE, 1);
        assertNoNonBlue(playerA);
        assertLife(playerA, 20);
    }
}
