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

public class CicGeneratedScrublandTest extends CardTestPlayerBase {

    private void setupScrubland() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Scrubland");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent scrubland() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Scrubland"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int white, int black) {
        assertEquals(white, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(black, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneWhite() {
        setupScrubland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        execute();
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneBlack() {
        setupScrubland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        execute();
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupScrubland();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        checkPlayableAbility("Tapped Scrubland cannot produce more white", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {W}", false);
        checkPlayableAbility("Tapped Scrubland cannot produce black either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", false);
        execute();
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupScrubland();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Scrubland");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        execute();
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourScrubland() {
        setupScrubland();
        checkPlayableAbility("Opponent cannot activate Scrubland's white ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {W}", false);
        checkPlayableAbility("Opponent cannot activate Scrubland's black ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {B}", false);
        execute();
        assertFalse(scrubland().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupScrubland();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Scrubland");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Scrubland");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedScrublandEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Scrubland");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Scrubland");
        checkPlayableAbility("Newly played Scrubland is untapped and can produce white", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {W}", true);
        checkPlayableAbility("Newly played Scrubland can also produce black", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {B}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {W}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Scrubland", 0);
        assertPermanentCount(playerA, "Scrubland", 1);
        assertTrue(scrubland().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void scrublandHasBothLandTypesAndIsNotBasic() {
        setupScrubland();
        execute();
        Permanent permanent = scrubland();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.PLAINS));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.SWAMP));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
