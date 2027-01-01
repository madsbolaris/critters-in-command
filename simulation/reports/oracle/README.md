# Oracle experiments and data

[Strategy index](../README.md) · [Bello](bello.md) · [Baylen](baylen.md)

## GitHub Actions

**Actions → Oracle matrix → Run workflow** runs on the owner's Mac from `main`.
Select `gap`, `line`, `mulligan` or `tokens`, then enter just the flags on one
line, e.g. `--kinds cast,land --seeds 5 --salts 4,12`. The form defaults to a
one-seed smoke test. Replace the default flags for research runs. Dispatch
executes immediately; preview the combinations locally before large runs.

The Mac uploads the raw outputs and a batch journal. A GitHub-hosted job
appends completed arms to [runs.jsonl](runs.jsonl), even if a later arm fails.
`run_id` and `artifact_id` identify the Actions run and its download. Retain
the download for long-term analysis before the artifact expires.

Goldfish publishes [benchmarks.jsonl](benchmarks.jsonl) separately: one row per
measured `main` revision and deck, including cache hits. Use `status` to distinguish
`cached` from `simulated`, `result_sha256` to identify identical outcomes and
`milestones.third_knockout_turn` for win timing. Full per-turn distributions
remain in the Goldfish artifact. PRs publish artifacts only.

**Strategy reports** checks the catalog against the decklists and compiled decks,
and rejects stale generated tables on PRs. On `main` it regenerates the guides,
research tables and planner coverage, validates them and commits changes.
Human review determines strategy ratings, policy limitations and study verdicts.
Pull `main` before editing shared logs.

## Refresh reports

```sh
(cd simulation && cargo build --release --locked)
python3 scripts/strategy_report.py
python3 scripts/research_report.py --coverage
PYTHONPATH=tests python3 -m unittest test_documentation test_oracle_matrix test_goldfish_report
```

Omit `--coverage` to refresh only the research tables. Add `--check` to
compare generated research output without writing it.

## Query the data

Each file contains one JSON object per line. Stream it with `jq` or Python's
`for line in file: row = json.loads(line)`. Run these examples from the repo root:

```sh
cd simulation/reports/oracle
# Which Baylen cards lack both a policy and a documented test?
jq -r 'select(.deck=="baylen" and .status=="no" and .scope=="none") | .name' cards.jsonl
# Which historical opening hands were resampled, and how often?
jq 'select(.test=="mulligan" and .params.salts>0) | {first,seeds,params}' studies.jsonl
# Which gap recipes produced observations? Drop smoke tests and censuses.
jq -r 'select((.smoke|not) and .method=="gap" and .metrics.rows>0) | .recipe' runs.jsonl
# Compare Baylen win timing by revision.
jq -r 'select(.deck=="baylen") | [.revision,.status,.milestones.third_knockout_turn.mean] | @tsv' benchmarks.jsonl
# Current policy boundaries referencing Baylen and rejected experiments.
jq -r 'select(.status=="current" and (.cards | index("Baylen, the Haymaker"))) | .id' limitations.jsonl
jq -r 'select(.status=="rejected") | [.id,.change,.delta] | @tsv' findings.jsonl
cd ../../..
```

- [coverage.jsonl](coverage.jsonl): one Rust preflight result per deck and
  card, with held reasons or unsupported abilities. See [coverage](../planner-coverage.md).
- [limitations.jsonl](limitations.jsonl): one planner or duel rule per audit
  ID, with impact, remedy and current/resolved status. `cards` indexes named
  examples and strategy cross-references; general rules can affect other cards.
  See [planner limitations](../shortcut-audit.md) and the [legacy audit](../archive/legacy-shortcuts.md).
- [findings.jsonl](findings.jsonl): [policy decisions](../findings.md) with
  evidence, verdict, turn delta, sample size `n` and standard error `se`.
  Nulls mean unavailable, not zero. Historical studies retain the original context.
- [cards.jsonl](cards.jsonl): one card per deck, keyed by `deck` and `name`.
  `status` is `no`, `partial`, `yes` or `held`. `scope` is `card`, `group` or
  `none`. `sources` uses the [index legend](../README.md); `T` denotes
  a policy comparison. Edit this catalog and run `python3 scripts/strategy_report.py`
  to refresh both Markdown tables. The introductions above the markers are hand-written.
- [studies.jsonl](studies.jsonl): one historical cohort per `id`, with first
  seed, requested seed count and recorded settings. Missing fields or `null`
  mean unknown. Cohorts can overlap; `subset_of` marks a reused holdout.
  The [line](../research/bello/oracle-line-analysis.md), [mulligan and gap](../research/bello/mulligan-oracle-audit.md)
  and [token](../research/baylen/baylen-oracle-audit.md) audits give the original revisions and
  interpretation. For Baylen, p24 = spare/always, datt = attackers/always,
  catt = attackers/lethal, guarded = guarded/lethal.
- [runs.jsonl](runs.jsonl): one successful matrix arm per line, with the
  revision, exact `params` (including `first` and `seeds`), numeric `metrics`
  and replay `recipe`. `output` identifies the UTC batch and file under local
  `simulation/target/oracle/`. Commit the log to share it. Keep the local diff
  for `+dirty` revisions. The original nine entries are marked `smoke`.
  Use `--smoke` for future CLI checks. Zero rows mean no eligible decisions.

Review actual alternatives before updating card evidence. Use
[oracle_analysis.py](../../../scripts/oracle_analysis.py) for raw line results
and [mulligan_analysis.py](../../../scripts/mulligan_analysis.py) for hands and gaps.

## Run a matrix

From the repository root, preview first. Add `--run` to execute locally.
Replay an arm with `python3 scripts/oracle_matrix.py <recipe> --run`.
Comma lists form a Cartesian product, including separate steps or kinds.
`--kinds all` samples every available kind in one pass. Use `gap --help` for
the vocabulary. Start small: the six-arm token example costs 2,400 games.

```sh
python3 scripts/oracle_matrix.py mulligan --steps 0,1,2 --bottoms 0,1 --salts 4,12 --seeds 5
python3 scripts/oracle_matrix.py gap --kinds cast,land,payment --first 400001 --seeds 10 --salts 4,12
python3 scripts/oracle_matrix.py gap --mode versus --kinds block --per-kind 1000 --salts 0
python3 scripts/oracle_matrix.py line --beam 4,8 --depth 1,2 --budget 3000 --seeds 5
python3 scripts/oracle_matrix.py tokens --draw spare,attackers --pump always,never,lethal --seeds 400
python3 scripts/oracle_matrix.py tokens --draw attackers,guarded --pump lethal --first 401 --seeds 2000
python3 scripts/oracle_matrix.py tokens --mana normal,0,20,off --seeds 10
```

- `line` explores combinations of deviations. Its budget limits deeper search;
  first-level alternatives and resampling can exceed it. `gap` samples individual
  decisions spaced along the policy line. Cast can include hold beyond the
  option cap. Zero gap salts count opportunities only.
- `mulligan --steps 2 --bottoms 1` tries all distinct one-card bottoms.
  The cap controls how many required bottoms qualify for enumeration;
  zero keeps the policy choice. Zero salts gives known-order results only.
- `tokens` compares fixed Baylen policies on identical seeds. Pair TSVs by
  seed and check outcomes before comparing turns. Use new seeds for confirmation.
