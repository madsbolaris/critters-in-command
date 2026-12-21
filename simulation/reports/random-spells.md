# Bello goldfish: random spells (Gamble, Reckless Handling, Tibalt's Trickery), Dec 21, 2026

Before this slice all three cards were held and never cast (shortcut audit #7). They are now
cast by their own policies in `simulation/src/goldfish/random_spells.rs`.

## 1. Research

### Sources checked in this slice

- Gavin Verhey, "Risky Business", Wizards of the Coast, 2016-06-16
  (https://magic.wizards.com/en/news/feature/risky-business-2016-06-16). This is the only
  full article that works through a Gamble decision.
  - Its rule of thumb: "If you're in a strong position, you should take fewer risks."
  - Its worked example: with a two-card hand, Gamble has "a 50% chance" of discarding the
    tutored combo piece. It is right only when waiting is worse ("I'd much rather take
    winning on the spot half the time").
  - Its test for any risky play: "Which play will give me the best chance of winning the
    game?"
- MTGNexus, "Underused Cards in EDH" (https://www.mtgnexus.com/viewtopic.php?p=66921). The
  fetch failed, so only the search snippet was read. Points from it:
  - Gamble's discard risk depends on hand size: casting it from a full grip discards the
    needed card about 14% of the time.
  - Gamble is best early with a small hand.
  - Fetch something you can cast at once ("Mountain, Gamble for Crypt into Signet").
- EDHREC, Gamble (https://edhrec.com/cards/gamble). Its only deck-fit note: decks with
  graveyard recursion or discard payoffs gain most. About 8.4% inclusion, mostly mono-red.
- Playgroup.gg, Reckless Handling (https://playgroup.gg/cards/reckless-handling). The median
  cast turn is 5. Builds lean on artifact recursion or sacrifice payoffs.
- Scryfall, Tibalt's Trickery (https://scryfall.com/card/khm/153), for the exact text and
  legality: banned in Modern, legal in Commander.
- Draftsim (https://draftsim.com/?p=57665), PC Gamer
  (https://www.pcgamer.com/this-new-combo-in-magic-the-gathering-arena-is-so-devious-it-might-earn-a-ban)
  and TappedOut (https://tappedout.net/mtg-card/tibalts-trickery/).
  - The self-counter line: counter your own cheap or free spell, then cast the first nonland
    card with a different name for free.
  - Fodder is 0–1 mana or Phyrexian-mana spells.
  - In Commander the card is otherwise played as a red counterspell.

### Sources from Muse's seed research (in the brief, not re-fetched here)

- norerolls.co.uk Gamble article: cast it when both outcomes are fine, set it up instead of
  casting in a panic, use the tutored card at once, and treat the graveyard as a resource.
- tcgspikes on red tutors: with 4 other cards in hand, 1 in 5 discards the tutored card; an
  empty hand always discards it.
- Blue Farm primer: cast Gamble with an almost-empty hand, or fetch a card that is happy in
  the graveyard.
- magicthegathering.fyi on Tibalt's Trickery.

### What this means for Bello

1. **Discard EV.** The tutored card goes to hand before the random discard. There is no
   window in between (Gatherer rulings), so the tutored card is at risk too. With `n` other
   cards and additive values, casting gains `(n·V(target) − ΣV(others))/(n+1)`. Cast iff the
   target is worth more than the average card it may displace. Hand size cancels out.
   - The "small hand" and "full hand" advice agree once values are counted. A small hand
     helps only because the cards left in it are usually worth little.
   - An empty hand always loses the target.
   - The policy evaluates this exactly over the actual hand, every card equally likely. It
     does not use the linear shortcut, so land values can saturate.
2. **Graveyard as a resource: not applicable.** Bello's list has no recursion. Trading Post's
   artifact return is never activated (audit #10). No value is given to discarded cards.
3. **Use the tutored card immediately.** Measured below as the decisive rule. Fetching the
   deck's best card when it cannot be cast this turn is net negative.
4. **Deploy expendable cards first.** Measured below. Casting the tutor before the turn's
   other spells is clearly worse.
5. **Reckless Handling's 2 damage is compensation, not retention.** It is not counted as
   value. The exception: with an otherwise empty hand, the tutored artifact is certainly
   discarded, so the cast is taken when 2 damage defeats an opponent.
6. **Tibalt's Trickery.** Its real-game role is a counterspell. Goldfish opponents cast
   nothing, so holding it is exact under audit #1, and the self-flip is the only question.
   - The trade: a dead card (worth 0 in a goldfish game) plus mana that would otherwise go
     unspent, for a random free nonland card.
   - That card is cast only if it is a free-castable permanent. Otherwise it is declined and
     goes to the bottom with the other exiled cards.
   - In expectation the trade is never worse than holding.

## 2. Behavior

**Gamble / Reckless Handling** (`cast_random_tutor`, main-loop gate `random-tutor`):

- **When:** after `cast_next_permanent` and Coercive Portal, before Finale's tutor mode, in
  either main phase.
- **Payment:** before combat, it must not tap a creature that could attack.
- **Target:** among matching library cards that are not never-played and are castable with
  the mana left after paying, the one with the greatest positive expected gain. Ties go to
  the lowest instance id. If there is no such target, the spell is not cast.
- **Card values** (in the mana-value units the cast order and the other tutors already use):
  - a nonland card the goldfish can cast: its mana value;
  - never-played cards: 0;
  - playable lands: 2 each for the first two (a land drop is about a two-mana land-search
    sorcery), 0 after that.
- **Random discard:** a keyed pick on `RngStream::RandomDiscard`. Reckless Handling deals
  2 damage to each opponent if the discarded card is an artifact.

**Tibalt's Trickery** (`cast_trickery_flip`, gate `trickery-flip`):

- **When:** only after the activation policy finds nothing more to do, so it uses leftover
  mana only.
- **Fodder:** the cheapest dead card: a nonland never-played card, no `{X}`, no split second
  (Krosan Grip), and targets choosable on the battlefield. Typical fodder is Burgeoning,
  Heroic Intervention, Abrade, Untimely Malfunction, Beast Within, Chaos Warp, or Gamble /
  Reckless Handling when they have no positive target.
- **Payment:** both costs are planned and paid together.
- **Resolution, in XMage's order:**
  1. The fodder is countered.
  2. 1–3 cards are milled (`RngStream::RandomNumber`).
  3. Cards are exiled until a nonland card with a different name. It is cast free if it is a
     free-castable permanent, otherwise declined.
  4. The rest of the exiled cards go to the bottom in a keyed order (`RngStream::BottomOrder`).

**Classification:** for mulligans, bottoming, cleanup discards, and hand values the three
cards stay never-played. They are situational: counting them as live cards measured slower
(table, row B).

**Determinism:** each random outcome comes from its own stream as a pure function of
(seed, stream, index). `choose_keyed` depends only on the set of cards, not their order. It
is tested by `keyed_choice_ignores_card_order_and_other_streams` and by the replay equality
in `gamble_tutors_a_castable_card_then_discards_one_card_at_random_deterministically`.

## 3. Measurements

### 2k games, same seeds

All runs use `--max-turns 20`. The variants were run with temporary environment switches,
which have since been removed.

| Row | Variant | Mean | p95 | By t10 | Hash |
|-----|---------|------|-----|--------|------|
| 0 | Baseline (affeac8, held) | 9.107 | 12 | 88.40% | 105b3e8f |
| A | First draft: best-EV target (castable or not), random spells counted live for mulligans | 9.127 | 12 | 88.15% | 92f202b2 |
| B | A, random spells still counted never-played | 9.1025 | 12 | 88.75% | 0b2a60c5 |
| C | B without the tutor (flip only) | 9.0915 | 11 | 88.60% | 9d8bf4a8 |
| D | B with the target castable this turn **(adopted)** | 9.056 | 11 | 89.60% | 184996ac |
| E | D, but the tutor cast before the turn's other spells | 9.110 | 11 | 88.65% | 777f00ea |
| F | D without the EV gate (always cast for a castable target) | 9.083 | 11 | 89.25% | a4a1e393 |
| G | D without the Trickery flip | 9.071 | 11 | 89.35% | 5b90ab7e |
| H | D, land value 0 / 1 / 4 | 9.058 / 9.059 / 9.0555 | 11 | ≈89.6% | – |
| I | D, lands wanted 1 / 4 | 9.060 / 9.0595 | 11 | ≈89.55% | – |
| J | D, random tutors never used as Trickery fodder | 9.0585 | 11 | 89.60% | bcf4d148 |
| **K** | **Final: D with combined Trickery payment** | **9.055** | **11** | **89.60%** | **84edba1d** |

The land constants are flat within ±0.004 (rows H and I), so they are not tuned.

**Final 2k (row K):**

- Gamble / Reckless Handling: 648 casts. The tutored card was discarded 142 times (21.9%).
  The Reckless Handling artifact-discard damage happened 99 times.
- Trickery: 154 flips, 102 of them free casts (66%).
- Runtime: 9.1 s, against 8.2 s for the baseline.

### 9,999 games (`--max-turns 25`)

| Run | Mean | p95 | By t10 | Hash |
|-----|------|-----|--------|------|
| Baseline (affeac8) | 9.113 | – | 88.96% | 4165446b |
| Final | 9.059 | 11 | 90.14% | bf8a3c4d |

The baseline row is taken from the affeac8 commit message. Only its 2k hash was re-run here
and reproduced exactly.

**Final 9,999 run:**

- Gamble / Reckless Handling: 3,096 casts. The tutored card was discarded 689 times (22.3%).
  The damage happened 398 times.
- Trickery: 745 flips, 468 of them free casts (62.8%).
- Runtime: 49.7 s.

**Delta:** −0.052 mean on 2k and −0.054 on 9,999.

**Caveat:** the 2k seeds are a subset of the 9,999 seeds, so the 9,999 run is a larger
sample, not an independent holdout. Only rows D, E, F, and G were selection decisions; each
is a large effect relative to the flat constant sweeps.

## 4. Remaining approximations

- Card values are mana value plus a flat land value. They are not rollout-based.
- Trickery is never held up as interaction. That only matters once opponents cast spells
  (audit #1).
- A Trickery hit that is not a free-castable permanent is always declined. Examples: a
  sorcery such as Rampant Growth, an Aura, or an `{X}` card.
