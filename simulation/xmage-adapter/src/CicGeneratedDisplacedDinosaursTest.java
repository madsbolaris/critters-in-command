package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedDisplacedDinosaursTest extends CardTestPlayerBase {

    @Test
    public void artifactEntersAsSevenSevenDinosaur() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.HAND, playerA, "Memnite");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Memnite", 7, 7);
        assertType("Memnite", CardType.CREATURE, SubType.DINOSAUR);
        assertType("Memnite", CardType.ARTIFACT, true);
        assertPowerToughness(playerA, "Displaced Dinosaurs", 7, 7);
    }

    @Test
    public void legendaryLandBecomesSevenSevenCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.HAND, playerA, "Gaea's Cradle");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gaea's Cradle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Gaea's Cradle", 7, 7);
        assertType("Gaea's Cradle", CardType.CREATURE, SubType.DINOSAUR);
        assertType("Gaea's Cradle", CardType.LAND, true);
    }

    @Test
    public void legendaryCreatureBecomesSevenSeven() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Isamaru, Hound of Konda");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Isamaru, Hound of Konda");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Isamaru, Hound of Konda", 7, 7);
        assertSubtype("Isamaru, Hound of Konda", SubType.DINOSAUR);
    }

    @Test
    public void nonhistoricCreatureUnaffected() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertNotSubtype("Grizzly Bears", SubType.DINOSAUR);
    }

    @Test
    public void onlyEnteringPermanentsYouControl() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.HAND, playerB, "Memnite");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Memnite");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Ornithopter", 0, 2);
        assertNotSubtype("Ornithopter", SubType.DINOSAUR);
        assertPowerToughness(playerB, "Memnite", 1, 1);
        assertNotSubtype("Memnite", SubType.DINOSAUR);
    }

    @Test
    public void persistsAfterDisplacedLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, "Displaced Dinosaurs");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Memnite");
        addCard(Zone.HAND, playerA, "Unsummon");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Unsummon", "Displaced Dinosaurs");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Displaced Dinosaurs", 0);
        assertHandCount(playerA, "Displaced Dinosaurs", 1);
        assertPowerToughness(playerA, "Memnite", 7, 7);
        assertType("Memnite", CardType.CREATURE, SubType.DINOSAUR);
    }
}
