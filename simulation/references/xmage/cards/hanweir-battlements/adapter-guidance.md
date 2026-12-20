# Hanweir Battlements: land. "{T}: Add {C}. {R}, {T}: Target creature gains haste until end of turn. {3}{R}{R}, {T}: If you both own and control Hanweir Battlements and a creature named Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing Township."

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHanweirBattlementsTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`, a
`setStopAt(...)`, and `execute()`. Never move, tap, untap, or edit
permanents, mana, life, or the stack directly after setup. No `runCode`.
Everything happens on turn 1 (player A's), so no library setup is needed.

## Setup facts (read first)

Cards: "Mountain" pays {R}; "Sol Ring" {1} artifact; "Ember Hauler" {R}{R}
2/2 creature (no haste; its colored cost means only the Mountains can pay
for it, never Hanweir Battlements' {C}); "Hanweir Garrison" {2}{R} 2/3 creature (Hanweir
Battlements' meld partner); the melded permanent is named "Hanweir, the
Writhing Township".

Activate abilities by a unique prefix of their rule text:
- haste grant: `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{R}, {T}: Target creature gains haste", "Ember Hauler")`
- meld: `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}{R}{R}, {T}:")`

The meld effect chooses the Garrison to meld with (a non-targeted choice).
In strict mode, if XMage asks for it, answer with `setChoice(playerA,
"Hanweir Garrison")` (only in method 3; never queue an unused choice).

## Methods

1. `battlementsTapsForColorless`: A battlefield 1 Hanweir Battlements, hand
   1 Sol Ring. A casts Sol Ring on turn 1 (precombat main). Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA, "Sol Ring",
   1)`, `assertTapped("Hanweir Battlements", true)`.
2. `hasteGrantLetsNewCreatureAttack`: A battlefield 1 Hanweir Battlements, 3
   Mountain; hand 1 Ember Hauler. A casts Ember Hauler (precombat main;
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`), then activates the
   haste grant targeting Ember Hauler (precombat main), then `attack(1,
   playerA, "Ember Hauler")`. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertLife(playerB, 18)`, `assertTapped("Hanweir Battlements", true)`,
   `assertPermanentCount(playerA, "Ember Hauler", 1)`. Do not assert the
   haste ability itself (it ends at end of turn).
3. `meldWithOwnedControlledGarrison`: A battlefield 1 Hanweir Battlements, 1
   Hanweir Garrison, 5 Mountain. A activates the meld ability. Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA, "Hanweir,
   the Writhing Township", 1)`, `assertPermanentCount(playerA, "Hanweir
   Battlements", 0)`, `assertPermanentCount(playerA, "Hanweir Garrison", 0)`.
4. `meldWithoutGarrisonDoesNothing`: A battlefield 1 Hanweir Battlements, 5
   Mountain. A activates the meld ability. Stop at `(1,
   PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA, "Hanweir
   Battlements", 1)`, `assertTapped("Hanweir Battlements", true)`,
   `assertPermanentCount(playerA, "Hanweir, the Writhing Township", 0)`.
5. `meldWithOpponentGarrisonDoesNothing`: A battlefield 1 Hanweir
   Battlements, 5 Mountain; B battlefield 1 Hanweir Garrison. A activates
   the meld ability. Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Hanweir Battlements", 1)`,
   `assertTapped("Hanweir Battlements", true)`,
   `assertPermanentCount(playerB, "Hanweir Garrison", 1)`,
   `assertPermanentCount(playerA, "Hanweir, the Writhing Township", 0)`,
   `assertPermanentCount(playerB, "Hanweir, the Writhing Township", 0)`.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`.
