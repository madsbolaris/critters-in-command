# Vitalize: {G} instant. Untap all creatures you control.

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedVitalizeTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Tapped permanents are created
tapped in setup with the five-argument
`addCard(Zone.BATTLEFIELD, player, "<name>", 1, true)`.

## Setup facts

Player A has Vitalize in hand and exactly one untapped Forest on the
battlefield to pay {G}. Cast it with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vitalize")` (no target,
no choices) and `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`;
stop at `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)` unless stated.
"Grizzly Bears" is a 2/2 creature, "Ornithopter" a 0/2 artifact creature,
"Sol Ring" a noncreature artifact, "Hill Giant" a 3/3 creature,
"Silvercoat Lion" a 2/2 creature.

## Methods

1. `untapsCreaturesYouControl`: A battlefield tapped Grizzly Bears and tapped
   Ornithopter. Cast, resolve. Assert `assertTapped("Grizzly Bears", false)`,
   `assertTapped("Ornithopter", false)`, Vitalize in A's graveyard.
2. `landsAndArtifactsStayTapped`: A battlefield tapped "Island" and tapped
   Sol Ring (plus the untapped Forest). Cast, resolve. Assert
   `assertTapped("Island", true)` and `assertTapped("Sol Ring", true)`.
3. `opponentCreaturesStayTapped`: A battlefield tapped Grizzly Bears; B
   battlefield tapped Hill Giant. Cast, resolve. Assert Grizzly Bears
   untapped and `assertTapped("Hill Giant", true)`.
4. `untapsAttackerDuringCombat`: A battlefield Silvercoat Lion (untapped).
   `attack(1, playerA, "Silvercoat Lion")`, then cast Vitalize at
   `castSpell(1, PhaseStep.DECLARE_BLOCKERS, playerA, "Vitalize")`;
   `setStopAt(1, PhaseStep.END_COMBAT)`. Assert
   `assertTapped("Silvercoat Lion", false)`, `assertLife(playerB, 18)`, and
   Vitalize in A's graveyard.
5. `costsGreen`: A battlefield tapped Grizzly Bears. Cast, resolve. Assert
   `assertTapped("Forest", true)` and Grizzly Bears untapped.
