# Voltaic Key: {1}, {T}: Untap target artifact.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedVoltaicKeyTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, `execute()`,
and asserts unchanged life `assertLife(playerA, 20)` / `assertLife(playerB, 20)`.
Everything happens on turn 1 (A's turn). Use player-specific
`waitStackResolved(1, step, player)`. Never move, tap, untap, or edit permanents,
mana, or the stack directly after setup; tapped starting permanents come only
from `addCard(Zone.BATTLEFIELD, player, name, 1, true)` at setup.

## Card facts (pinned source)

Voltaic Key is a {1} noncreature artifact with ONE activated (non-mana) ability:
costs `{1}` (generic) and `{T}`, target is `TargetArtifactPermanent` (an artifact
permanent of ANY controller, including the Key itself), effect untaps it. The
ability uses the stack. Activate it with the prefix `"{1}, {T}:"` (XMage's own
tests use the prefix `"{1},"` for this card); never `"Voltaic Key"` as a prefix:

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}:", "Sol Ring");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
```

For unavailable activations use the six-argument
`checkPlayableAbility("description", 1, PhaseStep.POSTCOMBAT_MAIN, playerX, "{1}, {T}:", false)`,
never an illegal activation command.

## Mana and auto-payment pitfalls

The {1} is auto-paid. Auto-payment may tap ANY untapped mana source, including
an artifact you meant to keep untapped, so control the sources exactly:
pre-produce mana with `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}", 1)`
(Sol Ring) or `"{T}: Add {R}"` (Mountain) before activating the Key, so the
cost is paid from the pool. Put `Upwelling` on A's battlefield when a test
asserts the pool after a step change. Mana abilities: `{T}: Add {C}{C}` is Sol
Ring's exact prefix, `{T}: Add {R}` a Mountain's. Assert pools with
`assertManaPool(playerA, ManaType.COLORLESS, n)` (import `mage.constants.ManaType`).

## Methods

1. `untapsTappedArtifactForOneGeneric`: A has Voltaic Key, Sol Ring, Upwelling,
   no lands. Activate Sol Ring's mana ability (pool C2, Ring tapped), activate the
   Key targeting "Sol Ring" (pays {1} from the pool), resolve, then activate Sol
   Ring's mana ability again. Assert Key tapped, Sol Ring tapped (by its second
   activation), colorless pool exactly 3 (2 - 1 + 2), no other mana. Between
   the Key's resolution and Ring's second activation add
   `checkPermanentTapped("ring untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring", false, 1)`.
2. `untapsOpponentsArtifact`: A has Key and a Mountain; B has Darksteel Relic
   added TAPPED at setup (`addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic", 1, true)`).
   Pre-produce {R}, activate the Key targeting "Darksteel Relic", resolve.
   Assert Relic untapped and still controlled by B (`assertPermanentCount(playerB, "Darksteel Relic", 1)`),
   Key tapped, Mountain tapped, B's pool empty.
3. `nonartifactPermanentsAreNotLegalTargets`: A has Key, Mountain, tapped Grizzly
   Bears; B has tapped Darksteel Relic and an Island. Prove the target restriction
   read-only with `runCode("targets", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {...})`
   (THREE lambda parameters): find the Key permanent
   (`currentGame.getBattlefield().getAllActivePermanents()` filtered by name),
   take its ability whose `getRule()` starts with `"{1}, {T}:"` from
   `permanent.getAbilities()`, and assert with `Target.canTarget(UUID playerId, UUID id, Ability source, Game game)`
   on `ability.getTargets().get(0)` (playerId = playerA.getId()) that Grizzly
   Bears and the Mountain are NOT targetable while Darksteel Relic (B's) and the
   Key itself ARE. Then activate normally targeting "Darksteel Relic" and assert
   it untapped while Grizzly Bears remains tapped. Do not try to activate with an
   illegal target.
4. `untappedArtifactIsLegalTargetAndCostsStillPaid`: A has Key, Mountain, and an
   UNTAPPED Darksteel Relic. Pre-produce {R}, activate targeting the untapped
   Relic, resolve: no error, Relic untapped, Key tapped, Mountain tapped, pool 0.
5. `tappedKeyCannotActivateAgain`: A has Key, three Mountains, tapped Darksteel
   Relic. Activate once targeting the Relic (pre-produce {R} first), resolve; then
   with two untapped Mountains still available check the ability is unplayable
   in POSTCOMBAT_MAIN. Assert exactly one Mountain tapped and Key tapped.
6. `keyCannotActivateWithoutMana`: A has Key and tapped Darksteel Relic but NO
   mana source. Check unplayable in PRECOMBAT_MAIN; assert Key untapped, Relic
   still tapped.
7. `opponentCannotActivateYourKey`: A has Key and tapped Relic; B has two
   Mountains. Check `playerB` cannot play `"{1}, {T}:"`; Key untapped.
8. `pithingNeedleStopsKey`: A has Key, tapped Darksteel Relic, two Mountains,
   Pithing Needle in hand. Pre-produce {R} with `activateManaAbility`, then
   `setChoice(playerA, "Voltaic Key")`, `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle")`,
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. In POSTCOMBAT_MAIN,
   with one Mountain still untapped, check the Key's ability unplayable. Assert
   Needle on battlefield, Key untapped, Relic still tapped.

Summoning sickness never applies (noncreature artifact).
