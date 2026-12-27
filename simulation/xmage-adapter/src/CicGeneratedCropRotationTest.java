package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCropRotationTest extends CardTestPlayerBase {

    @Test
    public void sacrificesLandAndFetchesUntappedLand() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Plains");
        addTarget(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Plains", 0);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTapped("Mountain", false);
        assertGraveyardCount(playerA, "Crop Rotation", 1);
    }

    @Test
    public void sacrificesLandCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Dryad Arbor", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Dryad Arbor");
        addTarget(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Dryad Arbor", 1);
        assertPermanentCount(playerA, "Dryad Arbor", 0);
        assertPermanentCount(playerA, "Mountain", 1);
        assertGraveyardCount(playerA, "Crop Rotation", 1);
    }

    @Test
    public void noLandInLibraryStillSacrifices() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Crop Rotation", 1);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crop Rotation");
        setChoice(playerA, "Plains");
        addTarget(playerA, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Plains", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, 1);
        assertGraveyardCount(playerA, "Crop Rotation", 1);
    }
}
