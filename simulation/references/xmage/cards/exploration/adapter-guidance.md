# Exploration live verification

Implement every immutable manifest case as its own JUnit method. Exercise the
real pinned XMage static permission, land-play actions, spell resolution, and
continuous source lifecycle. Do not edit expected rules, mutate game internals,
write custom card/effect classes, or compensate for failures by skipping actions.
Use strict choice mode and deterministic fixtures. Each negative check needs
positive controls or actual land-play evidence; never issue an illegal land
action to prove it is illegal.

Import `org.mage.test.serverside.base.CardTestPlayerBase` and, if a helper uses
the `TestPlayer` type, `org.mage.test.player.TestPlayer`. The combat-start enum
is `PhaseStep.BEGIN_COMBAT`, not `COMBAT_BEGIN`.

## Land checks and scheduling

The real inherited harness method is:

```java
checkPlayableAbility(String checkName, int turnNum, PhaseStep step,
                     TestPlayer player, String abilityStartText, Boolean mustHave)
```

Use the actual land-play text prefix from the pinned harness/card ability (not
an invented activation text). Keep enough distinguishable lands in hand to
check the next play after successfully playing the allowed ones. Assert exact
battlefield and hand counts, not only an unavailability boolean. Keep checks
before the stopping phase. Queue actions in a phase in their execution order,
or use later phases after removal/stealing spells have resolved.

Turn numbers alternate A/B in the ordinary two-player game; A's second own turn
is turn 3, not turn 2. A source controlled by B does not grant A permission.
Exploration is a nonlegendary enchantment, not a land, activated ability, trigger,
or mana ability. Its static permission does not use the stack. Mana value is one.
Precombat and postcombat mains share the same usage count.
`Permanent.getAbilities(game)` also exposes the card's default casting ability,
which is an `ActivatedAbility` in `Zone.HAND`. Do not falsely require every
listed ability to be nonactivated. Require no activated or mana ability in
`Zone.BATTLEFIELD`, and check the printed static permission and empty stack.

Fixtures may put printed cards on the battlefield before the game. Allocate
separate funding lands for removal, flicker, theft, and recast spells; count
these separately from the tested land plays. Use real `playLand` for every
tested consumed play. For the mid-main casting case, the first newly played
Forest must fund the actual {G} spell; no source is on the battlefield before it
resolves. Source entry is never itself a land play.

## Pending-stack cases

Check playability during a real queued spell or nonmana ability before its
resolution, then prove playability returns afterward. Use `castSpell`'s actual
hold-stack scheduling and the pinned harness's matching activation machinery,
or a read-only `runCode` callback at the genuine response point. Do not fabricate
a stack object or rely on a phase when the stack has already resolved. A
mana ability is not a valid nonmana-stack fixture. Assert the real stack is
nonempty inside the pending callback. The callback signature is
`void run(String info, Player player, Game game)`.

A usable nonmana fixture is Prodigal Sorcerer with a real Fervor granting haste.
Its tap ability can be selected by the unique prefix `"{T}: "` when it is the
only tap-ability permanent available (keep the test Forests in hand). Do not
guess a full source-substituted rule string; the engine may retain `{this}`.
Target player B and assert one actual damage, a tapped Sorcerer, and the pending
ability before waiting for its resolution.

## Source lifecycle

Use actual funded Boomerang, Naturalize, Flicker, Confiscate, and Counterspell.
Flicker targets a nontoken permanent and immediately returns it under its owner's
control; Ghostly Flicker cannot target an unanimated Exploration. In the flicker
case, record and compare the source's actual zone-change identity in read-only
callbacks if the pinned API exposes it. The source must genuinely leave and
return, and no third land becomes legal after two were already played.

For ability-loss cases, Opalescence animates the other non-Aura Exploration
before a real Humble removes its abilities. Check the resolved 0/1 creature
state and loss of the land permission after resolution, before Humble expires.
No direct `setAbilitiesRemoved` or equivalent fixture mutation.

For theft, A owns the source, B resolves Confiscate on it during A's turn, and
the allowance follows B while A's already-used count stays intact. In the return
case, A plays both allowed lands before theft and destroys the real aura before
a later same-turn main-phase check. Regaining control cannot refund land plays.
Use actual controller and owner assertions via read-only callbacks.
When B casts Confiscate during A's precombat main, put A's transferred-controller
callback in `BEGIN_COMBAT`, not A's earlier same-phase priority queue. Put
Naturalize and returned-control checks in postcombat main after resolution.
Otherwise the callback may run before B ever receives priority to cast the aura.

For recast, prove second-land unavailability while the bounced source is absent,
then cast it again with independently funded green mana. It restores the limit
to two, not two more land plays. A real second land becomes legal but a third
does not.

For Nature's Lore, place a selectable Forest in the actual library plus filler
cards. Use real target selection and shuffle, then play two lands from hand.
Funding lands are fixtures, not consumed plays. A search puts a land onto the
battlefield and does not spend either permitted hand land play.

Never use a vacuous name mismatch to prove zone, timing, or third-play rejection.
The same tested land must be genuinely playable under its positive control.
Assert no unsolicited mana, tapping, or stack object for the static permission.
