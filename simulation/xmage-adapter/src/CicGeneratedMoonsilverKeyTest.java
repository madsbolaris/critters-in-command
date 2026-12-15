package org.mage.test.cards.cic;

import mage.abilities.Ability;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.*;

import static org.junit.Assert.*;

public class CicGeneratedMoonsilverKeyTest extends CardTestPlayerBase {

    private boolean failToFind;
    private int cancelledSearches;
    private final List<List<String>> eligible = new ArrayList<>();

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
            if (target instanceof TargetCardInLibrary && getId().equals(playerA.getId())) {
                Set<UUID> possible = target.possibleTargets(
                        target.getAffectedAbilityControllerId(getId()), source, game, cards);
                List<String> names = new ArrayList<>();
                for (UUID id : possible) {
                    names.add(game.getCard(id).getName());
                }
                Collections.sort(names);
                eligible.add(names);
                if (failToFind || possible.isEmpty()) {
                    assertTrue(target.isNotTarget());
                    assertFalse(target.isRequired());
                    assertTrue(target.getTargets().isEmpty());
                    cancelledSearches++;
                    return false;
                }
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void resetHook() {
        failToFind = false;
        cancelledSearches = 0;
        eligible.clear();
    }

    private void setupCommon() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerA, "Moonsilver Key");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
    }

    private void activateKey() {
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerB, true);
    }

    @Test
    public void findsABasicLandRevealsAndShuffles() {
        resetHook();
        setupCommon();
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Wasteland");

        activateKey();
        addTarget(playerA, "Forest");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Forest")), eligible);
        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 2);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertPermanentCount(playerA, "Moonsilver Key", 0);
        assertTappedCount("Mountain", true, 1);
        assertEquals(0, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void findsAnArtifactWithAManaAbility() {
        resetHook();
        setupCommon();
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        activateKey();
        addTarget(playerA, "Sol Ring");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Sol Ring")), eligible);
        assertHandCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertEquals(0, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void findsAnArtifactLandWithAManaAbility() {
        resetHook();
        setupCommon();
        addCard(Zone.LIBRARY, playerA, "Wasteland");
        addCard(Zone.LIBRARY, playerA, "Seat of the Synod");

        activateKey();
        addTarget(playerA, "Seat of the Synod");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Seat of the Synod")), eligible);
        assertHandCount(playerA, "Seat of the Synod", 1);
        assertLibraryCount(playerA, "Wasteland", 1);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertEquals(0, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void noEligibleCardFindsNothing() {
        resetHook();
        setupCommon();
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Wasteland");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");

        activateKey();

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Collections.<String>emptyList()), eligible);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 3);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertPermanentCount(playerA, "Moonsilver Key", 0);
        assertEquals(1, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void mayFailToFindWithAnEligibleCardPresent() {
        resetHook();
        failToFind = true;
        setupCommon();
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        activateKey();

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Forest", "Sol Ring")), eligible);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertEquals(1, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void emptyLibraryStillSacrifices() {
        resetHook();
        setupCommon();

        activateKey();

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Collections.<String>emptyList()), eligible);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, "Moonsilver Key", 1);
        assertPermanentCount(playerA, "Moonsilver Key", 0);
        assertTappedCount("Mountain", true, 1);
        assertEquals(1, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }
}
