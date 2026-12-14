package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMoleModuleTest extends CardTestPlayerBase {

    private void setupLibraryForCombatTests() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        // last added is top: top first order is Lightning Bolt, Ichor Wellspring, Thornwood Falls, Giant Spider, Memnite
        addCard(Zone.LIBRARY, playerA, "Memnite");
        addCard(Zone.LIBRARY, playerA, "Giant Spider");
        addCard(Zone.LIBRARY, playerA, "Thornwood Falls");
        addCard(Zone.LIBRARY, playerA, "Ichor Wellspring");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
    }

    private void crewWithBearsAndAttack() {
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crew 2");
        setChoice(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, "Mole Module");
    }

    @Test
    public void crewMakesArtifactCreature() {
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crew 2");
        setChoice(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Grizzly Bears", true, 1);
        assertTappedCount("Mole Module", false, 1);
        assertPowerToughness(playerA, "Mole Module", 6, 6);
        assertType("Mole Module", CardType.CREATURE, SubType.VEHICLE);
        assertType("Mole Module", CardType.ARTIFACT, true);
    }

    @Test
    public void crewSumsPowerOfSeveralCreatures() {
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Memnite", 2);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crew 2");
        setChoice(playerA, "Memnite^Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Memnite", true, 2);
        assertType("Mole Module", CardType.CREATURE, SubType.VEHICLE);
    }

    @Test
    public void combatDamageMillsFourPutsChosenArtifact() {
        setStrictChooseMode(true);
        setupLibraryForCombatTests();
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        crewWithBearsAndAttack();
        setChoice(playerA, "Ichor Wellspring");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 14);
        assertPermanentCount(playerA, "Ichor Wellspring", 1);
        assertGraveyardCount(playerA, 3);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertGraveyardCount(playerA, "Thornwood Falls", 1);
        assertGraveyardCount(playerA, "Giant Spider", 1);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, "Memnite", 1);
        assertHandCount(playerA, 1);
    }

    @Test
    public void putLandUsesItsEntryReplacement() {
        setStrictChooseMode(true);
        setupLibraryForCombatTests();
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        crewWithBearsAndAttack();
        setChoice(playerA, "Thornwood Falls");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Thornwood Falls", 1);
        assertTappedCount("Thornwood Falls", true, 1);
        assertLife(playerA, 21);
        assertLife(playerB, 14);
        assertGraveyardCount(playerA, "Ichor Wellspring", 1);
        assertGraveyardCount(playerA, 3);
        assertLibraryCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void mayDeclineThePut() {
        setStrictChooseMode(true);
        setupLibraryForCombatTests();
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        crewWithBearsAndAttack();
        setChoice(playerA, TestPlayer.CHOICE_SKIP);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 14);
        assertGraveyardCount(playerA, 4);
        assertPermanentCount(playerA, "Ichor Wellspring", 0);
        assertPermanentCount(playerA, "Thornwood Falls", 0);
        assertPermanentCount(playerA, "Giant Spider", 0);
        assertLibraryCount(playerA, 1);
    }

    @Test
    public void menaceRejectsSingleBlocker() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves");

        crewWithBearsAndAttack();
        block(1, playerB, "Llanowar Elves", "Mole Module");

        setStopAt(1, PhaseStep.END_TURN);
        try {
            execute();
            Assert.fail("Single-creature block of a menace Vehicle must be rejected");
        } catch (UnsupportedOperationException e) {
            Assert.assertTrue("Unexpected message: " + e.getMessage(),
                    e.getMessage() != null && e.getMessage().contains("has to be blocked by 2 or more"));
        }
    }

    @Test
    public void menaceAllowsTwoBlockers() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Mole Module");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Elvish Mystic");

        crewWithBearsAndAttack();
        block(1, playerB, "Llanowar Elves", "Mole Module");
        block(1, playerB, "Elvish Mystic", "Mole Module");
        checkBlockers("x2 blockers", 1, playerB, "Llanowar Elves", "Elvish Mystic");

        // the pinned combat damage step asks the attacker's controller to divide
        // Mole Module's 6 damage among its two blockers (multi amount answer per blocker)
        setChoice(playerA, "X=3");
        setChoice(playerA, "X=3");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        // blocked: no combat damage to the player, so no trigger and nothing milled
        assertLife(playerB, 20);
        assertGraveyardCount(playerA, 0);
        assertLibraryCount(playerA, 4);
        // both blockers were legally declared and received the Vehicle's combat damage
        assertPermanentCount(playerB, "Llanowar Elves", 0);
        assertPermanentCount(playerB, "Elvish Mystic", 0);
        assertGraveyardCount(playerB, "Llanowar Elves", 1);
        assertGraveyardCount(playerB, "Elvish Mystic", 1);
        assertPermanentCount(playerA, "Mole Module", 1);
    }
}
