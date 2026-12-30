//! Tibalt's Trickery's flip on the verified engine (shortcut audit P41, old runtime
//! `random_spells::cast_trickery_flip`). Tried once nothing else uses the turn's mana (after
//! the activations): cast the cheapest fodder card, then Trickery targeting it. Fodder: a
//! card in hand the planner never plays (a held spell, `coverage::HELD_BY_POLICY`), with a
//! plain mana cost, no split second, and a mode/target the engine accepts (tried: no target,
//! then each own permanent, each mode in order). Both costs are planned together; before
//! combat no mana comes from a creature that could attack. The Trickery resolves with the
//! engine (`resolve_top_with_trickery_choice`): the random 1-3 is a draw of
//! `RngStream::RandomNumber`; the hit (the first nonland card past the milled ones whose name
//! differs from the fodder's, read only as the engine reveals it) is cast free if it is a
//! permanent the planner casts (`discover::free_castable`), otherwise declined; the rest go to
//! the bottom in a keyed random order (`RngStream::BottomOrder`). The fodder is countered.

use anyhow::{Result, anyhow};

use super::{CardType, Planner, coverage, engine_error, mana, mana_value, player_id};
use crate::engine::{self, TrickeryChoice};
use crate::game::{self, CardInstanceId, RngStream};
use crate::ir::{CardDefinition, Effect, ManaSymbol};

pub(super) fn is_trickery(definition: &CardDefinition) -> bool {
    crate::ir::is_tibalts_trickery_card(definition)
}

fn is_fodder(definition: &CardDefinition) -> bool {
    !definition.card_types.contains(&CardType::Land)
        && coverage::HELD_BY_POLICY
            .iter()
            .any(|(name, _)| *name == definition.name)
        && !definition.mana_cost.is_empty()
        && !definition.mana_cost.contains(&ManaSymbol::X)
        && !definition
            .abilities
            .iter()
            .any(|ability| ability.effects.contains(&Effect::SplitSecond))
        && definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
}

impl Planner {
    pub(super) fn cast_trickery_flip(&mut self) -> Result<bool> {
        let hand = self.hand();
        let Some(trickery) = hand
            .iter()
            .copied()
            .find(|card| self.definition(*card).is_ok_and(is_trickery))
        else {
            return Ok(false);
        };
        let mut fodder = Vec::new();
        for card in &hand {
            let definition = self.definition(*card)?;
            if is_fodder(definition) {
                fodder.push((mana_value(&definition.mana_cost), *card));
            }
        }
        fodder.sort_unstable();
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        for (_, victim) in fodder {
            let (Ok(a), Ok(b)) = (
                self.state.casting_cost_for(victim, self.me, None),
                self.state.casting_cost_for(trickery, self.me, None),
            ) else {
                continue;
            };
            let mut symbols = a.symbols.clone();
            symbols.extend(b.symbols.iter().cloned());
            let Some(need) =
                mana::Need::from_symbols(&symbols, a.additional_generic + b.additional_generic)
            else {
                continue;
            };
            let mut groups = Vec::new();
            for group in mana::options(self.me, &self.state) {
                let attacker = match group.first() {
                    Some(option) => precombat && self.could_attack(option.source)?,
                    None => false,
                };
                if !attacker {
                    groups.push(group);
                }
            }
            let pool = mana::pool_units(self.me, &self.state);
            if mana::solve(&groups, &pool, &need, None).is_none() {
                continue;
            }
            let (Some(need_fodder), Some(need_trickery)) = (
                mana::Need::from_symbols(&a.symbols, a.additional_generic),
                mana::Need::from_symbols(&b.symbols, b.additional_generic),
            ) else {
                continue;
            };
            let saved = self.state.clone();
            let saved_metrics = self.metrics.clone();
            // Split payment first (slice 41): the engine pays a spell's generic mana from the
            // pool in a fixed colour order (W, U, B, R, G, C), so with both costs in the pool
            // the fodder's {1} could take the {R} Trickery needed (Bello seed 578: never
            // flipped, `CannotPayMana`). Trickery's sources are reserved first, the fodder is
            // paid from the rest and cast, then Trickery is paid. The combined payment is the
            // fallback (a plan only the shared pool makes possible).
            let mut produced = self.flip_split(
                victim,
                trickery,
                &groups,
                &pool,
                &need_fodder,
                &need_trickery,
            )?;
            if produced.is_none() {
                self.state = saved.clone();
                self.metrics = saved_metrics.clone();
                produced = self.flip_combined(victim, trickery, &groups, &pool, &need)?;
            }
            let Some(produced) = produced else {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            };
            if self.over() {
                return Ok(true);
            }
            if let Some(turn) = self.metrics.current() {
                turn.mana_produced += produced;
                turn.mana_spent_on_spells += need.total();
                turn.spells_cast += 2;
            }
            *self
                .policy_activations
                .entry("Tibalt's Trickery flip".into())
                .or_default() += 1;
            self.resolve_stack()?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Trickery's mana reserved first, then the fodder paid from the other sources and cast,
    /// then Trickery paid and cast at it. `None`: some step failed (the caller restores).
    /// `Some(produced)` also when a payment ended the game (the caller checks `over`).
    fn flip_split(
        &mut self,
        victim: CardInstanceId,
        trickery: CardInstanceId,
        groups: &[Vec<mana::ManaOption>],
        pool: &[mana::Unit],
        need_fodder: &mana::Need,
        need_trickery: &mana::Need,
    ) -> Result<Option<u32>> {
        let Some(plan_trickery) = mana::solve(groups, &[], need_trickery, None) else {
            return Ok(None);
        };
        let reserved: Vec<usize> = plan_trickery.iter().map(|(group, _)| *group).collect();
        let rest: Vec<Vec<mana::ManaOption>> = groups
            .iter()
            .enumerate()
            .filter(|(index, _)| !reserved.contains(index))
            .map(|(_, group)| group.clone())
            .collect();
        let Some(plan_fodder) = mana::solve(&rest, pool, need_fodder, None) else {
            return Ok(None);
        };
        let Some(first) = self.pay_plan(&rest, &plan_fodder)? else {
            return Ok(None);
        };
        if self.over() {
            return Ok(Some(first));
        }
        if !self.cast_fodder(victim)? {
            return Ok(None);
        }
        // The fodder is on the stack: Trickery's mana is made without resolving it. A mana
        // ability that put a trigger above the fodder is not driven (rolled back).
        let depth = self.state.stack.len();
        let Some(second) = self.activate_plan(groups, &plan_trickery)? else {
            return Ok(None);
        };
        if self.state.stack.len() != depth {
            return Ok(None);
        }
        Ok(self
            .cast_trickery_at(trickery, victim)?
            .then_some(first + second))
    }

    /// Slices 28-40: both costs paid into the pool at once, then the fodder and Trickery cast.
    fn flip_combined(
        &mut self,
        victim: CardInstanceId,
        trickery: CardInstanceId,
        groups: &[Vec<mana::ManaOption>],
        pool: &[mana::Unit],
        need: &mana::Need,
    ) -> Result<Option<u32>> {
        let Some(plan) = mana::solve(groups, pool, need, None) else {
            return Ok(None);
        };
        let Some(produced) = self.pay_plan(groups, &plan)? else {
            return Ok(None);
        };
        if self.over() {
            return Ok(Some(produced));
        }
        if !self.cast_fodder(victim)? {
            return Ok(None);
        }
        Ok(self.cast_trickery_at(trickery, victim)?.then_some(produced))
    }

    /// Cast Trickery from the pool targeting the fodder on the stack.
    fn cast_trickery_at(
        &mut self,
        trickery: CardInstanceId,
        victim: CardInstanceId,
    ) -> Result<bool> {
        let target = self.state.legacy_object_id(victim).map_err(engine_error)?;
        Ok(self
            .state
            .cast_spell_paying_mana(
                trickery,
                self.me,
                engine::ModeChoice {
                    mode: 0,
                    targets: vec![target],
                },
                None,
                &[],
            )
            .is_ok())
    }

    /// Cast the fodder paying from the pool with the first mode/target the engine accepts,
    /// without resolving it.
    fn cast_fodder(&mut self, victim: CardInstanceId) -> Result<bool> {
        let modes = match self
            .definition(victim)?
            .abilities
            .iter()
            .find(|ability| ability.kind == crate::ir::AbilityKind::Spell)
            .map(|ability| ability.effects.as_slice())
        {
            Some([Effect::Modal { modes }]) => modes.len(),
            _ => 1,
        };
        let mut targets: Vec<Vec<engine::ObjectId>> = vec![Vec::new()];
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) == Ok(game::Zone::Battlefield)
                && self
                    .state
                    .game
                    .object(*card)
                    .is_ok_and(|object| object.controller == player_id(self.me))
            {
                targets.push(vec![*id]);
            }
        }
        for mode in 0..modes {
            for chosen in &targets {
                let mut next = self.state.clone();
                if next
                    .cast_spell_paying_mana(
                        victim,
                        self.me,
                        engine::ModeChoice {
                            mode,
                            targets: chosen.clone(),
                        },
                        None,
                        &[],
                    )
                    .is_ok()
                {
                    self.state = next;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The answers for a resolving Trickery (see the module docs).
    pub(super) fn resolve_trickery(&mut self, label: &str) -> Result<()> {
        let top = self
            .state
            .stack
            .last()
            .cloned()
            .ok_or_else(|| anyhow!("{label}: empty stack"))?;
        let victim_name = top
            .targets
            .first()
            .and_then(|id| {
                self.state
                    .game
                    .cards_in(game::Zone::Stack)
                    .iter()
                    .copied()
                    .find(|card| self.state.legacy_object_id(*card).ok() == Some(*id))
            })
            .map(|card| self.definition(card).map(|d| d.name.clone()))
            .transpose()?;
        let Some(victim_name) = victim_name else {
            // The target left the stack: the engine consults no choice.
            self.state
                .resolve_top_with_trickery_choice(TrickeryChoice {
                    random: None,
                    cast: None,
                    bottom_order: Vec::new(),
                })
                .map_err(|error| anyhow!("{label}: {error:?}"))?;
            return Ok(());
        };
        let random = 1 + u8::try_from(
            self.state
                .game
                .rng
                .choose_index_in(RngStream::RandomNumber, 3)
                .map_err(|error| anyhow!("{error:?}"))?,
        )?;
        let library: Vec<CardInstanceId> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .iter()
            .rev()
            .copied()
            .collect();
        let mut exiled = Vec::new();
        let mut hit = None;
        for card in library.into_iter().skip(usize::from(random)) {
            exiled.push(card);
            let definition = self.definition(card)?;
            if !definition.card_types.contains(&CardType::Land) && definition.name != victim_name {
                hit = Some(card);
                break;
            }
        }
        let cast = match hit {
            Some(card) => Some(super::discover::free_castable(self.definition(card)?)),
            None => None,
        };
        let mut rest: Vec<CardInstanceId> = exiled
            .into_iter()
            .filter(|card| !(cast == Some(true) && Some(*card) == hit))
            .collect();
        if rest.len() > 1 {
            self.state
                .game
                .rng
                .shuffle_keyed(RngStream::BottomOrder, &mut rest);
        } else {
            rest.clear();
        }
        self.state
            .resolve_top_with_trickery_choice(TrickeryChoice {
                random: Some(random),
                cast,
                bottom_order: rest,
            })
            .map_err(|error| anyhow!("{label}: engine refused the Trickery answers: {error:?}"))
    }
}
