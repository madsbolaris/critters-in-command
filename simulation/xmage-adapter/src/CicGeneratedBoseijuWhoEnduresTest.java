package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBoseijuWhoEnduresTest extends CardTestPlayerBase {

    private static final String BOSEIJU = "Boseiju, Who Endures";
    private static final String CHANNEL = "<i>Channel</i> &mdash; {1}{G}";

    @Test
    public void destroysArtifactOpponentDeclinesSearch() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, "Sol Ring");
        setChoice(playerB, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, BOSEIJU, 1);
        assertHandCount(playerA, BOSEIJU, 0);
        assertTappedCount("Forest", true, 2);
        assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0);
    }

    @Test
    public void destroysNonbasicLandOpponentSearches() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Stomping Ground");
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Forest");
        addCard(Zone.LIBRARY, playerB, "Grizzly Bears");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, "Stomping Ground");
        setChoice(playerB, true);
        addTarget(playerB, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Stomping Ground", 0);
        assertGraveyardCount(playerB, "Stomping Ground", 1);
        assertPermanentCount(playerB, "Forest", 1);
        Assert.assertFalse("searched Forest must enter untapped",
                getPermanent("Forest", playerB).isTapped());
        assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Grizzly Bears", 1);
        assertLibraryCount(playerB, "Forest", 0);
        assertGraveyardCount(playerA, BOSEIJU, 1);
    }

    @Test
    public void noChannelWithoutLegalTarget() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        checkPlayableAbility("no target", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BOSEIJU, 1);
        assertGraveyardCount(playerA, BOSEIJU, 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerB, "Forest", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void legendaryCreatureReducesCost() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, "Sol Ring");
        setChoice(playerB, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, BOSEIJU, 1);
        assertTappedCount("Forest", true, 1);
    }

    @Test
    public void coloredCostNotReduced() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerA, "Thalia, Guardian of Thraben");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        checkPlayableAbility("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BOSEIJU, 1);
        assertGraveyardCount(playerA, BOSEIJU, 0);
        assertPermanentCount(playerB, "Sol Ring", 1);
    }

    @Test
    public void nonlegendaryCreatureDoesNotReduce() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        checkPlayableAbility("not reduced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BOSEIJU, 1);
        assertGraveyardCount(playerA, BOSEIJU, 0);
        assertPermanentCount(playerB, "Sol Ring", 1);
    }

    @Test
    public void indestructibleTargetSearchStillOffered() {
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, CHANNEL, "Darksteel Relic");
        setChoice(playerB, true);
        addTarget(playerB, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertPermanentCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, BOSEIJU, 1);
    }

    @Test
    public void tapsForGreen() {
        addCard(Zone.BATTLEFIELD, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertTappedCount(BOSEIJU, true, 1);
        assertTappedCount("Mountain", true, 1);
    }
}
