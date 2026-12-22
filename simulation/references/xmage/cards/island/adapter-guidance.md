Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Island is a basic Land - Island, not a creature. Its ability prefix is
`{T}: Add {U}`. Each activation adds exactly ONE blue mana and no other color.
Use Upwelling in mana assertions and strict choices in every test.
For Twiddle, its controller chooses boolean true to untap a tapped Island.
Twiddle costs {U}: fund it with a separate Birds of Paradise's
`{T}: Add one mana of any color` and a real Blue choice; do not auto-pay with
Island.
For Pithing Needle, playerA pre-produces white from a separate Plains, then
casts Needle on playerA's main phase naming Island, and only then activates
Island. Pithing Needle is a sorcery-speed artifact, not an instant.
The funding land is never an Island: XMage taps the first permanent whose
ability text matches, so it must not share `{T}: Add {U}` (it adds {W}).
For the new-land test put Island in hand and use the real `playLand` command.
Assert mana using `assertManaPool(playerA, ManaType.BLUE, 1)` (2 after retap),
plus tapped count, unchanged life 20, and zero other colors.
Use player-specific stack waits and stop at turn 1 POSTCOMBAT_MAIN.
Derived mechanically from Plains's proven bundle by
`simulation/copilot/generate_basic_land_bundles.py`.
