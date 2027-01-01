# Oracle experiments and data

[Strategy index](../strategy-oracle.md) · [Bello](bello.md) · [Baylen](baylen.md)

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
cd ../../..
```

- [cards.jsonl](cards.jsonl): one card per deck, keyed by `deck` and `name`.
  `status` is `no`, `partial`, `yes` or `held`. `scope` is `card`, `group` or
  `none`. `sources` uses the [index legend](../strategy-oracle.md); `T` denotes
  a policy comparison. Edit this catalog and run `python3 scripts/strategy_report.py`
  to refresh both Markdown tables. The introductions above the markers are hand-written.
- [studies.jsonl](studies.jsonl): one historical cohort per `id`, with first
  seed, requested seed count and recorded settings. Missing fields or `null`
  mean unknown. Cohorts can overlap; `subset_of` marks a reused holdout.
  The [line](../oracle-line-analysis.md), [mulligan and gap](../mulligan-oracle-audit.md)
  and [token](../baylen-oracle-audit.md) audits give the original revisions and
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
