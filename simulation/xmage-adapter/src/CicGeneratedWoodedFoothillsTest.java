package org.mage.test.cards.cic;

import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import mage.watchers.common.CommanderPlaysCountWatcher;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;
import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
import static org.junit.Assert.*;

public class CicGeneratedWoodedFoothillsTest extends CardTestCommanderDuelBase {
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private int sourceZcc;
    private int lifeBefore;

    public CicGeneratedWoodedFoothillsTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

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
                    && (failToFind || target.possibleTargets(
                    target.getAffectedAbilityControllerId(getId()), source, game, cards).isEmpty())) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void setup() {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        sourceZcc = 0;
        lifeBefore = 0;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        skipInitShuffling();
        setStrictChooseMode(true);
    }

    private void source() { addCard(Zone.BATTLEFIELD, playerA, "Wooded Foothills"); }
    private void library(String name) { addCard(Zone.LIBRARY, playerA, name); }
    private void stop() { setStopAt(1, PhaseStep.BEGIN_COMBAT); }

    private void beginFetch(String find) {
        final Set<UUID> libraryIds = new HashSet<>();
        runCode("capture source and unchanged library", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Wooded Foothills", playerA);
            sourceId = p.getId();
            sourceZcc = p.getZoneChangeCounter(game);
            lifeBefore = player.getLife();
            assertFalse(p.isTapped());
            assertEquals(playerA.getId(), p.getControllerId());
            for (Card card : player.getLibrary().getCards(game)) libraryIds.add(card.getId());
        });
        activateAbility(1, MAIN, playerA, FETCH);
        if (find != null) addTarget(playerA, find);
        runCode("all costs precede resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(lifeBefore - 1, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            Card card = game.getCard(sourceId);
            assertNotNull(card);
            assertTrue(game.getPlayer(card.getOwnerId()).getGraveyard().getCards(game)
                    .stream().anyMatch(c -> c.getId().equals(sourceId)));
            Set<UUID> current = new HashSet<>();
            for (Card c : player.getLibrary().getCards(game)) current.add(c.getId());
            assertEquals(libraryIds, current);
            assertFalse(game.getStack().isEmpty());
            Permanent last = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(last);
            assertTrue(last.isTapped());
        });
    }

    private void activation(String find) {
        beginFetch(find);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void shuffle(int count) {
        assertLife(playerB, 20);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, count);
    }

    private void fetchedZones(String name, int life, boolean tapped) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Wooded Foothills", 0);
        assertGraveyardCount(playerA, "Wooded Foothills", 1);
        assertPermanentCount(playerA, name, 1);
        assertLibraryCount(playerA, name, 0);
        assertTappedCount(name, tapped, 1);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertEquals(playerA.getId(), getPermanent(name, playerA).getControllerId());
        assertEquals(0, cancelledSearches);
        shuffle(1);
    }

    private void fetched(String name) { fetchedZones(name, 19, false); }

    private void zeroFind(String... names) {
        assertLife(playerA, 19);
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerA, "Wooded Foothills", 0);
        assertGraveyardCount(playerA, "Wooded Foothills", 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, names.length);
        for (String name : names) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
        assertEquals(1, cancelledSearches);
        shuffle(1);
    }

    private void blocked(int life, boolean present, boolean tapped) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Wooded Foothills", present ? 1 : 0);
        assertGraveyardCount(playerA, "Wooded Foothills", 0);
        if (present) assertTappedCount("Wooded Foothills", tapped, 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Mountain", 0);
        assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertEquals(0, cancelledSearches);
        shuffle(0);
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        setup(); source(); library("Mountain"); activation("Mountain"); stop(); execute();
        fetched("Mountain"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        setup(); source(); library("Forest"); activation("Forest"); stop(); execute();
        fetched("Forest"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        setup(); source(); library("Snow-Covered Mountain"); activation("Snow-Covered Mountain"); stop(); execute();
        fetched("Snow-Covered Mountain"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        setup(); source(); library("Snow-Covered Forest"); activation("Snow-Covered Forest"); stop(); execute();
        fetched("Snow-Covered Forest"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        setup(); source(); library("Plateau"); activation("Plateau"); stop(); execute();
        fetched("Plateau"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        setup(); source(); library("Savannah"); activation("Savannah"); stop(); execute();
        fetched("Savannah"); assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        setup(); source(); library("Taiga");
        final UUID[] id = new UUID[1];
        final int[] zcc = new int[1];
        runCode("capture dual identity", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream().filter(card -> card.getName().equals("Taiga"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            id[0] = c.getId(); zcc[0] = c.getZoneChangeCounter(game);
            assertTrue(c.getSubtype().contains(SubType.MOUNTAIN));
            assertTrue(c.getSubtype().contains(SubType.FOREST));
        });
        activation("Taiga");
        runCode("dual moved once", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(id[0]); assertNotNull(p);
            assertEquals(id[0], p.getId());
            assertEquals(zcc[0] + 1, p.getZoneChangeCounter(game));
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(id[0]));
        });
        stop(); execute(); fetched("Taiga");
        assertEquals(id[0], getPermanent("Taiga", playerA).getId());
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        setup(); source(); library("Island"); library("Underground Sea");
        activation(null); stop(); execute(); zeroFind("Island", "Underground Sea");
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup(); source(); library("Wastes"); library("Command Tower");
        activation(null); stop(); execute(); zeroFind("Wastes", "Command Tower");
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        setup(); source(); library("Ornithopter");
        final UUID[] id = new UUID[1];
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream().filter(c -> c.getName().equals("Ornithopter"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            id[0] = card.getId(); card.getSubtype().add(SubType.MOUNTAIN);
            assertTrue(card.getCardType().contains(CardType.ARTIFACT));
            assertFalse(card.getCardType().contains(CardType.LAND));
            assertTrue(card.getSubtype().contains(SubType.MOUNTAIN));
        });
        activation("Ornithopter"); stop(); execute(); fetched("Ornithopter");
        Permanent p = getPermanent("Ornithopter", playerA);
        assertEquals(id[0], p.getId());
        assertTrue(p.getCardType().contains(CardType.ARTIFACT));
        assertFalse(p.getCardType().contains(CardType.LAND));
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup(); source(); library("Mountain"); library("Forest");
        activation("Mountain"); stop(); execute(); fetched("Mountain");
        assertLibraryCount(playerA, 1); assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 0); assertPermanentCount(playerA, 1);
        assertHandCount(playerA, "Forest", 0); assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup(); source(); library("Mountain"); failToFind = true;
        activation(null); stop(); execute(); zeroFind("Mountain");
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup(); source(); activation(null); stop(); execute(); zeroFind();
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        setup(); source(); library("Mountain"); addCard(Zone.LIBRARY, playerB, "Forest");
        activation("Mountain"); stop(); execute(); fetched("Mountain");
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
        assertLibraryCount(playerB, 1); assertLibraryCount(playerB, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0); assertPermanentCount(playerB, "Mountain", 0);
        assertPermanentCount(playerB, 1); assertHandCount(playerB, 0); assertGraveyardCount(playerB, 0);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup(); source(); library("Mountain");
        checkPlayableAbility("opponent cannot activate", 1, MAIN, playerB, FETCH, false);
        stop(); execute(); blocked(20, true, false);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0); assertGraveyardCount(playerB, 0);
    }

    private void annexSetup() {
        addCard(Zone.BATTLEFIELD, playerB, "Wooded Foothills");
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        library("Mountain"); addCard(Zone.LIBRARY, playerB, "Forest");
        runCode("source initially owned and controlled by B", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Wooded Foothills", playerB);
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerB.getId(), p.getControllerId());
        });
        castSpell(1, MAIN, playerA, "Annex", "Wooded Foothills");
        waitStackResolved(1, MAIN, playerA);
        runCode("Annex gives A control of B's source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Wooded Foothills", playerA);
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerA.getId(), p.getControllerId());
        });
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        setup(); annexSetup(); activation("Mountain"); stop(); execute();
        assertLife(playerA, 19); shuffle(1); assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, "Wooded Foothills", 0); assertPermanentCount(playerB, "Wooded Foothills", 0);
        assertGraveyardCount(playerB, "Wooded Foothills", 1); assertGraveyardCount(playerA, "Wooded Foothills", 0);
        assertGraveyardCount(playerA, "Annex", 1); assertPermanentCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Mountain", 1); assertTappedCount("Mountain", false, 1);
        assertEquals(playerA.getId(), getPermanent("Mountain", playerA).getControllerId());
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 1); assertLibraryCount(playerB, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0); assertPermanentCount(playerB, "Mountain", 0);
        assertPermanentCount(playerA, "Island", 4); assertPermanentCount(playerA, 5); assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0); assertGraveyardCount(playerA, "Mountain", 0);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        setup(); source(); library("Mountain");
        activation("Mountain"); stop(); execute(); fetched("Mountain");
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup(); source(); library("Mountain");
        addCard(Zone.HAND, playerB, "Twiddle"); addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", "Wooded Foothills"); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("source is tapped after Twiddle", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent("Wooded Foothills", playerA).isTapped()));
        checkPlayableAbility("tapped source cannot activate", 1, PhaseStep.BEGIN_COMBAT, playerA, FETCH, false);
        setStopAt(1, PhaseStep.END_COMBAT); execute(); blocked(20, true, true);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, "Island", 1); assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Twiddle", 1); assertHandCount(playerB, "Twiddle", 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(); library("Mountain");
        checkPlayableAbility("missing source cannot activate", 1, MAIN, playerA, FETCH, false);
        stop(); execute(); blocked(20, false, false); assertPermanentCount(playerA, 0);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup(); source(); setLife(playerA, 1); library("Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel"); addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add"); setChoice(playerA, "White");
        checkLife("Confluence payment leaves zero", 1, MAIN, playerA, 0);
        checkPlayableAbility("cannot pay from zero", 1, MAIN, playerA, FETCH, false);
        stop(); execute(); blocked(0, true, false);
        assertPermanentCount(playerA, "Platinum Angel", 1); assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1); assertPermanentCount(playerA, 3);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup(); source(); setLife(playerA, 1); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        activation("Mountain"); stop(); execute(); fetchedZones("Mountain", 0, false);
        assertPermanentCount(playerA, "Platinum Angel", 1); assertPermanentCount(playerA, 2); assertLibraryCount(playerA, 0);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup(); source(); library("Mountain"); addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        checkPlayableAbility("life payment prohibited", 1, MAIN, playerA, FETCH, false);
        stop(); execute(); blocked(20, true, false);
        assertPermanentCount(playerB, "Angel of Jubilation", 1); assertPermanentCount(playerB, 2);
        assertPermanentCount(playerA, 1); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup(); source(); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        activation("Mountain"); stop(); execute(); fetched("Mountain");
        assertPermanentCount(playerA, "Urza's Armor", 1); assertPermanentCount(playerA, 2); assertLibraryCount(playerA, 0);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup(); source(); library("Mountain"); addCard(Zone.BATTLEFIELD, playerB, "Island"); addCard(Zone.HAND, playerB, "Stifle");
        beginFetch(null);
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        stop(); execute(); assertLife(playerA, 19); shuffle(0); assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, 0); assertGraveyardCount(playerA, "Wooded Foothills", 1);
        assertLibraryCount(playerA, 1); assertLibraryCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Mountain", 0); assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0); assertGraveyardCount(playerB, "Stifle", 1);
        assertPermanentCount(playerB, "Island", 1); assertPermanentCount(playerB, 2);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup(); source(); library("Mountain"); library("Island"); activation("Mountain"); stop(); execute(); fetched("Mountain");
        assertLibraryCount(playerA, 1); assertLibraryCount(playerA, "Island", 1);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerA, "Island", 0);
        assertHandCount(playerA, "Island", 0); assertGraveyardCount(playerA, "Island", 0);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup(); source(); library("Mountain"); failToFind = true;
        activation(null); stop(); execute(); zeroFind("Mountain");
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup(); source(); activation(null); stop(); execute(); zeroFind();
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        setup(); source(); library("Mountain"); activation("Mountain");
        runCode("fetched Mountain enters untapped", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Mountain", playerA);
            assertFalse(p.isTapped()); assertFalse(p.getCardType(game).contains(CardType.CREATURE));
        });
        checkPlayableAbility("fetched Mountain mana ability", 1, MAIN, playerA, "{T}: Add {R}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {R}");
        checkManaPool("red mana immediately available", 1, MAIN, playerA, "R", 1);
        stop(); execute(); fetchedZones("Mountain", 19, true);
        assertPermanentCount(playerA, 1); assertLibraryCount(playerA, 0);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        setup(); source(); library("Mountain"); addCard(Zone.HAND, playerA, "Forest");
        activation("Mountain"); playLand(1, MAIN, playerA, "Forest"); stop(); execute(); fetched("Mountain");
        assertPermanentCount(playerA, "Forest", 1); assertTappedCount("Forest", false, 1);
        assertHandCount(playerA, "Forest", 0); assertHandCount(playerA, 0); assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0); assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        setup(); addCard(Zone.BATTLEFIELD, playerA, "Root Maze"); addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Wooded Foothills"); addCard(Zone.HAND, playerA, "Twiddle"); library("Mountain");
        checkPlayableAbility("funding Island untapped", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, "Wooded Foothills");
        runCode("Root Maze taps played fetch", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent("Wooded Foothills", playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", "Wooded Foothills"); setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle untaps source", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent("Wooded Foothills", playerA).isTapped()));
        activation("Mountain");
        checkPlayableAbility("Root Maze prevents fetched Mountain activation", 1, MAIN, playerA, "{T}: Add {R}", false);
        stop(); execute(); fetchedZones("Mountain", 19, true);
        assertGraveyardCount(playerA, "Twiddle", 1); assertPermanentCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Root Maze", 1); assertPermanentCount(playerA, 3);
        assertLibraryCount(playerA, 0); assertHandCount(playerA, 0); assertGraveyardCount(playerA, 2);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        setup(); source(); library("Stomping Ground"); beginFetch("Stomping Ground");
        setChoice(playerA, true); setChoice(playerB, true); waitStackResolved(1, MAIN, playerA);
        stop(); execute(); fetchedZones("Stomping Ground", 17, false);
        assertPermanentCount(playerA, 1); assertLibraryCount(playerA, 0);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(); addCard(Zone.HAND, playerA, "Wooded Foothills"); addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt"); library("Mountain");
        playLand(1, MAIN, playerA, "Wooded Foothills");
        runCode("new source is a creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent("Wooded Foothills", playerA);
            assertTrue(p.getCardType(game).contains(CardType.CREATURE));
            assertTrue(p.getCardType(game).contains(CardType.LAND));
        });
        checkPlayableAbility("new creature land cannot activate", 1, MAIN, playerA, FETCH, false);
        stop(); execute(); blocked(20, true, false);
        assertPermanentCount(playerA, "Nature's Revolt", 1); assertPermanentCount(playerA, 2);
        assertHandCount(playerA, "Wooded Foothills", 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup(); source(); library("Mountain"); addCard(Zone.HAND, playerA, "Pithing Needle"); addCard(Zone.BATTLEFIELD, playerA, "Plains");
        castSpell(1, MAIN, playerA, "Pithing Needle"); setChoice(playerA, "Wooded Foothills"); waitStackResolved(1, MAIN, playerA);
        checkPlayableAbility("Needle prohibits fetch", 1, MAIN, playerA, FETCH, false);
        stop(); execute(); blocked(20, true, false);
        assertPermanentCount(playerA, "Pithing Needle", 1); assertPermanentCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, 3); assertHandCount(playerA, "Pithing Needle", 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup(); source(); library("Forest");
        final UUID[] commander = new UUID[1]; final Zone[] zone = new Zone[1];
        final Set<UUID> ids = new HashSet<>(); final int[] plays = new int[1]; final int[] playerPlays = new int[1];
        runCode("snapshot commander state", 1, MAIN, playerA, (info, player, game) -> {
            Card card = getCommandCards(playerA).stream().filter(c -> c.getName().equals("Isamaru, Hound of Konda"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            commander[0] = card.getId(); zone[0] = game.getState().getZone(commander[0]);
            ids.addAll(new HashSet<>(player.getCommandersIds()));
            assertTrue(ids.contains(commander[0])); assertEquals(Zone.COMMAND, zone[0]);
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class); assertNotNull(watcher);
            plays[0] = watcher.getPlaysCount(commander[0]); playerPlays[0] = watcher.getPlayerCount(player.getId());
        });
        activation("Forest");
        runCode("commander state unchanged after fetch", 1, MAIN, playerA, (info, player, game) -> {
            Card card = game.getCard(commander[0]); assertNotNull(card); assertEquals(commander[0], card.getId());
            assertEquals(Zone.COMMAND, game.getState().getZone(commander[0]));
            assertEquals(zone[0], game.getState().getZone(commander[0])); assertEquals(ids, player.getCommandersIds());
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class); assertNotNull(watcher);
            assertEquals(plays[0], watcher.getPlaysCount(commander[0])); assertEquals(playerPlays[0], watcher.getPlayerCount(player.getId()));
        });
        stop(); execute(); fetched("Forest");
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        setup(); annexSetup(); beginFetch("Mountain");
        runCode("return source before resolution", 1, MAIN, playerA, (info, player, game) -> {
            Card card = game.getCard(sourceId); assertNotNull(card);
            assertEquals(playerB.getId(), card.getOwnerId());
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertEquals(19, player.getLife());
            assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
            Permanent returned = game.getPermanent(sourceId); assertNotNull(returned);
            assertEquals(sourceId, returned.getId()); assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceZcc); assertFalse(game.getStack().isEmpty());
            assertFalse(returned.isTapped());
        });
        setChoice(playerB, true); waitStackResolved(1, MAIN, playerA);
        runCode("returned source remains with owner after original ability", 1, MAIN, playerA, (info, player, game) -> {
            Permanent returned = game.getPermanent(sourceId); assertNotNull(returned);
            assertEquals(sourceId, returned.getId()); assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId()); assertFalse(returned.isTapped());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceZcc);
            assertEquals(playerA.getId(), getPermanent("Mountain", playerA).getControllerId());
        });
        stop(); execute(); assertLife(playerA, 19); shuffle(1); assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, "Mountain", 1); assertTappedCount("Mountain", false, 1);
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 1); assertLibraryCount(playerB, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0); assertPermanentCount(playerB, "Mountain", 0);
        assertGraveyardCount(playerA, "Annex", 1); assertPermanentCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, "Wooded Foothills", 0); assertGraveyardCount(playerB, "Wooded Foothills", 0);
        assertPermanentCount(playerA, "Wooded Foothills", 0); assertPermanentCount(playerB, "Wooded Foothills", 1);
        Permanent returned = getPermanent("Wooded Foothills", playerB);
        assertEquals(sourceId, returned.getId()); assertEquals(playerB.getId(), returned.getOwnerId());
        assertEquals(playerB.getId(), returned.getControllerId()); assertFalse(returned.isTapped());
        assertPermanentCount(playerA, "Island", 4); assertPermanentCount(playerA, 5); assertPermanentCount(playerB, 2);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, "Mountain", 0);
    }
}
