package org.mage.test.cards.cic;

import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.StaticAbility;
import mage.constants.*;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import static org.junit.Assert.*;

public class CicGeneratedExplorationTest extends CardTestPlayerBase {
    private static final PhaseStep M = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep P = PhaseStep.POSTCOMBAT_MAIN;
    private void setup(TestPlayer p, int copies, int lands) {
        setStrictChooseMode(true);
        if (copies > 0) addCard(Zone.BATTLEFIELD, p, "Exploration", copies);
        if (lands > 0) addCard(Zone.HAND, p, "Forest", lands);
    }
    private void funding(TestPlayer p, String land, int n) { addCard(Zone.BATTLEFIELD, p, land, n); }
    private void playable(int turn, PhaseStep step, TestPlayer p, boolean yes) {
        checkPlayableAbility("Forest land permission " + turn + " " + step + " " + yes, turn, step, p, "Play Forest", yes);
    }
    private void plays(int turn, PhaseStep step, TestPlayer p, int n) {
        for (int i = 0; i < n; i++) { playable(turn, step, p, true); playLand(turn, step, p, "Forest"); }
    }
    private void finish(int turn) { setStopAt(turn, PhaseStep.END_TURN); execute(); }
    private void lands(TestPlayer p, int field, int hand) {
        assertPermanentCount(p, "Forest", field); assertHandCount(p, "Forest", hand);
    }
    private void resolve(int turn, PhaseStep step, TestPlayer p) { waitStackResolved(turn, step, p); }
    private void inspectController(int turn, PhaseStep step, TestPlayer priority, TestPlayer controller) {
        runCode("owner and controller", turn, step, priority, (info, player, game) -> {
            Permanent e = getPermanent("Exploration", controller);
            assertNotNull(e);
            assertEquals(playerA.getId(), e.getOwnerId());
            assertEquals(controller.getId(), game.getControllerId(e.getId()));
        });
    }

    @Test public void OneExplorationAllowsExactlyTwoLands() {
        setup(playerA, 1, 3); plays(1, M, playerA, 2); playable(1, M, playerA, false);
        runCode("static permission uses no stack or mana", 1, M, playerA, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            for (Ability a : getPermanent("Exploration", playerA).getAbilities(game)) {
                assertFalse(a.getZone() == Zone.BATTLEFIELD && a instanceof ActivatedAbility);
            }
        });
        finish(1); lands(playerA, 2, 1); assertPermanentCount(playerA, "Exploration", 1);
        assertTappedCount("Exploration", false, 1); assertTappedCount("Forest", false, 2);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }
    @Test public void WithoutExplorationOnlyOneLandIsPlayable() {
        setup(playerA, 0, 2); plays(1, M, playerA, 1); playable(1, M, playerA, false);
        finish(1); lands(playerA, 1, 1); assertPermanentCount(playerA, "Exploration", 0);
    }
    @Test public void CastingExplorationDoesNotConsumeLandPlay() {
        setup(playerA, 0, 3); funding(playerA, "Forest", 1); addCard(Zone.HAND, playerA, "Exploration");
        castSpell(1, M, playerA, "Exploration"); resolve(1, M, playerA);
        plays(1, M, playerA, 2); playable(1, M, playerA, false);
        finish(1); lands(playerA, 3, 1); assertPermanentCount(playerA, "Exploration", 1);
        assertTappedCount("Forest", true, 1); assertHandCount(playerA, "Exploration", 0);
    }
    @Test public void CastingExplorationAfterFirstLandEnablesSecond() {
        setup(playerA, 0, 3); addCard(Zone.HAND, playerA, "Exploration");
        plays(1, M, playerA, 1); playable(1, M, playerA, false);
        castSpell(1, M, playerA, "Exploration"); resolve(1, M, playerA);
        plays(1, M, playerA, 1); playable(1, M, playerA, false);
        finish(1); lands(playerA, 2, 1); assertPermanentCount(playerA, "Exploration", 1); assertTappedCount("Forest", true, 1);
    }
    @Test public void TwoExplorationsAllowExactlyThreeLands() {
        setup(playerA, 2, 4); plays(1, M, playerA, 3); playable(1, M, playerA, false);
        finish(1); lands(playerA, 3, 1); assertPermanentCount(playerA, "Exploration", 2);
    }
    @Test public void ThreeExplorationsAllowExactlyFourLands() {
        setup(playerA, 3, 5); plays(1, M, playerA, 4); playable(1, M, playerA, false);
        finish(1); lands(playerA, 4, 1); assertPermanentCount(playerA, "Exploration", 3);
    }
    @Test public void PrecombatAndPostcombatShareOneAllowance() {
        setup(playerA, 1, 3); plays(1, M, playerA, 1); plays(1, P, playerA, 1); playable(1, P, playerA, false);
        finish(1); lands(playerA, 2, 1); assertPermanentCount(playerA, "Exploration", 1);
    }
    @Test public void RetainedExplorationAllowsTwoAgainNextOwnTurn() {
        setup(playerA, 1, 5); plays(1, M, playerA, 2); playable(1, M, playerA, false);
        checkPermanentCount("first own turn two lands", 1, M, playerA, "Forest", 2);
        plays(3, M, playerA, 2); playable(3, M, playerA, false);
        finish(3); lands(playerA, 4, 1); assertPermanentCount(playerA, "Exploration", 1);
    }
    @Test public void ExplorationDoesNotGrantOpponentsExtraLands() {
        setup(playerA, 1, 0); addCard(Zone.HAND, playerB, "Forest", 2);
        plays(2, M, playerB, 1); playable(2, M, playerB, false);
        finish(2); lands(playerB, 1, 1); assertPermanentCount(playerA, "Exploration", 1); assertPermanentCount(playerB, "Exploration", 0);
    }
    @Test public void OpponentControlledExplorationGrantsTwoOnTheirTurn() {
        setup(playerB, 1, 3); addCard(Zone.HAND, playerA, "Forest", 2);
        plays(1, M, playerA, 1); playable(1, M, playerA, false);
        plays(2, M, playerB, 2); playable(2, M, playerB, false);
        finish(2); lands(playerA, 1, 1); lands(playerB, 2, 1); assertPermanentCount(playerB, "Exploration", 1);
    }
    @Test public void ExtraAllowanceDoesNotPermitOpponentTurnLandPlay() {
        setup(playerA, 1, 2); playable(1, M, playerA, true); playable(2, M, playerA, false);
        finish(2); lands(playerA, 0, 2); assertPermanentCount(playerA, "Exploration", 1);
    }
    @Test public void ExtraAllowanceDoesNotPermitCombatOrUpkeepLandPlay() {
        setup(playerA, 1, 2); playable(1, PhaseStep.UPKEEP, playerA, false);
        playable(1, M, playerA, true); playable(1, PhaseStep.BEGIN_COMBAT, playerA, false);
        playable(1, P, playerA, true); finish(1); lands(playerA, 0, 2);
    }
    @Test public void LandPlayWaitsForSpellStackToEmpty() {
        setup(playerA, 1, 1); funding(playerA, "Mountain", 1); addCard(Zone.HAND, playerA, "Lightning Bolt");
        playable(1, M, playerA, true);
        castSpell(1, M, playerA, "Lightning Bolt", "targetPlayer=PlayerB", false);
        runCode("real instant pending", 1, M, playerA, (info, player, game) -> {
            assertFalse(game.getStack().isEmpty()); assertEquals(20, game.getPlayer(playerB.getId()).getLife());
        });
        playable(1, M, playerA, false); resolve(1, M, playerA); plays(1, M, playerA, 1);
        finish(1); lands(playerA, 1, 0); assertLife(playerB, 17); assertGraveyardCount(playerA, "Lightning Bolt", 1);
    }
    @Test public void LandPlayWaitsForActivatedAbilityStackToEmpty() {
        setup(playerA, 1, 1); addCard(Zone.BATTLEFIELD, playerA, "Prodigal Sorcerer"); addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        playable(1, M, playerA, true); activateAbility(1, M, playerA, "{T}: ", playerB);
        runCode("real nonmana ability pending", 1, M, playerA, (info, player, game) -> {
            assertFalse(game.getStack().isEmpty()); assertEquals(20, game.getPlayer(playerB.getId()).getLife());
            assertTrue(getPermanent("Prodigal Sorcerer", playerA).isTapped());
        });
        playable(1, M, playerA, false); resolve(1, M, playerA); plays(1, M, playerA, 1);
        finish(1); lands(playerA, 1, 0); assertLife(playerB, 19); assertTappedCount("Prodigal Sorcerer", true, 1);
    }
    @Test public void ExplorationIsEnchantmentNotLandOrManaAbility() {
        setup(playerA, 1, 1);
        runCode("printed static permission", 1, M, playerA, (info, player, game) -> {
            Permanent e = getPermanent("Exploration", playerA);
            assertTrue(e.getCardType(game).contains(CardType.ENCHANTMENT));
            assertFalse(e.getCardType(game).contains(CardType.LAND));
            assertTrue(e.getSubtype(game).isEmpty()); assertEquals(1, e.getManaValue());
            assertEquals("{G}", e.getManaCost().getText());
            boolean permission = false;
            for (Ability a : e.getAbilities(game)) {
                assertFalse(a.getZone() == Zone.BATTLEFIELD && a instanceof ActivatedAbility);
                if (a instanceof StaticAbility && a.getRule().contains("additional land")) permission = true;
            }
            assertTrue(permission); assertTrue(game.getStack().isEmpty()); assertFalse(e.isTapped());
        });
        playable(1, M, playerA, true); finish(1); lands(playerA, 0, 1);
        assertPermanentCount(playerA, "Exploration", 1); assertTappedCount("Exploration", false, 1);
        for (ManaType color : ManaType.values()) assertManaPool(playerA, color, 0);
    }
    @Test public void ExtraAllowanceDoesNotPermitLandFromOtherZones() {
        setup(playerA, 1, 1); addCard(Zone.GRAVEYARD, playerA, "Forest"); addCard(Zone.LIBRARY, playerA, "Forest");
        plays(1, M, playerA, 1); playable(1, M, playerA, false);
        finish(1); lands(playerA, 1, 0); assertGraveyardCount(playerA, "Forest", 1); assertLibraryCount(playerA, "Forest", 1);
    }
    private void removal(String spell, int used) {
        setup(playerA, 1, used + 1);
        funding(playerA, spell.equals("Boomerang") ? "Island" : "Forest", 2);
        addCard(Zone.HAND, playerA, spell); plays(1, M, playerA, used);
        if (used == 1) playable(1, M, playerA, true);
        castSpell(1, M, playerA, spell, "Exploration"); resolve(1, M, playerA); playable(1, M, playerA, false);
    }
    @Test public void BounceAfterOneLandRemovesRemainingExtraPlay() {
        removal("Boomerang", 1); finish(1); lands(playerA, 1, 1); assertHandCount(playerA, "Exploration", 1);
        assertPermanentCount(playerA, "Exploration", 0); assertGraveyardCount(playerA, "Boomerang", 1);
    }
    @Test public void BounceAfterTwoLandsDoesNotRefundEitherPlay() {
        removal("Boomerang", 2); finish(1); lands(playerA, 2, 1); assertHandCount(playerA, "Exploration", 1);
        assertPermanentCount(playerA, "Exploration", 0); assertGraveyardCount(playerA, "Boomerang", 1);
    }
    @Test public void DestroyAfterOneLandRemovesRemainingExtraPlay() {
        removal("Naturalize", 1); finish(1); lands(playerA, 3, 1); assertGraveyardCount(playerA, "Exploration", 1);
        assertPermanentCount(playerA, "Exploration", 0); assertGraveyardCount(playerA, "Naturalize", 1);
    }
    @Test public void DestroyAfterTwoLandsDoesNotRefundPlays() {
        removal("Naturalize", 2); finish(1); lands(playerA, 4, 1); assertGraveyardCount(playerA, "Exploration", 1);
        assertPermanentCount(playerA, "Exploration", 0); assertGraveyardCount(playerA, "Naturalize", 1);
    }
    @Test public void FlickerAfterTwoLandsDoesNotGrantThird() {
        setup(playerA, 1, 3); funding(playerA, "Plains", 2); addCard(Zone.HAND, playerA, "Flicker");
        final int[] identity = new int[1]; plays(1, M, playerA, 2);
        runCode("old incarnation", 1, M, playerA, (info, player, game) -> identity[0] = getPermanent("Exploration", playerA).getZoneChangeCounter(game));
        castSpell(1, M, playerA, "Flicker", "Exploration"); resolve(1, M, playerA);
        runCode("new incarnation", 1, M, playerA, (info, player, game) -> assertTrue(getPermanent("Exploration", playerA).getZoneChangeCounter(game) > identity[0]));
        playable(1, M, playerA, false); finish(1); lands(playerA, 2, 1); assertPermanentCount(playerA, "Exploration", 1);
        assertGraveyardCount(playerA, "Flicker", 1); assertExileCount(playerA, "Exploration", 0);
    }
    @Test public void RecastingBouncedExplorationRestoresOnlyUnusedAllowance() {
        setup(playerA, 1, 3); funding(playerA, "Island", 2); funding(playerA, "Forest", 1); addCard(Zone.HAND, playerA, "Boomerang");
        plays(1, M, playerA, 1); playable(1, M, playerA, true);
        castSpell(1, M, playerA, "Boomerang", "Exploration"); resolve(1, M, playerA);
        checkPermanentCount("source absent", 1, M, playerA, "Exploration", 0); playable(1, M, playerA, false);
        castSpell(1, M, playerA, "Exploration"); resolve(1, M, playerA); plays(1, M, playerA, 1); playable(1, M, playerA, false);
        finish(1); lands(playerA, 3, 1); assertPermanentCount(playerA, "Exploration", 1); assertHandCount(playerA, "Exploration", 0); assertGraveyardCount(playerA, "Boomerang", 1);
    }
    private void humble(int used) {
        setup(playerA, 1, used + 1); funding(playerA, "Plains", 2); addCard(Zone.BATTLEFIELD, playerA, "Opalescence"); addCard(Zone.HAND, playerA, "Humble");
        checkPT("animated before Humble", 1, M, playerA, "Exploration", 1, 1);
        plays(1, M, playerA, used); if (used == 1) playable(1, M, playerA, true);
        castSpell(1, M, playerA, "Humble", "Exploration"); resolve(1, M, playerA);
        checkPT("resolved Humble", 1, M, playerA, "Exploration", 0, 1);
        runCode("animated source lost permission", 1, M, playerA, (info, player, game) -> {
            Permanent e = getPermanent("Exploration", playerA); assertTrue(e.getCardType(game).contains(CardType.CREATURE));
            for (Ability a : e.getAbilities(game)) assertFalse(a instanceof StaticAbility && a.getRule().contains("additional land"));
        });
        playable(1, M, playerA, false);
    }
    @Test public void HumbleOnAnimatedExplorationRemovesExtraAllowance() {
        humble(1); finish(1); lands(playerA, 1, 1); assertPermanentCount(playerA, "Exploration", 1); assertGraveyardCount(playerA, "Humble", 1);
    }
    @Test public void AbilityLossAfterTwoLandsDoesNotRefundUsage() {
        humble(2); finish(1); lands(playerA, 2, 1); assertPermanentCount(playerA, "Exploration", 1); assertGraveyardCount(playerA, "Humble", 1);
    }
    @Test public void ConfiscateTransfersAllowanceToControllerNotOwner() {
        setup(playerA, 1, 2); addCard(Zone.HAND, playerB, "Forest", 3); funding(playerB, "Island", 6); addCard(Zone.HAND, playerB, "Confiscate");
        // Confiscate is an Aura spell: give B a real static flash permission to cast it on A's turn.
        addCard(Zone.BATTLEFIELD, playerB, "Leyline of Anticipation");
        inspectController(1, M, playerA, playerA); plays(1, M, playerA, 1); playable(1, M, playerA, true);
        castSpell(1, M, playerB, "Confiscate", "Exploration"); resolve(1, M, playerB);
        inspectController(1, PhaseStep.BEGIN_COMBAT, playerA, playerB); playable(1, P, playerA, false);
        plays(2, M, playerB, 2); playable(2, M, playerB, false);
        finish(2); lands(playerA, 1, 1); lands(playerB, 2, 1); assertPermanentCount(playerB, "Exploration", 1); assertPermanentCount(playerB, "Confiscate", 1);
        assertPermanentCount(playerA, "Exploration", 0);
    }
    @Test public void DestroyingConfiscateDoesNotResetOriginalControllersUsage() {
        setup(playerA, 1, 3); funding(playerA, "Forest", 2); funding(playerB, "Island", 6);
        addCard(Zone.HAND, playerB, "Confiscate"); addCard(Zone.HAND, playerA, "Naturalize");
        addCard(Zone.BATTLEFIELD, playerB, "Leyline of Anticipation");
        inspectController(1, M, playerA, playerA); plays(1, M, playerA, 2);
        castSpell(1, M, playerB, "Confiscate", "Exploration"); resolve(1, M, playerB);
        inspectController(1, PhaseStep.BEGIN_COMBAT, playerA, playerB);
        castSpell(1, P, playerA, "Naturalize", "Confiscate"); resolve(1, P, playerA);
        inspectController(1, P, playerA, playerA); playable(1, P, playerA, false);
        finish(1); lands(playerA, 4, 1); assertPermanentCount(playerA, "Exploration", 1); assertGraveyardCount(playerB, "Confiscate", 1); assertGraveyardCount(playerA, "Naturalize", 1);
        assertPermanentCount(playerB, "Exploration", 0); assertPermanentCount(playerB, "Confiscate", 0);
    }
    @Test public void SearchedLandDoesNotConsumeEitherAllowedPlay() {
        setup(playerA, 1, 3); funding(playerA, "Forest", 2); addCard(Zone.HAND, playerA, "Nature's Lore");
        addCard(Zone.LIBRARY, playerA, "Forest"); addCard(Zone.LIBRARY, playerA, "Island", 4); addCard(Zone.LIBRARY, playerA, "Mountain", 4);
        addTarget(playerA, "Forest"); castSpell(1, M, playerA, "Nature's Lore"); resolve(1, M, playerA);
        checkPermanentCount("search put Forest onto battlefield", 1, M, playerA, "Forest", 3);
        plays(1, M, playerA, 2); playable(1, M, playerA, false);
        finish(1); lands(playerA, 5, 1); assertLibraryCount(playerA, "Forest", 0); assertGraveyardCount(playerA, "Nature's Lore", 1);
    }
    @Test public void CounteredExplorationNeverGrantsAdditionalPlay() {
        setup(playerA, 0, 2); addCard(Zone.HAND, playerA, "Exploration"); funding(playerB, "Island", 2); addCard(Zone.HAND, playerB, "Counterspell");
        plays(1, M, playerA, 1); playable(1, M, playerA, false);
        castSpell(1, M, playerA, "Exploration", false);
        castSpell(1, M, playerB, "Counterspell", "Exploration"); resolve(1, M, playerB);
        playable(1, P, playerA, false); finish(1); lands(playerA, 1, 1);
        assertGraveyardCount(playerA, "Exploration", 1); assertPermanentCount(playerA, "Exploration", 0); assertGraveyardCount(playerB, "Counterspell", 1); assertTappedCount("Forest", true, 1);
    }
}
