package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll;

public class CicGeneratedBountifulPromenadeTest extends CardTestMultiPlayerBaseWithRangeAll {

    private static final String PROMENADE = "Bountiful Promenade";

    protected void assertOnlyMana(Player player, ManaType expected, int amount) {
        ManaType[] all = {ManaType.WHITE, ManaType.BLUE, ManaType.BLACK, ManaType.RED, ManaType.GREEN, ManaType.COLORLESS};
        for (ManaType type : all) {
            assertManaPool(player, type, type == expected ? amount : 0);
        }
    }

    protected void assertNoMana(Player player) {
        assertOnlyMana(player, null, 0);
    }

    @Test
    public void ThreeActiveOpponentsEnterUntapped() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        checkPlayerInGame("B in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        runCode("no trigger on stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) ->
                Assert.assertTrue("entry replacement must not use the stack", game.getStack().isEmpty()));

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, false, 1);
        assertTappedCount(PROMENADE, true, 0);
    }

    @Test
    public void ExactlyTwoActiveOpponentsEnterUntapped() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        checkPlayerInGame("B left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.POSTCOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("untapped with two opponents", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, false, 1);
        assertTappedCount(PROMENADE, true, 0);
    }

    @Test
    public void OneActiveOpponentEntersTapped() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);

        checkPlayerInGame("B left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.POSTCOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("tapped with one opponent", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);
        runCode("no trigger on stack", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, player, game) ->
                Assert.assertTrue("entry replacement must not use the stack", game.getStack().isEmpty()));

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
    }

    @Test
    public void SamePhaseEliminationIsObservedAtEntry() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);

        // Memnite on the stack gives B and C priority in this same main phase
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayerInGame("B left", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("tapped in same phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
    }

    @Test
    public void UntappedPromenadeProducesExactlyOneGreenImmediately() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        checkPlayableAbility("green playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PROMENADE, true, 1);
        assertOnlyMana(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void UntappedPromenadeProducesExactlyOneWhiteImmediately() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        checkPlayableAbility("white playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PROMENADE, true, 1);
        assertOnlyMana(playerA, ManaType.WHITE, 1);
    }

    @Test
    public void TappedEntryCannotActivateEitherManaAbility() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);

        checkPlayerInGame("B left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerC, false);
        playLand(1, PhaseStep.POSTCOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("tapped with one opponent", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);
        checkPlayableAbility("green not playable", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        checkPlayableAbility("white not playable", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {W}", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount(PROMENADE, true, 1);
        assertNoMana(playerA);
    }

    @Test
    public void PlayerCEntryUsesPlayerCOpponents() {
        addCard(Zone.HAND, playerC, PROMENADE, 1);

        concede(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        checkPlayerInGame("B left", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("A in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, true);
        checkPlayerInGame("D in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, PROMENADE);
        checkPermanentTapped("C promenade untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, PROMENADE, false, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerC, PROMENADE, 1);
        assertPermanentCount(playerA, PROMENADE, 0);
        assertTappedCount(PROMENADE, false, 1);
        assertTappedCount(PROMENADE, true, 0);
    }

    @Test
    public void PlayerCWithOneOpponentEntersTapped() {
        addCard(Zone.HAND, playerC, PROMENADE, 1);

        concede(2, PhaseStep.PRECOMBAT_MAIN, playerA);
        concede(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        checkPlayerInGame("A left", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, false);
        checkPlayerInGame("B left", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("D in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, PROMENADE);
        checkPermanentTapped("C promenade tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, PROMENADE, true, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerC, PROMENADE, 1);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
    }

    @Test
    public void FlickerReevaluatesAfterOpponentElimination() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);
        addCard(Zone.HAND, playerA, "Ghostly Flicker", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("initial untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);

        checkPlayerInGame("B left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerD, true);
        checkPermanentTapped("still untapped before flicker", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Ghostly Flicker", PROMENADE + "^Island");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPermanentTapped("returned tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, PROMENADE, 1);
        assertPermanentCount(playerA, "Island", 3);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
        Permanent promenade = getPermanent(PROMENADE, playerA);
        Assert.assertNotNull(promenade);
        Assert.assertEquals("owner must remain A", playerA.getId(), promenade.getOwnerId());
    }

    @Test
    public void CropRotationAppliesOwnEntryReplacement() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 3);
        addCard(Zone.LIBRARY, playerA, PROMENADE, 1);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        addCard(Zone.HAND, playerA, "Mountain", 1);

        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);

        checkPlayerInGame("B left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerD, true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Forest");
        addTarget(playerA, PROMENADE);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPermanentTapped("searched promenade tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);
        playLand(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Mountain");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Crop Rotation", 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, PROMENADE, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
        assertLibraryCount(playerA, PROMENADE, 0);
    }

    @Test
    public void PithingNeedleDoesNotProhibitPromenadeMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, PROMENADE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle in play", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Pithing Needle", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);
        checkPlayableAbility("green still playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, true, 1);
        assertOnlyMana(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void RootMazeStillForcesTappedWithThreeOpponents() {
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze", 1);
        addCard(Zone.HAND, playerA, PROMENADE, 1);

        checkPlayerInGame("B in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        // two entry replacement effects apply; affected player orders them
        setChoice(playerA, "Root Maze");
        checkPermanentTapped("Root Maze forces tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, PROMENADE, 1);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
    }

    @Test
    public void BorrowedPromenadeReentryCountsControllerNotOwner() {
        addCard(Zone.HAND, playerA, PROMENADE, 1);
        addCard(Zone.BATTLEFIELD, playerC, "Island", 9);
        addCard(Zone.HAND, playerC, "Confiscate", 1);
        addCard(Zone.HAND, playerC, "Ghostly Flicker", 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, PROMENADE);
        checkPermanentTapped("A promenade untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, PROMENADE, false, 1);

        for (int i = 0; i < 6; i++) {
            activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        }
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Confiscate", PROMENADE);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerD);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPermanentCount("C controls promenade", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, PROMENADE, 1);
        checkPermanentCount("A lost control", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, PROMENADE, 0);

        checkPlayerInGame("B left", 3, PhaseStep.POSTCOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("D left", 3, PhaseStep.POSTCOMBAT_MAIN, playerC, playerD, false);
        checkPlayerInGame("A in game", 3, PhaseStep.POSTCOMBAT_MAIN, playerC, playerA, true);
        for (int i = 0; i < 3; i++) {
            activateManaAbility(3, PhaseStep.POSTCOMBAT_MAIN, playerC, "{T}: Add {U}");
        }
        castSpell(3, PhaseStep.POSTCOMBAT_MAIN, playerC, "Ghostly Flicker", PROMENADE + "^Island");
        waitStackResolved(3, PhaseStep.POSTCOMBAT_MAIN, playerC);
        checkPermanentTapped("C promenade returns tapped", 3, PhaseStep.POSTCOMBAT_MAIN, playerC, playerC, PROMENADE, true, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerC, "Confiscate", 1);
        assertGraveyardCount(playerC, "Ghostly Flicker", 1);
        assertPermanentCount(playerC, PROMENADE, 1);
        assertPermanentCount(playerA, PROMENADE, 0);
        assertTappedCount(PROMENADE, true, 1);
        assertTappedCount(PROMENADE, false, 0);
        Permanent promenade = getPermanent(PROMENADE, playerC);
        Assert.assertNotNull(promenade);
        Assert.assertEquals("owner must remain A", playerA.getId(), promenade.getOwnerId());
    }
}
