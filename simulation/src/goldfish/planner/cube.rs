//! Cosmic Cube's attack trigger on the verified engine (shortcut audit P36, old runtime
//! `resolve_cosmic_cube_trigger`): "look at the top six cards; you may cast a nonland card
//! with mana value at most the greatest power among your attacking creatures without paying
//! its mana cost; the rest go to the bottom in a random order". The planner casts the
//! looked-at card with the highest mana value that the engine accepts (a permanent it casts,
//! `discover::free_castable`, tried from the highest mana value down: the engine refuses one
//! above the attacking power), ties the card nearest the top; none: decline. The bottom order
//! is a keyed random permutation (`RngStream::BottomOrder`). The looked-at cards are revealed
//! to the controller, so reading them is legal.

use anyhow::{Result, anyhow};

use super::{Planner, mana_value, player_id};
use crate::engine::LookPickChoice;
use crate::game::{self, CardInstanceId, RngStream};

impl Planner {
    pub(super) fn resolve_cube(&mut self, count: u8, label: &str) -> Result<()> {
        let looked: Vec<CardInstanceId> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        let mut picks: Vec<(std::cmp::Reverse<u32>, usize, CardInstanceId)> = Vec::new();
        for (position, card) in looked.iter().enumerate() {
            let definition = self.definition(*card)?;
            if super::discover::free_castable(definition) {
                picks.push((
                    std::cmp::Reverse(mana_value(&definition.mana_cost)),
                    position,
                    *card,
                ));
            }
        }
        picks.sort();
        let mut options: Vec<Option<CardInstanceId>> =
            picks.into_iter().map(|(_, _, card)| Some(card)).collect();
        options.push(None);
        for pick in options {
            let mut rest: Vec<CardInstanceId> = looked
                .iter()
                .filter(|card| Some(**card) != pick)
                .copied()
                .collect();
            let mut next = self.state.clone();
            if rest.len() > 1 {
                next.game
                    .rng
                    .shuffle_keyed(RngStream::BottomOrder, &mut rest);
            }
            if next
                .resolve_top_with_look_pick_choice(LookPickChoice {
                    pick,
                    bottom_order: rest,
                })
                .is_ok()
            {
                if pick.is_some() {
                    *self
                        .policy_activations
                        .entry("Cosmic Cube free cast".into())
                        .or_default() += 1;
                }
                self.state = next;
                return Ok(());
            }
        }
        Err(anyhow!(
            "{label}: the engine refused every Cosmic Cube answer"
        ))
    }
}
