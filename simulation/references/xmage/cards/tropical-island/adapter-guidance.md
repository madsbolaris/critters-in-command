Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Tropical Island is a NONBASIC Land - Forest Island. It has two distinct mana abilities,
`{T}: Add {G}` and `{T}: Add {U}`, sharing one tap state, not an any-color menu.
Do not set a color choice for either ability. Each produces exactly ONE mana.
Use Upwelling to preserve mana and strict choices. For the green and blue tests
assert the chosen pool equals one and every other pool equals zero.
After green activation, BOTH green and blue abilities must be unplayable until
untapped. Use the opponent's real Twiddle paid with an Island, boolean true,
then activate the blue ability and assert one green plus one blue.
For Pithing Needle playerA pre-produces black with its separate Swamp
(NOT an Island: activateManaAbility taps the first permanent whose
ability text matches, and Tropical Island can also add blue), casts
Needle on its own main phase naming Tropical Island, resolves it, then performs the
green/Twiddle/blue sequence. Needle excludes both abilities because they are mana.
For land-play put Tropical Island in hand and use real playLand; it enters untapped and
can produce mana that turn without life payment.
For types inspect the actual battlefield Permanent via the harness/currentGame:
assert both SubType.FOREST and SubType.ISLAND, CardType.LAND, not CREATURE,
and no SuperType.BASIC. Use the exact XMage API signatures from local sources.
Assert unchanged controller life 20 and player-specific stack waits.
