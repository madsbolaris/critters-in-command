package org.mage.test.cards.cic;

import mage.abilities.keyword.FlyingAbility;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.ReachAbility;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

public class CicGeneratedBirdsOfParadiseTest extends CardTestPlayerBase {
    private static final String BIRD = "Birds of Paradise";
    private static final String MANA = "{T}: Add one mana of any color";

    private void pool(Player player, ManaType chosen, int amount) {
        assertManaPool(player, ManaType.WHITE, chosen == ManaType.WHITE ? amount : 0);
        assertManaPool(player, ManaType.BLUE, chosen == ManaType.BLUE ? amount : 0);
        assertManaPool(player, ManaType.BLACK, chosen == ManaType.BLACK ? amount : 0);
        assertManaPool(player, ManaType.RED, chosen == ManaType.RED ? amount : 0);
        assertManaPool(player, ManaType.GREEN, chosen == ManaType.GREEN ? amount : 0);
        assertManaPool(player, ManaType.COLORLESS, chosen == ManaType.COLORLESS ? amount : 0);
    }

    private void readyMana(String choice, ManaType color) {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, choice);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, BIRD, 1);
        assertTappedCount(BIRD, true, 1);
        pool(playerA, color, 1);
    }

    private void freshBird() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    private void pumpedBird(String blocker) {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Giant Growth");
        addCard(Zone.BATTLEFIELD, playerB, blocker);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, BIRD, playerB);
    }

    private void illegalBlock(int turn, boolean defenderA, String blockerName) {
        runCode("check blocking", turn, PhaseStep.DECLARE_BLOCKERS,
                defenderA ? playerA : playerB, (info, player, game) -> {
                    Permanent blocker = null;
                    for (Permanent permanent : game.getBattlefield().getAllActivePermanents()) {
                        if (permanent.getName().equals(blockerName)) {
                            blocker = permanent;
                            break;
                        }
                    }
                    assertNotNull(info, blocker);
                    assertEquals(info, 1, game.getCombat().getGroups().size());
                    assertFalse(info, game.getCombat().getGroups().get(0).canBlock(blocker, game));
                });
    }

    @Test
    public void readyBirdProducesWhite() {
        readyMana("White", ManaType.WHITE);
    }

    @Test
    public void readyBirdProducesBlue() {
        readyMana("Blue", ManaType.BLUE);
    }

    @Test
    public void readyBirdProducesBlack() {
        readyMana("Black", ManaType.BLACK);
    }

    @Test
    public void readyBirdProducesRed() {
        readyMana("Red", ManaType.RED);
    }

    @Test
    public void readyBirdProducesGreen() {
        readyMana("Green", ManaType.GREEN);
    }

    @Test
    public void freshlyCastBirdCannotPayTapSymbol() {
        freshBird();
        checkPlayableAbility("fresh bird cannot tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertHandCount(playerA, BIRD, 0);
        assertPermanentCount(playerA, BIRD, 1);
        assertTappedCount(BIRD, false, 1);
        pool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void birdCanProduceManaOnNextControllerTurn() {
        freshBird();
        checkPlayableAbility("sick on casting turn", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        checkPlayableAbility("ready on next own turn", 3, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, true);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, "Green");
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, BIRD, 1);
        assertTappedCount(BIRD, true, 1);
        pool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void hasteAllowsFreshBirdToProduceMana() {
        freshBird();
        addCard(Zone.BATTLEFIELD, playerA, "Lightning Greaves");
        checkPlayableAbility("sick before equipping", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip {0}", BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("haste permits tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, "Blue");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertAbility(playerA, BIRD, HasteAbility.getInstance(), true);
        assertTappedCount(BIRD, true, 1);
        pool(playerA, ManaType.BLUE, 1);
    }

    @Test
    public void humbleRemovesHasteAndManaAbility() {
        freshBird();
        addCard(Zone.BATTLEFIELD, playerA, "Fervor");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        checkPlayableAbility("Fervor permits fresh bird to tap", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, true);
        runCode("haste before Humble", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> assertAbility(playerA, BIRD, HasteAbility.getInstance(), true));
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Humble", BIRD);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayableAbility("Humble removes mana ability", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, MANA, false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertAbility(playerA, BIRD, HasteAbility.getInstance(), false);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), false);
        assertPowerToughness(playerA, BIRD, 0, 1);
        assertTappedCount(BIRD, false, 1);
        pool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void tappedBirdCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, "Red");
        checkPlayableAbility("already tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertTappedCount(BIRD, true, 1);
        pool(playerA, ManaType.RED, 1);
    }

    @Test
    public void pithingNeedleDoesNotStopBirdMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("Needle excludes mana abilities", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, "Green");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount(BIRD, true, 1);
        pool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void humbleRemovesBirdManaAndFlying() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Humble");
        addCard(Zone.HAND, playerA, "Giant Growth");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        // Resolve the opponent's spell in an earlier step so the active
        // player's main-phase observations cannot precede its casting.
        castSpell(1, PhaseStep.UPKEEP, playerB, "Humble", BIRD);
        waitStackResolved(1, PhaseStep.UPKEEP, playerB);
        checkPlayableAbility("mana removed", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        runCode("flying removed", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> assertAbility(playerA, BIRD, FlyingAbility.getInstance(), false));
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, BIRD, playerB);
        block(1, playerB, "Grizzly Bears", BIRD);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Humble", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerA, BIRD, 1);
        assertPowerToughness(playerA, BIRD, 3, 4);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), false);
        pool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void ordinaryCreatureCannotBlockFlyingBird() {
        pumpedBird("Grizzly Bears");
        illegalBlock(1, false, "Grizzly Bears");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerB, 17);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), true);
        assertPowerToughness(playerA, BIRD, 3, 4);
    }

    @Test
    public void flyingCreatureCanBlockBird() {
        pumpedBird("Suntail Hawk");
        block(1, playerB, "Suntail Hawk", BIRD);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Suntail Hawk", 1);
        assertPermanentCount(playerB, "Suntail Hawk", 0);
        assertPermanentCount(playerA, BIRD, 1);
        assertPowerToughness(playerA, BIRD, 3, 4);
    }

    @Test
    public void reachCreatureCanBlockBird() {
        pumpedBird("Giant Spider");
        block(1, playerB, "Giant Spider", BIRD);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerB, 20);
        assertPermanentCount(playerB, "Giant Spider", 1);
        assertGraveyardCount(playerB, "Giant Spider", 0);
        assertAbility(playerB, "Giant Spider", ReachAbility.getInstance(), true);
        assertAbility(playerB, "Giant Spider", FlyingAbility.getInstance(), false);
        assertEquals(3, getPermanent("Giant Spider", playerB).getDamage());
        assertEquals(2, getPermanent(BIRD, playerA).getDamage());
    }

    @Test
    public void summoningSickBirdCanBlockFlyingCreature() {
        freshBird();
        addCard(Zone.BATTLEFIELD, playerB, "Suntail Hawk");
        checkPlayableAbility("sick on opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        attack(2, playerB, "Suntail Hawk", playerA);
        block(2, playerA, BIRD, "Suntail Hawk");
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerA, 20);
        assertGraveyardCount(playerA, BIRD, 1);
        assertPermanentCount(playerA, BIRD, 0);
        assertPermanentCount(playerB, "Suntail Hawk", 1);
        assertGraveyardCount(playerB, "Suntail Hawk", 0);
    }

    @Test
    public void summoningSickBirdCanBlockOrdinaryCreature() {
        freshBird();
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        checkPlayableAbility("sick on opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        attack(2, playerB, "Grizzly Bears", playerA);
        block(2, playerA, BIRD, "Grizzly Bears");
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerA, 20);
        assertGraveyardCount(playerA, BIRD, 1);
        assertPermanentCount(playerA, BIRD, 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
    }

    @Test
    public void humbleBirdCannotBlockFlyingCreature() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerB, "Suntail Hawk");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Humble");
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Humble", BIRD);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        attack(2, playerB, "Suntail Hawk", playerA);
        illegalBlock(2, true, BIRD);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerA, 19);
        assertPermanentCount(playerA, BIRD, 1);
        assertTappedCount(BIRD, false, 1);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), false);
        assertPermanentCount(playerB, "Suntail Hawk", 1);
    }

    @Test
    public void humbleSpiderCannotBlockFlyingBird() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerB, "Humble");
        addCard(Zone.HAND, playerA, "Giant Growth");
        addCard(Zone.BATTLEFIELD, playerB, "Giant Spider");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Humble", "Giant Spider");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, BIRD, playerB);
        illegalBlock(1, false, "Giant Spider");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerB, 17);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), true);
        assertAbility(playerB, "Giant Spider", ReachAbility.getInstance(), false);
        assertPowerToughness(playerB, "Giant Spider", 0, 1);
        assertPermanentCount(playerB, "Giant Spider", 1);
        assertPowerToughness(playerA, BIRD, 3, 4);
    }

    @Test
    public void manaTappedBirdCannotBlockFlyingCreature() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Suntail Hawk");
        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerA, MANA);
        setChoice(playerA, "Green");
        attack(2, playerB, "Suntail Hawk", playerA);
        illegalBlock(2, true, BIRD);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerA, 19);
        assertTappedCount(BIRD, true, 1);
        assertAbility(playerA, BIRD, FlyingAbility.getInstance(), true);
        assertPermanentCount(playerA, BIRD, 1);
        pool(playerA, ManaType.GREEN, 1);
    }

    @Test
    public void removingBirdLeavesManaButNoCreatureToBlock() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Suntail Hawk");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Lightning Bolt");
        activateAbility(2, PhaseStep.UPKEEP, playerA, MANA);
        setChoice(playerA, "Green");
        runCode("mana already produced without passing priority", 2, PhaseStep.UPKEEP, playerA,
                (info, player, game) -> {
                    pool(playerA, ManaType.GREEN, 1);
                    assertTappedCount(BIRD, true, 1);
                });
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", BIRD);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        attack(2, playerB, "Suntail Hawk", playerA);
        illegalBlock(2, true, "Grizzly Bears");
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        pool(playerA, ManaType.GREEN, 1);
        assertGraveyardCount(playerA, BIRD, 1);
        assertPermanentCount(playerA, BIRD, 0);
        assertLife(playerA, 19);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertAbility(playerA, "Grizzly Bears", FlyingAbility.getInstance(), false);
        assertPermanentCount(playerB, "Suntail Hawk", 1);
    }

    @Test
    public void returnedBirdHasFlyingButIsSummoningSick() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, BIRD);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Humble");
        addCard(Zone.HAND, playerA, "Momentary Blink");
        addCard(Zone.BATTLEFIELD, playerB, "Suntail Hawk");
        checkPlayableAbility("original object is ready", 1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Humble", BIRD);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("original object has lost flying", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> assertAbility(playerA, BIRD, FlyingAbility.getInstance(), false));
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Momentary Blink", BIRD);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPlayableAbility("returned object cannot tap", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, MANA, false);
        runCode("returned object restores printed abilities", 1, PhaseStep.POSTCOMBAT_MAIN, playerA,
                (info, player, game) -> {
                    assertPermanentCount(playerA, BIRD, 1);
                    assertTappedCount(BIRD, false, 1);
                    assertAbility(playerA, BIRD, FlyingAbility.getInstance(), true);
                    assertExileCount(playerA, BIRD, 0);
                    pool(playerA, ManaType.GREEN, 0);
                });
        checkPlayableAbility("still sick before blocking", 2, PhaseStep.PRECOMBAT_MAIN, playerA, MANA, false);
        attack(2, playerB, "Suntail Hawk", playerA);
        block(2, playerA, BIRD, "Suntail Hawk");
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertLife(playerA, 20);
        assertPermanentCount(playerA, BIRD, 0);
        assertGraveyardCount(playerA, BIRD, 1);
        assertGraveyardCount(playerA, "Momentary Blink", 1);
        assertPermanentCount(playerB, "Suntail Hawk", 1);
        assertGraveyardCount(playerB, "Suntail Hawk", 0);
    }
}
