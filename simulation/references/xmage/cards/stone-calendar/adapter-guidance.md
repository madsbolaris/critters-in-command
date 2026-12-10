# Stone Calendar verification

Implement all 28 immutable manifest methods with strict choice mode, actual
XMage actions, and exact payment/zone/type assertions. No rule-state mutation,
custom effects, skipped actions, or relaxed expectations. Calendar affects ALL
spells cast by its current controller, including instants on an opponent's turn.
It optionally reduces generic cost by zero or one; colors and explicit {C}
are not generic. It does not change printed cost/mana value, produce mana,
consume a land play, or tap to grant its permission.

Extend metadata's `CardTestCommanderDuelBase`. In a public no-argument constructor,
call `super()` and set both protected `deckNameA` and `deckNameB` to
`"RB Aggro.dck"` before inherited player setup, removing the default commander.
This is the existing harness setup pattern. Use real `Zone.COMMAND` registration
for the artifact commander scenario. Other fixtures start at 40 life.
Import `org.mage.test.player.TestPlayer` if a helper needs it.

## Actual optional choices and costs

The pinned `SpellsCostReductionControllerEffect` uses a numeric STRING choice
`"0"` or `"1"` (not a boolean). Queue the actual selection for each real spell
with remaining generic cost. No prompt is made if the current generic amount
is already zero; strict mode must detect unwanted leftover queued choices.
Two copies each offer their own choice only while generic cost remains. For
partial use, choose zero for one and one for the other. If replacement ordering
requires a real additional choice, use the pinned option rather than disabling
strict mode. Foundry Inspector's reduction is mandatory, not an optional choice.

Use exact funding and assert exact taps/pools after actual casting:
Thran Dynamo {4} costs three after choosing one, four after choosing zero.
Sol Ring becomes genuinely free without any funding mana. Lotus Petal stays
free with no prompt. Exploration {G} remains one green with no prompt. Etherium
Sculptor {1}{U} becomes {U}. Reality Smasher {4}{C} becomes {3}{C}, not four
arbitrary green mana; use one Wastes plus three Forests for actual payment.
Grizzly Bears {1}{G} becomes {G}; Fervor {2}{R} becomes {1}{R}.

Negative playability checks require a genuine positive control for the SAME
exact cast prefix and enough generic but wrong colored mana. Do not pass
negative assertions through misspelled card names or an exhausted mana pool.
Use real mana activation/untap actions to establish the positive control.
Keep mana checks in the same phase before the pool empties.

Nature's Lore requires actual library Forest selection/shuffle and resulting
battlefield evidence. For the off-turn instant, cast actual Naturalize against
B's artifact during B's main phase with a real green source and choice one.
No blanket own-turn condition applies to the discount.

## Lifecycle and timing

Use funded Twiddle, Boomerang, Naturalize, and Flicker. The tapped artifact's
static still works. To test ability loss, animate Calendar with real March of
the Machines (its printed mana value is five), then resolve real Humble and
verify its 0/1 state and lost discount before the effect expires. Do not mutate
abilities or creature types. Fund Humble without mana artifacts that March
would turn into 0/0 creatures.

When source removal is followed by negative free-cast checks, all mana used to
fund removal must be spent/tapped and the pool empty, or a one-mana Sol Ring can
be genuinely playable without a discount. Confirm source zones and before-loss
positive controls. Record the actual zone-change counter before a real Flicker
and assert it increases afterward. One returning Calendar restores one optional
discount, not accumulated grants.

For control transfer, A owns Calendar and B casts actual Confiscate on B's turn
with six Islands. B can then choose one to cast Sol Ring free; A cannot cast its
own Sol Ring free on turn 3. Use read-only owner/controller checks after real
resolution. Cross-player same-phase callbacks may run before the other player's
commands; use a later phase when appropriate.

A first Calendar is really cast for {5}, with no self-discount from hand/stack.
A second Calendar with one resolved source costs four after a one choice.
Use actual held-stack cast/Counterspell to prove a countered Calendar grants
nothing. Read abilities by their battlefield zone; the permanent can retain
its default `ActivatedAbility` casting entry in `Zone.HAND`.

For tax, actually register Hope of Ghirapur as an artifact commander. Its first
{1} cast is free after choosing one. Return it to command through a real bounce
or destruction and Commander replacement choice. The next {1}+{2} taxed cost
becomes {2} with one optional discount, not zero. Assert exact payments and
source/commander zones; never manufacture tax counters.

The callback is `void run(String info, Player player, Game game)`.
Use `PhaseStep.BEGIN_COMBAT`, not `COMBAT_BEGIN`; execute checks before the
stopping phase. Every manifest method must execute independently.
