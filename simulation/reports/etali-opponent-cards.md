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
| Forge / Ring (f819886, not an opponent-card slice) | - | - | 275 / 1,555 = 17.7% (measured Dec 22) | 8.7890 | 8.8037 |
| 5 | Planeswalker model + Sarkhan Unbroken (Ur-Dragon) | 11/11 | 280 / 1,555 = 18.0% | 8.7885 | 8.8031 |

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

### Slice 5: planeswalker model, Sarkhan Unbroken (Dec 22, 2026)

Planeswalkers were 10.2% of opponent hits (20 cards, all in one library each, so 0.48-0.51%
each: the frequency weighting gives no order among them; they were taken by how many of
their abilities the IR can express exactly). This slice builds the loyalty model and the first
exact planeswalker shape.

**Rules model (engine, `engine.rs`).** New IR: `CounterType::Loyalty`, `Cost::Loyalty(i8)`.
Starting loyalty is the intrinsic entry replacement "enters with N loyalty counters" (CR
306.5b, `ir::starting_loyalty_ability`, the shared `EntryReplacement::WithCounters` path).
Loyalty abilities (CR 606): only the controller, sorcery speed, one per permanent per turn
(`ObjectState::loyalty_activated_turn`, reset by a zone change: a new object), +N puts and -N
removes counters as the cost (a -N can't be paid with fewer), and The Immortal Sun's
existing "players can't activate loyalty abilities" is now enforced (it was carried in the IR
only). Damage to a noncreature planeswalker removes that many loyalty counters (CR 120.3c,
`DealDamageToTarget` and the new `deal_unblocked_combat_damage_to_planeswalker`; a creature
planeswalker still fails closed); attacking a planeswalker was already declarable
(`AttackTarget::Planeswalker`). The 0-loyalty state-based action (CR 704.5i) runs after
activations, resolutions and damage; a planeswalker whose cost removed its last counter dies
before its ability resolves, and the ability still resolves. A stack-using loyalty ability
chooses its mana color on resolution (XMage asks then), not at activation.

**Fail-closed scope.** A planeswalker is a whole-card exact shape (`ir::is_planeswalker_card`):
any other planeswalker card, and any loyalty part on another card, fails validation, extraction
(`xmage_planeswalkers.rs`, token-for-token templates of the pinned source) and the scenario
generator (definition only).

**Sarkhan Unbroken** ({2}{G}{U}{R}, loyalty 4): +1 draw a card, then one mana of any color;
-2 a 4/4 red flying Dragon token (`TokenDefinition::dragon_4_4_flying`, XMage `DragonToken`);
-8 search for any number of Dragon cards (XMage's filter is the Dragon subtype only), put them
onto the battlefield, shuffle. Engine scenarios: 27 (`scenario/planeswalker.rs`: cast and put
entry, every ability, once per turn, next turn, sorcery speed in combat / on the opponent's
turn / with a nonempty stack, controller only, battlefield only, The Immortal Sun, -8 at 4, 7, 8
and 9 loyalty, any number / one / none / a non-Dragon, no declining, -2 to 0 dies but resolves,
attacked by one and two creatures, own creature can't attack it). 27 Sarkhan-specific semantic
mutations plus the generic entry-counter and search mutations: all killed. The generic
"search maximum +/-1" mutations are skipped for an unbounded "any number" search (no observable
bound); the explicit "the -8 finds one Dragon" mutation covers the bound. Live XMage suite
11/11 (cast with 4 loyalty, +1 red pays Lightning Bolt, +1 green pays Llanowar Elves, -2 Dragon
4/4 red flier, one ability per turn and again next turn, sorcery speed and -8 unpayable at 4,
The Immortal Sun, -2 twice dies, a Hill Giant attack removes 3 loyalty, two kill it, four +1s
then -8 finds both Shivan Dragons and not Grizzly Bears).

**Goldfish (`goldfish/planeswalker.rs`).** Etali casts Sarkhan like any free-castable permanent;
it enters with 4 loyalty under the goldfish's control and activates the same turn: each main
phase, before lands and casts (so the +1's mana pays this phase's spells), the goldfish builds
one outcome per payable loyalty ability on a clone of the game (the activation run in full)
plus the status quo, and the opponent predictor (`opponent::choose_option`, value function
P1-P2) picks one. In practice: -2 at 4 loyalty (a 4/4 flier is 4 next turn vs 3 for a card),
then +1 at 2 (a -2 would leave 0 and lose Sarkhan's own value). The +1's color is the
most-demanded color of the hand (and commander). The -8 puts every Dragon in the library.

| Run | Mean | Median | p95 | By turn 10 | Hash | Opponent free casts | Hit resolution | +1 | -2 | -8 |
|-----|------|--------|-----|------------|------|---------------------|----------------|----|----|----|
| 2k before (f819886) | 8.7890 | 9 | 11 | 92.60% | b8b4c7f0 | 203 | 275 / 1,555 = 17.7% | - | - | - |
| 2k after | 8.7885 | 9 | 11 | 92.60% | e1ebcce3 | 208 | 280 / 1,555 = 18.0% | 4 | 6 | 0 |
| 9,999 before (f819886) | 8.8037 | 9 | 11 | 93.05% | b41e9f22 | 1,013 | 1,314 / 7,421 = 17.7% | - | - | - |
| 9,999 after | 8.8031 | 9 | 11 | 93.05% | 11e127f1 | 1,038 | 1,339 / 7,421 = 18.0% | 17 | 31 | 0 |

2k: opponent free casts 203 -> 208; hit resolution 275 -> 280 / 1,555 = 18.0% (Sarkhan hits now
resolve; the shuffles and draws of activated games move a few other hits). 9,999: free casts
1,013 -> 1,038, hit resolution 1,314 -> 1,339 / 7,421 = 17.7% -> 18.0%. (The f819886 baseline
was re-measured Dec 22 from a clean worktree: 275, not the 273 carried over from slice 4.)
Sarkhan arrives with Etali's mana already spent, like every hit, so the mean moves by
-0.0005 (2k) and -0.0006 (9,999).

**The other 19 planeswalkers stay unsupported (fail closed).** Each has at least one part the
IR can't express exactly yet: an emblem ultimate (Elspeth, Sun's Champion; Teferi, Hero of
Dominaria / Temporal Archmage / Who Slows the Sunset; Tamiyo, the Moon Sage / Field Researcher;
Wrenn and Realmbreaker; Narset Transcendent; Kaya the Inexorable; Kaito, Bane of Nightmares), a
card-local custom effect class (Ugin, Oko, Vraska, Liliana, Ashiok, Narset, Parter of Veils,
Teferi, Master of Time / Time Raveler, The Eternal Wanderer), static abilities that change other
players' rules (Narset, Teferi, Time Raveler, The Eternal Wanderer), or targets. Elspeth, Sun's
Champion is the nearest (tokens and a power-filtered destroy-all exist; it needs an emblem
model).

## Remaining unsupported hits (after slice 5)

82.0% of opponent hits (static weights 81.9%; 2k measured 1,275 / 1,555 = 82.0%) remain
unsupported, spread over 156 cards, almost all one-of with a unique mechanic (no card weighs
more than 1.5%):

| Family | Cards | Hit share | Why hard |
|--------|-------|-----------|----------|
| Creatures | 74 | 36.9% | Dragons (Ur-Dragon) and Ninjas (Yuriko): each has bespoke triggers (combat damage, attacks, ETB with choices), ninjutsu, changeling, ward, cost reduction by type; few share a shape |
| Instants | 21 | 11.3% | alternative costs (Fierce Guardianship, Snuff Out, Deadly Rollick), delve, overload (Cyclonic Rift), library manipulation (Brainstorm, Mystical / Vampiric Tutor), Teferi's Protection |
| Planeswalkers | 19 | 9.7% | the loyalty model exists (slice 5); each needs its own exact shape, and 11 need an emblem model (Atraxa Superfriends) |
| Enchantments | 15 | 9.1% | opponent-triggered draw taxes (Rhystic Study, Mystic Remora, Smothering Tithe) need opponent casting / payment decisions; Doubling Season, Oaths |
| Artifacts | 14 | 8.1% | conditional / dynamic mana (Fellwar Stone, Chromatic Lantern, Mox Jasper, Everflowing Chalice), Herald's Horn, Lightning Greaves |
| Sorceries | 13 | 6.9% | Cultivate / Kodama's Reach (split destinations), Ponder / Preordain (look / scry), extra turns, board wipes with modes |

The >80% target is not reachable with exact, verified per-card shapes in a reasonable number of
slices: the top remaining cards are 1.5% and 1.0% each, the median card is 0.5%, and every
card needs its own extraction shape, engine semantics, scenarios, mutations and a live XMage
suite. The mean has not moved across slices 1-5 (8.8135 -> 8.8135 over slices 1-4, -0.0005 in slice 5, 2k), because the hits arrive with
Etali's mana already spent; the measured value of more coverage on the goldfish mean is
near zero.
