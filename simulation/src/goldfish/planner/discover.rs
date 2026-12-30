//! Discover N (Trumpeting Carnosaur) on the verified engine (shortcut audit P21), the old
//! runtime's `resolve_discover` policy: the hit is cast without paying its mana cost if it is
//! a permanent the planner casts anyway (`free_castable`), otherwise put into the hand; the
//! other exiled cards go to the bottom in a keyed random order (`RngStream::BottomOrder`, the
//! old runtime's stream). The engine exiles and moves the cards
//! (`resolve_top_with_discover_choice`). The exiled cards are revealed by the effect, so the
//! planner reads the library top only as far as the engine exiles.

use anyhow::{Result, bail};

use super::{CardType, Planner, coverage, mana_value, player_id};
use crate::engine::DiscoverChoice;
use crate::game::{self, RngStream};
use crate::ir::{CardDefinition, ManaSymbol, Subtype};

/// A card the planner casts without paying its mana cost when an effect offers it (old
/// runtime `is_free_castable_permanent`): a nonland permanent card it casts, with a mana cost
/// without `{X}`, not an Aura, with no other face.
pub(super) fn free_castable(definition: &CardDefinition) -> bool {
    coverage::castable_permanent(definition)
        && !definition.subtypes.contains(&Subtype::Aura)
        && !definition.mana_cost.is_empty()
        && !definition.mana_cost.contains(&ManaSymbol::X)
        && definition.other_face.is_none()
}

impl Planner {
    /// The answer to a resolving Discover `amount`.
    pub(super) fn discover_choice(&mut self, amount: u8) -> Result<DiscoverChoice> {
        let library: Vec<_> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .iter()
            .rev()
            .copied()
            .collect();
        let mut rest = Vec::new();
        let mut found = None;
        for card in library {
            if self
                .state
                .game
                .card(card)
                .map_err(|e| anyhow::anyhow!("{e:?}"))?
                .commander
            {
                bail!("discover reached a commander in the library (fail closed)");
            }
            let definition = self.definition(card)?;
            if !definition.card_types.contains(&CardType::Land)
                && mana_value(&definition.mana_cost) <= u32::from(amount)
            {
                found = Some(card);
                break;
            }
            rest.push(card);
        }
        let cast = match found {
            Some(card) => Some(free_castable(self.definition(card)?)),
            None => None,
        };
        if cast == Some(true) {
            self.discover_free_casts += 1;
        }
        let bottom_order = if rest.len() <= 1 {
            Vec::new()
        } else {
            self.state
                .game
                .rng
                .shuffle_keyed(RngStream::BottomOrder, &mut rest);
            rest
        };
        Ok(DiscoverChoice { cast, bottom_order })
    }
}
