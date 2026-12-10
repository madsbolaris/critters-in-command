# Foundry Inspector verification

Implement all 24 immutable manifest methods using real XMage actions, strict
choice mode, and exact payments/zone/type assertions. No rule-state mutation,
fake effects, skipped actions, or weaker expectations. The mandatory discount
is exactly one GENERIC mana for spells cast by the source's current controller
whose actual spell is an artifact, including artifact creatures. Colored and
explicit colorless symbols are not generic. Printed cost and mana value do not
change. The source neither produces mana nor taps to grant the discount.

Extend the supplied `CardTestCommanderDuelBase`. Its default deck has a commander:
in a public no-argument constructor call `super()` and set both protected
`deckNameA` and `deckNameB` to `"RB Aggro.dck"` before inherited player setup.
This is the existing test-harness setup pattern, not runtime rule mutation.
Register an actual commander using `addCard(Zone.COMMAND, playerA, ...)` for the
commander-tax case. Ordinary fixtures start at 40 life. Use
`org.mage.test.player.TestPlayer` if helpers name that type.

## Payment evidence

Fixture funding lands are not played or counted as tested spells. Give exactly
the required mana where possible, cast the actual spell, and assert exactly
which funding lands tapped and zero leftover pool. No Upwelling unless a test
explicitly needs to preserve mana. Source Inspector is never automatically a
mana source. Do not use a second Etherium Sculptor or other accidental reducer
in fixtures; the colored test's Sculptor only joins after paying for itself.

Thran Dynamo costs four printed mana but is cast for three with one source, two
with two. Sol Ring is genuinely cast free with no available mana. Lotus Petal
stays free and does not produce mana merely by entering. Myr Retriever is an
artifact creature with printed cost two, so one source leaves one generic.
Etherium Sculptor costs {1}{U}, so one source leaves {U}.

Negative playability checks must have a valid positive control for the same
exact ability prefix, normally `"Cast <card>"`, so spelling cannot fabricate a
pass. For colored-unavailable, preproduce one green from a Forest, keep the
Island unavailable until a real untap (or use a different main phase), and prove
the source cannot substitute generic reduction for blue. Resolve actual mana
changes before checking. Do not issue an illegal cast.

For the nonartifact cases, prove the original generic cost actually remains,
not merely that unchanged colored-only Boomerang still costs {U}{U}. Grizzly
Bears {1}{G}, Fervor {2}{R}, and Nature's Lore {1}{G} provide generic evidence.
Nature's Lore requires actual library selection and shuffle.

## Source lifecycle and cast timing

Use funded Twiddle, Humble, Boomerang, Naturalize, and Flicker. Twiddle's tap
target is the creature Inspector, and its optional effect uses a boolean choice
if requested. Humble gives 0/1 and removes the static discount until end of turn;
check after resolution but before expiration. Read source abilities only in
their actual battlefield zone: a permanent can still list its default
`ActivatedAbility` casting entry in `Zone.HAND`.

After removal, mana used to fund that spell must be tapped/drained so it cannot
make a one-mana Sol Ring falsely appear free. Give separate adequate funding
for the removal and use before/after playability plus real source-zone evidence.
When testing source reentry, record and compare its zone-change counter in
read-only callbacks, cast a real Flicker, and prove the returned single source
still discounts by one, not two.

For control transfer, cast actual Control Magic with B on B's own turn using
four Islands. A owns the source throughout. Check B's ownership/controller and
free Sol Ring on turn 2; check A loses its free cast on turn 3. No synthetic
controller setter. In same-phase cross-player cases callbacks can fire before
the other player receives priority: use a later phase for resolved control.

Cast the first Inspector for its actual {3} with no prior source. A second
Inspector with one already resolved costs {2}. For the countered-source case,
keep Inspector on the real stack (`castSpell(..., false)`), let B resolve a
funded Counterspell, and prove no source reaches the battlefield.

For commander tax, use an artifact legendary creature such as Hope of Ghirapur
in the actual command zone. Its first {1} cast is free with Inspector. Return it
to command through a real removal/bounce and the real Commander replacement
choice. The second cast's {1}+{2} total is reduced to {2}, not free. Pay exactly
two and assert the real commander and source zones. Do not fake command-zone
identity or tax counters.

The pinned callback is `void run(String info, Player player, Game game)`.
Use `PhaseStep.BEGIN_COMBAT`, not `COMBAT_BEGIN`. Checks must execute before
the stopping phase. Every method must execute and assert independently.
