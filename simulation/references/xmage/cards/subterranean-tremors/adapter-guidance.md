# Subterranean Tremors: {X}{R} sorcery. Subterranean Tremors deals X damage to each creature without flying. If X is 4 or more, destroy all artifacts. If X is 8 or more, create an 8/8 red Lizard creature token.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSubterraneanTremorsTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`
(before cleanup, so marked damage is still visible), and `execute()`. Never
move, tap, untap, or edit permanents, mana, life, the library, or the stack
directly after setup.

## Setup facts

Player A's turn is 1. A has Subterranean Tremors in hand and the stated number
of Mountain on the battlefield (exactly X + 1); A controls no artifacts. Cast
on turn 1 precombat main with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"Subterranean Tremors")` and announce X with `setChoice(playerA, "X=<n>")`.
The token is named "Lizard Token". Damage is checked with
`assertDamageReceived(player, "<name>", amount)` on surviving creatures.

Card facts: "Llanowar Elves" 1/1; "Grizzly Bears" 2/2; "Hill Giant" 3/3;
"Craw Wurm" 6/4; "Wind Drake" 2/2 flying; "Serra Angel" 4/4 flying,
vigilance; "Paladin en-Vec" 2/2 first strike, protection from black and from
red; "Sol Ring" an artifact; "Darksteel Relic" an indestructible noncreature
artifact; "Ornithopter" a 0/2 artifact creature with flying.

## Methods

1. `xZeroDealsNoDamage`: 1 Mountain. B battlefield Llanowar Elves. X=0.
   Assert Llanowar Elves permanent count 1 for B,
   `assertDamageReceived(playerB, "Llanowar Elves", 0)`,
   `assertPermanentCount(playerA, "Lizard Token", 0)`, Subterranean Tremors
   in A's graveyard.
2. `xTwoDamagesEachCreatureWithoutFlying`: 3 Mountain. A battlefield Llanowar
   Elves; B battlefield Grizzly Bears, Hill Giant, Wind Drake, Paladin
   en-Vec. X=2. Assert Llanowar Elves in A's graveyard, Grizzly Bears in B's
   graveyard, Hill Giant permanent count 1 with damage 2, Wind Drake
   permanent count 1 with damage 0, Paladin en-Vec permanent count 1 with
   damage 0.
3. `xThreeLeavesArtifacts`: 4 Mountain. B battlefield Sol Ring, Hill Giant.
   X=3. Assert Sol Ring permanent count 1 for B, Hill Giant in B's graveyard.
4. `xFourDestroysAllArtifacts`: 5 Mountain. B battlefield Sol Ring, Darksteel
   Relic, Ornithopter. X=4. Assert Sol Ring and Ornithopter in B's graveyard,
   Darksteel Relic permanent count 1 for B,
   `assertPermanentCount(playerA, "Lizard Token", 0)`.
5. `xSevenCreatesNoLizard`: 8 Mountain. B battlefield Sol Ring. X=7. Assert
   `assertPermanentCount(playerA, "Lizard Token", 0)` and Sol Ring in B's
   graveyard.
6. `xEightCreatesUndamagedLizard`: 9 Mountain. B battlefield Craw Wurm, Serra
   Angel. X=8. Assert `assertPermanentCount(playerA, "Lizard Token", 1)`,
   `assertPowerToughness(playerA, "Lizard Token", 8, 8)`,
   `assertDamageReceived(playerA, "Lizard Token", 0)`, Craw Wurm in B's
   graveyard, Serra Angel permanent count 1 with damage 0.
