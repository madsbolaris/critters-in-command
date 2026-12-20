# Halo Fountain: {2}{W} artifact. {W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen creature token. {W}{W}, {T}, Untap two tapped creatures you control: Draw a card. {W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the game.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHaloFountainTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. A has Halo Fountain on the battlefield (an artifact, so
it can use `{T}` at once) and exactly as many Plains as the activation costs
(1, 2 or 5). Tapped creatures are set up with the tapped flag of `addCard`:
`addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1, true)`. Activate on turn
1 precombat main with `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"<start of the ability text>")` using the leading text of the rules text
(`"{W}, {T}, Untap a tapped creature you control"`, `"{W}{W}, {T}, Untap two
tapped creatures you control"`, `"{W}{W}{W}{W}{W}, {T}, Untap fifteen tapped
creatures you control"`); choose the creatures that are untapped as the cost
with `addTarget(playerA, "<creature name>")` entries when XMage asks (the untap
cost does not target, but the harness answers its choice from the pending
targets), then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. To
check that an activation is not offered use `checkPlayableAbility("<label>", 1,
PhaseStep.PRECOMBAT_MAIN, playerA, "<start of the ability text>", false)`.
The token is named "Citizen Token". Creatures: "Grizzly Bears" 2/2, "Hill
Giant" 3/3, "Llanowar Elves" 1/1, "Ornithopter" a 0/2 artifact creature with
flying, "Sol Ring" an artifact that is not a creature.

## Methods

1. `untapOneCreatureCreatesCitizen`: 1 Plains; A battlefield tapped Grizzly
   Bears. Activate the first ability. Assert `assertPermanentCount(playerA,
   "Citizen Token", 1)`, `assertPowerToughness(playerA, "Citizen Token", 1, 1)`,
   `assertType("Citizen Token", CardType.CREATURE, SubType.CITIZEN)`,
   `assertColor(playerA, "Citizen Token", ObjectColor.GREEN, true)` and
   `ObjectColor.WHITE` true, `ObjectColor.RED` false, `assertTapped("Grizzly
   Bears", false)` and `assertTapped("Halo Fountain", true)`.
2. `untapTwoCreaturesDrawsACard`: 2 Plains; A battlefield tapped Grizzly Bears
   and tapped Hill Giant. Activate the second ability. Assert
   `assertHandCount(playerA, 1)`, `assertTapped("Grizzly Bears", false)`,
   `assertTapped("Hill Giant", false)`, `assertTapped("Halo Fountain", true)`.
3. `untappedCreatureCannotPayTheCost`: 1 Plains; A battlefield untapped Grizzly
   Bears only. Use `checkPlayableAbility` for the first ability (false), and
   assert `assertPermanentCount(playerA, "Citizen Token", 0)`.
4. `opponentCreatureCannotPayTheCost`: 1 Plains; B battlefield tapped Grizzly
   Bears (A controls no creature). `checkPlayableAbility` for the first
   ability (false); assert Citizen Token count 0 for both players.
5. `fifteenTappedCreaturesWinTheGame`: 5 Plains; A battlefield 15 tapped
   Llanowar Elves (`addCard(..., "Llanowar Elves", 15, true)`; never attack to
   tap them). Activate the third ability and do NOT add `waitStackResolved`
   or any other queued action after it: the game ends when the ability
   resolves and any unused queued action fails `assertAllCommandsUsed`. Assert `assertWonTheGame(playerA)` and
   `assertLostTheGame(playerB)` (the game ends when the ability resolves).
6. `fourteenTappedCreaturesCannotWin`: 5 Plains; A battlefield 14 tapped
   Llanowar Elves. `checkPlayableAbility` for the third ability (false); assert
   `assertLife(playerB, 20)` and that neither player has won or lost.
7. `tappedArtifactCreatureCanBeUntapped`: 1 Plains; A battlefield tapped
   Ornithopter only. Activate the first ability. Assert Citizen Token count 1
   and `assertTapped("Ornithopter", false)`.
8. `tappedNonCreatureCannotPayTheCost`: 1 Plains; A battlefield tapped Sol Ring
   only. `checkPlayableAbility` for the first ability (false); assert Citizen
   Token count 0.
