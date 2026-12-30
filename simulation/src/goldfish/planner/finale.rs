//! Finale of Devastation on the verified engine (shortcut audit P20), ported from the old
//! runtime's `cast_finale` / `choose_finale_creature`.
//!
//! - **Pump** (precombat main, tried before `cast_next`): the largest payable X of at least the
//!   pump threshold (10 as printed) whose payment taps no creature (every creature would gain
//!   haste and +X/+X). The cast is kept only if, after it resolves, the summed power of the
//!   creatures that can attack is at least the summed life of the living opponents (projected
//!   lethal); otherwise the whole attempt is rolled back.
//! - **Tutor** (after `cast_next` and the random tutors have nothing left, either main
//!   phase): before combat the payment may not tap a creature that could still attack. If
//!   the largest payable X reaches the pump threshold, that X; otherwise the best creature the
//!   largest payable X reaches (`finale_creature`) and X exactly its mana value.
//!
//! The engine resolves the spell (`resolve_top_with_library_or_graveyard_choice`, then the
//! `IfXAtLeast` pump); the planner answers the search with the same pick at the announced X.
//! The library is searched, so reading it is legal; the X choice before the cast reads which
//! creature cards are left in library and graveyard (decklist knowledge, never their order),
//! as the old runtime did.

use anyhow::Result;

use super::{CardType, Planner, coverage, engine_error, mana, mana_value, player_id};
use crate::engine::{self, LibraryOrGraveyardChoice};
use crate::game::{self, CardInstanceId};
use crate::ir::{AbilityKind, CardDefinition, Effect, Keyword};

/// Finale of Devastation: a sorcery whose single spell ability is the exact Finale shape.
pub(super) fn is_finale(definition: &CardDefinition) -> bool {
    definition.card_types == [CardType::Sorcery]
        && matches!(definition.abilities.as_slice(), [ability]
            if crate::ir::is_finale_of_devastation_spell(ability))
}

/// The pump threshold (`IfXAtLeast`; 10 as printed).
fn threshold(definition: &CardDefinition) -> Option<u16> {
    match definition.abilities.first()?.effects.as_slice() {
        [_, Effect::IfXAtLeast { threshold, .. }] => Some(*threshold),
        _ => None,
    }
}

/// When the planner tries Finale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FinaleMode {
    Pump,
    Tutor,
}

/// Which mana sources a Finale payment must not use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spare {
    Nothing,
    WouldBeAttackers,
    Creatures,
}

fn has_haste(definition: &CardDefinition) -> bool {
    definition.abilities.iter().any(|ability| {
        ability.kind == AbilityKind::Static
            && ability.effects
                == [Effect::StaticSourceKeyword {
                    keyword: Keyword::Haste,
                }]
    })
}

/// Chord of Calling: an instant with convoke whose spell is the exact Chord shape.
pub(super) fn is_chord(definition: &CardDefinition) -> bool {
    definition.card_types == [CardType::Instant]
        && definition
            .abilities
            .iter()
            .filter(|ability| ability.kind == AbilityKind::Spell)
            .count()
            == 1
        && definition
            .abilities
            .iter()
            .all(|ability| match ability.kind {
                AbilityKind::Spell => crate::ir::is_chord_of_calling_spell(ability),
                AbilityKind::Static => ability.effects == [Effect::Convoke],
                _ => false,
            })
}

impl Planner {
    /// Chord of Calling (shortcut audit P23, a new policy: the old runtime never cast it), in
    /// the Finale tutor slot: before combat neither its mana nor a convoke tap comes from a
    /// creature that could still attack; X is the mana value of the best library creature
    /// (`finale_creature`, library only) the largest payable X reaches (convoke taps pay
    /// generic only, `xtokens`). Returns whether it was cast.
    pub(super) fn cast_chord(&mut self) -> Result<bool> {
        let Some(card) = self
            .hand()
            .into_iter()
            .find(|card| self.definition(*card).is_ok_and(is_chord))
        else {
            return Ok(false);
        };
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        let spare = if precombat {
            Spare::WouldBeAttackers
        } else {
            Spare::Nothing
        };
        let groups = self.finale_groups(spare)?;
        let convoke = self.convoke_creatures()?;
        let Some(largest) = self.largest_token_x(card, &groups, &convoke)? else {
            return Ok(false);
        };
        let Some((pick, _)) = self.finale_creature(u16::from(largest), precombat, true)? else {
            return Ok(false);
        };
        let x = u8::try_from(mana_value(&self.definition(pick)?.mana_cost))?.max(1);
        let Some((need, plan, taps)) = self.x_token_plan(card, x, &groups, &convoke)? else {
            anyhow::bail!("validated Chord of Calling payment became unpayable");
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
        if self
            .state
            .cast_spell_paying_mana(
                card,
                self.me,
                engine::ModeChoice {
                    mode: 0,
                    targets: Vec::new(),
                },
                Some(x),
                &taps,
            )
            .is_err()
        {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
            turn.mana_spent_on_spells += need.total();
            turn.spells_cast += 1;
        }
        self.chord_casts += 1;
        self.resolve_stack()?;
        Ok(true)
    }

    fn is_creature_permanent(&self, card: CardInstanceId) -> Result<bool> {
        let Some(id) = self.state.registered_permanents.get(&card).copied() else {
            return Ok(false);
        };
        let sources = self.state.registered_sources();
        Ok(self
            .state
            .characteristics_for(&sources, id)
            .map_err(engine_error)?
            .card_types
            .contains(&CardType::Creature))
    }

    /// The mana option groups a payment may use under `spare`.
    fn finale_groups(&self, spare: Spare) -> Result<Vec<Vec<mana::ManaOption>>> {
        let mut kept = Vec::new();
        for group in mana::options(self.me, &self.state) {
            let excluded = match (spare, group.first()) {
                (_, None) | (Spare::Nothing, _) => false,
                (Spare::WouldBeAttackers, Some(option)) => self.could_attack(option.source)?,
                (Spare::Creatures, Some(option)) => self.is_creature_permanent(option.source)?,
            };
            if !excluded {
                kept.push(group);
            }
        }
        Ok(kept)
    }

    /// The mana plan for Finale with this X from `groups`, if payable.
    fn finale_plan(
        &self,
        card: CardInstanceId,
        x: u8,
        groups: &[Vec<mana::ManaOption>],
    ) -> Result<Option<(mana::Need, mana::Plan)>> {
        let Ok(cost) = self.state.casting_cost_for(card, self.me, Some(x)) else {
            return Ok(None);
        };
        let Some(need) = mana::Need::from_symbols(&cost.symbols, cost.additional_generic) else {
            return Ok(None);
        };
        let pool = mana::pool_units(self.me, &self.state);
        let definition = self.definition(card)?;
        Ok(mana::solve(groups, &pool, &need, Some(definition)).map(|plan| (need, plan)))
    }

    /// The largest payable X (binary search: paying more never gets easier).
    fn largest_finale_x(
        &self,
        card: CardInstanceId,
        groups: &[Vec<mana::ManaOption>],
    ) -> Result<Option<u8>> {
        if self.finale_plan(card, 0, groups)?.is_none() {
            return Ok(None);
        }
        let (mut low, mut high) = (0u8, u8::MAX);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            if self.finale_plan(card, middle, groups)?.is_some() {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        Ok(Some(low))
    }

    /// The creature card Finale fetches with this X, and whether it is in the library (old
    /// runtime `choose_finale_creature`): a creature card the player owns in its library or
    /// graveyard with mana value at most X that the planner would cast; best first: before
    /// combat a creature with haste, then the highest power, then the highest mana value; ties:
    /// the library first, then card id order (the hidden library order is never read).
    pub(super) fn finale_creature(
        &self,
        x: u16,
        precombat: bool,
        library_only: bool,
    ) -> Result<Option<(CardInstanceId, bool)>> {
        type Ranked = ((bool, i32, u32), (CardInstanceId, bool));
        let mut best: Option<Ranked> = None;
        for (zone, in_library) in [
            (game::Zone::Library(player_id(self.me)), true),
            (game::Zone::Graveyard(player_id(self.me)), false),
        ] {
            if library_only && !in_library {
                continue;
            }
            let mut cards = self.state.game.cards_in(zone).to_vec();
            cards.sort_unstable();
            for card in cards {
                let definition = self.definition(card)?;
                if !definition.card_types.contains(&CardType::Creature)
                    || !coverage::castable_permanent(definition)
                {
                    continue;
                }
                let value = mana_value(&definition.mana_cost);
                if value > u32::from(x) {
                    continue;
                }
                let key = (precombat && has_haste(definition), definition.power, value);
                if best.is_none_or(|(best_key, _)| key > best_key) {
                    best = Some((key, (card, in_library)));
                }
            }
        }
        Ok(best.map(|(_, pick)| pick))
    }

    /// The answer to Finale's search at the announced X (the resolving object's `x_value`).
    /// `library_only`: Chord of Calling's library search (the library is always searched).
    pub(super) fn finale_choice(
        &self,
        x: u16,
        library_only: bool,
    ) -> Result<LibraryOrGraveyardChoice> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        Ok(match self.finale_creature(x, precombat, library_only)? {
            Some((card, true)) => LibraryOrGraveyardChoice {
                search_library: true,
                library_card: Some(card),
                graveyard_card: None,
            },
            Some((card, false)) => LibraryOrGraveyardChoice {
                search_library: false,
                library_card: None,
                graveyard_card: Some(card),
            },
            None => LibraryOrGraveyardChoice {
                search_library: library_only,
                library_card: None,
                graveyard_card: None,
            },
        })
    }

    /// The summed power of the player's creatures that can attack now.
    fn attacking_power(&self) -> Result<i64> {
        let sources = self.state.registered_sources();
        let mut total = 0i64;
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me
                || !self.state.can_attack(*id).map_err(engine_error)?
            {
                continue;
            }
            let power = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .power;
            total += i64::from(power.max(0));
        }
        Ok(total)
    }

    /// Cast Finale of Devastation in `mode` (see the module docs). Returns whether it was cast.
    pub(super) fn cast_finale(&mut self, mode: FinaleMode) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        if mode == FinaleMode::Pump && !precombat {
            return Ok(false);
        }
        let Some(card) = self
            .hand()
            .into_iter()
            .find(|card| self.definition(*card).is_ok_and(is_finale))
        else {
            return Ok(false);
        };
        let Some(threshold) = threshold(self.definition(card)?) else {
            anyhow::bail!("Finale of Devastation without an X threshold (fail closed)");
        };
        let spare = match (mode, precombat) {
            (FinaleMode::Pump, _) => Spare::Creatures,
            (FinaleMode::Tutor, true) => Spare::WouldBeAttackers,
            (FinaleMode::Tutor, false) => Spare::Nothing,
        };
        let groups = self.finale_groups(spare)?;
        let Some(largest) = self.largest_finale_x(card, &groups)? else {
            return Ok(false);
        };
        // Before combat, Finale's mana may not come from would-be attackers; the pump also
        // gives haste to every creature, so it may tap none.
        let x = if u16::from(largest) >= threshold {
            largest
        } else if mode == FinaleMode::Pump {
            return Ok(false);
        } else {
            let Some((pick, _)) = self.finale_creature(u16::from(largest), precombat, false)?
            else {
                return Ok(false);
            };
            u8::try_from(mana_value(&self.definition(pick)?.mana_cost))?
        };
        let Some((need, plan)) = self.finale_plan(card, x, &groups)? else {
            anyhow::bail!("validated Finale of Devastation payment became unpayable");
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
        if self
            .state
            .cast_spell_paying_mana(
                card,
                self.me,
                engine::ModeChoice {
                    mode: 0,
                    targets: Vec::new(),
                },
                Some(x),
                &[],
            )
            .is_err()
        {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
            turn.mana_spent_on_spells += need.total();
            turn.spells_cast += 1;
        }
        self.resolve_stack()?;
        if mode == FinaleMode::Pump && !self.over() {
            let life: i64 = self
                .living_opponents()?
                .iter()
                .map(|opponent| i64::from(self.state.players[*opponent].life.max(0)))
                .sum();
            if self.attacking_power()? < life {
                self.state = saved;
                self.metrics = saved_metrics;
                return Ok(false);
            }
        }
        self.finale_casts[usize::from(mode == FinaleMode::Tutor)] += 1;
        Ok(true)
    }
}
