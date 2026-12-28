package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedEnduringVitalityTest extends CardTestPlayerBase {

    private static final String VITALITY = "Enduring Vitality";
    private static final String BOLT = "Lightning Bolt";
    private static final String BEARS = "Grizzly Bears";

    @Test
    public void diesReturnsAsEnchantment() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, BOLT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, BOLT, VITALITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, VITALITY, 1);
        assertGraveyardCount(playerA, VITALITY, 0);
        assertType(VITALITY, CardType.ENCHANTMENT, true);
        assertType(VITALITY, CardType.CREATURE, false);
        assertNotSubtype(VITALITY, SubType.ELK);
        assertNotSubtype(VITALITY, SubType.GLIMMER);
        assertGraveyardCount(playerB, BOLT, 1);
    }

    @Test
    public void returnedEnchantmentDiesForGood() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, BOLT);
        addCard(Zone.HAND, playerB, "Disenchant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, BOLT, VITALITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Disenchant", VITALITY);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, VITALITY, 0);
        assertGraveyardCount(playerA, VITALITY, 1);
        assertGraveyardCount(playerB, BOLT, 1);
        assertGraveyardCount(playerB, "Disenchant", 1);
    }

    @Test
    public void returnDoesNotTriggerCreatureEnters() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.BATTLEFIELD, playerA, "Impact Tremors");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, BOLT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, BOLT, VITALITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, VITALITY, 1);
        assertType(VITALITY, CardType.CREATURE, false);
        assertType(VITALITY, CardType.ENCHANTMENT, true);
        assertLife(playerB, 20);
    }

    @Test
    public void vitalityTapsItselfForAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.HAND, playerA, BOLT);

        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 17);
        assertTapped(VITALITY, true);
        assertGraveyardCount(playerA, BOLT, 1);
    }

    @Test
    public void grantsNontokenCreatureMana() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.HAND, playerA, BOLT, 2);

        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 14);
        assertTapped(BEARS, true);
        assertTapped(VITALITY, true);
        assertGraveyardCount(playerA, BOLT, 2);
    }

    @Test
    public void returnedEnchantmentStillGrantsMana() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.HAND, playerA, BOLT, 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, BOLT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, BOLT, VITALITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerA);
        checkPlayableAbility("no second red", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, VITALITY, 1);
        assertType(VITALITY, CardType.CREATURE, false);
        assertLife(playerB, 17);
        assertTapped(BEARS, true);
        assertTapped(VITALITY, false);
        assertHandCount(playerA, BOLT, 1);
    }

    @Test
    public void summoningSickVitalityCannotTap() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, VITALITY);
        addCard(Zone.HAND, playerA, BOLT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, VITALITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("sick", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, VITALITY, 1);
        assertHandCount(playerA, BOLT, 1);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentsVitalityGrantsNothing() {
        addCard(Zone.BATTLEFIELD, playerB, VITALITY);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.HAND, playerA, BOLT);

        checkPlayableAbility("bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BOLT, 1);
        assertLife(playerB, 20);
        assertTapped(BEARS, false);
    }

    @Test
    public void vitalityHasVigilance() {
        addCard(Zone.BATTLEFIELD, playerA, VITALITY);

        attack(1, playerA, VITALITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerB, 17);
        assertTapped(VITALITY, false);
    }
}
