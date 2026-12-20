package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.abilities.mana.GreenManaAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAwakenTheWoodsTest extends CardTestPlayerBase {

    @Test
    public void xZeroCreatesNoTokens() {
        addCard(Zone.HAND, playerA, "Awaken the Woods");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest Dryad Token", 0);
        assertPermanentCount(playerB, "Forest Dryad Token", 0);
        assertGraveyardCount(playerA, "Awaken the Woods", 1);
        assertHandCount(playerA, "Awaken the Woods", 0);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void xTwoCreatesTwoForestDryadLandCreatures() {
        addCard(Zone.HAND, playerA, "Awaken the Woods");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount("Forest", true, 4);
        assertGraveyardCount(playerA, "Awaken the Woods", 1);
        assertPermanentCount(playerA, "Forest Dryad Token", 2);
        assertPowerToughness(playerA, "Forest Dryad Token", 1, 1);
        assertType("Forest Dryad Token", CardType.LAND, true);
        assertType("Forest Dryad Token", CardType.CREATURE, true);
        assertType("Forest Dryad Token", CardType.CREATURE, SubType.DRYAD);
        assertType("Forest Dryad Token", CardType.LAND, SubType.FOREST);
        assertColor(playerA, "Forest Dryad Token", ObjectColor.GREEN, true);
        assertColor(playerA, "Forest Dryad Token", ObjectColor.WHITE, false);
    }

    @Test
    public void tokenHasGreenManaAbility() {
        addCard(Zone.HAND, playerA, "Awaken the Woods");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest Dryad Token", 1);
        assertAbility(playerA, "Forest Dryad Token", new GreenManaAbility(), true);
    }

    @Test
    public void summoningSickDryadCannotPayForSpells() {
        addCard(Zone.HAND, playerA, "Awaken the Woods");
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("elves not castable", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Llanowar Elves", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount("Forest", true, 3);
        assertPermanentCount(playerA, "Forest Dryad Token", 1);
        assertTappedCount("Forest Dryad Token", false, 1);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
    }

    @Test
    public void tokensGoToTheCasterOnly() {
        addCard(Zone.HAND, playerA, "Awaken the Woods");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods");
        setChoice(playerA, "X=3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest Dryad Token", 3);
        assertPermanentCount(playerB, "Forest Dryad Token", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }
}
