# Bello deck — progress to 100/100

Goal: Bello 100/100 compile (`compile-deck` accepts every card) AND a full
`benchmark-goldfish` run end to end, with all repo gates passing
(fmt, clippy, cargo test, Python xmage-adapter tests, verify-phase1).
Branch: `simulator/coverage-dual-lands`. Local commits only — do NOT push
(pushing needs Matthew's explicit approval).

## Current state (Dec 11, 2026, baseline before the autonomous run)

- Repo-wide: **69/860 supported** (786 unsupported, 5 missing, 0 ambiguous).
- Bello: **40/100 extraction, 38/100 compile** (62 unsupported).
- Branch HEAD: `840f6d0` (Claude Code adapter-generation backend), 4 commits
  ahead of origin, not pushed.
- Pinned XMage: `9baa6fdd` (Oct 4, 2026). Offline Maven repo populated.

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

### (a) SimpleActivatedAbility — 13 cards — IN PROGRESS by agent (1)
`addCost` on unknown ability variable. Belbe's Portal, Command Beacon,
Hammer of Purphoros, Hanweir Battlements, Horizon of Progress, Moonsilver
Key, Mystic Forge, Nevinyrral's Disk, Quicksilver Amulet, Ring of Three
Wishes, Trading Post, Trumpeting Carnosaur, Voltaic Key.

### (b) Triggered abilities — next free family
Cards whose blockers are unrepresented triggered abilities (often mixed with
other blockers): Bonehoard Dracosaur (FirstStrike + BeginningOfUpkeep),
Coveted Jewel (ETB + CovetedJewel trigger), Ghalta, Stampede Tyrant (ETB
only). Also underlies many chained-`addAbility` cards. Needs extractor + IR
+ engine trigger resolution + goldfish policy + scenarios + mutations.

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

### (f) Verification artifact only — 2 cards — IN PROGRESS by agent (2)
Stomping Ground, Unwinding Clock — extracted, need adapter + live fixture
(`live.json`). Every newly extracting card needs its bundle generated via
the Claude generator before it compiles; extraction alone does not count.

## Family order

(a) SimpleActivatedAbility [agent 1] → (b) Triggered abilities → (c) Spell
abilities → (d) Static abilities → (e) the rest (chained parser, DFCs,
sagas, X-costs, keywords, custom mana, channel, unknown-variable) → (f)
verification bundles for every newly extracting card, via the Claude
generator. Re-measure Bello extraction/compile after each family lands;
groups (c)/(d) will partly resolve as (b) lands.

## Families done

(none yet in the autonomous run)

## Blockers

- Blood Moon / Blood Sun divergence — DECIDED, waived (see above).
- (none other yet)

## Genuine stops (only these end the run before 100/100)

- Claude Code Pro subscription limits reached (5-hour session / weekly).
- Saved login expires (refresh token expires Jan 9, 2027).
- A design decision only Matthew can make blocks ALL remaining families.
