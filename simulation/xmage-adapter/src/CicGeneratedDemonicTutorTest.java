package org.mage.test.cards.cic;

import mage.abilities.Ability;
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

public class CicGeneratedDemonicTutorTest extends CardTestPlayerBase {
    private static final String TUTOR = "Demonic Tutor";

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
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 2);
        addCard(Zone.HAND, playerA, TUTOR);
    }

    private void stockLibrary() {
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
    }

    private void tutor(String target) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, TUTOR);
        if (target != null) {
            addTarget(playerA, target);
        }
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
    }

    private void resolved(int hand, int library) {
        assertGraveyardCount(playerA, TUTOR, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, hand);
        assertLibraryCount(playerA, library);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tutorsAnArtifactIntoHand() {
        commonSetup();
        stockLibrary();
        tutor("Sol Ring");
        resolved(1, 3);
        assertHandCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, "Sol Ring", 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void tutorsACreatureIntoHand() {
        commonSetup();
        stockLibrary();
        tutor("Silvercoat Lion");
        resolved(1, 3);
        assertHandCount(playerA, "Silvercoat Lion", 1);
        assertLibraryCount(playerA, "Silvercoat Lion", 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void tutorsALandIntoHand() {
        commonSetup();
        stockLibrary();
        tutor("Island");
        resolved(1, 3);
        assertHandCount(playerA, "Island", 1);
        assertLibraryCount(playerA, "Island", 1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void otherHandCardsAreKept() {
        commonSetup();
        addCard(Zone.HAND, playerA, "Ornithopter");
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        stockLibrary();
        tutor("Sol Ring");
        resolved(3, 3);
        assertHandCount(playerA, "Ornithopter", 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void emptyLibraryFindsNothingAndResolves() {
        commonSetup();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        tutor(null);
        resolved(1, 0);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertEquals(1, cancelledSearches);
    }

    @Test
    public void costsOneAndBlack() {
        commonSetup();
        stockLibrary();
        checkPlayableAbility("castable with two Swamps", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                "Cast " + TUTOR, true);
        tutor("Sol Ring");
        assertTappedCount("Swamp", true, 2);
        resolved(1, 3);
    }

    @Test
    public void cannotBeCastInCombat() {
        commonSetup();
        stockLibrary();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        attack(1, playerA, "Grizzly Bears");
        checkPlayableAbility("no sorcery in combat", 1, PhaseStep.DECLARE_ATTACKERS, playerA,
                "Cast " + TUTOR, false);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, TUTOR, 1);
        assertGraveyardCount(playerA, TUTOR, 0);
        assertTappedCount("Swamp", false, 2);
        assertLife(playerB, 18);
    }

    @Test
    public void tutorChangesNoLifeTotal() {
        commonSetup();
        stockLibrary();
        tutor("Silvercoat Lion");
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertGraveyardCount(playerA, TUTOR, 1);
    }
}
