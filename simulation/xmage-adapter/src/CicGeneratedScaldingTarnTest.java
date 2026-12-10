package org.mage.test.cards.cic;

import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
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
import static org.junit.Assert.*;

public class CicGeneratedScaldingTarnTest extends CardTestCommanderDuelBase {
    private static final String TARN = "Scalding Tarn";
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final String OBSERVER = "Cosi's Trickster";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private UUID fixtureId;
    private int sourceCounter;
    private int fixtureCounter;
    private int initialLibrarySize;
    private UUID commanderId;
    private Zone commanderZone;
    private Set<UUID> commanders;
    private int commanderPlays;
    private int playerPlays;

    public CicGeneratedScaldingTarnTest() {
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

    private void setup(boolean withSource) {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        fixtureId = null;
        sourceCounter = 0;
        fixtureCounter = 0;
        initialLibrarySize = 0;
        commanderId = null;
        commanderZone = null;
        commanders = null;
        commanderPlays = 0;
        playerPlays = 0;
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        setLife(playerA, 20);
        setLife(playerB, 20);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        if (withSource) {
            addCard(Zone.BATTLEFIELD, playerA, TARN);
        }
        addCard(Zone.BATTLEFIELD, playerB, OBSERVER);
        skipInitShuffling();
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        runCode("snapshot initial library and source", 1, MAIN, playerA, (info, player, game) -> {
            initialLibrarySize = player.getLibrary().getCards(game).size();
            if (withSource) {
                Permanent source = getPermanent(TARN, playerA);
                assertNotNull(source);
                sourceId = source.getId();
                sourceCounter = source.getZoneChangeCounter(game);
                assertFalse(source.isTapped());
            }
        });
    }

    private void paidBeforeResolution() {
        runCode("all source costs precede resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            assertNotNull(sourceId);
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(game.getOwnerId(sourceId)).getGraveyard().contains(sourceId));
            assertEquals(initialLibrarySize, player.getLibrary().getCards(game).size());
            assertFalse(game.getStack().isEmpty());
            Permanent last = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(last);
            assertTrue(last.isTapped());
        });
    }

    private void search(String name) {
        activateAbility(1, MAIN, playerA, FETCH);
        if (name != null) {
            addTarget(playerA, name);
        }
        setChoice(playerB, true);
        paidBeforeResolution();
        waitStackResolved(1, MAIN, playerA);
    }

    private void searchFromOneLife(String name) {
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, name);
        setChoice(playerB, true);
        runCode("one life was paid before resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(0, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(player.getGraveyard().contains(sourceId));
            assertEquals(initialLibrarySize, player.getLibrary().getCards(game).size());
            assertFalse(game.getStack().isEmpty());
            assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
        });
        waitStackResolved(1, MAIN, playerA);
    }

    private void common(int life, int shuffles, int cancellations) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertCounterCount(playerB, OBSERVER, CounterType.P1P1, shuffles);
        assertEquals(cancellations, cancelledSearches);
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
    }

    private void spent(int life, int cancellations) {
        common(life, 1, cancellations);
        assertPermanentCount(playerA, TARN, 0);
        assertPermanentCount(playerB, TARN, 0);
        assertGraveyardCount(playerA, TARN, 1);
        assertGraveyardCount(playerB, TARN, 0);
        assertHandCount(playerA, TARN, 0);
    }

    private void found(String name, int life, int aPermanents, int bPermanents, boolean tapped) {
        spent(life, 0);
        assertPermanentCount(playerA, name, 1);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertPermanentCount(playerB, name, 0);
        assertTappedCount(name, tapped, 1);
        Permanent result = getPermanent(name, playerA);
        assertNotNull(result);
        assertEquals(playerA.getId(), result.getControllerId());
        assertEquals(playerA.getId(), result.getOwnerId());
        assertPermanentCount(playerA, aPermanents);
        assertPermanentCount(playerB, bPermanents);
    }

    private void unchanged(String... libraryNames) {
        for (String name : libraryNames) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
        assertLibraryCount(playerA, libraryNames.length);
    }

    private void blockedCheck(TestPlayer player) {
        checkPlayableAbility("fetch is unavailable", 1, MAIN, player, FETCH, false);
    }

    private void retained(int life, boolean tapped, int aTotal, int bTotal, String... libraryNames) {
        common(life, 0, 0);
        assertPermanentCount(playerA, TARN, 1);
        assertPermanentCount(playerB, TARN, 0);
        assertGraveyardCount(playerA, TARN, 0);
        assertGraveyardCount(playerB, TARN, 0);
        assertHandCount(playerA, TARN, 0);
        assertTappedCount(TARN, tapped, 1);
        assertPermanentCount(playerA, aTotal);
        assertPermanentCount(playerB, bTotal);
        unchanged(libraryNames);
        assertLibraryCount(playerB, 0);
    }

    private void ordinarySetup(String name) {
        setup(true);
        addCard(Zone.LIBRARY, playerA, name);
        search(name);
    }

    private void ordinaryResult(String name) {
        found(name, 19, 1, 1, false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        ordinarySetup("Island");
        execute();
        ordinaryResult("Island");
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        ordinarySetup("Mountain");
        execute();
        ordinaryResult("Mountain");
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        ordinarySetup("Snow-Covered Island");
        execute();
        ordinaryResult("Snow-Covered Island");
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        ordinarySetup("Snow-Covered Mountain");
        execute();
        ordinaryResult("Snow-Covered Mountain");
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        ordinarySetup("Tropical Island");
        execute();
        ordinaryResult("Tropical Island");
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        ordinarySetup("Plateau");
        execute();
        ordinaryResult("Plateau");
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Volcanic Island");
        runCode("snapshot the dual", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Volcanic Island")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            assertTrue(card.getSubtype().contains(SubType.ISLAND));
            assertTrue(card.getSubtype().contains(SubType.MOUNTAIN));
            fixtureId = card.getId();
            fixtureCounter = card.getZoneChangeCounter(game);
        });
        search("Volcanic Island");
        runCode("the same dual entered once", 1, MAIN, playerA, (info, player, game) -> {
            Permanent card = game.getPermanent(fixtureId);
            assertNotNull(card);
            assertEquals(fixtureId, card.getId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(fixtureId));
            assertEquals(fixtureCounter + 1, card.getZoneChangeCounter(game));
        });
        execute();
        ordinaryResult("Volcanic Island");
        assertEquals(fixtureId, getPermanent("Volcanic Island", playerA).getId());
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Swamp");
        addCard(Zone.LIBRARY, playerA, "Bayou");
        search(null);
        execute();
        spent(19, 1);
        unchanged("Swamp", "Bayou");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Wastes");
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        search(null);
        execute();
        spent(19, 1);
        unchanged("Wastes", "Command Tower");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Ornithopter")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            card.getSubtype().add(SubType.ISLAND);
            assertTrue(card.getCardType().contains(CardType.ARTIFACT));
            assertFalse(card.getCardType().contains(CardType.LAND));
            assertTrue(card.getSubtype().contains(SubType.ISLAND));
            fixtureId = card.getId();
        });
        search("Ornithopter");
        runCode("nonland identity survives the search", 1, MAIN, playerA, (info, player, game) -> {
            Permanent card = game.getPermanent(fixtureId);
            assertNotNull(card);
            assertEquals(fixtureId, card.getId());
            assertTrue(card.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(card.getCardType(game).contains(CardType.LAND));
            assertTrue(card.getSubtype(game).contains(SubType.ISLAND));
            assertEquals(player.getId(), card.getControllerId());
        });
        execute();
        ordinaryResult("Ornithopter");
        assertEquals(fixtureId, getPermanent("Ornithopter", playerA).getId());
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        search("Island");
        execute();
        found("Island", 19, 1, 1, false);
        unchanged("Mountain");
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        failToFind = true;
        search(null);
        execute();
        spent(19, 1);
        unchanged("Island");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup(true);
        checkPlayableAbility("empty library does not bar activation", 1, MAIN, playerA, FETCH, true);
        search(null);
        execute();
        spent(19, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerB, "Mountain");
        search("Island");
        execute();
        found("Island", 19, 1, 1, false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Mountain", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerB, "Mountain", 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        blockedCheck(playerB);
        execute();
        retained(20, false, 1, 1, "Island");
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    private void annexSetup() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerB, TARN);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerB, "Snow-Covered Island");
        runCode("snapshot opponent-owned source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(TARN, playerB);
            assertNotNull(source);
            sourceId = source.getId();
            sourceCounter = source.getZoneChangeCounter(game);
            assertEquals(playerB.getId(), source.getOwnerId());
            assertEquals(playerB.getId(), source.getControllerId());
        });
        castSpell(1, MAIN, playerA, "Annex", TARN);
        waitStackResolved(1, MAIN, playerA);
        runCode("Annex persistently controls the source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = game.getPermanent(sourceId);
            assertNotNull(source);
            assertEquals(playerB.getId(), source.getOwnerId());
            assertEquals(playerA.getId(), source.getControllerId());
            assertFalse(source.isTapped());
        });
    }

    private void annexResult(boolean returned) {
        common(19, 1, 0);
        assertPermanentCount(playerA, TARN, 0);
        assertPermanentCount(playerB, TARN, returned ? 1 : 0);
        assertGraveyardCount(playerA, TARN, 0);
        assertGraveyardCount(playerB, TARN, returned ? 0 : 1);
        assertPermanentCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertHandCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, "Mountain", 1);
        assertPermanentCount(playerB, "Mountain", 0);
        assertTappedCount("Mountain", false, 1);
        assertLibraryCount(playerA, "Mountain", 0);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertLibraryCount(playerB, "Snow-Covered Island", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerA, "Snow-Covered Island", 0);
        assertPermanentCount(playerB, "Snow-Covered Island", 0);
        assertHandCount(playerB, 0);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, returned ? 2 : 1);
        Permanent result = getPermanent("Mountain", playerA);
        assertEquals(playerA.getId(), result.getControllerId());
        assertEquals(playerA.getId(), result.getOwnerId());
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        annexSetup();
        search("Mountain");
        runCode("owner's graveyard received the sacrificed source", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(playerB.getId()).getGraveyard().contains(sourceId));
            assertFalse(player.getGraveyard().contains(sourceId));
        });
        execute();
        annexResult(false);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 1);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        search("Island");
        execute();
        ordinaryResult("Island");
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        castSpell(1, MAIN, playerB, "Twiddle", TARN);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("Twiddle left source tapped", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            assertTrue(getPermanent(TARN, playerA).isTapped());
        });
        checkPlayableAbility("tapped source cannot pay tap cost", 1, PhaseStep.BEGIN_COMBAT, playerA, FETCH, false);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        common(20, 0, 0);
        assertPermanentCount(playerA, TARN, 1);
        assertTappedCount(TARN, true, 1);
        assertGraveyardCount(playerA, TARN, 0);
        assertGraveyardCount(playerB, TARN, 0);
        unchanged("Mountain");
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 2);
        assertPermanentCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(false);
        addCard(Zone.LIBRARY, playerA, "Island");
        blockedCheck(playerA);
        execute();
        common(20, 0, 0);
        assertPermanentCount(playerA, TARN, 0);
        assertPermanentCount(playerB, TARN, 0);
        assertGraveyardCount(playerA, TARN, 0);
        assertGraveyardCount(playerB, TARN, 0);
        assertHandCount(playerA, TARN, 0);
        unchanged("Island");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup(true);
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        addCard(Zone.LIBRARY, playerA, "Island");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("real mana cost brought life to zero", 1, MAIN, playerA, 0);
        blockedCheck(playerA);
        execute();
        retained(0, false, 3, 1, "Island");
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertGraveyardCount(playerA, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup(true);
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.LIBRARY, playerA, "Island");
        checkPlayableAbility("one life is sufficient", 1, MAIN, playerA, FETCH, true);
        searchFromOneLife("Island");
        execute();
        found("Island", 0, 2, 1, false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        addCard(Zone.LIBRARY, playerA, "Island");
        blockedCheck(playerA);
        execute();
        retained(20, false, 1, 2, "Island");
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        addCard(Zone.LIBRARY, playerA, "Island");
        search("Island");
        execute();
        found("Island", 19, 2, 1, false);
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");
        activateAbility(1, MAIN, playerA, FETCH);
        paidBeforeResolution();
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        waitStackResolved(1, MAIN, playerA);
        execute();
        common(19, 0, 0);
        assertPermanentCount(playerA, TARN, 0);
        assertPermanentCount(playerB, TARN, 0);
        assertGraveyardCount(playerA, TARN, 1);
        assertGraveyardCount(playerB, TARN, 0);
        unchanged("Mountain");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 2);
        assertPermanentCount(playerB, "Island", 1);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerB, "Stifle", 0);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerA, "Swamp");
        search("Island");
        execute();
        found("Island", 19, 1, 1, false);
        unchanged("Mountain", "Swamp");
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Swamp");
        failToFind = true;
        search(null);
        execute();
        spent(19, 1);
        unchanged("Island", "Swamp");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup(true);
        search(null);
        execute();
        spent(19, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        search("Island");
        runCode("basic enters untapped and is not a creature", 1, MAIN, playerA, (info, player, game) -> {
            Permanent card = getPermanent("Island", playerA);
            assertFalse(card.isTapped());
            assertFalse(card.getCardType(game).contains(CardType.CREATURE));
        });
        checkPlayableAbility("new land can produce mana", 1, MAIN, playerA, "{T}: Add {U}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {U}");
        checkManaPool("same-phase blue mana", 1, MAIN, playerA, "U", 1);
        execute();
        found("Island", 19, 1, 1, true);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.HAND, playerA, "Mountain");
        search("Island");
        playLand(1, MAIN, playerA, "Mountain");
        execute();
        found("Island", 19, 2, 1, false);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, TARN);
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        checkPlayableAbility("funding Island is usable", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, TARN);
        runCode("Root Maze affects played fetch", 1, MAIN, playerA, (info, player, game) -> {
            assertFalse(getPermanent("Island", playerA).isTapped());
            assertTrue(getPermanent(TARN, playerA).isTapped());
        });
        castSpell(1, MAIN, playerA, "Twiddle", TARN);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle untapped source legally", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(TARN, playerA);
            assertFalse(source.isTapped());
            sourceId = source.getId();
            sourceCounter = source.getZoneChangeCounter(game);
        });
        search("Mountain");
        checkPlayableAbility("replacement leaves fetched Mountain unusable", 1, MAIN, playerA, "{T}: Add {R}", false);
        execute();
        found("Mountain", 19, 3, 1, true);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertTappedCount("Island", true, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertGraveyardCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Steam Vents");
        setChoice(playerA, true);
        search("Steam Vents");
        execute();
        found("Steam Vents", 17, 1, 1, false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.HAND, playerA, TARN);
        addCard(Zone.LIBRARY, playerA, "Island");
        playLand(1, MAIN, playerA, TARN);
        runCode("new source is an untapped creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(TARN, playerA);
            assertTrue(source.getCardType(game).contains(CardType.CREATURE));
            assertTrue(source.getCardType(game).contains(CardType.LAND));
            assertFalse(source.isTapped());
        });
        blockedCheck(playerA);
        execute();
        retained(20, false, 2, 1, "Island");
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.LIBRARY, playerA, "Island");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, TARN);
        waitStackResolved(1, MAIN, playerA);
        blockedCheck(playerA);
        execute();
        retained(20, false, 3, 1, "Island");
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertHandCount(playerA, "Pithing Needle", 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        runCode("snapshot registered commander and actual cast watcher", 1, MAIN, playerA, (info, player, game) -> {
            Card commander = getCommandCards(playerA).stream()
                    .filter(c -> c.getName().equals("Isamaru, Hound of Konda")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            commanderId = commander.getId();
            commanderZone = game.getState().getZone(commanderId);
            assertEquals(Zone.COMMAND, commanderZone);
            commanders = new HashSet<>(player.getCommandersIds());
            assertTrue(commanders.contains(commanderId));
            assertEquals(1, commanders.size());
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            commanderPlays = watcher.getPlaysCount(commanderId);
            playerPlays = watcher.getPlayerCount(player.getId());
        });
        search("Island");
        runCode("fetch does not cast or alter commander", 1, MAIN, playerA, (info, player, game) -> {
            assertNotNull(game.getCard(commanderId));
            assertEquals(commanderId, game.getCard(commanderId).getId());
            assertEquals(commanderZone, game.getState().getZone(commanderId));
            assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
            assertEquals(commanders, new HashSet<>(player.getCommandersIds()));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(commanderPlays, watcher.getPlaysCount(commanderId));
            assertEquals(playerPlays, watcher.getPlayerCount(player.getId()));
        });
        execute();
        ordinaryResult("Island");
        assertEquals(commanderId, getCommandCards(playerA).stream()
                .filter(c -> c.getName().equals("Isamaru, Hound of Konda")).findFirst()
                .orElseThrow(() -> new AssertionError("missing fixture")).getId());
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        annexSetup();
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Mountain");
        setChoice(playerB, true);
        paidBeforeResolution();
        runCode("return source as a new object before old ability resolves", 1, MAIN, playerA, (info, player, game) -> {
            Card card = game.getCard(sourceId);
            assertNotNull(card);
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertEquals(playerB.getId(), card.getOwnerId());
            assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned);
            assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(returned.isTapped());
            assertFalse(game.getStack().isEmpty());
            assertEquals(19, player.getLife());
            assertEquals(initialLibrarySize, player.getLibrary().getCards(game).size());
            fixtureCounter = returned.getZoneChangeCounter(game);
        });
        waitStackResolved(1, MAIN, playerA);
        runCode("old ability retains its controller and leaves new source alone", 1, MAIN, playerA, (info, player, game) -> {
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned);
            assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertEquals(fixtureCounter, returned.getZoneChangeCounter(game));
            assertFalse(returned.isTapped());
            assertEquals(19, player.getLife());
            assertEquals(20, game.getPlayer(playerB.getId()).getLife());
            assertEquals(playerA.getId(), getPermanent("Mountain", playerA).getControllerId());
        });
        execute();
        annexResult(true);
        Permanent returned = getPermanent(TARN, playerB);
        assertNotNull(returned);
        assertEquals(sourceId, returned.getId());
        assertEquals(playerB.getId(), returned.getOwnerId());
        assertEquals(playerB.getId(), returned.getControllerId());
        assertTappedCount(TARN, false, 1);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
    }
}
