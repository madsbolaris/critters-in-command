package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedDelightedHalflingTest extends CardTestPlayerBase {

    private static final String HALFLING = "Delighted Halfling";
    private static final String ISAMARU = "Isamaru, Hound of Konda";
    private static final String THALIA = "Thalia, Guardian of Thraben";
    private static final String LIONS = "Savannah Lions";
    private static final String SHIVAN = "Shivan Dragon";
    private static final String COUNTERSPELL = "Counterspell";

    @Test
    public void colorlessAbilityAddsColorless() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTapped(HALFLING, true);
    }

    @Test
    public void conditionalManaCastsLegendarySpell() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.HAND, playerA, ISAMARU);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "White");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ISAMARU);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, ISAMARU, 1);
        assertHandCount(playerA, ISAMARU, 0);
        assertTapped(HALFLING, true);
    }

    @Test
    public void conditionalManaPaysLegendaryGeneric() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, THALIA);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, THALIA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, THALIA, 1);
        assertHandCount(playerA, THALIA, 0);
        assertTapped(HALFLING, true);
        assertTapped("Plains", true);
    }

    @Test
    public void conditionalManaCannotCastNonlegendary() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.HAND, playerA, LIONS);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "White");
        checkPlayableAbility("lions", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + LIONS, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, LIONS, 1);
        assertPermanentCount(playerA, LIONS, 0);
        assertTapped(HALFLING, true);
    }

    @Test
    public void legendarySpellCantBeCountered() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.HAND, playerA, ISAMARU);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, COUNTERSPELL);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "White");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ISAMARU);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, COUNTERSPELL, ISAMARU, ISAMARU);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, ISAMARU, 1);
        assertGraveyardCount(playerB, COUNTERSPELL, 1);
        assertGraveyardCount(playerA, ISAMARU, 0);
        assertHandCount(playerB, COUNTERSPELL, 0);
    }

    @Test
    public void colorlessPaidSpellIsCountered() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, THALIA);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, COUNTERSPELL);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, THALIA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, COUNTERSPELL, THALIA, THALIA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, THALIA, 1);
        assertPermanentCount(playerA, THALIA, 0);
        assertGraveyardCount(playerB, COUNTERSPELL, 1);
    }

    @Test
    public void conditionalManaCannotPayActivation() {
        // Sungrass Prairie's "{1}, {T}: Add " mana ability is reported playable by XMage's
        // mana-ability playability heuristic even with only restricted mana in pool, so a
        // non-mana activated ability with a mana cost (Shivan Dragon's firebreathing) is used.
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.BATTLEFIELD, playerA, SHIVAN);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Red");
        checkPlayableAbility("firebreathing", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{R}: ", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, SHIVAN, 5, 5);
        assertTapped(HALFLING, true);
    }

    @Test
    public void summoningSickHalflingCannotTap() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, HALFLING);

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HALFLING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("any color", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color", false);
        checkPlayableAbility("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HALFLING, 1);
        assertTapped(HALFLING, false);
    }

    @Test
    public void conditionalManaEmptiesBetweenSteps() {
        addCard(Zone.BATTLEFIELD, playerA, HALFLING);
        addCard(Zone.HAND, playerA, ISAMARU);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "White");
        checkPlayableAbility("after", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Isamaru", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, ISAMARU, 1);
        assertPermanentCount(playerA, ISAMARU, 0);
        assertTapped(HALFLING, true);
    }
}
