package org.mage.test.cards.cic;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCosmicCubeTest extends CardTestPlayerBase {

    private void setupMethodOneLibrary() {
        removeAllCardsFromLibrary(playerA);
        skipInitShuffling();
        // top first: Ichor Wellspring, Forest, Juggernaut, Divination, Craw Wurm, Bronze Sable, Memnite
        addCard(Zone.LIBRARY, playerA, "Memnite");
        addCard(Zone.LIBRARY, playerA, "Bronze Sable");
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.LIBRARY, playerA, "Divination");
        addCard(Zone.LIBRARY, playerA, "Juggernaut");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Ichor Wellspring");
    }

    @Test
    public void attackCastsChosenSpellFreeAndBottomsTheRest() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        setupMethodOneLibrary();

        attack(1, playerA, "Grizzly Bears");
        attack(1, playerA, "Hill Giant");
        setChoice(playerA, "Ichor Wellspring");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ichor Wellspring", 1);
        assertHandCount(playerA, "Memnite", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 5);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Juggernaut", 1);
        assertLibraryCount(playerA, "Divination", 1);
        assertLibraryCount(playerA, "Craw Wurm", 1);
        assertLibraryCount(playerA, "Bronze Sable", 1);
        assertGraveyardCount(playerA, 0);
        assertLife(playerB, 15);
    }

    @Test
    public void greatestPowerIsNotTheSumOfAttackers() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        removeAllCardsFromLibrary(playerA);
        skipInitShuffling();
        // top first: Juggernaut, Forest, Craw Wurm, Divination
        addCard(Zone.LIBRARY, playerA, "Divination");
        addCard(Zone.LIBRARY, playerA, "Craw Wurm");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Juggernaut");

        attack(1, playerA, "Grizzly Bears");
        attack(1, playerA, "Silvercoat Lion");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Juggernaut", 0);
        assertLibraryCount(playerA, 4);
        assertLibraryCount(playerA, "Juggernaut", 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Craw Wurm", 1);
        assertLibraryCount(playerA, "Divination", 1);
        assertHandCount(playerA, 0);
        assertLife(playerB, 16);
    }

    @Test
    public void zeroPowerAttackerAllowsOnlyManaValueZero() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        removeAllCardsFromLibrary(playerA);
        skipInitShuffling();
        // top first: Bronze Sable, Memnite, Forest
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Memnite");
        addCard(Zone.LIBRARY, playerA, "Bronze Sable");

        attack(1, playerA, "Ornithopter");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, "Bronze Sable", 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Bronze Sable", 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLife(playerB, 20);
    }

    @Test
    public void mayDeclineTheCast() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        setupMethodOneLibrary();

        attack(1, playerA, "Grizzly Bears");
        attack(1, playerA, "Hill Giant");
        setChoice(playerA, "Ichor Wellspring");
        setChoice(playerA, false);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Ichor Wellspring", 0);
        assertHandCount(playerA, "Memnite", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 6);
        assertLibraryCount(playerA, "Ichor Wellspring", 1);
        assertLife(playerB, 15);
    }

    @Test
    public void wardCountersWhenTheOpponentCannotPay() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Shatter");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "Cosmic Cube");
        setChoice(playerB, true);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cosmic Cube", 1);
        assertGraveyardCount(playerA, "Cosmic Cube", 0);
        assertGraveyardCount(playerB, "Shatter", 1);
        assertTappedCount("Mountain", true, 2);
    }

    @Test
    public void wardPaidLetsTheSpellResolve() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 4);
        addCard(Zone.HAND, playerB, "Shatter");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "Cosmic Cube");
        setChoice(playerB, true);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cosmic Cube", 0);
        assertGraveyardCount(playerA, "Cosmic Cube", 1);
        assertGraveyardCount(playerB, "Shatter", 1);
        assertTappedCount("Mountain", true, 4);
    }

    @Test
    public void wardDeclinedCountersTheSpell() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Cosmic Cube");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 4);
        addCard(Zone.HAND, playerB, "Shatter");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "Cosmic Cube");
        setChoice(playerB, false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cosmic Cube", 1);
        assertGraveyardCount(playerB, "Shatter", 1);
        assertTappedCount("Mountain", true, 2);
        assertTappedCount("Mountain", false, 2);
    }
}
