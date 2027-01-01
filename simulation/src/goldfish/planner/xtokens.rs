//! `{X}` token makers on the verified engine (shortcut audit P22; a new policy, the old
//! runtime never ran these cards): Awaken the Woods, Secure the Wastes, Grand Crescendo and
//! March of the Multitudes (spells), Springleaf Parade and Farmer Cotton (enters triggers
//! that create X tokens) and Jacked Rabbit (enters with X+1 counters).
//!
//! Policy: tried once `cast_next`, the random tutors and Finale have nothing left, in either
//! main phase. Before combat neither the mana nor a convoke tap may come from a creature that
//! could still attack. Each card in hand gets its largest payable X (at least 1); the one
//! with the largest X is cast (ties: hand order). Convoke (March) taps own untapped creatures
//! without mana abilities, lowest power first (ties: card id), each paying one generic mana;
//! a convoke tap never pays a coloured symbol (shortcut audit P22: slower, small). The engine
//! resolves the spell or the enters trigger; none needs an answer.

use anyhow::Result;

use super::{CardType, Planner, engine_error, mana};
use crate::engine::{self, ConvokeTap};
use crate::game::{self, CardInstanceId};
use crate::ir::{AbilityKind, CardDefinition, Effect, ManaSymbol, Subtype, TriggerEvent};

/// Whether every effect is one the X token policy resolves without answers.
fn token_effects(effects: &[Effect]) -> bool {
    !effects.is_empty()
        && effects
            .iter()
            .any(|effect| matches!(effect, Effect::CreateTokensByX { .. }))
        && effects.iter().all(|effect| {
            matches!(effect, Effect::CreateTokensByX { .. })
                || super::effects::resolution_choice(effect) == super::effects::ChoiceKind::None
        })
}

fn one_x(definition: &CardDefinition) -> bool {
    definition
        .mana_cost
        .iter()
        .filter(|symbol| **symbol == ManaSymbol::X)
        .count()
        == 1
        && !definition.mana_cost.contains(&ManaSymbol::PhyrexianGreen)
        && definition.other_face.is_none()
}

fn has_convoke(definition: &CardDefinition) -> bool {
    definition
        .abilities
        .iter()
        .any(|ability| ability.kind == AbilityKind::Static && ability.effects == [Effect::Convoke])
}

/// An instant or sorcery with one `{X}` whose single, targetless, costless spell ability
/// creates X tokens (plus effects with no answer); convoke is the only static allowed.
pub(super) fn is_x_token_spell(definition: &CardDefinition) -> bool {
    if !one_x(definition)
        || !definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
    {
        return false;
    }
    let mut spells = 0;
    for ability in &definition.abilities {
        match ability.kind {
            AbilityKind::Spell => {
                spells += 1;
                if ability.cost != crate::ir::Cost::None
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || !token_effects(&ability.effects)
                {
                    return false;
                }
            }
            AbilityKind::Static if ability.effects == [Effect::Convoke] => {}
            _ => return false,
        }
    }
    spells == 1
}

/// A nonland, non-Aura permanent card with one `{X}` whose X is used by an enters trigger
/// creating X tokens or by "enters with X +1/+1 counters" (ravenous); its other abilities are
/// reviewed by coverage as usual.
pub(super) fn is_x_permanent(definition: &CardDefinition) -> bool {
    if !one_x(definition)
        || definition.subtypes.contains(&Subtype::Aura)
        || definition.card_types.iter().any(|kind| {
            matches!(
                kind,
                CardType::Land | CardType::Instant | CardType::Sorcery | CardType::Battle
            )
        })
    {
        return false;
    }
    definition.abilities.iter().any(|ability| {
        (ability.kind == AbilityKind::Triggered
            && ability
                .trigger
                .as_ref()
                .is_some_and(|trigger| trigger.event == TriggerEvent::EntersBattlefield)
            && token_effects(&ability.effects))
            || (ability.kind == AbilityKind::Replacement
                && ability.effects == [Effect::EntersWithXPlusOneCounters])
    })
}

pub(super) fn is_x_token_card(definition: &CardDefinition) -> bool {
    is_x_token_spell(definition) || is_x_permanent(definition)
}

impl Planner {
    /// Own untapped creatures that may convoke now: no mana ability (they stay mana sources),
    /// and before combat none that could still attack; lowest power first, then card id.
    pub(super) fn convoke_creatures(&self) -> Result<Vec<engine::ObjectId>> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        let reserved: Vec<engine::ObjectId> = mana::options(self.me, &self.state)
            .iter()
            .flatten()
            .flat_map(|option| option.selected.iter().copied())
            .collect();
        let sources = self.state.registered_sources();
        let mut found: Vec<(i32, CardInstanceId, engine::ObjectId)> = Vec::new();
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            let Some(id) = self.state.registered_permanents.get(card).copied() else {
                continue;
            };
            let Some(permanent) = self.state.permanents.get(&id) else {
                continue;
            };
            if permanent.controller != self.me || permanent.tapped {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, id)
                .map_err(engine_error)?;
            if !characteristics.card_types.contains(&CardType::Creature) {
                continue;
            }
            let definition = self
                .state
                .effective_definition(*card)
                .map_err(engine_error)?;
            if definition
                .abilities
                .iter()
                .any(|ability| ability.kind == AbilityKind::Mana)
            {
                continue;
            }
            if precombat && self.could_attack(*card)? {
                continue;
            }
            if reserved.contains(&id) {
                continue;
            }
            found.push((characteristics.power, *card, id));
        }
        found.sort();
        Ok(found.into_iter().map(|(_, _, id)| id).collect())
    }

    /// The plan for `card` with this X: the mana need after `convoke` generic taps, its
    /// solution, and the convoke taps used.
    #[allow(clippy::type_complexity)]
    pub(super) fn x_token_plan(
        &self,
        card: CardInstanceId,
        x: u8,
        groups: &[Vec<mana::ManaOption>],
        convoke: &[engine::ObjectId],
    ) -> Result<Option<(mana::Need, mana::Plan, Vec<ConvokeTap>)>> {
        let Ok(cost) = self.state.casting_cost_for(card, self.me, Some(x)) else {
            return Ok(None);
        };
        let Some(need) = mana::Need::from_symbols(&cost.symbols, cost.additional_generic) else {
            return Ok(None);
        };
        let (need, taps) = need.less_generic(convoke.len() as u32);
        let taps: Vec<ConvokeTap> = convoke
            .iter()
            .take(taps as usize)
            .map(|creature| ConvokeTap {
                creature: *creature,
                color: None,
            })
            .collect();
        let pool = mana::pool_units(self.me, &self.state);
        let definition = self.definition(card)?;
        Ok(mana::solve(groups, &pool, &need, Some(definition)).map(|plan| (need, plan, taps)))
    }

    pub(super) fn largest_token_x(
        &self,
        card: CardInstanceId,
        groups: &[Vec<mana::ManaOption>],
        convoke: &[engine::ObjectId],
    ) -> Result<Option<u8>> {
        if self.x_token_plan(card, 1, groups, convoke)?.is_none() {
            return Ok(None);
        }
        let (mut low, mut high) = (1u8, u8::MAX);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            if self.x_token_plan(card, middle, groups, convoke)?.is_some() {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        Ok(Some(low))
    }

    /// Cast the X token maker with the largest payable X (see the module docs).
    pub(super) fn cast_x_token_card(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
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
        let mut best: Option<(u8, CardInstanceId)> = None;
        for card in self.hand() {
            let definition = self.definition(card)?;
            if !is_x_token_card(definition) {
                continue;
            }
            let convoke = if has_convoke(definition) {
                self.convoke_creatures()?
            } else {
                Vec::new()
            };
            if let Some(x) = self.largest_token_x(card, &groups, &convoke)?
                && best.is_none_or(|(best_x, _)| x > best_x)
            {
                best = Some((x, card));
            }
        }
        let Some((x, card)) = best else {
            return Ok(false);
        };
        let definition = self.definition(card)?.clone();
        let convoke = if has_convoke(&definition) {
            self.convoke_creatures()?
        } else {
            Vec::new()
        };
        let Some((need, plan, taps)) = self.x_token_plan(card, x, &groups, &convoke)? else {
            anyhow::bail!("validated X token payment became unpayable");
        };
        let saved = self.state.clone();
        let saved_metrics = self.metrics.clone();
        let Some(produced) = self.pay_plan(&groups, &plan)? else {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        };
        if self.over() {
            return Ok(true);
        }
        let spell = is_x_token_spell(&definition);
        let cast = if spell {
            self.state.cast_spell_paying_mana(
                card,
                self.me,
                engine::ModeChoice {
                    mode: 0,
                    targets: Vec::new(),
                },
                Some(x),
                &taps,
            )
        } else {
            self.state
                .cast_permanent_paying_mana_with_x(card, self.me, x, &taps)
        };
        if cast.is_err() {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        if !spell {
            self.permanents_cast += 1;
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
            turn.mana_spent_on_spells += need.total();
            turn.spells_cast += 1;
        }
        self.x_token_casts += 1;
        self.x_token_x_total += u32::from(x);
        self.census_cast(card, &groups, &plan);
        self.resolve_stack()?;
        Ok(true)
    }
}
