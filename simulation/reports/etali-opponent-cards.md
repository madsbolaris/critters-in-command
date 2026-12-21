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
