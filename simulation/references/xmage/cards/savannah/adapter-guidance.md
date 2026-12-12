Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Savannah is a NONBASIC Land - Forest Plains. It has two distinct mana abilities,
`{T}: Add {G}` and `{T}: Add {W}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the green and white tests
assert the chosen pool equals one and every other pool equals zero.
After green activation, BOTH green and white abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the white ability and assert one green plus one white.
For Pithing Needle playerA pre-produces blue with its separate Island, casts
Needle on its own main phase naming Savannah, resolves it, then performs the
green/Twiddle/white sequence. Needle excludes both abilities because they are mana.
For land-play put Savannah in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.FOREST and SubType.PLAINS, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
