# Engine and card bundles

[Simulator](../README.md) · [Reports](../reports/README.md)

XMage is a build-time and verification oracle only. Simulated games do not
start XMage, a JVM, or another process. Card behavior is compiled into Rust
definitions under `src/generated/` and executed by the local Rust engine.

## Card bundles

Each card's pinned source and verification artifacts are kept together:

```text
references/xmage/cards/<card-slug>/
  card.json
  source.java
  scenarios.json
  adapter-guidance.md
  live.json
```

The XMage license remains shared at `references/xmage/LICENSE`.
Bundle slugs keep possessives together by omitting apostrophes, for example
`Nature's Lore` uses `natures-lore`; other word separators become hyphens.
Class lookup and slugs normalize Unicode diacritics, so `Lim-Dûl's Vault`
matches `LimDulsVault` and uses `lim-duls-vault`; display names remain intact.

## Land searches and entry choices

The reusable native runtime includes resolution-time land searches,
library shuffling, intrinsic keyword layers, and self-entry replacements.
Putting a searched land onto the battlefield does not consume a land play.
Entry replacements are not stack-using triggers or additional casting costs:
Mox Diamond's optional land discard is evaluated on each entry, while Spire
Garden checks its controller's active opponent count at entry.
Activated fetch searches pay tap, life, and sacrifice costs before their
counterable stack resolution; countering does not refund costs, and resolution
uses the captured controller after the source leaves or changes zones.
Mana planning evaluates alternative source modes against colored requirements
and tracks activation damage as well as life payments. Tap-symbol availability
is shared with fetch activations, including controller, abilities, and sickness.
Each-opponent life-gain effects enumerate active recipients rather than assuming
fixed seats or healing players who already left the game.
Optional shockland entry payments debit the entering controller only when
chosen and legal, never untap a land forced to enter tapped, and apply again
on reentry. Search resolution exposes entry choices and is transactional.
The goldfish policy declines payments that would lose the player or cannot
prevent a forced tapped entry; exact-life payments remain legal in the rules
layer. Source extraction distinguishes a land's explicit null mana cost from
a nonland card with no mana cost, which is not silently treated as a free spell.
The native `ConserveLife` entry policy evaluates each searched card against the
life remaining after previous entries. Multi-land searches therefore retain
their declared selection limit without suicidal or forced-tapped life payments.

Additional land-play permissions are recomputed from live battlefield sources
and their current controllers, separately from each player's base allowance.
Ability loss, departure, control changes, and reentry do not refund plays already
used. Land plays require the active player's main phase, an empty spell and
ability stack, and a land in that player's hand; failed entries are atomic.
The main-phase policy reevaluates permissions after resolving each permanent,
so casting Exploration can enable another land immediately. Searches put lands
onto the battlefield without consuming a land play.

## Spell costs

Generic spell-cost reductions use live sources, current controller, spell type,
and intact abilities. They reduce neither colored symbols nor explicit
colorless symbols, and never change printed mana value (including Bello's
animation threshold). Mandatory reductions stack with independently selectable
optional reductions; missing, excessive, and unused explicit choices are errors.
Commander tax is included before discounting, only for command-zone casts.
Mana planning and actual casting share the derived cost. Sources in hand,
on the stack, or departed from the battlefield cannot discount themselves.
The importer selects the existing Commander-duel harness for these cards so
their independent live suites can exercise actual command-zone tax behavior.
These mechanics do not imply that every card in a deck is supported; the
compiler and runtime [verification gates](verification.md) remain mandatory.

## Untap steps

Untap steps use one shared native rules path for the deck player and
surviving opponents; eliminated players are skipped when advancing turns.
The untap API separates an actual new step from repeated evaluation of the
same step, including additional untap steps within one turn. It respects
resolved current card types and typed restrictions (controller's step, any
untap step, or any untap), and stun counters replace an untap attempt without
untapping the permanent. Multiple permissions do not duplicate the attempt.
Untapping neither uses the stack nor generates mana. The legacy wrapper also
rejects a genuinely pending noncard ability stack.

Unwinding Clock exercises this behavior in the [live fixture](../references/xmage/cards/unwinding-clock/live.json) and Rust regressions. Resolved type overrides and untap restrictions are
shared rules-state inputs, not a claim that every type-changing or restricting
card, the complete layer system, or passive-opponent draws/land plays is already
implemented. The live suite also checks extra beginning phases and redundant
permissions with stun counters; oracle discrepancies must not be disguised
by weakening those expectations.

## Commander rules

Engine additions used by the planner (verified-engine API, slice 2): commander casting from
the command zone with tax (`CastOrigin::Command`, `Event::CastFromCommandZone`, CR 903.8),
`casting_cost_for` (read-only cost query), `empty_mana_pools` (CR 500.4) and
`check_player_losses` (CR 704.5a–c). One rules limit: CR 800.4a (a departed player's objects
leave the game) is not modelled, which is irrelevant while the opponents have no objects (P1).

Slice 37b engine addition: commander damage (CR 903.10a / 704.5u, `GameState.commander_damage`,
21 from one commander loses at `check_player_losses`). It closes a rules gap against the old
runtime (which had it). It is not an approximation.
