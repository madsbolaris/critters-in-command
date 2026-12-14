package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedUtopiaSprawlTest extends CardTestPlayerBase {

    @Test
    public void enchantedForestAddsChosenColor() {
        // Stomping Ground is added first so it is the first "{T}: Add {G}" source;
        // it is tapped explicitly to pay for Utopia Sprawl, leaving the targeted Forest untapped.
        addCard(Zone.BATTLEFIELD, playerA, "Stomping Ground");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Utopia Sprawl");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("forest untapped before use", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest", false, 1);
        checkPermanentTapped("stomping ground paid", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stomping Ground", true, 1);

        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkManaPool("green", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "R", 1);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Utopia Sprawl", 1);
        assertHandCount(playerA, "Utopia Sprawl", 0);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Stomping Ground", true, 1);
    }

    @Test
    public void opponentsEnchantedForestGivesOpponentMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Utopia Sprawl");
        addCard(Zone.BATTLEFIELD, playerB, "Stomping Ground");

        setStrictChooseMode(true);

        setChoice(playerA, "Blue");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Stomping Ground");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}");
        checkManaPool("red", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "R", 1);
        checkManaPool("blue", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "U", 1);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Utopia Sprawl", 1);
        assertPermanentCount(playerB, "Utopia Sprawl", 0);
        assertPermanentCount(playerB, "Stomping Ground", 1);
        assertTappedCount("Stomping Ground", true, 1);
    }

    @Test
    public void mountainIsNotAValidTarget() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        addCard(Zone.HAND, playerA, "Utopia Sprawl");

        setStrictChooseMode(true);

        checkPlayableAbility("no forest", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Utopia Sprawl", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Utopia Sprawl", 1);
        assertPermanentCount(playerA, "Utopia Sprawl", 0);
    }

    @Test
    public void nonbasicForestIsAValidTarget() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Stomping Ground");
        addCard(Zone.BATTLEFIELD, playerA, "Dryad Arbor");
        addCard(Zone.HAND, playerA, "Utopia Sprawl", 2);

        setStrictChooseMode(true);

        setChoice(playerA, "Green");
        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Stomping Ground");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Dryad Arbor");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Utopia Sprawl", 2);
        assertHandCount(playerA, "Utopia Sprawl", 0);
        assertPermanentCount(playerA, "Stomping Ground", 1);
        assertPermanentCount(playerA, "Dryad Arbor", 1);
    }

    @Test
    public void yavimayaMakesMountainEnchantable() {
        addCard(Zone.BATTLEFIELD, playerA, "Yavimaya, Cradle of Growth");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Utopia Sprawl");

        setStrictChooseMode(true);

        setChoice(playerA, "Blue");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "R", 1);
        checkManaPool("blue", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "U", 1);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Utopia Sprawl", 1);
        assertHandCount(playerA, "Utopia Sprawl", 0);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void auraGoesToGraveyardWhenForestIsLost() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Yavimaya, Cradle of Growth");
        addCard(Zone.HAND, playerA, "Utopia Sprawl");
        addCard(Zone.HAND, playerA, "Stone Rain");

        setStrictChooseMode(true);

        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("sprawl attached", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Stone Rain", "Yavimaya, Cradle of Growth");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Yavimaya, Cradle of Growth", 1);
        assertGraveyardCount(playerA, "Utopia Sprawl", 1);
        assertPermanentCount(playerA, "Utopia Sprawl", 0);
        assertPermanentCount(playerA, "Mountain", 3);
    }

    @Test
    public void auraGoesToGraveyardWhenLandDestroyed() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Stomping Ground");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Utopia Sprawl");
        addCard(Zone.HAND, playerA, "Stone Rain");

        setStrictChooseMode(true);

        setChoice(playerA, "Red");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "Stomping Ground");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("sprawl attached", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Stone Rain", "Stomping Ground");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Stomping Ground", 1);
        assertGraveyardCount(playerA, "Utopia Sprawl", 1);
        assertGraveyardCount(playerA, "Stone Rain", 1);
        assertPermanentCount(playerA, "Utopia Sprawl", 0);
        assertPermanentCount(playerA, "Stomping Ground", 0);
    }
}
