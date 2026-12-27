# Cabaretti Charm: {R}{G}{W} instant. Choose one — • Cabaretti Charm deals damage equal to the number of creatures you control to target creature or planeswalker. • Creatures you control get +1/+1 and gain trample until end of turn. • Create two 1/1 green and white Citizen creature tokens.

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCabarettiCharmTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

Give A a Mountain, a Forest, and a Plains on the battlefield and Cabaretti
Charm in hand. Cast it on turn 1 with `castSpell(1, PhaseStep.PRECOMBAT_MAIN,
playerA, "Cabaretti Charm", <target or omitted>)` and choose the mode with
`setModeChoice(playerA, "1")`, `"2"`, or `"3"` (1-based, in printed order)
right after the cast. Grizzly Bears is a {1}{G} 2/2; Llanowar Elves a {G} 1/1;
Hill Giant a {3}{R} 3/3; Jace Beleren a planeswalker with starting loyalty 3
(added to the battlefield it has 3 loyalty counters). Stop with
`setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)` unless stated. Check damage with
`assertDamageReceived(playerB, "Hill Giant", n)`; sizes with
`assertPowerToughness`; trample with `assertAbility(<player>, "Grizzly Bears",
TrampleAbility.getInstance(), <bool>)` (import
`mage.abilities.keyword.TrampleAbility`).

## Methods

1. `damageEqualsCreaturesYouControl`: A battlefield also Grizzly Bears and 2
   Llanowar Elves; B battlefield Hill Giant. Mode 1 targeting Hill Giant.
   Assert `assertPermanentCount(playerB, "Hill Giant", 0)` and
   `assertGraveyardCount(playerB, "Hill Giant", 1)`.
2. `damageWithOneCreatureLeavesSurvivor`: A battlefield also Grizzly Bears; B
   battlefield Hill Giant. Mode 1 targeting Hill Giant. Assert Hill Giant on
   B's battlefield and `assertDamageReceived(playerB, "Hill Giant", 1)`.
3. `opponentsCreaturesDoNotCount`: A battlefield also Grizzly Bears; B
   battlefield Hill Giant and 2 Grizzly Bears. Mode 1 targeting Hill Giant.
   Assert Hill Giant on B's battlefield with 1 damage received.
4. `damagesPlaneswalker`: A battlefield also Grizzly Bears and 2 Llanowar
   Elves; B battlefield Jace Beleren. Mode 1 targeting Jace Beleren. Assert
   `assertPermanentCount(playerB, "Jace Beleren", 0)`.
5. `creaturesGetBoostAndTrample`: A battlefield also Grizzly Bears; B
   battlefield Grizzly Bears. Mode 2 (no target). Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 3, 3)`, A's Grizzly Bears
   has trample, `assertPowerToughness(playerB, "Grizzly Bears", 2, 2)`, and B's
   has no trample.
6. `boostEndsAtEndOfTurn`: A battlefield also Grizzly Bears. Mode 2 on turn 1;
   `setStopAt(2, PhaseStep.PRECOMBAT_MAIN)`. Assert A's Grizzly Bears 2/2 and
   no trample.
7. `createsTwoCitizens`: Mode 3 (no target). Assert
   `assertPermanentCount(playerA, "Citizen Token", 2)` and
   `assertPowerToughness(playerA, "Citizen Token", 1, 1)`.
