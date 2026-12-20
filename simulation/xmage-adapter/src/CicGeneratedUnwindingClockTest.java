package org.mage.test.cards.cic;

import java.util.UUID;

import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.StaticAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.ShroudAbility;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedUnwindingClockTest extends CardTestPlayerBase {

    private static final String CLOCK = "Unwinding Clock";
    private static final String RING = "Sol Ring";
    private static final String RING_MANA = "{T}: Add {C}{C}";
    private static final String CLOCK_RULE = "Untap all artifacts you control during each other player's untap step";

    private static Permanent findPermanent(Game game, String name, UUID controllerId) {
        for (Permanent permanent : game.getBattlefield().getAllPermanents()) {
            if (permanent.getName().equals(name)
                    && (controllerId == null || permanent.getControllerId().equals(controllerId))) {
                return permanent;
            }
        }
        return null;
    }

    private static int countPermanents(Game game, String name) {
        int count = 0;
        for (Permanent permanent : game.getBattlefield().getAllPermanents()) {
            if (permanent.getName().equals(name)) {
                count++;
            }
        }
        return count;
    }

    private static int countClockRules(Permanent permanent, Game game) {
        int count = 0;
        for (Ability ability : permanent.getAbilities(game)) {
            if (ability.getZone() == Zone.BATTLEFIELD && ability.getRule() != null
                    && ability.getRule().contains("Untap all artifacts you control")) {
                count++;
            }
        }
        return count;
    }

    private static void assertOnlyStaticPermission(Permanent clock, Game game) {
        int staticCount = 0;
        for (Ability ability : clock.getAbilities(game)) {
            if (ability.getZone() != Zone.BATTLEFIELD) {
                continue;
            }
            Assert.assertFalse("no battlefield activated ability", ability instanceof ActivatedAbility);
            Assert.assertFalse("no triggered ability", ability instanceof TriggeredAbility);
            Assert.assertTrue("ability is static", ability instanceof StaticAbility);
            Assert.assertTrue("static ability has no targets", ability.getTargets().isEmpty());
            Assert.assertTrue(ability.getRule().contains(CLOCK_RULE));
            staticCount++;
        }
        Assert.assertEquals("exactly one battlefield static permission", 1, staticCount);
    }

    @Test
    public void ArtifactUntapsDuringActualOpponentUntap() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring tapped before transition", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);
        runCode("actual opponent turn", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertEquals(2, game.getTurnNum());
            Permanent ring = findPermanent(game, RING, playerA.getId());
            Assert.assertNotNull(ring);
            Assert.assertFalse(ring.isTapped());
        });
        checkPermanentTapped("ring untapped on B step", 2, PhaseStep.UPKEEP, playerA, RING, false, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertTappedCount(RING, false, 1);
    }

    @Test
    public void NonartifactLandAndCreatureStayTapped() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", "Grizzly Bears");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");

        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);
        checkPermanentTapped("forest tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Forest", true, 1);
        checkPermanentTapped("bears tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears", true, 1);

        checkPermanentTapped("ring untapped", 2, PhaseStep.UPKEEP, playerA, RING, false, 1);
        checkPermanentTapped("forest still tapped", 2, PhaseStep.UPKEEP, playerA, "Forest", true, 1);
        checkPermanentTapped("bears still tapped", 2, PhaseStep.UPKEEP, playerA, "Grizzly Bears", true, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertTappedCount(RING, false, 1);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Grizzly Bears", true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void OwnNormalUntapStillWorksWithAndWithoutClock() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, RING);

        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, RING_MANA);
        activateAbility(2, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_MANA);
        activateAbility(2, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkPermanentTapped("A ring tapped", 2, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPermanentTapped("A forest tapped", 2, PhaseStep.END_TURN, playerA, "Forest", true, 1);
        checkPermanentTapped("B ring tapped", 2, PhaseStep.END_TURN, playerA, playerB, RING, true, 1);

        runCode("A own turn", 3, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerA.getId()));
            Assert.assertEquals(3, game.getTurnNum());
        });
        checkPermanentTapped("A ring normal untap", 3, PhaseStep.UPKEEP, playerA, RING, false, 1);
        checkPermanentTapped("A forest normal untap", 3, PhaseStep.UPKEEP, playerA, "Forest", false, 1);
        checkPermanentTapped("B ring stays tapped on A turn", 3, PhaseStep.UPKEEP, playerA, playerB, RING, true, 1);

        runCode("B own turn", 4, PhaseStep.UPKEEP, playerB, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertEquals(4, game.getTurnNum());
        });
        checkPermanentTapped("B ring normal untap without clock", 4, PhaseStep.UPKEEP, playerB, RING, false, 1);

        setStrictChooseMode(true);
        setStopAt(4, PhaseStep.PRECOMBAT_MAIN);
        execute();

        Assert.assertFalse(getPermanent(RING, playerA).isTapped());
        Assert.assertFalse(getPermanent(RING, playerB).isTapped());
        Assert.assertFalse(getPermanent("Forest", playerA).isTapped());
    }

    @Test
    public void OtherStepUntapDoesNotProduceOrRetainMana() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        runCode("pool after activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Assert.assertEquals(2, p.getManaPool().getMana().count());
        });
        runCode("pool emptied", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, p, game) -> {
            Assert.assertEquals(0, p.getManaPool().getMana().count());
            Permanent ring = findPermanent(game, RING, playerA.getId());
            Assert.assertTrue(ring.isTapped());
        });
        runCode("untap without mana", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent ring = findPermanent(game, RING, playerA.getId());
            Assert.assertFalse(ring.isTapped());
            Assert.assertEquals(0, p.getManaPool().getMana().count());
            Assert.assertTrue(game.getStack().isEmpty());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void TappedClockStillUntapsArtifacts() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", CLOCK);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);

        checkPermanentTapped("clock tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CLOCK, true, 1);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        runCode("static permission from tapped source", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertFalse(clock.isTapped());
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
            assertOnlyStaticPermission(clock, game);
            Assert.assertTrue(game.getStack().isEmpty());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertTappedCount(CLOCK, false, 1);
        assertTappedCount(RING, false, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void NewlyCastAnimatedClockWorksWhileSummoningSick() {
        addCard(Zone.BATTLEFIELD, playerA, "March of the Machines");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, CLOCK);
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("animated clock", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CLOCK, 4, 4);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Twiddle", CLOCK);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPermanentTapped("clock tapped", 1, PhaseStep.END_TURN, playerA, CLOCK, true, 1);

        runCode("sick clock untaps itself", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertNotNull(clock);
            Assert.assertTrue(clock.isCreature(game));
            Assert.assertTrue(clock.isArtifact(game));
            Assert.assertFalse(clock.isTapped());
            Assert.assertTrue(clock.hasSummoningSickness());
            Assert.assertFalse(clock.wasControlledFromStartOfControllerTurn());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 1);
        assertPowerToughness(playerA, CLOCK, 4, 4);
        assertTappedCount(CLOCK, false, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void TwoClocksDoNotCreateTriggersOrExtraUntaps() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK, 2);
        addCard(Zone.BATTLEFIELD, playerA, RING);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        runCode("one untap, no stack objects", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertTrue(game.getStack().isEmpty());
            Assert.assertEquals(2, countPermanents(game, CLOCK));
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
            for (Permanent permanent : game.getBattlefield().getAllPermanents()) {
                if (permanent.getName().equals(CLOCK)) {
                    assertOnlyStaticPermission(permanent, game);
                }
            }
        });
        checkPermanentTapped("ring still untapped", 2, PhaseStep.DRAW, playerA, RING, false, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 2);
        assertTappedCount(RING, false, 1);
        assertTappedCount(CLOCK, false, 2);
    }

    @Test
    public void OpponentClockDoesNotUntapYourArtifactsOnItsTurn() {
        addCard(Zone.BATTLEFIELD, playerB, CLOCK);
        addCard(Zone.BATTLEFIELD, playerB, RING);
        addCard(Zone.BATTLEFIELD, playerA, RING);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerB, RING_MANA);
        checkPermanentTapped("A ring tapped", 1, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPermanentTapped("B ring tapped", 1, PhaseStep.END_TURN, playerA, playerB, RING, true, 1);

        runCode("B untap", 2, PhaseStep.UPKEEP, playerB, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, null);
            Assert.assertEquals(playerB.getId(), clock.getControllerId());
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
            Assert.assertFalse(findPermanent(game, RING, playerB.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        Assert.assertTrue(getPermanent(RING, playerA).isTapped());
        Assert.assertFalse(getPermanent(RING, playerB).isTapped());
    }

    @Test
    public void ConfiscateTransfersPermissionWithoutChangingOwner() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerB, RING);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 6);
        addCard(Zone.HAND, playerB, "Confiscate");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("A ring untapped by A clock", 2, PhaseStep.UPKEEP, playerA, RING, false, 1);

        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, RING_MANA);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Confiscate", CLOCK);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        activateAbility(2, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_MANA);

        runCode("owner A controller B", 2, PhaseStep.END_TURN, playerA, (info, p, game) -> {
            Permanent clock = findPermanent(game, CLOCK, null);
            Assert.assertNotNull(clock);
            Assert.assertEquals(playerA.getId(), clock.getOwnerId());
            Assert.assertEquals(playerB.getId(), clock.getControllerId());
        });
        checkPermanentTapped("A ring tapped", 2, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPermanentTapped("B ring tapped", 2, PhaseStep.END_TURN, playerA, playerB, RING, true, 1);

        checkPermanentTapped("A ring normal untap", 3, PhaseStep.UPKEEP, playerA, RING, false, 1);
        checkPermanentTapped("B ring untapped on A step", 3, PhaseStep.UPKEEP, playerA, playerB, RING, false, 1);

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        activateAbility(3, PhaseStep.POSTCOMBAT_MAIN, playerB, RING_MANA);
        checkPermanentTapped("A ring retapped", 3, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPermanentTapped("B ring retapped", 3, PhaseStep.END_TURN, playerA, playerB, RING, true, 1);

        runCode("B turn 4 untap", 4, PhaseStep.UPKEEP, playerB, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
            Assert.assertFalse(findPermanent(game, RING, playerB.getId()).isTapped());
            Permanent clock = findPermanent(game, CLOCK, null);
            Assert.assertEquals(playerA.getId(), clock.getOwnerId());
            Assert.assertEquals(playerB.getId(), clock.getControllerId());
        });

        setStrictChooseMode(true);
        setStopAt(4, PhaseStep.PRECOMBAT_MAIN);
        execute();

        Assert.assertTrue(getPermanent(RING, playerA).isTapped());
        Assert.assertFalse(getPermanent(RING, playerB).isTapped());
        assertPermanentCount(playerB, CLOCK, 1);
        assertPermanentCount(playerB, "Confiscate", 1);
    }

    @Test
    public void DarksteelMutationRemovesAnimatedClockPermission() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "March of the Machines");
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.HAND, playerA, "Darksteel Mutation");

        checkPT("clock animated", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CLOCK, 4, 4);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", RING);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Darksteel Mutation", CLOCK);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        checkPermanentTapped("ring tapped", 1, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPT("mutated clock", 1, PhaseStep.END_TURN, playerA, CLOCK, 0, 1);

        runCode("lost permission", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertNotNull(clock);
            Assert.assertTrue(clock.isArtifact(game));
            Assert.assertTrue(clock.isCreature(game));
            Assert.assertEquals(0, countClockRules(clock, game));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 1);
        assertPermanentCount(playerA, "Darksteel Mutation", 1);
        assertPowerToughness(playerA, CLOCK, 0, 1);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void BouncedClockGrantsNoOtherStepUntap() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Boomerang");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boomerang", CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentCount("clock gone", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CLOCK, 0);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        runCode("bounced source", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertEquals(0, countPermanents(game, CLOCK));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, CLOCK, 1);
        assertPermanentCount(playerA, CLOCK, 0);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void DestroyedClockGrantsNoOtherStepUntap() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Naturalize");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Naturalize", CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("clock destroyed", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CLOCK, 1);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        checkPermanentTapped("ring stays tapped", 2, PhaseStep.UPKEEP, playerA, RING, true, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, CLOCK, 1);
        assertPermanentCount(playerA, CLOCK, 0);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void ExiledClockGrantsNoOtherStepUntap() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Oblivion Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Oblivion Ring");
        addTarget(playerA, CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("clock exiled", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CLOCK, 0);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        checkPermanentTapped("ring stays tapped", 2, PhaseStep.UPKEEP, playerA, RING, true, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, CLOCK, 1);
        assertPermanentCount(playerA, "Oblivion Ring", 1);
        assertPermanentCount(playerA, CLOCK, 0);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void FlickerCreatesFreshClockAndRestoresOnePermission() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Flicker");

        final int[] before = new int[]{-1};
        runCode("capture zcc", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertNotNull(clock);
            before[0] = clock.getZoneChangeCounter(game);
        });
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Flicker", CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("fresh clock", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, p, game) -> {
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertNotNull(clock);
            Assert.assertTrue(before[0] >= 0);
            Assert.assertTrue(clock.getZoneChangeCounter(game) > before[0]);
            Assert.assertEquals(1, countPermanents(game, CLOCK));
            Assert.assertEquals(1, countClockRules(clock, game));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        checkPermanentTapped("ring untapped", 2, PhaseStep.UPKEEP, playerA, RING, false, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 1);
        assertGraveyardCount(playerA, "Flicker", 1);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void ClockInHandHasNoStaticUntapPermission() {
        addCard(Zone.HAND, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);
        checkPermanentTapped("ring stays tapped", 2, PhaseStep.UPKEEP, playerA, RING, true, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, CLOCK, 1);
        assertPermanentCount(playerA, CLOCK, 0);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void CounteredClockNeverGrantsUntapPermission() {
        addCard(Zone.HAND, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, CLOCK);
        runCode("clock held on stack", 1, PhaseStep.PRECOMBAT_MAIN, playerB, (info, p, game) -> {
            Assert.assertEquals(1, game.getStack().size());
            Assert.assertEquals(CLOCK, game.getStack().getFirst().getName());
        });
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", CLOCK, CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("clock countered", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, CLOCK, 1);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        checkPermanentTapped("ring stays tapped", 2, PhaseStep.UPKEEP, playerA, RING, true, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, CLOCK, 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertPermanentCount(playerA, CLOCK, 0);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void ClockResolvingAfterUntapWaitsUntilLaterActualStep() {
        addCard(Zone.BATTLEFIELD, playerA, "Vedalken Orrery");
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, CLOCK);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        castSpell(2, PhaseStep.UPKEEP, playerA, CLOCK);
        waitStackResolved(2, PhaseStep.UPKEEP, playerA);
        runCode("no retroactive untap", 2, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertNotNull(findPermanent(game, CLOCK, playerA.getId()));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring retapped", 3, PhaseStep.END_TURN, playerA, RING, true, 1);

        runCode("later B untap", 4, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(4, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 1);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void ArtifactCreatureUntapsWithoutClearingSummoningSickness() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Ornithopter");
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Twiddle", "Ornithopter");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPermanentTapped("ornithopter tapped", 1, PhaseStep.END_TURN, playerA, "Ornithopter", true, 1);

        runCode("untapped but still sick", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent bird = findPermanent(game, "Ornithopter", playerA.getId());
            Assert.assertNotNull(bird);
            Assert.assertTrue(bird.isArtifact(game));
            Assert.assertTrue(bird.isCreature(game));
            Assert.assertFalse(bird.isTapped());
            Assert.assertTrue(bird.hasSummoningSickness());
            Assert.assertFalse(bird.wasControlledFromStartOfControllerTurn());
            Assert.assertFalse(bird.getAbilities(game).containsClass(HasteAbility.class));
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 1);
        assertTappedCount("Ornithopter", false, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void RealArtifactTokenUntapsOnOpponentStep() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Thraben Inspector");
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thraben Inspector");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Twiddle", "Clue Token");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        checkPermanentCount("one clue", 1, PhaseStep.END_TURN, playerA, "Clue Token", 1);
        checkPermanentTapped("clue tapped", 1, PhaseStep.END_TURN, playerA, "Clue Token", true, 1);

        runCode("token untapped", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertEquals(1, countPermanents(game, "Clue Token"));
            Permanent clue = findPermanent(game, "Clue Token", playerA.getId());
            Assert.assertNotNull(clue);
            Assert.assertTrue(clue.isToken());
            Assert.assertTrue(clue.isArtifact(game));
            Assert.assertFalse(clue.isTapped());
        });
        checkPermanentCount("still one clue", 2, PhaseStep.UPKEEP, playerA, "Clue Token", 1);
        checkPermanentTapped("clue untapped", 2, PhaseStep.UPKEEP, playerA, "Clue Token", false, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Clue Token", 1);
        assertTappedCount("Clue Token", false, 1);
        assertPermanentCount(playerA, "Thraben Inspector", 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void LatticeMakesYourLandsEligibleWithoutUntappingOpponentLands() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Mycosynth Lattice");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        runCode("land is artifact", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Permanent forest = findPermanent(game, "Forest", playerA.getId());
            Assert.assertTrue(forest.isLand(game));
            Assert.assertTrue(forest.isArtifact(game));
            Assert.assertTrue(findPermanent(game, "Mountain", playerB.getId()).isArtifact(game));
        });
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkPermanentTapped("A forest tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Forest", true, 1);
        checkPermanentTapped("A forest untapped on B step", 2, PhaseStep.UPKEEP, playerA, "Forest", false, 1);

        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}");
        checkPermanentTapped("B mountain tapped", 2, PhaseStep.END_TURN, playerA, playerB, "Mountain", true, 1);

        runCode("A step", 3, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerA.getId()));
            Assert.assertTrue(findPermanent(game, "Mountain", playerB.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        Assert.assertTrue(getPermanent("Mountain", playerB).isTapped());
    }

    @Test
    public void SongOfTheDryadsRemovesArtifactEligibility() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Song of the Dryads");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Song of the Dryads", RING);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("forests tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Forest", true, 3);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}");
        runCode("ring became forest", 1, PhaseStep.END_TURN, playerA, (info, p, game) -> {
            Permanent ring = findPermanent(game, RING, playerA.getId());
            Assert.assertNotNull(ring);
            Assert.assertTrue(ring.isLand(game));
            Assert.assertFalse(ring.isArtifact(game));
            Assert.assertTrue(ring.isTapped());
        });

        runCode("ring stays tapped", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent ring = findPermanent(game, RING, playerA.getId());
            Assert.assertTrue(ring.isLand(game));
            Assert.assertFalse(ring.isArtifact(game));
            Assert.assertTrue(ring.isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Song of the Dryads", 1);
        assertTappedCount(RING, true, 1);
    }

    @Test
    public void ManaVaultOwnStepRestrictionAllowsClockOnOtherStep() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        // turn 1 upkeep payment offer: decline
        setChoice(playerA, false);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}{C}");
        checkPermanentTapped("vault tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Mana Vault", true, 1);

        checkPermanentTapped("vault untapped by clock", 2, PhaseStep.UPKEEP, playerA, "Mana Vault", false, 1);
        activateAbility(2, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {C}{C}{C}");
        checkPermanentTapped("vault retapped", 2, PhaseStep.END_TURN, playerA, "Mana Vault", true, 1);

        // turn 3 upkeep payment offer: decline
        setChoice(playerA, false);
        runCode("own step restriction", 3, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerA.getId()));
            Assert.assertTrue(findPermanent(game, "Mana Vault", playerA.getId()).isTapped());
        });
        checkLife("vault draw damage", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        runCode("other step untap", 4, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertFalse(findPermanent(game, "Mana Vault", playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(4, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertTappedCount("Mana Vault", false, 1);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void SkippedOpponentUntapDoesNotApplyClock() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Stasis");
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        // pay Stasis upkeep {U}
        setChoice(playerA, true);
        checkPermanentCount("stasis kept", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stasis", 1);
        checkPermanentTapped("A island paid upkeep", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", true, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerB, "{T}: Add {U}");
        checkPermanentTapped("ring tapped", 1, PhaseStep.END_TURN, playerA, RING, true, 1);
        checkPermanentTapped("B island tapped", 1, PhaseStep.END_TURN, playerA, playerB, "Island", true, 1);

        runCode("B untap skipped", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertTrue(findPermanent(game, "Island", playerB.getId()).isTapped());
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });
        runCode("no upkeep substitute", 2, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
            Assert.assertTrue(findPermanent(game, "Island", playerB.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Stasis", 1);
        assertTappedCount(RING, true, 1);
        Assert.assertTrue(getPermanent("Island", playerB).isTapped());
    }

    @Test
    public void PithingNeedleCannotDisableStaticUntapPermission() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.HAND, playerA, "Pithing Needle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, CLOCK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("needle in play", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Pithing Needle", 1);
        checkPermanentTapped("ring tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);

        runCode("static still works", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            assertOnlyStaticPermission(clock, game);
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void ShroudedArtifactCreatureStillUntaps() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Gingerbrute");
        addCard(Zone.BATTLEFIELD, playerA, "Lightning Greaves");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", "Gingerbrute");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Equip {0}", "Gingerbrute");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        runCode("shrouded and tapped", 1, PhaseStep.END_TURN, playerA, (info, p, game) -> {
            Permanent brute = findPermanent(game, "Gingerbrute", playerA.getId());
            Assert.assertTrue(brute.isTapped());
            Assert.assertTrue(brute.isArtifact(game));
            Assert.assertTrue(brute.isCreature(game));
            Assert.assertTrue(brute.getAbilities(game).containsClass(ShroudAbility.class));
        });

        runCode("untapped despite shroud", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent brute = findPermanent(game, "Gingerbrute", playerA.getId());
            Assert.assertFalse(brute.isTapped());
            Assert.assertTrue(brute.getAbilities(game).containsClass(ShroudAbility.class));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            assertOnlyStaticPermission(clock, game);
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertTappedCount("Gingerbrute", false, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void EachExtraOpponentTurnHasAnotherUntap() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 5);
        addCard(Zone.HAND, playerB, "Time Warp");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring tapped turn 1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, RING, true, 1);
        checkPermanentTapped("ring untapped first B step", 2, PhaseStep.UPKEEP, playerA, RING, false, 1);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Time Warp", playerB);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        activateAbility(2, PhaseStep.POSTCOMBAT_MAIN, playerA, RING_MANA);
        checkPermanentTapped("ring retapped", 2, PhaseStep.END_TURN, playerA, RING, true, 1);

        runCode("extra B turn untap", 3, PhaseStep.UPKEEP, playerB, (info, p, game) -> {
            Assert.assertEquals(3, game.getTurnNum());
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Time Warp", 1);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void OneStunCounterReplacesClockUntapWithoutUntapping() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "Gingerbrute");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 3);
        addCard(Zone.HAND, playerB, "Succumb to the Cold");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Succumb to the Cold", "Gingerbrute");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        runCode("stunned", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, (info, p, game) -> {
            Permanent brute = findPermanent(game, "Gingerbrute", playerA.getId());
            Assert.assertTrue(brute.isTapped());
            Assert.assertEquals(1, brute.getCounters(game).getCount(CounterType.STUN));
        });

        runCode("stun consumed", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent brute = findPermanent(game, "Gingerbrute", playerA.getId());
            Assert.assertTrue(brute.isTapped());
            Assert.assertEquals(0, brute.getCounters(game).getCount(CounterType.STUN));
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Succumb to the Cold", 1);
        assertCounterCount(playerA, "Gingerbrute", CounterType.STUN, 0);
        assertTappedCount("Gingerbrute", true, 1);
    }

    @Test
    public void StunnedAnimatedClockStillUntapsOtherArtifacts() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);
        addCard(Zone.BATTLEFIELD, playerA, "March of the Machines");
        addCard(Zone.BATTLEFIELD, playerA, RING);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 3);
        addCard(Zone.HAND, playerB, "Succumb to the Cold");

        checkPT("clock animated", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CLOCK, 4, 4);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", RING);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerB, "Succumb to the Cold", CLOCK);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerB);

        runCode("clock stunned", 1, PhaseStep.END_TURN, playerA, (info, p, game) -> {
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertTrue(clock.isCreature(game));
            Assert.assertTrue(clock.isTapped());
            Assert.assertEquals(1, clock.getCounters(game).getCount(CounterType.STUN));
            Assert.assertTrue(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        runCode("source stays tapped, ring untaps", 2, PhaseStep.UPKEEP, playerA, (info, p, game) -> {
            Assert.assertTrue(game.isActivePlayer(playerB.getId()));
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertTrue(clock.isTapped());
            Assert.assertEquals(0, clock.getCounters(game).getCount(CounterType.STUN));
            Assert.assertFalse(findPermanent(game, RING, playerA.getId()).isTapped());
        });

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertCounterCount(playerA, CLOCK, CounterType.STUN, 0);
        assertTappedCount(CLOCK, true, 1);
        assertTappedCount(RING, false, 1);
    }

    @Test
    public void ClockPrintedCharacteristicsAndStaticAbilityAreExact() {
        addCard(Zone.BATTLEFIELD, playerA, CLOCK);

        runCode("printed characteristics", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, p, game) -> {
            Permanent clock = findPermanent(game, CLOCK, playerA.getId());
            Assert.assertNotNull(clock);
            Assert.assertTrue(clock.isArtifact(game));
            Assert.assertFalse(clock.isCreature(game));
            Assert.assertFalse(clock.isLand(game));
            Assert.assertEquals(4, clock.getManaValue());
            Assert.assertTrue(clock.getSubtype(game).isEmpty());
            Assert.assertEquals(playerA.getId(), clock.getOwnerId());
            assertOnlyStaticPermission(clock, game);
            boolean hasHandCast = false;
            for (Ability ability : clock.getAbilities(game)) {
                if (ability instanceof ActivatedAbility) {
                    Assert.assertEquals(Zone.HAND, ability.getZone());
                    hasHandCast = true;
                }
            }
            Assert.assertTrue(hasHandCast);
            Assert.assertTrue(game.getStack().isEmpty());
        });

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, CLOCK, 1);
        assertTappedCount(CLOCK, false, 1);
    }
}
