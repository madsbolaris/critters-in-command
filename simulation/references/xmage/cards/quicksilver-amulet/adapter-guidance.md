# Quicksilver Amulet: {4}, {T}: You may put a creature card from your hand onto the battlefield.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedQuicksilverAmuletTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, `execute()`,
and asserts unchanged life `assertLife(playerA, 20)` / `assertLife(playerB, 20)`.
Everything happens on turn 1 (A's turn). Use player-specific
`waitStackResolved(1, step, player)`. Never move, tap, or edit permanents,
cards, mana, or the stack directly after setup.

## Card facts (pinned source)

Quicksilver Amulet is a {4} noncreature artifact with ONE activated (non-mana)
ability: costs `{4}` (generic) and `{T}`, no target, effect
`PutCardFromHandOntoBattlefieldEffect(StaticFilters.FILTER_CARD_CREATURE_A)`.
It uses the stack. On resolution XMage ALWAYS asks the controller a yes/no
question first (`chooseUse`, "Put a creature card from your hand onto the
battlefield?"), even when no creature card is in hand; only after `true` does
it ask to choose a creature card in hand (`TargetCardInHand`). The card is put
onto the battlefield, not cast, untapped, under the activator's control.
Activate with the exact prefix `"{4}, {T}:"`:

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{4}, {T}:");
setChoice(playerA, true);               // "you may" yes/no
setChoice(playerA, "Llanowar Elves");   // card chosen from hand
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
```

Queue the card-name choice ONLY when a creature card is in hand: with no
eligible card the harness asks nothing after `true`, and an unused queued
choice fails strict mode. For declines queue only `setChoice(playerA, false)`.
For unavailable activations use the six-argument
`checkPlayableAbility("description", 1, PhaseStep.POSTCOMBAT_MAIN, playerX, "{4}, {T}:", false)`.
Pay the {4} with four (or more) Mountains on A's battlefield; with only
Mountains as sources auto-payment is unambiguous. Do not give A any other mana
source unless stated.

## Methods

1. `putsCreatureFromHandOntoBattlefield`: A has Amulet, 4 Mountains, Llanowar
   Elves in hand. Activate, true, choose Llanowar Elves, resolve. Assert Elves on
   A's battlefield (`assertPermanentCount(playerA, "Llanowar Elves", 1)`), hand
   count 0, Elves UNTAPPED (`assertTapped("Llanowar Elves", false)`), Amulet
   tapped, `assertTappedCount("Mountain", true, 4)`. Prove it is summoning sick
   and was not cast: `checkPlayableAbility("elves sick", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false)`
   and `assertGraveyardCount(playerA, 0)` plus no spell cast (stack empty after
   resolution; Elves' {G} cost was never paid: still exactly 4 Mountains tapped).
2. `putsExactlyOneChosenCreature`: hand has Llanowar Elves AND Hill Giant.
   Activate, true, choose Hill Giant. Assert Hill Giant on battlefield, Llanowar
   Elves still in hand (`assertHandCount(playerA, "Llanowar Elves", 1)`), hand
   count 1.
3. `declineLeavesCreatureInHand`: hand has Llanowar Elves. Activate, queue only
   `setChoice(playerA, false)`, resolve. Elves stays in hand, no Elves on
   battlefield, Amulet tapped and 4 Mountains tapped (costs stay paid).
4. `noncreatureCardsCannotBePut`: hand has Sol Ring and Glorious Anthem (no
   creature). The activation is still legal (no target). Activate, queue only
   `setChoice(playerA, true)`, resolve. Both cards remain in hand
   (`assertHandCount(playerA, 2)`), neither on battlefield, Amulet tapped.
5. `tappedAmuletCannotActivateAgain`: A has Amulet, 8 Mountains, Llanowar Elves
   and Hill Giant in hand. Activate once (true, choose Llanowar Elves), resolve,
   then with 4 Mountains still untapped check `"{4}, {T}:"` unplayable in
   POSTCOMBAT_MAIN. Hill Giant stays in hand; exactly 4 Mountains tapped.
6. `amuletNeedsFourMana`: A has Amulet, only 3 Mountains, Llanowar Elves in hand.
   Check unplayable; Amulet untapped, Elves in hand, no Mountain tapped.
7. `opponentCannotActivateYourAmulet`: A has Amulet; B has 4 Mountains and
   Llanowar Elves in hand. Check `playerB` cannot play `"{4}, {T}:"`; Amulet
   untapped, B's Elves still in B's hand.
8. `pithingNeedleStopsAmulet`: A has Amulet, 5 Mountains, Pithing Needle and
   Llanowar Elves in hand. Pre-produce {R} with
   `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1)`,
   `setChoice(playerA, "Quicksilver Amulet")`,
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle")`,
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. In POSTCOMBAT_MAIN,
   with 4 untapped Mountains, check `"{4}, {T}:"` unplayable. Needle on battlefield,
   Amulet untapped, Elves still in hand.

Summoning sickness never restricts the Amulet itself (noncreature artifact).
