# Monster Manual // Zoological Study: adventurer card. Monster Manual {3}{G} Artifact — Book, "{1}{G}, {T}: You may put a creature card from your hand onto the battlefield." Adventure: Zoological Study {2}{G} Sorcery — Adventure, "Mill five cards, then return a creature card milled this way to your hand."

Use this exact header, JUnit 4, and all 12 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedMonsterManualTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, a `setStopAt(...)`, and `execute()`.
Never move, tap, untap, or edit permanents, mana, life, the library, or the
stack directly after setup. No `runCode`. Every choice is an explicit
`setChoice`; never rely on AI defaults.

## Faces and names (read first)

Add the card with `addCard(zone, playerA, "Monster Manual")` (never add
"Zoological Study" as a card). In hand it has two cast abilities: `"Cast
Monster Manual"` and `"Cast Zoological Study"` (prefix strings for
`checkPlayableAbility`). Cast the adventure with `castSpell(t,
PhaseStep.PRECOMBAT_MAIN, playerA, "Zoological Study")`; cast the artifact
with `castSpell(t, PhaseStep.PRECOMBAT_MAIN, playerA, "Monster Manual")`
(from hand or, after the adventure, from exile). Zones always report the card
as "Monster Manual": `assertExileCount(playerA, "Monster Manual", n)`,
`assertGraveyardCount(playerA, "Monster Manual", n)`,
`assertPermanentCount(playerA, "Monster Manual", n)`.

The activated ability's playable prefix is `"{1}{G}, {T}: You may put"`;
activate with `activateAbility(t, step, playerA, "{1}{G}, {T}: You may put")`.
Its pinned `PutCardFromHandOntoBattlefieldEffect` asks `chooseUse` first
(`setChoice(playerA, true)` / `setChoice(playerA, false)`), then, only after
yes, a `TargetCardInHand` (creature cards) answered with
`setChoice(playerA, "<card name>")`.

The card-local `ZoologicalStudyEffect` mills five (fewer if the library is
smaller); with exactly one milled creature card it returns it with NO choice
(queue nothing); with two or more it calls `player.choose(..., TargetCard)`,
answered with `setChoice(playerA, "<creature name>")`. Library order is not
asserted anywhere: every library below is either fully milled or all one card
name.

Setup facts: player A's turns are 1 and 3, B's is 2 (no draw for A on turn 1).
"Forest" pays {G}; "Wastes" pays {C}; "Island" pays {U}. "Grizzly Bears"
{1}{G} 2/2, "Silvercoat Lion" {1}{W} 2/2 creature cards; "Sol Ring" {1}
artifact; "Counterspell" {U}{U}.

## Methods

1. `adventureReturnsTheOnlyMilledCreature`: A battlefield 3 Forest; hand
   Monster Manual; library 4 "Island" + 1 "Grizzly Bears". Cast Zoological
   Study; stop at `(1, PhaseStep.END_TURN)`. Assert hand Grizzly Bears 1,
   graveyard Island 4, graveyard Grizzly Bears 0, exile Monster Manual 1,
   graveyard Monster Manual 0, hand Monster Manual 0, library count 0
   (`assertLibraryCount(playerA, 0)` if available, else
   `assertEquals(0, currentGame.getPlayer(playerA.getId()).getLibrary().size())`).
2. `adventureMillsExactlyFive`: 3 Forest; hand Monster Manual; library 7
   "Island". Cast Zoological Study; stop turn 1 END_TURN. Assert graveyard
   Island 5, library size 2, hand count `assertHandCount(playerA, 0)`, exile
   Monster Manual 1.
3. `adventureReturnsTheChosenOfTwoMilledCreatures`: 3 Forest; hand Monster
   Manual; library 3 "Island", 1 "Grizzly Bears", 1 "Silvercoat Lion". Cast
   Zoological Study and `setChoice(playerA, "Silvercoat Lion")`. Stop turn 1
   END_TURN. Assert hand Silvercoat Lion 1, hand Grizzly Bears 0, graveyard
   Grizzly Bears 1, graveyard Island 3, exile Monster Manual 1.
4. `adventureMillsAShortLibrary`: 3 Forest; hand Monster Manual; library 1
   "Island", 1 "Grizzly Bears". Cast Zoological Study; stop turn 1 END_TURN.
   Assert hand Grizzly Bears 1, graveyard Island 1, library size 0, exile
   Monster Manual 1.
5. `adventureIsSorcerySpeed`: 5 Forest; hand Monster Manual, Grizzly Bears;
   library 5 "Island". `checkPlayableAbility` "Cast Zoological Study": false
   at `(1, PhaseStep.BEGIN_COMBAT)`; in postcombat main cast Grizzly Bears
   (`castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears")`), then
   in the same step (A holds priority with Bears on the stack) check false,
   `waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN)`, then check true; check
   false for playerA at `(2, PhaseStep.PRECOMBAT_MAIN)` (B's turn). Never cast
   the adventure. Stop at `(2, PhaseStep.END_TURN)`. Assert Grizzly Bears
   permanent 1, hand Monster Manual 1, graveyard Island 0, exile Monster
   Manual 0.
6. `manualIsCastFromExileAfterTheAdventure`: 7 Forest; hand Monster Manual;
   library 4 "Island" + 1 "Grizzly Bears". Cast Zoological Study,
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`, check "Cast Zoological
   Study" false and "Cast Monster Manual" true, then cast Monster Manual. Stop
   turn 1 END_TURN. Assert Monster Manual permanent 1, exile Monster Manual 0,
   hand Grizzly Bears 1, `assertTappedCount("Forest", true, 7)`.
7. `counteredAdventureGoesToGraveyard`: A 7 Forest; hand Monster Manual;
   library 5 "Island". B battlefield 2 "Island", hand "Counterspell". Cast
   Zoological Study, then `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB,
   "Counterspell", "Zoological Study")`; after `waitStackResolved(1,
   PhaseStep.PRECOMBAT_MAIN)` check "Cast Monster Manual" false and "Cast
   Zoological Study" false. Stop turn 1 END_TURN. Assert graveyard Monster
   Manual 1, exile Monster Manual 0, graveyard Island 0 (for playerA), library
   size 5, B's graveyard Counterspell 1.
8. `manualCastFromHandHasNoAdventureOnTheBattlefield`: 7 Forest; hand Monster
   Manual; library 5 "Island". Cast Monster Manual, `waitStackResolved`, check
   "Cast Zoological Study" false. Stop turn 1 END_TURN. Assert Monster Manual
   permanent 1, graveyard Island 0, exile Monster Manual 0.
9. `putChosenCreatureFromHand`: battlefield Monster Manual, 2 Forest; hand
   Grizzly Bears, Silvercoat Lion, Sol Ring. Activate in precombat main;
   `setChoice(playerA, true)`; `setChoice(playerA, "Silvercoat Lion")`. Stop
   turn 1 END_TURN. Assert Silvercoat Lion permanent 1,
   `assertTapped("Silvercoat Lion", false)`, hand Grizzly Bears 1, hand Sol
   Ring 1, Sol Ring permanent 0, `assertTapped("Monster Manual", true)`.
10. `putDeclinedKeepsCostsPaid`: battlefield Monster Manual, 4 Forest; hand
    Grizzly Bears. Activate; `setChoice(playerA, false)`; after
    `waitStackResolved` check `"{1}{G}, {T}: You may put"` false. Stop turn 1
    END_TURN. Assert hand Grizzly Bears 1, Grizzly Bears permanent 0,
    `assertTapped("Monster Manual", true)`, `assertTappedCount("Forest", true,
    2)`.
11. `putAtInstantSpeedOnOpponentsTurn`: battlefield Monster Manual, 2 Forest;
    hand Grizzly Bears. Check `"{1}{G}, {T}: You may put"` true at `(1,
    PhaseStep.BEGIN_COMBAT)` (do not activate on turn 1). Activate at `(2,
    PhaseStep.PRECOMBAT_MAIN)` (B's turn); `setChoice(playerA, true)`;
    `setChoice(playerA, "Grizzly Bears")`. Stop at `(2, PhaseStep.END_TURN)`.
    Assert Grizzly Bears permanent 1 (controlled by A), hand Grizzly Bears 0,
    `assertTapped("Monster Manual", true)`.
12. `putNeedsGreenMana`: battlefield Monster Manual, 2 Wastes; hand a second
    Monster Manual, Forest, Grizzly Bears. Check `"{1}{G}, {T}: You may put"`
    false at turn 1 precombat main (no green; the hand copy has no usable
    ability); then `playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest")`,
    `waitStackResolved`, check it true. Never activate. Stop turn 1 END_TURN.
    Assert hand Grizzly Bears 1, Monster Manual permanent 1, hand Monster
    Manual 1, `assertTapped("Monster Manual", false)`.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
plus `static org.junit.Assert.assertEquals` if you use the library-size form.
