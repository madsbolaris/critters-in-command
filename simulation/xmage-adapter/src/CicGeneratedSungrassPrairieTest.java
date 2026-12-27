package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSungrassPrairieTest extends CardTestPlayerBase {

    private static final String PRAIRIE = "Sungrass Prairie";
    private static final String PRAIRIE_ABILITY = "{1}, {T}: Add ";

    @Test
    public void colorlessPaysTheGenericCost() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY);
        checkManaPool("green after activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("white after activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        checkManaPool("colorless spent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);
        checkLife("no life paid during step", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(PRAIRIE, true, 1);
        assertTappedCount("Wastes", true, 1);
    }

    @Test
    public void coloredManaPaysTheGenericCost() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY);
        checkManaPool("green after activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("white after activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        checkManaPool("red spent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(PRAIRIE, true, 1);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void forestFundsPrairie() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY);
        checkManaPool("exactly one green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("one white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PRAIRIE, true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void cannotActivateWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.HAND, playerA, "Watchwolf");

        // With no other mana source, the Prairie cannot produce its {G}{W}, so a {G}{W} spell is not castable.
        checkPlayableAbility("no mana to fund prairie", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Watchwolf", false);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        checkManaPool("no white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 0);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PRAIRIE, false, 1);
        assertHandCount(playerA, "Watchwolf", 1);
        assertPermanentCount(playerA, "Watchwolf", 0);
    }

    @Test
    public void tappedPrairieCannotActivate() {
        // Player B's permanents are not untapped during player A's turn 1 untap step.
        addCard(Zone.BATTLEFIELD, playerB, PRAIRIE, 1, true);
        addCard(Zone.BATTLEFIELD, playerB, "Wastes");

        checkPermanentTapped("prairie is tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerB, PRAIRIE, true, 1);
        checkPlayableAbility("tapped prairie", 1, PhaseStep.PRECOMBAT_MAIN, playerB, PRAIRIE_ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount("Wastes", false, 1);
        assertTappedCount(PRAIRIE, true, 1);
    }

    @Test
    public void prairieTapsOncePerTurn() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY);
        checkPlayableAbility("second activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY, false);
        checkManaPool("green once", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("white once", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTappedCount(PRAIRIE, true, 1);
        assertTappedCount("Wastes", true, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void prairieManaCastsGreenWhiteSpell() {
        addCard(Zone.BATTLEFIELD, playerA, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.HAND, playerA, "Watchwolf");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY);
        checkManaPool("green available without stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("white available without stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Watchwolf");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("watchwolf resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Watchwolf", 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Watchwolf", 1);
        assertHandCount(playerA, "Watchwolf", 0);
        assertTappedCount(PRAIRIE, true, 1);
        assertTappedCount("Wastes", true, 1);
    }

    @Test
    public void opponentsPrairieNotPlayable() {
        addCard(Zone.BATTLEFIELD, playerB, PRAIRIE);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("A has colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkPlayableAbility("opponent's prairie", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PRAIRIE_ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, PRAIRIE, 1);
        assertTappedCount(PRAIRIE, false, 1);
        assertTappedCount("Wastes", true, 1);
    }
}
