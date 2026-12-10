Extend `org.mage.test.serverside.base.CardTestPlayerBase` with normal JUnit 4
in the metadata's test package. Use only the exact pinned XMage checkout.
Implement every manifest method as an independently executing behavioral test.
Do not replace legal-block, mana, or sickness observations with card-text checks.
This bundle intentionally has no adapter or live result yet: do not invent a
passing result or register the card before all required live scenarios pass.

Mana tests
----------

Start the five color cases with a ready Birds of Paradise on the battlefield.
Activate its `{T}: Add one mana of any color` ability and queue exactly the
chosen color with the pinned harness's `setChoice` API. Use Upwelling when
assertions happen after the mana-producing step. Assert the bird is tapped,
the chosen pool has exactly one mana, and each of the other five pools,
including Colorless, has zero. The ability resolves immediately without using
the stack. Do not use the bird to pay for any setup spell.

Use separate basic lands to fund setup spells. For the summoning-sick case,
cast the bird from hand during turn 1, wait for that spell to resolve, and
check its mana ability is unplayable. Assert the bird is untapped and no mana
was produced. An initially added battlefield creature is not a substitute for
a freshly cast creature. On its controller's next turn (turn 3 in a duel),
the same bird must be able to activate and produce one Green.

For haste, cast the bird, then equip Lightning Greaves already on the
battlefield. The freshly cast bird can now activate for Blue. Shroud from the
Greaves does not stop a nontargeting mana ability. For haste removal, use
Humble, which does not target through Greaves' shroud: instead use a freshly
cast bird with Fervor already on its controller's battlefield, then resolve
Humble before checking activation. Verify the pinned layer/timestamp ordering
by resolving Fervor first and Humble later; Humble removes the bird's abilities
until end of turn. Assert no mana from the bird and no available mana ability.
Do not try to activate an absent ability in strict choose mode.

The tapped case produces Red once, then checks the second activation is
unplayable and that the pool still contains exactly one Red. For Pithing
Needle, name Birds of Paradise, resolve Needle, then activate a ready bird for
Green: Needle does not prohibit mana abilities.

Combat tests
------------

Birds has printed power zero. Give the attacking bird Giant Growth before
combat, funded entirely by other lands. This makes unblocked damage observable
(3 damage, with no other modifiers). An untapped ordinary creature such as
Grizzly Bears cannot block it; a flying creature such as Suntail Hawk and a
reach creature such as Giant Spider can. For legal blocks, assert the
defending player did not take the bird's damage and assert the appropriate
blocker damage/death or survivor state. For illegal blocks, schedule a read-only
`runCode("check blocking", turn, PhaseStep.DECLARE_BLOCKERS, defendingPlayer,
(info, player, game) -> { ... })` assertion. Find the candidate blocker from
`game.getBattlefield().getAllActivePermanents()` by name, and assert
`game.getCombat().getGroups().get(0).canBlock(blocker, game)` is false.
This exact pattern exists in the pinned `TravelersCloakTest`. Do not queue an
illegal mandatory block under strict choose mode or catch an expected error
as a substitute for combat. Execute without that block and assert the damage.
The attacking bird must have been controlled
since its controller's turn began.

For removed source abilities, resolve Humble on the attacking bird before
casting Giant Growth. Humble removes flying and the mana ability and sets base
power/toughness to 0/1. Grizzly Bears can now block; assert no player damage
from that attack and that mana activation was unavailable before attacking.
Giant Growth must follow Humble so the attacker has observable power.

Also test the opposite direction: cast a bird during its controller's turn
and block an opponent's Suntail Hawk on the next turn. The bird is still
summoning sick but its intrinsic flying permits the block. The bird can
likewise block an ordinary attacker despite being a flyer. Assert no damage
to its controller and the correct combat outcome (an unmodified 0/1 bird
normally dies to either attacker). For removed-bird-blocker, Humble the bird
before an opposing Suntail Hawk attacks; it cannot block and its controller
takes 1. For removed-blocker-reach, Humble an opposing Giant Spider before
the pumped bird attacks: the spider loses reach, cannot block the bird, and
the defending player takes 3. Do not also remove the attacking bird's flying.

For the tapped-bird-blocker case, activate the bird for mana during the
opponent's precombat main phase, then have the opponent attack with Suntail
Hawk. Even though the bird still has flying, it is tapped and cannot block.
Assert tapped, the chosen mana, and the defending player's combat life loss.

Zone departure and return
-------------------------

Produce mana from a ready bird, preserve it with Upwelling, and remove the bird
with an opponent's Lightning Bolt before combat. Assert the mana remains,
the bird is in the graveyard and absent from the battlefield, and an opposing
Suntail Hawk deals 1 to the bird's former controller. A departed source must
not contribute a blocker or grant flying to a different ordinary creature.

For return, put a bird on the battlefield ready, then use Momentary Blink,
funded by other lands, during its controller's turn. Resolve both exile and
return. The returned bird is a new object with its printed flying restored
but cannot pay its tap-symbol cost that turn. Assert the unavailable mana
ability and untapped source. On the opponent's next turn, it can block
Suntail Hawk while still summoning sick.

Harness discipline
------------------

The generator has no filesystem tools. The following are EXACT signatures
from the pinned CardTestPlayerAPIImpl; do not invent alternatives:

```java
void assertManaPool(Player player, ManaType color, int amount);
void assertLife(Player player, int life);
void assertPowerToughness(Player player, String cardName, int power, int toughness);
void assertAbility(Player player, String cardName, Ability ability, boolean mustHave);
void assertTappedCount(String cardName, boolean tapped, int count);
void checkPT(String label, int turn, PhaseStep step, TestPlayer player, String cardName, Integer power, Integer toughness);
void checkPlayableAbility(String label, int turn, PhaseStep step, TestPlayer player, String prefix, Boolean expected);
void attack(int turn, TestPlayer attackingPlayer, String attacker, TestPlayer defendingPlayer);
void block(int turn, TestPlayer defendingPlayer, String blocker, String attacker);
Permanent getPermanent(String cardName, Player player);
void runCode(String label, int turn, PhaseStep step, TestPlayer player, CardTestCodePayload payload);
```

ATTACK and BLOCK take NO PhaseStep argument. Use `attack(1, playerA,
"Birds of Paradise", playerB)` and `block(1, playerB, "Giant Spider",
"Birds of Paradise")`. Never attack(int, PhaseStep, ...) or
block(int, PhaseStep, ...).
assertPowerToughness and assertAbility take PLAYER FIRST, card name second.
getPermanent takes CARD NAME FIRST, Player second. assertManaPool takes
Player, NOT UUID; pass playerA, not playerA.getId(). If using a mana assertion
helper, declare its player argument as mage.players.Player, not UUID, and
its color argument as mage.constants.ManaType, not String.
Import mage.constants.ManaType, mage.players.Player and only actual used types.
Use `assertAbility(playerA, "Birds of Paradise", FlyingAbility.getInstance(), true)`
where a read-only ability assertion is useful, IN ADDITION to the required
combat observations.
Budget every setup spell's mana: casting Birds and Giant Growth in one turn
needs two separate Forests. Humble needs two mana including White; an
opponent's two Plains can fund it without consuming the bird's controller's
Forest. Humble CANNOT target a Greaves-equipped bird through shroud; the
haste-removal scenario therefore uses Fervor, not Greaves.

Enable strict choose mode for successful actions. Use
`checkPlayableAbility(description, turn, step, player, abilityPrefix, expected)`
for negative mana cases; the API takes six arguments. Use player-scoped
`waitStackResolved(turn, step, player)`. Useful assertions include
`assertManaPool(playerA, ManaType.GREEN, 1)`,
`assertTappedCount("Birds of Paradise", true, 1)`, `assertLife`,
`assertPermanentCount`, and `assertGraveyardCount`.
Use actual combat commands and observable life/permanent/graveyard results.
Schedule mana observations in a step where the pool is preserved or inspect
at the activation step. Each method must execute and independently establish
all its semantic tags; no ignored tests, exception swallowing, or fabricated
game-state mutations.
