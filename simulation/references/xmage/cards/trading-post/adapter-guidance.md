# Trading Post: {4} artifact. {1}, {T}, Discard a card: You gain 4 life. {1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token. {1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard to your hand. {1}, {T}, Sacrifice an artifact: Draw a card.

Use this exact header, JUnit 4, and exactly the 13 required manifest methods.
Do NOT generate `returnIgnoresOpponentGraveyard`: it is in the manifest's
`waived_scenarios` (trackerless waiver, Matthew, Dec 20, 2026), and
`check_results.py` fails the run if a waived method appears in the report.
See "Waived method" below for why.

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTradingPostTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, ...; life starts at 20. Put Trading Post on A's
battlefield with `addCard(Zone.BATTLEFIELD, playerA, "Trading Post")`. Pay
each {1} with one Island (`addCard(Zone.BATTLEFIELD, playerA, "Island")`),
never with Trading Post. "Grizzly Bears" is a {1}{G} 2/2 creature, "Memnite"
a {0} 1/1 artifact creature, "Sol Ring" a {1} artifact, "Ornithopter" a {0}
0/2 artifact creature, "Island" a land. The four abilities start with
`{1}, {T}, Discard a card`, `{1}, {T}, Pay 1 life`, `{1}, {T}, Sacrifice a
creature`, and `{1}, {T}, Sacrifice an artifact`; use those prefixes for
`activateAbility` and `checkPlayableAbility`. In XMage the discard and sacrifice costs are
CHOICES, not targets: pick them with `setChoice(playerA, "<card name>")`
right after `activateAbility`. Only the return mode's graveyard card is a
TARGET: `addTarget(playerA, "Sol Ring")` (put the `addTarget` before the
`setChoice`; XMage picks the target first, then pays the sacrifice). Do not assert hand counts in methods
that reach turn 3. Stop every method at turn 1 END_TURN unless stated.

## Methods

1. `discardGainsFourLife`: A battlefield Trading Post, Island; A hand
   Grizzly Bears. Activate the discard mode turn 1 precombat main, choosing
   Grizzly Bears. Assert A life 24, Grizzly Bears in A's graveyard, hand
   count 0, Trading Post tapped.
2. `discardUnavailableWithEmptyHand`: A battlefield Trading Post, Island; no
   hand. Check the discard mode is NOT playable turn 1 precombat main
   (`checkPlayableAbility(..., "{1}, {T}, Discard", false)`). Assert A life 20.
3. `payLifeCreatesGoat`: A battlefield Trading Post, Island. Activate the
   pay-life mode. Assert A life 19, permanent count of "Goat Token" 1.
4. `goatTokenCharacteristics`: as 3. Assert `assertPowerToughness(playerA,
   "Goat Token", 0, 1)`, type CREATURE only (`assertType(playerA, "Goat
   Token", CardType.CREATURE, true)`; not ARTIFACT, not ENCHANTMENT), subtype
   GOAT, color white (`assertColor(playerA, "Goat Token", "W", true)` and
   not "U", "B", "R", "G").
5. `sacrificeCreatureReturnsArtifact`: A battlefield Trading Post, Island,
   Grizzly Bears; A graveyard Sol Ring (`addCard(Zone.GRAVEYARD, ...)`).
   Activate the creature mode targeting Sol Ring, sacrificing Grizzly Bears.
   Assert Sol Ring in A's hand, Grizzly Bears in A's graveyard.
6. `returnUnavailableWithoutArtifactCard`: as 5 but A's graveyard holds only
   a Grizzly Bears card (a non-artifact card) and a second Grizzly Bears is on
   the battlefield. Check the creature mode is NOT playable. Assert Grizzly
   Bears permanent count 1.
7. (waived, do NOT generate) `returnIgnoresOpponentGraveyard`; see below.
8. `returnUnavailableWithoutCreature`: A battlefield Trading Post, Island; A
   graveyard Sol Ring; B battlefield Grizzly Bears. Check the creature mode
   is NOT playable (an opponent's creature cannot be sacrificed).
9. `sacrificeCreatureChoiceIsHonored`: A battlefield Trading Post, Island,
   Grizzly Bears, Memnite; A graveyard Sol Ring. Activate the creature mode
   choosing Memnite as the sacrifice and Sol Ring as the target. Assert
   Memnite in A's graveyard, Grizzly Bears permanent count 1, Sol Ring in
   hand. (A graveyard Memnite is also a returnable artifact card; target Sol
   Ring explicitly.)
10. `sacrificeArtifactDrawsCard`: A battlefield Trading Post, Island,
    Ornithopter; A library has cards. Activate the artifact mode choosing
    Ornithopter. Assert Ornithopter in A's graveyard, A hand count 1,
    Trading Post permanent count 1.
11. `sacrificeArtifactCanSacrificeItself`: A battlefield Trading Post,
    Island only. Activate the artifact mode choosing Trading Post. Assert
    Trading Post in A's graveyard, hand count 1.
12. `sacrificeArtifactIgnoresOpponentArtifacts`: A battlefield Trading Post,
    Island, Ornithopter; B battlefield Sol Ring. Activate the artifact mode
    choosing Ornithopter (an artifact creature counts as an artifact).
    Assert Sol Ring permanent count 1 for B and Ornithopter in A's graveyard.
13. `unavailableWithoutMana`: A battlefield Trading Post, Grizzly Bears; A
    hand Grizzly Bears; no lands. Check every mode prefix is NOT playable.
14. `tapCostAllowsOneActivationPerTurn`: A battlefield Trading Post, 2
    Island. Activate the pay-life mode once turn 1 precombat main; check a
    second pay-life activation is NOT playable. Assert A life 19, Goat Token
    permanent count 1.

## Waived method (do not generate)

`returnIgnoresOpponentGraveyard` stays in the manifest's `waived_scenarios`
with its full semantics. The correct expectation is unchanged and documented
here: as 6, but the only artifact card is Sol Ring in B's graveyard; the
creature mode must NOT be playable, because the oracle says "return target
artifact card from your graveyard". Pinned XMage diverges: TradingPost uses
`TargetCardInGraveyard` with `FILTER_CARD_ARTIFACT_FROM_YOUR_GRAVEYARD`, a
plain `FilterArtifactCard` with no owner predicate, and
`TargetCard.possibleTargets` walks every graveyard, so the opponent's Sol Ring
is a legal target and the mode is playable. No correct adapter can pass it on
the pinned engine; there is no upstream tracker. Never rewrite the expectation
to match XMage. Every other method's expectation stays exact.
