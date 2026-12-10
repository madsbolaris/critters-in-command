Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Forest is a basic Land - Forest, not a creature. Its ability prefix is
`{T}: Add {G}`. Each activation adds exactly ONE green mana and no other color.
Use Upwelling in mana assertions and strict choices in every test.
For Twiddle, its controller chooses boolean true to untap a tapped Forest.
Fund Twiddle with the opponent's Island; do not auto-pay with Forest.
For Pithing Needle, playerA pre-produces blue from a separate Island, then
casts Needle on playerA's main phase naming Forest, and only then activates
Forest. Pithing Needle is a sorcery-speed artifact, not an instant.
For the new-land test put Forest in hand and use the real `playLand` command.
Assert mana using `assertManaPool(playerA, ManaType.GREEN, 1)` (2 after retap),
plus tapped count, unchanged life 20, and zero other colors.
Use player-specific stack waits and stop at turn 1 POSTCOMBAT_MAIN.
