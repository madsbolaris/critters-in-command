package org.mage.test.cards.cic;

import java.util.*;
import mage.abilities.Ability;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.target.Target;
import mage.target.common.TargetCardInHand;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

public class CicGeneratedBelbesPortalTest extends CardTestPlayerBase {

    private final List<List<String>> eligible = new ArrayList<>();

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new RecordingPlayer(new TestComputerPlayer(name, range));
    }

    private final class RecordingPlayer extends TestPlayer {
        RecordingPlayer(TestComputerPlayer computer) { super(computer); }
        RecordingPlayer(RecordingPlayer other) { super(other); }
        @Override public TestPlayer copy() { return new RecordingPlayer(this); }
        @Override
        @SuppressWarnings({"rawtypes", "unchecked"})
        public boolean choose(Outcome outcome, Target target, Ability source, Game game,
                              Map options) {
            if (target instanceof TargetCardInHand && getId().equals(playerA.getId())) {
                List<String> names = new ArrayList<>();
                for (UUID id : target.possibleTargets(getId(), source, game)) {
                    names.add(game.getCard(id).getName());
                }
                Collections.sort(names);
                eligible.add(names);
            }
            return super.choose(outcome, target, source, game, options);
        }
    }

    private void setupPortal(int mountains, String type, String... handCards) {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", mountains);
        addCard(Zone.HAND, playerA, "Belbe's Portal");
        for (String card : handCards) {
            addCard(Zone.HAND, playerA, card);
        }
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Belbe's Portal");
        setChoice(playerA, type);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    private void activatePortal() {
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}, {T}: You may put");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    @Test
    public void chosenTypeCreatureIsPutOntoTheBattlefield() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(8, "Goblin", "Goblin Piker");
        activatePortal();
        setChoice(playerA, true);
        setChoice(playerA, "Goblin Piker");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Goblin Piker", 1);
        assertHandCount(playerA, 0);
        assertTapped("Belbe's Portal", true);
        assertTappedCount("Mountain", true, 8);
        assertEquals(Arrays.asList(Arrays.asList("Goblin Piker")), eligible);
        assertGraveyardCount(playerA, 0);
        assertEquals(1, currentGame.getState().getWatcher(
                mage.watchers.common.SpellsCastWatcher.class)
                .getSpellsCastThisTurn(playerA.getId()).size());
    }

    @Test
    public void onlyCreatureCardsOfTheChosenTypeAreEligible() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(8, "Goblin", "Goblin Piker", "Changeling Outcast", "Llanowar Elves",
                "Grizzly Bears", "Boggart Birth Rite");
        activatePortal();
        setChoice(playerA, true);
        setChoice(playerA, "Changeling Outcast");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Changeling Outcast", "Goblin Piker")), eligible);
        assertPermanentCount(playerA, "Changeling Outcast", 1);
        assertHandCount(playerA, 4);
        assertHandCount(playerA, "Goblin Piker", 1);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Boggart Birth Rite", 1);
    }

    @Test
    public void anyOfTheCreaturesSubtypesMatches() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(8, "Warrior", "Goblin Piker", "Llanowar Elves");
        activatePortal();
        setChoice(playerA, true);
        setChoice(playerA, "Goblin Piker");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Arrays.asList("Goblin Piker")), eligible);
        assertPermanentCount(playerA, "Goblin Piker", 1);
        assertHandCount(playerA, "Llanowar Elves", 1);
    }

    @Test
    public void declineLeavesTheCardInHand() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(8, "Goblin", "Goblin Piker");
        activatePortal();
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Goblin Piker", 0);
        assertHandCount(playerA, "Goblin Piker", 1);
        assertTapped("Belbe's Portal", true);
        assertTappedCount("Mountain", true, 8);
        assertTrue(eligible.isEmpty());
    }

    @Test
    public void noEligibleCardPutsNothing() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(8, "Goblin", "Llanowar Elves");
        activatePortal();
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertEquals(Arrays.asList(Collections.<String>emptyList()), eligible);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertTapped("Belbe's Portal", true);
    }

    @Test
    public void activationNeedsThreeManaAndTheTap() {
        eligible.clear();
        setStrictChooseMode(true);
        setupPortal(7, "Goblin", "Goblin Piker");
        checkPlayableAbility("two mana is not enough", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "{3}, {T}: You may put", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Belbe's Portal", 1);
        assertTapped("Belbe's Portal", false);
        assertHandCount(playerA, "Goblin Piker", 1);
        assertTrue(eligible.isEmpty());
    }
}
