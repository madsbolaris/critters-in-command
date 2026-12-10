package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCityOfBrassTest extends CardTestPlayerBase {

    @Test
    public void producesWhiteAndTakesOneDamage() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "White");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 1);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void producesBlueAndTakesOneDamage() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Blue");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 1);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void producesBlackAndTakesOneDamage() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Black");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 1);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void producesRedAndTakesOneDamage() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Red");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 1);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void producesGreenAndTakesOneDamage() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void externalTapTriggersDamageWithoutMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Icy Manipulator");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB,
                "{1}, {T}: Tap target artifact, creature, or land", "City of Brass");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void tappingAlreadyTappedCityDoesNotRetrigger() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Icy Manipulator");
        addCard(Zone.BATTLEFIELD, playerB, "Icy Manipulator");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB,
                "{1}, {T}: Tap target artifact, creature, or land", "City of Brass");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB,
                "{1}, {T}: Tap target artifact, creature, or land", "City of Brass");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void damageTriggerCanBeCounteredButManaRemains() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability (Whenever");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 20);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void damageTriggerResolvesAfterCityLeaves() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Boomerang");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Boomerang", "City of Brass");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 0);
        assertHandCount(playerA, "City of Brass", 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void pithingNeedleDoesNotStopManaAbility() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "City of Brass");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void untappingThenRetappingTriggersAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "City of Brass");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 18);
        assertPermanentCount(playerA, "City of Brass", 1);
        assertTappedCount("City of Brass", true, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 2);
    }
}
