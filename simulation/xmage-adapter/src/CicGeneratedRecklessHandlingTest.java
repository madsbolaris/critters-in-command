package org.mage.test.cards.cic;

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

import java.util.Set;

import static org.junit.Assert.*;

public class CicGeneratedRecklessHandlingTest extends CardTestPlayerBase {

    private int cancelledSearches;

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(new TestComputerPlayer(name, range));
    }

    private final class SearchPlayer extends TestPlayer {
        SearchPlayer(TestComputerPlayer computer) { super(computer); }
        SearchPlayer(SearchPlayer other) { super(other); }
        @Override public TestPlayer copy() { return new SearchPlayer(this); }
        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                                    Ability source, Game game) {
            if (target instanceof TargetCardInLibrary
                    && getId().equals(playerA.getId())
                    && target.possibleTargets(
                            target.getAffectedAbilityControllerId(getId()),
                            source, game, cards).isEmpty()) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private int graveyardNamed(Set<Card> cards, String name) {
        int count = 0;
        for (Card card : cards) {
            if (name.equals(card.getName())) {
                count++;
            }
        }
        return count;
    }

    @Test
    public void tutoredArtifactIsDiscardedAndDealsDamage() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Reckless Handling");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Reckless Handling", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Island", 2);
        assertLife(playerB, 18);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void noArtifactFoundNonartifactDiscardedNoDamage() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Reckless Handling");
        addCard(Zone.HAND, playerA, "Island", 2);
        addCard(Zone.LIBRARY, playerA, "Island", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Island", 1);
        assertGraveyardCount(playerA, "Reckless Handling", 1);
        assertHandCount(playerA, "Island", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 3);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(1, cancelledSearches);
    }

    @Test
    public void handOfArtifactsAlwaysDealsDamage() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Reckless Handling");
        addCard(Zone.HAND, playerA, "Ornithopter");
        addCard(Zone.HAND, playerA, "Memnite");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 2);
        assertGraveyardCount(playerA, 2);
        assertGraveyardCount(playerA, "Reckless Handling", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Island", 2);

        Set<Card> graveyard = currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame);
        int discardedArtifacts = graveyardNamed(graveyard, "Ornithopter")
                + graveyardNamed(graveyard, "Memnite")
                + graveyardNamed(graveyard, "Sol Ring");
        assertEquals(1, discardedArtifacts);

        assertLife(playerB, 18);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void emptyHandDiscardsNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Reckless Handling");
        addCard(Zone.LIBRARY, playerA, "Island", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerA, "Reckless Handling", 1);
        assertLibraryCount(playerA, 2);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
        assertEquals(1, cancelledSearches);
    }

    @Test
    public void mixedHandDamageExactlyWhenArtifactDiscarded() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Reckless Handling");
        addCard(Zone.HAND, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling");
        addTarget(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 1);
        assertGraveyardCount(playerA, 2);
        assertGraveyardCount(playerA, "Reckless Handling", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Island", 2);
        assertLife(playerA, 20);
        assertEquals(0, cancelledSearches);

        Set<Card> graveyard = currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame);
        if (graveyardNamed(graveyard, "Sol Ring") > 0) {
            assertEquals(1, graveyardNamed(graveyard, "Sol Ring"));
            assertEquals(0, graveyardNamed(graveyard, "Island"));
            assertLife(playerB, 18);
            assertHandCount(playerA, "Island", 1);
        } else {
            assertEquals(1, graveyardNamed(graveyard, "Island"));
            assertLife(playerB, 20);
            assertHandCount(playerA, "Sol Ring", 1);
        }
    }
}
