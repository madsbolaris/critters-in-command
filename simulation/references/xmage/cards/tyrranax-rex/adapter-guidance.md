# Tyrranax Rex: {4}{G}{G}{G} Phyrexian Dinosaur 8/8. "This spell can't be countered. Trample, ward {4}, haste, toxic 4."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTyrranaxRexTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap,
untap, or edit permanents, mana, life, the library, or the stack directly after
setup.

## Setup facts

Player A's turn is 1, B's turn is 2. Card facts: "Forest" ({G}), "Island"
({U}), "Swamp" ({B}), "Counterspell" ({U}{U} instant: counter target spell),
"Murder" ({1}{B}{B} instant: destroy target creature), "Grizzly Bears" (2/2).
Poison is checked with `assertCounterCount(playerB,
mage.counters.CounterType.POISON, 4)` (import `mage.counters.CounterType`); verify
the pinned API. Attack with `attack(1, playerA, "Tyrranax Rex")`;
`setStopAt(1, PhaseStep.END_TURN)` unless noted. Toxic is a combat-damage rule:
the poison is added once per combat damage event of at least 1 to the player.
When Rex is blocked and trampling, XMage's test player assigns lethal damage to
the blocker and the rest to the player: confirm this live; if the pinned test
player prompts, answer through the documented `setChoice`/damage assignment
mechanism rather than editing state.

## Methods

1. `cantBeCountered`: A battlefield: 7 Forest. A hand: Tyrranax Rex. B
   battlefield: 2 Island. B hand: Counterspell. A casts Rex precombat; B casts
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Tyrranax
   Rex", "Tyrranax Rex")`. Assert Tyrranax Rex on A's battlefield, not in A's
   graveyard, Counterspell in B's graveyard.
2. `hasteAttacksTheTurnItIsCast`: A battlefield: 7 Forest. A hand: Tyrranax Rex.
   Cast precombat, wait, then `attack(1, playerA, "Tyrranax Rex")`. Assert B's
   life 12 and Tyrranax Rex tapped.
3. `toxicGivesFourPoisonCounters`: A battlefield: Tyrranax Rex (placed with `addCard` in
   setup; it has haste regardless). Attack with it, no blockers. Assert B's life 12 and B has 4
   poison counters.
4. `trampleOverBlockerStillPoisons`: A battlefield: Tyrranax Rex. B battlefield:
   Grizzly Bears blocking: `block(1, playerB, "Grizzly Bears", "Tyrranax
   Rex")`. Attack with Rex. Assert Grizzly Bears in B's graveyard, B's life 14,
   B has 4 poison counters.
5. `wardFourDeclinedCountersSpell`: A battlefield: Tyrranax Rex. B battlefield: 7
   Swamp. B hand: Murder. B casts `castSpell(1, PhaseStep.PRECOMBAT_MAIN,
   playerB, "Murder", "Tyrranax Rex")`; the ward trigger asks B to pay {4}:
   `setChoice(playerB, false)`. Assert Tyrranax Rex still on A's battlefield and
   Murder in B's graveyard.
6. `wardFourPaidSpellResolves`: same setup as 5 but `setChoice(playerB, true)`
   (B pays {4} from 4 of its 7 Swamps and the other 3 paid Murder). Assert
   Tyrranax Rex in A's graveyard and Murder in B's graveyard.
7. `noPoisonWithoutCombatDamage`: A battlefield: Tyrranax Rex. A does not attack.
   Assert B's life 20 and B has 0 poison counters.
