package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.players.Player;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll;

public class CicGeneratedSpectatorSeatingTest extends CardTestMultiPlayerBaseWithRangeAll {

    private static final String SEATING = "Spectator Seating";
    private static final String RED_ABILITY = "{T}: Add {R}";
    private static final String WHITE_ABILITY = "{T}: Add {W}";

    protected void assertOnlyMana(Player player, ManaType chosen, int amount) {
        ManaType[] all = new ManaType[]{
                ManaType.WHITE, ManaType.BLUE, ManaType.BLACK,
                ManaType.RED, ManaType.GREEN, ManaType.COLORLESS
        };
        for (ManaType type : all) {
            assertManaPool(player, type, type == chosen ? amount : 0);
        }
    }

    protected void assertNoMana(Player player) {
        assertManaPool(player, ManaType.WHITE, 0);
        assertManaPool(player, ManaType.BLUE, 0);
        assertManaPool(player, ManaType.BLACK, 0);
        assertManaPool(player, ManaType.RED, 0);
        assertManaPool(player, ManaType.GREEN, 0);
        assertManaPool(player, ManaType.COLORLESS, 0);
    }

    // The active player casts a free spell; while it is on the stack the leaving
    // players receive priority and concede. The active player then waits for the
    // stack to resolve, so every departure precedes its later land play in the
    // same main phase.
    protected void eliminateDuringMain(int turn, TestPlayer active, TestPlayer... leavers) {
        addCard(Zone.HAND, active, "Ornithopter", 1);
        castSpell(turn, PhaseStep.PRECOMBAT_MAIN, active, "Ornithopter");
        for (TestPlayer leaver : leavers) {
            concede(turn, PhaseStep.PRECOMBAT_MAIN, leaver);
        }
        waitStackResolved(turn, PhaseStep.PRECOMBAT_MAIN, active);
        for (TestPlayer leaver : leavers) {
            checkPlayerInGame("left before entry " + leaver.getName(), turn, PhaseStep.PRECOMBAT_MAIN, active, leaver, false);
        }
    }

    @Test
    public void ThreeActiveOpponentsEnterUntapped() {
        addCard(Zone.HAND, playerA, SEATING, 1);

        checkPlayerInGame("B in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        // checked immediately, with no stack resolution between entry and check
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, false, 1);
        assertHandCount(playerA, SEATING, 0);
    }

    @Test
    public void ExactlyTwoActiveOpponentsEnterUntapped() {
        addCard(Zone.HAND, playerA, SEATING, 1);

        eliminateDuringMain(1, playerA, playerB);
        checkPlayerInGame("C in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("untapped with two opponents", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, false, 1);
    }

    @Test
    public void OneActiveOpponentEntersTapped() {
        addCard(Zone.HAND, playerA, SEATING, 1);

        eliminateDuringMain(1, playerA, playerB, playerC);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("tapped with one opponent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
    }

    @Test
    public void SamePhaseEliminationIsObservedAtEntry() {
        addCard(Zone.HAND, playerA, SEATING, 1);

        // both opponents are present at the start of this same main phase
        checkPlayerInGame("B present in main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C present in main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D present in main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        eliminateDuringMain(1, playerA, playerB, playerC);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("tapped after same-phase elimination", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
    }

    @Test
    public void UntappedSeatingProducesExactlyOneRedImmediately() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, SEATING, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);
        checkPlayableAbility("red playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, RED_ABILITY, true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RED_ABILITY);
        checkPermanentTapped("tapped for mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(SEATING, true, 1);
        assertOnlyMana(playerA, ManaType.RED, 1);
    }

    @Test
    public void UntappedSeatingProducesExactlyOneWhiteImmediately() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, SEATING, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("untapped on entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);
        checkPlayableAbility("white playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY);
        checkPermanentTapped("tapped for mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(SEATING, true, 1);
        assertOnlyMana(playerA, ManaType.WHITE, 1);
    }

    @Test
    public void TappedEntryCannotActivateEitherManaAbility() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, SEATING, 1);

        eliminateDuringMain(1, playerA, playerB, playerC);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("tapped with one opponent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);
        checkPlayableAbility("red not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, RED_ABILITY, false);
        checkPlayableAbility("white not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, WHITE_ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
        assertNoMana(playerA);
    }

    @Test
    public void PlayerCEntryUsesPlayerCOpponents() {
        addCard(Zone.HAND, playerC, SEATING, 1);

        eliminateDuringMain(3, playerC, playerB);
        checkPlayerInGame("A in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, true);
        checkPlayerInGame("D in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, SEATING);
        checkPermanentTapped("C seating untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, SEATING, false, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerC, SEATING, 1);
        assertPermanentCount(playerA, SEATING, 0);
        assertTappedCount(SEATING, false, 1);
    }

    @Test
    public void PlayerCWithOneOpponentEntersTapped() {
        addCard(Zone.HAND, playerC, SEATING, 1);

        eliminateDuringMain(3, playerC, playerA, playerB);
        checkPlayerInGame("D in game", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, SEATING);
        checkPermanentTapped("C seating tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerC, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
    }

    @Test
    public void FlickerReevaluatesAfterOpponentElimination() {
        addCard(Zone.HAND, playerA, SEATING, 1);
        addCard(Zone.HAND, playerA, "Ghostly Flicker", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("initial untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);

        eliminateDuringMain(1, playerA, playerB, playerC);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        checkPermanentTapped("seating still untapped before flicker", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ghostly Flicker", SEATING + "^Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("returned tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, SEATING, 1);
        assertPermanentCount(playerA, "Island", 3);
        assertTappedCount(SEATING, true, 1);
        Assert.assertEquals("owner stays A", playerA.getId(), getPermanent(SEATING, playerA).getOwnerId());
        Assert.assertTrue("returned seating tapped", getPermanent(SEATING, playerA).isTapped());
    }

    @Test
    public void CropRotationAppliesOwnEntryReplacement() {
        // In this multiplayer game the starting player draws on turn 1, so the
        // search happens in upkeep (before the draw) and non-land fillers keep
        // the later draw safe without adding another eligible land.
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, SEATING, 1);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        addCard(Zone.HAND, playerA, "Mountain", 1);

        activateManaAbility(1, PhaseStep.UPKEEP, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.UPKEEP, playerA, "Crop Rotation");
        setChoice(playerA, "Forest");
        // B and C concede while Crop Rotation is on the stack, before it resolves
        concede(1, PhaseStep.UPKEEP, playerB);
        concede(1, PhaseStep.UPKEEP, playerC);
        addTarget(playerA, SEATING);
        waitStackResolved(1, PhaseStep.UPKEEP, playerA);
        checkPlayerInGame("B left", 1, PhaseStep.UPKEEP, playerA, playerB, false);
        checkPlayerInGame("C left", 1, PhaseStep.UPKEEP, playerA, playerC, false);
        checkPlayerInGame("D in game", 1, PhaseStep.UPKEEP, playerA, playerD, true);
        checkPermanentTapped("searched seating tapped", 1, PhaseStep.UPKEEP, playerA, playerA, SEATING, true, 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        checkPermanentCount("mountain played", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Mountain", 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Crop Rotation", 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, SEATING, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, SEATING, 0);
        assertHandCount(playerA, SEATING, 0);
        assertHandCount(playerA, "Mountain", 0);
        assertTappedCount(SEATING, true, 1);
    }

    @Test
    public void PithingNeedleDoesNotProhibitSeatingMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 1);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);
        addCard(Zone.HAND, playerA, SEATING, 1);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, SEATING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Pithing Needle", 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("seating untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);
        checkPlayableAbility("red still playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, RED_ABILITY, true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RED_ABILITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
        assertOnlyMana(playerA, ManaType.RED, 1);
    }

    @Test
    public void RootMazeStillForcesTappedWithThreeOpponents() {
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze", 1);
        addCard(Zone.HAND, playerA, SEATING, 1);

        checkPlayerInGame("B in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        // two entry replacements apply; A orders them, Root Maze first
        setChoice(playerA, "Root Maze");
        checkPermanentTapped("root maze forces tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, SEATING, 1);
        assertTappedCount(SEATING, true, 1);
    }

    @Test
    public void BorrowedSeatingReentryCountsControllerNotOwner() {
        addCard(Zone.HAND, playerA, SEATING, 1);
        addCard(Zone.HAND, playerC, "Confiscate", 1);
        addCard(Zone.HAND, playerC, "Ghostly Flicker", 1);
        addCard(Zone.BATTLEFIELD, playerC, "Island", 9);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, SEATING);
        checkPermanentTapped("A seating untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, SEATING, false, 1);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Confiscate", SEATING);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerD);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPermanentCount("C controls seating", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, SEATING, 1);
        checkPermanentCount("A no longer controls seating", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, SEATING, 0);
        checkPlayerInGame("B left", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("D left", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, false);
        checkPlayerInGame("A remains", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, true);

        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Ghostly Flicker", SEATING + "^Island");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPermanentTapped("C seating returned tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, SEATING, true, 1);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerC, "Confiscate", 1);
        assertGraveyardCount(playerC, "Ghostly Flicker", 1);
        assertPermanentCount(playerC, SEATING, 1);
        assertPermanentCount(playerA, SEATING, 0);
        assertTappedCount(SEATING, true, 1);
        Assert.assertEquals("owner remains A", playerA.getId(), getPermanent(SEATING, playerC).getOwnerId());
        Assert.assertTrue("borrowed seating tapped", getPermanent(SEATING, playerC).isTapped());
    }
}
