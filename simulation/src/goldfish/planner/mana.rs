//! Mana planning for the engine-driven planner (`planner`): which mana abilities to activate
//! to pay a cost.
//!
//! Every mana option is *probed* on a clone of the verified engine (`engine::GameState::
//! activate`): what it adds to the pool, the life it costs, whether it sacrifices its source,
//! and whether it puts a trigger on the stack are read from the engine's result, never from a
//! second interpretation of the card. The solver then picks the cheapest set of options (by a
//! policy penalty) whose mana pays the cost; the engine re-checks the payment when the spell is
//! cast, and a failure there rolls the whole attempt back.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

use crate::engine::{ColoredMana, ConditionalSpend, GameState};
use crate::game::{self, CardInstanceId};
use crate::ir::{AbilityKind, CardDefinition, CardType, ManaSymbol, Supertype};

/// One unit of mana an option adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unit {
    Normal(ColoredMana),
    /// Colorless mana that can't pay for nonartifact spells (`AddRestrictedMana`).
    Restricted,
    /// Conditional mana (`AddConditionalManaAnyColor`).
    Conditional(ColoredMana, ConditionalSpend),
}

/// One way to activate one mana ability of one permanent, as the engine resolved it on a clone.
#[derive(Clone, Debug)]
pub(super) struct ManaOption {
    pub source: CardInstanceId,
    pub ability: usize,
    pub choice: Option<ColoredMana>,
    /// The permanents the activation taps as its cost (a tap-tokens mana ability).
    pub selected: Vec<crate::engine::ObjectId>,
    pub units: Vec<Unit>,
    /// Policy cost of using this option (lower is better).
    pub penalty: i32,
}

const CHOICES: [ColoredMana; 6] = [
    ColoredMana::White,
    ColoredMana::Blue,
    ColoredMana::Black,
    ColoredMana::Red,
    ColoredMana::Green,
    ColoredMana::Colorless,
];

/// Policy penalties (`ManaOption::penalty`): every tapped source costs `TAP`; a creature
/// source more (it could attack or convoke), life and sacrifice much more, a trigger it puts
/// on the stack (City of Brass) more, and a source that could make more colors a little more
/// (keep the flexible ones for later).
const TAP: i32 = 10;
const CREATURE: i32 = 4;
const LIFE: i32 = 15;
const SACRIFICE: i32 = 40;
const TRIGGER: i32 = 8;
const COLOR_FLEX: i32 = 1;
/// Before combat on the planner's turn, a creature that could still attack (Bello's animated
/// mana rocks) is tapped only when no plan without it pays (slice 36, the old runtime's
/// `plan_mana_sources` order: attack-capable sources after everything else).
const ATTACKER: i32 = 1000;

/// How many recent `options` answers are remembered (per thread).
const OPTIONS_MEMO: usize = 8;

/// A remembered `options` answer: the player, the state asked about, the answer.
type OptionsAnswer = (usize, GameState, Vec<Vec<ManaOption>>);

thread_local! {
    /// The last `OPTIONS_MEMO` answers, oldest first.
    static RECENT_OPTIONS: RefCell<VecDeque<OptionsAnswer>> =
        const { RefCell::new(VecDeque::new()) };
}

/// Every mana option the player can activate now, grouped by source permanent (at most one
/// option per source is used: each one taps or sacrifices it).
///
/// The answer is a pure function of `me` and the (compared-in-full) state, and the planner
/// asks again for an unchanged state often (each cast attempt that fails before changing the
/// state; on Baylen's Rabbit boards over half of all calls, each probing hundreds of
/// activations), so recent answers are remembered: a remembered answer is exactly the one
/// recomputing would give.
pub(super) fn options(me: usize, state: &GameState) -> Vec<Vec<ManaOption>> {
    let remembered = RECENT_OPTIONS.with(|recent| {
        recent
            .borrow()
            .iter()
            .find(|(player, known, _)| *player == me && known == state)
            .map(|(_, _, groups)| groups.clone())
    });
    if let Some(groups) = remembered {
        return groups;
    }
    let groups = compute_options(me, state);
    RECENT_OPTIONS.with(|recent| {
        let mut recent = recent.borrow_mut();
        if recent.len() == OPTIONS_MEMO {
            recent.pop_front();
        }
        recent.push_back((me, state.clone(), groups.clone()));
    });
    groups
}

fn compute_options(me: usize, state: &GameState) -> Vec<Vec<ManaOption>> {
    let mut groups = Vec::new();
    let me_id = game::PlayerId::new(me as u32);
    for card in state.game.cards_in(game::Zone::Battlefield).to_vec() {
        let Ok(object) = state.game.object(card) else {
            continue;
        };
        if object.controller != me_id || !state.registered_permanents.contains_key(&card) {
            continue;
        }
        let Ok(definition) = state.effective_definition(card) else {
            continue;
        };
        let mut group = Vec::new();
        for (index, ability) in definition.abilities.iter().enumerate() {
            if ability.kind != AbilityKind::Mana {
                continue;
            }
            // A tap-tokens mana ability (Baylen): one group per disjoint set of spare tokens
            // (`tokens::spare_tokens`, P24), each its own source of one activation.
            if let Some((count, filter)) = super::tokens::tap_tokens_cost(ability) {
                let precombat = state.game.turn.phase == game::Phase::PrecombatMain;
                let Ok(spare) = super::tokens::spare_tokens(me, state, filter, precombat) else {
                    continue;
                };
                if super::tokens::policy().no_mana {
                    continue;
                }
                for chunk in spare.chunks_exact(count.max(1)) {
                    let options = probe_ability(me, state, card, &definition, index, chunk);
                    if !options.is_empty() {
                        groups.push(options);
                    }
                }
                continue;
            }
            group.extend(probe_ability(me, state, card, &definition, index, &[]));
        }
        if !group.is_empty() {
            let colors: Vec<ColoredMana> = {
                let mut colors: Vec<ColoredMana> = group
                    .iter()
                    .flat_map(|option: &ManaOption| option.units.iter())
                    .map(unit_color)
                    .collect();
                colors.sort_unstable();
                colors.dedup();
                colors
            };
            for option in &mut group {
                option.penalty += COLOR_FLEX * (colors.len() as i32 - 1).max(0);
            }
            groups.push(group);
        }
    }
    groups
}

fn unit_color(unit: &Unit) -> ColoredMana {
    match unit {
        Unit::Normal(color) | Unit::Conditional(color, _) => *color,
        Unit::Restricted => ColoredMana::Colorless,
    }
}

/// The options of one mana ability: activated with no choice if the engine accepts that,
/// otherwise once per mana choice it accepts (distinct results only).
fn probe_ability(
    me: usize,
    state: &GameState,
    card: CardInstanceId,
    definition: &CardDefinition,
    ability: usize,
    selected: &[crate::engine::ObjectId],
) -> Vec<ManaOption> {
    // One failed tap check rules out every color before cloning a token-heavy board.
    if definition.abilities[ability].cost == crate::ir::Cost::TapSource
        && let Some(&id) = state.registered_permanents.get(&card)
        && (state
            .permanents
            .get(&id)
            .is_some_and(|source| source.tapped)
            || state.check_tap_sickness(definition, id).is_err())
    {
        return Vec::new();
    }
    if let Some(option) = probe(me, state, card, definition, ability, None, selected) {
        return vec![option];
    }
    let mut found: Vec<ManaOption> = Vec::new();
    for choice in CHOICES {
        if let Some(option) = probe(me, state, card, definition, ability, Some(choice), selected)
            && !found.iter().any(|other| other.units == option.units)
        {
            found.push(option);
        }
    }
    found
}

fn probe(
    me: usize,
    state: &GameState,
    card: CardInstanceId,
    definition: &CardDefinition,
    ability: usize,
    choice: Option<ColoredMana>,
    selected: &[crate::engine::ObjectId],
) -> Option<ManaOption> {
    let id = state.legacy_object_id(card).ok()?;
    // `next` is this probe's own copy, dropped if the activation fails.
    let mut next = state.clone();
    next.activate_on_scratch_copy(definition, ability, me, id, selected, &[], choice)
        .ok()?;
    let units = pool_gain(me, state, &next)?;
    if units.is_empty() {
        return None;
    }
    let life = state.players[me].life - next.players[me].life;
    let sacrificed = next.game.zone_of(card).ok()? != game::Zone::Battlefield;
    let triggers = next.stack.len().saturating_sub(state.stack.len()) as i32;
    let sources = state.registered_sources();
    let creature = state
        .characteristics_for(&sources, id)
        .is_ok_and(|characteristics| characteristics.card_types.contains(&CardType::Creature));
    // Each tapped token creature counts like a tapped creature source.
    let tapped_creatures = selected
        .iter()
        .filter(|token| {
            state
                .characteristics_for(&sources, **token)
                .is_ok_and(|characteristics| {
                    characteristics.card_types.contains(&CardType::Creature)
                })
        })
        .count() as i32;
    let attacker = creature && selected.is_empty() && could_attack_now(me, state, id);
    let penalty = TAP
        + if attacker { ATTACKER } else { 0 }
        + if creature && selected.is_empty() {
            CREATURE
        } else {
            0
        }
        + super::tokens::policy().mana_penalty.unwrap_or(CREATURE) * tapped_creatures
        + LIFE * life.max(0)
        + if sacrificed { SACRIFICE } else { 0 }
        + TRIGGER * triggers;
    Some(ManaOption {
        source: card,
        ability,
        choice,
        selected: selected.to_vec(),
        units,
        penalty,
    })
}

/// Whether `id` is a creature of the planner's with positive power that could still be
/// declared as an attacker this turn (its precombat main phase only).
pub(super) fn could_attack_now(me: usize, state: &GameState, id: crate::engine::ObjectId) -> bool {
    state.game.turn.phase == game::Phase::PrecombatMain
        && state.active_player == me
        && state
            .permanents
            .get(&id)
            .is_some_and(|permanent| permanent.controller == me)
        && state.can_attack(id).unwrap_or(false)
        && state
            .characteristics_for(&state.registered_sources(), id)
            .is_ok_and(|characteristics| characteristics.power > 0)
}

/// The mana `after` has in `me`'s pool beyond `before`; `None` if anything was spent (a mana
/// ability with a mana cost: not planned here).
fn pool_gain(me: usize, before: &GameState, after: &GameState) -> Option<Vec<Unit>> {
    let old = &before.players[me];
    let new = &after.players[me];
    let mut units = Vec::new();
    for color in CHOICES {
        let was = old.mana.get(&color).copied().unwrap_or(0);
        let now = new.mana.get(&color).copied().unwrap_or(0);
        if now < was {
            return None;
        }
        for _ in was..now {
            units.push(Unit::Normal(color));
        }
    }
    if new.restricted_mana < old.restricted_mana
        || new.conditional_mana.len() < old.conditional_mana.len()
        || new.conditional_mana[..old.conditional_mana.len()] != old.conditional_mana[..]
    {
        return None;
    }
    for _ in old.restricted_mana..new.restricted_mana {
        units.push(Unit::Restricted);
    }
    for unit in &new.conditional_mana[old.conditional_mana.len()..] {
        units.push(Unit::Conditional(unit.color, unit.spend.clone()));
    }
    Some(units)
}

/// The mana already in `me`'s pool, as units.
pub(super) fn pool_units(me: usize, state: &GameState) -> Vec<Unit> {
    let player = &state.players[me];
    let mut units = Vec::new();
    for color in CHOICES {
        for _ in 0..player.mana.get(&color).copied().unwrap_or(0) {
            units.push(Unit::Normal(color));
        }
    }
    for _ in 0..player.restricted_mana {
        units.push(Unit::Restricted);
    }
    for unit in &player.conditional_mana {
        units.push(Unit::Conditional(unit.color, unit.spend.clone()));
    }
    units
}

/// What a cost needs: exact colored symbols, `{G/W}` hybrids and generic mana.
#[derive(Clone, Debug, Default)]
pub(super) struct Need {
    colored: BTreeMap<ColoredMana, u32>,
    hybrid_gw: u32,
    generic: u32,
}

impl Need {
    /// `None` for a cost the solver can't plan (`{X}` left unannounced, Phyrexian mana).
    pub fn from_symbols(symbols: &[ManaSymbol], additional_generic: u32) -> Option<Self> {
        let mut need = Self {
            generic: additional_generic,
            ..Self::default()
        };
        for symbol in symbols {
            match symbol {
                ManaSymbol::Generic(amount) => need.generic += u32::from(*amount),
                ManaSymbol::HybridGreenWhite => need.hybrid_gw += 1,
                ManaSymbol::X | ManaSymbol::PhyrexianGreen => return None,
                colored => {
                    let color = ColoredMana::try_from(*colored).ok()?;
                    *need.colored.entry(color).or_default() += 1;
                }
            }
        }
        Some(need)
    }

    /// This need with up to `taps` generic mana paid another way (convoke), and how many
    /// generic were taken.
    pub fn less_generic(&self, taps: u32) -> (Self, u32) {
        let taken = taps.min(self.generic);
        let mut need = self.clone();
        need.generic -= taken;
        (need, taken)
    }

    pub fn total(&self) -> u32 {
        self.colored.values().sum::<u32>() + self.hybrid_gw + self.generic
    }
}

/// Whether `units` pay `need` for `spell` (`None`: an activation cost, which restricted mana
/// may pay and conditional mana never does). Exact: colored symbols take their color, hybrids
/// green or white, generic anything left.
pub(super) fn pays(units: &[&Unit], need: &Need, spell: Option<&CardDefinition>) -> bool {
    counts_pay(unit_counts(units.iter().copied(), spell), need)
}

/// How many units of each color `units` count as for `spell` (`pays`: restricted mana only
/// for activations and artifact spells, conditional mana only for qualifying spells).
fn unit_counts<'u>(
    units: impl IntoIterator<Item = &'u Unit>,
    spell: Option<&CardDefinition>,
) -> BTreeMap<ColoredMana, u32> {
    let mut counts: BTreeMap<ColoredMana, u32> = BTreeMap::new();
    for unit in units {
        match unit {
            Unit::Normal(color) => *counts.entry(*color).or_default() += 1,
            Unit::Restricted => {
                if spell.is_none_or(|spell| spell.card_types.contains(&CardType::Artifact)) {
                    // Restricted mana is colorless; it can pay {C} and generic.
                    *counts.entry(ColoredMana::Colorless).or_default() += 1;
                }
            }
            Unit::Conditional(color, spend) => {
                if let Some(spell) = spell
                    && qualifies(spend, spell)
                {
                    *counts.entry(*color).or_default() += 1;
                }
            }
        }
    }
    counts
}

/// Whether mana with these per-color `counts` pays `need` (`pays`). Monotone: more mana of
/// any color never stops a payment, which `feasible` relies on.
fn counts_pay(mut counts: BTreeMap<ColoredMana, u32>, need: &Need) -> bool {
    let mut any = 0u32;
    for (color, amount) in &need.colored {
        let have = counts.entry(*color).or_default();
        if *have < *amount {
            return false;
        }
        *have -= amount;
    }
    let green_white = counts.get(&ColoredMana::Green).copied().unwrap_or(0)
        + counts.get(&ColoredMana::White).copied().unwrap_or(0);
    if green_white < need.hybrid_gw {
        return false;
    }
    any += counts.values().sum::<u32>() - need.hybrid_gw;
    any >= need.generic
}

/// The engine's conditional-mana rule (`engine::GameState::plan_spell_payment`).
fn qualifies(spend: &ConditionalSpend, spell: &CardDefinition) -> bool {
    match spend {
        ConditionalSpend::LegendarySpell => spell.supertypes.contains(&Supertype::Legendary),
        ConditionalSpend::CreatureSpellOfType(Some(chosen)) => {
            crate::ir::is_creature_card_of_type(spell, chosen)
        }
        ConditionalSpend::CreatureSpellOfType(None) => false,
    }
}

/// Search budget of `solve` (nodes visited); the best plan found so far is used beyond it.
const NODE_LIMIT: usize = 20_000;

/// A mana plan: (group index, option index) pairs (`solve`).
pub(super) type Plan = Vec<(usize, usize)>;

/// The lowest-penalty choice of at most one option per group whose mana, with the pool's,
/// pays `need`: (group index, option index) pairs, or `None` if no choice pays.
pub(super) fn solve(
    groups: &[Vec<ManaOption>],
    pool: &[Unit],
    need: &Need,
    spell: Option<&CardDefinition>,
) -> Option<Plan> {
    let pool_refs: Vec<&Unit> = pool.iter().collect();
    if pays(&pool_refs, need, spell) {
        return Some(Vec::new());
    }
    // Bug fix (slice 42, Baylen seed 9138): `Search` stops at `NODE_LIMIT` only once it has a
    // plan, and prunes on the unit count alone, so a cost no choice can pay for color (Baylen's
    // {R}{G}{W} with no red source among 27 groups) visited every subset: hours. An exact
    // color-aware feasibility check settles those first. It only ever answers `None` where the
    // full search would have found no plan, so every plan returned is unchanged.
    if feasible(groups, &pool_refs, need, spell) == Some(false) {
        return None;
    }
    // Cheapest groups first, so the first plans found are already good.
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|group| {
        (
            groups[*group].iter().map(|option| option.penalty).min(),
            *group,
        )
    });
    let mut search = Search {
        groups,
        order: &order,
        need,
        spell,
        best: None,
        nodes: 0,
        chosen: Vec::new(),
        units: pool_refs,
    };
    search.visit(0, 0);
    search.best.map(|(_, plan)| plan)
}

/// Search budget of `feasible` (nodes visited); beyond it the answer is unknown (`None`).
const FEASIBLE_NODE_LIMIT: usize = 100_000;

/// Whether some choice of at most one option per group pays `need` with the pool: `Some(true)`
/// or `Some(false)` exactly, `None` past `FEASIBLE_NODE_LIMIT`. Because more mana never hurts
/// (`counts_pay` is monotone), choosing an option of every non-empty group is never worse than
/// skipping it, so only full choices are searched, and a subtree is pruned as soon as even the
/// most of each color its remaining groups could add (per color, independently: an upper bound)
/// cannot pay.
fn feasible(
    groups: &[Vec<ManaOption>],
    pool: &[&Unit],
    need: &Need,
    spell: Option<&CardDefinition>,
) -> Option<bool> {
    let options: Vec<Vec<BTreeMap<ColoredMana, u32>>> = groups
        .iter()
        .filter(|group| !group.is_empty())
        .map(|group| {
            group
                .iter()
                .map(|option| unit_counts(&option.units, spell))
                .collect()
        })
        .collect();
    // bound[position]: per color, the most the groups from `position` on could add.
    let mut bound = vec![BTreeMap::<ColoredMana, u32>::new(); options.len() + 1];
    for position in (0..options.len()).rev() {
        let mut most = bound[position + 1].clone();
        for color in CHOICES {
            let best = options[position]
                .iter()
                .map(|counts| counts.get(&color).copied().unwrap_or(0))
                .max()
                .unwrap_or(0);
            if best > 0 {
                *most.entry(color).or_default() += best;
            }
        }
        bound[position] = most;
    }
    let mut nodes = 0usize;
    feasible_visit(
        &options,
        &bound,
        0,
        unit_counts(pool.iter().copied(), spell),
        need,
        &mut nodes,
    )
}

fn feasible_visit(
    options: &[Vec<BTreeMap<ColoredMana, u32>>],
    bound: &[BTreeMap<ColoredMana, u32>],
    position: usize,
    counts: BTreeMap<ColoredMana, u32>,
    need: &Need,
    nodes: &mut usize,
) -> Option<bool> {
    *nodes += 1;
    if *nodes > FEASIBLE_NODE_LIMIT {
        return None;
    }
    let mut most = counts.clone();
    for (color, amount) in &bound[position] {
        *most.entry(*color).or_default() += amount;
    }
    if !counts_pay(most, need) {
        return Some(false);
    }
    if position == options.len() || counts_pay(counts.clone(), need) {
        // Every group chosen and the upper bound (now exact) pays; or it pays already.
        return Some(true);
    }
    for option in &options[position] {
        let mut next = counts.clone();
        for (color, amount) in option {
            *next.entry(*color).or_default() += amount;
        }
        match feasible_visit(options, bound, position + 1, next, need, nodes) {
            Some(false) => {}
            other => return other,
        }
    }
    Some(false)
}

struct Search<'a> {
    groups: &'a [Vec<ManaOption>],
    order: &'a [usize],
    need: &'a Need,
    spell: Option<&'a CardDefinition>,
    best: Option<(i32, Vec<(usize, usize)>)>,
    nodes: usize,
    chosen: Vec<(usize, usize)>,
    units: Vec<&'a Unit>,
}

impl<'a> Search<'a> {
    fn visit(&mut self, position: usize, penalty: i32) {
        self.nodes += 1;
        if self.nodes > NODE_LIMIT && self.best.is_some() {
            return;
        }
        if self.best.as_ref().is_some_and(|(best, _)| penalty >= *best) {
            return;
        }
        if pays(&self.units, self.need, self.spell) {
            let mut plan = self.chosen.clone();
            plan.sort_unstable();
            self.best = Some((penalty, plan));
            return;
        }
        if position == self.order.len() {
            return;
        }
        // Not enough mana left in the remaining groups: prune.
        let remaining: usize = self.order[position..]
            .iter()
            .map(|group| {
                self.groups[*group]
                    .iter()
                    .map(|option| option.units.len())
                    .max()
                    .unwrap_or(0)
            })
            .sum();
        if (self.units.len() + remaining) < self.need.total() as usize {
            return;
        }
        let group = self.order[position];
        for (index, option) in self.groups[group].iter().enumerate() {
            let before = self.units.len();
            self.units.extend(option.units.iter());
            self.chosen.push((group, index));
            self.visit(position + 1, penalty + option.penalty);
            self.chosen.pop();
            self.units.truncate(before);
        }
        self.visit(position + 1, penalty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(source: u64, units: Vec<Unit>, penalty: i32) -> ManaOption {
        let mut game = game::GameState::new([game::PlayerId::new(0)], 1).unwrap();
        let mut card = None;
        for _ in 0..source {
            card = Some(
                game.register_card(
                    "Source",
                    game::PlayerId::new(0),
                    game::Zone::Battlefield,
                    false,
                )
                .unwrap(),
            );
        }
        ManaOption {
            source: card.unwrap(),
            ability: 0,
            choice: None,
            selected: Vec::new(),
            units,
            penalty,
        }
    }

    #[test]
    fn solver_takes_the_cheapest_sources_that_pay_colors_and_generic() {
        use ColoredMana::*;
        let groups = vec![
            vec![option(1, vec![Unit::Normal(Green)], 10)],
            vec![
                option(2, vec![Unit::Normal(Red)], 11),
                option(2, vec![Unit::Normal(Green)], 11),
            ],
            vec![option(
                3,
                vec![Unit::Normal(Colorless), Unit::Normal(Colorless)],
                10,
            )],
            vec![option(4, vec![Unit::Normal(Red)], 50)],
        ];
        // {1}{R}{G}: Forest + the dual as red + Sol Ring is penalty 31; the dual as green
        // can't make red, the expensive red source is avoided.
        let need = Need::from_symbols(
            &[ManaSymbol::Generic(1), ManaSymbol::Red, ManaSymbol::Green],
            0,
        )
        .unwrap();
        let plan = solve(&groups, &[], &need, None).unwrap();
        assert_eq!(plan, vec![(0, 0), (1, 0), (2, 0)]);
        // Impossible: two blue.
        let need = Need::from_symbols(&[ManaSymbol::Blue, ManaSymbol::Blue], 0).unwrap();
        assert!(solve(&groups, &[], &need, None).is_none());
        // The pool alone pays.
        let need = Need::from_symbols(&[ManaSymbol::Green], 0).unwrap();
        assert_eq!(
            solve(&groups, &[Unit::Normal(Green)], &need, None),
            Some(vec![])
        );
    }

    #[test]
    fn restricted_and_conditional_mana_pay_only_what_they_may() {
        let need = Need::from_symbols(&[ManaSymbol::Generic(1)], 0).unwrap();
        let restricted = Unit::Restricted;
        let mut creature = CardDefinition {
            name: "Bear".into(),
            mana_cost: vec![ManaSymbol::Generic(1)],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power: 2,
            toughness: 2,
            abilities: vec![],
            other_face: None,
        };
        assert!(!pays(&[&restricted], &need, Some(&creature)));
        assert!(pays(&[&restricted], &need, None));
        creature.card_types.push(CardType::Artifact);
        assert!(pays(&[&restricted], &need, Some(&creature)));
        let legendary = Unit::Conditional(ColoredMana::Green, ConditionalSpend::LegendarySpell);
        assert!(!pays(&[&legendary], &need, Some(&creature)));
        assert!(!pays(&[&legendary], &need, None));
        creature.supertypes.push(Supertype::Legendary);
        assert!(pays(&[&legendary], &need, Some(&creature)));
    }

    #[test]
    fn a_color_no_source_makes_is_refused_without_searching_every_subset() {
        use ColoredMana::*;
        // Baylen seed 9138 (slice 42): {R}{G}{W} with 27 sources and no red one ran for hours.
        // 40 one-option groups (2^40 subsets) must now answer at once, and still pay what
        // they can.
        let mut groups: Vec<Vec<ManaOption>> = (0..39)
            .map(|index| vec![option(1, vec![Unit::Normal(Green)], 10 + index)])
            .collect();
        groups.push(vec![
            option(1, vec![Unit::Normal(White)], 11),
            option(1, vec![Unit::Normal(Green)], 11),
        ]);
        let need = Need::from_symbols(&[ManaSymbol::Red, ManaSymbol::Green, ManaSymbol::White], 0)
            .unwrap();
        let started = std::time::Instant::now();
        assert!(solve(&groups, &[], &need, None).is_none());
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        let need = Need::from_symbols(&[ManaSymbol::Green, ManaSymbol::White], 0).unwrap();
        assert_eq!(
            solve(&groups, &[], &need, None),
            Some(vec![(0, 0), (39, 0)])
        );
        // Red in the pool makes it payable again.
        let need = Need::from_symbols(&[ManaSymbol::Red, ManaSymbol::Green, ManaSymbol::White], 0)
            .unwrap();
        assert_eq!(
            solve(&groups, &[Unit::Normal(Red)], &need, None),
            Some(vec![(0, 0), (39, 0)])
        );
        // Joint infeasibility the per-color bound alone can't see: the one dual is the only
        // white and the only extra source of green.
        let groups = vec![
            vec![option(1, vec![Unit::Normal(Green)], 10)],
            vec![
                option(2, vec![Unit::Normal(White)], 11),
                option(2, vec![Unit::Normal(Green)], 11),
            ],
        ];
        let need = Need::from_symbols(
            &[ManaSymbol::Green, ManaSymbol::Green, ManaSymbol::White],
            0,
        )
        .unwrap();
        assert_eq!(feasible(&groups, &[], &need, None), Some(false));
        assert!(solve(&groups, &[], &need, None).is_none());
    }
}
