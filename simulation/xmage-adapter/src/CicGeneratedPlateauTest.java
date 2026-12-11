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

public class CicGeneratedPlateauTest extends CardTestPlayerBase {

    private void setupPlateau() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Plateau");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent plateau() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Plateau"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int white, int red) {
        assertEquals(white, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlue());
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
    public void tapProducesExactlyOneWhite() {
        setupPlateau();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        execute();
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneRed() {
        setupPlateau();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupPlateau();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        checkPlayableAbility("Tapped Plateau cannot produce more white", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {W}", false);
        checkPlayableAbility("Tapped Plateau cannot produce red either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        execute();
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupPlateau();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Plateau");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourPlateau() {
        setupPlateau();
        checkPlayableAbility("Opponent cannot activate Plateau's white ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {W}", false);
        checkPlayableAbility("Opponent cannot activate Plateau's red ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}", false);
        execute();
        assertFalse(plateau().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupPlateau();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Plateau");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Plateau");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedPlateauEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Plateau");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plateau");
        checkPlayableAbility("Newly played Plateau is untapped and can produce white", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {W}", true);
        checkPlayableAbility("Newly played Plateau can also produce red", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Plateau", 0);
        assertPermanentCount(playerA, "Plateau", 1);
        assertTrue(plateau().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void plateauHasBothLandTypesAndIsNotBasic() {
        setupPlateau();
        execute();
        Permanent permanent = plateau();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.PLAINS));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.MOUNTAIN));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
