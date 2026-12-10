package org.mage.test.cards.cic;

import java.util.UUID;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.common.SimpleStaticAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;
import static org.junit.Assert.*;

public class CicGeneratedStoneCalendarTest extends CardTestCommanderDuelBase {
    public CicGeneratedStoneCalendarTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void calendar() { addCard(Zone.BATTLEFIELD, playerA, "Stone Calendar"); }
    private void lands(TestPlayer player, String name, int number) { addCard(Zone.BATTLEFIELD, player, name, number); }
    private void resolved(int turn, PhaseStep step, TestPlayer player, String name) {
        castSpell(turn, step, player, name);
        waitStackResolved(turn, step, player);
    }
    private void resolvedTarget(int turn, PhaseStep step, TestPlayer player, String name, String target) {
        castSpell(turn, step, player, name, target);
        waitStackResolved(turn, step, player);
    }
    private void emptyPool(int turn, PhaseStep step, TestPlayer player) {
        runCode("payment leaves no mana in the casting phase", turn, step, player, (info, acting, game) -> {
            assertManaPool(acting, ManaType.WHITE, 0);
            assertManaPool(acting, ManaType.BLUE, 0);
            assertManaPool(acting, ManaType.BLACK, 0);
            assertManaPool(acting, ManaType.RED, 0);
            assertManaPool(acting, ManaType.GREEN, 0);
            assertManaPool(acting, ManaType.COLORLESS, 0);
        });
    }

    @Test
    public void ChoosingOneReducesArtifactGenericCost() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("printed Dynamo cost is unchanged", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent dynamo = getPermanent("Thran Dynamo", playerA);
            assertNotNull(dynamo);
            assertEquals(4, dynamo.getManaValue());
            assertEquals("{4}", dynamo.getManaCost().getText());
            assertTrue(dynamo.getCardType(game).contains(CardType.ARTIFACT));
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Forest", true, 3);
        assertTappedCount("Stone Calendar", false, 1);
    }

    @Test
    public void ChoosingZeroKeepsOriginalArtifactCost() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        setChoice(playerA, "0");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Forest", true, 4);
        assertTappedCount("Stone Calendar", false, 1);
    }

    @Test
    public void ChoosingOneMakesSolRingFree() {
        setStrictChooseMode(true);
        calendar();
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Plains");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Sol Ring", false, 1);
        assertTappedCount("Plains", false, 1);
        assertTappedCount("Stone Calendar", false, 1);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
    }

    @Test
    public void AlreadyFreeSpellNeedsNoReductionChoice() {
        setStrictChooseMode(true);
        calendar();
        addCard(Zone.HAND, playerA, "Lotus Petal");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lotus Petal");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("zero printed generic cost", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertEquals(0, getPermanent("Lotus Petal", playerA).getManaValue());
            assertEquals("{0}", getPermanent("Lotus Petal", playerA).getManaCost().getText());
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Lotus Petal", 1);
        assertTappedCount("Lotus Petal", false, 1);
    }

    @Test
    public void ColoredOnlySpellNeedsNoReductionChoice() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Exploration");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Exploration");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Exploration", 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void ReductionPreservesColoredArtifactRequirement() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Etherium Sculptor");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Etherium Sculptor");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Etherium Sculptor", 1);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void ReductionPreservesExactColorlessRequirement() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Wastes", 1);
        lands(playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Reality Smasher");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reality Smasher");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("explicit colorless remains in printed cost", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertEquals("{4}{C}", getPermanent("Reality Smasher", playerA).getManaCost().getText());
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Reality Smasher", 1);
        assertTappedCount("Wastes", true, 1);
        assertTappedCount("Forest", true, 3);
    }

    @Test
    public void GenericReductionCannotPayBlueOrColorless() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 4);
        lands(playerA, "Island", 1);
        lands(playerA, "Wastes", 1);
        addCard(Zone.HAND, playerA, "Etherium Sculptor");
        addCard(Zone.HAND, playerA, "Reality Smasher");
        addCard(Zone.HAND, playerA, "Lightning Greaves");
        checkPlayableAbility("blue positive control", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Etherium Sculptor", true);
        checkPlayableAbility("colorless positive control", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Reality Smasher", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        setChoice(playerA, "0");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Greaves");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkManaPool("four actual green mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 4);
        checkManaPool("no blue mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "U", 0);
        checkManaPool("no colorless mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);
        checkPlayableAbility("green cannot replace blue", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Etherium Sculptor", false);
        checkPlayableAbility("green cannot replace explicit colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Reality Smasher", false);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertHandCount(playerA, "Etherium Sculptor", 1);
        assertHandCount(playerA, "Reality Smasher", 1);
        assertPermanentCount(playerA, "Etherium Sculptor", 0);
        assertPermanentCount(playerA, "Reality Smasher", 0);
        assertPermanentCount(playerA, "Lightning Greaves", 1);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Wastes", true, 1);
        assertTappedCount("Forest", true, 4);
    }

    @Test
    public void CreatureSpellCanReceiveReduction() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void EnchantmentSpellCanReceiveReduction() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Mountain", 1);
        lands(playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Fervor");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Fervor");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Fervor", 1);
        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void InstantSpellCanReceiveReductionOnOpponentTurn() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Naturalize");
        setChoice(playerA, "1");
        resolvedTarget(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Naturalize", "Sol Ring");
        emptyPool(2, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Naturalize", 1);
        assertTappedCount("Forest", true, 1);
        assertPermanentCount(playerA, "Stone Calendar", 1);
    }

    @Test
    public void SorcerySpellCanReceiveReduction() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 1);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Nature's Lore");
        setChoice(playerA, "1");
        addTarget(playerA, "Forest");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Nature's Lore");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Forest", 2);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Forest", false, 1);
        assertLibraryCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Nature's Lore", 1);
    }

    @Test
    public void TwoCalendarsEachReduceOne() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Stone Calendar", 2);
        lands(playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        setChoice(playerA, "1", 2);
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 2);
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void TwoCalendarsAllowIndependentZeroAndOneChoices() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Stone Calendar", 2);
        lands(playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        setChoice(playerA, "0");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 2);
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Forest", true, 3);
    }

    @Test
    public void ReductionStopsPromptingAtZeroGeneric() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Stone Calendar", 2);
        addCard(Zone.HAND, playerA, "Sol Ring");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Stone Calendar", 2);
        assertTappedCount("Sol Ring", false, 1);
        assertTappedCount("Stone Calendar", false, 2);
    }

    @Test
    public void CalendarAndInspectorAddMandatoryAndOptionalReductions() {
        setStrictChooseMode(true);
        calendar();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        lands(playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertPermanentCount(playerA, "Foundry Inspector", 1);
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void OpponentCalendarDoesNotReduceYourCosts() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerB, "Stone Calendar");
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Sol Ring");
        checkPlayableAbility("opponent source cannot make A's Ring free", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        checkPlayableAbility("same cast prefix with actual funding", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("A really pays one", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest", true, 1);
        setChoice(playerB, "1");
        resolved(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Sol Ring");
        emptyPool(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Stone Calendar", 0);
        assertPermanentCount(playerB, "Stone Calendar", 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Sol Ring", false, 2);
    }

    @Test
    public void ConfiscateTransfersOptionalReductionNotOwnership() {
        setStrictChooseMode(true);
        calendar();
        lands(playerB, "Island", 6);
        addCard(Zone.HAND, playerB, "Confiscate");
        addCard(Zone.HAND, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Sol Ring");
        checkPlayableAbility("A's before-transfer free Ring", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolvedTarget(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Confiscate", "Stone Calendar");
        emptyPool(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPermanentTapped("Confiscate paid six", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Island", true, 6);
        setChoice(playerB, "1");
        resolved(2, PhaseStep.POSTCOMBAT_MAIN, playerB, "Sol Ring");
        emptyPool(2, PhaseStep.POSTCOMBAT_MAIN, playerB);
        checkPlayableAbility("A no longer has a free Ring", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        runCode("ownership does not follow control", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Stone Calendar", playerB);
            assertNotNull(p);
            assertEquals(playerA.getId(), p.getOwnerId());
            assertEquals(playerB.getId(), game.getControllerId(p.getId()));
        });
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Confiscate", 1);
        assertPermanentCount(playerB, "Stone Calendar", 1);
        assertPermanentCount(playerA, "Stone Calendar", 0);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertHandCount(playerA, "Sol Ring", 1);
        assertTappedCount("Island", true, 6);
    }

    @Test
    public void TappedCalendarStillOffersDiscount() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.HAND, playerA, "Sol Ring");
        setChoice(playerA, true);
        resolvedTarget(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", "Stone Calendar");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("Twiddle really tapped the source", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", true, 1);
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Stone Calendar", true, 1);
    }

    @Test
    public void AbilityRemovalStopsOptionalDiscount() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Forest", 2);
        lands(playerA, "Island", 1);
        lands(playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "March of the Machines");
        addCard(Zone.HAND, playerA, "Humble");
        addCard(Zone.HAND, playerA, "Sol Ring");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "March of the Machines");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("white source reserved for Humble", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains", false, 1);
        checkPT("printed five animates as 5/5", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", 5, 5);
        checkPlayableAbility("discount exists before Humble", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        setChoice(playerA, "1");
        resolvedTarget(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Humble", "Stone Calendar");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("Humble removes the free-cast permission", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        runCode("animated Calendar has lost its battlefield abilities", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Stone Calendar", playerA);
            assertNotNull(p);
            assertTrue(p.getCardType(game).contains(CardType.ARTIFACT));
            assertTrue(p.getCardType(game).contains(CardType.CREATURE));
            for (Ability ability : p.getAbilities(game)) {
                assertNotEquals(Zone.BATTLEFIELD, ability.getZone());
            }
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertPermanentCount(playerA, "March of the Machines", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertHandCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Humble", 1);
        assertPowerToughness(playerA, "Stone Calendar", 0, 1);
        assertTappedCount("Forest", true, 2);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Plains", true, 1);
    }

    @Test
    public void BouncedCalendarNoLongerOffersDiscount() {
        setStrictChooseMode(true);
        calendar();
        lands(playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Boomerang");
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Forest");
        checkPlayableAbility("free Ring before bounce with no funding", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolvedTarget(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Boomerang", "Stone Calendar");
        emptyPool(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPlayableAbility("Ring is not free after bounce", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        checkPlayableAbility("one mana restores normal playability", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolved(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertHandCount(playerA, "Stone Calendar", 1);
        assertPermanentCount(playerA, "Stone Calendar", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Boomerang", 1);
        assertTappedCount("Island", true, 2);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void DestroyedCalendarNoLongerOffersDiscount() {
        setStrictChooseMode(true);
        calendar();
        lands(playerB, "Forest", 2);
        addCard(Zone.HAND, playerB, "Naturalize");
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Mountain");
        checkPlayableAbility("free Ring before destruction", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolvedTarget(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Naturalize", "Stone Calendar");
        emptyPool(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPlayableAbility("Ring requires mana after destruction", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        checkPlayableAbility("normal one-mana positive control", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolved(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Stone Calendar", 1);
        assertPermanentCount(playerA, "Stone Calendar", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Naturalize", 1);
        assertTappedCount("Forest", true, 2);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void FlickerRestoresExactlyOneOptionalDiscount() {
        setStrictChooseMode(true);
        calendar();
        lands(playerA, "Plains", 1);
        lands(playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Flicker");
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        final int[] oldCounter = new int[1];
        final UUID[] calendarId = new UUID[1];
        runCode("record original incarnation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Stone Calendar", playerA);
            calendarId[0] = p.getId();
            oldCounter[0] = p.getZoneChangeCounter(game);
        });
        setChoice(playerA, "1");
        resolvedTarget(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Flicker", "Stone Calendar");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("Flicker returned a fresh incarnation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Stone Calendar", playerA);
            assertNotNull(p);
            assertEquals(calendarId[0], p.getId());
            assertTrue(p.getZoneChangeCounter(game) > oldCounter[0]);
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(p.getId()));
        });
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertGraveyardCount(playerA, "Flicker", 1);
        assertTappedCount("Plains", true, 1);
        assertTappedCount("Forest", true, 3);
        assertExileCount(playerA, "Stone Calendar", 0);
    }

    @Test
    public void CalendarDoesNotDiscountItselfBeforeResolution() {
        setStrictChooseMode(true);
        lands(playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Stone Calendar");
        addCard(Zone.HAND, playerA, "Sol Ring");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", false);
        runCode("source still on stack, five paid before it exists", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertPermanentCount(playerA, "Stone Calendar", 0);
            assertTappedCount("Forest", true, 5);
            boolean found = false;
            for (Card card : game.getCards()) {
                if (card.getName().equals("Stone Calendar") && card.getOwnerId().equals(playerA.getId())) {
                    assertEquals(Zone.STACK, game.getState().getZone(card.getId()));
                    found = true;
                }
            }
            assertTrue(found);
        });
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTappedCount("Forest", true, 5);
        assertTappedCount("Stone Calendar", false, 1);
    }

    @Test
    public void ResolvedCalendarCanDiscountSecondCalendar() {
        setStrictChooseMode(true);
        lands(playerA, "Forest", 9);
        addCard(Zone.HAND, playerA, "Stone Calendar", 2);
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("first source has resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", 1);
        checkPermanentTapped("first source cost five", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest", true, 5);
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 2);
        assertHandCount(playerA, "Stone Calendar", 0);
        assertTappedCount("Forest", true, 9);
        assertTappedCount("Stone Calendar", false, 2);
    }

    @Test
    public void CounteredCalendarNeverOffersDiscount() {
        setStrictChooseMode(true);
        lands(playerA, "Forest", 5);
        lands(playerB, "Island", 2);
        addCard(Zone.HAND, playerA, "Stone Calendar");
        addCard(Zone.HAND, playerB, "Counterspell");
        addCard(Zone.HAND, playerA, "Sol Ring");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Stone Calendar");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("source was countered", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Calendar", 1);
        checkPermanentTapped("source actually cost five", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest", true, 5);
        checkPlayableAbility("countered source cannot make Ring free", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        checkPermanentTapped("Counterspell actually paid two blue", 1, PhaseStep.BEGIN_COMBAT, playerB, "Island", true, 2);
        emptyPool(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayableAbility("same Ring prefix after actual untap", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        resolved(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        emptyPool(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(playerA, "Stone Calendar", 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertPermanentCount(playerA, "Stone Calendar", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Forest", false, 4);
        assertTappedCount("Island", false, 2);
    }

    @Test
    public void OptionalReductionAppliesAfterCommanderTax() {
        setStrictChooseMode(true);
        calendar();
        addCard(Zone.COMMAND, playerA, "Hope of Ghirapur");
        lands(playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Boomerang");
        setChoice(playerA, "1");
        resolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hope of Ghirapur");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("first commander cast is genuinely free", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 2);
        runCode("first commander left command", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertCommandZoneCount(playerA, "Hope of Ghirapur", 0);
            Permanent hope = getPermanent("Hope of Ghirapur", playerA);
            assertNotNull(hope);
            assertTrue(player.getCommandersIds().contains(hope.getId()));
        });
        setChoice(playerA, true);
        resolvedTarget(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boomerang", "Hope of Ghirapur");
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("real commander replacement returns it to command", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertCommandZoneCount(playerA, "Hope of Ghirapur", 1);
            assertPermanentCount(playerA, "Hope of Ghirapur", 0);
            assertHandCount(playerA, "Hope of Ghirapur", 0);
            assertTappedCount("Island", true, 2);
        });
        setChoice(playerA, "1");
        resolved(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Hope of Ghirapur");
        emptyPool(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Hope of Ghirapur", 1);
        assertCommandZoneCount(playerA, "Hope of Ghirapur", 0);
        assertHandCount(playerA, "Hope of Ghirapur", 0);
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertGraveyardCount(playerA, "Boomerang", 1);
        assertTappedCount("Island", true, 2);
    }

    @Test
    public void CalendarPrintedCostAndStaticAbilityAreExact() {
        setStrictChooseMode(true);
        calendar();
        runCode("printed Calendar and only its battlefield static ability", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Stone Calendar", playerA);
            assertNotNull(p);
            assertTrue(p.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(p.getCardType(game).contains(CardType.CREATURE));
            assertEquals(5, p.getManaValue());
            assertEquals("{5}", p.getManaCost().getText());
            int battlefieldAbilities = 0;
            for (Ability ability : p.getAbilities(game)) {
                if (ability.getZone() == Zone.BATTLEFIELD) {
                    battlefieldAbilities++;
                    assertTrue(ability instanceof SimpleStaticAbility);
                    assertFalse(ability instanceof ActivatedAbility);
                    assertEquals("spells you cast cost up to {1} less to cast.", ability.getRule());
                }
            }
            assertEquals(1, battlefieldAbilities);
        });
        emptyPool(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertPermanentCount(playerA, "Stone Calendar", 1);
        assertTappedCount("Stone Calendar", false, 1);
        assertLife(playerA, 40);
        assertLife(playerB, 40);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
    }
}
