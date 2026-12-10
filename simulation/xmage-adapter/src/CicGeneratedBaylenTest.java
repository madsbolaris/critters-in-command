package org.mage.test.cards.single.m3c;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBaylenTest extends CardTestPlayerBase {

    private static final String BAYLEN = "Baylen, the Haymaker";
    private static final String GOBLIN = "Goblin Token";
    private static final String TWO = "Tap two untapped tokens";
    private static final String THREE = "Tap three untapped tokens";
    private static final String FOUR = "Tap four untapped tokens";

    private void createFiveTokens() {
        createFiveTokens(PhaseStep.PRECOMBAT_MAIN);
    }

    private void createFiveTokens(PhaseStep step) {
        addCard(Zone.BATTLEFIELD, playerA, BAYLEN);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.HAND, playerA, "Krenko's Command");
        addCard(Zone.HAND, playerA, "Hordeling Outburst");
        castSpell(1, step, playerA, "Krenko's Command");
        waitStackResolved(1, step, playerA);
        castSpell(1, step, playerA, "Hordeling Outburst");
        waitStackResolved(1, step, playerA);
    }

    private void prepareDrawCard() {
        skipInitShuffling();
        addCard(Zone.LIBRARY, playerA, "Forest");
    }

    @Test
    public void manaAbilityTapsTwoTokensAndAddsChosenMana() {
        setStrictChooseMode(true);
        createFiveTokens();
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TWO);
        setChoice(playerA, "Goblin Token^Goblin Token");
        setChoice(playerA, "Green");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, GOBLIN, 5);
        assertTappedCount(GOBLIN, true, 2);
        assertTappedCount(GOBLIN, false, 3);
        assertManaPool(playerA, ManaType.GREEN, 1);
        assertTappedCount(BAYLEN, false, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void drawAbilityTapsThreeTokensAndDraws() {
        setStrictChooseMode(true);
        prepareDrawCard();
        createFiveTokens();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, THREE);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, 1);
        assertTappedCount(GOBLIN, true, 3);
        assertTappedCount(GOBLIN, false, 2);
        assertPermanentCount(playerA, BAYLEN, 1);
    }

    @Test
    public void pumpAbilityAddsThreeCountersAndTemporaryTrample() {
        setStrictChooseMode(true);
        createFiveTokens();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FOUR);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token^Goblin Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(GOBLIN, true, 4);
        assertTappedCount(GOBLIN, false, 1);
        assertCounterCount(playerA, BAYLEN, CounterType.P1P1, 3);
        assertPowerToughness(playerA, BAYLEN, 7, 6);
        assertAbility(playerA, BAYLEN, TrampleAbility.getInstance(), true);
    }

    @Test
    public void trampleExpiresAtCleanupButCountersRemain() {
        setStrictChooseMode(true);
        createFiveTokens();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FOUR);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token^Goblin Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertCounterCount(playerA, BAYLEN, CounterType.P1P1, 3);
        assertPowerToughness(playerA, BAYLEN, 7, 6);
        assertAbility(playerA, BAYLEN, TrampleAbility.getInstance(), false);
        assertTappedCount(GOBLIN, true, 4);
        assertTappedCount(GOBLIN, false, 1);
    }

    @Test
    public void costRejectsTappedNontokenAndOpponentPermanents() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BAYLEN);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Krenko's Command");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Krenko's Command");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krenko's Command");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Krenko's Command");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        attack(3, playerA, GOBLIN, playerB);
        checkPlayableAbility("Only one controlled untapped token remains", 3,
                PhaseStep.POSTCOMBAT_MAIN, playerA, TWO, false);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, GOBLIN, 2);
        assertPermanentCount(playerB, GOBLIN, 2);
        assertTappedCount(GOBLIN, true, 1);
        assertTappedCount(GOBLIN, false, 3);
        assertTappedCount("Grizzly Bears", false, 1);
        assertTappedCount(BAYLEN, false, 1);
        assertLife(playerB, 19);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void tapCostCanSelectSummoningSickShroudedTokens() {
        setStrictChooseMode(true);
        prepareDrawCard();
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Steely Resolve");
        // Resolve the enchantment before any tokens exist to pay mana costs.
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Steely Resolve");
        setChoice(playerA, "Goblin");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        createFiveTokens();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, THREE);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Steely Resolve", 1);
        assertPermanentCount(playerA, GOBLIN, 5);
        assertTappedCount(GOBLIN, true, 3);
        assertTappedCount(GOBLIN, false, 2);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, 1);
    }

    @Test
    public void counteredDrawAbilityKeepsPaidTokensTapped() {
        setStrictChooseMode(true);
        prepareDrawCard();
        // Finish setup in upkeep so the opponent responds only to Baylen.
        addCard(Zone.BATTLEFIELD, playerA, "Vedalken Orrery");
        createFiveTokens(PhaseStep.UPKEEP);
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, THREE);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability (Tap three untapped tokens");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerA, "Forest", 0);
        assertHandCount(playerA, 0);
        assertTappedCount(GOBLIN, true, 3);
        assertTappedCount(GOBLIN, false, 2);
        assertPermanentCount(playerA, BAYLEN, 1);
    }

    @Test
    public void drawAbilityResolvesAfterBaylenLeaves() {
        setStrictChooseMode(true);
        prepareDrawCard();
        addCard(Zone.BATTLEFIELD, playerA, "Vedalken Orrery");
        createFiveTokens(PhaseStep.UPKEEP);
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Unsummon");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, THREE);
        setChoice(playerA, "Goblin Token^Goblin Token^Goblin Token");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Unsummon");
        addTarget(playerB, BAYLEN);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Unsummon", 1);
        assertPermanentCount(playerA, BAYLEN, 0);
        assertHandCount(playerA, BAYLEN, 1);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, 2);
        assertTappedCount(GOBLIN, true, 3);
        assertTappedCount(GOBLIN, false, 2);
    }
}
