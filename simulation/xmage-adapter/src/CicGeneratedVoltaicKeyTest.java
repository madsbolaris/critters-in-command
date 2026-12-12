package org.mage.test.cards.cic;

import java.util.UUID;
import mage.abilities.Ability;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.target.Target;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedVoltaicKeyTest extends CardTestPlayerBase {

    private static final String KEY = "Voltaic Key";
    private static final String KEY_ABILITY = "{1}, {T}:";

    private static Permanent findPermanent(Game game, String name, UUID controllerId) {
        for (Permanent permanent : game.getBattlefield().getAllActivePermanents()) {
            if (permanent.getName().equals(name)
                    && (controllerId == null || permanent.getControllerId().equals(controllerId))) {
                return permanent;
            }
        }
        return null;
    }

    @Test
    public void untapsTappedArtifactForOneGeneric() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}", 1);
        checkPermanentTapped("ring tapped by mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring", true, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("ring untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring", false, 1);
        checkPermanentTapped("key tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY, true, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(KEY, true, 1);
        assertTappedCount("Sol Ring", true, 1);
        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void untapsOpponentsArtifact() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);

        setStrictChooseMode(true);

        checkPermanentTapped("relic starts tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Darksteel Relic", true, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Darksteel Relic", false, 1);
        assertTappedCount("Darksteel Relic", true, 0);
        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertPermanentCount(playerA, "Darksteel Relic", 0);
        assertTappedCount(KEY, true, 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void nonartifactPermanentsAreNotLegalTargets() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1, true);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 1);

        setStrictChooseMode(true);

        checkPermanentTapped("bears start tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Grizzly Bears", true, 1);
        checkPermanentTapped("relic starts tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Darksteel Relic", true, 1);

        runCode("targets", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent key = findPermanent(game, KEY, playerA.getId());
            Assert.assertNotNull("Voltaic Key must be on the battlefield", key);
            Ability keyAbility = null;
            for (Ability ability : key.getAbilities()) {
                if (ability.getRule() != null && ability.getRule().startsWith(KEY_ABILITY)) {
                    keyAbility = ability;
                    break;
                }
            }
            Assert.assertNotNull("Voltaic Key ability must exist", keyAbility);
            Target target = keyAbility.getTargets().get(0);

            Permanent bears = findPermanent(game, "Grizzly Bears", playerB.getId());
            Permanent mountain = findPermanent(game, "Mountain", playerA.getId());
            Permanent island = findPermanent(game, "Island", playerB.getId());
            Permanent relic = findPermanent(game, "Darksteel Relic", playerB.getId());
            Assert.assertNotNull(bears);
            Assert.assertNotNull(mountain);
            Assert.assertNotNull(island);
            Assert.assertNotNull(relic);

            Assert.assertFalse("creature must not be targetable",
                    target.canTarget(playerA.getId(), bears.getId(), keyAbility, game));
            Assert.assertFalse("land must not be targetable",
                    target.canTarget(playerA.getId(), mountain.getId(), keyAbility, game));
            Assert.assertFalse("opponent land must not be targetable",
                    target.canTarget(playerA.getId(), island.getId(), keyAbility, game));
            Assert.assertTrue("opponent artifact must be targetable",
                    target.canTarget(playerA.getId(), relic.getId(), keyAbility, game));
            Assert.assertTrue("own artifact (the Key) must be targetable",
                    target.canTarget(playerA.getId(), key.getId(), keyAbility, game));
        });

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Darksteel Relic", false, 1);
        assertTappedCount("Grizzly Bears", true, 1);
        assertTappedCount("Island", false, 1);
        assertTappedCount(KEY, true, 1);
        assertTappedCount("Mountain", true, 1);
        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void untappedArtifactIsLegalTargetAndCostsStillPaid() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Darksteel Relic", 1);

        setStrictChooseMode(true);

        checkPermanentTapped("relic starts untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Darksteel Relic", false, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkManaPool("pool spent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount("Darksteel Relic", false, 1);
        assertTappedCount(KEY, true, 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedKeyCannotActivateAgain() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);

        setStrictChooseMode(true);

        checkPermanentTapped("relic starts tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Darksteel Relic", true, 1);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("two mountains untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Mountain", false, 2);
        checkPermanentTapped("key still tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, KEY, true, 1);
        checkPlayableAbility("tapped key unplayable", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, KEY_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Mountain", false, 2);
        assertTappedCount(KEY, true, 1);
        assertTappedCount("Darksteel Relic", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void keyCannotActivateWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);

        setStrictChooseMode(true);

        checkPermanentTapped("relic starts tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Darksteel Relic", true, 1);
        checkPlayableAbility("no mana, unplayable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, KEY_ABILITY, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(KEY, false, 1);
        assertTappedCount("Darksteel Relic", true, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourKey() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);

        setStrictChooseMode(true);

        checkPlayableAbility("opponent cannot activate", 1, PhaseStep.PRECOMBAT_MAIN, playerB, KEY_ABILITY, false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(KEY, false, 1);
        assertTappedCount("Darksteel Relic", true, 1);
        assertTappedCount("Mountain", false, 2);
        assertPermanentCount(playerA, KEY, 1);
        assertPermanentCount(playerB, KEY, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleStopsKey() {
        addCard(Zone.BATTLEFIELD, playerA, KEY, 1);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        setChoice(playerA, "Voltaic Key");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("one mountain untapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Mountain", false, 1);
        checkPlayableAbility("needle stops key", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, KEY_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount(KEY, false, 1);
        assertTappedCount("Darksteel Relic", true, 1);
        assertTappedCount("Mountain", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
