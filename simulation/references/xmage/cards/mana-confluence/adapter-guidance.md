Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Mana Confluence is a land with `{T}, Pay 1 life: Add one mana of any color`.
The life loss is a COST, not damage and not a triggered ability like City of
Brass. Twiddle tapping it therefore does NOT cost life or produce mana.
Use prefix `{T}, Pay 1 life`, strict choices, Upwelling, and the color name
choice ("White", "Blue", "Black", "Red", "Green"). Each normal activation
leaves life exactly 19 and exactly one mana of the chosen color.
For already tapped use the opponent's Twiddle funded with its Island, boolean
true, then checkPlayableAbility false; assert source still tapped, life 20 and
all mana zero. The separate non-mana-tap scenario asserts the same untouched life.
For exact-life and zero-life scenarios start with a real Platinum Angel on
playerA's battlefield so state-based loss does not stop the scheduled test.
setLife(playerA, 1) must allow activation leaving zero life and one green mana.
For zero-life DO NOT use setLife(playerA, 0): this does not establish zero life
in this harness. Start at one life with Platinum Angel and Upwelling, activate
Confluence for green once in PRECOMBAT_MAIN to pay down to ZERO life, verify it
using checkLife, then have playerB cast Twiddle in BEGIN_COMBAT with boolean
true to untap Confluence. In POSTCOMBAT_MAIN checkPlayableAbility must be false.
Assert life zero, Confluence untapped, and green pool still exactly ONE (the
first valid activation). A failed second activation must add no extra mana.
For Pithing Needle, playerA pre-produces blue from a separate Island, casts
Needle in its own main phase naming Mana Confluence, resolves it, then activates
Confluence. Do not accidentally pay for Needle with Confluence.
Assert all unrelated colors zero, exact life, and the source tapped on success.
Use player-specific stack waits.
Use `assertManaPool(playerA, ManaType.GREEN, 1)` (ManaType enum, never a String),
and six arguments to checkPlayableAbility in this exact order:
description, turn, phase, player, ability prefix, expected boolean.
