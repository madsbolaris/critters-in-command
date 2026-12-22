# Bello goldfish: Mystic Forge and The One Ring draw (Dec 22, 2026)

Before this slice, Mystic Forge and The One Ring were cast but their card-advantage abilities
were never used (shortcut audit #10): the Forge's top-of-library casting and its
`{T}, Pay 1 life` exile, and the Ring's `{T}` burden draw. All three now run through
`src/goldfish/forge_ring.rs`, wired into `playable_cards`, `cast_priority_order`, the cast
paths, the main phase, and a new opponent-turn window in `play_turns`.

**Result:** the 2k mean goes from 8.8135 to 8.7890 (−0.0245) and the 9,999 mean from 8.8301
to 8.8037 (−0.0264). The median stays at 9 and p95 at 11.

## 1. Research and sources

**Web research could not be done.** WebSearch was denied in this headless session before any
request was sent, so no web page is cited. The rules come from the printed Oracle text, as
compiled and checked by the existing exact-shape preflights:

- `ir::is_mystic_forge_card` (look at top any time; cast artifact and colorless spells from the
  top; `{T}, Pay 1 life: Exile the top card of your library`);
- `ir::is_mystic_forge_castable`, which mirrors XMage's `PlayFromTopOfLibraryEffect` filter
  (nonland, has a mana cost, artifact or colorless);
- `ir::is_the_one_ring_card` (protection ETB, burden upkeep loss, `{T}` burden draw).

The engine implementation (`engine.rs`, `may_cast_from_library_top`,
`exile_top_cards_of_library`, `DrawCardsPerSourceCounter`) was already in place. Every best-play
choice below was decided by a same-seed A/B run, not by outside sources.

## 2. What runs now

**Mystic Forge.**

- **Top-of-library cast.** While the goldfish controls a Forge whose abilities are intact,
  the top card is playable when it passes `is_mystic_forge_castable`.
  - It is cast through the normal paths: paid with mana, at sorcery timing.
  - The permission ends when the Forge leaves the battlefield or loses its abilities.
  - Coercive Portal on top goes through its usual predictor gate.
  - The policy reads the top card only while a Forge allows it (the look-at-top ability).
- **Exile.** `{T}, Pay 1 life` exiles the top card only when that card is dead:
  - either a card the policy never plays (`is_never_played_card`),
  - or a land while the hand already holds 2 lands to play.

  The exile is skipped when the Forge should attack instead
  (`attack_outvalues_tap_activation`), and when paying would leave the goldfish at 10 life or
  less. It is tried before lands and casts in each goldfish main phase, and on every opponent
  turn.

**The One Ring.**

- **Draw.** `{T}`: put a burden counter on the Ring, then draw one card per burden counter.
  This happens at instant speed on the opponents' turns only, whenever the Ring is untapped.
  - Life guard: the burden after the draw, lost at each of the next 3 upkeeps, must leave
    more than 10 life.
  - Library guard: after the draw, the library must keep 5 cards plus one per goldfish
    nonland permanent. That second part bounds the next turn's combat draws, since under
    Bello each attacker draws on combat damage.
- **Burden cost.** The upkeep trigger loses life per counter (life loss, so protection does not
  stop it). It now carries real counters.
- **Protection.** Unchanged and exact: it is gained only when the Ring was cast. It prevents
  damage to the goldfish until its next turn.

**Untap interactions.** Unwinding Clock untaps the goldfish's artifacts during each opponent's
untap step. It was already modelled, but it had nothing to untap for before this slice.

- **With a Clock:** the Ring draws once per opponent turn, so burden grows 1, 2, 3 in the first
  round, and the Forge can exile once per opponent turn. Both are untapped again for the
  goldfish's own turn, so the Ring and Forge still attack as Bello 4/4s.
- **Without a Clock:** a Ring or Forge left untapped at the end of the goldfish's turn (no
  Bello, or cast postcombat) is used once during the opponents' turns.

Voltaic Key still untaps only mana sources.

## 3. A/B measurements (same seeds, `--max-turns 100`)

| Variant | 2k mean | 9,999 mean | Notes |
|---|---|---|---|
| Baseline (5c950a9) | 8.8135 | 8.8301 | 1 empty-library game in 9,999 |
| **Final policy** | **8.7890** | **8.8037** | 2 empty-library games in 9,999 |
| Forge only (top-cast + exile, no Ring) | 8.7990 | 8.8154 | |
| Forge top-cast only | 8.8020 | 8.8175 | |
| Ring only | 8.8045 | 8.8186 | |
| Ring also draws on own turn when not attacking | 8.7900 | 8.8046 | precombat draw taps a Ring a later Bello would animate; postcombat draws meet own cleanup |
| Ring draws instead of attacking at burden+1 ≥ 2 / 3 / 4 | 8.7965 / 8.7925 / 8.7920 | – | attacking is better |
| Ring hand cap 8 / 10 / 12 / 15 (own-turn draws on) | – | 8.8095 / 8.8073 / 8.8075 / 8.8064 | uncapped 8.8046: digging beats the discards |
| Ring life floor 5 / 20 (own-turn draws on) | 8.7900 / 8.7935 | 8.8046 / – | 10 kept |
| Ring library reserve 5 flat (no permanent term, own-turn draws on) | 8.7900 | 8.8046 | 4 empty-library games instead of 2 |
| Forge: top card cast before everything | 8.7915 | 8.8073 | tie-break only kept |
| Forge: no tie-break preference | 8.7905 | – | |
| Forge exile never | 8.7930 | 8.8067 | |
| Forge exile of never-played cards only | 8.7910 | 8.8052 | |
| Forge dead-land threshold 1 / 3 hand lands | 8.7905 / 8.7900 | – | 2 kept |

Every variant was measured with temporary environment knobs, removed before the commit. Rows
marked "own-turn draws on" were measured before the final own-turn rule. The final policy
reproduces the knob run's hashes exactly.

## 4. Final numbers

| Run | Mean | Median | p95 | By turn 10 | Hash | Wall time |
|---|---|---|---|---|---|---|
| 2k baseline (`--max-turns 20`) | 8.8135 | 9 | 11 | 92.35% | bd4a00cc | 10.8 s |
| 2k after (`--max-turns 20`) | 8.7890 | 9 | 11 | 92.60% | b8b4c7f0 | 12.2 s |
| 9,999 baseline (`--max-turns 25`) | 8.8301 | 9 | 11 | 92.78% | 72e76a75 | 57.2 s |
| 9,999 after (`--max-turns 25`) | 8.8037 | 9 | 11 | 93.05% | b41e9f22 | 58.8 s |

The hashes are identical at `--max-turns 100`. Wall times are single runs. The two 9,999
runs were interleaved twice on the same machine (baseline 57.2 / 57.3 s, after 58.9 /
58.7 s), so the slowdown is +2.8%.

**Usage counts.**

| Count | 2k | 9,999 |
|---|---|---|
| Forge top-casts | 582 | 2,801 |
| Forge exiles | 245 | 1,121 |
| Ring draw activations | 523 | 2,681 |
| Cards drawn by the Ring | 1,081 | 5,515 |
| Life lost to burden | 920 | 4,827 |

## 5. Remaining approximations (named in the audit)

- **The Forge exile's "dead card" rule is a heuristic.** A dead card is a never-played card, or
  a land with 2 lands already in hand. The rule is measured, not derived from a hand
  evaluation.
- **The Ring guards are fixed thresholds.** They are the 10-life floor, a 3-upkeep burden
  projection, and a library reserve of 5 plus one per nonland permanent.
  - The guards still allow one extra empty-library loss in 9,999 games (seed 9999). In that
    game, Clock-assisted Ring draws plus about 25 Bello combat draws in one turn empty the
    library.
  - A tighter hand cap measured slower.
- **Voltaic Key never untaps the Ring or the Forge.** This is slower than best play.
- **Oracle mode only:** a library resample (`apply_oracle_resample`) also reshuffles a top card
  the Forge has already shown. This affects the oracle line search only; the benchmark has no
  tape.
- **Empty-library losses count at their turn in the mean.** The benchmark aggregation has
  always done this, in the baseline too.

## 6. Gates

The live XMage bundle was not re-run. No card definition, extraction, IR shape, or engine
semantics changed. The slice is runtime policy, plus goldfish-side execution of already
compiled, preflight-exact abilities. Those abilities are unit-tested against their printed
text:

- `mystic_forge_casts_an_artifact_from_the_top_of_the_library_with_mana`
- `mystic_forge_exiles_only_a_dead_top_card_for_one_life`
- `one_ring_draws_per_burden_counter_on_opponent_turns_within_life_and_library`
- `unwinding_clock_lets_the_ring_draw_on_every_opponent_turn`

Gate results:

- `cargo fmt --check`: OK;
- `cargo clippy --all-targets -D warnings`: OK;
- `cargo test`: 696 lib tests (4 new) plus the integration suites, 1 ignored (unchanged);
- Python adapter tests: 35/35;
- `verify-phase1`: OK (`xmage_behavior_match: true`).
