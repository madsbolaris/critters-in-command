package org.mage.test.cards.cic;

import java.util.ArrayList;
import java.util.List;

import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer7;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedEladamrisCallTest extends CardTestPlayerBase {

    private static final String CALL = "Eladamri's Call";

    private final List<String> revealedByA = new ArrayList<>();
    private int revealDepth = 0;

    private void recordReveal(Cards cards, Game game) {
        if (revealDepth == 0 && cards != null && game != null) {
            for (Card card : cards.getCards(game)) {
                revealedByA.add(card.getName());
            }
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String playerName, RangeOfInfluence rangeOfInfluence) {
        if (!"PlayerA".equals(playerName)) {
            return super.createNewPlayer(playerName, rangeOfInfluence);
        }
        return new TestPlayer(new TestComputerPlayer7(playerName, RangeOfInfluence.ONE, 6)) {
            public void revealCards(String titleSuffix, Cards cards, Game game) {
                recordReveal(cards, game);
                revealDepth++;
                try {
                    super.revealCards(titleSuffix, cards, game);
                } finally {
                    revealDepth--;
                }
            }

            public void revealCards(String titleSuffix, Cards cards, Game game, boolean postToLog) {
                recordReveal(cards, game);
                revealDepth++;
                try {
                    super.revealCards(titleSuffix, cards, game, postToLog);
                } finally {
                    revealDepth--;
                }
            }

            public void revealCards(Ability source, Cards cards, Game game) {
                recordReveal(cards, game);
                revealDepth++;
                try {
                    super.revealCards(source, cards, game);
                } finally {
                    revealDepth--;
                }
            }

            public void revealCards(Ability source, String titleSuffix, Cards cards, Game game) {
                recordReveal(cards, game);
                revealDepth++;
                try {
                    super.revealCards(source, titleSuffix, cards, game);
                } finally {
                    revealDepth--;
                }
            }

            public void revealCards(Ability source, String titleSuffix, Cards cards, Game game, boolean postToLog) {
                recordReveal(cards, game);
                revealDepth++;
                try {
                    super.revealCards(source, titleSuffix, cards, game, postToLog);
                } finally {
                    revealDepth--;
                }
            }
        };
    }

    private void setupMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, CALL);
    }

    @Test
    public void tutorsACreatureIntoHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, "Grizzly Bears", 0);
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, 2);
        assertGraveyardCount(playerA, CALL, 1);
    }

    @Test
    public void tutorsAnArtifactCreatureIntoHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Ornithopter", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, "Ornithopter", 0);
        assertLibraryCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, CALL, 1);
    }

    @Test
    public void noncreatureCardsCannotBeFound() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, CALL, 1);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void tutoredCardIsRevealed() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, CALL, 1);
        int bearsReveals = 0;
        for (String name : revealedByA) {
            if ("Grizzly Bears".equals(name)) {
                bearsReveals++;
            }
        }
        Assert.assertEquals("Grizzly Bears must be revealed exactly once, revealed: " + revealedByA,
                1, bearsReveals);
    }

    @Test
    public void otherHandCardsAreKept() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Silvercoat Lion");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Silvercoat Lion", 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, 2);
        assertGraveyardCount(playerA, CALL, 1);
        assertGraveyardCount(playerA, "Silvercoat Lion", 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void costsGreenAndWhite() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        setupMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CALL);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Forest", true);
        assertTapped("Plains", true);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertGraveyardCount(playerA, CALL, 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void castInCombat() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        setupMana();

        attack(1, playerA, "Silvercoat Lion");
        castSpell(1, PhaseStep.DECLARE_ATTACKERS, playerA, CALL);
        addTarget(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.DECLARE_ATTACKERS, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, CALL, 1);
        assertLibraryCount(playerA, "Grizzly Bears", 0);
    }
}
