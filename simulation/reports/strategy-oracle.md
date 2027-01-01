# Goldfish strategy and oracle coverage

| Deck | Strategy and implementation | Research |
|---|---|---|
| Bello | [Dumpster Dig](oracle/bello.md) | [Legacy line search](oracle-line-analysis.md) and [mulligans and gaps](mulligan-oracle-audit.md) |
| Baylen | [Somebunny Brought the Whole Warren](oracle/baylen.md) | [Token policy comparisons](baylen-oracle-audit.md) |

[Run experiments and query data](oracle/README.md) · [Cards](oracle/cards.jsonl) · [Historical studies](oracle/studies.jsonl) · [Run log](oracle/runs.jsonl) · [Benchmarks](oracle/benchmarks.jsonl)

Scope: the two compiled player lists at `f1e8683`. Each row gives a proposed play
and its payoff, not a claim of proven optimality. The goal is the earliest win
against three passive opponents using only information available to the pilot.
Interaction rows explain the live-table use so a goldfish hold is distinguishable
from a missing proactive line.

**Implemented** rates the named strategy in the [verified planner](../src/goldfish/planner/mod.rs):
**Yes** = the stated rule or automatic interaction is present; **Partial** = a
simpler rule, only one mode, or missing sequencing; **No** = no policy for that
play; **Held** = deliberately unused against passive opponents. P numbers refer
to the [policy audit](shortcut-audit.md). [Card support](planner-coverage.md)
only establishes that the engine can handle the card.

**Oracle** is scoped to the decision after the code. **L** = Bello's [legacy
line search](oracle-line-analysis.md); **G** = legacy [decision gap and follow-up
experiments](mulligan-oracle-audit.md); **T** = Baylen [policy comparison](baylen-oracle-audit.md),
not an oracle search. **Group** means the decision class was tested, not that
this card was individually tested. **None** = no documented card-specific test
of this play. Even a measured cast order says nothing about alternative uses
of the same card. Neither current deck has exhaustive verified-planner search.

## Decision coverage

| Decision | Bello evidence | Baylen evidence and gaps |
|---|---|---|
| London mulligan and bottoms | G: fitted keep model and bottom ranking, retested after fixes. L: future-aware alternatives. | Same opening routine, no Baylen keep or bottom audit. Test color access, first Hare vs multiples and enabler density. |
| Lands and payments | L/G: land order, search, Aura colors, fetch and shock timing, preserving Saga and Petal. | No oracle. Compare white demand, filter activation and convoke vs Baylen mana. |
| Cast, hold or pass | L/G: engine priority, ramp vs commander, forced casts, cleanup discard. | No oracle. Compare maker first vs doubler first, hold X mana and wait for Vitalize value. |
| Tutors and abilities | G: sampled search targets, Finale X, equip, untap and copy decisions. Random discard is chance, not a player choice. | T: commander draw, pump and mana rules. No individual tap-target, Chord target or Halo Fountain search. |
| Combat | G: attack targets, extra-combat gate; versus block census found no alternatives. | T: preserving an already lethal attack. No attacker allocation, repeated pump or blocker-aware search. |
| Other turns and interaction | Ring and Forge have upkeep actions. No general priority or removal oracle. | No study of Muse cycles, end-step makers, Vitalize timing or responses to removal. |

## Historical experiments

[Study cohorts](oracle/studies.jsonl) record seed ranges, settings and results
from the three audits above. Bello's 200-seed pilot found lines averaging
7.655 turns against 9.030 for the policy with full knowledge of future draws.
The [gap audit](mulligan-oracle-audit.md#changes-tried-from-the-gap-data)
tests which improvements survived resampling and independent holdouts.
Open choices include Mightstone modes, Etali cast subsets, Trading Post
discard and Belbe's Portal puts.

Baylen's guarded draw saved 0.020 turns over unguarded attacker draws on
seeds 2401–9999. The [run log](oracle/runs.jsonl) tracks new experiments
separately from these historical comparisons.
