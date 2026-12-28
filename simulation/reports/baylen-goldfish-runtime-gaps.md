# Baylen goldfish runtime gaps (Dec 28, 2026, at 9394c71)

The Baylen compile is 100/100: every card is extracted and verified against XMage.
The goldfish runtime (`goldfish.rs`, which `benchmark-goldfish`, `metrics-report` and
`benchmark-versus` all use) is a separate, narrower game loop. It fails closed on any
effect it cannot play, so it refuses the Baylen deck. Nothing was stubbed to get around that.

How this list was made: repeatedly run `benchmark-goldfish` (1 game) on a scratch copy of
`baylen.compile.json`, record the first rejected card and why, remove that card, and repeat
(`tmp-baylen/runtime_gaps.py`). The final remainder passed card validation; only the
commander-legality check stopped it, because the stand-in commander was not a legendary creature.

**Result: 47 of 87 distinct deck entries are refused (the commander plus 46 others); 40 pass.**

## Gaps by family

| Family | Cards | First rejection |
|---|---|---|
| Activated / mana costs | Baylen (all 3 abilities: tap 2/3/4 untapped tokens), Halo Fountain, Eiganjo (channel), Nykthos, Sungrass Prairie, Wooded Bastion | only `{T}` + one mana cost (+ remove counters) is payable; tap-N-tokens and `{X},{T}` mana costs unsupported |
| Land configurations | Horizon Canopy, Reflecting Pool | unsupported any-type land mana / pay-life mana |
| Static effects (anything other than AnimatePermanents) | Anointed Procession, Parallel Lives, Panharmonicon, Burrowguard Mentor, Regal Bunnicorn, Pollen-Shield Hare, Jetmir, Warren Warleader, Claim Jumper, Cavern of Souls, Enduring Vitality, Skullclamp, The Great Henge, Three Tree City | only AnimatePermanents statics |
| Triggers (other than self-tapped) | Aura Shards, Caretaker's Talent, Harvestrite Host, Impact Tremors, Valley Questcaller | only unconditional self PermanentTapped |
| ETB effects | Craterhoof Behemoth, Farmer Cotton, Hare Apparent, Head of the Homestead, Springleaf Parade | only draw / draw-or-boost / put-from-hand ETBs |
| Spell configurations | Cabaretti Charm, Chord of Calling (X + convoke), Clever Concealment, Crop Rotation, Grand Crescendo, March of the Multitudes, Pawpatch Formation, Second Harvest, Secure the Wastes, Awaken the Woods, Hop to It, For the Common Good | only library-search spells and a few fixed shapes |
| Other | Delighted Halfling (conditional legendary mana), Jacked Rabbit (self-entry replacement), Sylvan Library (draw-step trigger) | per-card |

## What this means for the goals

- **Goldfish benchmark and metrics for Baylen:** blocked until every family above plays
  in the runtime. Baylen's own abilities are the first blocker (tapping tokens as a cost,
  i.e. the mana-ability-cost planner gap).
- **Bello vs Baylen head-to-head:** blocked twice over. `benchmark-versus` runs on the same
  runtime, and it only seats one compiled deck against the three opponent-profile agents;
  there is no seat for a second compiled deck with its own policy.
- **Bello is unaffected:** hashes stay 500161e1 goldfish / 4ad209ed versus.

## Decision needed (Mads)

Pick one way forward for the goldfish runtime:

1. **Extend `goldfish.rs` family by family** (roughly 7 families, about 15-25 slices). Each
   slice must keep the Bello hashes unchanged. This duplicates rules already verified in
   `engine.rs`/`game.rs`.
2. **Rebase the goldfish loop on the verified engine** (`engine.rs` with a planner/policy
   layer). It costs more up front and will change the Bello hashes (which then need
   re-baselining), but new decks then only need policy work, not a second rules
   implementation. The same work also makes a compiled-deck opponent seat feasible.

Recommendation: option 2. Head-to-head needs a second compiled-deck seat anyway, and the
47-card gap is almost a second rules engine. Re-baselining the Bello hashes once is cheaper.
