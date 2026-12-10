Extend `org.mage.test.serverside.base.CardTestPlayerBase`, exactly as metadata
specifies. Use JUnit 4. Each required manifest method must execute a real game
and assert all its semantic tags. The SDK supplies pinned harness signatures;
you have no file/tools permissions. Do not modify the pinned engine, cards,
or harness, create fake replacements, or mutate game state to force results.

## Exact replacement, not casting cost or trigger

Mox costs {0}. Put it in the caster's hand and cast with no mana sources.
The normal spell is on the stack until resolution. If it would enter, only its
entering controller's hand is eligible: a real land card, not a nonland, not a
battlefield land, not an opponent's hand card. XMage first checks `canPay`, then
asks `chooseUse`, then chooses the land. Chosen land is discarded with
`player.discard(card, false, source, game)` and entry proceeds; refusal,
unpayability, or canceled target choice prevents entry and moves Mox into its
OWNER'S graveyard. This is applied every time it would enter, not only on cast,
and cannot be countered with Stifle. There is no additional casting cost.

For successful entry, queue `setChoice(playerA, true)` and then
`setChoice(playerA, "Forest")` (or the exact sole intended land). Strict choices
must be consumed in actual resolution order. For refusal with a payable land,
queue boolean false and no target choice. For empty/nonland/foreign-only hand,
do not queue boolean or target choices: canPay is false so no prompt occurs.
Check cast legality with `checkPlayableAbility(..., "Cast Mox Diamond", true)`
before casting an unpayable Mox. Assert no Mox on battlefield, exactly one Mox
in owner graveyard, and unchanged hand land/nonland counts. For paid scenarios
assert Mox untapped, exactly selected land in graveyard, and any second land
remaining in hand. Forest, Taiga, and Tree of Tales independently test basic,
nonbasic, and artifact-land eligibility.

For Counterspell, B has two Islands and Counterspell; A has Mox and Forest.
Cast Mox without an automatic stack-resolution wait, then have B cast
Counterspell targeting `"Mox Diamond"`, resolve, and assert Forest still in A's
hand and Mox in A's graveyard. Do not queue any discard choices: entry never
occurs. Use a real response command, not manual stack removal.

For five mana tests, put Upwelling on the battlefield to retain mana. Cast Mox
with a chosen Forest discard, resolve, queue a color-name string (`"White"`,
`"Blue"`, `"Black"`, `"Red"`, `"Green"`), and activate using prefix `{T}: Add`.
Assert exactly one chosen mana, zero other five mana types, Mox tapped, no Mox
in graveyard, and Forest discarded. A newly entered noncreature may tap despite
summoning sickness. For tap-once, activate once then check the same ability
unplayable; do not submit a second illegal activation.

For every flicker test, use Ghostly Flicker with `"Mox Diamond^Island"` targets.
Use three separate Islands and preproduce {U}{U}{U} before casting to prevent
auto-payment using Mox. Initial Mox must be CAST from hand, not initialized on
battlefield. For paid-again, choose Forest at first entry and Mountain at the
second. For refused return, choose false at the second payable prompt. For
unpayable return, start with only one hand land and queue no second prompt.
Assert two discarded lands only for paid-again; otherwise assert retained
second land or absence of another payment, plus Mox in owner graveyard.

Paid flicker must prove fresh state, not merely presence: after initial entry
activate Mox for green (Upwelling retains that mana), and use a preexisting real
Coretapper's `Sacrifice Coretapper: Put two charge counters on target artifact`
ability targeting Mox. Resolve, check Mox tapped with two CHARGE counters before
flicker, then assert returned Mox untapped with zero CHARGE counters. Coretapper
really goes to graveyard. Use CounterType.CHARGE, not P1P1.

For borrowed entry, use Acquire: put Mox in B's library, Acquire in A's hand,
and five Islands on A battlefield. Cast Acquire targeting playerB, select
`"Mox Diamond"` from B library. A (entering controller) makes the discard choice
and selects A's Forest. B's hand land is not touched. Assert Mox controlled by A,
no Mox permanent for B, A's selected land in A graveyard. To additionally prove
ownership in the paid case, destroy Mox with B's real Naturalize funded by B's
separate Forests and assert Mox in B graveyard. In the refused case A has no
land in hand (battlefield Islands cannot pay), so no choice prompt; Acquire
resolves with Mox in B graveyard, not A graveyard.

For Pithing Needle, resolve it from hand naming `"Mox Diamond"` using separately
prepaid mana; then cast/pay Mox and activate its mana ability. Needle never
prohibits a mana ability. For animation, cast/pay Mox, then cast Karn's Touch
targeting it using two separate Islands and fully resolve. A new 0/0 creature
would die to state-based actions: put real Glorious Anthem on the battlefield
BEFORE animation, so Mox is 1/1 and survives. Check `{T}: Add` unplayable during
the entry turn without haste; assert Mox still present, untapped, zero mana.
Do not use Karn, Silver Golem without a toughness boost: that also kills a
mana-value-zero animated Mox, invalidating a sickness test.

For no ETB trigger/Stifle, B has an Island and Stifle. Cast/pay Mox, fully
resolve, then check `"Cast Stifle"` unavailable while no unrelated triggered
ability is pending. Assert Mox entered and Forest discarded before this check.
For Bello, initialize the real commander creature Bello on battlefield, then
cast/pay Mox and activate for green immediately. Check Mox remains a noncreature
with `assertNotType("Mox Diamond", CardType.CREATURE)` after execute.
Bello's minimum mana value four excludes this zero-cost artifact. No extra
combat-damage draw or haste assertion can substitute for that type check.

## Pinned harness APIs and imports

Imports: `mage.constants.Zone`, `PhaseStep`, `ManaType`, `CardType`;
`mage.counters.CounterType`; `org.junit.Test`; exact base above.

```java
addCard(Zone zone, TestPlayer player, String name, int count);
castSpell(int turn, PhaseStep step, TestPlayer player, String name);
castSpell(int turn, PhaseStep step, TestPlayer player, String name, boolean wait);
castSpell(int turn, PhaseStep step, TestPlayer player, String name, String target);
castSpell(int turn, PhaseStep step, TestPlayer player, String name, Player target);
activateManaAbility(int turn, PhaseStep step, TestPlayer player, String prefix);
activateAbility(int turn, PhaseStep step, TestPlayer player, String prefix, String... targets);
waitStackResolved(int turn, PhaseStep step, TestPlayer player);
setChoice(TestPlayer player, boolean choice);
setChoice(TestPlayer player, String choice);
checkPlayableAbility(String label, int turn, PhaseStep step, TestPlayer player,
                     String abilityStartText, Boolean playable);
checkPermanentCounters(String label, int turn, PhaseStep step, TestPlayer observer,
                       String name, CounterType type, Integer count);
checkPermanentTapped(String label, int turn, PhaseStep step, TestPlayer observer,
                     String name, Boolean tapped, Integer count);
assertManaPool(Player player, ManaType color, int amount);
assertPermanentCount(Player player, String name, int count);
assertTappedCount(String name, boolean tapped, int count);
assertHandCount(Player player, String name, int count);
assertGraveyardCount(Player player, String name, int count);
assertCounterCount(Player player, String name, CounterType type, int count);
assertNotType(String name, CardType type);
```

Use strict choose mode, player-specific waits, stop at turn 1 POSTCOMBAT_MAIN,
then execute. Upwelling prevents mana draining on phase changes. Color-name
strings are valid ONLY for setChoice; assertions use ManaType enums including
COLORLESS. Never assertTappedCount after Mox was sent to graveyard: the harness
throws when the named permanent is absent. No extra @Test helpers beyond the
exact manifest methods.
