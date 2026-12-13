# Boseiju, Who Endures: legendary land. "{T}: Add {G}." Channel — "{1}{G}, Discard Boseiju, Who Endures: Destroy target artifact, enchantment, or nonbasic land an opponent controls. That player may search their library for a land card with a basic land type, put it onto the battlefield, then shuffle. This ability costs {1} less to activate for each legendary creature you control."

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBoseijuWhoEnduresTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1,
PhaseStep.END_TURN)` and `execute()`. Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. Boseiju, Who Endures is in A's hand for every method
except `tapsForGreen`. The channel ability is activated from the hand with
`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "<i>Channel</i>
&mdash; {1}{G}", "<target name>")`: the ability's rule text (what
`TestPlayer.hasAbilityTargetNameOrAlias` matches with `startsWith`) begins with
the ability word formatted by `CardUtil.italicizeWithEmDash` — verify the exact
prefix against the pinned checkout. Then `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)`. Use the same prefix for
`checkPlayableAbility`.

The "That player may search" question is asked of the **target's controller,
player B**: answer with `setChoice(playerB, true)` or `setChoice(playerB,
false)` (the pinned `TestPlayer.chooseUse` reads the choices queue). If true,
B then picks the library card as a target: `addTarget(playerB, "<card
name>")`. Call `removeAllCardsFromLibrary(playerB)` during setup in methods
that search and add B's library cards explicitly.

Card facts: "Sol Ring" (artifact), "Darksteel Relic" (indestructible
artifact), "Stomping Ground" (nonbasic land, Mountain Forest), "Forest" and
"Mountain" (basic lands), "Grizzly Bears" (nonlegendary 2/2 creature, {1}{G}),
"Isamaru, Hound of Konda" and "Thalia, Guardian of Thraben" (legendary
creatures). The discard is a cost: Boseiju goes to A's graveyard.

## Methods

1. `destroysArtifactOpponentDeclinesSearch`: A battlefield: 2 Forest. B
   battlefield: Sol Ring. B library: Forest (after removing all). Channel
   targeting "Sol Ring"; `setChoice(playerB, false)`. Assert Sol Ring in B's
   graveyard (B permanent count 0 for Sol Ring), Boseiju in A's graveyard, B's
   library count 1, B has 0 Forest on the battlefield.
2. `destroysNonbasicLandOpponentSearches`: A battlefield: 2 Forest. B
   battlefield: Stomping Ground. B library: Forest, Grizzly Bears. Channel
   targeting "Stomping Ground"; `setChoice(playerB, true)`, `addTarget(playerB,
   "Forest")`. Assert Stomping Ground in B's graveyard, B has 1 Forest on the
   battlefield and it is untapped, B's library count 1, Boseiju in A's
   graveyard.
3. `noChannelWithoutLegalTarget`: A battlefield: 2 Forest, Sol Ring (A's own
   artifact). B battlefield: Forest, Grizzly Bears (a basic land and a
   creature). `checkPlayableAbility("no target", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "<channel prefix>", false)`. Assert Boseiju still in A's hand, Sol
   Ring still on A's battlefield.
4. `legendaryCreatureReducesCost`: A battlefield: 1 Forest, Isamaru, Hound of
   Konda. B battlefield: Sol Ring. Channel targeting "Sol Ring" (it costs only
   {G}); `setChoice(playerB, false)`. Assert Sol Ring in B's graveyard, Boseiju
   in A's graveyard, Forest tapped.
5. `coloredCostNotReduced`: A battlefield: 1 Mountain, Isamaru, Hound of Konda,
   Thalia, Guardian of Thraben. B battlefield: Sol Ring. Two legendary
   creatures would reduce {1}, but {G} remains and A has no green source:
   `checkPlayableAbility("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "<channel prefix>", false)`. Assert Boseiju still in A's hand, Sol Ring on
   B's battlefield.
6. `nonlegendaryCreatureDoesNotReduce`: A battlefield: 1 Forest, Grizzly Bears.
   B battlefield: Sol Ring. `{1}{G}` is not affordable with one Forest:
   `checkPlayableAbility("not reduced", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "<channel prefix>", false)`. Assert Boseiju in A's hand, Sol Ring on B's
   battlefield.
7. `indestructibleTargetSearchStillOffered`: A battlefield: 2 Forest. B
   battlefield: Darksteel Relic. B library: Forest. Channel targeting "Darksteel
   Relic"; `setChoice(playerB, true)`, `addTarget(playerB, "Forest")`. Assert
   Darksteel Relic still on B's battlefield, B has 1 Forest on the battlefield,
   B's library count 0, Boseiju in A's graveyard.
8. `tapsForGreen`: A battlefield: Boseiju, Who Endures and 1 Mountain; A hand:
   Grizzly Bears. `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly
   Bears")`, `waitStackResolved`. Assert Grizzly Bears on A's battlefield and
   Boseiju tapped (its {G} paid the green).
