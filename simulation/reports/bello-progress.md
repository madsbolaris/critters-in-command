# Bello deck — progress to 100/100

Goal: Bello 100/100 compile (`compile-deck` accepts every card) AND a full
`benchmark-goldfish` run end to end, with all repo gates passing
(fmt, clippy, cargo test, Python xmage-adapter tests, verify-phase1).
Branch: `simulator/coverage-dual-lands`. Local commits only — do NOT push
(pushing needs Matthew's explicit approval).

## Current state (Dec 11, 2026, re-measured by the coordinator)

- Repo-wide: **78/860 supported** (777 unsupported, 5 missing, 0 ambiguous).
- Bello: **43/100 extraction, 39/100 compile** (61 unsupported).
  Stomping Ground now compiles (bundle completed, waiver commit 6ee7796).
  Extraction-only (need verification bundles): Unwinding Clock, Voltaic Key,
  Quicksilver Amulet, Nevinyrral's Disk.
- Branch HEAD: `793ace1`, 7 commits ahead of origin, not pushed.
- Pinned XMage: `9baa6fdd` (Oct 4, 2026). Offline Maven repo populated.
- **Claude Code is RATE-LIMITED: Pro 5-hour limit hit Dec 11, resets 00:50
  UTC Dec 12.** Until then, no `claude -p` calls. Spark-based family work
  continues; Claude-dependent steps (adapter generation, Claude-coded
  families) resume after 00:50 UTC. Pace Claude work against the pool — a
  mid-step cutoff leaves ungated work behind.
- **Known failing test (pre-existing, not caused by the activated work):**
  `native_self_entry::self_entry_external_metadata_and_manifest_are_pinned_complete_and_unique`
  (26 vs 28 scenarios), caused by waiver commit 6ee7796. Must be fixed
  before "all gates green" is true. Do not chase it inside a family; fix
  it as its own small step.

## Agents already running (do not duplicate; coordinate via repo state)

1. **Activated-ability family test** — implementing the SimpleActivatedAbility
   family (13 Bello cards) in `simulation/src/` using Claude Code. In progress;
   its files are uncommitted in the working tree. Skip family (a) unless it
   fails or abandons it.
2. **Waiver + adapter batch** — recording the Blood Moon / Blood Sun waiver,
   completing the Stomping Ground bundle, then Unwinding Clock and the other
   9 shocklands. Works in `simulation/copilot/` + `simulation/references/`
   and the mage checkout. Do not touch those files while it runs.

## Decided (do not revisit)

- Blood Moon / Blood Sun divergence is **waived per-card, per-scenario**
  (reason: XMage diverges from CR 614.12; tracker magefree/mage #4202, open
  since Nov 2017, no fix — architectural, the engine does not apply
  continuous effects to a permanent before it enters). Apply the same
  explicit waiver wherever the same divergence appears. Never rewrite
  scenarios to match XMage; never delete scenarios.

## The 62 unsupported Bello cards, grouped by blocker (from dumpster-dig.compile.json, Dec 10)

### (a) SimpleActivatedAbility — 13 cards — PARTIAL (steps 1–3 done, 4–6 resume after 00:50 UTC)
`addCost` on unknown ability variable. Steps 1–3 committed locally:
`3ccd8a0` (IR + codegen for 7 new Effect variants, Cost::SacrificeTarget,
CounterType::Wish, EntryReplacement::AlwaysTapped, plus the
SimpleActivatedAbility extractor) and `793ace1` (engine cost payment —
mana/discard/remove-counters/sacrifice-target — and target plumbing).
Gates green. Completed extraction: Voltaic Key, Quicksilver Amulet,
Nevinyrral's Disk (need verification bundles — see (f)). The other 10
still fail extraction, now naming their true blocker: Belbe's Portal
(locally-defined chosen-type filter), Command Beacon (CommandBeaconEffect),
Hammer of Purphoros (CreateTokenEffect), Hanweir Battlements (.setText
chained after MeldEffect), Horizon of Progress (AnyColorLandsProduceManaAbility
— its activated abilities parse), Moonsilver Key (custom predicate filter),
Mystic Forge (ExileCardsFromTopOfLibraryControllerEffect), Ring of Three
Wishes (EntersBattlefieldWithCountersAbility — activated ability parses),
Trading Post (CreateTokenEffect — other three abilities extract),
Trumpeting Carnosaur (Zone.HAND activation, unsupported by design).
GAP: Step 3's engine behavior has ZERO new unit tests — they still need
writing (spec in /tmp/saa-step3.md). RESUME after 00:50 UTC, in order:
(1) write the Step 3 unit tests, re-run gates; (2) Step 4: effect
resolution in apply_effects for the 7 new effects + unit tests; (3) Step 5:
goldfish (validate_runtime_ability/effect for Activated + new effects,
activation policy); (4) Step 6: scenarios in scenario.rs, then
verification bundles for Voltaic Key, Quicksilver Amulet, Nevinyrral's
Disk, regenerate reports, confirm Bello compile 39 → 42/100. Step prompts:
`/tmp/saa-step1.md`, `/tmp/saa-step2.md`, `/tmp/saa-step3.md`; steps 4–6
prompts not yet written. Sequence the resume AFTER the triggered family
commits, to avoid two agents editing engine.rs/goldfish.rs at once.
Comparison vs Spark slices: Claude is strong on design (caught the
exhaustive-match conflict, correct XMage-faithful calls, knew CR 605.1a)
but worse on completeness per call — Step 1 never ran its gates (cargo not
on PATH in its session) and Step 3 never ran gates and wrote no tests;
Spark slices each ran all gates green with tests before committing. Working
Claude invocation: `claude -p "<prompt>" --allowedTools "Edit,Write,Read,
Glob,Grep,Bash(cargo *),Bash(git status *),Bash(git diff *),Bash(git log *)"`
with PATH prepended with ~/.cargo/bin and a clean env (both OAuth env vars
unset); prompt must precede --allowedTools.

### (b) Triggered abilities — IN PROGRESS (Spark implementation, Claude rate-limited until 00:50 UTC)
Leaf subagent is implementing this family itself (Spark) while Claude is
limited, following the Spark slice pattern (implement + unit tests + all
gates green before commit). It also writes the missing Step 3 unit tests
first (spec /tmp/saa-step3.md), as a separate commit. Cards whose blockers
are unrepresented triggered abilities (often mixed with other blockers):
Bonehoard Dracosaur (FirstStrike + BeginningOfUpkeep), Coveted Jewel
(ETB + CovetedJewel trigger), Ghalta, Stampede Tyrant (ETB only). Also
underlies many chained-`addAbility` cards. Needs extractor + IR + engine
trigger resolution + goldfish policy + scenarios + mutations.

### (c) Spell abilities — 19 cards — "no mapped XMage ability constructor"
Abrade, Akroma's Memorial, Beast Within, Bootleggers' Stash, Burgeoning,
Chaos Warp, Commune with Dinosaurs, Cosmic Cube, Displaced Dinosaurs,
Heroic Intervention, Krosan Grip, Mole Module, Reckless Handling, Rings of
Brighthearth, The Immortal Sun, Tibalt's Trickery, Untimely Malfunction,
Vandalblast, Yavimaya, Cradle of Growth. Mostly `getSpellAbility`
instants/sorceries; several are permanents whose ability constructors will
become mapped once the triggered/static families exist — re-measure after
each family lands.

### (d) Static abilities — SimpleStaticAbility (GainAbilityControlled / Boost)
Overlaps group (c): Akroma's Memorial, Yavimaya, The Immortal Sun,
Bootleggers' Stash, Burgeoning, and others. Re-measure after (b)/(c).

### (e) Remaining — 15 cards
- Chained `addAbility` calls (parser gap; underlying abilities are
  triggered/static/activated families) — 10: Blinkmoth Urn, Coercive Portal,
  Conqueror's Flail, Deflecting Swat, Fanatic of Rhonas, Force of Vigor,
  Garruk's Uprising, Inventors' Fair, Mana Vault, The One Ring.
- Missing mana cost (multi-face) — 2: Cragcrown Pathway (ModalDoubleFaced),
  Monster Manual (Adventure).
- X mana cost ("invalid digit found in string") — 2: Finale of Devastation,
  Subterranean Tremors. Needs a ManaSymbol variant; invasive.
- Custom mana ability constructors — 2: Forsaken Monument
  (ForsakenMonumentTriggeredManaAbility), Utopia Sprawl
  (EnchantedTappedTriggeredManaAbility).
- `addAbility` on unknown variable — 2: The Mightstone and Weakstone,
  Wild Growth (aura/channel families).
- `addEffect` on unknown variable — 2: Aggravated Assault, Boseiju,
  Who Endures (sorcery-activated/channel).
- DFC, no public class — 1: Etali, Primal Conqueror (TransformCard).
- Channel statements — 1: Sokenzan, Crucible of Defiance.
- Saga — 1: Urza's Saga (unsupported library-search card class).
- Malformed addEffect — 1: Vaultborn Tyrant.
- Keywords — Tyrranax Rex (CantBeCountered / Ward / Toxic) — overlaps (b).

### (f) Verification artifact only — 4 cards
Stomping Ground — DONE (bundle complete, compiles). Still need bundles:
Unwinding Clock (batch agent, Claude-dependent, paused on the rate limit),
Voltaic Key, Quicksilver Amulet, Nevinyrral's Disk (activated steps 4–6,
after 00:50 UTC). Every newly extracting card needs its bundle generated
via the Claude generator before it compiles; extraction alone does not
count.

## Family order

(a) SimpleActivatedAbility [agent 1] → (b) Triggered abilities → (c) Spell
abilities → (d) Static abilities → (e) the rest (chained parser, DFCs,
sagas, X-costs, keywords, custom mana, channel, unknown-variable) → (f)
verification bundles for every newly extracting card, via the Claude
generator. Re-measure Bello extraction/compile after each family lands;
groups (c)/(d) will partly resolve as (b) lands.

## Families done

- (a) SimpleActivatedAbility, steps 1–3 (Dec 11): IR + codegen + extractor
  (`3ccd8a0`), engine cost payment + target plumbing (`793ace1`). Repo
  69 → 78/860 (+9, 0 lost); Bello extraction 40 → 43/100. Steps 4–6
  pending (Pro limit). Step 3 unit tests still missing.
- (f) Stomping Ground bundle (Dec 11): waiver recorded, bundle complete,
  Bello compile 38 → 39/100.

## Blockers

- Blood Moon / Blood Sun divergence — DECIDED, waived (see above).
- Claude Code Pro 5-hour limit — resets 00:50 UTC Dec 12. Blocks all
  Claude-dependent work (adapter generation, Claude-coded families) until
  then. Spark work continues.
- `native_self_entry` test failure (26 vs 28 scenarios) — pre-existing,
  caused by waiver commit 6ee7796. Must be fixed before all gates are
  green; fix as its own small step, not inside a family.

## Genuine stops (only these end the run before 100/100)

- Claude Code Pro subscription limits reached (5-hour session / weekly).
- Saved login expires (refresh token expires Jan 9, 2027).
- A design decision only Matthew can make blocks ALL remaining families.
