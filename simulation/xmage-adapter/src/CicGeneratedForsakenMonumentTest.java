package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedForsakenMonumentTest extends CardTestPlayerBase {

    @Test
    public void colorlessLandTapAddsExtraColorless() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless after wastes", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Wastes", true, 1);
        assertPermanentCount(playerA, "Forsaken Monument", 1);
    }

    @Test
    public void colorlessPairAddsOneExtraColorless() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        checkManaPool("colorless after sol ring", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 3);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Sol Ring", true, 1);
        assertPermanentCount(playerA, "Forsaken Monument", 1);
    }

    @Test
    public void coloredTapAddsNothingExtra() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkManaPool("green after forest", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no colorless after forest", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void opponentsTapDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerB, "Wastes");

        activateManaAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {C}");
        checkManaPool("opponent colorless", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "C", 1);
        checkManaPool("controller no colorless", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Wastes", true, 1);
        assertPermanentCount(playerA, "Forsaken Monument", 1);
    }

    @Test
    public void anthemBoostsOnlyYourColorlessCreatures() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPowerToughness(playerA, "Ornithopter", 2, 4);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertPowerToughness(playerB, "Ornithopter", 0, 2);
    }

    @Test
    public void colorlessSpellGainsTwoLife() {
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        checkLife("life gained before spell resolves", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 22);
        checkPermanentCount("sol ring still on stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring", 0);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 22);
        assertPermanentCount(playerA, "Sol Ring", 1);
    }

    @Test
    public void coloredSpellGainsNothing() {
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void opponentsColorlessSpellGainsNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument");
        addCard(Zone.HAND, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Forest");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Sol Ring");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPermanentCount(playerB, "Sol Ring", 1);
    }

    @Test
    public void monumentCastDoesNotTriggerItself() {
        addCard(Zone.HAND, playerA, "Forsaken Monument");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("five colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 5);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forsaken Monument");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertPermanentCount(playerA, "Forsaken Monument", 1);
        assertTappedCount("Wastes", true, 5);
    }
}
