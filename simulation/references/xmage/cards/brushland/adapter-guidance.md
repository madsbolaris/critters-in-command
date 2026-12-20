# Brushland: complete live mana behavior

Implement all 22 manifest methods as independent JUnit 4 tests extending the
metadata-selected CardTestPlayerBase. The pinned source has three separate
mana abilities: `{T}: Add {C}`, `{T}: Add {G}`, and `{T}: Add {W}`. Green and white
each additionally deal one damage to the source's controller in that same
mana-ability resolution. This is NOT a life payment or a triggered ability.
There is no color-choice menu. Use these exact distinct activation prefixes.

For normal fixtures add exactly one source to playerA's battlefield, set both
players to 20 life, enable strict choice mode, act in turn-1 PRECOMBAT_MAIN and
stop at BEGIN_COMBAT. The mana pool drains on that transition: check it with
scheduled `checkManaPool` during PRECOMBAT_MAIN, or include Upwelling and
assertManaPool with Player and ManaType afterward. Assert exactly one requested
mana and zero other colors from this source, tapped state, and both life totals.
Any helper-produced mana must be explicitly included in expected pools.
Use player-specific waitStackResolved for real spells, never global waits.
No direct tap, mana, damage, counter, ability, or stack mutations; no ignored
tests or exception swallowing. Read-only runCode observations are permitted.
Each required method must execute and prove all its semantic tags.

Ordinary colorless leaves life 20; white or green leaves life 19. Mana and damage
resolve immediately with an empty stack. In the immediate test schedule a
read-only runCode after white activation observing playerA life 19, white mana 1,
and `game.getStack().isEmpty()`. There is no separately counterable damage
trigger. Don't invent an illegal Stifle target or put the ability on the stack.

For tapped-source, first produce colorless mana normally. Then check all
three prefixes unavailable with the six-argument checkPlayableAbility, and
assert only the original colorless mana, tapped source, and no damage.
For nonmana tap, cast Twiddle using a separate Island, targeting an initially
untapped source, setChoice(caster,true), wait; all pools from the source remain
zero and life stays 20. For ordinary repeated colored activation, produce white,
cast a funded Twiddle to untap with caster's true choice, wait, produce green;
preserve pools using Upwelling and assert white 1, green 1, life 18.

For wrong controller, schedule all three negative checkPlayableAbility calls
for playerB with the source solely under A's control. Don't queue illegal
activation commands. Assert source untapped and neither player's pools or life
changed. Don't add other B mana sources sharing the tested prefixes.

For Needle, add Pithing Needle to A's hand and a separate Plains for its cost.
Explicitly activate that Plains with `{T}: Add {W}` BEFORE casting Needle;
otherwise automatic payment can tap the tested source for Needle's generic
cost and invalidate the fixture.
Name Brushland using setChoice(playerA,"Brushland"), resolve it,
then activate colorless, white and green with two real funded Twiddle untaps.
Use separate Islands to fund each Twiddle and Upwelling to retain pools.
Assert exactly C1/W1/G1 from the source, life 18, source tapped, and Needle in
play. Needle specifically exempts all three mana abilities. Do not initialize
Needle on the battlefield without its genuine naming choice.

For life-payment prohibition, B has Angel of Jubilation. Activate white normally,
assert W1 and A life 19: its prohibition does not prevent damage. Angel's
white color does not interact with the source's colorless damage source.
For each prevention method, A has Urza's Armor. Activate the named colored
mode, assert its mana and tapped source but A life still 20. The damage is
preventable; do not substitute life loss or pay-life effects.

One-life uses Platinum Angel on A's battlefield and setLife(playerA,1), then
the white mode; assert zero life, W1, and A still in the game.
IMPORTANT: pinned setLife(playerA,0) is not a reliable zero-life fixture.
To establish zero use Platinum Angel, start at one life, and activate a
separate Mana Confluence for BLUE using its full `{T}, Pay 1 life: Add`
prefix and setChoice(playerA,"Blue"). Check the actual life is zero before
activating the source. Zero-life white then leaves -1 and produces W1/U1;
zero-life colorless leaves zero and produces C1/U1. Preserve pools or inspect
them in-phase. For negative-life, do the same zero fixture, activate white to -1,
fund Twiddle from a separate Island to untap the source, then activate
colorless. Assert life remains -1, pools W1/C1/U1, and the source tapped.
Platinum Angel remains present throughout, preventing state-based loss.
No source mode has a pay-life cost, even at negative life.

For animated sickness put the source in HAND, Nature's Revolt on battlefield,
playLand turn 1, then check all three modes unavailable. Assert untapped
Creature Land, source retained, life 20, no mana. Its newly controlled creature
status matters; a source present since setup is NOT a valid sickness fixture.
For haste add A's Fervor to that setup, play the source, activate green
immediately, assert G1, life 19, Creature Land and tapped state.

For removed abilities use a ready battlefield source plus Nature's Revolt.
B funds and casts Humble on that source with two Plains. Resolve, check all
three modes unavailable; assert source remains a 0/1 Creature Land, untapped,
life 20 and no A mana. Never mutate the source's ability collection.
For reentry add A's Fervor and two separate Plains to fund Momentary Blink.
First resolve B's Humble as above and check no mana ability. Then Blink the
source using A's separate lands, wait, and activate restored white mana.
Read-only capture of source UUID/zone-change counter before and afterward
must establish a new object; Fervor grants haste to the returned animated land.
Assert restored white mode, W1, life 19 and tapped returned source.

For departure produce white, with Upwelling already present, then B casts
Stone Rain funded by three Mountains targeting the source. Resolve, assert
source in A's graveyard and absent from battlefield, A life 19, retained W1.
A has no other mana sources, so all three prefixes are now unavailable.
Do not assert tapped count on the absent source.

For opponent ownership put the source on B's battlefield, owned by B.
A casts Annex using four separate Islands, targeting the source; wait.
Use read-only runCode to assert B owner and A controller before activating
green. Assert G1 to A, A life 19, B life 20, source tapped under A and still
owned by B. A real persistent control effect is required: don't directly
change controller fields. Annex remains attached because the source stays.

Use only SDK-supplied exact pinned API signatures. `getPermanent` harness
overloads take name then Player; Game.getPermanent takes UUID. Mana assertions
take Player and ManaType, not UUID or String. Optional.orElseThrow requires a
supplier under the pinned Java 8 target. Do not change the engine or harness.
