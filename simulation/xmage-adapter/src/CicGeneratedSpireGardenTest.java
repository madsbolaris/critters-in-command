package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll;

import static org.junit.Assert.assertEquals;

public class CicGeneratedSpireGardenTest extends CardTestMultiPlayerBaseWithRangeAll {

    protected void assertOnlyMana(Player player, ManaType color) {
        assertManaPool(player, ManaType.WHITE, color == ManaType.WHITE ? 1 : 0);
        assertManaPool(player, ManaType.BLUE, color == ManaType.BLUE ? 1 : 0);
        assertManaPool(player, ManaType.BLACK, color == ManaType.BLACK ? 1 : 0);
        assertManaPool(player, ManaType.RED, color == ManaType.RED ? 1 : 0);
        assertManaPool(player, ManaType.GREEN, color == ManaType.GREEN ? 1 : 0);
        assertManaPool(player, ManaType.COLORLESS, color == ManaType.COLORLESS ? 1 : 0);
    }

    @Test
    public void ThreeActiveOpponentsEnterUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        checkPlayerInGame("B active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        // Check entry without passing priority or resolving any stack object.
        checkPermanentTapped("entry is immediately untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        checkPlayableAbility("red available immediately", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", true);
        checkPlayableAbility("green available immediately", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", false, 1);
    }

    @Test
    public void ExactlyTwoActiveOpponentsEnterUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        // Give the conceding player priority before the land play.
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B departed before entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C remains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D remains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("two opponents permit untapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", false, 1);
    }

    @Test
    public void OneActiveOpponentEntersTapped() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B excluded immediately", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C excluded immediately", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D remains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("one opponent causes tapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
    }

    @Test
    public void SamePhaseEliminationIsObservedAtEntry() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        checkPlayerInGame("B active at start of main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C active at start of main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D active at start of main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B left in this main phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C left in this main phase", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D still active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("current rather than turn-start count", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
    }

    @Test
    public void UntappedSpireProducesExactlyOneRedImmediately() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("untapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
        assertOnlyMana(playerA, ManaType.RED);
    }

    @Test
    public void UntappedSpireProducesExactlyOneGreenImmediately() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("untapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
        assertOnlyMana(playerA, ManaType.GREEN);
    }

    @Test
    public void TappedEntryCannotActivateEitherManaAbility() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B gone", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C gone", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D remains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("tapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        checkPlayableAbility("red tap cost unavailable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        checkPlayableAbility("green tap cost unavailable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
        assertOnlyMana(playerA, null);
    }

    @Test
    public void PlayerCEntryUsesPlayerCOpponents() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerC, "Spire Garden", 1);
        addCard(Zone.HAND, playerC, "Memnite", 1);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Memnite");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPlayerInGame("B departed", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("A is C's opponent", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, true);
        checkPlayerInGame("D is C's opponent", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Spire Garden");
        checkPermanentTapped("C has exactly two opponents", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, "Spire Garden", false, 1);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerC, "Spire Garden", 1);
        assertPermanentCount(playerA, "Spire Garden", 0);
        assertTappedCount("Spire Garden", false, 1);
    }

    @Test
    public void PlayerCWithOneOpponentEntersTapped() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerC, "Spire Garden", 1);
        addCard(Zone.HAND, playerC, "Memnite", 1);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Memnite");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPlayerInGame("A departed", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, false);
        checkPlayerInGame("B departed", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("D remains", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Spire Garden");
        checkPermanentTapped("C has only one opponent", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, "Spire Garden", true, 1);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerC, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
    }

    @Test
    public void FlickerReevaluatesAfterOpponentElimination() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Ghostly Flicker", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPlayerInGame("B initially active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C initially active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D initially active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        checkPermanentTapped("initial entry untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B gone before flicker", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C gone before flicker", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ghostly Flicker", "Spire Garden^Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("return is tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertPermanentCount(playerA, "Island", 3);
        assertTappedCount("Spire Garden", true, 1);
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertEquals(playerA.getId(), getPermanent("Spire Garden", playerA).getOwnerId());
        assertEquals(playerA.getId(), getPermanent("Spire Garden", playerA).getControllerId());
    }

    @Test
    public void CropRotationAppliesOwnEntryReplacement() {
        setStrictChooseMode(true);
        addCard(Zone.LIBRARY, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        addCard(Zone.HAND, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(1, PhaseStep.PRECOMBAT_MAIN, playerC);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayerInGame("B gone before search", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, false);
        checkPlayerInGame("C gone before search", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, false);
        checkPlayerInGame("D remains", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Forest");
        addTarget(playerA, "Spire Garden");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("search entry uses Spire replacement", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertTappedCount("Spire Garden", true, 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertGraveyardCount(playerA, "Crop Rotation", 1);
        assertLibraryCount(playerA, "Spire Garden", 0);
    }

    @Test
    public void PithingNeedleDoesNotProhibitSpireMana() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Spire Garden");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("Needle resolved before land", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPlayableAbility("named red mana ability exempt", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", true);
        checkPlayableAbility("named green mana ability exempt", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
        assertOnlyMana(playerA, ManaType.RED);
    }

    @Test
    public void RootMazeStillForcesTappedWithThreeOpponents() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze", 1);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        checkPlayerInGame("B active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, true);
        checkPlayerInGame("C active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerC, true);
        checkPlayerInGame("D active", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerD, true);
        setChoice(playerA, "Root Maze");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("Root Maze still forces tapped entry", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", true, 1);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Spire Garden", 1);
        assertTappedCount("Spire Garden", true, 1);
    }

    @Test
    public void BorrowedSpireReentryCountsControllerNotOwner() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Spire Garden", 1);
        addCard(Zone.HAND, playerC, "Confiscate", 1);
        addCard(Zone.HAND, playerC, "Ghostly Flicker", 1);
        addCard(Zone.BATTLEFIELD, playerC, "Island", 9);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Spire Garden");
        checkPermanentTapped("A initially controls untapped Spire", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, "Spire Garden", false, 1);
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerB);
        concede(3, PhaseStep.PRECOMBAT_MAIN, playerD);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Confiscate", "Spire Garden");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPermanentCount("Confiscate transferred Spire to C", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, "Spire Garden", 1);
        checkPermanentCount("A no longer controls Spire", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, "Spire Garden", 0);
        checkPermanentCount("Confiscate attached before flicker", 3, PhaseStep.PRECOMBAT_MAIN, playerC, "Confiscate", 1);
        checkPlayerInGame("B left before reentry", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerB, false);
        checkPlayerInGame("D left before reentry", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerD, false);
        checkPlayerInGame("owner A remains C's opponent", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, true);
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerC, "{T}: Add {U}");
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerC, "Ghostly Flicker", "Spire Garden^Island");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerC);
        checkPermanentTapped("C's returning Spire enters tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerC, "Spire Garden", true, 1);
        checkPermanentCount("flicker did not return control to owner", 3, PhaseStep.PRECOMBAT_MAIN, playerC, playerA, "Spire Garden", 0);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerC, "Spire Garden", 1);
        assertPermanentCount(playerA, "Spire Garden", 0);
        assertTappedCount("Spire Garden", true, 1);
        assertEquals(playerA.getId(), getPermanent("Spire Garden", playerC).getOwnerId());
        assertEquals(playerC.getId(), getPermanent("Spire Garden", playerC).getControllerId());
        assertPermanentCount(playerC, "Confiscate", 0);
        assertGraveyardCount(playerC, "Confiscate", 1);
        assertGraveyardCount(playerC, "Ghostly Flicker", 1);
    }
}
