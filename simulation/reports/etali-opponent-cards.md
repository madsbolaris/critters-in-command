# Etali opponent-card definitions (Dec 21, 2026)

Goal (Matthew, Dec 21, 2026): about 90% of Etali, Primal Conqueror's opponent hits had no
supported definition and stayed exiled. This work adds verified definitions for opponent
profile cards family by family, ordered by hit weight, fail-closed (no stubs, no
approximations).

## Hit weights

Etali exiles from the top of each living opponent's library until a nonland card. The
libraries are uniformly shuffled, so each nonland card of a library is equally likely to be
the hit: a card's share of all opponent hits is the sum, over the libraries that contain it,
of 1 / (that library's nonland count) / 3 (Ur-Dragon 64, Yuriko 68, Atraxa 64 nonland cards).
A card in all three libraries (Demonic Tutor, Rhystic Study, Counterspell) weighs 1.53%; a
card in one library about 0.5%.

**Hit resolution** below is the share of opponent hits whose card has a supported, verified
definition (cast, or supported and deliberately not cast), measured from the benchmark's
`etali_opponent_*` counters on the 2k run.

## Progress

| Slice | Cards | Live suites | Hit resolution (2k) | 2k mean | 9,999 mean |
|-------|-------|-------------|---------------------|---------|------------|
| Baseline (72998bc) | 28 supported | - | 148 / 1,555 = 9.5% | 8.815 | 8.831 |
| 1 | Talisman of Dominance, Ornithopter (Yuriko) | 10/10, 7/7 | 166 / 1,555 = 10.7% | 8.8145 | 8.8308 |
| 2 | Demonic Tutor (all three) | 8/8 | 183 / 1,555 = 11.8% | 8.8135 | 8.8301 |
| 3 | Counterspell, Negate, Swords to Plowshares, Path to Exile | 6/6, 6/6, 5/5, 5/5 | 247 / 1,555 = 15.9% | 8.8135 | 8.8301 |
| 4 | Slither Blade, Triton Shorestalker, Mist-Cloaked Herald (Yuriko) | 7/7 each | 273 / 1,555 = 17.6% | 8.8135 | 8.8301 |

### Slice 1: Talisman of Dominance, Ornithopter

Both extracted already (painland-style mana abilities; a flying 0/2) but had no
verification bundle. Added pinned bundles, XMage live suites (Talisman 10 scenarios,
Ornithopter 7) and the generated Rust definitions. Both pass the goldfish runtime preflight and
are free-castable permanents, so Etali casts them. Effect on the mean is nil (a {2} mana rock
and a 0/2 flier arrive with Etali's 7 mana already spent).

### Slice 2: Demonic Tutor

The top-weighted card (1.53% of hits: it is in all three libraries). Extracted as an exact
shape next to Gamble (`xmage_random_spells.rs`: `SearchLibraryPutInHandEffect(new
TargetCardInLibrary(), false, true)`; the third argument only changes rules text), with
engine scenarios for any-card tutoring without a discard, unqualified search (cannot be
declined while the library has a card), empty library, and a three-player world; 6 semantic
mutations. Live suite 8/8.

Goldfish: Etali casts it last among the free hits (`FreeCast::Tutor`), so it sees the board
the other hits made. The pick (`random_spells::choose_free_tutor_target`): among library
cards that add hand value (the same values as Gamble's policy), a card castable now with the
mana still available first, then the greatest value. A/B against "greatest value first":
8.8135 vs 8.8140 on 2k (flat); the castable-first rule was kept. Never cast from hand: it is
in no goldfish deck.

2k: 17 free tutors, mean 8.8145 -> 8.8135 (hash 1f8c4956). 9,999: 102 free tutors, mean
8.8308 -> 8.8301 (hash 2c896fc7).

### Slice 3: counter and exile removal instants

Counterspell (all three libraries), Negate (Yuriko), Swords to Plowshares and Path to Exile
(Ur-Dragon, Atraxa): 4.1% of hits together. New IR: `CounterTargetSpell` (Counterspell's
`TargetSpell()` / Negate's `FILTER_SPELL_NON_CREATURE` shape, sharing the engine's counter
path with Tibalt's Trickery), `ExileTarget`, `ExileTargetControllerGainsLifeEqualPower`, and
`TargetControllerMaySearchBasicLandOntoBattlefieldTapped` (Path's search by the exiled
creature's controller, read before the exile; tapped; `FILTER_CARD_BASIC_LAND`; reusing
Boseiju's target-controller search). Extraction: Counterspell / Negate as exact shapes in
`xmage_random_spells.rs`; Swords / Path through the generic spell extractor
(`xmage_spell.rs`, which now accepts a chained `.setText(...)` on an added effect: rules
text only). Engine scenarios: 10 counter cases (both cards), 16 exile-removal cases (both
cards: life from current power, 0 power, tokens, own creature, declined / empty / nonbasic /
wrong-library search, fizzle, hexproof, protection from white); 5 counter and 6-7
exile-removal semantic mutations, all killed.

Goldfish: supported but never cast (`is_held_removal_instant`; Counterspell / Negate are
skipped by the same rule). A goldfish opponent casts no spells and controls no creatures, so
every legal target is the goldfish's own; countering or exiling its own object is never
beneficial. They count as resolved hits (supported, deliberately not cast) and leave the
mean and result hash unchanged: 2k hash 1f8c4956 (8.8135), 9,999 hash 2c896fc7 (8.8301).

### Slice 4: "can't be blocked" creatures

Slither Blade, Triton Shorestalker and Mist-Cloaked Herald (Yuriko; 1.44% of hits): {U}
creatures whose only ability is XMage `CantBeBlockedSourceAbility` (optional argument: rules
text only). New `Keyword::CantBeBlocked` through the generic creature extractor
(`xmage_mana.rs`), `PermanentCharacteristics::cant_be_blocked` and `can_block` (no creature
can block it, fliers and reach included; lost with its abilities). The shared
`StaticSourceKeyword` scenarios (16 per card) and keyword mutations cover it; all killed.
Goldfish: free-castable permanents, so Etali casts them (opponents never block, so the
keyword changes nothing at runtime). 2k: 26 more opponent free casts (178 -> 204), mean 8.8135
unchanged, hash 1f8c4956 -> bd4a00cc. 9,999: 1,017 free casts, mean 8.8301 unchanged, hash
2c896fc7 -> 72e76a75.

## Remaining unsupported hits (after slice 4)

82.4% of opponent hits (static weights; 2k measured 1,282 / 1,555 = 82.4%) remain
unsupported, spread over 157 cards, almost all one-of with a unique mechanic (no card weighs
more than 1.5%):

| Family | Cards | Hit share | Why hard |
|--------|-------|-----------|----------|
| Creatures | 74 | 36.9% | Dragons (Ur-Dragon) and Ninjas (Yuriko): each has bespoke triggers (combat damage, attacks, ETB with choices), ninjutsu, changeling, ward, cost reduction by type; few share a shape |
| Instants | 21 | 11.3% | alternative costs (Fierce Guardianship, Snuff Out, Deadly Rollick), delve, overload (Cyclonic Rift), library manipulation (Brainstorm, Mystical / Vampiric Tutor), Teferi's Protection |
| Planeswalkers | 20 | 10.2% | no loyalty / planeswalker model at all (Atraxa Superfriends) |
| Enchantments | 15 | 9.1% | opponent-triggered draw taxes (Rhystic Study, Mystic Remora, Smothering Tithe) need opponent casting / payment decisions; Doubling Season, Oaths |
| Artifacts | 14 | 8.1% | conditional / dynamic mana (Fellwar Stone, Chromatic Lantern, Mox Jasper, Everflowing Chalice), Herald's Horn, Lightning Greaves |
| Sorceries | 13 | 6.9% | Cultivate / Kodama's Reach (split destinations), Ponder / Preordain (look / scry), extra turns, board wipes with modes |

The >80% target is not reachable with exact, verified per-card shapes in a reasonable number of
slices: the top remaining cards are 1.5% and 1.0% each, the median card is 0.5%, and every
card needs its own extraction shape, engine semantics, scenarios, mutations and a live XMage
suite. The mean has not moved across slices 1-4 (8.8135 2k), because the hits arrive with
Etali's mana already spent; the measured value of more coverage on the goldfish mean is
near zero.
