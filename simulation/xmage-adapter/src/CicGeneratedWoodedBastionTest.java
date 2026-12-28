package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedWoodedBastionTest extends CardTestPlayerBase {

    private static final String BASTION = "Wooded Bastion";
    private static final String TUSKER = "Kalonian Tusker";
    private static final String MARSHAL = "Benalish Marshal";

    @Test
    public void tapsForColorless() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        checkManaPool("no white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, true, 1);
    }

    @Test
    public void whitePaysForGreenGreen() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{G/W}, {T}: Add {G}{G}");
        checkManaPool("two green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 2);
        checkManaPool("no white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, true, 1);
        assertTappedCount("Plains", true, 1);
    }

    @Test
    public void greenPaysForGreenWhite() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{G/W}, {T}: Add {G}{W}");
        checkManaPool("one green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("one white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void greenPaysForWhiteWhite() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{G/W}, {T}: Add {W}{W}");
        checkManaPool("two white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 2);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void redCannotPayHybrid() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, TUSKER);

        setStrictChooseMode(true);

        checkPlayableAbility("tusker not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + TUSKER, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, false, 1);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, TUSKER, 1);
        assertPermanentCount(playerA, TUSKER, 0);
    }

    @Test
    public void colorlessCannotPayHybrid() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.HAND, playerA, TUSKER);

        setStrictChooseMode(true);

        checkPlayableAbility("tusker not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + TUSKER, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, false, 1);
        assertTappedCount("Wastes", false, 1);
        assertHandCount(playerA, TUSKER, 1);
        assertPermanentCount(playerA, TUSKER, 0);
    }

    @Test
    public void cannotFilterWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.HAND, playerA, TUSKER);

        setStrictChooseMode(true);

        checkPlayableAbility("tusker not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + TUSKER, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, false, 1);
        assertHandCount(playerA, TUSKER, 1);
        assertPermanentCount(playerA, TUSKER, 0);
    }

    @Test
    public void filterTapsTheBastion() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{G/W}, {T}: Add {G}{G}");
        checkManaPool("two green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 2);
        checkPermanentTapped("bastion tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, BASTION, true, 1);
        checkPermanentTapped("forest tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest", true, 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(BASTION, true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void filteredManaCastsWhiteWhiteSpell() {
        addCard(Zone.BATTLEFIELD, playerA, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, MARSHAL);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{G/W}, {T}: Add {W}{W}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        checkManaPool("three white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 3);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARSHAL);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, MARSHAL, 1);
        assertHandCount(playerA, MARSHAL, 0);
        assertTappedCount(BASTION, true, 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Plains", true, 1);
    }

    @Test
    public void opponentsBastionNotPlayable() {
        addCard(Zone.BATTLEFIELD, playerB, BASTION);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, TUSKER);

        setStrictChooseMode(true);

        checkPlayableAbility("tusker not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + TUSKER, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerB, BASTION, 1);
        assertTappedCount(BASTION, false, 1);
        assertTappedCount("Forest", false, 1);
        assertHandCount(playerA, TUSKER, 1);
        assertPermanentCount(playerA, TUSKER, 0);
    }
}
