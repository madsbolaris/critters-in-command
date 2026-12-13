package org.mage.test.cards.cic;

import mage.abilities.keyword.HasteAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedFinaleOfDevastationTest extends CardTestPlayerBase {

    @Test
    public void xZeroFetchesZeroManaValueCreature() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=0");
        setChoice(playerA, true);
        addTarget(playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 1);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, "Ornithopter", 0);
        assertGraveyardCount(playerA, "Finale of Devastation", 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void smallXFetchesFromLibraryWithoutPump() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Centaur Courser");
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=3");
        setChoice(playerA, true);
        addTarget(playerA, "Centaur Courser");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Centaur Courser", 1);
        assertPowerToughness(playerA, "Centaur Courser", 3, 3);
        assertAbility(playerA, "Centaur Courser", HasteAbility.getInstance(), false);
        assertLibraryCount(playerA, "Craw Wurm", 1);
        assertGraveyardCount(playerA, "Finale of Devastation", 1);
    }

    @Test
    public void graveyardFetchAfterDecliningLibrarySearch() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=2");
        setChoice(playerA, false);
        setChoice(playerA, true);
        setChoice(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertLibraryCount(playerA, "Craw Wurm", 1);
        assertPermanentCount(playerA, "Craw Wurm", 0);
        assertGraveyardCount(playerA, "Finale of Devastation", 1);
    }

    @Test
    public void xNineDoesNotPump() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Centaur Courser");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 11);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=9");
        setChoice(playerA, true);
        addTarget(playerA, "Centaur Courser");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Centaur Courser", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), false);
        assertPowerToughness(playerA, "Centaur Courser", 3, 3);
        assertAbility(playerA, "Centaur Courser", HasteAbility.getInstance(), false);
        assertTappedCount("Forest", true, 11);
    }

    @Test
    public void xTenPumpsControlledCreaturesAndGrantsHaste() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 12);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=10");
        setChoice(playerA, true);
        addTarget(playerA, "Craw Wurm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Craw Wurm", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 12, 12);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), true);
        assertPowerToughness(playerA, "Craw Wurm", 16, 14);
        assertAbility(playerA, "Craw Wurm", HasteAbility.getInstance(), true);
        assertPowerToughness(playerB, "Hill Giant", 3, 3);
        assertAbility(playerB, "Hill Giant", HasteAbility.getInstance(), false);
    }

    @Test
    public void xTenPumpEndsAtCleanup() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.HAND, playerA, "Finale of Devastation");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 12);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation");
        setChoice(playerA, "X=10");
        setChoice(playerA, true);
        addTarget(playerA, "Craw Wurm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPT("pumped before cleanup", 1, PhaseStep.END_TURN, playerA, "Craw Wurm", 16, 14);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertPermanentCount(playerA, "Craw Wurm", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), false);
        assertPowerToughness(playerA, "Craw Wurm", 6, 4);
        assertAbility(playerA, "Craw Wurm", HasteAbility.getInstance(), false);
    }
}
