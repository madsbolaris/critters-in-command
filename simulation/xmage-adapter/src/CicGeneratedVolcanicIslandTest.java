package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.UUID;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

public class CicGeneratedVolcanicIslandTest extends CardTestPlayerBase {

    private void setupVolcanicIsland() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Volcanic Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent volcanicIsland() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Volcanic Island"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int blue, int red) {
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(blue, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(red, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneBlue() {
        setupVolcanicIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        execute();
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneRed() {
        setupVolcanicIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupVolcanicIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        checkPlayableAbility("Tapped Volcanic Island cannot produce more blue", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}", false);
        checkPlayableAbility("Tapped Volcanic Island cannot produce red either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        execute();
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupVolcanicIsland();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Volcanic Island");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourVolcanicIsland() {
        setupVolcanicIsland();
        checkPlayableAbility("Opponent cannot activate Volcanic Island's blue ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {U}", false);
        checkPlayableAbility("Opponent cannot activate Volcanic Island's red ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}", false);
        execute();
        assertFalse(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupVolcanicIsland();
        addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Volcanic Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Volcanic Island");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedVolcanicIslandEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Volcanic Island");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Volcanic Island");
        checkPlayableAbility("Newly played Volcanic Island is untapped and can produce blue", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {U}", true);
        checkPlayableAbility("Newly played Volcanic Island can also produce red", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Volcanic Island", 0);
        assertPermanentCount(playerA, "Volcanic Island", 1);
        assertTrue(volcanicIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void volcanicIslandHasBothLandTypesAndIsNotBasic() {
        setupVolcanicIsland();
        execute();
        Permanent permanent = volcanicIsland();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.ISLAND));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.MOUNTAIN));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
