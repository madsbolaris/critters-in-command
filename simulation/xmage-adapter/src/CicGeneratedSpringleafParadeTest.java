package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSpringleafParadeTest extends CardTestPlayerBase {

    @Test
    public void createsXChangelingShapeshifters() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Springleaf Parade");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Springleaf Parade");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Springleaf Parade", 1);
        assertPermanentCount(playerA, "Shapeshifter Token", 2);
        assertPowerToughness(playerA, "Shapeshifter Token", 1, 1);
        assertSubtype("Shapeshifter Token", SubType.RABBIT);
        assertSubtype("Shapeshifter Token", SubType.ELF);
    }

    @Test
    public void changelingsAreRabbitsForQuestcaller() {
        addCard(Zone.BATTLEFIELD, playerA, "Valley Questcaller");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 2);
        addCard(Zone.HAND, playerA, "Springleaf Parade");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Springleaf Parade");
        setChoice(playerA, "X=1");
        // Valley Questcaller's scry 1 trigger: keep the card on top
        addTarget(playerA, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Shapeshifter Token", 1);
        assertPowerToughness(playerA, "Shapeshifter Token", 2, 2);
        assertLibraryCount(playerA, "Grizzly Bears", 2);
    }

    @Test
    public void shapeshifterTapsForAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Springleaf Parade");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Springleaf Parade");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        // granted "{T}: Add one mana of any color." — choose red
        setChoice(playerA, "Red");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Shapeshifter Token", 1);
        assertLife(playerB, 17);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertTapped("Shapeshifter Token", true);
    }

    @Test
    public void otherCreatureTokensTapForAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, "Head of the Homestead");
        addCard(Zone.HAND, playerA, "Springleaf Parade");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Springleaf Parade");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        // granted "{T}: Add one mana of any color." on a Rabbit token — choose red
        setChoice(playerA, "Red");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Springleaf Parade", 1);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertPermanentCount(playerA, "Shapeshifter Token", 0);
        assertTappedCount("Rabbit Token", true, 1);
        assertLife(playerB, 17);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
    }

    @Test
    public void nontokenCreatureHasNoManaAbility() {
        addCard(Zone.BATTLEFIELD, playerA, "Springleaf Parade");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        setStrictChooseMode(true);

        checkPlayableAbility("bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentsParadeGrantsNothing() {
        addCard(Zone.BATTLEFIELD, playerB, "Springleaf Parade");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Head of the Homestead");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("rabbits", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertPermanentCount(playerB, "Springleaf Parade", 1);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertLife(playerB, 20);
    }
}
