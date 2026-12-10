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

public class CicGeneratedBloodstainedMireTest extends CardTestCommanderDuelBase {
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID syntheticId;
    private UUID sourceId;
    private int sourceZoneCounter;
    private UUID commanderId;
    private Zone commanderZone;
    private Set<UUID> commanderIds;
    private int commanderPlays;
    private int playerCommanderPlays;

    public CicGeneratedBloodstainedMireTest() {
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

    private void setup(boolean sourceOnA, String... libraryCards) {
        failToFind = false;
        cancelledSearches = 0;
        syntheticId = null;
        sourceId = null;
        sourceZoneCounter = 0;
        commanderId = null;
        commanderZone = null;
        commanderIds = null;
        commanderPlays = 0;
        playerCommanderPlays = 0;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        if (sourceOnA) {
            addCard(Zone.BATTLEFIELD, playerA, "Bloodstained Mire");
        }
        for (String name : libraryCards) {
            addCard(Zone.LIBRARY, playerA, name);
        }
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        skipInitShuffling();
        setStrictChooseMode(true);
    }

    private void activateAndResolve(String selection) {
        activateAbility(1, MAIN, playerA, FETCH);
        if (selection != null) {
            addTarget(playerA, selection);
        }
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void finish() {
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
    }

    private void assertShuffle(int count) {
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, count);
    }

    private void assertPaidSourceSacrificed() {
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Bloodstained Mire", 0);
        assertGraveyardCount(playerA, "Bloodstained Mire", 1);
        assertGraveyardCount(playerB, "Bloodstained Mire", 0);
        assertHandCount(playerA, "Bloodstained Mire", 0);
    }

    private void assertMoved(String card) {
        assertPermanentCount(playerA, card, 1);
        assertPermanentCount(playerB, card, 0);
        assertLibraryCount(playerA, card, 0);
        assertHandCount(playerA, card, 0);
        assertGraveyardCount(playerA, card, 0);
        assertEquals(0, cancelledSearches);
        assertShuffle(1);
    }

    private void assertFetched(String card) {
        assertPaidSourceSacrificed();
        assertMoved(card);
        assertTappedCount(card, false, 1);
    }

    private void assertUnmoved(String card) {
        assertLibraryCount(playerA, card, 1);
        assertPermanentCount(playerA, card, 0);
        assertHandCount(playerA, card, 0);
        assertGraveyardCount(playerA, card, 0);
    }

    private void assertBlocked(boolean sourcePresent, boolean sourceTapped, int life) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Bloodstained Mire", sourcePresent ? 1 : 0);
        assertGraveyardCount(playerA, "Bloodstained Mire", 0);
        assertGraveyardCount(playerB, "Bloodstained Mire", 0);
        if (sourcePresent) {
            assertTappedCount("Bloodstained Mire", sourceTapped, 1);
        }
        assertUnmoved("Swamp");
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertShuffle(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        setup(true, "Swamp");
        activateAndResolve("Swamp");
        finish();
        assertFetched("Swamp");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        setup(true, "Mountain");
        activateAndResolve("Mountain");
        finish();
        assertFetched("Mountain");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        setup(true, "Snow-Covered Swamp");
        activateAndResolve("Snow-Covered Swamp");
        finish();
        assertFetched("Snow-Covered Swamp");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        setup(true, "Snow-Covered Mountain");
        activateAndResolve("Snow-Covered Mountain");
        finish();
        assertFetched("Snow-Covered Mountain");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        setup(true, "Bayou");
        activateAndResolve("Bayou");
        finish();
        assertFetched("Bayou");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        setup(true, "Taiga");
        activateAndResolve("Taiga");
        finish();
        assertFetched("Taiga");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        setup(true, "Badlands");
        runCode("capture the dual's identity", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Badlands"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            syntheticId = card.getId();
            assertTrue(card.getSubtype(game).contains(SubType.SWAMP));
            assertTrue(card.getSubtype(game).contains(SubType.MOUNTAIN));
        });
        activateAndResolve("Badlands");
        runCode("the single dual moved", 1, MAIN, playerA, (info, player, game) -> {
            Permanent dual = game.getPermanent(syntheticId);
            assertNotNull(dual);
            assertEquals(syntheticId, dual.getId());
            assertEquals(player.getId(), dual.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(syntheticId));
        });
        finish();
        assertFetched("Badlands");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        setup(true, "Plains", "Savannah");
        activateAndResolve(null);
        finish();
        assertPaidSourceSacrificed();
        assertUnmoved("Plains");
        assertUnmoved("Savannah");
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 0);
        assertEquals(1, cancelledSearches);
        assertShuffle(1);
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup(true, "Wastes", "Command Tower");
        activateAndResolve(null);
        finish();
        assertPaidSourceSacrificed();
        assertUnmoved("Wastes");
        assertUnmoved("Command Tower");
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 0);
        assertEquals(1, cancelledSearches);
        assertShuffle(1);
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        setup(true, "Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Ornithopter"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            card.getSubtype().add(SubType.SWAMP);
            syntheticId = card.getId();
            assertTrue(card.getSubtype().contains(SubType.SWAMP));
            assertTrue(card.getCardType().contains(CardType.ARTIFACT));
            assertFalse(card.getCardType().contains(CardType.LAND));
        });
        activateAndResolve("Ornithopter");
        runCode("the same nonland was found", 1, MAIN, playerA, (info, player, game) -> {
            Permanent found = game.getPermanent(syntheticId);
            assertNotNull(found);
            assertEquals(syntheticId, found.getId());
            assertEquals(player.getId(), found.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(syntheticId));
            assertTrue(found.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(found.getCardType(game).contains(CardType.LAND));
            assertTrue(found.getSubtype(game).contains(SubType.SWAMP));
        });
        finish();
        assertFetched("Ornithopter");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup(true, "Swamp", "Mountain");
        activateAndResolve("Swamp");
        finish();
        assertFetched("Swamp");
        assertUnmoved("Mountain");
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 1);
    }

    private void assertZeroFind(String... remaining) {
        assertPaidSourceSacrificed();
        for (String card : remaining) {
            assertUnmoved(card);
        }
        assertLibraryCount(playerA, remaining.length);
        assertPermanentCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertEquals(1, cancelledSearches);
        assertShuffle(1);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup(true, "Swamp");
        failToFind = true;
        activateAndResolve(null);
        finish();
        assertZeroFind("Swamp");
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup(true);
        activateAndResolve(null);
        finish();
        assertZeroFind();
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        setup(true, "Swamp");
        addCard(Zone.LIBRARY, playerB, "Mountain");
        activateAndResolve("Swamp");
        finish();
        assertFetched("Swamp");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Mountain", 1);
        assertPermanentCount(playerB, "Mountain", 0);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup(true, "Swamp");
        checkPlayableAbility("opponent cannot activate", 1, MAIN, playerB, FETCH, false);
        finish();
        assertBlocked(true, false, 20);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
    }

    private void setupAnnexSource() {
        setup(false, "Swamp");
        addCard(Zone.LIBRARY, playerB, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Bloodstained Mire");
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        castSpell(1, MAIN, playerA, "Annex", "Bloodstained Mire");
        waitStackResolved(1, MAIN, playerA);
        runCode("Annex controls the opponent-owned source", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent source = getPermanent("Bloodstained Mire", playerA);
                    assertNotNull(source);
                    assertEquals(playerB.getId(), source.getOwnerId());
                    assertEquals(playerA.getId(), source.getControllerId());
                });
    }

    private void assertAnnexFetch() {
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertMoved("Swamp");
        assertTappedCount("Swamp", false, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Mountain", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Mountain", 0);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertHandCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, "Bloodstained Mire", 0);
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        setupAnnexSource();
        activateAndResolve("Swamp");
        finish();
        assertAnnexFetch();
        assertPermanentCount(playerA, "Bloodstained Mire", 0);
        assertPermanentCount(playerB, "Bloodstained Mire", 0);
        assertGraveyardCount(playerB, "Bloodstained Mire", 1);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        setup(true, "Swamp");
        runCode("capture the source identity", 1, MAIN, playerA,
                (info, player, game) -> sourceId = getPermanent("Bloodstained Mire", playerA).getId());
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Swamp");
        setChoice(playerB, true);
        runCode("all activation costs are already paid", 1, MAIN, playerA,
                (info, player, game) -> {
                    assertEquals(19, player.getLife());
                    assertNull(game.getPermanent(sourceId));
                    assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
                    assertTrue(player.getGraveyard().contains(sourceId));
                    assertEquals(1, player.getLibrary().getCards(game).size());
                    assertEquals("Swamp", player.getLibrary().getCards(game).get(0).getName());
                    assertFalse(game.getStack().isEmpty());
                    assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
                });
        waitStackResolved(1, MAIN, playerA);
        finish();
        assertFetched("Swamp");
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup(true, "Swamp");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", "Bloodstained Mire");
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("the opponent has tapped the fetchland", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent("Bloodstained Mire", playerA).isTapped()));
        checkPlayableAbility("tapped source cannot pay tap cost", 1, PhaseStep.BEGIN_COMBAT,
                playerA, FETCH, false);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        assertBlocked(true, true, 20);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(false, "Swamp");
        checkPlayableAbility("missing source cannot activate", 1, MAIN, playerA, FETCH, false);
        finish();
        assertBlocked(false, false, 20);
        assertPermanentCount(playerA, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup(true, "Swamp");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("life payment leaves zero", 1, MAIN, playerA, 0);
        checkPlayableAbility("cannot pay from zero", 1, MAIN, playerA, FETCH, false);
        finish();
        assertBlocked(true, false, 0);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPermanentCount(playerA, 3);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup(true, "Swamp");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        activateAndResolve("Swamp");
        finish();
        assertLife(playerA, 0);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertMoved("Swamp");
        assertTappedCount("Swamp", false, 1);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, "Bloodstained Mire", 0);
        assertGraveyardCount(playerA, "Bloodstained Mire", 1);
        assertPermanentCount(playerA, 2);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup(true, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        checkPlayableAbility("life payment is prohibited", 1, MAIN, playerA, FETCH, false);
        finish();
        assertBlocked(true, false, 20);
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertPermanentCount(playerB, 2);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup(true, "Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        activateAndResolve("Swamp");
        finish();
        assertFetched("Swamp");
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertPermanentCount(playerA, 2);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup(true, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");
        runCode("capture source before Stifle", 1, MAIN, playerA,
                (info, player, game) -> sourceId = getPermanent("Bloodstained Mire", playerA).getId());
        activateAbility(1, MAIN, playerA, FETCH);
        runCode("nonmana activation is stacked and costs are paid", 1, MAIN, playerA,
                (info, player, game) -> {
                    assertFalse(game.getStack().isEmpty());
                    assertEquals(19, player.getLife());
                    assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
                    assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
                });
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        finish();
        assertPaidSourceSacrificed();
        assertUnmoved("Swamp");
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 0);
        assertShuffle(0);
        assertEquals(0, cancelledSearches);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerB, "Stifle", 0);
        assertPermanentCount(playerB, "Island", 1);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup(true, "Swamp", "Mountain", "Plains");
        activateAndResolve("Swamp");
        finish();
        assertFetched("Swamp");
        assertUnmoved("Mountain");
        assertUnmoved("Plains");
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup(true, "Swamp");
        failToFind = true;
        activateAndResolve(null);
        finish();
        assertZeroFind("Swamp");
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup(true);
        activateAndResolve(null);
        finish();
        assertZeroFind();
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        setup(true, "Mountain");
        activateAndResolve("Mountain");
        runCode("ordinary entry was untapped and noncreature", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent land = getPermanent("Mountain", playerA);
                    assertFalse(land.isTapped());
                    assertFalse(land.getCardType(game).contains(CardType.CREATURE));
                });
        checkPlayableAbility("fetched Mountain can make red mana", 1, MAIN,
                playerA, "{T}: Add {R}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {R}");
        checkManaPool("Mountain produced red mana", 1, MAIN, playerA, "R", 1);
        finish();
        assertPaidSourceSacrificed();
        assertMoved("Mountain");
        assertTappedCount("Mountain", true, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        setup(true, "Swamp");
        addCard(Zone.HAND, playerA, "Plains");
        activateAndResolve("Swamp");
        playLand(1, MAIN, playerA, "Plains");
        finish();
        assertFetched("Swamp");
        assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Plains", false, 1);
        assertHandCount(playerA, "Plains", 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 2);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        setup(false, "Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Bloodstained Mire");
        addCard(Zone.HAND, playerA, "Twiddle");
        checkPlayableAbility("funding Island untapped", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, "Bloodstained Mire");
        runCode("Root Maze taps the land on entry", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent("Bloodstained Mire", playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", "Bloodstained Mire");
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle untapped the fetchland", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent("Bloodstained Mire", playerA).isTapped()));
        activateAndResolve("Swamp");
        checkPlayableAbility("Root Maze tapped fetched Swamp cannot tap", 1, MAIN,
                playerA, "{T}: Add {B}", false);
        finish();
        assertPaidSourceSacrificed();
        assertMoved("Swamp");
        assertTappedCount("Swamp", true, 1);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertPermanentCount(playerA, 3);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        setup(true, "Blood Crypt");
        setChoice(playerA, true);
        activateAndResolve("Blood Crypt");
        finish();
        assertLife(playerA, 17);
        assertLife(playerB, 20);
        assertMoved("Blood Crypt");
        assertTappedCount("Blood Crypt", false, 1);
        assertPermanentCount(playerA, "Bloodstained Mire", 0);
        assertGraveyardCount(playerA, "Bloodstained Mire", 1);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(false, "Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.HAND, playerA, "Bloodstained Mire");
        playLand(1, MAIN, playerA, "Bloodstained Mire");
        runCode("new source is a creature land", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent source = getPermanent("Bloodstained Mire", playerA);
                    assertTrue(source.getCardType(game).contains(CardType.CREATURE));
                    assertTrue(source.getCardType(game).contains(CardType.LAND));
                    assertFalse(source.isTapped());
                });
        checkPlayableAbility("newly controlled creature source is summoning sick", 1,
                MAIN, playerA, FETCH, false);
        finish();
        assertBlocked(true, false, 20);
        assertHandCount(playerA, "Bloodstained Mire", 0);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertPermanentCount(playerA, 2);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup(true, "Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Bloodstained Mire");
        waitStackResolved(1, MAIN, playerA);
        checkPlayableAbility("named source ability is prohibited", 1, MAIN, playerA, FETCH, false);
        finish();
        assertBlocked(true, false, 20);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, 3);
        assertHandCount(playerA, "Pithing Needle", 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup(true, "Mountain");
        runCode("snapshot the real commander registration and watcher", 1, MAIN,
                playerA, (info, player, game) -> {
                    Card commander = getCommandCards(playerA).stream()
                            .filter(c -> c.getName().equals("Isamaru, Hound of Konda"))
                            .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
                    commanderId = commander.getId();
                    commanderZone = game.getState().getZone(commanderId);
                    commanderIds = new HashSet<>(player.getCommandersIds());
                    assertTrue(commanderIds.contains(commanderId));
                    assertEquals(Zone.COMMAND, commanderZone);
                    CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
                    assertNotNull(watcher);
                    commanderPlays = watcher.getPlaysCount(commanderId);
                    playerCommanderPlays = watcher.getPlayerCount(player.getId());
                });
        activateAndResolve("Mountain");
        runCode("commander registration and cast counts are unchanged", 1, MAIN,
                playerA, (info, player, game) -> {
                    assertNotNull(game.getCard(commanderId));
                    assertEquals(commanderId, game.getCard(commanderId).getId());
                    assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
                    assertEquals(commanderZone, game.getState().getZone(commanderId));
                    assertEquals(commanderIds, new HashSet<>(player.getCommandersIds()));
                    assertTrue(player.getCommandersIds().contains(commanderId));
                    CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
                    assertNotNull(watcher);
                    assertEquals(commanderPlays, watcher.getPlaysCount(commanderId));
                    assertEquals(playerCommanderPlays, watcher.getPlayerCount(player.getId()));
                });
        finish();
        assertFetched("Mountain");
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        setupAnnexSource();
        runCode("capture owner source UUID and zone counter", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent source = getPermanent("Bloodstained Mire", playerA);
                    sourceId = source.getId();
                    sourceZoneCounter = source.getZoneChangeCounter(game);
                    assertEquals(playerB.getId(), source.getOwnerId());
                    assertEquals(playerA.getId(), source.getControllerId());
                });
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Swamp");
        setChoice(playerB, true);
        runCode("return the sacrificed source before the stacked ability resolves", 1,
                MAIN, playerA, (info, player, game) -> {
                    assertEquals(19, player.getLife());
                    assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
                    assertTrue(game.getPlayer(playerB.getId()).getGraveyard().contains(sourceId));
                    assertEquals(1, player.getLibrary().getCards(game).size());
                    assertEquals("Swamp", player.getLibrary().getCards(game).get(0).getName());
                    assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
                    Card card = game.getCard(sourceId);
                    assertNotNull(card);
                    assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
                    Permanent returned = game.getPermanent(sourceId);
                    assertNotNull(returned);
                    assertEquals(sourceId, returned.getId());
                    assertEquals(playerB.getId(), returned.getOwnerId());
                    assertEquals(playerB.getId(), returned.getControllerId());
                    assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
                    assertTrue(returned.getZoneChangeCounter(game) > sourceZoneCounter);
                    assertFalse(game.getStack().isEmpty());
                });
        waitStackResolved(1, MAIN, playerA);
        runCode("returned source remains under its owner after the original search", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent returned = game.getPermanent(sourceId);
                    assertNotNull(returned);
                    assertEquals(sourceId, returned.getId());
                    assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
                    assertEquals(playerB.getId(), returned.getOwnerId());
                    assertEquals(playerB.getId(), returned.getControllerId());
                    assertFalse(returned.isTapped());
                    assertTrue(returned.getZoneChangeCounter(game) > sourceZoneCounter);
                    Permanent found = getPermanent("Swamp", playerA);
                    assertNotNull(found);
                    assertEquals(playerA.getId(), found.getControllerId());
                });
        finish();
        assertAnnexFetch();
        assertPermanentCount(playerA, "Bloodstained Mire", 0);
        assertPermanentCount(playerB, "Bloodstained Mire", 1);
        assertTappedCount("Bloodstained Mire", false, 1);
        assertGraveyardCount(playerB, "Bloodstained Mire", 0);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 2);
    }
}
