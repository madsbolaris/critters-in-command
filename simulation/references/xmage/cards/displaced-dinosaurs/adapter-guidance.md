# Displaced Dinosaurs: {5}{G}{G} creature — Dinosaur 7/7. "As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to its other types. (Artifacts, legendaries, and Sagas are historic.)"

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedDisplacedDinosaursTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup.

## Setup facts

Player A's turn is 1, B's turn is 2. Displaced Dinosaurs starts on the
battlefield (`addCard(Zone.BATTLEFIELD, ...)`) in every method. Cast with
`castSpell(turn, PhaseStep.PRECOMBAT_MAIN, player, "<name>")` (add a target
name as the last argument for Unsummon), play lands with `playLand(turn,
PhaseStep.PRECOMBAT_MAIN, player, "<land>")`, and after each cast or land
`waitStackResolved(turn, PhaseStep.PRECOMBAT_MAIN, player)`.

Pinned source facts: `DisplacedDinosaursEntersBattlefieldEffect` is a
replacement on `ENTERS_THE_BATTLEFIELD` that applies when the entering
permanent is controlled by Displaced Dinosaurs' controller, is historic
(`isHistoric`: artifact, legendary, or Saga) and is not Displaced Dinosaurs
itself; it adds, with `Duration.Custom` on a `FixedTarget` to the entering
object, the creature type, the Dinosaur subtype, and base power/toughness 7/7.
No choices or prompts are involved: queue no `setChoice` / `addTarget` except
Unsummon's spell target.

Card facts: "Memnite" ({0} 1/1 artifact creature — Construct), "Ornithopter"
({0} 0/2 artifact creature — Thopter), "Gaea's Cradle" (legendary land),
"Isamaru, Hound of Konda" ({W} legendary 2/2 creature — Dog), "Grizzly Bears"
({1}{G} 2/2 creature — Bear), "Unsummon" ({U} instant: return target creature
to its owner's hand), basic lands "Forest", "Plains", "Island".

## Methods

1. `artifactEntersAsSevenSevenDinosaur`: A battlefield: Displaced Dinosaurs.
   A hand: Memnite. A casts Memnite on turn 1. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert `assertPowerToughness(playerA, "Memnite", 7,
   7)`, `assertType("Memnite", CardType.CREATURE, SubType.DINOSAUR)`,
   `assertType("Memnite", CardType.ARTIFACT, true)`, and
   `assertPowerToughness(playerA, "Displaced Dinosaurs", 7, 7)`.
2. `legendaryLandBecomesSevenSevenCreature`: A battlefield: Displaced
   Dinosaurs. A hand: Gaea's Cradle. A plays Gaea's Cradle on turn 1.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Gaea's Cradle is 7/7,
   `assertType("Gaea's Cradle", CardType.CREATURE, SubType.DINOSAUR)`,
   `assertType("Gaea's Cradle", CardType.LAND, true)`.
3. `legendaryCreatureBecomesSevenSeven`: A battlefield: Displaced Dinosaurs,
   Plains. A hand: Isamaru, Hound of Konda. A casts Isamaru on turn 1.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Isamaru is 7/7 and
   `assertSubtype("Isamaru, Hound of Konda", SubType.DINOSAUR)`.
4. `nonhistoricCreatureUnaffected`: A battlefield: Displaced Dinosaurs, Forest
   x2. A hand: Grizzly Bears. A casts Grizzly Bears on turn 1. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Grizzly Bears is 2/2 and
   `assertNotSubtype("Grizzly Bears", SubType.DINOSAUR)`.
5. `onlyEnteringPermanentsYouControl`: A battlefield: Displaced Dinosaurs,
   Ornithopter. B hand: Memnite. B casts Memnite on turn 2. `setStopAt(2,
   PhaseStep.END_TURN)`. Assert `assertPowerToughness(playerA, "Ornithopter",
   0, 2)`, `assertNotSubtype("Ornithopter", SubType.DINOSAUR)`,
   `assertPowerToughness(playerB, "Memnite", 1, 1)`,
   `assertNotSubtype("Memnite", SubType.DINOSAUR)`.
6. `persistsAfterDisplacedLeaves`: A battlefield: Displaced Dinosaurs, Island.
   A hand: Memnite, Unsummon. A casts Memnite on turn 1, waits, then casts
   Unsummon targeting Displaced Dinosaurs, waits. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Displaced Dinosaurs in A's hand (0 on the
   battlefield), Memnite still 7/7 and
   `assertType("Memnite", CardType.CREATURE, SubType.DINOSAUR)`.
