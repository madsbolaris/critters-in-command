package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCavernOfSoulsTest extends CardTestPlayerBase {

    private void playCavernChoosingElf() {
        addCard(Zone.HAND, playerA, "Cavern of Souls");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cavern of Souls");
        setChoice(playerA, "Elf");
    }

    private void addCounterspellToB() {
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");
    }

    @Test
    public void cavernTapsForColorless() {
        setStrictChooseMode(true);
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Cavern of Souls", 1);
        assertTappedCount("Cavern of Souls", true, 1);
    }

    @Test
    public void conditionalManaCastsChosenType() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Llanowar Elves", 0);
        assertTappedCount("Cavern of Souls", true, 1);
    }

    @Test
    public void conditionalManaPaysChosenTypeGeneric() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Elvish Visionary");
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Black");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Elvish Visionary");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Elvish Visionary", 1);
        assertHandCount(playerA, "Elvish Visionary", 0);
        assertTappedCount("Cavern of Souls", true, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void conditionalManaCannotCastOtherType() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkPlayableAbility("bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void conditionalManaCannotCastNoncreature() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Giant Growth");
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        checkPlayableAbility("growth", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Giant Growth", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Giant Growth", 1);
        assertGraveyardCount(playerA, "Giant Growth", 0);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
    }

    @Test
    public void chosenTypeSpellCantBeCountered() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCounterspellToB();
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Green");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Llanowar Elves", "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertGraveyardCount(playerA, "Llanowar Elves", 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }

    @Test
    public void colorlessPaidSpellIsCountered() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Elvish Visionary");
        addCounterspellToB();
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Elvish Visionary");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Elvish Visionary", "Elvish Visionary");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Elvish Visionary", 1);
        assertPermanentCount(playerA, "Elvish Visionary", 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertTappedCount("Cavern of Souls", true, 1);
    }

    @Test
    public void conditionalManaCannotPayActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Shivan Dragon");
        playCavernChoosingElf();

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Red");
        checkPlayableAbility("firebreathing", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{R}: ", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Shivan Dragon", 5, 5);
        assertTappedCount("Cavern of Souls", true, 1);
    }
}
