package org.mage.test.cards.single.blc;

import mage.abilities.common.DealsCombatDamageToAPlayerTriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.IndestructibleAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBelloTest extends CardTestPlayerBase {

    @Test
    public void qualifyingArtifactAndEnchantmentBecomeElementals() {
        String dynamo = "Thran Dynamo";
        String city = "City on Fire";
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, dynamo);
        addCard(Zone.BATTLEFIELD, playerA, city);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertType(dynamo, CardType.CREATURE, SubType.ELEMENTAL);
        assertPowerToughness(playerA, dynamo, 4, 4);
        assertAbility(playerA, dynamo, IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, dynamo, HasteAbility.getInstance(), true);
        assertAbility(playerA, dynamo,
                new DealsCombatDamageToAPlayerTriggeredAbility(new DrawCardSourceControllerEffect(1), false), true);

        assertType(city, CardType.CREATURE, SubType.ELEMENTAL);
        assertPowerToughness(playerA, city, 4, 4);
        assertAbility(playerA, city, IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, city, HasteAbility.getInstance(), true);
        assertAbility(playerA, city,
                new DealsCombatDamageToAPlayerTriggeredAbility(new DrawCardSourceControllerEffect(1), false), true);
    }

    @Test
    public void lowManaValuePermanentsAreNotAnimated() {
        String assault = "Aggravated Assault";
        String sarcophagus = "Abandoned Sarcophagus";
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, assault);
        addCard(Zone.BATTLEFIELD, playerA, sarcophagus);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertType(assault, CardType.CREATURE, false);
        assertAbility(playerA, assault, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, assault, HasteAbility.getInstance(), false);
        assertType(sarcophagus, CardType.CREATURE, false);
        assertAbility(playerA, sarcophagus, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, sarcophagus, HasteAbility.getInstance(), false);
    }

    @Test
    public void aurasAndEquipmentAreExcluded() {
        String armor = "Tangleweave Armor";
        String aura = "Bear Umbra";
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, armor);
        addCard(Zone.HAND, playerA, aura);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, aura, "Bello, Bard of the Brambles");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, aura, 1);
        assertPermanentCount(playerA, armor, 1);
        assertType(aura, CardType.CREATURE, false);
        assertAbility(playerA, aura, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, aura, HasteAbility.getInstance(), false);
        assertType(armor, CardType.CREATURE, false);
        assertAbility(playerA, armor, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, armor, HasteAbility.getInstance(), false);
    }

    @Test
    public void opponentPermanentsAreNotAnimated() {
        String dynamo = "Thran Dynamo";
        String city = "City on Fire";
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerB, dynamo);
        addCard(Zone.BATTLEFIELD, playerB, city);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, dynamo, 1);
        assertPermanentCount(playerB, city, 1);
        assertType(dynamo, CardType.CREATURE, false);
        assertAbility(playerB, dynamo, IndestructibleAbility.getInstance(), false);
        assertAbility(playerB, dynamo, HasteAbility.getInstance(), false);
        assertType(city, CardType.CREATURE, false);
        assertAbility(playerB, city, IndestructibleAbility.getInstance(), false);
        assertAbility(playerB, city, HasteAbility.getInstance(), false);
    }

    @Test
    public void animationAppliesOnlyDuringControllersTurn() {
        String dynamo = "Thran Dynamo";
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, dynamo);

        checkPT("Animated during controller's turn", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, dynamo, 4, 4);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertType(dynamo, CardType.CREATURE, false);
        assertAbility(playerA, dynamo, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, dynamo, HasteAbility.getInstance(), false);
        assertAbility(playerA, dynamo,
                new DealsCombatDamageToAPlayerTriggeredAbility(new DrawCardSourceControllerEffect(1), false), false);
    }

    @Test
    public void animationEndsWhenBelloLeaves() {
        String dynamo = "Thran Dynamo";
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, dynamo);
        addCard(Zone.HAND, playerA, "Doom Blade");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 2);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Doom Blade", "Bello, Bard of the Brambles");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Bello, Bard of the Brambles", 0);
        assertType(dynamo, CardType.CREATURE, false);
        assertPowerToughness(playerA, dynamo, 0, 0);
        assertAbility(playerA, dynamo, IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, dynamo, HasteAbility.getInstance(), false);
        assertAbility(playerA, dynamo,
                new DealsCombatDamageToAPlayerTriggeredAbility(new DrawCardSourceControllerEffect(1), false), false);
    }

    @Test
    public void animatedPermanentDrawsOnCombatDamage() {
        String dynamo = "Thran Dynamo";
        skipInitShuffling();
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, dynamo);
        addCard(Zone.LIBRARY, playerA, "Forest");
        attack(1, playerA, dynamo, playerB);
        waitStackResolved(1, PhaseStep.COMBAT_DAMAGE, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Forest", 1);
        assertHandCount(playerA, 1);
    }

    @Test
    public void animationPreservesOriginalPermanentTypes() {
        String dynamo = "Thran Dynamo";
        String city = "City on Fire";
        addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles");
        addCard(Zone.BATTLEFIELD, playerA, dynamo);
        addCard(Zone.BATTLEFIELD, playerA, city);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertType(dynamo, CardType.CREATURE, SubType.ELEMENTAL);
        assertType(dynamo, CardType.ARTIFACT, true);
        assertType(city, CardType.CREATURE, SubType.ELEMENTAL);
        assertType(city, CardType.ENCHANTMENT, true);
    }
}
