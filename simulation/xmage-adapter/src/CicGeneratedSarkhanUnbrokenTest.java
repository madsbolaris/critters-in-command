package org.mage.test.cards.cic;

import mage.abilities.keyword.FlyingAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

public class CicGeneratedSarkhanUnbrokenTest extends CardTestPlayerBase {
    private static final String SARKHAN = "Sarkhan Unbroken";

    private void commonSetup() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
    }

    private void onBattlefield() {
        commonSetup();
        addCard(Zone.BATTLEFIELD, playerA, SARKHAN);
    }

    private void loyalty(int amount) {
        assertCounterCount(playerA, SARKHAN, CounterType.LOYALTY, amount);
    }

    @Test
    public void castEntersWithFourLoyalty() {
        commonSetup();
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, SARKHAN);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, SARKHAN);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, SARKHAN, 1);
        loyalty(4);
        assertTappedCount("Mountain", true, 3);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Island", true, 1);
    }

    @Test
    public void plusOneDrawsAndAddsRed() {
        onBattlefield();
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Island");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw");
        setChoice(playerA, "Red");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        loyalty(5);
        assertHandCount(playerA, "Island", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertLife(playerB, 17);
        assertLife(playerA, 20);
    }

    @Test
    public void plusOneAddsGreen() {
        onBattlefield();
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.LIBRARY, playerA, "Island");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        loyalty(5);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Island", 1);
    }

    @Test
    public void minusTwoCreatesFlyingDragon() {
        onBattlefield();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "-2: Create");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        loyalty(2);
        assertPermanentCount(playerA, "Dragon Token", 1);
        assertPowerToughness(playerA, "Dragon Token", 4, 4);
        assertAbility(playerA, "Dragon Token", FlyingAbility.getInstance(), true);
        Permanent dragon = getPermanent("Dragon Token", playerA);
        assertTrue(dragon.getColor(currentGame).isRed());
        assertFalse(dragon.getColor(currentGame).isMulticolored());
        assertTrue(dragon.isCreature(currentGame));
        assertHandCount(playerA, 0);
    }

    @Test
    public void oneLoyaltyAbilityPerTurn() {
        onBattlefield();
        addCard(Zone.LIBRARY, playerA, "Island", 2);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw");
        setChoice(playerA, "Red");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no second -2", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "-2: Create", false);
        checkPlayableAbility("no second +1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "+1: Draw", false);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "-2: Create");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.END_TURN);
        execute();
        loyalty(3);
        assertPermanentCount(playerA, "Dragon Token", 1);
        assertHandCount(playerA, "Island", 2);
    }

    @Test
    public void loyaltyAbilitiesAtSorcerySpeedOnly() {
        onBattlefield();
        checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw", true);
        checkPlayableAbility("minus eight", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "-8: Search", false);
        checkPlayableAbility("combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "+1: Draw", false);
        checkPlayableAbility("second main", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "-2: Create", true);
        checkPlayableAbility("opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw", false);
        setStopAt(2, PhaseStep.END_TURN);
        execute();
        loyalty(4);
    }

    @Test
    public void immortalSunForbidsLoyaltyAbilities() {
        onBattlefield();
        addCard(Zone.BATTLEFIELD, playerB, "The Immortal Sun");
        checkPlayableAbility("plus one", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw", false);
        checkPlayableAbility("minus two", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "-2: Create", false);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        loyalty(4);
    }

    @Test
    public void minusTwoTwiceLeavesZeroAndDies() {
        onBattlefield();
        addCard(Zone.LIBRARY, playerA, "Island");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "-2: Create");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "-2: Create");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(3, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, SARKHAN, 0);
        assertGraveyardCount(playerA, SARKHAN, 1);
        assertPermanentCount(playerA, "Dragon Token", 2);
    }

    @Test
    public void attackingCreatureRemovesLoyalty() {
        onBattlefield();
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        attack(2, playerB, "Hill Giant", SARKHAN);
        setStopAt(2, PhaseStep.END_TURN);
        execute();
        loyalty(1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void attackingCreaturesKillIt() {
        onBattlefield();
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant", 2);
        attack(2, playerB, "Hill Giant", SARKHAN);
        attack(2, playerB, "Hill Giant", SARKHAN);
        setStopAt(2, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, SARKHAN, 0);
        assertGraveyardCount(playerA, SARKHAN, 1);
        assertLife(playerA, 20);
    }

    @Test
    public void minusEightPutsDragonsOntoBattlefield() {
        onBattlefield();
        addCard(Zone.LIBRARY, playerA, "Shivan Dragon");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Shivan Dragon");
        addCard(Zone.LIBRARY, playerA, "Island", 8);
        for (int turn = 1; turn <= 7; turn += 2) {
            activateAbility(turn, PhaseStep.PRECOMBAT_MAIN, playerA, "+1: Draw");
            setChoice(playerA, "Red");
            waitStackResolved(turn, PhaseStep.PRECOMBAT_MAIN, playerA);
        }
        checkPlayableAbility("eight loyalty", 9, PhaseStep.PRECOMBAT_MAIN, playerA, "-8: Search", true);
        activateAbility(9, PhaseStep.PRECOMBAT_MAIN, playerA, "-8: Search");
        addTarget(playerA, "Shivan Dragon^Shivan Dragon");
        waitStackResolved(9, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(9, PhaseStep.END_TURN);
        execute();
        assertPermanentCount(playerA, "Shivan Dragon", 2);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, 1);
        assertHandCount(playerA, "Island", 8);
        assertPermanentCount(playerA, SARKHAN, 0);
        assertGraveyardCount(playerA, SARKHAN, 1);
    }
}
