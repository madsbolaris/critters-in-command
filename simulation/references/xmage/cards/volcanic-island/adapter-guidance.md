Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Volcanic Island is a NONBASIC Land - Island Mountain. It has two distinct mana abilities,
`{T}: Add {U}` and `{T}: Add {R}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the blue and red tests
assert the chosen pool equals one and every other pool equals zero.
After blue activation, BOTH blue and red abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the red ability and assert one blue plus one red.
For Pithing Needle playerA pre-produces black with its separate Swamp
(NOT an Island: activateManaAbility taps the first permanent whose
ability text matches, and Volcanic Island can also add blue), casts
Needle on its own main phase naming Volcanic Island, resolves it, then performs the
blue/Twiddle/red sequence. Needle excludes both abilities because they are mana.
For land-play put Volcanic Island in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.ISLAND and SubType.MOUNTAIN, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
