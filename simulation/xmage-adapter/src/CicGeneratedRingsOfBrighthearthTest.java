package org.mage.test.cards.cic;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;

public class CicGeneratedRingsOfBrighthearthTest extends CardTestPlayerBase {

    @Test
    public void payCopiesTheActivatedAbility() {
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Pyrite Spellbomb");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 3);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 2);
        assertGraveyardCount(playerA, "Pyrite Spellbomb", 1);
        assertTappedCount("Wastes", true, 3);
        assertLibraryCount(playerA, 1);
    }

    @Test
    public void declineMakesNoCopy() {
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Pyrite Spellbomb");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 3);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertGraveyardCount(playerA, "Pyrite Spellbomb", 1);
        assertTappedCount("Wastes", true, 1);
        assertTappedCount("Wastes", false, 2);
        assertLibraryCount(playerA, 2);
    }

    @Test
    public void manaAbilityDoesNotTrigger() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Wastes", true, 1);
        assertTappedCount("Wastes", false, 1);
        assertGraveyardCount(playerA, 0);
    }

    @Test
    public void copyKeepsTheOriginalTarget() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Prodigal Sorcerer");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Elvish Mystic");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: {this} deals 1 damage", "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, true);
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Llanowar Elves", 1);
        assertPermanentCount(playerB, "Elvish Mystic", 1);
        assertLife(playerB, 20);
        assertTappedCount("Wastes", true, 2);
    }

    @Test
    public void copyMayChooseANewTarget() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Prodigal Sorcerer");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Elvish Mystic");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: {this} deals 1 damage", "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, true);
        setChoice(playerA, true);
        addTarget(playerA, "Elvish Mystic");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Llanowar Elves", 1);
        assertGraveyardCount(playerB, "Elvish Mystic", 1);
        assertPermanentCount(playerB, "Llanowar Elves", 0);
        assertPermanentCount(playerB, "Elvish Mystic", 0);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentActivationDoesNotTrigger() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Prodigal Sorcerer");

        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: {this} deals 1 damage", "Llanowar Elves");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Llanowar Elves", 1);
        assertTappedCount("Wastes", false, 2);
        assertTapped("Prodigal Sorcerer", true);
    }

    @Test
    public void twoRingsCopyTwice() {
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Rings of Brighthearth", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Pyrite Spellbomb");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Whenever you activate an ability");
        setChoice(playerA, true);
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 3);
        assertLibraryCount(playerA, 0);
        assertTappedCount("Wastes", true, 5);
        assertGraveyardCount(playerA, "Pyrite Spellbomb", 1);
    }
}
