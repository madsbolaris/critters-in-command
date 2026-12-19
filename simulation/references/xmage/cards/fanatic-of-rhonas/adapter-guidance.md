# Fanatic of Rhonas: {1}{G} creature — Snake Druid 1/4. "{T}: Add {G}. Ferocious — {T}: Add {G}{G}{G}{G}. Activate only if you control a creature with power 4 or greater. Eternalize {2}{G}{G}"

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedFanaticOfRhonasTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`setStopAt(1, PhaseStep.END_TURN)` (method 6: `setStopAt(2,
PhaseStep.END_TURN)`; method 7: `setStopAt(3, PhaseStep.END_TURN)`), and `execute()`. Never move, tap, untap, or edit
permanents, mana, life, or the stack directly after setup. Player A's turn
is 1; player B's turn is 2. Do not clear player B's library.

## Setup facts

Permanents added with `addCard(Zone.BATTLEFIELD, ...)` are not summoning
sick on turn 1. Eternalize is activated from A's graveyard as in the pinned
`EternalizeTest`:

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

The Ferocious mana ability is activated explicitly with
`activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "<ability text>")`
using the start of that ability's rule text as XMage renders it (it may
carry the "Ferocious" ability word prefix; check the pinned
`ActivateIfConditionManaAbility`/`AbilityWord` rendering), followed in the
same step by the `castSpell` it pays for. Plain "{T}: Add {G}" payments may be
left to automatic payment when Fanatic is the only green source.

Card facts: "Grizzly Bears" {1}{G} 2/2; "Ravenous Baloth" {2}{G}{G} green
Beast 4/4 (its sacrifice ability is never used); "Hill Giant" {3}{R} 3/3;
"Forest"; "Wastes" ("{T}: Add {C}").

## Methods

1. `tapsForGreen`: A battlefield: Fanatic of Rhonas, 1 Wastes; A hand:
   Grizzly Bears. Cast Grizzly Bears (Fanatic pays {G}, Wastes {1}) and
   wait. Assert `assertPermanentCount(playerA, "Grizzly Bears", 1)`,
   `assertTapped("Fanatic of Rhonas", true)`, `assertTapped("Wastes",
   true)`.
2. `ferociousAddsFourGreen`: A battlefield: Fanatic of Rhonas, Ravenous
   Baloth (no lands); A hand: Ravenous Baloth. Activate Ferocious, cast the
   Baloth from hand, wait. Assert `assertPermanentCount(playerA, "Ravenous
   Baloth", 2)`, `assertTapped("Fanatic of Rhonas", true)`.
3. `ferociousNeedsYourPowerFourCreature`: A battlefield: Fanatic of Rhonas,
   Hill Giant (power 3; no lands); B battlefield: Ravenous Baloth; A hand:
   Ravenous Baloth. `checkPlayableAbility("no ferocious", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Ravenous Baloth", false)` (only
   {G} is available). Assert `assertHandCount(playerA, "Ravenous Baloth",
   1)`, `assertTapped("Fanatic of Rhonas", false)`.
4. `eternalizeCreatesA44BlackZombieCopy`: A graveyard: Fanatic of Rhonas; A
   battlefield: 2 Forest, 2 Wastes. Eternalize and wait. Assert
   `assertPermanentCount(playerA, "Fanatic of Rhonas", 1)`,
   `assertPowerToughness(playerA, "Fanatic of Rhonas", 4, 4)`,
   `assertExileCount(playerA, "Fanatic of Rhonas", 1)`,
   `assertGraveyardCount(playerA, "Fanatic of Rhonas", 0)`,
   `assertTappedCount("Forest", true, 2)`, `assertTappedCount("Wastes",
   true, 2)`; and on `getPermanent("Fanatic of Rhonas", playerA)`: it is a
   token (`instanceof PermanentToken`), `getColor(currentGame)` is black only
   (`isBlack()` true, `isGreen()` false), it has subtypes Snake, Druid, and
   Zombie (`hasSubtype(SubType.X, currentGame)`), and `getManaValue()` is 0.
5. `eternalizeNeedsTwoGreen`: A graveyard: Fanatic of Rhonas; A battlefield:
   1 Forest, 3 Wastes. `checkPlayableAbility("one green", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize", false)`. Assert
   `assertGraveyardCount(playerA, "Fanatic of Rhonas", 1)`,
   `assertPermanentCount(playerA, "Fanatic of Rhonas", 0)`.
6. `eternalizeOnlyAsASorcery`: A graveyard: Fanatic of Rhonas; A
   battlefield: 2 Forest, 2 Wastes. Do not eternalize.
   `checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA,
   "Eternalize", false)`, `checkPlayableAbility("main", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize", true)`,
   `checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Eternalize", false)`. Stop at turn 2 END_TURN. Assert
   `assertGraveyardCount(playerA, "Fanatic of Rhonas", 1)`.
7. `eternalizedTokenEnablesFerocious`: A graveyard: Fanatic of Rhonas; A
   battlefield: 2 Forest, 2 Wastes; A hand: Ravenous Baloth. Eternalize on
   turn 1 (the four lands pay) and wait. On turn 3 (A's next turn; the token
   is no longer summoning sick, A draws from the default library), activate
   the token's Ferocious mana ability in `PhaseStep.PRECOMBAT_MAIN` (the
   token itself is a creature with power 4) and cast Ravenous Baloth in the
   same step, wait. `setStopAt(3, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Ravenous Baloth", 1)`,
   `assertTapped("Fanatic of Rhonas", true)`, `assertTappedCount("Forest",
   false, 2)`, `assertTappedCount("Wastes", false, 2)`.
