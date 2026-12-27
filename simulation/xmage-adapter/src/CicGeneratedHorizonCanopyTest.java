package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHorizonCanopyTest extends CardTestPlayerBase {

    private static final String CANOPY = "Horizon Canopy";
    private static final String GREEN = "{T}, Pay 1 life: Add {G}";
    private static final String WHITE = "{T}, Pay 1 life: Add {W}";
    private static final String DRAW = "{1}, {T}, Sacrifice";

    private void assertPool(Player player, int white, int blue, int black, int red, int green, int colorless) {
        assertManaPool(player, ManaType.WHITE, white);
        assertManaPool(player, ManaType.BLUE, blue);
        assertManaPool(player, ManaType.BLACK, black);
        assertManaPool(player, ManaType.RED, red);
        assertManaPool(player, ManaType.GREEN, green);
        assertManaPool(player, ManaType.COLORLESS, colorless);
    }

    @Test
    public void payLifeProducesExactlyOneGreen() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPool(playerA, 0, 0, 0, 0, 1, 0);
        assertTappedCount(CANOPY, true, 1);
        assertPermanentCount(playerA, CANOPY, 1);
    }

    @Test
    public void payLifeProducesExactlyOneWhite() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPool(playerA, 1, 0, 0, 0, 0, 0);
        assertTappedCount(CANOPY, true, 1);
        assertPermanentCount(playerA, CANOPY, 1);
    }

    @Test
    public void alreadyTappedSourceCannotPayCosts() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("green unplayable when tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN, false);
        checkPlayableAbility("white unplayable when tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE, false);
        checkLife("life after one activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPool(playerA, 0, 0, 0, 0, 1, 0);
        assertTappedCount(CANOPY, true, 1);
    }

    @Test
    public void nonManaTapDoesNotLoseLife() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", CANOPY);
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTappedCount(CANOPY, true, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPool(playerA, 0, 0, 0, 0, 0, 0);
        assertPool(playerB, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void canPayExactlyRemainingLife() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setLife(playerA, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkLife("life zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        checkPlayerInGame("A still in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 0);
        assertPool(playerA, 0, 0, 0, 0, 1, 0);
        assertTappedCount(CANOPY, true, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
    }

    @Test
    public void zeroLifeCannotPayActivationCost() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        setLife(playerA, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkLife("life zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);

        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", CANOPY);
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);

        checkPermanentTapped("canopy untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CANOPY, false, 1);
        checkPlayableAbility("green unplayable at zero life", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, GREEN, false);
        checkPlayableAbility("white unplayable at zero life", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, WHITE, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 0);
        assertTappedCount(CANOPY, false, 1);
        assertPool(playerA, 0, 0, 0, 0, 1, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
    }

    @Test
    public void opponentCannotActivateYourCanopy() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        checkPlayableAbility("B cannot green", 1, PhaseStep.PRECOMBAT_MAIN, playerB, GREEN, false);
        checkPlayableAbility("B cannot white", 1, PhaseStep.PRECOMBAT_MAIN, playerB, WHITE, false);
        checkPlayableAbility("B cannot draw", 1, PhaseStep.PRECOMBAT_MAIN, playerB, DRAW, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CANOPY, 1);
        assertTappedCount(CANOPY, false, 1);
        assertTappedCount("Mountain", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertPool(playerA, 0, 0, 0, 0, 0, 0);
        assertPool(playerB, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void pithingNeedleStopsOnlyTheDrawAbility() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, CANOPY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle", 1);
        checkPermanentTapped("canopy untapped after needle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CANOPY, false, 1);
        checkPermanentTapped("mountain untapped after needle", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", false, 1);
        checkPlayableAbility("draw prohibited", 1, PhaseStep.PRECOMBAT_MAIN, playerA, DRAW, false);
        checkPlayableAbility("green allowed", 1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN, true);
        checkPlayableAbility("white allowed", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE, true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", CANOPY);
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);

        checkPermanentTapped("canopy untapped by twiddle", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CANOPY, false, 1);
        checkPlayableAbility("draw still prohibited", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, DRAW, false);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, WHITE);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, CANOPY, 1);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLife(playerA, 18);
        assertPool(playerA, 1, 0, 0, 0, 1, 0);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void sacrificeDrawPaysManaTapAndSacrifice() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 3);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DRAW);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, CANOPY, 1);
        assertPermanentCount(playerA, CANOPY, 0);
        assertTappedCount("Mountain", true, 1);
        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, 2);
        assertLife(playerA, 20);
    }

    @Test
    public void sacrificeDrawRequiresGenericMana() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        // Players can't pay life to activate abilities: Canopy's own mana abilities
        // cannot supply the {1}, so playerA has no mana source available at all.
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");

        checkPlayableAbility("no green mana available", 1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN, false);
        checkPlayableAbility("no white mana available", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE, false);
        checkPlayableAbility("draw needs mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, DRAW, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CANOPY, 1);
        assertGraveyardCount(playerA, CANOPY, 0);
        assertTappedCount(CANOPY, false, 1);
        assertHandCount(playerA, 0);
        assertLife(playerA, 20);
        assertPool(playerA, 0, 0, 0, 0, 0, 0);
    }

    @Test
    public void sacrificeDrawRequiresUntappedSource() {
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GREEN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("draw needs untapped canopy", 1, PhaseStep.PRECOMBAT_MAIN, playerA, DRAW, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CANOPY, 1);
        assertGraveyardCount(playerA, CANOPY, 0);
        assertTappedCount(CANOPY, true, 1);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, 0);
        assertLife(playerA, 19);
        assertPool(playerA, 0, 0, 0, 0, 1, 0);
    }

    @Test
    public void sacrificeDrawCanBeCounteredAfterCostsPaid() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 3);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, CANOPY);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Stifle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DRAW);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stifle", "stack ability ({1}, {T}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, CANOPY, 1);
        assertPermanentCount(playerA, CANOPY, 0);
        assertGraveyardCount(playerA, "Stifle", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 3);
        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Island", true, 1);
        assertLife(playerA, 20);
    }
}
