Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Tundra is a NONBASIC Land - Plains Island. It has two distinct mana abilities,
`{T}: Add {W}` and `{T}: Add {U}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the white and blue tests
assert the chosen pool equals one and every other pool equals zero.
After white activation, BOTH white and blue abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the blue ability and assert one white plus one blue.
For Pithing Needle playerA pre-produces black with its separate Swamp
(NOT an Island: activateManaAbility taps the first permanent whose
ability text matches, and Tundra can also add blue), casts
Needle on its own main phase naming Tundra, resolves it, then performs the
white/Twiddle/blue sequence. Needle excludes both abilities because they are mana.
For land-play put Tundra in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.PLAINS and SubType.ISLAND, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
