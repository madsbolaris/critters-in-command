Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Plateau is a NONBASIC Land - Plains Mountain. It has two distinct mana abilities,
`{T}: Add {W}` and `{T}: Add {R}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the white and red tests
assert the chosen pool equals one and every other pool equals zero.
After white activation, BOTH white and red abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the red ability and assert one white plus one red.
For Pithing Needle playerA pre-produces blue with its separate Island, casts
Needle on its own main phase naming Plateau, resolves it, then performs the
white/Twiddle/red sequence. Needle excludes both abilities because they are mana.
For land-play put Plateau in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.PLAINS and SubType.MOUNTAIN, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
