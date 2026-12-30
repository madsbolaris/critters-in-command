//! Land drop (shortcut audit P7, slice 36): the old runtime's A/B-tested ranking
//! (`goldfish::play_available_lands` / `best_land_drop`), ported so the paired Bello
//! before/after comparison measures rules, not a different policy.
//!
//! A land playable from exile (Bonehoard Dracosaur) is played first, unranked: its permission
//! ends this turn. Otherwise each hand land (each land face of a modal double-faced card) is
//! ranked by, in order:
//! 1. it enters untapped now (probed on an engine clone with the entry choice the policy
//!    plays it with: a "tapped unless you pay life" land pays while life stays above zero,
//!    `EntryChoice::ConserveLife`, as the old runtime did);
//! 2. a first Forest while the planner controls no Forest and a Utopia Sprawl is in hand or
//!    library (a Forest-typed land, Yavimaya, or a fetch land that can find a Forest now);
//! 3. the number of colored symbols of the hand's castable cards (and the commander in the
//!    command zone) it can make that no own permanent makes yet;
//! 4. the number of colors it makes.
//!
//! A fetch land counts the colors of the lands its search can find in the library now (the
//! library's contents, never its order). Urza's Saga ranks first. Ties keep hand order.
//! `CIC_PLANNER_LAND=generic` restores the slice 2-35 `land_score` ranking (for A/B).
//!
//! Land searches (P4, old `choose_search_card`): the found land is ranked by enters untapped
//! (its own entry replacement: always tapped, a condition checked now, or life to pay),
//! makes any color, the number of colored symbols the castable hand and the commander need
//! that it makes, then the number of colors. The old runtime also skipped colors already
//! floating in the mana pool; the planner's searches resolve with an empty pool except
//! after a mana ability's trigger, where this ignores the floating mana (audit P4).
//! Ties keep registration order (the hidden library order is never read).

use std::sync::OnceLock;

use anyhow::{Result, anyhow};

use super::{
    CardDefinition, CardFace, CardInstanceId, CardType, ColoredMana, Effect, Planner, coverage,
    engine_error, game, play_land_as, player_id,
};
use crate::game::EntryChoice;
use crate::ir::{ManaSymbol, OtherFace, Subtype};

/// `CIC_PLANNER_LAND=generic`: the slice 2-35 ranking (A/B only).
pub(super) fn generic() -> bool {
    static GENERIC: OnceLock<bool> = OnceLock::new();
    *GENERIC.get_or_init(|| std::env::var("CIC_PLANNER_LAND").is_ok_and(|v| v == "generic"))
}

type LandKey = (bool, bool, usize, usize);

impl Planner {
    /// The land to play now and the face to play it as (`None`: no land to play).
    pub(super) fn ported_land_drop(
        &self,
    ) -> Result<Option<(CardInstanceId, Option<CardFace>, EntryChoice)>> {
        let desired = self.desired_symbols()?;
        let available = self.battlefield_colors()?;
        let forest_wanted = self.first_forest_wanted()?;
        // An exile-playable land first (its permission ends this turn); a modal
        // double-faced one (a Pathway) is played as its best-ranked face.
        for card in self.exile_playable(&self.state)? {
            if !self.definition(card)?.card_types.contains(&CardType::Land) {
                continue;
            }
            if let Some((_, face)) =
                self.best_land_face(card, &desired, &available, forest_wanted)?
            {
                return Ok(Some((card, face, EntryChoice::ConserveLife)));
            }
        }
        let mut best: Option<(LandKey, CardInstanceId, Option<CardFace>)> = None;
        for card in self.hand() {
            if !self.definition(card)?.card_types.contains(&CardType::Land) {
                continue;
            }
            if let Some((key, face)) =
                self.best_land_face(card, &desired, &available, forest_wanted)?
                && best.as_ref().is_none_or(|(other, _, _)| key > *other)
            {
                best = Some((key, card, face));
            }
        }
        Ok(best.map(|(_, card, face)| (card, face, EntryChoice::ConserveLife)))
    }

    /// The best-ranked playable land face of `card` (each land face of a modal double-faced
    /// card, otherwise the card itself) and its ranking key; `None` if no face can be played.
    fn best_land_face(
        &self,
        card: CardInstanceId,
        desired: &[ColoredMana],
        available: &[ColoredMana],
        forest_wanted: bool,
    ) -> Result<Option<(LandKey, Option<CardFace>)>> {
        let definition = self.definition(card)?;
        let faces: Vec<(Option<CardFace>, CardDefinition)> = if matches!(
            definition.other_face.as_deref(),
            Some(OtherFace::ModalBack(_))
        ) {
            [CardFace::Front, CardFace::Back]
                .into_iter()
                .filter_map(|face| {
                    definition
                        .modal_face(face)
                        .filter(|side| side.card_types.contains(&CardType::Land))
                        .map(|side| (Some(face), side))
                })
                .collect()
        } else {
            vec![(None, definition.clone())]
        };
        let mut best: Option<(LandKey, Option<CardFace>)> = None;
        for (face, side) in faces {
            let Some(untapped) = self.enters_untapped(card, face)? else {
                continue;
            };
            let mut colors = self.producible_colors(&side);
            let mut forest =
                side.subtypes.contains(&Subtype::Forest) || crate::ir::is_yavimaya_card(&side);
            for found in self.fetchable_lands(&side)? {
                let found = self.definition(found)?;
                forest |= found.subtypes.contains(&Subtype::Forest);
                colors.extend(self.producible_colors(found));
            }
            colors.sort_unstable();
            colors.dedup();
            colors.retain(|color| *color != ColoredMana::Colorless);
            let needed = desired
                .iter()
                .filter(|color| colors.contains(color) && !available.contains(color))
                .count();
            let key = if crate::ir::is_urzas_saga_card(&side) {
                (true, true, usize::MAX, usize::MAX)
            } else {
                (untapped, forest_wanted && forest, needed, colors.len())
            };
            if best.as_ref().is_none_or(|(other, _)| key > *other) {
                best = Some((key, face));
            }
        }
        Ok(best)
    }

    /// The ported search key of a land card `definition` (higher is better), packed into one
    /// integer for `search_choice`'s ranking.
    pub(super) fn ported_search_key(&self, definition: &CardDefinition) -> Result<i64> {
        let mut colors = self.producible_colors(definition);
        colors.retain(|color| *color != ColoredMana::Colorless);
        let mut tapped = false;
        for ability in &definition.abilities {
            match ability.effects.first() {
                Some(Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::AlwaysTapped,
                }) => tapped = true,
                Some(Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::TappedUnless { condition },
                }) => {
                    tapped |= !self
                        .state
                        .game
                        .entry_condition_matches(player_id(self.me), condition)
                        .map_err(|error| anyhow!("{error:?}"))?;
                }
                Some(Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount },
                }) => {
                    let player = self
                        .state
                        .game
                        .player(player_id(self.me))
                        .map_err(|error| anyhow!("{error:?}"))?;
                    tapped |= player.life_payments_prohibited || player.life <= i32::from(*amount);
                }
                _ => {}
            }
        }
        let needed = self
            .desired_symbols()?
            .iter()
            .filter(|color| colors.contains(color))
            .count() as i64;
        Ok(i64::from(!tapped) * 1_000_000
            + i64::from(!colors.is_empty()) * 100_000
            + needed.min(999) * 100
            + colors.len() as i64)
    }

    /// Whether `land` would enter untapped if played now (`None`: the engine refuses it).
    fn enters_untapped(
        &self,
        land: CardInstanceId,
        face: Option<CardFace>,
    ) -> Result<Option<bool>> {
        let mut probe = self.state.clone();
        if play_land_as(self.me, &mut probe, land, face, EntryChoice::ConserveLife).is_err() {
            return Ok(None);
        }
        let tapped = probe
            .game
            .object(land)
            .map_err(|error| anyhow!("{error:?}"))?
            .tapped;
        Ok(Some(!tapped))
    }

    /// The library lands a fetch ability of `definition` can find now.
    fn fetchable_lands(&self, definition: &CardDefinition) -> Result<Vec<CardInstanceId>> {
        let mut found = Vec::new();
        for ability in &definition.abilities {
            if !coverage::is_fetch_ability(ability) {
                continue;
            }
            for effect in &ability.effects {
                let Effect::SearchLibraryPut { filter, .. } = effect else {
                    continue;
                };
                for card in self
                    .state
                    .game
                    .cards_in(game::Zone::Library(player_id(self.me)))
                {
                    if filter.matches(self.definition(*card)?) {
                        found.push(*card);
                    }
                }
            }
        }
        Ok(found)
    }

    /// The colored symbols of the castable hand cards and the commander in the command zone
    /// (one entry per symbol; hybrid and Phyrexian symbols count for no color, as before).
    fn desired_symbols(&self) -> Result<Vec<ColoredMana>> {
        let mut cards = Vec::new();
        if self.state.game.zone_of(self.commander) == Ok(game::Zone::Command(player_id(self.me))) {
            cards.push(self.commander);
        }
        for card in self.hand() {
            let definition = self.definition(card)?;
            if coverage::castable_permanent(definition)
                || (definition.card_types == [CardType::Sorcery]
                    && coverage::castable_spell(definition))
            {
                cards.push(card);
            }
        }
        let mut symbols = Vec::new();
        for card in cards {
            for symbol in &self.definition(card)?.mana_cost {
                let color = match symbol {
                    ManaSymbol::White => ColoredMana::White,
                    ManaSymbol::Blue => ColoredMana::Blue,
                    ManaSymbol::Black => ColoredMana::Black,
                    ManaSymbol::Red => ColoredMana::Red,
                    ManaSymbol::Green => ColoredMana::Green,
                    _ => continue,
                };
                symbols.push(color);
            }
        }
        Ok(symbols)
    }

    /// A first Forest is wanted: no own permanent is a Forest (current characteristics, so
    /// Yavimaya counts) and a Utopia Sprawl is in hand or library.
    fn first_forest_wanted(&self) -> Result<bool> {
        let sources = self.state.registered_sources();
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .state
                    .permanents
                    .get(id)
                    .is_none_or(|permanent| permanent.controller != self.me)
            {
                continue;
            }
            if self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .subtypes
                .contains(&Subtype::Forest)
            {
                return Ok(false);
            }
        }
        drop(sources);
        for zone in [
            game::Zone::Hand(player_id(self.me)),
            game::Zone::Library(player_id(self.me)),
        ] {
            for card in self.state.game.cards_in(zone) {
                if crate::ir::is_utopia_sprawl_card(self.definition(*card)?) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
