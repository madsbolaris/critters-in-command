# Akroma's Memorial: {7} legendary artifact. Creatures you control have flying, first strike, vigilance, trample, haste, and protection from black and from red.

Use this exact header, JUnit 4, and all 9 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedAkromasMemorialTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, ...; life starts at 20. Put the Memorial on A's
battlefield with `addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial")`
unless stated. Cards: "Grizzly Bears" {1}{G} 2/2 green creature; "Hill Giant"
{3}{R} 3/3 red creature; "Shatter" {1}{R} instant, destroy target
artifact; "Doom Blade" {1}{B} instant, destroy target nonblack creature;
"Pyroclasm" {1}{R} sorcery, 2 damage to each creature; "Wind Drake" {2}{U}
2/2 blue flyer; "Dusk Imp" {2}{B} 2/1 black flyer. Granted flying means only
flyers (or reach) can block A's creatures.

Keywords are checked with `assertAbility(player, "<name>", <Ability>, true/false)`
using `FlyingAbility.getInstance()`, `FirstStrikeAbility.getInstance()`,
`VigilanceAbility.getInstance()`, `TrampleAbility.getInstance()`,
`HasteAbility.getInstance()`. Do NOT assert protection with `assertAbility`
(a `ProtectionAbility` instance is not equal by value); protection is proven by
behavior in methods 7-9. Combat: `attack(turn, player, "<attacker>")` and
`block(turn, player, "<blocker>", "<attacker>")` in the declare-blockers step
the framework handles. Tapped state: `assertTapped("<name>", true/false)`.
Playability: `checkPlayableAbility("<check name>", turn, PhaseStep.<step>,
player, "Cast <card>", true/false)`.

## Methods

1. `creaturesYouControlHaveAllKeywords`: A battlefield Memorial, Grizzly
   Bears. Stop at turn 1 precombat main. Assert Bears have flying, first
   strike, vigilance, trample, and haste (all true).
2. `opponentCreaturesLackKeywords`: A battlefield Memorial; B battlefield
   Grizzly Bears. Assert B's Bears have none of the five keywords (all false).
3. `keywordsEndWhenMemorialLeaves`: A battlefield Memorial, Grizzly Bears, 2
   Mountain; A hand Shatter. Cast Shatter targeting the Memorial turn 1
   precombat main. Assert the Memorial is in A's graveyard and the Bears have
   none of the five keywords.
4. `hasteAttacksTheTurnItIsCast`: A battlefield Memorial, 2 Forest; A hand
   Grizzly Bears. Cast Bears turn 1 precombat main, attack with Bears turn 1.
   Stop at turn 1 end. Assert B life 18.
5. `vigilanceAttackerStaysUntapped`: A battlefield Memorial, Grizzly Bears.
   Attack with Bears turn 1. Stop at turn 1 end. Assert B life 18 and Bears
   untapped (`assertTapped("Grizzly Bears", false)`).
6. `firstStrikeAndTrampleAgainstBlocker`: A battlefield Memorial, Hill Giant;
   B battlefield Wind Drake. Attack with Hill Giant turn 1; B blocks it with
   Wind Drake (the Giant has flying from the Memorial, so only a flyer or reach
   creature can block it). Stop at turn 1 end. Assert Wind Drake in B's
   graveyard, B life 19 (3 first-strike damage: 2 lethal to the 2/2 Drake, 1
   tramples over), Hill Giant still on A's battlefield, and
   `assertDamageReceived(playerA, "Hill Giant", 0)` (the Drake died in the
   first-strike step and dealt no damage). The Giant is red but A controls it,
   so protection from red does not matter here.
7. `protectionFromBlackPreventsTargeting`: A battlefield Memorial, Grizzly
   Bears; B battlefield 2 Swamp; B hand Doom Blade. On turn 2 (B's turn)
   precombat main, check "Cast Doom Blade" is NOT playable for B (the only
   creature is A's protected Bears). Stop at turn 2 end. Assert Bears still on
   A's battlefield and Doom Blade still in B's hand.
8. `protectionFromBlackPreventsBlocking`: A battlefield Memorial, Grizzly
   Bears; B battlefield Dusk Imp (a black flyer, so flying is not what stops
   the block). Attack with Bears turn 1 and call `block(1, playerB, "Dusk
   Imp", "Grizzly Bears")`; XMage refuses the illegal declaration because the
   Bears have protection from black. Stop at turn 1 end. Assert B life 18 (the
   Bears were unblocked) and Dusk Imp still on B's battlefield.
9. `protectionFromRedPreventsDamage`: A battlefield Memorial, Grizzly Bears;
   B battlefield 2 Mountain, Grizzly Bears; B hand Pyroclasm. B casts
   Pyroclasm turn 2 precombat main. Stop at turn 2 end. Assert A's Grizzly
   Bears still on A's battlefield (damage from the red Pyroclasm prevented)
   and B's Grizzly Bears in B's graveyard.
