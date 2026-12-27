package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBurrowguardMentorTest extends CardTestPlayerBase {

    @Test
    public void aloneIsOneOne() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Burrowguard Mentor", 1);
        assertPowerToughness(playerA, "Burrowguard Mentor", 1, 1);
    }

    @Test
    public void countsCreaturesYouControl() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 2);
        assertPowerToughness(playerA, "Burrowguard Mentor", 3, 3);
    }

    @Test
    public void artifactsAndLandsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPowerToughness(playerA, "Burrowguard Mentor", 1, 1);
    }

    @Test
    public void opponentsCreaturesDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 2);
        assertPowerToughness(playerA, "Burrowguard Mentor", 1, 1);
    }

    @Test
    public void growsWhenCreatureEnters() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        checkPT("before cast", 1, PhaseStep.UPKEEP, playerA, "Burrowguard Mentor", 1, 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPowerToughness(playerA, "Burrowguard Mentor", 2, 2);
    }

    @Test
    public void pumpAppliesOnTop() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Giant Growth");

        checkPT("before pump", 1, PhaseStep.UPKEEP, playerA, "Burrowguard Mentor", 2, 2);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", "Burrowguard Mentor");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Giant Growth", 1);
        assertPowerToughness(playerA, "Burrowguard Mentor", 5, 5);
    }

    @Test
    public void castMentorSurvives() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Burrowguard Mentor");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Burrowguard Mentor");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Burrowguard Mentor", 1);
        assertGraveyardCount(playerA, "Burrowguard Mentor", 0);
        assertPowerToughness(playerA, "Burrowguard Mentor", 2, 2);
    }

    @Test
    public void hasTrample() {
        addCard(Zone.BATTLEFIELD, playerA, "Burrowguard Mentor");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertAbility(playerA, "Burrowguard Mentor", TrampleAbility.getInstance(), true);
    }
}
