package org.mage.test.cards.cic;

import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.constants.AbilityType;
import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;
import static org.junit.Assert.*;

public class CicGeneratedFoundryInspectorTest extends CardTestCommanderDuelBase {
    public CicGeneratedFoundryInspectorTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void setupTest() {
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
    }

    private void noPool(Player player) {
        assertManaPool(player, ManaType.WHITE, 0);
        assertManaPool(player, ManaType.BLUE, 0);
        assertManaPool(player, ManaType.BLACK, 0);
        assertManaPool(player, ManaType.RED, 0);
        assertManaPool(player, ManaType.GREEN, 0);
        assertManaPool(player, ManaType.COLORLESS, 0);
    }

    private void castA(String card) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, card, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("no unspent or generated mana after " + card, 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> noPool(playerA));
    }

    private void castA(String card, String target) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, card, target, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("no unspent mana after " + card, 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> noPool(playerA));
    }

    @Test
    public void ThranDynamoCostsThreeWithOneInspector() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        castA("Thran Dynamo");
        runCode("printed cost is unchanged", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent dynamo = getPermanent("Thran Dynamo", playerA);
            assertEquals(4, dynamo.getManaValue());
            assertEquals("{4}", dynamo.getManaCost().getText());
        });
        execute();
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Plains", true, 3);
        assertTappedCount("Foundry Inspector", false, 1);
        noPool(playerA);
    }

    @Test
    public void SolRingCostsZeroWithoutProducingMana() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Sol Ring");
        castA("Sol Ring");
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, 2);
        assertTappedCount("Foundry Inspector", false, 1);
        assertTappedCount("Sol Ring", false, 1);
        noPool(playerA);
    }

    @Test
    public void ZeroCostArtifactRemainsFree() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Lotus Petal");
        castA("Lotus Petal");
        execute();
        assertPermanentCount(playerA, "Lotus Petal", 1);
        assertPermanentCount(playerA, 2);
        assertTappedCount("Foundry Inspector", false, 1);
        noPool(playerA);
    }

    @Test
    public void TwoInspectorsReduceTwoGenericMana() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        castA("Thran Dynamo");
        execute();
        assertPermanentCount(playerA, "Foundry Inspector", 2);
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertTappedCount("Plains", true, 2);
        assertTappedCount("Foundry Inspector", false, 2);
        noPool(playerA);
    }

    @Test
    public void ExcessInspectorsCannotReduceBelowZero() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector", 3);
        addCard(Zone.HAND, playerA, "Sol Ring");
        castA("Sol Ring");
        execute();
        assertPermanentCount(playerA, "Foundry Inspector", 3);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, 4);
        assertTappedCount("Foundry Inspector", false, 3);
        noPool(playerA);
    }

    @Test
    public void ColoredArtifactKeepsItsBlueRequirement() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Etherium Sculptor");
        castA("Etherium Sculptor");
        execute();
        assertPermanentCount(playerA, "Etherium Sculptor", 1);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Foundry Inspector", false, 1);
        noPool(playerA);
    }

    @Test
    public void GenericReductionCannotSubstituteForBlue() {
        setupTest();
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Etherium Sculptor");
        activateAbility(1, PhaseStep.UPKEEP, playerA, "{T}: Add {U}.");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}.");
        checkManaPool("green actually in pool", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkPermanentTapped("blue source unavailable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", true, 1);
        checkPlayableAbility("green cannot pay blue", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Etherium Sculptor", false);
        checkPlayableAbility("blue available after real untap", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Etherium Sculptor", true);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Etherium Sculptor", false);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("one blue consumed", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> noPool(playerA));
        execute();
        assertPermanentCount(playerA, "Etherium Sculptor", 1);
        assertTappedCount("Forest", false, 1);
        assertTappedCount("Island", true, 1);
        noPool(playerA);
    }

    @Test
    public void NonartifactCreatureGetsNoDiscount() {
        setupTest();
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        activateAbility(1, PhaseStep.UPKEEP, playerA, "{T}: Add {W}.");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}.");
        checkManaPool("one green only", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkPlayableAbility("green alone cannot cast Bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", false);
        checkPlayableAbility("full cost positive control", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", true);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears", false);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("full cost consumed", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> noPool(playerA));
        execute();
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Plains", true, 1);
        noPool(playerA);
    }

    @Test
    public void NonartifactEnchantmentGetsNoDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Fervor");
        castA("Fervor");
        execute();
        assertPermanentCount(playerA, "Fervor", 1);
        assertTappedCount("Mountain", true, 3);
        noPool(playerA);
    }

    @Test
    public void NonartifactInstantGetsNoDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Boomerang");
        castA("Boomerang", "Sol Ring");
        execute();
        assertGraveyardCount(playerA, "Boomerang", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertHandCount(playerB, "Sol Ring", 1);
        assertTappedCount("Island", true, 2);
        noPool(playerA);
    }

    @Test
    public void NonartifactSorceryGetsNoDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Nature's Lore");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addTarget(playerA, "Forest");
        castA("Nature's Lore");
        execute();
        assertGraveyardCount(playerA, "Nature's Lore", 1);
        assertPermanentCount(playerA, "Forest", 3);
        assertLibraryCount(playerA, "Forest", 0);
        assertTappedCount("Forest", true, 2);
        assertTappedCount("Forest", false, 1);
        noPool(playerA);
    }

    @Test
    public void ArtifactCreatureStillGetsDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Myr Retriever");
        castA("Myr Retriever");
        runCode("artifact creature", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent retriever = getPermanent("Myr Retriever", playerA);
            assertTrue(retriever.getCardType(game).contains(CardType.ARTIFACT));
            assertTrue(retriever.getCardType(game).contains(CardType.CREATURE));
            assertEquals(2, retriever.getManaValue());
        });
        execute();
        assertPermanentCount(playerA, "Myr Retriever", 1);
        assertTappedCount("Plains", true, 1);
        noPool(playerA);
    }

    @Test
    public void OpponentInspectorDoesNotDiscountYourSpells() {
        setupTest();
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerA, "Plains");
        addCard(Zone.HAND, playerB, "Sol Ring");
        checkPlayableAbility("A cannot use B's reducer", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        checkPlayableAbility("B receives discount", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Sol Ring", true);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Sol Ring", false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        runCode("B did not receive mana", 2, PhaseStep.PRECOMBAT_MAIN, playerB, (info, player, game) -> noPool(playerB));
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains");
        checkPlayableAbility("same A ability with full payment", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring", false);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("A paid one", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> noPool(playerA));
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Foundry Inspector", 1);
        assertTappedCount("Plains", true, 1);
        noPool(playerA);
        noPool(playerB);
    }

    @Test
    public void ControlMagicTransfersDiscountButNotOwnership() {
        setupTest();
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 4);
        addCard(Zone.HAND, playerB, "Control Magic");
        addCard(Zone.HAND, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Sol Ring");
        checkPlayableAbility("owner initially has discount", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Control Magic", "Foundry Inspector", false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Sol Ring", false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        runCode("source ownership and control", 2, PhaseStep.BEGIN_COMBAT, playerB, (info, player, game) -> {
            Permanent source = getPermanent("Foundry Inspector", playerB);
            assertNotNull(source);
            assertEquals(playerA.getId(), game.getOwnerId(source));
            assertEquals(playerB.getId(), game.getControllerId(source.getId()));
            noPool(playerB);
        });
        checkPlayableAbility("former controller has no discount", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);
        execute();
        assertPermanentCount(playerA, "Foundry Inspector", 0);
        assertPermanentCount(playerB, "Foundry Inspector", 1);
        assertPermanentCount(playerB, "Control Magic", 1);
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertTappedCount("Island", true, 4);
        noPool(playerB);
    }

    @Test
    public void TappedInspectorStillReducesCosts() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.HAND, playerA, "Sol Ring");
        setChoice(playerA, true);
        castA("Twiddle", "Foundry Inspector");
        checkPermanentTapped("source tapped before artifact cast", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Foundry Inspector", true, 1);
        castA("Sol Ring");
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount("Foundry Inspector", true, 1);
        assertTappedCount("Island", true, 1);
        noPool(playerA);
    }

    @Test
    public void HumbleRemovesCostReduction() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Humble");
        addCard(Zone.HAND, playerA, "Sol Ring");
        checkPlayableAbility("discount before Humble", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castA("Humble", "Foundry Inspector");
        checkPlayableAbility("no discount after Humble", 1, PhaseStep.BEGIN_COMBAT, playerA, "Cast Sol Ring", false);
        runCode("printed static ability removed before cleanup", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Foundry Inspector", playerA);
            for (Ability ability : source.getAbilities(game)) {
                if (ability.getZone() == Zone.BATTLEFIELD) {
                    assertFalse(ability.getRule().contains("cost {1} less to cast"));
                }
            }
            assertPowerToughness(playerA, "Foundry Inspector", 0, 1);
        });
        execute();
        assertPowerToughness(playerA, "Foundry Inspector", 0, 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Humble", 1);
        assertTappedCount("Plains", true, 2);
        assertTappedCount("Foundry Inspector", false, 1);
        noPool(playerA);
    }

    @Test
    public void BouncingInspectorRemovesCostReduction() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Boomerang");
        addCard(Zone.HAND, playerA, "Sol Ring");
        checkPlayableAbility("discount before bounce", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castA("Boomerang", "Foundry Inspector");
        checkPlayableAbility("bounced source does not reduce", 1, PhaseStep.BEGIN_COMBAT, playerA, "Cast Sol Ring", false);
        execute();
        assertHandCount(playerA, "Foundry Inspector", 1);
        assertPermanentCount(playerA, "Foundry Inspector", 0);
        assertHandCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Boomerang", 1);
        assertTappedCount("Island", true, 2);
        noPool(playerA);
    }

    @Test
    public void DestroyedInspectorNoLongerReducesCosts() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Naturalize");
        addCard(Zone.HAND, playerA, "Sol Ring");
        checkPlayableAbility("discount before destruction", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castA("Naturalize", "Foundry Inspector");
        checkPlayableAbility("no discount after destruction", 1, PhaseStep.BEGIN_COMBAT, playerA, "Cast Sol Ring", false);
        execute();
        assertGraveyardCount(playerA, "Foundry Inspector", 1);
        assertPermanentCount(playerA, "Foundry Inspector", 0);
        assertGraveyardCount(playerA, "Naturalize", 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Plains", true, 1);
        noPool(playerA);
    }

    @Test
    public void FlickerRestoresExactlyOneDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Flicker");
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        final int[] counters = new int[2];
        runCode("capture original incarnation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Foundry Inspector", playerA);
            assertNotNull(source);
            counters[0] = source.getZoneChangeCounter(game);
        });
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}.");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}.");
        castA("Flicker", "Foundry Inspector");
        runCode("returned incarnation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Foundry Inspector", playerA);
            assertNotNull(source);
            counters[1] = source.getZoneChangeCounter(game);
            assertTrue(counters[1] > counters[0]);
            assertPermanentCount(playerA, "Foundry Inspector", 1);
        });
        castA("Thran Dynamo");
        execute();
        assertTrue(counters[1] > counters[0]);
        assertPermanentCount(playerA, "Foundry Inspector", 1);
        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertGraveyardCount(playerA, "Flicker", 1);
        assertTappedCount("Mountain", true, 3);
        assertTappedCount("Plains", true, 2);
        noPool(playerA);
    }

    @Test
    public void InspectorCannotReduceItsOwnCastWithoutAnotherSource() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Sol Ring");
        castA("Foundry Inspector");
        castA("Sol Ring");
        execute();
        assertPermanentCount(playerA, "Foundry Inspector", 1);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTappedCount("Plains", true, 3);
        noPool(playerA);
    }

    @Test
    public void FirstInspectorDiscountsCastingSecondInspector() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Foundry Inspector");
        castA("Foundry Inspector");
        execute();
        assertPermanentCount(playerA, "Foundry Inspector", 2);
        assertTappedCount("Plains", true, 2);
        assertTappedCount("Foundry Inspector", false, 2);
        noPool(playerA);
    }

    @Test
    public void CounteredInspectorNeverGrantsDiscount() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerA, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.HAND, playerB, "Counterspell");
        checkPlayableAbility("funded Sol Ring positive control", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Foundry Inspector", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Foundry Inspector", "Foundry Inspector");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPlayableAbility("countered source provides no discount", 1, PhaseStep.BEGIN_COMBAT, playerA, "Cast Sol Ring", false);
        execute();
        assertGraveyardCount(playerA, "Foundry Inspector", 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertPermanentCount(playerA, "Foundry Inspector", 0);
        assertHandCount(playerA, "Sol Ring", 1);
        assertTappedCount("Plains", true, 3);
        assertTappedCount("Island", true, 2);
        noPool(playerA);
        noPool(playerB);
    }

    @Test
    public void InspectorReducesGenericCommanderTax() {
        setupTest();
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.COMMAND, playerA, "Hope of Ghirapur");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 3);
        addCard(Zone.HAND, playerB, "Murder");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hope of Ghirapur", false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("first commander cast free", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            assertPermanentCount(playerA, "Hope of Ghirapur", 1);
            assertCommandZoneCount(playerA, "Hope of Ghirapur", 0);
            assertTappedCount("Plains", false, 2);
            noPool(playerA);
        });
        setChoice(playerA, true);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Hope of Ghirapur", false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        runCode("actual commander return", 2, PhaseStep.BEGIN_COMBAT, playerB, (info, player, game) -> {
            assertCommandZoneCount(playerA, "Hope of Ghirapur", 1);
            assertPermanentCount(playerA, "Hope of Ghirapur", 0);
            noPool(playerB);
        });
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Hope of Ghirapur", false);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("second commander payment", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> noPool(playerA));
        execute();
        assertPermanentCount(playerA, "Hope of Ghirapur", 1);
        assertPermanentCount(playerA, "Foundry Inspector", 1);
        assertCommandZoneCount(playerA, "Hope of Ghirapur", 0);
        assertGraveyardCount(playerB, "Murder", 1);
        assertTappedCount("Plains", true, 2);
        assertTappedCount("Swamp", true, 3);
        noPool(playerA);
    }

    @Test
    public void InspectorPrintedCharacteristicsAndAbilityAreExact() {
        setupTest();
        addCard(Zone.BATTLEFIELD, playerA, "Foundry Inspector");
        addCard(Zone.HAND, playerA, "Sol Ring");
        castA("Sol Ring");
        runCode("printed identity and battlefield static ability", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Foundry Inspector", playerA);
            assertNotNull(source);
            assertTrue(source.getCardType(game).contains(CardType.ARTIFACT));
            assertTrue(source.getCardType(game).contains(CardType.CREATURE));
            assertTrue(source.getSubtype(game).contains(SubType.CONSTRUCT));
            assertEquals("{3}", source.getManaCost().getText());
            assertEquals(3, source.getManaValue());
            assertEquals(3, source.getPower().getValue());
            assertEquals(2, source.getToughness().getValue());
            int battlefieldAbilities = 0;
            for (Ability ability : source.getAbilities(game)) {
                if (ability.getZone() != Zone.BATTLEFIELD) {
                    continue;
                }
                battlefieldAbilities++;
                assertEquals(AbilityType.STATIC, ability.getAbilityType());
                assertFalse(ability instanceof ActivatedAbility);
                assertTrue(ability.getRule().contains("Artifact spells you cast cost {1} less to cast"));
            }
            assertEquals(1, battlefieldAbilities);
        });
        execute();
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPowerToughness(playerA, "Foundry Inspector", 3, 2);
        assertTappedCount("Foundry Inspector", false, 1);
        noPool(playerA);
    }
}
