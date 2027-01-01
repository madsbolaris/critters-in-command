//! Head-to-head games (goal 5): two compiled decks, each driven by its own planner, in one
//! two-player game on the verified engine (`engine::GameState`).
//!
//! Each seat is a `Planner` (`Planner::seat`) with `duel` set. The active seat holds the game
//! state and its partner (the other seat's planner); stack objects the partner's seat controls
//! are resolved by the partner (`Planner::resolve_stack`). The other seat acts at instant speed
//! after the active seat's upkeep (`opponent_window`, P30/P31, the same window the goldfish
//! gives the planner in passive opponents' turns), declares blockers (`blocks`) and otherwise
//! does nothing in the active seat's turn. Limits are named in `reports/shortcut-audit.md`
//! (D-rows) and `reports/archive/goldfish-rebuild.md`.
//!
//! Rules: two players at 40 life (Commander life total), the first player skips its first
//! draw (CR 103.8c), 21 combat damage from one commander loses (CR 704.5u, engine), and the
//! seat that starts alternates with the seed (odd seeds: seat 1 first).

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::engine::{self, GameState, ObjectId};
use crate::game;
use crate::ir::{CardDefinition, CardType};

use super::{Planner, engine_error, player_id};

const DUEL_SEATS: usize = 2;

/// One head-to-head game's result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DuelGame {
    pub seed: u64,
    /// The seat that took the first turn.
    pub first: usize,
    /// The winning seat; `None` at the turn limit.
    pub winner: Option<usize>,
    /// Own turns each seat started.
    pub own_turns: [u8; 2],
    /// How the loser lost: "life", "poison", "commander-damage", "empty-library", or
    /// "turn-limit".
    pub reason: &'static str,
    /// Blocks each seat declared, and blocks it declined only because the engine cannot
    /// resolve them (`blocks`: first strike, protection; shortcut audit D3).
    pub blocks: [u32; 2],
    pub blocks_declined_unsupported: [u32; 2],
    /// Attackers each seat held back from a non-lethal attack (`attack_worthwhile`).
    pub attackers_held: [u32; 2],
}

/// Play the head-to-head game for `seed`: `decks[seat]` is (deck, commander index). Seat 0
/// registers (and takes its opening hand) first, then seat 1, from one seeded generator.
pub fn play(decks: [(&[CardDefinition], usize); 2], seed: u64, max_turns: u8) -> Result<DuelGame> {
    let mut state = GameState::new(DUEL_SEATS);
    state.game.rng = game::DeterministicRng::new(seed);
    let mut seat0 = Planner::seat(state, decks[0].0, decks[0].1, 0)?;
    let state = std::mem::replace(&mut seat0.state, GameState::new(1));
    let mut seat1 = Planner::seat(state, decks[1].0, decks[1].1, 1)?;
    let first = (seed % 2) as usize;
    let mut state = std::mem::replace(&mut seat1.state, GameState::new(1));
    state.turn = 1;
    state.active_player = first;
    state.game.turn.number = 1;
    state.game.turn.active_player = player_id(first);
    let mut seats = [Box::new(seat0), Box::new(seat1)];
    for seat in &mut seats {
        seat.duel = true;
        // The Baylen oracle audit's tap-tokens rules are goldfish-only (their lethal test
        // ignores blockers; measured only against passive opponents): head-to-head keeps the
        // slice-13 policy (Jan 1, 2027).
        seat.tokens_policy = super::tokens::TokensPolicy::P24;
    }
    seats[first].skip_next_draw = true;
    let [seat0, seat1] = seats;
    let (mut active, partner) = if first == 0 {
        (seat0, seat1)
    } else {
        (seat1, seat0)
    };
    active.state = state;
    active.partner = Some(partner);
    let mut own_turns = [0u8; 2];
    let mut stats = Stats::default();
    loop {
        let me = active.me;
        if own_turns[me] >= max_turns {
            break;
        }
        own_turns[me] += 1;
        active.observe_knockouts();
        active.turns_played += 1;
        active
            .metrics
            .turns
            .push(super::super::metrics::TurnMetrics::default());
        active.duel_stats = Default::default();
        active.own_turn_start()?;
        if !finished(&mut active.state)? {
            // The other seat's instant-speed window after this upkeep (P30/P31).
            let mut other = active.partner.take().context("duel partner missing")?;
            std::mem::swap(&mut active.state, &mut other.state);
            let result = other.opponent_window();
            std::mem::swap(&mut active.state, &mut other.state);
            active.partner = Some(other);
            result?;
        }
        if !finished(&mut active.state)? {
            active.own_turn_rest()?;
        }
        stats.add(me, &active.duel_stats);
        if !finished(&mut active.state)? {
            active.record_turn_end()?;
            active.cleanup()?;
        }
        if finished(&mut active.state)? {
            break;
        }
        active.end_turn();
        // Hand the state and the turn to the other seat.
        let mut next = active.partner.take().context("duel partner missing")?;
        std::mem::swap(&mut active.state, &mut next.state);
        if next.state.active_player != next.me {
            bail!(
                "duel: turn passed to seat {} instead of seat {}",
                next.state.active_player,
                next.me
            );
        }
        next.partner = Some(active);
        active = next;
    }
    let state = &active.state;
    let mut winner = None;
    let mut reason = "turn-limit";
    for seat in 0..DUEL_SEATS {
        let eliminated = state
            .game
            .player(player_id(seat))
            .map_err(|error| anyhow!("{error:?}"))?
            .eliminated;
        if eliminated {
            let other = 1 - seat;
            if winner.is_some() {
                bail!("duel: both seats lost");
            }
            winner = Some(other);
            reason = loss_reason(state, seat)?;
        }
    }
    Ok(DuelGame {
        seed,
        first,
        winner,
        own_turns,
        reason,
        blocks: stats.blocks,
        blocks_declined_unsupported: stats.declined,
        attackers_held: stats.held,
    })
}

#[derive(Default)]
struct Stats {
    blocks: [u32; 2],
    declined: [u32; 2],
    held: [u32; 2],
}

impl Stats {
    /// `turn` is the active seat's counts for one of its turns: its held attackers, and the
    /// defending seat's blocks.
    fn add(&mut self, active: usize, turn: &DuelTurnStats) {
        let defender = 1 - active;
        self.held[active] += turn.attackers_held;
        self.blocks[defender] += turn.blocks;
        self.declined[defender] += turn.blocks_declined_unsupported;
    }
}

/// Per-turn duel counters kept on the active planner (`Planner::duel_stats`).
#[derive(Clone, Debug, Default)]
pub(crate) struct DuelTurnStats {
    pub attackers_held: u32,
    pub blocks: u32,
    pub blocks_declined_unsupported: u32,
}

/// Run the state-based player-loss check; whether a seat has lost.
fn finished(state: &mut GameState) -> Result<bool> {
    state.check_player_losses().map_err(engine_error)?;
    for seat in 0..DUEL_SEATS {
        if state
            .game
            .player(player_id(seat))
            .map_err(|error| anyhow!("{error:?}"))?
            .eliminated
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn loss_reason(state: &GameState, seat: usize) -> Result<&'static str> {
    let poison = state
        .game
        .player(player_id(seat))
        .map_err(|error| anyhow!("{error:?}"))?
        .poison;
    Ok(if state.players[seat].life <= 0 {
        "life"
    } else if poison >= 10 {
        "poison"
    } else if state
        .commander_damage
        .iter()
        .any(|(player, _, total)| *player == seat && *total >= engine::COMMANDER_DAMAGE_LETHAL)
    {
        "commander-damage"
    } else if state.players[seat].attempted_empty_draw {
        "empty-library"
    } else {
        "other"
    })
}

/// Power, toughness left (toughness minus marked damage), indestructible, and the combat
/// keywords the engine's blocked damage refuses (first strike, double strike, protection).
struct Fighter {
    power: i32,
    toughness_left: i32,
    indestructible: bool,
    trample: bool,
    menace: bool,
    unsupported: bool,
}

fn fighter(
    state: &GameState,
    sources: &[(ObjectId, &CardDefinition)],
    id: ObjectId,
) -> Result<Fighter> {
    let characteristics = state
        .characteristics_for(sources, id)
        .map_err(engine_error)?;
    let card = state
        .registered_permanents
        .iter()
        .find_map(|(card, object)| (*object == id).then_some(*card))
        .context("duel: combat permanent is not registered")?;
    let marked = state
        .game
        .object(card)
        .map_err(|error| anyhow!("{error:?}"))?
        .marked_damage;
    Ok(Fighter {
        power: characteristics.power,
        toughness_left: characteristics.toughness - i32::try_from(marked).unwrap_or(i32::MAX),
        indestructible: characteristics.indestructible,
        trample: characteristics.trample,
        menace: characteristics.menace,
        unsupported: characteristics.first_strike
            || characteristics.double_strike
            || !characteristics.protection_from.is_empty()
            || (characteristics.combat_damage_draw > 0 && characteristics.trample),
    })
}

/// The untapped creatures `seat` controls (by object id).
fn untapped_creatures(
    state: &GameState,
    sources: &[(ObjectId, &CardDefinition)],
    seat: usize,
) -> Result<Vec<ObjectId>> {
    let mut creatures = Vec::new();
    for (card, id) in &state.registered_permanents {
        if state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
            continue;
        }
        let Some(permanent) = state.permanents.get(id) else {
            continue;
        };
        if permanent.controller != seat || permanent.tapped {
            continue;
        }
        let characteristics = state
            .characteristics_for(sources, *id)
            .map_err(engine_error)?;
        if characteristics.card_types.contains(&CardType::Creature) {
            creatures.push(*id);
        }
    }
    Ok(creatures)
}

fn kills(attacker: &Fighter, blocker: &Fighter) -> bool {
    !blocker.indestructible && attacker.power >= blocker.toughness_left.max(1)
}

/// Attack policy (shortcut audit D2): a non-lethal attack holds back `attacker` when one
/// untapped potential blocker of the defending seat would kill it and survive.
pub(super) fn attack_worthwhile(state: &GameState, attacker: ObjectId) -> Result<bool> {
    let sources = state.registered_sources();
    let me = state
        .permanents
        .get(&attacker)
        .context("duel: attacker missing")?
        .controller;
    let attacking = fighter(state, &sources, attacker)?;
    for defender in (0..state.players.len()).filter(|seat| *seat != me) {
        for blocker in untapped_creatures(state, &sources, defender)? {
            if !state
                .can_block(&sources, attacker, blocker)
                .map_err(engine_error)?
            {
                continue;
            }
            let blocking = fighter(state, &sources, blocker)?;
            if kills(&blocking, &attacking) && !kills(&attacking, &blocking) && !attacking.menace {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Block policy of the defending seat (shortcut audit D1), over the attackers in `assignment`
/// order (largest first): first every block where the blocker survives (preferring one that
/// also kills the attacker, then the smallest such blocker); then, while the unblocked damage
/// would be lethal (life, or 21 commander damage), chump the largest unblocked attacker with
/// the smallest remaining blocker. Menace attackers are never blocked; blocks the engine's
/// blocked damage cannot resolve (first strike, double strike, protection) are declined and
/// counted. Returns (attacker, blocker) pairs.
pub(super) fn blocks(
    state: &GameState,
    assignment: &[(ObjectId, usize, bool)],
    stats: &mut DuelTurnStats,
) -> Result<Vec<(ObjectId, ObjectId)>> {
    let Some((_, defender, _)) = assignment.first() else {
        return Ok(Vec::new());
    };
    let defender = *defender;
    let sources = state.registered_sources();
    let mut available = untapped_creatures(state, &sources, defender)?;
    let mut fighters = BTreeMap::new();
    for id in available
        .iter()
        .chain(assignment.iter().map(|(id, _, _)| id))
    {
        fighters.insert(*id, fighter(state, &sources, *id)?);
    }
    let legal = |attacker: ObjectId, blocker: ObjectId| -> Result<bool> {
        state
            .can_block(&sources, attacker, blocker)
            .map_err(engine_error)
    };
    let mut pairs: Vec<(ObjectId, ObjectId)> = Vec::new();
    // Value blocks: the blocker survives.
    for (attacker, _, _) in assignment {
        let attacking = &fighters[attacker];
        if attacking.menace || attacking.power <= 0 {
            continue;
        }
        let mut best: Option<(bool, i32, ObjectId)> = None;
        for blocker in &available {
            if !legal(*attacker, *blocker)? {
                continue;
            }
            let blocking = &fighters[blocker];
            if kills(attacking, blocking) {
                continue;
            }
            if attacking.unsupported || blocking.unsupported {
                stats.blocks_declined_unsupported += 1;
                continue;
            }
            let key = (
                kills(blocking, attacking),
                -(blocking.power + blocking.toughness_left),
                *blocker,
            );
            if best.is_none_or(|current| (key.0, key.1) > (current.0, current.1)) {
                best = Some(key);
            }
        }
        if let Some((_, _, blocker)) = best {
            available.retain(|id| *id != blocker);
            pairs.push((*attacker, blocker));
        }
    }
    // Survival chumps while the unblocked damage is lethal.
    let life = state.players[defender].life;
    loop {
        let mut damage = 0i32;
        let mut commander_threat = false;
        for (attacker, _, _) in assignment {
            let attacking = &fighters[attacker];
            let through = match pairs.iter().find(|(blocked, _)| blocked == attacker) {
                None => attacking.power.max(0),
                Some((_, blocker)) if attacking.trample => {
                    (attacking.power - fighters[blocker].toughness_left.max(0)).max(0)
                }
                Some(_) => 0,
            };
            damage += through;
            if through > 0 && is_commander(state, *attacker)? {
                let dealt = state
                    .commander_damage
                    .iter()
                    .filter(|(player, card, _)| {
                        *player == defender
                            && state.registered_permanents.get(card) == Some(attacker)
                    })
                    .map(|(_, _, total)| *total)
                    .sum::<u32>();
                if dealt + u32::try_from(through).unwrap_or(u32::MAX)
                    >= engine::COMMANDER_DAMAGE_LETHAL
                {
                    commander_threat = true;
                }
            }
        }
        if damage < life && !commander_threat {
            break;
        }
        let Some(attacker) = assignment
            .iter()
            .map(|(id, _, _)| *id)
            .find(|id| !pairs.iter().any(|(blocked, _)| blocked == id) && !fighters[id].menace)
        else {
            break;
        };
        let mut chosen: Option<(i32, ObjectId)> = None;
        for blocker in &available {
            if !legal(attacker, *blocker)? {
                continue;
            }
            if fighters[&attacker].unsupported || fighters[blocker].unsupported {
                stats.blocks_declined_unsupported += 1;
                continue;
            }
            let value = fighters[blocker].power + fighters[blocker].toughness_left;
            if chosen.is_none_or(|(best, _)| value < best) {
                chosen = Some((value, *blocker));
            }
        }
        let Some((_, blocker)) = chosen else {
            break;
        };
        available.retain(|id| *id != blocker);
        pairs.push((attacker, blocker));
    }
    stats.blocks += pairs.len() as u32;
    Ok(pairs)
}

fn is_commander(state: &GameState, id: ObjectId) -> Result<bool> {
    let Some(card) = state
        .registered_permanents
        .iter()
        .find_map(|(card, object)| (*object == id).then_some(*card))
    else {
        return Ok(false);
    };
    Ok(state
        .game
        .card(card)
        .map_err(|error| anyhow!("{error:?}"))?
        .commander)
}

/// Head-to-head benchmark output (`head-to-head` command).
#[derive(Clone, Debug, Serialize)]
pub struct DuelBenchmark {
    pub engine: &'static str,
    pub seats: [String; 2],
    pub games: usize,
    pub max_turns: u8,
    pub elapsed_ms: u128,
    pub completed_games: usize,
    /// Games each seat won, and turn-limit draws.
    pub wins: [usize; 2],
    pub draws: usize,
    /// Wins by seat when that seat went first / second.
    pub wins_on_the_play: [usize; 2],
    pub wins_on_the_draw: [usize; 2],
    pub loss_reasons: BTreeMap<String, usize>,
    /// Mean own turns of the winner in won games, per winning seat.
    pub mean_winner_own_turns: [f64; 2],
    pub blocks: [u64; 2],
    pub blocks_declined_unsupported: [u64; 2],
    pub attackers_held: [u64; 2],
    /// Seeds whose game stopped with an error (fail closed), with the error.
    pub failures: BTreeMap<String, Vec<u64>>,
    pub result_sha256: String,
}

/// Play seeds 1..=games of `seat0` against `seat1` (compiled decks with their commanders).
/// Every seed is a pure function of the two decks and the seed. Games that stop with an
/// error are listed in `failures`, never counted as results.
pub fn benchmark(
    seat0: (&Path, &str),
    seat1: (&Path, &str),
    games: usize,
    max_turns: u8,
) -> Result<DuelBenchmark> {
    let mut decks = Vec::new();
    for (path, commander) in [seat0, seat1] {
        let deck = super::load_planner_deck(path, commander)?;
        decks.push((deck.definitions, deck.commander_index));
    }
    let started = Instant::now();
    let threads = std::env::var("CIC_THREADS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
        .max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut outcomes: Vec<(u64, Result<DuelGame>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if index >= games {
                            break;
                        }
                        let seed = index as u64 + 1;
                        local.push((
                            seed,
                            play(
                                [(&decks[0].0, decks[0].1), (&decks[1].0, decks[1].1)],
                                seed,
                                max_turns,
                            ),
                        ));
                    }
                    local
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("duel worker panicked"))
            .collect()
    });
    outcomes.sort_by_key(|(seed, _)| *seed);
    let mut hasher = Sha256::new();
    let mut wins = [0usize; 2];
    let mut draws = 0;
    let mut on_play = [0usize; 2];
    let mut on_draw = [0usize; 2];
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    let mut winner_turns = [0u64; 2];
    let mut blocks = [0u64; 2];
    let mut declined = [0u64; 2];
    let mut held = [0u64; 2];
    let mut failures: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut completed = 0;
    for (seed, outcome) in outcomes {
        let game = match outcome {
            Ok(game) => game,
            Err(error) => {
                failures.entry(format!("{error:#}")).or_default().push(seed);
                continue;
            }
        };
        completed += 1;
        hasher.update(serde_json::to_vec(&game)?);
        match game.winner {
            Some(seat) => {
                wins[seat] += 1;
                if game.first == seat {
                    on_play[seat] += 1;
                } else {
                    on_draw[seat] += 1;
                }
                winner_turns[seat] += u64::from(game.own_turns[seat]);
            }
            None => draws += 1,
        }
        *reasons.entry(game.reason.to_string()).or_default() += 1;
        for seat in 0..2 {
            blocks[seat] += u64::from(game.blocks[seat]);
            declined[seat] += u64::from(game.blocks_declined_unsupported[seat]);
            held[seat] += u64::from(game.attackers_held[seat]);
        }
    }
    let mean = |seat: usize| {
        if wins[seat] == 0 {
            0.0
        } else {
            winner_turns[seat] as f64 / wins[seat] as f64
        }
    };
    Ok(DuelBenchmark {
        engine: "verified engine (engine::GameState) + two planners",
        seats: [seat0.1.to_string(), seat1.1.to_string()],
        games,
        max_turns,
        elapsed_ms: started.elapsed().as_millis(),
        completed_games: completed,
        wins,
        draws,
        wins_on_the_play: on_play,
        wins_on_the_draw: on_draw,
        loss_reasons: reasons,
        mean_winner_own_turns: [mean(0), mean(1)],
        blocks,
        blocks_declined_unsupported: declined,
        attackers_held: held,
        failures,
        result_sha256: format!("{:x}", hasher.finalize()),
    })
}
