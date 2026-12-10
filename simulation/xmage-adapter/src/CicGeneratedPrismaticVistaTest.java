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
import mage.constants.SuperType;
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

public class CicGeneratedPrismaticVistaTest extends CardTestCommanderDuelBase {
    private static final String VISTA = "Prismatic Vista";
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private int sourceZoneCounter;
    private UUID commanderId;
    private Zone commanderZone;
    private Set<UUID> commanderIds;
    private int commanderPlays;
    private int playerPlays;

    public CicGeneratedPrismaticVistaTest() {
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
                            target.getAffectedAbilityControllerId(getId()),
                            source, game, cards).isEmpty())) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void setup(boolean sourceOnBattlefield) {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        sourceZoneCounter = 0;
        commanderId = null;
        commanderZone = null;
        commanderIds = null;
        commanderPlays = 0;
        playerPlays = 0;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        if (sourceOnBattlefield) {
            addCard(Zone.BATTLEFIELD, playerA, VISTA);
        }
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        addCard(Zone.LIBRARY, playerB, "Island");
        skipInitShuffling();
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void captureSource(boolean opponentOwner) {
        runCode("capture actual source identity", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(VISTA, playerA);
            assertNotNull(source);
            sourceId = source.getId();
            sourceZoneCounter = source.getZoneChangeCounter(game);
            assertEquals(opponentOwner ? playerB.getId() : playerA.getId(), source.getOwnerId());
            assertEquals(playerA.getId(), game.getControllerId(sourceId));
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertFalse(source.isTapped());
        });
    }

    private void costsOnStack(boolean opponentOwner, int startingLife, int librarySize) {
        runCode("costs paid while search is still on stack", 1, MAIN, playerA, (info, player, game) -> {
            assertNotNull(sourceId);
            assertEquals(startingLife - 1, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(opponentOwner ? playerB.getId() : playerA.getId())
                    .getGraveyard().contains(sourceId));
            assertEquals(librarySize, player.getLibrary().getCards(game).size());
            assertFalse(game.getStack().isEmpty());
            Permanent lastKnown = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(lastKnown);
            assertTrue(lastKnown.isTapped());
        });
    }

    private void fetch(String name, int librarySize) {
        captureSource(false);
        activateAbility(1, MAIN, playerA, FETCH);
        if (name != null) {
            addTarget(playerA, name);
        }
        costsOnStack(false, 20, librarySize);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void opponentUnchanged(int counters, int battlefieldCount) {
        assertLife(playerB, 20);
        assertLibraryCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, battlefieldCount);
        assertPermanentCount(playerB, VISTA, 0);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, counters);
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
    }

    private void paid(int life, boolean opponentOwner, int cancelled) {
        assertLife(playerA, life);
        assertPermanentCount(playerA, VISTA, 0);
        assertPermanentCount(playerB, VISTA, 0);
        assertGraveyardCount(playerA, VISTA, opponentOwner ? 0 : 1);
        assertGraveyardCount(playerB, VISTA, opponentOwner ? 1 : 0);
        assertEquals(cancelled, cancelledSearches);
    }

    private void found(String name, boolean tapped) {
        assertPermanentCount(playerA, name, 1);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertPermanentCount(playerB, name, 0);
        assertTappedCount(name, tapped, 1);
        assertEquals(playerA.getId(), getPermanent(name, playerA).getOwnerId());
    }

    private void retained(String name, int count) {
        assertLibraryCount(playerA, name, count);
        assertPermanentCount(playerA, name, 0);
        assertPermanentCount(playerB, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
    }

    private void checkBasic(String name) {
        runCode("fetched card is a basic land controlled by searching player", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent card = getPermanent(name, playerA);
                    assertNotNull(card);
                    assertTrue(card.getSuperType(game).contains(SuperType.BASIC));
                    assertTrue(card.getCardType(game).contains(CardType.LAND));
                    assertEquals(player.getId(), game.getControllerId(card.getId()));
                    assertFalse(card.isTapped());
                });
    }

    private void ordinarySetup(String name) {
        setup(true);
        addCard(Zone.LIBRARY, playerA, name);
        fetch(name, 1);
        checkBasic(name);
    }

    private void ordinaryResult(String name) {
        paid(19, false, 0);
        found(name, false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
        opponentUnchanged(1, 1);
    }

    @Test
    public void PlainsBasicLandQualifies() {
        ordinarySetup("Plains");
        execute();
        ordinaryResult("Plains");
    }

    @Test
    public void IslandBasicLandQualifies() {
        ordinarySetup("Island");
        execute();
        ordinaryResult("Island");
    }

    @Test
    public void SwampBasicLandQualifies() {
        ordinarySetup("Swamp");
        execute();
        ordinaryResult("Swamp");
    }

    @Test
    public void MountainBasicLandQualifies() {
        ordinarySetup("Mountain");
        execute();
        ordinaryResult("Mountain");
    }

    @Test
    public void ForestBasicLandQualifies() {
        ordinarySetup("Forest");
        execute();
        ordinaryResult("Forest");
    }

    @Test
    public void ColorlessBasicWastesQualifies() {
        ordinarySetup("Wastes");
        runCode("no basic land subtype needed", 1, MAIN, playerA, (info, player, game) -> {
            Permanent wastes = getPermanent("Wastes", playerA);
            assertFalse(wastes.getSubtype(game).contains(SubType.PLAINS));
            assertFalse(wastes.getSubtype(game).contains(SubType.ISLAND));
            assertFalse(wastes.getSubtype(game).contains(SubType.SWAMP));
            assertFalse(wastes.getSubtype(game).contains(SubType.MOUNTAIN));
            assertFalse(wastes.getSubtype(game).contains(SubType.FOREST));
        });
        execute();
        ordinaryResult("Wastes");
    }

    @Test
    public void SnowCoveredBasicLandQualifies() {
        ordinarySetup("Snow-Covered Forest");
        runCode("snow basic remains snow", 1, MAIN, playerA, (info, player, game) ->
                assertTrue(getPermanent("Snow-Covered Forest", playerA)
                        .getSuperType(game).contains(SuperType.SNOW)));
        execute();
        ordinaryResult("Snow-Covered Forest");
    }

    private void verifyNonbasicLand(String name, boolean creature, SubType subtype) {
        runCode("inspect rejected land " + name, 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals(name)).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            assertTrue(card.getCardType(game).contains(CardType.LAND));
            assertFalse(card.getSuperType(game).contains(SuperType.BASIC));
            assertEquals(creature, card.getCardType(game).contains(CardType.CREATURE));
            if (subtype != null) {
                assertTrue(card.getSubtype(game).contains(subtype));
            }
        });
    }

    private void zeroResult(int librarySize, String... names) {
        paid(19, false, 1);
        assertPermanentCount(playerA, 0);
        assertLibraryCount(playerA, librarySize);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
        for (String name : names) {
            retained(name, 1);
        }
        opponentUnchanged(1, 1);
    }

    @Test
    public void NonbasicDualLandsAreRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerA, "Tropical Island");
        verifyNonbasicLand("Taiga", false, SubType.FOREST);
        verifyNonbasicLand("Tropical Island", false, SubType.ISLAND);
        runCode("dual subtypes do not confer Basic", 1, MAIN, playerA, (info, player, game) -> {
            for (Card card : player.getLibrary().getCards(game)) {
                assertTrue(card.getSubtype(game).contains(SubType.FOREST));
                assertTrue(card.getSubtype(game).contains(card.getName().equals("Taiga")
                        ? SubType.MOUNTAIN : SubType.ISLAND));
            }
        });
        fetch(null, 2);
        execute();
        zeroResult(2, "Taiga", "Tropical Island");
    }

    @Test
    public void NonbasicCommandTowerIsRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        verifyNonbasicLand("Command Tower", false, null);
        fetch(null, 1);
        execute();
        zeroResult(1, "Command Tower");
    }

    @Test
    public void BasicNonlandCardIsRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Ornithopter")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            card.getSuperType().add(SuperType.BASIC);
            assertTrue(card.getSuperType(game).contains(SuperType.BASIC));
            assertTrue(card.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(card.getCardType(game).contains(CardType.LAND));
        });
        fetch(null, 1);
        runCode("rejected fixture retains its intrinsic characteristics", 1, MAIN, playerA,
                (info, player, game) -> {
                    Card card = player.getLibrary().getCards(game).stream()
                            .filter(c -> c.getName().equals("Ornithopter")).findFirst()
                            .orElseThrow(() -> new AssertionError("missing fixture"));
                    assertTrue(card.getSuperType(game).contains(SuperType.BASIC));
                    assertFalse(card.getCardType(game).contains(CardType.LAND));
                });
        execute();
        zeroResult(1, "Ornithopter");
    }

    @Test
    public void NonbasicDryadArborIsRejected() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Dryad Arbor");
        verifyNonbasicLand("Dryad Arbor", true, SubType.FOREST);
        fetch(null, 1);
        execute();
        zeroResult(1, "Dryad Arbor");
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Island");
        fetch("Forest", 2);
        checkBasic("Forest");
        execute();
        paid(19, false, 0);
        found("Forest", false);
        retained("Island", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        opponentUnchanged(1, 1);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        failToFind = true;
        fetch(null, 1);
        execute();
        zeroResult(1, "Forest");
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup(true);
        checkPlayableAbility("empty library is not a cost restriction", 1, MAIN, playerA, FETCH, true);
        fetch(null, 0);
        execute();
        zeroResult(0);
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        ordinarySetup("Forest");
        execute();
        ordinaryResult("Forest");
        assertLibraryCount(playerA, "Island", 0);
        assertPermanentCount(playerA, "Island", 0);
        assertHandCount(playerB, "Island", 0);
        assertGraveyardCount(playerB, "Island", 0);
        assertPermanentCount(playerB, "Island", 0);
        assertPermanentCount(playerB, "Forest", 0);
    }

    private void blockedCheck(TestPlayer player, PhaseStep step) {
        checkPlayableAbility("fetch activation prohibited", 1, step, player, FETCH, false);
    }

    private void blockedResult(int life, boolean sourcePresent, boolean sourceTapped,
                               int aBattlefield, int bBattlefield) {
        assertLife(playerA, life);
        assertPermanentCount(playerA, VISTA, sourcePresent ? 1 : 0);
        assertPermanentCount(playerB, VISTA, 0);
        assertGraveyardCount(playerA, VISTA, 0);
        assertGraveyardCount(playerB, VISTA, 0);
        if (sourcePresent) {
            assertTappedCount(VISTA, sourceTapped, 1);
        }
        retained("Forest", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, aBattlefield);
        assertEquals(0, cancelledSearches);
        opponentUnchanged(0, bBattlefield);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        checkPlayableAbility("opponent cannot activate", 1, MAIN, playerB, FETCH, false);
        execute();
        blockedResult(20, true, false, 1, 1);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    private void annexSetup() {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerB, VISTA);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.LIBRARY, playerA, "Forest");
        castSpell(1, MAIN, playerA, "Annex", VISTA);
        waitStackResolved(1, MAIN, playerA);
        captureSource(true);
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        annexSetup();
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Forest");
        costsOnStack(true, 20, 1);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        checkBasic("Forest");
        execute();
        paid(19, true, 0);
        found("Forest", false);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, 5);
        assertGraveyardCount(playerA, "Annex", 1);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 1);
        assertHandCount(playerA, "Annex", 0);
        assertLibraryCount(playerA, 0);
        opponentUnchanged(1, 1);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        ordinarySetup("Forest");
        execute();
        ordinaryResult("Forest");
        assertNotNull(sourceId);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        castSpell(1, MAIN, playerB, "Twiddle", VISTA);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("Twiddle has resolved before the cost check", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent(VISTA, playerA).isTapped()));
        blockedCheck(playerA, PhaseStep.BEGIN_COMBAT);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        blockedResult(20, true, true, 1, 2);
        assertPermanentCount(playerB, "Island", 1);
        assertTappedCount("Island", true, 1);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 1);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(false);
        addCard(Zone.LIBRARY, playerA, "Forest");
        blockedCheck(playerA, MAIN);
        execute();
        blockedResult(20, false, false, 0, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup(true);
        setLife(playerA, 1);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("real mana cost reached zero", 1, MAIN, playerA, 0);
        blockedCheck(playerA, MAIN);
        execute();
        blockedResult(0, true, false, 3, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup(true);
        setLife(playerA, 1);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        captureSource(false);
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Forest");
        costsOnStack(false, 1, 1);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        checkBasic("Forest");
        execute();
        paid(0, false, 0);
        found("Forest", false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        opponentUnchanged(1, 1);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        blockedCheck(playerA, MAIN);
        execute();
        blockedResult(20, true, false, 1, 2);
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        fetch("Forest", 1);
        checkBasic("Forest");
        execute();
        paid(19, false, 0);
        found("Forest", false);
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        opponentUnchanged(1, 1);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");
        captureSource(false);
        activateAbility(1, MAIN, playerA, FETCH);
        costsOnStack(false, 20, 1);
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        waitStackResolved(1, MAIN, playerA);
        execute();
        paid(19, false, 0);
        retained("Forest", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertGraveyardCount(playerB, 1);
        assertHandCount(playerB, "Stifle", 0);
        assertPermanentCount(playerB, "Island", 1);
        assertTappedCount("Island", true, 1);
        opponentUnchanged(0, 2);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        fetch("Forest", 3);
        checkBasic("Forest");
        execute();
        paid(19, false, 0);
        found("Forest", false);
        retained("Island", 1);
        retained("Ornithopter", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
        opponentUnchanged(1, 1);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        failToFind = true;
        fetch(null, 1);
        execute();
        zeroResult(1, "Forest");
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup(true);
        fetch(null, 0);
        execute();
        zeroResult(0);
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        ordinarySetup("Forest");
        checkPlayableAbility("fresh land can produce mana", 1, MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {G}");
        checkManaPool("same phase green mana", 1, MAIN, playerA, "G", 1);
        execute();
        paid(19, false, 0);
        found("Forest", true);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        opponentUnchanged(1, 1);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        ordinarySetup("Forest");
        addCard(Zone.HAND, playerA, "Mountain");
        playLand(1, MAIN, playerA, "Mountain");
        execute();
        paid(19, false, 0);
        found("Forest", false);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, "Mountain", 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertLibraryCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        opponentUnchanged(1, 1);
    }

    private void rootMazeSetup(boolean includeShockland) {
        setup(false);
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, VISTA);
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.LIBRARY, playerA, "Forest");
        if (includeShockland) {
            addCard(Zone.LIBRARY, playerA, "Breeding Pool");
            verifyNonbasicLand("Breeding Pool", false, SubType.FOREST);
        }
        checkPlayableAbility("initial Island untapped in untap step", 1, MAIN, playerA, "{T}: Add {U}", true);
        runCode("funding Island is untapped", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent("Island", playerA).isTapped()));
        playLand(1, MAIN, playerA, VISTA);
        runCode("Root Maze affected played fetch", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent(VISTA, playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", VISTA);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        captureSource(false);
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Forest");
        costsOnStack(false, 20, includeShockland ? 2 : 1);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("fetched basic obeys replacement", 1, MAIN, playerA, (info, player, game) -> {
            Permanent forest = getPermanent("Forest", playerA);
            assertNotNull(forest);
            assertTrue(forest.getSuperType(game).contains(SuperType.BASIC));
            assertTrue(forest.getCardType(game).contains(CardType.LAND));
            assertTrue(forest.isTapped());
            assertEquals(playerA.getId(), game.getControllerId(forest.getId()));
        });
        checkPlayableAbility("replacement prevents immediate green mana", 1, MAIN, playerA,
                "{T}: Add {G}", false);
    }

    private void rootMazeResult(boolean includeShockland) {
        paid(19, false, 0);
        found("Forest", true);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertTappedCount("Island", true, 1);
        assertPermanentCount(playerA, 3);
        assertHandCount(playerA, VISTA, 0);
        assertHandCount(playerA, "Twiddle", 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertGraveyardCount(playerA, 2);
        assertLibraryCount(playerA, includeShockland ? 1 : 0);
        if (includeShockland) {
            retained("Breeding Pool", 1);
        }
        opponentUnchanged(1, 1);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        rootMazeSetup(false);
        execute();
        rootMazeResult(false);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        rootMazeSetup(true);
        execute();
        rootMazeResult(true);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(false);
        addCard(Zone.HAND, playerA, VISTA);
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.LIBRARY, playerA, "Forest");
        playLand(1, MAIN, playerA, VISTA);
        runCode("new land is an untapped creature", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(VISTA, playerA);
            assertNotNull(source);
            assertTrue(source.getCardType(game).contains(CardType.CREATURE));
            assertTrue(source.getCardType(game).contains(CardType.LAND));
            assertFalse(source.isTapped());
        });
        blockedCheck(playerA, MAIN);
        execute();
        blockedResult(20, true, false, 2, 1);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertHandCount(playerA, VISTA, 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup(true);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.LIBRARY, playerA, "Forest");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, VISTA);
        waitStackResolved(1, MAIN, playerA);
        blockedCheck(playerA, MAIN);
        execute();
        blockedResult(20, true, false, 3, 1);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Plains", true, 1);
        assertHandCount(playerA, "Pithing Needle", 0);
        assertGraveyardCount(playerA, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup(true);
        addCard(Zone.LIBRARY, playerA, "Forest");
        runCode("snapshot registered white commander", 1, MAIN, playerA, (info, player, game) -> {
            Card commander = getCommandCards(playerA).stream()
                    .filter(c -> c.getName().equals("Isamaru, Hound of Konda"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            commanderId = commander.getId();
            commanderZone = game.getState().getZone(commanderId);
            commanderIds = new HashSet<>(player.getCommandersIds());
            assertEquals(Zone.COMMAND, commanderZone);
            assertTrue(commanderIds.contains(commanderId));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            commanderPlays = watcher.getPlaysCount(commanderId);
            playerPlays = watcher.getPlayerCount(player.getId());
        });
        fetch("Forest", 1);
        checkBasic("Forest");
        runCode("fetch did not cast or move a commander", 1, MAIN, playerA, (info, player, game) -> {
            assertNotNull(game.getCard(commanderId));
            assertEquals("Isamaru, Hound of Konda", game.getCard(commanderId).getName());
            assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
            assertEquals(commanderZone, game.getState().getZone(commanderId));
            assertEquals(commanderIds, new HashSet<>(player.getCommandersIds()));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(commanderPlays, watcher.getPlaysCount(commanderId));
            assertEquals(playerPlays, watcher.getPlayerCount(player.getId()));
        });
        execute();
        ordinaryResult("Forest");
        assertNotNull(commanderId);
        assertTrue(commanderIds.contains(commanderId));
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        annexSetup();
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, "Forest");
        costsOnStack(true, 20, 1);
        runCode("return source under its owner's control before resolution", 1, MAIN, playerA,
                (info, player, game) -> {
                    Card card = game.getCard(sourceId);
                    assertNotNull(card);
                    assertEquals(playerB.getId(), card.getOwnerId());
                    assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
                    assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
                    Permanent returned = game.getPermanent(sourceId);
                    assertNotNull(returned);
                    assertEquals(sourceId, returned.getId());
                    assertEquals(playerB.getId(), returned.getOwnerId());
                    assertEquals(playerB.getId(), game.getControllerId(sourceId));
                    assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
                    assertTrue(returned.getZoneChangeCounter(game) > sourceZoneCounter);
                    assertFalse(returned.isTapped());
                    assertFalse(game.getStack().isEmpty());
                    assertEquals(19, player.getLife());
                    assertEquals(1, player.getLibrary().getCards(game).size());
                });
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        checkBasic("Forest");
        runCode("original ability retains original controller", 1, MAIN, playerA,
                (info, player, game) -> {
                    Permanent returned = game.getPermanent(sourceId);
                    assertNotNull(returned);
                    assertEquals(sourceId, returned.getId());
                    assertEquals(playerB.getId(), returned.getOwnerId());
                    assertEquals(playerB.getId(), game.getControllerId(sourceId));
                    assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
                    assertTrue(returned.getZoneChangeCounter(game) > sourceZoneCounter);
                    assertFalse(returned.isTapped());
                    assertEquals(playerA.getId(), game.getControllerId(getPermanent("Forest", playerA).getId()));
                    assertEquals(19, player.getLife());
                    assertEquals(20, game.getPlayer(playerB.getId()).getLife());
                });
        execute();
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertEquals(0, cancelledSearches);
        found("Forest", false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerA, VISTA, 0);
        assertPermanentCount(playerB, VISTA, 1);
        assertEquals(sourceId, getPermanent(VISTA, playerB).getId());
        assertEquals(playerB.getId(), getPermanent(VISTA, playerB).getOwnerId());
        assertTappedCount(VISTA, false, 1);
        assertGraveyardCount(playerA, VISTA, 0);
        assertGraveyardCount(playerB, VISTA, 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
        assertHandCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 2);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
    }
}
