Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Swamp is a basic Land - Swamp, not a creature. Its ability prefix is
`{T}: Add {B}`. Each activation adds exactly ONE black mana and no other color.
Use Upwelling in mana assertions and strict choices in every test.
For Twiddle, its controller chooses boolean true to untap a tapped Swamp.
Fund Twiddle with a separate Island; do not auto-pay with Swamp.
For Pithing Needle, playerA pre-produces blue from a separate Island, then
casts Needle on playerA's main phase naming Swamp, and only then activates
Swamp. Pithing Needle is a sorcery-speed artifact, not an instant.
The funding land is never a Swamp: XMage taps the first permanent whose
ability text matches, so it must not share `{T}: Add {B}` (it adds {U}).
For the new-land test put Swamp in hand and use the real `playLand` command.
Assert mana using `assertManaPool(playerA, ManaType.BLACK, 1)` (2 after retap),
plus tapped count, unchanged life 20, and zero other colors.
Use player-specific stack waits and stop at turn 1 POSTCOMBAT_MAIN.
Derived mechanically from Plains's proven bundle by
`simulation/copilot/generate_basic_land_bundles.py`.
