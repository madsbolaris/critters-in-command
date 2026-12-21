# Bello goldfish: Etali, Primal Conqueror and Urza's Saga (Dec 21, 2026)

Before this slice both cards were held: Etali was never cast and Urza's Saga was never played
(shortcut audit #8 and #9, `is_held_etali_saga_card`). Both now run through
`src/goldfish/etali_saga.rs`, wired into the turn loop, trigger resolution, mana planning,
characteristics and combat in `src/goldfish.rs`.

**Result:** the 2k mean goes from 9.055 to 8.815 (−0.240) and the 9,999 mean from 9.059 to
8.831 (−0.228).

## 1. Research and sources

**Web research could not be done.** WebSearch and WebFetch were both denied in this headless
session: the permission prompt was refused before any request was sent. No web page is cited
below. The rules come from the pinned XMage source and the Comprehensive Rules sections named.
The CR rule numbers are cited from memory, not from a fetched copy. The best-play points are
widely known Commander practice, unverified this session; each one was then tested by an A/B
run (section 3).

**Primary sources (local, pinned XMage commit 9baa6fdd):**

- `Mage.Sets/src/mage/cards/e/EtaliPrimalConqueror.java`, `EtaliPrimalConquerorEffect.apply`:
  - for each player in range, starting with the controller, it moves the top card to exile
    until a nonland card is exiled;
  - then `castMultipleWithAttributeForFree` over the exiled nonland cards;
  - the back face's `EtaliPrimalSicknessEffect` adds poison counters equal to the damage
    dealt.
- Urza's Saga: the extraction is pinned by `xmage_urzas_saga` and its exact shape by
  `ir::is_urzas_saga_card`:
  - chapter I gains `{T}: Add {C}`;
  - chapter II gains `{2},{T}`: create a 0/0 Construct with "+1/+1 for each artifact you
    control";
  - chapter III searches for an artifact with mana cost {0} or {1}, puts it onto the
    battlefield, then shuffles.

**Rules used (CR rule numbers cited from memory, not fetched):**

- **714.3a–b (lore counters):** a Saga enters with a lore counter, and gets another as its
  controller's precombat main phase begins (a turn-based action).
- **714.2b (chapter triggers):** a chapter ability triggers when the lore count reaches its
  number.
- **714.4 (sacrifice):** a Saga is sacrificed once its lore count is at least its final chapter
  number and no chapter ability of it is on the stack.
- **400.7:** gained abilities end when the object changes zones.
- **712.8d–e (transformed permanents):** a transformed permanent has its front face's mana
  value; a card that leaves the battlefield returns to its front face.
- **104.3d:** 10 poison counters eliminate a player.
- **800.4a:** when a player leaves the game, every object they own leaves it too.

**Best-play points (from memory, not cited):**

- Urza's Saga:
  - Play it early, so chapter III finds a fast mana rock (Sol Ring) by the third turn.
  - Respond to chapter III by making a Construct, since the Saga leaves after it.
  - Constructs scale with the artifact count, which is high in an artifact deck like Bello's.
- Etali:
  - It is a 7-drop for value: a 7/7 trample plus free spells.
  - Its transform is rarely affordable in Commander. When it is, a single connecting hit
    from the 11/11 kills one player by poison.

## 2. What was built

### Urza's Saga model

- **Lore counters:**
  - The Saga gets one on entry, on every entry path (`saga_entered`, from
    `queue_entry_triggers`).
  - It gets one more as each goldfish precombat main phase begins (`add_precombat_lore`),
    before the phase's triggers.
  - Each counter queues the chapter ability whose number it reaches.
- **Chapters I and II:** their `SourceGainsAbility` is recorded per object in
  `Simulation::gained_abilities`, so it is lost on a zone change. The chapter I mana ability
  joins `battlefield_mana_abilities`, so the planner, the yield helpers and Yavimaya all see it.
- **Chapter III:**
  - It searches for an artifact with mana cost exactly {0} or {1} and puts it onto the
    battlefield (`resolve_saga_search`).
  - Ranking: renewable {T} mana yield first, then non-sacrifice, then mana value. That gives
    Sol Ring, then Voltaic Key, then Lotus Petal.
  - The library is then shuffled.
- **Sacrifice:** once lore ≥ 3 with no chapter of the Saga still pending
  (`saga_state_based_actions`).
- **Construct token:** `BoostSourcePerArtifactYouControl` is applied in `dynamic_characteristics`
  at layer 7c. The token counts itself.

### Urza's Saga policies

- **Land drop:** the Saga is the first land played (`best_land_drop`).
- **Construct:** made with leftover mana, after every cast policy has found nothing, in the
  postcombat main phase only, with the {2} paid by other sources. Before combat, a creature
  that could still attack is never tapped for it.
- **Chapter III response:** this runs when chapter III is the top pending ability, after the
  other beginning-of-main triggers.
  - The goldfish makes a Construct if that keeps the turn's best castable play, measured by
    `best_affordable_mana_value` against floating the Saga's {C}.
  - Otherwise it taps the Saga for {C}. That mana stays in the pool for the main phase.

### Etali: opponent libraries

- **Libraries:** each opponent's library is its pinned 99-card decklist (Ur-Dragon, Yuriko,
  Atraxa, in seat order).
  - It is shuffled once, from the new stream `RngStream::OpponentLibrary(seat)`, the first
    time an Etali needs it. This keeps the order a pure function of (seed, stream): it is
    unaffected by other shuffles, which is unit-tested.
  - Opponents draw a 7-card opening hand and one card per turn they take, from the top.
- **Land / nonland:** taken from `opponents/library-types.json`. A new CLI command,
  `opponent-library-types`, extracts the printed card types of every decklist card from the
  pinned XMage source; it reads type lines only, never abilities. Nonland cards per library
  (commander excluded): Ur-Dragon 64, Yuriko 68, Atraxa 64.
- **Card definitions:** the three opponent compile reports were regenerated with the current
  importer. The Dec 20 copies predated support for cards such as Garruk's Uprising and Rings of
  Brighthearth. Supported cards went from 17 to 28 (Ur-Dragon), 3 to 4 (Yuriko) and 13 to 22
  (Atraxa).

### Etali: enters trigger and transform

- **Enters trigger** (`resolve_etali_trigger`, in XMage order): each living player, starting
  with the goldfish, exiles from the top of their library until a nonland card is exiled.
  - **What is cast for free:** a hit is cast if its compiled definition passes the goldfish
    runtime preflight (`validate_runtime_capabilities`) and it is either a free-castable
    permanent or a castable land-search sorcery.
  - **Order:** permanents first, highest mana value first, then sorceries. Each spell resolves
    with its own entry triggers before the next.
  - **Uncast hits** stay exiled. The goldfish's own uncast hits are held cards and instants.
  - **Opponent-owned permanents** the goldfish casts leave the game with their owner
    (`remove_cards_of_eliminated_owners`, CR 800.4a).
- **Transform** (`activate_etali_transform`, sorcery speed, before combat):
  - It is used only when Etali can attack this turn, the attack is not already lethal, and the
    transformed attack eliminates more opponents.
  - {G/P} is paid with {G} if possible, otherwise with 2 life (only above 4 life).
  - The back face has the front face's mana cost, with {G/P} as its green symbol. It therefore
    keeps mana value 7 and is red-green.
- **Poison:**
  - Combat damage from Etali, Primal Sickness adds that many poison counters, and 10 poison
    counters eliminate a player.
  - `attack_kills` (now behind `attack_would_be_lethal`) counts poison kills.
  - `assign_attack_targets` sends each poison attacker to the highest-life opponent it can kill
    by poison, before the life-total assignment.

### Tests

- 6 new tests:
  - Saga lore counters, chapters, Constructs, search, sacrifice and float response;
  - the chapter III Construct response;
  - Etali's exile until nonland and free casts in every library, and removal with the owner;
  - seed purity, and an eliminated opponent's library staying untouched;
  - the transform with a poison kill and the 2-life payment;
  - each profile loads 99 cards, with the castable set pinned.
- 5 older tests that asserted "held" behaviour now assert the new behaviour.

## 3. Measurements

All 2k runs use the same seeds with `--max-turns 20`. The 9,999-game runs use `--max-turns 25`.
The variants were run with temporary environment switches, which have been removed.

### Ablations

Rows 1–9 were run on the first build. It had the ranked land drop, the Dec 20 opponent
compiles and the Saga reservation in the mana planner; its row 1 is 8.845. Rows 10–12 vary one policy each against row 1.

| Row | Variant | 2k mean | By t10 | Hash |
|-----|---------|---------|--------|------|
| 0 | Baseline (2efaee7, both held) | 9.055 | 89.60% | 84edba1d |
| 1 | Both cards on (first build) | 8.845 | 92.15% | a30b6f91 |
| 2 | Both cards off again (switches) | 9.0545 | 89.60% | 059fa371 |
| 3 | Urza's Saga only | 8.9835 | 91.15% | 4a0bd1d7 |
| 4 | Etali only | 8.9155 | 90.85% | f2b4f45b |
| 5 | Row 1 without the transform | 8.9415 | 91.70% | 5bbce6a5 |
| 6 | Chapter III response: always float {C} | 8.8455 | 92.15% | d5b082b8 |
| 7 | Chapter III response: always make a Construct | 8.8445 | 92.15% | 7ba8ae39 |
| 8 | Construct also before combat | 8.844 | 92.15% | cff5d311 |
| 9 | Row 1 without its Saga reservation (row 1's planner tapped a Saga that could make a Construct last; the final build drops this) | 8.8455 | 92.15% | b19b7c61 |
| 10 | Land drop: Urza's Saga first **(adopted)** | 8.816 | 92.35% | 5b36aead |
| 11 | Land drop: Saga last (only when no other land) | 8.8495 | 92.10% | f37e0127 |
| 12 | Etali cast last (mana value treated as 0) | 8.895 | 91.90% | 2607ceb0 |
| 13 | Transform whenever affordable (no kill gate) | 8.846 | 92.00% | 075a6caf |
| **F** | **Final: row 10 + regenerated opponent compiles + runtime-preflight castability** | **8.815** | **92.35%** | **478d985b** |

Row 2 differs from row 0 by 0.0005. With the switches, Mole Module and the land-only paths
could still put or count the Saga.

Readings:

- **Etali is worth more than the Saga** (−0.14 against −0.07 alone). About two thirds of Etali's
  gain is the transform (row 5).
- **The chapter III response choice, Construct timing and Saga reservation are flat**
  (±0.001, rows 6–9). The simplest policies were kept: the best-play gate, postcombat only, no
  reservation.
- **Playing the Saga first is the only Saga policy that matters:** −0.029 (row 10). This
  matches the "play it early" advice.
- **Casting Etali late is worse** (row 12).
- **The transform's kill gate is flat** against always transforming (row 13). It is kept
  because it never pays 10 mana for nothing.

### Final runs

| Run | Mean | Median | p95 | By t10 | Hash | Time |
|-----|------|--------|-----|--------|------|------|
| 2k before (2efaee7) | 9.055 | 9 | 11 | 89.60% | 84edba1d | 9.6 s |
| 2k after | 8.815 | 9 | 11 | 92.35% | 478d985b | 9.0 s |
| 9,999 before | 9.059 | 9 | 11 | 90.14% | bf8a3c4d | 49.7 s |
| 9,999 after | 8.831 | 9 | 11 | 92.77% | b62273aa | 47.7 s |

**Delta:** −0.240 mean on 2k and −0.228 on 9,999. Every 2k game ends with the opponents
defeated. In the 9,999 run, 9,998 do; one game ends on an empty library.

**Caveat:** the 2k seeds are a subset of the 9,999 seeds, so the 9,999 run is a larger sample,
not an independent holdout.

### Play and cast rates

| Event | 2k | 9,999 |
|-------|----|-------|
| Etali enters (trigger resolved) | 668 | 3,261 |
| Own exile: lands exiled / free cast / hit not cast | 271 / 424 / 244 | 1,489 / 2,132 / 1,129 |
| Opponent hits | 1,555 | 7,390 |
| Opponent hits cast free / supported but not castable / unsupported | 143 / 5 / 1,407 | 717 / 18 / 6,655 |
| Opponent-owned permanents leaving with their owner | 83 | 430 |
| Transforms (of them paid with 2 life) | 315 (66) | 1,443 (304) |
| Poison hits | 527 | 2,414 |
| Urza's Saga entered | 656 | 3,293 |
| Saga Constructs (leftover mana / chapter III response) | 214 + 186 | 1,031 + 929 |
| Chapter III response: float {C} | 256 | 1,225 |
| Chapter III search: Sol Ring / Voltaic Key / Lotus Petal | 368 / 48 / 18 | 1,777 / 267 / 74 |
| Saga sacrificed | 442 | 2,154 |

The counts come from `mana_utilization.etali_saga_counts` in the benchmark output. They are
observation only. Construct counts include the response Constructs, so "214 + 186" means 214
in total, of which 186 were responses.

## 4. Missing data: what the opponent decklists cannot provide

The decklists are complete: 99 named library cards per profile with quantities, and type lines
for all of them from XMage. What is missing is **executable semantics** for most of their
nonland cards. A hit without a supported compiled definition stays exiled, never invented.
That accounts for 1,407 of the 1,555 opponent hits on 2k (90.5%). The goldfish's Etali is
therefore **pessimistic**: in a real game more of those hits would be castable.

**Castable opponent cards** (unit-tested set):

- **Ur-Dragon:** Arcane Signet, Sol Ring, Birds of Paradise, Garruk's Uprising, Farseek,
  Nature's Lore, Three Visits.
- **Yuriko:** Arcane Signet, Lotus Petal, Sol Ring.
- **Atraxa:** Arcane Signet, Rings of Brighthearth, Sol Ring, Birds of Paradise, Farseek,
  Nature's Lore, Three Visits.

**Supported but not cast:** Heroic Intervention (Ur-Dragon), an instant. The goldfish never
casts it.

**Unsupported nonland cards** (no compiled definition, never cast):

- **Ur-Dragon (56):** Ancient Copper Dragon; Ancient Gold Dragon; Ancient Silver Dragon;
  Atarka, World Render; Balefire Dragon; Bladewing the Risen; Call the Spirit Dragons;
  Chromatic Lantern; Counterspell; Crux of Fate; Cultivate; Cyclonic Rift; Demonic Tutor;
  Dracogenesis; Dragon Tempest; Dragon's Hoard; Dragonlord Dromoka; Dragonlord's Servant;
  Dragonspeaker Shaman; Fellwar Stone; Goldspan Dragon; Hellkite Courser; Herald's Horn;
  Klauth, Unrivaled Ancient; Kodama's Reach; Lathliss, Dragon Queen; Lightning Greaves;
  Miirym, Sentinel Wyrm; Morophon, the Boundless; Mox Jasper; Old Gnawbone; Path to Exile;
  Ramos, Dragon Engine; Rhystic Study; Rhythm of the Wild; Rith, Liberated Primeval; Rivaz of
  the Claw; Roaming Throne; Sarkhan Unbroken; Sarkhan's Triumph; Sarkhan, Soul Aflame; Savage
  Ventmaw; Scion of Draco; Scion of the Ur-Dragon; Scourge of Valkas; Silumgar, the Drifting
  Death; Smothering Tithe; Swords to Plowshares; Teferi's Protection; Temur Ascendancy; Terror
  of the Peaks; Tiamat; Twinflame Tyrant; Ureni of the Unwritten; Urza's Incubator; Utvara
  Hellkite.
- **Yuriko (65):** every nonland card except Arcane Signet, Lotus Petal and Sol Ring. Examples
  include Demonic Tutor, Rhystic Study, Ninja of the Deep Hours, Dimir Signet, Talisman of
  Dominance, Sensei's Divining Top and Scroll Rack. The full list is in the compile report.
- **Atraxa (57):** every nonland card except the seven above. Examples include Doubling Season,
  the planeswalkers (Teferi ×5, Narset ×2, Tamiyo ×2, Oko, Ugin, ...), Cultivate, Everflowing
  Chalice and Fellwar Stone.

The exact per-card failure is in each `reports/opponent-<id>.compile.json`
(`status: unsupported`, `detail`).

**Further approximations:**

- Opponents do not mulligan. Their draws are counted, but no cards are played from their
  hands; they are passive. Lands they play come from the hand, so the library is unaffected.
- A card the goldfish casts from an opponent's library is owned by that opponent. If the
  opponent leaves the game it leaves too, moved to exile, where nothing in a goldfish game
  looks.

## 5. Remaining approximations (Etali / Saga)

- **Rings of Brighthearth** never copies a Construct activation. Copying would cost {2} for
  another Construct, so this under-uses Rings.
- **Free casts from Etali** take only free-castable permanents and land-search sorceries.
  Instants and held cards stay exiled, which is slower but exact against passive opponents.
- **The transform gate** is single-turn: it transforms only for an extra kill this turn. That
  is flat against always transforming (row 13).
- **Poison** is tracked only for Etali, Primal Sickness. Tyrranax Rex's toxic is still ignored
  (audit #5).
