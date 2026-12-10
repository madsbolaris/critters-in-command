Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Mountain is a basic Land - Mountain, not a creature. Its ability prefix is
`{T}: Add {R}`. Each activation adds exactly ONE red mana and no other color.
Use Upwelling to preserve mana. Enable strict choices.
Twiddle untapping a tapped Mountain requires boolean true from its caster.
Fund it with the opponent's Island, not Mountain.
For Pithing Needle, playerA pre-produces blue from a separate Island, then
casts Needle on playerA's main phase naming Mountain before activating it.
For the new-land test put Mountain in hand and use the real `playLand` command.
Assert exact red pool amount, zero other colors, tapped count and unchanged
life 20. Use player-specific stack waits; stop at turn 1 POSTCOMBAT_MAIN.
