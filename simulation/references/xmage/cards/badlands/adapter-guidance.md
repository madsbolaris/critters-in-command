Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Badlands is a NONBASIC Land - Swamp Mountain. It has two distinct mana abilities,
`{T}: Add {B}` and `{T}: Add {R}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the black and red tests
assert the chosen pool equals one and every other pool equals zero.
After black activation, BOTH black and red abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the red ability and assert one black plus one red.
For Pithing Needle playerA pre-produces blue with its separate Island, casts
Needle on its own main phase naming Badlands, resolves it, then performs the
black/Twiddle/red sequence. Needle excludes both abilities because they are mana.
For land-play put Badlands in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.SWAMP and SubType.MOUNTAIN, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
