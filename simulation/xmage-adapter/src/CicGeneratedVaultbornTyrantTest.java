package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.game.permanent.PermanentToken;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedVaultbornTyrantTest extends CardTestPlayerBase {

    @Test
    public void enteringTriggersItself() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, "Vaultborn Tyrant");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vaultborn Tyrant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Vaultborn Tyrant", 1);
        assertLife(playerA, 23);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 1);
    }

    @Test
    public void anotherPowerFourCreatureTriggers() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Ravenous Baloth");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ravenous Baloth");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 23);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Ravenous Baloth", 1);
    }

    @Test
    public void powerThreeCreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, "Hill Giant");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hill Giant", 1);
        assertLife(playerA, 20);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
    }

    @Test
    public void opponentsCreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 4);
        addCard(Zone.HAND, playerB, "Ravenous Baloth");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Ravenous Baloth");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Ravenous Baloth", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
    }

    @Test
    public void diesCreatesAnArtifactTokenCopy() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 3);
        addCard(Zone.HAND, playerA, "Murder");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Murder", "Vaultborn Tyrant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Vaultborn Tyrant", 1);
        assertPermanentCount(playerA, "Vaultborn Tyrant", 1);
        assertPowerToughness(playerA, "Vaultborn Tyrant", 6, 6);
        assertAbility(playerA, "Vaultborn Tyrant", TrampleAbility.getInstance(), true);
        assertLife(playerA, 23);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 1);

        Permanent token = getPermanent("Vaultborn Tyrant", playerA);
        Assert.assertNotNull("token copy must exist", token);
        Assert.assertTrue("copy must be a token", token instanceof PermanentToken);
        Assert.assertTrue("copy must be an artifact", token.isArtifact(currentGame));
        Assert.assertTrue("copy must be a creature", token.isCreature(currentGame));
        Assert.assertTrue("copy must be a Dinosaur", token.getSubtype(currentGame).contains(SubType.DINOSAUR));
    }

    @Test
    public void tokenCopyDyingCreatesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 6);
        addCard(Zone.HAND, playerA, "Murder", 2);
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Murder", "Vaultborn Tyrant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Murder", "Vaultborn Tyrant");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Vaultborn Tyrant", 0);
        assertGraveyardCount(playerA, "Vaultborn Tyrant", 1);
        assertLife(playerA, 23);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 1);
        assertGraveyardCount(playerA, "Murder", 2);
    }

    @Test
    public void bouncedTyrantCreatesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Vaultborn Tyrant");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Unsummon");
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Unsummon", "Vaultborn Tyrant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Vaultborn Tyrant", 0);
        assertHandCount(playerA, "Vaultborn Tyrant", 1);
        assertGraveyardCount(playerA, "Vaultborn Tyrant", 0);
        assertLife(playerA, 20);
        assertLibraryCount(playerA, 2);
    }
}
