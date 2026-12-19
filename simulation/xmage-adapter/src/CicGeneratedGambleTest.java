package org.mage.test.cards.cic;

import java.util.Set;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

public class CicGeneratedGambleTest extends CardTestPlayerBase {

    private int cancelledSearches;

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(new TestComputerPlayer(name, range));
    }

    private final class SearchPlayer extends TestPlayer {
        SearchPlayer(TestComputerPlayer computer) {
            super(computer);
        }

        SearchPlayer(SearchPlayer other) {
            super(other);
        }

        @Override
        public TestPlayer copy() {
            return new SearchPlayer(this);
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                                    Ability source, Game game) {
            if (target instanceof TargetCardInLibrary
                    && getId().equals(playerA.getId())
                    && target.possibleTargets(
                            target.getAffectedAbilityControllerId(getId()),
                            source, game, cards).isEmpty()) {
                assertTrue(target.isNotTarget());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void commonSetup() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Gamble");
    }

    private int graveyardNamed(String name) {
        Set<Card> cards = currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame);
        int count = 0;
        for (Card card : cards) {
            if (card.getName().equals(name)) {
                count++;
            }
        }
        return count;
    }

    @Test
    public void tutoredCardIsTheOnlyHandCardAndIsDiscarded() {
        commonSetup();
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Sol Ring", 0);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void mixedHandDiscardsExactlyOneAtRandom() {
        commonSetup();
        addCard(Zone.HAND, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertGraveyardCount(playerA, 2);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Sol Ring", 0);

        int solRingInGraveyard = graveyardNamed("Sol Ring");
        int lionInGraveyard = graveyardNamed("Silvercoat Lion");
        assertEquals(1, solRingInGraveyard + lionInGraveyard);
        if (solRingInGraveyard > 0) {
            assertEquals(1, solRingInGraveyard);
            assertHandCount(playerA, "Silvercoat Lion", 1);
            assertHandCount(playerA, "Sol Ring", 0);
        } else {
            assertEquals(1, lionInGraveyard);
            assertHandCount(playerA, "Sol Ring", 1);
            assertHandCount(playerA, "Silvercoat Lion", 0);
        }

        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void artifactDiscardDealsNoDamage() {
        commonSetup();
        addCard(Zone.HAND, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertGraveyardCount(playerA, 2);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertLibraryCount(playerA, 2);
        assertEquals(1, graveyardNamed("Ornithopter") + graveyardNamed("Sol Ring"));
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void anyCardTypeCanBeTutored() {
        commonSetup();
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        addTarget(playerA, "Silvercoat Lion");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Silvercoat Lion", 1);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Silvercoat Lion", 0);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void emptyLibraryFailsToFindStillDiscards() {
        commonSetup();
        addCard(Zone.HAND, playerA, "Silvercoat Lion");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Silvercoat Lion", 1);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertGraveyardCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertTrue(cancelledSearches <= 1);
    }

    @Test
    public void emptyHandAndLibraryDiscardsNothing() {
        commonSetup();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerA, "Gamble", 1);
        assertLibraryCount(playerA, 0);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertTrue(cancelledSearches <= 1);
    }
}
