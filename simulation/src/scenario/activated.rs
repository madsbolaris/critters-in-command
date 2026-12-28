//! Executed scenarios for the `SimpleActivatedAbility` family: targeted untap, keyword grant,
//! damage, and graveyard return; and targetless destroy-all, put-from-hand, and
//! search-to-hand. Every scenario runs in a registered world (real card instances with
//! definitions in hand, library, graveyard, and on the battlefield), activates the ability
//! with real costs and captured targets, and snapshots the whole game, so semantic mutations
//! are killed by executed behavior rather than by the definition snapshot.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects as having no behavioral
//! coverage.

use super::*;
use crate::ir::CounterType;

#[derive(Clone, Debug)]
pub struct ActivatedEffectScenario {
    pub ability_index: usize,
    pub players: usize,
    pub activator: usize,
    /// The source is on the battlefield under player 0's control; otherwise it is in
    /// player 0's graveyard.
    pub source_present: bool,
    pub source_tapped: bool,
    pub source_entered_this_turn: bool,
    pub funding: ManaFunding,
    pub world: Vec<WorldCard>,
    /// Indexes into `world`.
    pub targets: Vec<usize>,
    pub choice: CardChoice,
    pub pithing_needle: bool,
    pub abilities_removed: bool,
    pub repeat: bool,
    pub counter: bool,
    pub stack_only: bool,
    pub target_leaves: bool,
    pub source_leaves: bool,
    pub end_turn: bool,
    /// The source starts in player 0's hand and enters the battlefield through the real
    /// entry path, so its self-entry replacements (entering with counters) apply. Only set
    /// for cards that enter with counters; other cards are placed directly.
    pub source_enters: bool,
    /// After entry, set the source's count of the activation cost's counter kind.
    pub source_cost_counters: Option<u32>,
    /// Activate and resolve repeatedly (refunding mana and untapping the source between
    /// activations) until an activation fails, to show the counter cost exhausts.
    pub exhaust: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaFunding {
    /// Exactly the activation's mana cost.
    Exact,
    /// One mana short (one generic, else one colored symbol, removed).
    Short,
    /// The cost plus one extra colorless, which must remain in the pool.
    Extra,
    /// Twice the cost, so a repeated activation can only fail on a non-mana cost.
    Double,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldZone {
    Battlefield,
    Hand,
    Graveyard,
    Library,
}

#[derive(Clone, Debug)]
pub struct WorldCard {
    pub name: String,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub basic: bool,
    pub mana_value: u8,
    pub power: i32,
    pub toughness: i32,
    pub indestructible: bool,
    pub owner: usize,
    pub zone: WorldZone,
    pub tapped: bool,
}

#[derive(Clone, Debug)]
pub enum CardChoice {
    FirstLegal,
    Decline,
    /// Indexes into `world`.
    Select(Vec<usize>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Untap,
    GainKeyword,
    Damage(u16),
    Return,
    DestroyAll,
    PutFromHand,
    SearchToHand,
}

fn family(effect: &Effect) -> Option<Family> {
    Some(match effect {
        Effect::UntapTarget => Family::Untap,
        Effect::GainAbilityTarget { .. } => Family::GainKeyword,
        Effect::DealDamageToTarget { amount } => Family::Damage(*amount),
        Effect::ReturnFromGraveyardToHandTarget => Family::Return,
        Effect::DestroyAll { .. } => Family::DestroyAll,
        Effect::PutFromHandOntoBattlefield { .. } => Family::PutFromHand,
        Effect::SearchLibraryPutInHand { .. } => Family::SearchToHand,
        _ => return None,
    })
}

/// True if the ability carries one of the family's effects (in any shape).
pub(super) fn is_activated_family(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| family(effect).is_some())
}

fn cost_supported(cost: &Cost) -> bool {
    match cost {
        Cost::TapSource | Cost::Mana(_) => true,
        Cost::Composite(costs) => {
            !costs.is_empty()
                && costs.iter().all(|cost| {
                    matches!(
                        cost,
                        Cost::TapSource | Cost::Mana(_) | Cost::RemoveCounters { .. }
                    )
                })
                && costs
                    .iter()
                    .filter(|cost| matches!(cost, Cost::TapSource))
                    .count()
                    <= 1
                && costs
                    .iter()
                    .filter(|cost| matches!(cost, Cost::RemoveCounters { .. }))
                    .count()
                    <= 1
        }
        _ => false,
    }
}

/// The (single) remove-counters part of an activation cost.
fn cost_counters(cost: &Cost) -> Option<(CounterType, u8)> {
    match cost {
        Cost::RemoveCounters { counter, amount } => Some((*counter, *amount)),
        Cost::Composite(costs) => costs.iter().find_map(cost_counters),
        _ => None,
    }
}

/// The counters the card enters with, from its `WithCounters` self-entry replacements.
fn entry_counters(card: &CardDefinition) -> Vec<(CounterType, u8)> {
    card.abilities
        .iter()
        .flat_map(|ability| &ability.effects)
        .filter_map(|effect| match effect {
            Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::WithCounters { counter, amount },
            } => Some((*counter, *amount)),
            _ => None,
        })
        .collect()
}

fn cost_mana(cost: &Cost) -> Vec<ManaSymbol> {
    match cost {
        Cost::Mana(symbols) => symbols.clone(),
        Cost::Composite(costs) => costs.iter().flat_map(cost_mana).collect(),
        _ => vec![],
    }
}

const PERMANENT_TYPES: [CardType; 4] = [
    CardType::Artifact,
    CardType::Creature,
    CardType::Enchantment,
    CardType::Land,
];

fn supported_shape(ability: &Ability) -> Option<Family> {
    if ability.kind != AbilityKind::Activated
        || ability.trigger.is_some()
        || ability.activation_condition.is_some()
        || ability.effects.len() != 1
        || !cost_supported(&ability.cost)
    {
        return None;
    }
    let family = family(&ability.effects[0])?;
    let targeted = matches!(
        family,
        Family::Untap | Family::GainKeyword | Family::Damage(_) | Family::Return
    );
    if !targeted {
        if !ability.targets.is_empty() {
            return None;
        }
        return match &ability.effects[0] {
            Effect::DestroyAll { .. } => Some(family),
            Effect::PutFromHandOntoBattlefield { filter, .. } => (filter.card_types.is_empty()
                || filter
                    .card_types
                    .iter()
                    .any(|kind| PERMANENT_TYPES.contains(kind)))
            .then_some(family),
            Effect::SearchLibraryPutInHand { .. } => Some(family),
            _ => None,
        };
    }
    let [spec] = ability.targets.as_slice() else {
        return None;
    };
    let zone_supported = match family {
        Family::Return => spec.zones == [crate::ir::Zone::Graveyard],
        _ => spec.zones == [crate::ir::Zone::Battlefield],
    };
    let filter = &spec.filter;
    if spec.minimum != 1
        || spec.maximum != 1
        || !zone_supported
        || filter.token == Some(true)
        || filter.owner.is_some()
        || legal_target_type(family, &filter.card_types).is_none()
    {
        return None;
    }
    Some(family)
}

/// The card type of a legal target: Creature for damage (the only modeled damage
/// recipient), else the filter's first type, else Artifact for an unrestricted filter.
fn legal_target_type(family: Family, card_types: &[CardType]) -> Option<CardType> {
    match family {
        Family::Damage(_) => (card_types.is_empty() || card_types.contains(&CardType::Creature))
            .then_some(CardType::Creature),
        _ => Some(card_types.first().copied().unwrap_or(CardType::Artifact)),
    }
}

fn other_type(card_types: &[CardType]) -> Option<CardType> {
    if card_types.is_empty() {
        return None;
    }
    PERMANENT_TYPES
        .into_iter()
        .find(|kind| !card_types.contains(kind))
}

pub(super) fn world_card(
    name: &str,
    card_types: Vec<CardType>,
    owner: usize,
    zone: WorldZone,
) -> WorldCard {
    WorldCard {
        name: name.into(),
        card_types,
        subtypes: vec![],
        basic: false,
        mana_value: 2,
        power: 2,
        toughness: 2,
        indestructible: false,
        owner,
        zone,
        tapped: false,
    }
}

fn base(
    ability_index: usize,
    world: Vec<WorldCard>,
    targets: Vec<usize>,
) -> ActivatedEffectScenario {
    ActivatedEffectScenario {
        ability_index,
        players: 2,
        activator: 0,
        source_present: true,
        source_tapped: false,
        source_entered_this_turn: false,
        funding: ManaFunding::Exact,
        world,
        targets,
        choice: CardChoice::FirstLegal,
        pithing_needle: false,
        abilities_removed: false,
        repeat: false,
        counter: false,
        stack_only: false,
        target_leaves: false,
        source_leaves: false,
        end_turn: false,
        source_enters: false,
        source_cost_counters: None,
        exhaust: false,
    }
}

type Case = (String, ActivatedEffectScenario, Vec<&'static str>);

fn push(cases: &mut Vec<Case>, id: &str, case: ActivatedEffectScenario, nodes: &[&'static str]) {
    cases.push((id.to_owned(), case, nodes.to_vec()));
}

/// Activation-level cases shared by every family: costs, controller, presence, prohibition,
/// ability removal, stack timing, and source departure.
fn common_cases(ability: &Ability, valid: &ActivatedEffectScenario, cases: &mut Vec<Case>) {
    let with = |update: &dyn Fn(&mut ActivatedEffectScenario)| {
        let mut case = valid.clone();
        update(&mut case);
        case
    };
    if cost_taps_source(&ability.cost) {
        push(
            cases,
            "source-tapped",
            with(&|case| case.source_tapped = true),
            &["cost.tap-source"],
        );
        push(
            cases,
            "repeat-while-tapped",
            with(&|case| {
                case.repeat = true;
                case.funding = ManaFunding::Double;
            }),
            &["cost.tap-source", "ability.stack"],
        );
    }
    if let Some((_, amount)) = cost_counters(&ability.cost) {
        push(
            cases,
            "no-cost-counters",
            with(&|case| case.source_cost_counters = Some(0)),
            &["cost.remove-counters"],
        );
        if amount > 1 {
            push(
                cases,
                "too-few-cost-counters",
                with(&|case| case.source_cost_counters = Some(u32::from(amount) - 1)),
                &["cost.remove-counters"],
            );
        }
        push(
            cases,
            "cost-counters-exhaust",
            with(&|case| case.exhaust = true),
            &["cost.remove-counters", "replacement.entry-counters"],
        );
    }
    let mana = cost_mana(&ability.cost);
    if !mana.is_empty() {
        push(
            cases,
            "no-mana",
            with(&|case| case.funding = ManaFunding::None),
            &["cost.mana"],
        );
        let total: u32 = mana
            .iter()
            .map(|symbol| match symbol {
                ManaSymbol::Generic(amount) => u32::from(*amount),
                _ => 1,
            })
            .sum();
        if total > 1 {
            push(
                cases,
                "one-mana-short",
                with(&|case| case.funding = ManaFunding::Short),
                &["cost.mana-amount"],
            );
        }
        push(
            cases,
            "extra-mana-remains",
            with(&|case| case.funding = ManaFunding::Extra),
            &["cost.mana-amount"],
        );
    }
    push(
        cases,
        "wrong-controller",
        with(&|case| case.activator = 1),
        &["cost.controller"],
    );
    push(
        cases,
        "source-absent",
        with(&|case| case.source_present = false),
        &["ability.source-zone"],
    );
    push(
        cases,
        "source-entered-this-turn",
        with(&|case| case.source_entered_this_turn = true),
        &["cost.summoning-sickness"],
    );
    push(
        cases,
        "pithing-needle",
        with(&|case| case.pithing_needle = true),
        &["ability.kind"],
    );
    push(
        cases,
        "abilities-removed",
        with(&|case| case.abilities_removed = true),
        &["ability.removal"],
    );
    push(
        cases,
        "countered",
        with(&|case| case.counter = true),
        &["ability.stack", "cost.atomic"],
    );
    push(
        cases,
        "on-stack-before-resolution",
        with(&|case| case.stack_only = true),
        &["ability.stack"],
    );
    push(
        cases,
        "source-left-before-resolution",
        with(&|case| case.source_leaves = true),
        &["effect.source-independent"],
    );
}

fn targeted_cases(
    ability_index: usize,
    ability: &Ability,
    family: Family,
    cases: &mut Vec<Case>,
) -> ActivatedEffectScenario {
    let spec = &ability.targets[0];
    let filter = &spec.filter;
    let legal_type = legal_target_type(family, &filter.card_types).expect("supported shape");
    let (zone, other_zone) = if family == Family::Return {
        (WorldZone::Graveyard, WorldZone::Battlefield)
    } else {
        (WorldZone::Battlefield, WorldZone::Graveyard)
    };
    let tapped = family == Family::Untap;
    let mana_value = filter
        .minimum_mana_value
        .unwrap_or(2)
        .min(filter.maximum_mana_value.unwrap_or(u8::MAX));
    let legal = |name: &str, owner: usize, kind: CardType| {
        let mut target = world_card(name, vec![kind], owner, zone);
        target.subtypes = filter.subtypes.clone();
        target.mana_value = mana_value;
        target.tapped = tapped && zone == WorldZone::Battlefield;
        if let Family::Damage(amount) = family {
            target.toughness = i32::from(amount) + 1;
        }
        target
    };
    let mut world = vec![
        legal("Own target", 0, legal_type),
        legal("Opponent target", 1, legal_type),
        {
            let mut untapped = legal("Untapped target", 0, legal_type);
            untapped.tapped = false;
            untapped
        },
        {
            let mut wrong = legal("Wrong-zone target", 0, legal_type);
            wrong.zone = other_zone;
            wrong.tapped = false;
            wrong
        },
    ];
    let wrong_type = other_type(&filter.card_types).map(|kind| {
        world.push(legal("Wrong-type target", 0, kind));
        world.len() - 1
    });
    let mut other_types = Vec::new();
    for kind in filter.card_types.iter().copied() {
        // Every listed type gets its own legal target, including planeswalkers and battles
        // (accepted as targets even where resolution then fails closed).
        let placeable = zone != WorldZone::Battlefield
            || !matches!(kind, CardType::Instant | CardType::Sorcery);
        if kind != legal_type && placeable {
            world.push(legal("Alternative-type target", 0, kind));
            other_types.push((kind, world.len() - 1));
        }
    }
    let lethal = if let Family::Damage(amount) = family {
        let mut lethal = legal("Lethal target", 0, legal_type);
        lethal.toughness = i32::from(amount.max(1));
        world.push(lethal.clone());
        lethal.name = "Indestructible target".into();
        lethal.indestructible = true;
        world.push(lethal);
        Some((world.len() - 2, world.len() - 1))
    } else {
        None
    };
    let valid = base(ability_index, world, vec![0]);
    let with_targets = |targets: Vec<usize>| {
        let mut case = valid.clone();
        case.targets = targets;
        case
    };
    push(
        cases,
        "valid",
        valid.clone(),
        &["effect", "target.captured", "cost.paid"],
    );
    push(
        cases,
        "opponent-target",
        with_targets(vec![1]),
        &["target.controller"],
    );
    push(
        cases,
        "untapped-target",
        with_targets(vec![2]),
        &["effect.target-state"],
    );
    push(
        cases,
        "wrong-zone-target",
        with_targets(vec![3]),
        &["target.zone"],
    );
    if let Some(index) = wrong_type {
        push(
            cases,
            "wrong-type-target",
            with_targets(vec![index]),
            &["target.card-type"],
        );
    }
    for (kind, index) in other_types {
        let id = format!("{}-target", format!("{kind:?}").to_lowercase());
        cases.push((id, with_targets(vec![index]), vec!["target.card-type"]));
    }
    push(
        cases,
        "no-target",
        with_targets(vec![]),
        &["target.minimum"],
    );
    push(
        cases,
        "two-targets",
        with_targets(vec![0, 2]),
        &["target.maximum"],
    );
    push(
        cases,
        "target-left-before-resolution",
        {
            let mut case = valid.clone();
            case.target_leaves = true;
            case
        },
        &["target.legality-on-resolution"],
    );
    if let Some((lethal, indestructible)) = lethal {
        push(
            cases,
            "lethal-damage",
            with_targets(vec![lethal]),
            &["effect.damage-amount", "state-based.lethal-damage"],
        );
        push(
            cases,
            "indestructible-target",
            with_targets(vec![indestructible]),
            &["effect.damage-amount", "keyword.indestructible"],
        );
    }
    if family == Family::GainKeyword {
        push(
            cases,
            "duration-expires",
            {
                let mut case = valid.clone();
                case.end_turn = true;
                case
            },
            &["effect.duration"],
        );
    }
    valid
}

fn destroy_all_world() -> Vec<WorldCard> {
    use CardType::*;
    use WorldZone::Battlefield as B;
    let mut world = vec![
        world_card("Own creature", vec![Creature], 0, B),
        world_card("Opponent creature", vec![Creature], 1, B),
        world_card("Own artifact", vec![Artifact], 0, B),
        world_card("Opponent tapped artifact", vec![Artifact], 1, B),
        world_card("Own enchantment", vec![Enchantment], 0, B),
        world_card("Opponent aura", vec![Enchantment], 1, B),
        world_card("Own land", vec![Land], 0, B),
        world_card("Opponent land", vec![Land], 1, B),
        world_card("Opponent planeswalker", vec![Planeswalker], 1, B),
        world_card("Indestructible creature", vec![Creature], 0, B),
        world_card("Zero-value artifact", vec![Artifact], 0, B),
        world_card("Equipment", vec![Artifact], 0, B),
        world_card("Artifact creature", vec![Artifact, Creature], 1, B),
    ];
    world[3].tapped = true;
    world[5].subtypes = vec![Subtype::Aura];
    world[9].indestructible = true;
    world[10].mana_value = 0;
    world[11].subtypes = vec![Subtype::Equipment];
    world
}

fn hand_or_library_cases(
    ability_index: usize,
    filter: &crate::ir::SearchLibraryFilter,
    zone: WorldZone,
    cases: &mut Vec<Case>,
) -> ActivatedEffectScenario {
    let matching_type = filter
        .card_types
        .iter()
        .copied()
        .find(|kind| PERMANENT_TYPES.contains(kind))
        .unwrap_or(CardType::Creature);
    let matching = |name: &str, owner: usize| {
        let mut matching = world_card(name, vec![matching_type], owner, zone);
        matching.subtypes = filter.subtypes_any.iter().take(1).cloned().collect();
        matching.basic = filter.basic == Some(true);
        matching.mana_value = 4;
        matching
    };
    let nonmatching_type = other_type(&filter.card_types);
    let mut world = vec![
        matching("First matching card", 0),
        matching("Second matching card", 0),
        world_card("Sorcery card", vec![CardType::Sorcery], 0, zone),
        matching("Opponent matching card", 1),
    ];
    let nonmatching = nonmatching_type.map(|kind| {
        world.insert(0, world_card("Nonmatching card", vec![kind], 0, zone));
        0
    });
    let offset = usize::from(nonmatching.is_some());
    let (first, second, sorcery, foreign) = (offset, offset + 1, offset + 2, offset + 3);
    let valid = base(ability_index, world.clone(), vec![]);
    let with_choice = |choice: CardChoice| {
        let mut case = valid.clone();
        case.choice = choice;
        case
    };
    let effect_node = if zone == WorldZone::Hand {
        "effect.put-from-hand"
    } else {
        "effect.search-to-hand"
    };
    push(
        cases,
        "first-legal",
        valid.clone(),
        &[effect_node, "effect.maximum", "effect.filter"],
    );
    push(
        cases,
        "select-second",
        with_choice(CardChoice::Select(vec![second])),
        &[effect_node, "effect.choice"],
    );
    push(
        cases,
        "decline",
        with_choice(CardChoice::Decline),
        &["effect.optional"],
    );
    push(
        cases,
        "select-two",
        with_choice(CardChoice::Select(vec![first, second])),
        &["effect.maximum"],
    );
    push(
        cases,
        "select-sorcery",
        with_choice(CardChoice::Select(vec![sorcery])),
        &["effect.permanent-card"],
    );
    push(
        cases,
        "select-opponent-card",
        with_choice(CardChoice::Select(vec![foreign])),
        &["effect.zone-owner"],
    );
    if let Some(index) = nonmatching {
        push(
            cases,
            "select-nonmatching",
            with_choice(CardChoice::Select(vec![index])),
            &["effect.filter"],
        );
        let mut only = valid.clone();
        only.world = vec![
            world[index].clone(),
            world[sorcery].clone(),
            world[foreign].clone(),
        ];
        push(
            cases,
            "no-matching-card",
            only,
            &["effect.filter", "effect.optional"],
        );
    }
    if zone == WorldZone::Library && filter.card_types.is_empty() && filter.basic.is_none() {
        // An unqualified search finds a card of any type: a land and an instant as well as
        // the creature and sorcery cards above.
        for (suffix, kind) in [
            ("select-land", CardType::Land),
            ("select-instant", CardType::Instant),
            ("select-artifact", CardType::Artifact),
        ] {
            let mut case = valid.clone();
            case.world
                .push(world_card("Other-type card", vec![kind], 0, zone));
            case.choice = CardChoice::Select(vec![case.world.len() - 1]);
            push(cases, suffix, case, &[effect_node, "effect.filter"]);
        }
    }
    let mut empty = valid.clone();
    empty.world = vec![world[foreign].clone()];
    push(cases, "empty-zone", empty, &["effect.optional"]);
    valid
}

/// Scenarios for every family ability, or `None` if any family ability has an unsupported
/// shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let entry = entry_counters(card);
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        // ETB triggers (even with a family effect such as put-from-hand) belong to
        // `entered`, which fails closed on its own unsupported shapes.
        // Metalcraft-restricted abilities (Inventors' Fair) belong to `metalcraft`; discard,
        // pay-life, and sacrifice costs (Trading Post) belong to `tokens`; Burgeoning's
        // land-played put-from-hand trigger belongs to `land_trigger_overload`.
        if !is_activated_family(ability)
            || super::entered::is_enters_family(ability)
            || super::metalcraft::is_metalcraft_family(ability)
            || super::tokens::is_costed_family(ability)
            || super::land_trigger_overload::owns_ability(ability)
            || super::lands::owns_ability(ability)
            || super::upkeep_draw::owns_ability(ability)
            || super::random_spells::owns_ability(ability)
            || super::portal_key_forge::owns_ability(ability)
            || super::flail_fanatic_vaultborn::owns_ability(ability)
            || super::ring_carnosaur::owns_ability(ability)
            || super::hanweir::owns_ability(ability)
            || super::etali_saga::owns_ability(ability)
            // Eiganjo's channel (attacking-or-blocking target) belongs to `phase_channel_aura`.
            || crate::ir::is_eiganjo_channel_ability(ability)
        {
            continue;
        }
        let family = supported_shape(ability)?;
        // A remove-counters cost is only exercised on a source that enters with at least
        // that many counters of the same kind (fail closed otherwise).
        if let Some((counter, amount)) = cost_counters(&ability.cost)
            && !entry
                .iter()
                .any(|(entered, count)| *entered == counter && *count >= amount)
        {
            return None;
        }
        let mut cases = Vec::new();
        let valid = match (family, &ability.effects[0]) {
            (Family::DestroyAll, _) => {
                let valid = base(ability_index, destroy_all_world(), vec![]);
                push(
                    &mut cases,
                    "valid",
                    valid.clone(),
                    &[
                        "effect.destroy-all",
                        "effect.filter",
                        "keyword.indestructible",
                    ],
                );
                let mut survivors = valid.clone();
                survivors.world = destroy_all_world()
                    .into_iter()
                    .filter(|card| {
                        card.indestructible
                            || card.card_types.contains(&CardType::Land)
                            || card.card_types.contains(&CardType::Planeswalker)
                    })
                    .collect();
                push(&mut cases, "only-survivors", survivors, &["effect.filter"]);
                valid
            }
            (Family::PutFromHand, Effect::PutFromHandOntoBattlefield { filter, .. }) => {
                hand_or_library_cases(ability_index, filter, WorldZone::Hand, &mut cases)
            }
            (Family::SearchToHand, Effect::SearchLibraryPutInHand { filter, .. }) => {
                hand_or_library_cases(ability_index, filter, WorldZone::Library, &mut cases)
            }
            _ => targeted_cases(ability_index, ability, family, &mut cases),
        };
        common_cases(ability, &valid, &mut cases);
        for (suffix, case, nodes) in cases {
            let mut case = case;
            case.source_enters = !entry.is_empty();
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-activated-{suffix}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::ActivatedEffect { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

/// Loyalty a fixture planeswalker is placed with. World cards are placed directly (no entry
/// replacements), and a planeswalker with no loyalty is put into its owner's graveyard by
/// the state-based action (CR 704.5i), so fixtures start with this many loyalty counters.
pub(super) const WORLD_PLANESWALKER_LOYALTY: u32 = 3;

/// Give a battlefield fixture planeswalker its starting loyalty counters.
pub(super) fn seed_world_loyalty(object: &mut game::ObjectState, card: &WorldCard) {
    if card.card_types.contains(&CardType::Planeswalker) {
        object.counters.insert(
            crate::ir::CounterType::Loyalty
                .game_counter_name()
                .to_owned(),
            WORLD_PLANESWALKER_LOYALTY,
        );
    }
}

pub(super) fn world_definition(card: &WorldCard) -> CardDefinition {
    CardDefinition {
        name: card.name.clone(),
        mana_cost: if card.mana_value > 0 {
            vec![ManaSymbol::Generic(card.mana_value)]
        } else {
            vec![]
        },
        supertypes: if card.basic {
            vec![crate::ir::Supertype::Basic]
        } else {
            vec![]
        },
        card_types: card.card_types.clone(),
        subtypes: card.subtypes.clone(),
        power: card.power,
        toughness: card.toughness,
        abilities: if card.indestructible {
            vec![static_keyword_ability(Keyword::Indestructible)]
        } else {
            vec![]
        },
        other_face: None,
    }
}

fn pool(cost: &Cost, funding: ManaFunding) -> Vec<(ColoredMana, game::Mana, u8)> {
    let mut colored = std::collections::BTreeMap::<ColoredMana, u8>::new();
    let mut generic = 0u8;
    for symbol in cost_mana(cost) {
        match symbol {
            ManaSymbol::Generic(amount) => generic = generic.saturating_add(amount),
            symbol => {
                let color = ColoredMana::try_from(symbol).expect("non-generic mana symbol");
                *colored.entry(color).or_default() += 1;
            }
        }
    }
    match funding {
        ManaFunding::Exact => {}
        ManaFunding::None => {
            colored.clear();
            generic = 0;
        }
        ManaFunding::Extra => generic = generic.saturating_add(1),
        ManaFunding::Double => {
            generic = generic.saturating_mul(2);
            for amount in colored.values_mut() {
                *amount = amount.saturating_mul(2);
            }
        }
        ManaFunding::Short => {
            if generic > 0 {
                generic -= 1;
            } else if let Some((_, amount)) = colored.iter_mut().next() {
                *amount -= 1;
            }
        }
    }
    if generic > 0 {
        *colored.entry(ColoredMana::Colorless).or_default() += generic;
    }
    colored
        .into_iter()
        .filter(|(_, amount)| *amount > 0)
        .map(|(color, amount)| {
            let mana = match color {
                ColoredMana::White => game::Mana::White,
                ColoredMana::Blue => game::Mana::Blue,
                ColoredMana::Black => game::Mana::Black,
                ColoredMana::Red => game::Mana::Red,
                ColoredMana::Green => game::Mana::Green,
                ColoredMana::Colorless => game::Mana::Colorless,
            };
            (color, mana, amount)
        })
        .collect()
}

fn fund(
    state: &mut GameState,
    cost: &Cost,
    funding: ManaFunding,
    activator: usize,
) -> Result<(), EngineError> {
    for (color, mana, amount) in pool(cost, funding) {
        *state.players[activator].mana.entry(color).or_default() += amount;
        state
            .game
            .player_mut(game::PlayerId::new(activator as u32))
            .map_err(EngineError::Game)?
            .add_mana(mana, u32::from(amount))
            .map_err(EngineError::Game)?;
    }
    Ok(())
}

/// Activate and resolve (first legal choice) until activation fails, untapping the source
/// and refunding the mana cost between activations. Capped so a mutated cost that never
/// runs out still terminates; the snapshot shows how many activations succeeded.
fn exhaust(
    state: &mut GameState,
    card: &CardDefinition,
    case: &ActivatedEffectScenario,
    source: game::CardInstanceId,
    cost: &Cost,
) -> Result<Option<EngineError>, EngineError> {
    const CAP: usize = 8;
    for attempt in 0..CAP {
        if attempt > 0 {
            if state.game.zone_of(source).map_err(EngineError::Game)? != game::Zone::Battlefield {
                return Ok(None);
            }
            state
                .game
                .object_mut(source)
                .map_err(EngineError::Game)?
                .tapped = false;
            fund(state, cost, case.funding, case.activator)?;
            state.sync_zone_counts()?;
        }
        let source_id = state.legacy_object_id(source)?;
        if let Err(error) = state.activate(
            card,
            case.ability_index,
            case.activator,
            source_id,
            &[],
            &[],
            None,
        ) {
            return Ok(Some(error));
        }
        if !state.stack.is_empty()
            && let Err(error) =
                state.resolve_top_with_search_choice(None, LibrarySearchChoice::FirstLegal)
        {
            return Ok(Some(error));
        }
    }
    Ok(None)
}

/// Build the world and run the activation. `Err` is a setup failure (the card under test
/// could not even be put into the scenario's starting state); `Ok` carries the action error.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &ActivatedEffectScenario,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let entering = case.source_present && case.source_enters;
    let source = state.register_card(
        card.clone(),
        0,
        if entering {
            game::Zone::Hand(player(0))
        } else if case.source_present {
            game::Zone::Battlefield
        } else {
            game::Zone::Graveyard(player(0))
        },
    )?;
    if entering {
        state.enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false)?;
        if let Some(count) = case.source_cost_counters {
            let (counter, _) = card
                .abilities
                .get(case.ability_index)
                .and_then(|ability| cost_counters(&ability.cost))
                .ok_or(EngineError::UnsupportedCost)?;
            let counters = &mut state
                .game
                .object_mut(source)
                .map_err(EngineError::Game)?
                .counters;
            counters.remove(counter.game_counter_name());
            if count > 0 {
                counters.insert(counter.game_counter_name().to_owned(), count);
            }
        }
    }
    if case.source_present {
        let object = state.game.object_mut(source).map_err(EngineError::Game)?;
        object.tapped = case.source_tapped;
        object.summoning_sick = case.source_entered_this_turn;
        object.abilities_removed = case.abilities_removed;
    }
    let mut world = Vec::with_capacity(case.world.len());
    for entry in &case.world {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let id = state.register_card(world_definition(entry), entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.tapped = entry.tapped;
            object.summoning_sick = false;
            seed_world_loyalty(object, entry);
        }
        world.push(id);
    }
    // A mutated card may have lost the ability; activation then reports UnknownAbility.
    let cost = card
        .abilities
        .get(case.ability_index)
        .map_or(Cost::None, |ability| ability.cost.clone());
    fund(state, &cost, case.funding, case.activator)?;
    state.modifiers.named_activated_abilities_prohibited = case.pithing_needle;
    state.sync_zone_counts()?;
    if case.exhaust {
        return exhaust(state, card, case, source, &cost);
    }
    let targets = case
        .targets
        .iter()
        .map(|index| state.legacy_object_id(world[*index]))
        .collect::<Result<Vec<_>, _>>()?;
    let source_id = state.legacy_object_id(source)?;
    if let Err(error) = state.activate(
        card,
        case.ability_index,
        case.activator,
        source_id,
        &[],
        &targets,
        None,
    ) {
        return Ok(Some(error));
    }
    let mut error = None;
    if case.repeat {
        error = state
            .activate(
                card,
                case.ability_index,
                case.activator,
                source_id,
                &[],
                &targets,
                None,
            )
            .err();
    }
    if state.stack.is_empty() || case.stack_only {
        return Ok(error);
    }
    if case.counter {
        return Ok(state.counter_top().err().or(error));
    }
    if case.target_leaves {
        for index in &case.targets {
            let card = world[*index];
            let destination = match state.game.zone_of(card).map_err(EngineError::Game)? {
                game::Zone::Battlefield => game::Zone::Graveyard(player(case.world[*index].owner)),
                _ => game::Zone::Exile,
            };
            state
                .game
                .move_card(card, destination)
                .map_err(EngineError::Game)?;
        }
        state.sync_zone_counts()?;
    }
    if case.source_leaves {
        state
            .game
            .move_card(source, game::Zone::Exile)
            .map_err(EngineError::Game)?;
        state.sync_zone_counts()?;
    }
    let choice = match &case.choice {
        CardChoice::FirstLegal => LibrarySearchChoice::FirstLegal,
        CardChoice::Decline => LibrarySearchChoice::Decline,
        CardChoice::Select(indexes) => {
            LibrarySearchChoice::Select(indexes.iter().map(|index| world[*index]).collect())
        }
    };
    let resolution = state.resolve_top_with_search_choice(None, choice).err();
    if resolution.is_none() && case.end_turn {
        state.end_turn();
    }
    Ok(resolution.or(error))
}

pub(super) fn execute(card: &CardDefinition, case: &ActivatedEffectScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok(error) => snapshot(&state, error, None),
        Err(setup) => {
            let mut result = snapshot(&state, None, None);
            result.activation_error = Some(format!("setup: {setup:?}"));
            result
        }
    }
}
