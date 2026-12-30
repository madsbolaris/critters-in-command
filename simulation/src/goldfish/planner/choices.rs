//! Look-and-keep choices on the verified engine (shortcut audit P25, P26; new policies, the
//! old runtime never ran these cards): scry 1 (Valley Questcaller) and Sylvan Library.
//!
//! A card's value to the planner (`card_value`): a land is worth `LAND_VALUE` while the hand
//! has fewer than `LANDS_WANTED` lands (counting the card itself as the next), nothing after;
//! a card the planner casts is worth its mana value plus one (so a one-drop beats an extra
//! land); every other card nothing.
//!
//! - Scry 1: the top card goes to the bottom if its value is 0, otherwise it stays.
//! - Sylvan Library: always draw two. The two cards drawn this turn with the lowest value
//!   (ties: the later drawn) are the chosen ones; each is kept by paying 4 life only if its
//!   value is positive and the player stays at `SYLVAN_LIFE_FLOOR` life or more, otherwise it
//!   goes back on top (the higher-value one on top). The cards are in hand when the choice is
//!   made, so reading them is legal: the planner reads the top two library cards, which the
//!   engine draws first.

use anyhow::Result;

use super::{CardType, Planner, coverage, mana_value, player_id};
use crate::engine::SylvanLibraryChoice;
use crate::game::{self, CardInstanceId};

const LAND_VALUE: u32 = 2;
const LANDS_WANTED: usize = 2;
/// Sylvan Library keeps a card for 4 life only while life stays at least this.
const SYLVAN_LIFE_FLOOR: i32 = 20;

impl Planner {
    fn card_value(&self, card: CardInstanceId, hand: &[CardInstanceId]) -> Result<u32> {
        let definition = self.definition(card)?;
        if definition.card_types.contains(&CardType::Land) {
            let mut lands = 0usize;
            for other in hand {
                if *other != card
                    && self
                        .definition(*other)?
                        .card_types
                        .contains(&CardType::Land)
                {
                    lands += 1;
                }
            }
            return Ok(if lands < LANDS_WANTED { LAND_VALUE } else { 0 });
        }
        if coverage::castable_permanent(definition)
            || coverage::castable_spell(definition)
            || super::xtokens::is_x_token_card(definition)
        {
            return Ok(mana_value(&definition.mana_cost) + 1);
        }
        Ok(0)
    }

    /// Scry 1: whether the top card goes to the bottom.
    pub(super) fn scry_to_bottom(&self) -> Result<bool> {
        let library = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)));
        let Some(top) = library.last().copied() else {
            return Ok(false);
        };
        Ok(self.card_value(top, &self.hand())? == 0)
    }

    /// Sylvan Library's answers (see the module docs).
    pub(super) fn sylvan_choice(&self) -> Result<SylvanLibraryChoice> {
        let library = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)));
        let mut drawn: Vec<CardInstanceId> = self
            .hand()
            .into_iter()
            .filter(|card| self.state.game.drawn_this_turn().contains(card))
            .collect();
        drawn.extend(library.iter().rev().take(2).copied());
        let mut hand = self.hand();
        hand.extend(library.iter().rev().take(2).copied());
        let mut ranked = Vec::new();
        for (order, card) in drawn.iter().enumerate() {
            ranked.push((
                self.card_value(*card, &hand)?,
                std::cmp::Reverse(order),
                *card,
            ));
        }
        ranked.sort();
        ranked.truncate(2);
        let mut life = self.state.players[self.me].life;
        let mut kept = Vec::new();
        let mut back = Vec::new();
        // Highest value first, so it is the first one kept when life allows only one.
        for (value, _, card) in ranked.into_iter().rev() {
            if value > 0 && life - 4 >= SYLVAN_LIFE_FLOOR {
                life -= 4;
                kept.push((card, true));
            } else {
                back.push((card, false));
            }
        }
        // Put back in order: the last moved is on top, so the higher-value one goes last.
        back.reverse();
        kept.extend(back);
        Ok(SylvanLibraryChoice {
            draw: true,
            chosen: kept,
        })
    }
}
