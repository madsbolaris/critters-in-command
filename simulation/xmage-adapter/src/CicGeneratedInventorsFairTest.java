package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedInventorsFairTest extends CardTestPlayerBase {

    @Test
    public void metalcraftUpkeepGainsOneLife() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.HAND, playerA, "Memnite");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, "Ornithopter", 2);
        assertLife(playerA, 21);
        assertLife(playerB, 20);
    }

    @Test
    public void noMetalcraftNoLifeGain() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 2);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentArtifactsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter", 2);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 2);
        assertPermanentCount(playerB, "Ornithopter", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentUpkeepNoLifeGain() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.HAND, playerA, "Memnite");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, "Ornithopter", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void artifactDestroyedInResponseNoLifeGain() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Memnite");
        addCard(Zone.HAND, playerA, "Shatter");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(3, PhaseStep.UPKEEP, playerA, "Shatter", "Memnite");
        waitStackResolved(3, PhaseStep.UPKEEP, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Memnite", 0);
        assertGraveyardCount(playerA, "Memnite", 1);
        assertGraveyardCount(playerA, "Shatter", 1);
        assertPermanentCount(playerA, "Ornithopter", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapsForColorless() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.HAND, playerA, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Inventors' Fair", 1);
        assertTappedCount("Inventors' Fair", true, 1);
        assertHandCount(playerA, "Sol Ring", 0);
    }

    @Test
    public void tutorFindsArtifactWithMetalcraft() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        checkPlayableAbility("metalcraft", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}, Sacrifice", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}, Sacrifice");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Inventors' Fair", 0);
        assertGraveyardCount(playerA, "Inventors' Fair", 1);
        assertPermanentCount(playerA, "Ornithopter", 3);
        assertTappedCount("Island", true, 4);
    }

    @Test
    public void tutorUnavailableWithoutMetalcraft() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        checkPlayableAbility("no metalcraft", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}, Sacrifice", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Inventors' Fair", 1);
        assertGraveyardCount(playerA, "Inventors' Fair", 0);
        assertHandCount(playerA, "Sol Ring", 0);
        assertLibraryCount(playerA, "Sol Ring", 1);
    }

    @Test
    public void tutorIgnoresOpponentArtifacts() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter", 2);
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        checkPlayableAbility("no metalcraft", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}, Sacrifice", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Inventors' Fair", 1);
        assertGraveyardCount(playerA, "Inventors' Fair", 0);
        assertHandCount(playerA, "Sol Ring", 0);
        assertLibraryCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerB, "Ornithopter", 2);
    }

    @Test
    public void tutorResolvesAfterArtifactLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, "Inventors' Fair");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Shatter");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}, Sacrifice");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shatter", "Ornithopter");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 2);
        assertGraveyardCount(playerA, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Shatter", 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Inventors' Fair", 0);
        assertGraveyardCount(playerA, "Inventors' Fair", 1);
    }
}
