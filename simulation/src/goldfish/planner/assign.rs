//! Attack assignment against passive opponents (shortcut audit P57, slice 41): which living
//! opponent each attacker attacks (CR 508.1b). The old runtime's `assign_attack_targets`:
//! opponents from the lowest life up (ties: seat order); for each, if the still-unassigned
//! attackers can kill it, the subset with the smallest total power that is still lethal attacks
//! it (minimal overkill, the old runtime's own `minimal_lethal_subset`); the attackers left
//! attack the lowest-life opponent that no subset could kill (or, if every opponent dies, the
//! lowest-life one), so the leftover damage sets up the next knockout.
//!
//! The planner's slices 2-40 policy (largest attacker first to the opponent with the least
//! unassigned life) overkills when a big attacker goes where small ones would do, which spends
//! damage the next opponent needed. `CIC_PLANNER_ASSIGN=greedy` keeps it for A/B only.
//! Not ported: the old runtime's poison-attacker pass (Etali's Primal Sickness), because the
//! planner's attackers are assigned by life only (audit P57).

use std::sync::OnceLock;

/// `CIC_PLANNER_ASSIGN=greedy`: the slices 2-40 assignment (A/B only).
pub(super) fn greedy_assignment() -> bool {
    static GREEDY: OnceLock<bool> = OnceLock::new();
    *GREEDY.get_or_init(|| std::env::var("CIC_PLANNER_ASSIGN").is_ok_and(|v| v == "greedy"))
}

/// The defender of each attacker, in `powers` order. `lives`: each living opponent's seat and
/// life. `powers`: the attackers' power (any order; ties resolve by position). Empty `lives`
/// gives an empty result.
pub(super) fn assign_defenders(lives: &[(usize, i32)], powers: &[i32], greedy: bool) -> Vec<usize> {
    if lives.is_empty() {
        return Vec::new();
    }
    if greedy {
        return greedy_defenders(lives, powers);
    }
    let mut opponents: Vec<(i32, usize)> =
        lives.iter().map(|(seat, life)| (*life, *seat)).collect();
    opponents.sort_unstable();
    let fallback = opponents[0].1;
    let as_u32: Vec<u32> = powers
        .iter()
        .map(|power| u32::try_from((*power).max(0)).unwrap_or(0))
        .collect();
    let mut assigned: Vec<Option<usize>> = vec![None; powers.len()];
    let mut next_standing = None;
    for (life, opponent) in opponents {
        let unassigned: Vec<usize> = (0..powers.len())
            .filter(|index| assigned[*index].is_none() && as_u32[*index] > 0)
            .collect();
        let needed = u32::try_from(life.max(1)).unwrap_or(u32::MAX);
        match super::super::minimal_lethal_subset(&unassigned, &as_u32, needed) {
            Some(subset) => {
                for index in subset {
                    assigned[index] = Some(opponent);
                }
            }
            None => {
                next_standing.get_or_insert(opponent);
            }
        }
    }
    let leftover = next_standing.unwrap_or(fallback);
    assigned
        .into_iter()
        .map(|target| target.unwrap_or(leftover))
        .collect()
}

/// Slices 2-40: each attacker in order to the opponent with the least unassigned life still
/// above 0 (ties: lowest seat); once every opponent's life is assigned, the lowest seat.
fn greedy_defenders(lives: &[(usize, i32)], powers: &[i32]) -> Vec<usize> {
    let mut left: std::collections::BTreeMap<usize, i32> = lives.iter().copied().collect();
    let mut out = Vec::with_capacity(powers.len());
    for power in powers {
        let target = left
            .iter()
            .filter(|(_, life)| **life > 0)
            .min_by_key(|(opponent, life)| (**life, **opponent))
            .or_else(|| left.iter().min_by_key(|(opponent, _)| **opponent))
            .map(|(opponent, _)| *opponent)
            .expect("lives is not empty");
        *left.get_mut(&target).expect("target is a living opponent") -= power;
        out.push(target);
    }
    out
}
