//! Executed scenarios for the beginning-of-step triggered family and the "doesn't untap
//! during your untap step" restriction (Mana Vault's shape):
//!
//! - `BeginningOfUpkeepTriggeredAbility` / `BeginningOfDrawTriggeredAbility` with one
//!   untargeted effect: controller damage, untap-source, or an optional `DoIfCostPaid` mana
//!   payment that untaps the source;
//! - an optional intervening-if `SourceTapped` condition, checked when the step begins and
//!   again on resolution;
//! - `DoesNotUntapDuringControllersUntapStep`;
//! - `BeginningOfFirstMainTriggeredAbility` (Blinkmoth Urn's shape): a `Controller`- or
//!   `EachPlayer`-scoped first-main trigger whose single effect adds one mana per permanent
//!   of the given card types that the receiving player (controller or active player)
//!   controls, counted on resolution.
//!
//! Every scenario registers the card on the battlefield, drives real untap/upkeep/draw steps
//! through the engine (`perform_untap_step`, `begin_step`, `resolve_top_with_cost_choice`),
//! and snapshots the whole shared game, so semantic mutations are killed by executed
//! behavior. Triggers are queued by scanning the card's abilities for the step's event, so a
//! mutated card (event changed, ability removed) is observed, not assumed.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::*;
use crate::ir::{AffectedPlayer, Condition, TriggerEvent};

/// One step of a scripted turn fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggeredStep {
    Untap,
    Upkeep,
    Draw,
    /// The beginning of the active player's precombat main phase.
    FirstMain,
}

/// Something done to the source after its step trigger is put on the stack and before it
/// resolves, to exercise the intervening-if recheck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeforeResolution {
    Nothing,
    Tap,
    Untap,
    /// The source leaves the battlefield (exiled).
    Leave,
    /// A vanilla artifact controlled by this player enters the battlefield.
    ArtifactEnters {
        controller: usize,
    },
    /// The first extra permanent (`TriggeredStepScenario::permanents[0]`) is exiled.
    ExtraLeaves,
}

#[derive(Clone, Debug)]
pub struct TriggeredStepScenario {
    pub players: usize,
    /// The active player; the source is controlled by player 0.
    pub active: usize,
    pub source_tapped: bool,
    pub abilities_removed: bool,
    pub steps: Vec<TriggeredStep>,
    /// Colorless mana put into the controller's pool when the upkeep begins.
    pub upkeep_mana: u8,
    /// The answer to every optional "you may pay" prompt.
    pub pay: bool,
    pub before_resolution: BeforeResolution,
    /// Vanilla permanents on the battlefield besides the source: (controller, card types).
    pub permanents: Vec<(usize, Vec<CardType>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Damage,
    UntapSource,
    PayToUntap(u8),
    ManaPerPermanent,
}

fn step_trigger_event(ability: &Ability) -> Option<TriggerEvent> {
    ability
        .trigger
        .as_ref()
        .map(|trigger| trigger.event)
        .filter(|event| {
            matches!(
                event,
                TriggerEvent::Upkeep | TriggerEvent::Draw | TriggerEvent::BeginningOfFirstMain
            )
        })
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn is_triggered_step_family(ability: &Ability) -> bool {
    step_trigger_event(ability).is_some()
        || ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::DoesNotUntapDuringControllersUntapStep))
}

fn supported_shape(ability: &Ability) -> Option<Shape> {
    let trigger = ability.trigger.as_ref()?;
    if ability.kind != AbilityKind::Triggered
        || ability.cost != Cost::None
        || ability.activation_condition.is_some()
        || !ability.targets.is_empty()
        || !matches!(trigger.condition, None | Some(Condition::SourceTapped(_)))
    {
        return None;
    }
    match ability.effects.as_slice() {
        [
            Effect::DealDamage {
                player: AffectedPlayer::Controller,
                ..
            },
        ] => Some(Shape::Damage),
        [Effect::UntapSource] => Some(Shape::UntapSource),
        [
            Effect::DoIfCostPaid {
                cost: Cost::Mana(symbols),
                effect,
            },
        ] if **effect == Effect::UntapSource => {
            let mut total = 0u8;
            for symbol in symbols {
                let ManaSymbol::Generic(amount) = symbol else {
                    return None;
                };
                total = total.checked_add(*amount)?;
            }
            Some(Shape::PayToUntap(total))
        }
        [
            Effect::AddManaForEachControlledPermanent {
                mana,
                player: AffectedPlayer::Controller | AffectedPlayer::ActivePlayer,
                card_types,
            },
        ] if trigger.event == TriggerEvent::BeginningOfFirstMain
            && !matches!(mana, ManaSymbol::Generic(_))
            && !card_types.is_empty() =>
        {
            Some(Shape::ManaPerPermanent)
        }
        _ => None,
    }
}

fn does_not_untap_supported(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects == [Effect::DoesNotUntapDuringControllersUntapStep]
}

type Case = (String, TriggeredStepScenario, Vec<&'static str>);

fn base(steps: Vec<TriggeredStep>, source_tapped: bool) -> TriggeredStepScenario {
    TriggeredStepScenario {
        players: 2,
        active: 0,
        source_tapped,
        abilities_removed: false,
        steps,
        upkeep_mana: 0,
        pay: false,
        before_resolution: BeforeResolution::Nothing,
        permanents: vec![],
    }
}

fn push(
    cases: &mut Vec<Case>,
    id: impl Into<String>,
    case: TriggeredStepScenario,
    nodes: &[&'static str],
) {
    cases.push((id.into(), case, nodes.to_vec()));
}

fn trigger_cases(
    event: TriggerEvent,
    condition: Option<&Condition>,
    shape: Shape,
    cases: &mut Vec<Case>,
) {
    let step = match event {
        TriggerEvent::Upkeep => TriggeredStep::Upkeep,
        _ => TriggeredStep::Draw,
    };
    let prefix = match event {
        TriggerEvent::Upkeep => "upkeep",
        _ => "draw",
    };
    let condition_nodes: &[&'static str] = if condition.is_some() {
        &["trigger.intervening-if"]
    } else {
        &[]
    };
    let with = |tapped: bool, update: &dyn Fn(&mut TriggeredStepScenario)| {
        let mut case = base(vec![step], tapped);
        update(&mut case);
        case
    };
    let mut nodes = vec!["trigger.step", "trigger.controller"];
    nodes.extend_from_slice(condition_nodes);
    // The trigger fires (or not, per its intervening-if) with the source tapped and untapped.
    for tapped in [true, false] {
        let state = if tapped { "tapped" } else { "untapped" };
        match shape {
            Shape::PayToUntap(amount) => {
                for (suffix, mana, pay, extra) in [
                    (
                        "pay",
                        amount,
                        true,
                        &["effect.untap-source", "cost.optional-mana"][..],
                    ),
                    ("decline", amount, false, &["cost.optional-mana"][..]),
                    (
                        "cannot-pay",
                        amount.saturating_sub(1),
                        true,
                        &["cost.optional-mana", "cost.amount"][..],
                    ),
                    (
                        "pay-with-extra",
                        amount.saturating_add(1),
                        true,
                        &["cost.amount"][..],
                    ),
                ] {
                    let mut case_nodes = nodes.clone();
                    case_nodes.extend_from_slice(extra);
                    push(
                        cases,
                        format!("{prefix}-{state}-{suffix}"),
                        with(tapped, &|case| {
                            case.upkeep_mana = mana;
                            case.pay = pay;
                        }),
                        &case_nodes,
                    );
                }
            }
            Shape::Damage | Shape::UntapSource => {
                let mut case_nodes = nodes.clone();
                case_nodes.push(if shape == Shape::Damage {
                    "effect.damage-controller"
                } else {
                    "effect.untap-source"
                });
                push(
                    cases,
                    format!("{prefix}-{state}"),
                    with(tapped, &|_| {}),
                    &case_nodes,
                );
            }
            Shape::ManaPerPermanent => unreachable!("first-main shapes use first_main_cases"),
        }
    }
    let funded = |case: &mut TriggeredStepScenario| {
        if let Shape::PayToUntap(amount) = shape {
            case.upkeep_mana = amount;
            case.pay = true;
        }
    };
    push(
        cases,
        format!("{prefix}-opponent-turn"),
        with(true, &|case| {
            case.active = 1;
            funded(case);
        }),
        &["trigger.controller"],
    );
    push(
        cases,
        format!("{prefix}-abilities-removed"),
        with(true, &|case| {
            case.abilities_removed = true;
            funded(case);
        }),
        &["duration.abilities"],
    );
    // Intervening-if recheck: the condition changes between trigger and resolution.
    for (suffix, tapped, before) in [
        ("tapped-then-untapped", true, BeforeResolution::Untap),
        ("untapped-then-tapped", false, BeforeResolution::Tap),
        ("source-left", true, BeforeResolution::Leave),
    ] {
        // Without an intervening-if, a departed source's pay-to-untap could still spend mana
        // on resolution; XMage's handling of that payment is not pinned here, so only
        // conditional triggers (which then do nothing) get the source-left case.
        if before == BeforeResolution::Leave && condition.is_none() {
            continue;
        }
        let mut case_nodes = vec!["trigger.resolution-recheck"];
        case_nodes.extend_from_slice(condition_nodes);
        push(
            cases,
            format!("{prefix}-{suffix}"),
            with(tapped, &|case| {
                case.before_resolution = before;
                funded(case);
            }),
            &case_nodes,
        );
    }
}

/// Scenarios for a first-main mana-per-permanent trigger. Each case puts a mix of vanilla
/// permanents on the battlefield for the source's controller (player 0) and an opponent
/// (player 1), so the count's controller and card-type filters, the receiving player, the
/// trigger's scope (whose turn), its intervening-if (at the trigger and on resolution), and
/// the resolution-time count are all observed in the executed snapshot, which includes every
/// player's mana pool.
fn first_main_cases(condition: Option<&Condition>, cases: &mut Vec<Case>) {
    use CardType::{Artifact, Creature, Enchantment, Land};
    let mixed = || {
        vec![
            (0, vec![Artifact]),
            (0, vec![Artifact, Creature]),
            (0, vec![Creature]),
            (0, vec![Land]),
            (0, vec![Enchantment]),
            (1, vec![Artifact]),
            (1, vec![Artifact]),
            (1, vec![Creature]),
        ]
    };
    let with = |active: usize,
                tapped: bool,
                permanents: Vec<(usize, Vec<CardType>)>,
                before: BeforeResolution| {
        let mut case = base(vec![TriggeredStep::FirstMain], tapped);
        case.active = active;
        case.permanents = permanents;
        case.before_resolution = before;
        case
    };
    let condition_nodes: &[&'static str] = if condition.is_some() {
        &["trigger.intervening-if"]
    } else {
        &[]
    };
    let nodes = |extra: &[&'static str]| {
        let mut nodes = vec!["trigger.first-main", "effect.mana-per-permanent"];
        nodes.extend_from_slice(extra);
        nodes
    };
    use BeforeResolution::{ArtifactEnters, ExtraLeaves, Leave, Nothing, Tap, Untap};
    for tapped in [false, true] {
        let state = if tapped { "tapped" } else { "untapped" };
        let mut case_nodes = nodes(&["filter.controller", "filter.card-type"]);
        case_nodes.extend_from_slice(condition_nodes);
        push(
            cases,
            format!("first-main-{state}-alone"),
            with(0, tapped, vec![], Nothing),
            &case_nodes,
        );
        push(
            cases,
            format!("first-main-{state}-mixed-permanents"),
            with(0, tapped, mixed(), Nothing),
            &case_nodes,
        );
        let mut each = nodes(&["trigger.each-player", "effect.receiving-player"]);
        each.extend_from_slice(condition_nodes);
        push(
            cases,
            format!("first-main-opponent-turn-{state}"),
            with(1, tapped, mixed(), Nothing),
            &each,
        );
    }
    push(
        cases,
        "first-main-noncreature-nonartifact-only",
        with(
            0,
            false,
            vec![(0, vec![Land]), (0, vec![Creature]), (0, vec![Enchantment])],
            Nothing,
        ),
        &nodes(&["filter.card-type"]),
    );
    push(
        cases,
        "first-main-opponent-turn-without-matching-permanents",
        with(
            1,
            false,
            vec![(0, vec![Artifact]), (1, vec![Creature])],
            Nothing,
        ),
        &nodes(&["trigger.each-player", "filter.controller"]),
    );
    push(
        cases,
        "first-main-third-player-turn",
        {
            let mut case = with(
                2,
                false,
                vec![
                    (1, vec![Artifact]),
                    (2, vec![Artifact]),
                    (2, vec![Artifact, Creature]),
                ],
                Nothing,
            );
            case.players = 3;
            case
        },
        &nodes(&["trigger.each-player", "effect.receiving-player"]),
    );
    push(
        cases,
        "first-main-abilities-removed",
        {
            let mut case = with(0, false, mixed(), Nothing);
            case.abilities_removed = true;
            case
        },
        &["duration.abilities"],
    );
    // The count is taken on resolution.
    for (suffix, active, before) in [
        (
            "artifact-enters-before-resolution",
            0,
            ArtifactEnters { controller: 0 },
        ),
        ("artifact-leaves-before-resolution", 0, ExtraLeaves),
        (
            "opponent-artifact-enters-before-resolution",
            0,
            ArtifactEnters { controller: 1 },
        ),
        (
            "opponent-turn-artifact-enters-before-resolution",
            1,
            ArtifactEnters { controller: 1 },
        ),
    ] {
        push(
            cases,
            format!("first-main-{suffix}"),
            with(active, false, mixed(), before),
            &nodes(&["count.resolution-time"]),
        );
    }
    // Intervening-if recheck on resolution.
    for (suffix, active, tapped, before) in [
        ("untapped-then-tapped", 0, false, Tap),
        ("tapped-then-untapped", 0, true, Untap),
        ("source-left", 0, false, Leave),
        ("opponent-turn-untapped-then-tapped", 1, false, Tap),
    ] {
        let mut case_nodes = vec!["trigger.resolution-recheck"];
        case_nodes.extend_from_slice(condition_nodes);
        push(
            cases,
            format!("first-main-{suffix}"),
            with(active, tapped, mixed(), before),
            &case_nodes,
        );
    }
    // A whole turn: the untap step untaps the source before the first main phase.
    let mut turn = base(
        vec![
            TriggeredStep::Untap,
            TriggeredStep::Upkeep,
            TriggeredStep::Draw,
            TriggeredStep::FirstMain,
        ],
        true,
    );
    turn.permanents = mixed();
    push(
        cases,
        "first-main-after-untap-step",
        turn,
        &["timing.beginning-phase", "trigger.first-main"],
    );
}

/// Scenarios for every family ability, or `None` if any family ability has an unsupported
/// shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let mut cases = Vec::new();
    let mut any = false;
    let mut restricted = false;
    for ability in &card.abilities {
        // Metalcraft intervening-ifs (Inventors' Fair) belong to `metalcraft`.
        // Bonehoard Dracosaur's, Coercive Portal's, and The Immortal Sun's step triggers
        // belong to `upkeep_draw`.
        if !is_triggered_step_family(ability)
            || super::metalcraft::is_metalcraft_family(ability)
            || super::upkeep_draw::owns_ability(ability)
            || super::ring_carnosaur::owns_ability(ability)
            || super::etali_saga::owns_ability(ability)
        {
            continue;
        }
        any = true;
        if ability
            .effects
            .contains(&Effect::DoesNotUntapDuringControllersUntapStep)
        {
            if !does_not_untap_supported(ability) {
                return None;
            }
            restricted = true;
            continue;
        }
        let shape = supported_shape(ability)?;
        let trigger = ability.trigger.as_ref()?;
        if (trigger.event == TriggerEvent::BeginningOfFirstMain)
            != (shape == Shape::ManaPerPermanent)
        {
            return None;
        }
        if shape == Shape::ManaPerPermanent {
            first_main_cases(trigger.condition.as_ref(), &mut cases);
        } else {
            trigger_cases(trigger.event, trigger.condition.as_ref(), shape, &mut cases);
        }
    }
    if !any {
        return Some(vec![]);
    }
    // The untap step, alone and as part of whole beginning phases.
    let untap_nodes: &[&'static str] = if restricted {
        &["restriction.does-not-untap"]
    } else {
        &["untap.step"]
    };
    for (id, tapped, update) in [
        (
            "untap-step-tapped",
            true,
            (|_: &mut TriggeredStepScenario| {}) as fn(&mut TriggeredStepScenario),
        ),
        ("untap-step-untapped", false, |_| {}),
        ("untap-step-opponent-turn", true, |case| case.active = 1),
        ("untap-step-abilities-removed", true, |case| {
            case.abilities_removed = true
        }),
    ] {
        let mut case = base(vec![TriggeredStep::Untap], tapped);
        update(&mut case);
        push(&mut cases, id, case, untap_nodes);
    }
    let phase = vec![
        TriggeredStep::Untap,
        TriggeredStep::Upkeep,
        TriggeredStep::Draw,
    ];
    for (id, tapped, mana, pay) in [
        ("beginning-phase-tapped-decline", true, 4, false),
        ("beginning-phase-tapped-pay", true, 4, true),
        ("beginning-phase-tapped-cannot-pay", true, 3, true),
        ("beginning-phase-untapped", false, 0, false),
        ("beginning-phase-untapped-pay", false, 4, true),
    ] {
        let mut case = base(phase.clone(), tapped);
        case.upkeep_mana = mana;
        case.pay = pay;
        push(
            &mut cases,
            id,
            case,
            &["timing.beginning-phase", "trigger.step"],
        );
    }
    // Two consecutive turns of the controller (with the opponent's turn between).
    let mut two_turns = base(
        vec![
            TriggeredStep::Untap,
            TriggeredStep::Upkeep,
            TriggeredStep::Draw,
            TriggeredStep::Untap,
            TriggeredStep::Upkeep,
            TriggeredStep::Draw,
        ],
        true,
    );
    two_turns.upkeep_mana = 0;
    push(
        &mut cases,
        "two-beginning-phases-tapped",
        two_turns,
        &["timing.beginning-phase", "restriction.does-not-untap"],
    );
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("triggered-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::TriggeredStep { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

/// Build the game and run the scripted steps. `Err` is a setup failure; `Ok` carries the
/// first engine error from the steps themselves.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &TriggeredStepScenario,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let source = state.register_card(card.clone(), 0, game::Zone::Battlefield)?;
    {
        let object = state.game.object_mut(source).map_err(EngineError::Game)?;
        object.tapped = case.source_tapped;
        object.summoning_sick = false;
        object.abilities_removed = case.abilities_removed;
    }
    let mut extras = Vec::new();
    for (index, (controller, card_types)) in case.permanents.iter().enumerate() {
        extras.push(register_vanilla(
            state,
            format!("Scenario Permanent {index}"),
            *controller,
            card_types.clone(),
        )?);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    let mut first_untap = true;
    for step in &case.steps {
        if *step == TriggeredStep::Untap {
            if !first_untap {
                // Pass the turn around the table back to the same active player; every
                // other player's turn gets its own real untap step.
                for _ in 1..case.players {
                    state.end_turn();
                    state.game.turn.step = game::Step::Untap;
                    if let Err(error) = state.perform_untap_step() {
                        return Ok(Some(error));
                    }
                }
                state.end_turn();
            }
            first_untap = false;
            state.game.turn.step = game::Step::Untap;
            if let Err(error) = state.perform_untap_step() {
                return Ok(Some(error));
            }
            continue;
        }
        if *step == TriggeredStep::FirstMain {
            // Every mana pool empties as the beginning phase ends (CR 500.4).
            for index in 0..case.players {
                state.players[index].mana.clear();
                state
                    .game
                    .player_mut(player(index))
                    .map_err(EngineError::Game)?
                    .mana_pool
                    .clear();
            }
            state.game.turn.phase = game::Phase::PrecombatMain;
            state.game.turn.step = game::Step::Main;
            if let Err(error) = state.begin_step(TriggerEvent::BeginningOfFirstMain) {
                return Ok(Some(error));
            }
            before_resolution(state, case, source, &extras)?;
            while !state.stack.is_empty() {
                if let Err(error) = state.resolve_top(None) {
                    return Ok(Some(error));
                }
            }
            continue;
        }
        let (game_step, event) = match step {
            TriggeredStep::Upkeep => (game::Step::Upkeep, TriggerEvent::Upkeep),
            _ => (game::Step::Draw, TriggerEvent::Draw),
        };
        state.game.turn.phase = game::Phase::Beginning;
        state.game.turn.step = game_step;
        // Mana empties between steps (CR 500.4).
        state.players[case.active].mana.clear();
        state
            .game
            .player_mut(player(case.active))
            .map_err(EngineError::Game)?
            .mana_pool
            .clear();
        if event == TriggerEvent::Upkeep && case.upkeep_mana > 0 {
            state.players[case.active]
                .mana
                .insert(ColoredMana::Colorless, case.upkeep_mana);
            state
                .game
                .player_mut(player(case.active))
                .map_err(EngineError::Game)?
                .add_mana(game::Mana::Colorless, u32::from(case.upkeep_mana))
                .map_err(EngineError::Game)?;
        }
        if let Err(error) = state.begin_step(event) {
            return Ok(Some(error));
        }
        before_resolution(state, case, source, &extras)?;
        while !state.stack.is_empty() {
            if let Err(error) = state.resolve_top_with_cost_choice(case.pay) {
                return Ok(Some(error));
            }
        }
    }
    Ok(None)
}

/// Register a vanilla (abilityless) permanent on the battlefield under `controller`.
fn register_vanilla(
    state: &mut GameState,
    name: String,
    controller: usize,
    card_types: Vec<CardType>,
) -> Result<game::CardInstanceId, EngineError> {
    let creature = card_types.contains(&CardType::Creature);
    let card = state.register_card(
        CardDefinition {
            name,
            mana_cost: vec![],
            supertypes: vec![],
            card_types,
            subtypes: vec![],
            power: i32::from(creature),
            toughness: i32::from(creature),
            abilities: vec![],
            other_face: None,
        },
        controller,
        game::Zone::Battlefield,
    )?;
    state
        .game
        .object_mut(card)
        .map_err(EngineError::Game)?
        .summoning_sick = false;
    state.sync_zone_counts()?;
    Ok(card)
}

/// Apply `case.before_resolution` if a trigger is waiting on the stack.
fn before_resolution(
    state: &mut GameState,
    case: &TriggeredStepScenario,
    source: game::CardInstanceId,
    extras: &[game::CardInstanceId],
) -> Result<(), EngineError> {
    if state.stack.is_empty() {
        return Ok(());
    }
    let exile = |state: &mut GameState, card: game::CardInstanceId| {
        if state.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield {
            state
                .game
                .move_card(card, game::Zone::Exile)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
        }
        Ok::<(), EngineError>(())
    };
    match case.before_resolution {
        BeforeResolution::Nothing => {}
        BeforeResolution::Tap | BeforeResolution::Untap => {
            state
                .game
                .set_tapped(source, case.before_resolution == BeforeResolution::Tap)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
        }
        BeforeResolution::Leave => exile(state, source)?,
        BeforeResolution::ArtifactEnters { controller } => {
            register_vanilla(
                state,
                "Scenario Arriving Artifact".into(),
                controller,
                vec![CardType::Artifact],
            )?;
        }
        BeforeResolution::ExtraLeaves => {
            let card = *extras.first().ok_or(EngineError::UnknownPermanent)?;
            exile(state, card)?;
        }
    }
    Ok(())
}

pub(super) fn execute(card: &CardDefinition, case: &TriggeredStepScenario) -> ScenarioSnapshot {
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::ir::Trigger;

    /// Mana Vault exactly as the extractor produces it from the pinned XMage source.
    pub(crate) fn mana_vault() -> CardDefinition {
        let triggered = |event, condition, effect| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event,
                condition,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![effect],
        };
        CardDefinition {
            name: "Mana Vault".into(),
            mana_cost: vec![ManaSymbol::Generic(1)],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![
                Ability {
                    kind: AbilityKind::Static,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::DoesNotUntapDuringControllersUntapStep],
                },
                triggered(
                    TriggerEvent::Upkeep,
                    None,
                    Effect::DoIfCostPaid {
                        cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                        effect: Box::new(Effect::UntapSource),
                    },
                ),
                triggered(
                    TriggerEvent::Draw,
                    Some(Condition::SourceTapped(true)),
                    Effect::DealDamage {
                        player: AffectedPlayer::Controller,
                        amount: 1,
                    },
                ),
                Ability {
                    kind: AbilityKind::Mana,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::TapSource,
                    targets: vec![],
                    effects: vec![Effect::AddMana {
                        mana: ManaSymbol::Colorless,
                        amount: 3,
                    }],
                },
            ],
            other_face: None,
        }
    }

    /// Blinkmoth Urn exactly as the extractor produces it from the pinned XMage source.
    pub(crate) fn blinkmoth_urn() -> CardDefinition {
        CardDefinition {
            name: "Blinkmoth Urn".into(),
            mana_cost: vec![ManaSymbol::Generic(5)],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(Trigger {
                    event: TriggerEvent::BeginningOfFirstMain,
                    condition: Some(Condition::SourceTapped(false)),
                    scope: crate::ir::TriggerScope::EachPlayer,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::AddManaForEachControlledPermanent {
                    mana: ManaSymbol::Colorless,
                    player: AffectedPlayer::ActivePlayer,
                    card_types: vec![CardType::Artifact],
                }],
            }],
            other_face: None,
        }
    }

    #[test]
    fn blinkmoth_fixture_matches_generated_module() {
        assert_eq!(
            &blinkmoth_urn(),
            crate::generated::blinkmoth_urn::definition()
        );
    }

    /// Each player's colorless mana (legacy pool, shared-game pool) after the case.
    fn urn_pools(case: &TriggeredStepScenario) -> (Option<EngineError>, Vec<(u8, u32)>) {
        let mut state = GameState::new(case.players);
        let error = run(&mut state, &blinkmoth_urn(), case).expect("setup");
        let pools = (0..case.players)
            .map(|index| {
                (
                    state.players[index]
                        .mana
                        .get(&ColoredMana::Colorless)
                        .copied()
                        .unwrap_or_default(),
                    state
                        .game
                        .player(game::PlayerId::new(index as u32))
                        .unwrap()
                        .mana_pool
                        .get(&game::Mana::Colorless)
                        .copied()
                        .unwrap_or_default(),
                )
            })
            .collect();
        (error, pools)
    }

    fn urn_case(
        active: usize,
        tapped: bool,
        permanents: Vec<(usize, Vec<CardType>)>,
        before: BeforeResolution,
    ) -> TriggeredStepScenario {
        let mut case = base(vec![TriggeredStep::FirstMain], tapped);
        case.active = active;
        case.permanents = permanents;
        case.before_resolution = before;
        case
    }

    fn mixed() -> Vec<(usize, Vec<CardType>)> {
        use CardType::{Artifact, Creature, Enchantment, Land};
        vec![
            (0, vec![Artifact]),
            (0, vec![Artifact, Creature]),
            (0, vec![Creature]),
            (0, vec![Land]),
            (0, vec![Enchantment]),
            (1, vec![Artifact]),
            (1, vec![Artifact]),
            (1, vec![Creature]),
        ]
    }

    #[test]
    fn urn_adds_colorless_per_artifact_the_active_player_controls() {
        use BeforeResolution::Nothing;
        // Alone: the Urn counts itself.
        assert_eq!(
            urn_pools(&urn_case(0, false, vec![], Nothing)),
            (None, vec![(1, 1), (0, 0)])
        );
        // Urn + artifact + artifact creature; creatures, lands, enchantments and the
        // opponent's artifacts do not count.
        assert_eq!(
            urn_pools(&urn_case(0, false, mixed(), Nothing)),
            (None, vec![(3, 3), (0, 0)])
        );
        // Opponent's first main: the opponent adds one per artifact THEY control.
        assert_eq!(
            urn_pools(&urn_case(1, false, mixed(), Nothing)),
            (None, vec![(0, 0), (2, 2)])
        );
        // Opponent without artifacts: the trigger resolves and adds nothing.
        let mut state = GameState::new(2);
        let case = urn_case(1, false, vec![(1, vec![CardType::Creature])], Nothing);
        assert_eq!(run(&mut state, &blinkmoth_urn(), &case).unwrap(), None);
        assert!(state.events.contains(&Event::AbilityPutOnStack(0)));
        assert!(
            !state
                .events
                .iter()
                .any(|event| matches!(event, Event::ManaAdded(..)))
        );
        // Third player's turn in a three-player game.
        let mut three = urn_case(
            2,
            false,
            vec![(1, vec![CardType::Artifact]), (2, vec![CardType::Artifact])],
            Nothing,
        );
        three.players = 3;
        assert_eq!(urn_pools(&three), (None, vec![(0, 0), (0, 0), (1, 1)]));
    }

    #[test]
    fn urn_intervening_if_is_checked_at_trigger_and_resolution() {
        use BeforeResolution::{Leave, Nothing, Tap, Untap};
        let none = |players: usize| (None, vec![(0, 0); players]);
        assert_eq!(urn_pools(&urn_case(0, true, mixed(), Nothing)), none(2));
        assert_eq!(urn_pools(&urn_case(1, true, mixed(), Nothing)), none(2));
        assert_eq!(urn_pools(&urn_case(0, false, mixed(), Tap)), none(2));
        assert_eq!(urn_pools(&urn_case(1, false, mixed(), Tap)), none(2));
        assert_eq!(urn_pools(&urn_case(0, false, mixed(), Leave)), none(2));
        // Tapped when the phase begins: no trigger even if untapped before it would resolve.
        assert_eq!(urn_pools(&urn_case(0, true, mixed(), Untap)), none(2));
        let mut removed = urn_case(0, false, mixed(), Nothing);
        removed.abilities_removed = true;
        assert_eq!(urn_pools(&removed), none(2));
    }

    #[test]
    fn urn_counts_artifacts_on_resolution() {
        use BeforeResolution::{ArtifactEnters, ExtraLeaves};
        assert_eq!(
            urn_pools(&urn_case(
                0,
                false,
                mixed(),
                ArtifactEnters { controller: 0 }
            ))
            .1,
            vec![(4, 4), (0, 0)]
        );
        assert_eq!(
            urn_pools(&urn_case(0, false, mixed(), ExtraLeaves)).1,
            vec![(2, 2), (0, 0)]
        );
        assert_eq!(
            urn_pools(&urn_case(
                0,
                false,
                mixed(),
                ArtifactEnters { controller: 1 }
            ))
            .1,
            vec![(3, 3), (0, 0)]
        );
        assert_eq!(
            urn_pools(&urn_case(
                1,
                false,
                mixed(),
                ArtifactEnters { controller: 1 }
            ))
            .1,
            vec![(0, 0), (3, 3)]
        );
    }

    #[test]
    fn urn_fires_after_its_controllers_untap_step() {
        let mut turn = base(
            vec![
                TriggeredStep::Untap,
                TriggeredStep::Upkeep,
                TriggeredStep::Draw,
                TriggeredStep::FirstMain,
            ],
            true,
        );
        turn.permanents = mixed();
        assert_eq!(urn_pools(&turn), (None, vec![(3, 3), (0, 0)]));
    }

    #[test]
    fn unsupported_first_main_shapes_fail_closed() {
        let mut card = blinkmoth_urn();
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 1 }];
        assert!(generate(&card).is_none());
        let mut card = blinkmoth_urn();
        card.abilities[0].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn);
        assert!(generate(&card).is_none());
        let mut card = blinkmoth_urn();
        card.abilities[0].effects = vec![Effect::AddManaForEachControlledPermanent {
            mana: ManaSymbol::Colorless,
            player: AffectedPlayer::EachOpponent,
            card_types: vec![CardType::Artifact],
        }];
        assert!(generate(&card).is_none());
        // The per-permanent effect is only a first-main shape.
        let mut card = blinkmoth_urn();
        card.abilities[0].trigger.as_mut().unwrap().event = TriggerEvent::Upkeep;
        assert!(generate(&card).is_none());
        assert_eq!(generate_scenarios(&card).len(), 1);
    }

    /// Run a case and return (final state, error, source tapped?).
    fn run_case(case: &TriggeredStepScenario) -> (GameState, Option<EngineError>, Option<bool>) {
        let card = mana_vault();
        let mut state = GameState::new(case.players);
        let error = run(&mut state, &card, case).expect("setup");
        let source = *state.definitions.keys().next().unwrap();
        let tapped = (state.game.zone_of(source).unwrap() == game::Zone::Battlefield)
            .then(|| state.game.object(source).unwrap().tapped);
        (state, error, tapped)
    }

    fn case(steps: Vec<TriggeredStep>, tapped: bool) -> TriggeredStepScenario {
        base(steps, tapped)
    }

    #[test]
    fn vault_stays_tapped_through_its_controllers_untap_step_only() {
        let (_, error, tapped) = run_case(&case(vec![TriggeredStep::Untap], true));
        assert_eq!((error, tapped), (None, Some(true)));
        let mut removed = case(vec![TriggeredStep::Untap], true);
        removed.abilities_removed = true;
        assert_eq!(run_case(&removed).2, Some(false));
    }

    #[test]
    fn vault_upkeep_payment_untaps_and_decline_or_shortfall_leaves_it_tapped() {
        let mut pay = case(vec![TriggeredStep::Upkeep], true);
        pay.upkeep_mana = 5;
        pay.pay = true;
        let (state, error, tapped) = run_case(&pay);
        assert_eq!((error, tapped), (None, Some(false)));
        assert_eq!(
            state.players[0].mana.get(&ColoredMana::Colorless),
            Some(&1),
            "exactly {{4}} is spent"
        );
        assert!(
            state.events.contains(&Event::OptionalCostPaid(
                state
                    .legacy_object_id(*state.definitions.keys().next().unwrap())
                    .unwrap()
            ))
        );

        let mut decline = pay.clone();
        decline.pay = false;
        let (state, error, tapped) = run_case(&decline);
        assert_eq!((error, tapped), (None, Some(true)));
        assert_eq!(state.players[0].mana.get(&ColoredMana::Colorless), Some(&5));

        let mut short = pay.clone();
        short.upkeep_mana = 3;
        let (state, error, tapped) = run_case(&short);
        assert_eq!((error, tapped), (None, Some(true)));
        assert_eq!(state.players[0].mana.get(&ColoredMana::Colorless), Some(&3));

        // The choose hint is not a condition: an untapped Vault's trigger still offers the
        // payment, and paying spends the mana.
        let mut untapped = pay.clone();
        untapped.source_tapped = false;
        let (state, error, tapped) = run_case(&untapped);
        assert_eq!((error, tapped), (None, Some(false)));
        assert_eq!(state.players[0].mana.get(&ColoredMana::Colorless), Some(&1));
    }

    #[test]
    fn vault_draw_damage_only_when_tapped_at_trigger_and_resolution() {
        let life = |case: &TriggeredStepScenario| run_case(case).0.players[0].life;
        assert_eq!(life(&case(vec![TriggeredStep::Draw], true)), 39);
        assert_eq!(life(&case(vec![TriggeredStep::Draw], false)), 40);
        for before in [BeforeResolution::Untap, BeforeResolution::Leave] {
            let mut recheck = case(vec![TriggeredStep::Draw], true);
            recheck.before_resolution = before;
            assert_eq!(life(&recheck), 40, "{before:?}");
        }
        // Untapped when the step begins: no trigger even if tapped before it would resolve.
        let mut late = case(vec![TriggeredStep::Draw], false);
        late.before_resolution = BeforeResolution::Tap;
        assert_eq!(life(&late), 40);
        // Opponent's draw step: no trigger.
        let mut opponent = case(vec![TriggeredStep::Draw], true);
        opponent.active = 1;
        assert_eq!(life(&opponent), 40);
    }

    #[test]
    fn vault_beginning_phase_combines_untap_restriction_payment_and_damage() {
        let phase = vec![
            TriggeredStep::Untap,
            TriggeredStep::Upkeep,
            TriggeredStep::Draw,
        ];
        let mut decline = case(phase.clone(), true);
        decline.upkeep_mana = 4;
        let (state, error, tapped) = run_case(&decline);
        assert_eq!(
            (error, tapped, state.players[0].life),
            (None, Some(true), 39)
        );
        let mut pay = decline.clone();
        pay.pay = true;
        let (state, error, tapped) = run_case(&pay);
        assert_eq!(
            (error, tapped, state.players[0].life),
            (None, Some(false), 40)
        );
    }

    #[test]
    fn unsupported_family_shapes_fail_closed() {
        let mut card = mana_vault();
        card.abilities[2].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn);
        assert!(generate(&card).is_none());
        let mut card = mana_vault();
        card.abilities[1].effects = vec![Effect::DrawCards { amount: 1 }];
        assert!(generate(&card).is_none());
        let mut card = mana_vault();
        card.abilities[2].effects = vec![Effect::DealDamage {
            player: AffectedPlayer::EachOpponent,
            amount: 1,
        }];
        assert!(generate(&card).is_none());
        assert_eq!(generate_scenarios(&card).len(), 1);
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::tests::{blinkmoth_urn, mana_vault};
    use crate::{
        mutation::mana_permanent_mutations, scenario::generate_scenarios,
        verifier::verify_scenarios,
    };

    /// Mirrors `verify_pending_import_bundle`: behavioral scenarios beyond the definition,
    /// nonempty mutations, every mutation killed (behavioral ones without the definition).
    #[test]
    fn mana_vault_scenarios_verify_and_kill_every_mutation() {
        let card = mana_vault();
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 1);
        for required in [
            "triggered-upkeep-tapped-pay",
            "triggered-upkeep-tapped-decline",
            "triggered-upkeep-tapped-cannot-pay",
            "triggered-draw-tapped",
            "triggered-draw-untapped",
            "triggered-draw-tapped-then-untapped",
            "triggered-untap-step-tapped",
            "triggered-beginning-phase-tapped-pay",
        ] {
            assert!(
                scenarios.iter().any(|scenario| scenario.id == required),
                "missing {required}"
            );
        }
        // The mana ability keeps its own executed scenarios.
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.id.starts_with("ability-3-"))
        );
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        assert!(!mutations.is_empty());
        for description in [
            "remove does-not-untap restriction",
            "remove intervening-if condition",
            "invert source-tapped intervening-if",
            "add source-tapped intervening-if",
            "optional payment too small",
            "optional payment too large",
            "make optional untap free",
            "redirect step damage to opponents",
            "change damage rider amount",
            "change fixed mana amount",
        ] {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == description),
                "missing mutation {description}"
            );
        }
        for mutation in &mutations {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "survived: {}",
                mutation.description
            );
        }
    }

    #[test]
    fn blinkmoth_urn_scenarios_verify_and_kill_every_mutation() {
        let card = blinkmoth_urn();
        let scenarios = generate_scenarios(&card);
        for required in [
            "triggered-first-main-untapped-alone",
            "triggered-first-main-untapped-mixed-permanents",
            "triggered-first-main-tapped-mixed-permanents",
            "triggered-first-main-opponent-turn-untapped",
            "triggered-first-main-untapped-then-tapped",
            "triggered-first-main-tapped-then-untapped",
            "triggered-first-main-artifact-enters-before-resolution",
            "triggered-first-main-artifact-leaves-before-resolution",
            "triggered-first-main-noncreature-nonartifact-only",
        ] {
            assert!(
                scenarios.iter().any(|scenario| scenario.id == required),
                "missing {required}"
            );
        }
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        for description in [
            "first-main trigger only on its controller's turn",
            "remove intervening-if condition",
            "invert source-tapped intervening-if",
            "per-permanent mana goes to the other player",
            "per-permanent mana has another color",
            "per-permanent mana counts creatures instead",
            "per-permanent mana also counts creatures",
            "per-permanent mana adds one extra",
            "trigger at upkeep instead of first main phase",
            "remove first-main trigger",
        ] {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == description),
                "missing mutation {description}"
            );
        }
        for mutation in &mutations {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "survived: {}",
                mutation.description
            );
        }
    }
}
