package org.mage.test.cards.cic;

import mage.constants.Zone;
import mage.constants.PhaseStep;
import mage.constants.ManaType;
import mage.constants.CardType;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMoxDiamondTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep LATE = PhaseStep.POSTCOMBAT_MAIN;

    private void moxAndLand(String land) {
        addCard(Zone.HAND, playerA, "Mox Diamond", 1);
        addCard(Zone.HAND, playerA, land, 1);
        setStrictChooseMode(true);
        setStopAt(1, LATE);
    }

    private void payEntry(String land) {
        setChoice(playerA, true);
        // TargetCardInHand is selected through the pinned harness target queue.
        addTarget(playerA, land);
    }

    private void castPaid(String land) {
        payEntry(land);
        castSpell(1, MAIN, playerA, "Mox Diamond");
        waitStackResolved(1, MAIN, playerA);
    }

    private void assertPaid(String land) {
        assertPermanentCount(playerA, "Mox Diamond", 1);
        assertGraveyardCount(playerA, "Mox Diamond", 0);
        assertGraveyardCount(playerA, land, 1);
        assertHandCount(playerA, land, 0);
    }

    private void assertOnlyMana(ManaType color, int amount) {
        assertManaPool(playerA, ManaType.WHITE, color == ManaType.WHITE ? amount : 0);
        assertManaPool(playerA, ManaType.BLUE, color == ManaType.BLUE ? amount : 0);
        assertManaPool(playerA, ManaType.BLACK, color == ManaType.BLACK ? amount : 0);
        assertManaPool(playerA, ManaType.RED, color == ManaType.RED ? amount : 0);
        assertManaPool(playerA, ManaType.GREEN, color == ManaType.GREEN ? amount : 0);
        assertManaPool(playerA, ManaType.COLORLESS, color == ManaType.COLORLESS ? amount : 0);
    }

    private void manaSetup(String color) {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        castPaid("Forest");
        setChoice(playerA, color);
        activateManaAbility(1, MAIN, playerA, "{T}: Add");
        checkPermanentTapped("Mana ability paid its tap immediately", 1, MAIN, playerA,
                "Mox Diamond", true, 1);
    }

    private void assertManaEntry(ManaType color) {
        assertPaid("Forest");
        assertTappedCount("Mox Diamond", true, 1);
        assertOnlyMana(color, 1);
    }

    private void assertFailedEntry() {
        assertPermanentCount(playerA, "Mox Diamond", 0);
        assertGraveyardCount(playerA, "Mox Diamond", 1);
        assertGraveyardCount(playerB, "Mox Diamond", 0);
        assertHandCount(playerA, "Mox Diamond", 0);
    }

    private void unpayableCast() {
        setStrictChooseMode(true);
        setStopAt(1, LATE);
        checkPlayableAbility("Zero-cost spell is legal without a discard", 1, MAIN,
                playerA, "Cast Mox Diamond", true);
        castSpell(1, MAIN, playerA, "Mox Diamond");
        waitStackResolved(1, MAIN, playerA);
    }

    private void flickerSetup(boolean secondLand) {
        moxAndLand("Forest");
        if (secondLand) {
            addCard(Zone.HAND, playerA, "Mountain", 1);
        }
        addCard(Zone.HAND, playerA, "Ghostly Flicker", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);
    }

    private void prepayFlicker() {
        activateManaAbility(1, MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, MAIN, playerA, "{T}: Add {U}");
        activateManaAbility(1, MAIN, playerA, "{T}: Add {U}");
    }

    @Test
    public void DiscardBasicLandPermitsUntappedEntry() {
        moxAndLand("Forest");
        castPaid("Forest");
        execute();
        assertPaid("Forest");
        assertTappedCount("Mox Diamond", false, 1);
        assertPermanentCount(playerA, "Forest", 0);
    }

    @Test
    public void DiscardNonbasicLandPermitsEntry() {
        moxAndLand("Taiga");
        addCard(Zone.HAND, playerA, "Forest", 1);
        castPaid("Taiga");
        execute();
        assertPaid("Taiga");
        assertTappedCount("Mox Diamond", false, 1);
        assertHandCount(playerA, "Forest", 1);
        assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void ArtifactLandIsLegalDiscard() {
        moxAndLand("Tree of Tales");
        addCard(Zone.HAND, playerA, "Forest", 1);
        castPaid("Tree of Tales");
        execute();
        assertPaid("Tree of Tales");
        assertTappedCount("Mox Diamond", false, 1);
        assertPermanentCount(playerA, "Tree of Tales", 0);
        assertHandCount(playerA, "Forest", 1);
        assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void MayDeclineEvenWithLandInHand() {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 1);
        addCard(Zone.HAND, playerB, "Stifle", 1);
        checkPlayableAbility("Declining is not a casting restriction", 1, MAIN,
                playerA, "Cast Mox Diamond", true);
        setChoice(playerA, false);
        castSpell(1, MAIN, playerA, "Mox Diamond");
        waitStackResolved(1, MAIN, playerA);
        checkPlayableAbility("No entry trigger after refusal", 1, LATE, playerB, "Cast Stifle", false);
        execute();
        assertFailedEntry();
        assertHandCount(playerA, "Forest", 1);
        assertGraveyardCount(playerA, "Forest", 0);
        assertHandCount(playerB, "Stifle", 1);
    }

    @Test
    public void CastWithoutLandGoesToGraveyard() {
        addCard(Zone.HAND, playerA, "Mox Diamond", 1);
        unpayableCast();
        execute();
        assertFailedEntry();
        assertHandCount(playerA, 0);
    }

    @Test
    public void NonlandCannotPayReplacement() {
        addCard(Zone.HAND, playerA, "Mox Diamond", 1);
        addCard(Zone.HAND, playerA, "Grizzly Bears", 1);
        unpayableCast();
        execute();
        assertFailedEntry();
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void OpponentLandCannotPayReplacement() {
        addCard(Zone.HAND, playerA, "Mox Diamond", 1);
        addCard(Zone.HAND, playerB, "Forest", 1);
        unpayableCast();
        execute();
        assertFailedEntry();
        assertHandCount(playerA, 0);
        assertHandCount(playerB, "Forest", 1);
        assertGraveyardCount(playerB, "Forest", 0);
    }

    @Test
    public void CounteredMoxNeverDiscardsLand() {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell", 1);
        castSpell(1, MAIN, playerA, "Mox Diamond", false);
        castSpell(1, MAIN, playerB, "Counterspell", "Mox Diamond");
        waitStackResolved(1, MAIN, playerB);
        waitStackResolved(1, MAIN, playerA);
        execute();
        assertFailedEntry();
        assertHandCount(playerA, "Forest", 1);
        assertGraveyardCount(playerA, "Forest", 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }

    @Test
    public void EntryTurnProducesExactlyOneWhite() {
        manaSetup("White");
        execute();
        assertManaEntry(ManaType.WHITE);
    }

    @Test
    public void EntryTurnProducesExactlyOneBlue() {
        manaSetup("Blue");
        execute();
        assertManaEntry(ManaType.BLUE);
    }

    @Test
    public void EntryTurnProducesExactlyOneBlack() {
        manaSetup("Black");
        execute();
        assertManaEntry(ManaType.BLACK);
    }

    @Test
    public void EntryTurnProducesExactlyOneRed() {
        manaSetup("Red");
        execute();
        assertManaEntry(ManaType.RED);
    }

    @Test
    public void EntryTurnProducesExactlyOneGreen() {
        manaSetup("Green");
        execute();
        assertManaEntry(ManaType.GREEN);
    }

    @Test
    public void TappedMoxCannotActivateAgain() {
        manaSetup("Green");
        checkPlayableAbility("Tap cost cannot be paid twice", 1, MAIN, playerA, "{T}: Add", false);
        execute();
        assertManaEntry(ManaType.GREEN);
    }

    @Test
    public void FlickerRequiresAnotherLandDiscard() {
        flickerSetup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Coretapper", 1);
        castPaid("Forest");
        prepayFlicker();
        setChoice(playerA, "Green");
        activateManaAbility(1, MAIN, playerA, "{T}: Add");
        activateAbility(1, MAIN, playerA,
                "Sacrifice {this}: Put two charge counters on target artifact", "Mox Diamond");
        waitStackResolved(1, MAIN, playerA);
        checkPermanentTapped("Old object is tapped", 1, MAIN, playerA, "Mox Diamond", true, 1);
        checkPermanentCounters("Old object has charge counters", 1, MAIN, playerA,
                "Mox Diamond", CounterType.CHARGE, 2);
        payEntry("Mountain");
        castSpell(1, MAIN, playerA, "Ghostly Flicker", "Mox Diamond^Island");
        waitStackResolved(1, MAIN, playerA);
        execute();
        assertPaid("Forest");
        assertGraveyardCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Mountain", 0);
        assertTappedCount("Mox Diamond", false, 1);
        assertCounterCount(playerA, "Mox Diamond", CounterType.CHARGE, 0);
        assertGraveyardCount(playerA, "Coretapper", 1);
        assertPermanentCount(playerA, "Coretapper", 0);
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, "Island", 3);
        assertOnlyMana(ManaType.GREEN, 1);
    }

    @Test
    public void DecliningFlickerEntryMovesMoxToGraveyard() {
        flickerSetup(true);
        castPaid("Forest");
        prepayFlicker();
        setChoice(playerA, false);
        castSpell(1, MAIN, playerA, "Ghostly Flicker", "Mox Diamond^Island");
        waitStackResolved(1, MAIN, playerA);
        execute();
        assertFailedEntry();
        assertGraveyardCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Forest", 0);
        assertHandCount(playerA, "Mountain", 1);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, "Island", 3);
    }

    @Test
    public void FlickerWithoutAnotherLandPreventsReturn() {
        flickerSetup(false);
        castPaid("Forest");
        prepayFlicker();
        castSpell(1, MAIN, playerA, "Ghostly Flicker", "Mox Diamond^Island");
        waitStackResolved(1, MAIN, playerA);
        execute();
        assertFailedEntry();
        assertGraveyardCount(playerA, "Forest", 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Ghostly Flicker", 1);
        assertPermanentCount(playerA, "Island", 3);
    }

    @Test
    public void AcquireUsesControllerHandAndPreservesOwner() {
        addCard(Zone.LIBRARY, playerB, "Mox Diamond", 1);
        addCard(Zone.HAND, playerB, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 2);
        addCard(Zone.HAND, playerB, "Naturalize", 1);
        addCard(Zone.HAND, playerA, "Acquire", 1);
        addCard(Zone.HAND, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        setStrictChooseMode(true);
        addTarget(playerA, "Mox Diamond");
        payEntry("Forest");
        castSpell(1, MAIN, playerA, "Acquire", playerB);
        waitStackResolved(1, MAIN, playerA);
        checkPermanentCount("Acquire gives A control", 1, MAIN, playerA, "Mox Diamond", 1);
        checkPermanentCount("Owner does not control acquired Mox", 1, MAIN,
                playerA, playerB, "Mox Diamond", 0);
        checkPermanentTapped("Acquired Mox enters untapped", 1, MAIN, playerA, "Mox Diamond", false, 1);
        checkGraveyardCount("Controller paid with own Forest", 1, MAIN, playerA, "Forest", 1);
        castSpell(1, LATE, playerB, "Naturalize", "Mox Diamond");
        waitStackResolved(1, LATE, playerB);
        setStopAt(1, LATE);
        execute();
        assertPermanentCount(playerA, "Mox Diamond", 0);
        assertPermanentCount(playerB, "Mox Diamond", 0);
        assertGraveyardCount(playerA, "Forest", 1);
        assertHandCount(playerA, "Forest", 0);
        assertHandCount(playerB, "Forest", 1);
        assertGraveyardCount(playerB, "Forest", 0);
        assertGraveyardCount(playerB, "Mox Diamond", 1);
        assertGraveyardCount(playerA, "Mox Diamond", 0);
        assertGraveyardCount(playerB, "Naturalize", 1);
    }

    @Test
    public void DeclinedAcquireMovesMoxToOriginalOwnerGraveyard() {
        addCard(Zone.LIBRARY, playerB, "Mox Diamond", 1);
        addCard(Zone.HAND, playerB, "Forest", 1);
        addCard(Zone.HAND, playerA, "Acquire", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        setStrictChooseMode(true);
        addTarget(playerA, "Mox Diamond");
        castSpell(1, MAIN, playerA, "Acquire", playerB);
        waitStackResolved(1, MAIN, playerA);
        setStopAt(1, LATE);
        execute();
        assertPermanentCount(playerA, "Mox Diamond", 0);
        assertPermanentCount(playerB, "Mox Diamond", 0);
        assertGraveyardCount(playerB, "Mox Diamond", 1);
        assertGraveyardCount(playerA, "Mox Diamond", 0);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, "Forest", 1);
        assertGraveyardCount(playerB, "Forest", 0);
        assertPermanentCount(playerA, "Island", 5);
        assertGraveyardCount(playerA, "Acquire", 1);
    }

    @Test
    public void PithingNeedleDoesNotProhibitMoxMana() {
        moxAndLand("Forest");
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateManaAbility(1, MAIN, playerA, "{T}: Add {U}");
        setChoice(playerA, "Mox Diamond");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, MAIN, playerA);
        castPaid("Forest");
        checkPlayableAbility("Needle exempts mana abilities", 1, MAIN, playerA, "{T}: Add", true);
        setChoice(playerA, "Green");
        activateManaAbility(1, MAIN, playerA, "{T}: Add");
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPaid("Forest");
        assertTappedCount("Mox Diamond", true, 1);
        assertOnlyMana(ManaType.GREEN, 1);
    }

    @Test
    public void AnimatedNewMoxCannotTapWithoutHaste() {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem", 1);
        addCard(Zone.HAND, playerA, "Karn's Touch", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        castPaid("Forest");
        activateManaAbility(1, LATE, playerA, "{T}: Add {U}");
        activateManaAbility(1, LATE, playerA, "{T}: Add {U}");
        castSpell(1, LATE, playerA, "Karn's Touch", "Mox Diamond");
        waitStackResolved(1, LATE, playerA);
        checkPT("Animated Mox survives as an Anthem-boosted creature", 1, LATE, playerA, "Mox Diamond", 1, 1);
        checkPlayableAbility("New creature cannot pay tap symbol without haste", 1, LATE, playerA, "{T}: Add", false);
        execute();
        assertPaid("Forest");
        assertPowerToughness(playerA, "Mox Diamond", 1, 1);
        assertTappedCount("Mox Diamond", false, 1);
        assertOnlyMana(ManaType.GREEN, 0);
        assertGraveyardCount(playerA, "Karn's Touch", 1);
    }

    @Test
    public void EntryDiscardIsNotAnETBTrigger() {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 1);
        addCard(Zone.HAND, playerB, "Stifle", 1);
        castPaid("Forest");
        checkPermanentCount("Entry already completed", 1, MAIN, playerA, "Mox Diamond", 1);
        checkGraveyardCount("Discard already completed before priority", 1, MAIN, playerA, "Forest", 1);
        checkPlayableAbility("No replacement on stack for Stifle", 1, LATE, playerB, "Cast Stifle", false);
        execute();
        assertPaid("Forest");
        assertTappedCount("Mox Diamond", false, 1);
        assertHandCount(playerB, "Stifle", 1);
        assertGraveyardCount(playerB, "Stifle", 0);
    }

    @Test
    public void BelloDoesNotAnimateZeroManaValueMox() {
        moxAndLand("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        castPaid("Forest");
        setChoice(playerA, "Green");
        activateManaAbility(1, MAIN, playerA, "{T}: Add");
        execute();
        assertNotType("Mox Diamond", CardType.CREATURE);
        assertPaid("Forest");
        assertTappedCount("Mox Diamond", true, 1);
        assertOnlyMana(ManaType.GREEN, 1);
        assertPermanentCount(playerA, "Bello, Bard of the Brambles", 1);
    }
}
