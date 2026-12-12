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

public class CicGeneratedTropicalIslandTest extends CardTestPlayerBase {

    private void setupTropicalIsland() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Tropical Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent tropicalIsland() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Tropical Island"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int green, int blue) {
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(blue, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(green, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneGreen() {
        setupTropicalIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        execute();
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneBlue() {
        setupTropicalIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        execute();
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupTropicalIsland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        checkPlayableAbility("Tapped Tropical Island cannot produce more green", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        checkPlayableAbility("Tapped Tropical Island cannot produce blue either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}", false);
        execute();
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupTropicalIsland();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Tropical Island");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        execute();
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourTropicalIsland() {
        setupTropicalIsland();
        checkPlayableAbility("Opponent cannot activate Tropical Island's green ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {G}", false);
        checkPlayableAbility("Opponent cannot activate Tropical Island's blue ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {U}", false);
        execute();
        assertFalse(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupTropicalIsland();
        addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Tropical Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Tropical Island");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedTropicalIslandEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Tropical Island");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tropical Island");
        checkPlayableAbility("Newly played Tropical Island is untapped and can produce green", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {G}", true);
        checkPlayableAbility("Newly played Tropical Island can also produce blue", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {U}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Tropical Island", 0);
        assertPermanentCount(playerA, "Tropical Island", 1);
        assertTrue(tropicalIsland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tropicalIslandHasBothLandTypesAndIsNotBasic() {
        setupTropicalIsland();
        execute();
        Permanent permanent = tropicalIsland();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.FOREST));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.ISLAND));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
