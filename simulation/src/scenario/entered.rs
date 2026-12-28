//! Executed scenarios for "when this enters, put any number of <type> cards from your hand
//! onto the battlefield" (Ghalta, Stampede Tyrant's shape): an unconditional controller ETB
//! trigger whose single effect is an optional `PutFromHandOntoBattlefield` with no maximum.
//!
//! Every scenario runs in a registered world (real card instances with definitions in every
//! player's hand, graveyard, library, and on the battlefield). The source enters through the
//! engine's real entry paths — a permanent spell resolving from the stack, or a put onto the
//! battlefield — so the trigger is queued by scanning the entering card's abilities, never
//! assumed; a mutated card (event changed, ability removed) is observed. The trigger resolves
//! with an explicit card choice, and the whole shared game is snapshotted, so the filter,
//! count, optionality, tapped state, controller, zone, and timing are all killed by executed
//! behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::ir::{TriggerEvent, TriggerScope};

/// How the source gets onto the battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceEntry {
    /// Cast from its owner's hand: the permanent spell resolves from the stack and enters.
    /// Its mana cost is paid outside the model (the engine's free-cast path only accepts
    /// zero costs); the entry and trigger are what is observed.
    Cast,
    /// Put onto the battlefield from hand by another effect (not cast).
    Put,
    /// Already on the battlefield; the controller's upkeep and precombat main phase begin
    /// instead, so a trigger on any other event is observed.
    AlreadyOnBattlefield,
}

/// Something done to the source after its trigger is put on the stack and before it
/// resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeforeEntryResolution {
    Nothing,
    /// The source leaves the battlefield (exiled).
    SourceLeaves,
    /// The source becomes tapped.
    SourceTapped,
    /// Every land on player 1's battlefield is exiled (Claim Jumper's intervening-if is
    /// rechecked as the trigger resolves).
    OpponentLandsLeave,
}

#[derive(Clone, Debug)]
pub struct EntersTriggerScenario {
    pub ability_index: usize,
    pub players: usize,
    /// The active player; the source is owned and controlled by player 0.
    pub active: usize,
    pub entry: SourceEntry,
    pub world: Vec<WorldCard>,
    /// The answer to the first trigger's card choice; later ones (if any) use `FirstLegal`.
    pub choice: CardChoice,
    /// Answers for the first object's repeated searches (Claim Jumper's "repeat this process
    /// once"), in order; empty for every other shape (and when `choice` is `FirstLegal`).
    pub repeat_choices: Vec<CardChoice>,
    pub before_resolution: BeforeEntryResolution,
}

/// True if the ability is an ETB trigger (in any shape).
pub(super) fn is_enters_family(ability: &Ability) -> bool {
    ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| trigger.event == TriggerEvent::EntersBattlefield)
}

/// The filter's eligible card type, if the ability has the supported shape.
fn supported_shape(ability: &Ability) -> Option<CardType> {
    let trigger = ability.trigger.as_ref()?;
    if ability.kind != AbilityKind::Triggered
        || trigger.event != TriggerEvent::EntersBattlefield
        || trigger.condition.is_some()
        || trigger.scope != TriggerScope::Controller
        || ability.cost != Cost::None
        || ability.activation_condition.is_some()
        || !ability.targets.is_empty()
    {
        return None;
    }
    let [
        Effect::PutFromHandOntoBattlefield {
            filter,
            optional: true,
            maximum: None,
            ..
        },
    ] = ability.effects.as_slice()
    else {
        return None;
    };
    if !filter.subtypes_any.is_empty() || filter.basic.is_some() {
        return None;
    }
    let eligible = *filter.card_types.first()?;
    matches!(
        eligible,
        CardType::Artifact | CardType::Creature | CardType::Enchantment
    )
    .then_some(eligible)
}

type Case = (String, EntersTriggerScenario, Vec<&'static str>);

fn push(cases: &mut Vec<Case>, id: &str, case: EntersTriggerScenario, nodes: &[&'static str]) {
    cases.push((id.to_owned(), case, nodes.to_vec()));
}

/// Indexes of the standard world built by `world`.
mod slot {
    pub const FIRST: usize = 0;
    pub const SECOND: usize = 1;
    pub const THIRD: usize = 2;
    pub const NONELIGIBLE: usize = 3;
    pub const LAND: usize = 4;
    pub const MULTI_TYPE: usize = 5;
    pub const OPPONENT_HAND: usize = 6;
    pub const GRAVEYARD: usize = 7;
    pub const LIBRARY: usize = 8;
    pub const OPPONENT_BATTLEFIELD: usize = 9;
    pub const OWN_BATTLEFIELD: usize = 10;
}

/// Three eligible cards in the controller's hand, a noneligible permanent card, a land, an
/// eligible multi-type card, an eligible card in the opponent's hand, eligible cards in the
/// controller's graveyard and library, and eligible permanents on the battlefield.
fn world(eligible: CardType) -> Vec<WorldCard> {
    use WorldZone::{Battlefield, Graveyard, Hand, Library};
    let other = [
        CardType::Artifact,
        CardType::Enchantment,
        CardType::Creature,
    ]
    .into_iter()
    .find(|kind| *kind != eligible)
    .expect("three permanent types");
    let multi = if eligible == CardType::Artifact {
        vec![CardType::Artifact, CardType::Creature]
    } else {
        vec![CardType::Artifact, eligible]
    };
    let mut cards = vec![
        world_card("Hand First", vec![eligible], 0, Hand),
        world_card("Hand Second", vec![eligible], 0, Hand),
        world_card("Hand Third", vec![eligible], 0, Hand),
        world_card("Hand Noneligible", vec![other], 0, Hand),
        world_card("Hand Land", vec![CardType::Land], 0, Hand),
        world_card("Hand Multi Type", multi, 0, Hand),
        world_card("Opponent Hand", vec![eligible], 1, Hand),
        world_card("Own Graveyard", vec![eligible], 0, Graveyard),
        world_card("Own Library", vec![eligible], 0, Library),
        world_card("Opponent Battlefield", vec![eligible], 1, Battlefield),
        world_card("Own Battlefield", vec![eligible], 0, Battlefield),
    ];
    cards[slot::SECOND].mana_value = 5;
    cards[slot::THIRD].mana_value = 1;
    cards
}

fn base(ability_index: usize, eligible: CardType, choice: CardChoice) -> EntersTriggerScenario {
    EntersTriggerScenario {
        ability_index,
        players: 2,
        active: 0,
        entry: SourceEntry::Cast,
        world: world(eligible),
        choice,
        repeat_choices: Vec::new(),
        before_resolution: BeforeEntryResolution::Nothing,
    }
}

fn cases(ability_index: usize, eligible: CardType) -> Vec<Case> {
    use CardChoice::{Decline, FirstLegal, Select};
    use slot::*;
    let mut cases = Vec::new();
    let with = |choice: CardChoice, update: &dyn Fn(&mut EntersTriggerScenario)| {
        let mut case = base(ability_index, eligible, choice);
        update(&mut case);
        case
    };
    let put = ["trigger.enters", "effect.put-from-hand"];
    push(
        &mut cases,
        "cast-put-all-eligible",
        with(FirstLegal, &|_| {}),
        &[
            put[0],
            put[1],
            "effect.any-number",
            "filter.card-type",
            "filter.zone",
            "filter.owner",
        ],
    );
    push(
        &mut cases,
        "cast-put-zero",
        with(Decline, &|_| {}),
        &[put[0], "effect.optional"],
    );
    push(
        &mut cases,
        "cast-empty-hand",
        with(FirstLegal, &|case| {
            case.world.retain(|card| card.zone != WorldZone::Hand);
        }),
        &[put[0], "effect.optional"],
    );
    push(
        &mut cases,
        "cast-put-one",
        with(Select(vec![SECOND]), &|_| {}),
        &[put[0], put[1], "effect.any-number", "effect.untapped"],
    );
    push(
        &mut cases,
        "cast-put-several",
        with(Select(vec![FIRST, SECOND, THIRD]), &|_| {}),
        &[put[0], put[1], "effect.any-number", "effect.untapped"],
    );
    push(
        &mut cases,
        "cast-put-multi-type",
        with(Select(vec![MULTI_TYPE, FIRST]), &|_| {}),
        &[put[1], "filter.card-type"],
    );
    // Illegal choices are rejected atomically: nothing moves.
    for (id, selected, nodes) in [
        (
            "cast-noneligible-rejected",
            vec![FIRST, NONELIGIBLE],
            &["filter.card-type"][..],
        ),
        ("cast-land-rejected", vec![LAND], &["filter.card-type"][..]),
        (
            "cast-opponent-hand-rejected",
            vec![OPPONENT_HAND],
            &["filter.owner"][..],
        ),
        (
            "cast-graveyard-rejected",
            vec![GRAVEYARD],
            &["filter.zone"][..],
        ),
        ("cast-library-rejected", vec![LIBRARY], &["filter.zone"][..]),
        (
            "cast-battlefield-rejected",
            vec![OWN_BATTLEFIELD],
            &["filter.zone"][..],
        ),
        (
            "cast-opponent-battlefield-rejected",
            vec![OPPONENT_BATTLEFIELD],
            &["filter.zone", "filter.owner"][..],
        ),
        (
            "cast-duplicate-rejected",
            vec![FIRST, FIRST],
            &["effect.choice"][..],
        ),
    ] {
        push(&mut cases, id, with(Select(selected), &|_| {}), nodes);
    }
    push(
        &mut cases,
        "put-onto-battlefield-triggers",
        with(Select(vec![FIRST, THIRD]), &|case| {
            case.entry = SourceEntry::Put
        }),
        &[put[0], put[1], "trigger.enters-any-way"],
    );
    push(
        &mut cases,
        "put-on-opponent-turn",
        with(FirstLegal, &|case| {
            case.entry = SourceEntry::Put;
            case.active = 1;
        }),
        &[put[0], "trigger.controller", "filter.owner"],
    );
    push(
        &mut cases,
        "three-players-put-all",
        with(FirstLegal, &|case| {
            case.players = 3;
            case.world.push(world_card(
                "Third Player Hand",
                vec![eligible],
                2,
                WorldZone::Hand,
            ));
        }),
        &[put[1], "filter.owner"],
    );
    // The effect does not need its source: it still resolves after Ghalta leaves or taps.
    push(
        &mut cases,
        "source-leaves-before-resolution",
        with(Select(vec![FIRST, SECOND]), &|case| {
            case.before_resolution = BeforeEntryResolution::SourceLeaves
        }),
        &["trigger.source-independent", put[1]],
    );
    push(
        &mut cases,
        "source-tapped-before-resolution",
        with(FirstLegal, &|case| {
            case.before_resolution = BeforeEntryResolution::SourceTapped
        }),
        &["trigger.source-independent", put[1]],
    );
    // Only entering triggers it: a source already on the battlefield does nothing at the
    // beginning of upkeep or of the precombat main phase.
    push(
        &mut cases,
        "already-on-battlefield-no-trigger",
        with(FirstLegal, &|case| {
            case.entry = SourceEntry::AlreadyOnBattlefield
        }),
        &["trigger.enters-only"],
    );
    push(
        &mut cases,
        "already-on-battlefield-opponent-turn-no-trigger",
        with(FirstLegal, &|case| {
            case.entry = SourceEntry::AlreadyOnBattlefield;
            case.active = 1;
        }),
        &["trigger.enters-only"],
    );
    cases
}

/// Indexes of Claim Jumper's world built by `claim_jumper_world`.
mod jumper {
    pub const PLAINS_A: usize = 0;
    pub const PLAINS_B: usize = 1;
    pub const NONBASIC_PLAINS: usize = 2;
    pub const FOREST: usize = 3;
    pub const HAND_PLAINS: usize = 4;
    pub const OPPONENT_LIBRARY_PLAINS: usize = 5;
    /// A nonland card with the Plains subtype (the filter is "Plains card", not "Plains land").
    pub const PLAINS_ARTIFACT: usize = 6;
    /// The first of the controller's three battlefield lands; player 1's lands follow them.
    pub const OWN_LANDS: usize = 7;
}

/// A land world card with `subtypes`, basic or not.
fn land(
    name: &str,
    subtypes: Vec<Subtype>,
    basic: bool,
    owner: usize,
    zone: WorldZone,
) -> WorldCard {
    let mut card = world_card(name, vec![CardType::Land], owner, zone);
    card.subtypes = subtypes;
    card.basic = basic;
    card.mana_value = 0;
    card
}

/// Claim Jumper's world: two basic Plains, a nonbasic Plains Forest, a basic Forest, and a
/// nonland artifact with the Plains subtype in the controller's library; a Plains in the
/// controller's hand and in player 1's library;
/// three lands on the controller's battlefield; then `opponent_lands` lands and two
/// nonland artifacts on player 1's battlefield.
fn claim_jumper_world(opponent_lands: usize) -> Vec<WorldCard> {
    use WorldZone::{Battlefield, Hand, Library};
    let plains = || vec![Subtype::Named("Plains".into())];
    let mut cards = vec![
        land("Library Plains A", plains(), true, 0, Library),
        land("Library Plains B", plains(), true, 0, Library),
        land(
            "Library Plains Forest",
            vec![Subtype::Named("Plains".into()), Subtype::Forest],
            false,
            0,
            Library,
        ),
        land("Library Forest", vec![Subtype::Forest], true, 0, Library),
        land("Hand Plains", plains(), true, 0, Hand),
        land("Opponent Library Plains", plains(), true, 1, Library),
        {
            let mut card = world_card(
                "Library Plains Artifact",
                vec![CardType::Artifact],
                0,
                Library,
            );
            card.subtypes = plains();
            card
        },
    ];
    for index in 0..3 {
        cards.push(land(
            &format!("Own Land {index}"),
            vec![],
            false,
            0,
            Battlefield,
        ));
    }
    for index in 0..opponent_lands {
        cards.push(land(
            &format!("Opponent Land {index}"),
            vec![],
            false,
            1,
            Battlefield,
        ));
    }
    for index in 0..2 {
        cards.push(world_card(
            &format!("Opponent Artifact {index}"),
            vec![CardType::Artifact],
            1,
            Battlefield,
        ));
    }
    cards
}

/// Claim Jumper's cases (`ir::is_claim_jumper_trigger`): "When this enters, if an opponent
/// controls more lands than you, you may search your library for a Plains card and put it onto
/// the battlefield tapped. Then if an opponent controls more lands than you, repeat this
/// process once." The controller has three lands; the opponent's land count, the answers, the
/// entry, and the turn vary. Lands are counted as the trigger is put on the stack, as it
/// resolves, and again before the repeat; only lands count, only Plains cards in the
/// controller's library are eligible, and each fetched Plains enters tapped.
fn claim_jumper_cases(ability_index: usize) -> Vec<Case> {
    use CardChoice::{Decline, FirstLegal, Select};
    use jumper::*;
    let with = |opponent_lands: usize,
                choice: CardChoice,
                repeat_choices: Vec<CardChoice>,
                update: &dyn Fn(&mut EntersTriggerScenario)| {
        let mut case = EntersTriggerScenario {
            ability_index,
            players: 2,
            active: 0,
            entry: SourceEntry::Cast,
            world: claim_jumper_world(opponent_lands),
            choice,
            repeat_choices,
            before_resolution: BeforeEntryResolution::Nothing,
        };
        update(&mut case);
        case
    };
    let search = ["trigger.enters", "effect.search-library", "effect.tapped"];
    let mut cases = Vec::new();
    push(
        &mut cases,
        "jumper-far-behind-fetches-two",
        with(5, FirstLegal, vec![], &|_| {}),
        &[
            search[0],
            search[1],
            search[2],
            "effect.repeat",
            "condition.opponent-more-lands",
        ],
    );
    push(
        &mut cases,
        "jumper-far-behind-selects-both",
        with(
            5,
            Select(vec![PLAINS_B]),
            vec![Select(vec![NONBASIC_PLAINS])],
            &|_| {},
        ),
        &[search[1], search[2], "effect.repeat", "filter.subtype"],
    );
    push(
        &mut cases,
        "jumper-one-behind-fetches-one",
        with(4, Select(vec![PLAINS_A]), vec![], &|_| {}),
        &[search[1], "effect.repeat", "condition.opponent-more-lands"],
    );
    push(
        &mut cases,
        "jumper-one-behind-first-legal-fetches-one",
        with(4, FirstLegal, vec![], &|_| {}),
        &["effect.repeat", "condition.opponent-more-lands"],
    );
    push(
        &mut cases,
        "jumper-equal-lands-no-trigger",
        with(3, FirstLegal, vec![], &|_| {}),
        &["condition.opponent-more-lands", "trigger.intervening-if"],
    );
    push(
        &mut cases,
        "jumper-fewer-lands-no-trigger",
        with(1, FirstLegal, vec![], &|_| {}),
        &["condition.opponent-more-lands", "trigger.intervening-if"],
    );
    push(
        &mut cases,
        "jumper-decline-first",
        with(5, Decline, vec![], &|_| {}),
        &["effect.optional", "effect.repeat"],
    );
    push(
        &mut cases,
        "jumper-decline-second",
        with(5, Select(vec![PLAINS_A]), vec![Decline], &|_| {}),
        &["effect.optional", "effect.repeat"],
    );
    push(
        &mut cases,
        "jumper-unused-repeat-answer-rejected",
        with(
            4,
            Select(vec![PLAINS_A]),
            vec![Select(vec![PLAINS_B])],
            &|_| {},
        ),
        &["effect.repeat", "effect.choice"],
    );
    for (id, selected) in [
        ("jumper-forest-rejected", FOREST),
        ("jumper-hand-plains-rejected", HAND_PLAINS),
        ("jumper-opponent-library-rejected", OPPONENT_LIBRARY_PLAINS),
        ("jumper-battlefield-land-rejected", OWN_LANDS),
    ] {
        push(
            &mut cases,
            id,
            with(5, Select(vec![selected]), vec![], &|_| {}),
            &["filter.subtype", "filter.zone", "filter.owner"],
        );
    }
    push(
        &mut cases,
        "jumper-repeat-forest-rejected",
        with(
            5,
            Select(vec![PLAINS_A]),
            vec![Select(vec![FOREST])],
            &|_| {},
        ),
        &["effect.repeat", "filter.subtype"],
    );
    push(
        &mut cases,
        "jumper-fetches-nonland-plains-card",
        with(
            5,
            Select(vec![PLAINS_ARTIFACT]),
            vec![Select(vec![PLAINS_A])],
            &|_| {},
        ),
        &["filter.subtype", "filter.card-type", search[2]],
    );
    // Searching and finding nothing is legal even with Plains in the library (a hidden
    // zone), and it is not a decline: the repeat still happens.
    push(
        &mut cases,
        "jumper-finds-nothing-then-repeats",
        with(5, Select(vec![]), vec![Select(vec![PLAINS_A])], &|_| {}),
        &["effect.fail-to-find", "effect.repeat"],
    );
    push(
        &mut cases,
        "jumper-two-cards-rejected",
        with(5, Select(vec![PLAINS_A, PLAINS_B]), vec![], &|_| {}),
        &["effect.maximum"],
    );
    push(
        &mut cases,
        "jumper-no-plains-fails-to-find",
        with(5, FirstLegal, vec![], &|case| {
            case.world.retain(|card| {
                !(card.zone == WorldZone::Library
                    && card.owner == 0
                    && card.subtypes.contains(&Subtype::Named("Plains".into())))
            });
        }),
        &["effect.fail-to-find", "effect.repeat"],
    );
    push(
        &mut cases,
        "jumper-opponent-lands-leave-before-resolution",
        with(5, FirstLegal, vec![], &|case| {
            case.before_resolution = BeforeEntryResolution::OpponentLandsLeave
        }),
        &["trigger.intervening-if"],
    );
    push(
        &mut cases,
        "jumper-source-leaves-before-resolution",
        with(5, FirstLegal, vec![], &|case| {
            case.before_resolution = BeforeEntryResolution::SourceLeaves
        }),
        &["trigger.source-independent", search[1]],
    );
    push(
        &mut cases,
        "jumper-put-onto-battlefield-triggers",
        with(5, FirstLegal, vec![], &|case| case.entry = SourceEntry::Put),
        &[search[0], "trigger.enters-any-way"],
    );
    push(
        &mut cases,
        "jumper-put-on-opponent-turn",
        with(4, FirstLegal, vec![], &|case| {
            case.entry = SourceEntry::Put;
            case.active = 1;
        }),
        &[search[0], "trigger.controller"],
    );
    push(
        &mut cases,
        "jumper-three-players-any-opponent",
        with(1, FirstLegal, vec![], &|case| {
            case.players = 3;
            for index in 0..5 {
                case.world.push(land(
                    &format!("Third Player Land {index}"),
                    vec![],
                    false,
                    2,
                    WorldZone::Battlefield,
                ));
            }
        }),
        &["condition.opponent-more-lands", "effect.repeat"],
    );
    push(
        &mut cases,
        "jumper-already-on-battlefield-no-trigger",
        with(5, FirstLegal, vec![], &|case| {
            case.entry = SourceEntry::AlreadyOnBattlefield
        }),
        &["trigger.enters-only"],
    );
    cases
}

/// Scenarios for every ETB-trigger ability, or `None` if any has an unsupported shape (fail
/// closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        // Garruk's Uprising's ferocious ETB draw belongs to the `uprising` family; plain and
        // modal ETB draws to the `etb_draw` family; Farmer Cotton's X-token trigger to `xcost`.
        if !is_enters_family(ability)
            || super::uprising::is_uprising_family(ability)
            || super::etb_draw::is_etb_draw_family(ability)
            || super::ring_carnosaur::owns_ability(ability)
            || super::etali_saga::owns_ability(ability)
            || super::xcost::owns_ability(ability)
            || crate::ir::is_jacked_rabbit_card(card)
            || crate::ir::is_warren_warleader_card(card)
        {
            continue;
        }
        let cases = if crate::ir::is_claim_jumper_trigger(ability) {
            claim_jumper_cases(ability_index)
        } else {
            cases(ability_index, supported_shape(ability)?)
        };
        for (id, case, nodes) in cases {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-enters-{id}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::EntersTrigger { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

/// Upper bound on stack objects resolved per scenario, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 16;

/// Build the world, bring the source in, and resolve everything. `Err` is a setup failure;
/// `Ok` carries the first engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &EntersTriggerScenario,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let on_battlefield = case.entry == SourceEntry::AlreadyOnBattlefield;
    let source = state.register_card(
        card.clone(),
        0,
        if on_battlefield {
            game::Zone::Battlefield
        } else {
            game::Zone::Hand(player(0))
        },
    )?;
    if on_battlefield {
        state
            .game
            .object_mut(source)
            .map_err(EngineError::Game)?
            .summoning_sick = false;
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
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    match case.entry {
        SourceEntry::Cast => {
            state
                .game
                .move_card(source, game::Zone::Stack)
                .map_err(EngineError::Game)?;
            state
                .game
                .object_mut(source)
                .map_err(EngineError::Game)?
                .controller = player(0);
            state.stack.push(crate::engine::StackObject {
                controller: 0,
                source_id: 1,
                effects: vec![],
                spell_card: Some(source),
                targets: Vec::new(),
                target_specs: Vec::new(),
                intervening_if: None,
                source_colors: Vec::new(),
                x_value: None,
                reference: None,
                target_player: None,
                cant_be_countered: false,
            });
            state.events.push(Event::SpellPutOnStack(source, 0));
            state.sync_zone_counts()?;
            if let Err(error) = state.resolve_top(None) {
                return Ok(Some(error));
            }
        }
        SourceEntry::Put => {
            if let Err(error) =
                state.enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false)
            {
                return Ok(Some(error));
            }
        }
        SourceEntry::AlreadyOnBattlefield => {
            for (phase, step, event) in [
                (
                    game::Phase::Beginning,
                    game::Step::Upkeep,
                    TriggerEvent::Upkeep,
                ),
                (
                    game::Phase::PrecombatMain,
                    game::Step::Main,
                    TriggerEvent::BeginningOfFirstMain,
                ),
            ] {
                state.game.turn.phase = phase;
                state.game.turn.step = step;
                if let Err(error) = state.begin_step(event) {
                    return Ok(Some(error));
                }
                if let Some(error) = resolve_all(state, case, source, &world)? {
                    return Ok(Some(error));
                }
            }
            return Ok(None);
        }
    }
    resolve_all(state, case, source, &world)
}

/// Apply `case.before_resolution`, then resolve the stack: the first object with
/// `case.choice`, later ones (e.g. triggers of cards put onto the battlefield) with
/// `FirstLegal`. The choice is used once per scenario.
fn resolve_all(
    state: &mut GameState,
    case: &EntersTriggerScenario,
    source: game::CardInstanceId,
    world: &[game::CardInstanceId],
) -> Result<Option<EngineError>, EngineError> {
    if state.stack.is_empty() {
        return Ok(None);
    }
    match case.before_resolution {
        BeforeEntryResolution::Nothing => {}
        BeforeEntryResolution::SourceLeaves => {
            if state.game.zone_of(source).map_err(EngineError::Game)? == game::Zone::Battlefield {
                state
                    .game
                    .move_card(source, game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
            }
        }
        BeforeEntryResolution::SourceTapped => {
            state
                .game
                .set_tapped(source, true)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
        }
        BeforeEntryResolution::OpponentLandsLeave => {
            for (entry, id) in case.world.iter().zip(world) {
                if entry.owner == 1
                    && entry.zone == WorldZone::Battlefield
                    && entry.card_types.contains(&CardType::Land)
                {
                    state
                        .game
                        .move_card(*id, game::Zone::Exile)
                        .map_err(EngineError::Game)?;
                }
            }
            state.sync_zone_counts()?;
        }
    }
    let answer = |choice: &CardChoice| match choice {
        CardChoice::FirstLegal => LibrarySearchChoice::FirstLegal,
        CardChoice::Decline => LibrarySearchChoice::Decline,
        CardChoice::Select(indexes) => {
            LibrarySearchChoice::Select(indexes.iter().map(|index| world[*index]).collect())
        }
    };
    let mut choice = Some(answer(&case.choice));
    let mut repeats = Some(case.repeat_choices.iter().map(answer).collect::<Vec<_>>());
    for _ in 0..MAX_RESOLUTIONS {
        if state.stack.is_empty() {
            return Ok(None);
        }
        let next = choice.take().unwrap_or(LibrarySearchChoice::FirstLegal);
        let repeats = repeats.take().unwrap_or_default();
        let result = if repeats.is_empty() {
            state.resolve_top_with_search_choice(None, next)
        } else {
            let mut choices = vec![next];
            choices.extend(repeats);
            state.resolve_top_with_search_choices(choices)
        };
        if let Err(error) = result {
            return Ok(Some(error));
        }
    }
    Err(EngineError::Game(game::GameError::InvariantViolation(
        "ETB scenario exceeded its resolution bound".into(),
    )))
}

pub(super) fn execute(card: &CardDefinition, case: &EntersTriggerScenario) -> ScenarioSnapshot {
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
mod tests {
    use super::*;
    use crate::{
        ir::{SearchLibraryFilter, Trigger},
        mutation::mana_permanent_mutations,
        verifier::verify_scenarios,
    };

    /// Ghalta, Stampede Tyrant exactly as the extractor produces it from the pinned source.
    pub(crate) fn ghalta() -> CardDefinition {
        crate::generated::ghalta_stampede_tyrant::definition().clone()
    }

    fn scenario<'a>(scenarios: &'a [Scenario], suffix: &str) -> &'a Scenario {
        let id = format!("ability-1-enters-{suffix}");
        scenarios
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    fn case_of(scenario: &Scenario) -> &EntersTriggerScenario {
        let ScenarioAction::EntersTrigger { case } = &scenario.action else {
            panic!("{} is not an ETB scenario", scenario.id);
        };
        case
    }

    /// Run a scenario's case and return the game for direct assertions.
    fn play(
        card: &CardDefinition,
        case: &EntersTriggerScenario,
    ) -> (GameState, Option<EngineError>) {
        let mut state = GameState::new(case.players);
        let error = run(&mut state, card, case).expect("setup succeeds");
        (state, error)
    }

    fn on_battlefield(state: &GameState) -> Vec<String> {
        state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .map(|card| state.definitions[card].name.clone())
            .collect()
    }

    fn jumper_outcome(suffix: &str) -> (Vec<String>, Vec<bool>, Option<EngineError>) {
        let card = crate::generated::claim_jumper::definition().clone();
        assert!(crate::ir::is_claim_jumper_card(&card));
        let scenarios = generate_scenarios(&card);
        let (state, error) = play(&card, case_of(scenario(&scenarios, suffix)));
        let fetched: Vec<_> = state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .filter(|card| state.definitions[*card].name.starts_with("Library"))
            .copied()
            .collect();
        let tapped = fetched
            .iter()
            .map(|card| state.game.object(*card).expect("object").tapped)
            .collect();
        let mut names: Vec<_> = fetched
            .iter()
            .map(|card| state.definitions[card].name.clone())
            .collect();
        names.sort();
        (names, tapped, error)
    }

    #[test]
    fn claim_jumper_searches_while_an_opponent_has_more_lands() {
        let (names, tapped, error) = jumper_outcome("jumper-far-behind-fetches-two");
        assert_eq!(error, None);
        assert_eq!(names.len(), 2);
        assert!(tapped.iter().all(|tapped| *tapped));
        let (names, _, error) = jumper_outcome("jumper-far-behind-selects-both");
        assert_eq!(error, None);
        assert_eq!(names, ["Library Plains B", "Library Plains Forest"]);
        let (names, tapped, error) = jumper_outcome("jumper-one-behind-fetches-one");
        assert_eq!(
            (names, tapped, error),
            (vec!["Library Plains A".into()], vec![true], None)
        );
        let (names, _, error) = jumper_outcome("jumper-one-behind-first-legal-fetches-one");
        assert_eq!((names.len(), error), (1, None));
        let (names, _, error) = jumper_outcome("jumper-fetches-nonland-plains-card");
        assert_eq!(error, None);
        assert_eq!(names, ["Library Plains A", "Library Plains Artifact"]);
        let (names, _, error) = jumper_outcome("jumper-finds-nothing-then-repeats");
        assert_eq!((names, error), (vec!["Library Plains A".into()], None));
        let (names, _, error) = jumper_outcome("jumper-three-players-any-opponent");
        assert_eq!((names.len(), error), (2, None));
        let (names, _, error) = jumper_outcome("jumper-put-on-opponent-turn");
        assert_eq!((names.len(), error), (1, None));
    }

    #[test]
    fn claim_jumper_does_nothing_otherwise() {
        for suffix in [
            "jumper-equal-lands-no-trigger",
            "jumper-fewer-lands-no-trigger",
            "jumper-decline-first",
            "jumper-opponent-lands-leave-before-resolution",
            "jumper-already-on-battlefield-no-trigger",
        ] {
            let (names, _, error) = jumper_outcome(suffix);
            assert_eq!((names, error), (vec![], None), "{suffix}");
        }
        let (names, _, error) = jumper_outcome("jumper-decline-second");
        assert_eq!((names, error), (vec!["Library Plains A".into()], None));
        for suffix in [
            "jumper-forest-rejected",
            "jumper-hand-plains-rejected",
            "jumper-opponent-library-rejected",
            "jumper-battlefield-land-rejected",
            "jumper-repeat-forest-rejected",
            "jumper-two-cards-rejected",
            "jumper-unused-repeat-answer-rejected",
        ] {
            let (names, _, error) = jumper_outcome(suffix);
            assert!(error.is_some(), "{suffix} must be rejected");
            assert!(names.is_empty(), "{suffix} must be atomic");
        }
    }

    #[test]
    fn ghalta_extracts_trample_and_the_any_number_etb_trigger() {
        let card = ghalta();
        assert_eq!(card.abilities.len(), 2);
        assert_eq!(
            card.abilities[0].effects,
            [Effect::StaticSourceKeyword {
                keyword: Keyword::Trample
            }]
        );
        assert_eq!(
            supported_shape(&card.abilities[1]),
            Some(CardType::Creature)
        );
    }

    #[test]
    fn ghalta_puts_any_number_of_own_hand_creatures_untapped() {
        let card = ghalta();
        let scenarios = generate_scenarios(&card);
        // Put all eligible: the three creatures and the artifact creature, nothing else.
        let (state, error) = play(
            &card,
            case_of(scenario(&scenarios, "cast-put-all-eligible")),
        );
        assert_eq!(error, None);
        assert!(state.stack.is_empty());
        let names = on_battlefield(&state);
        for name in [
            "Ghalta, Stampede Tyrant",
            "Hand First",
            "Hand Second",
            "Hand Third",
            "Hand Multi Type",
            "Own Battlefield",
            "Opponent Battlefield",
        ] {
            assert!(names.contains(&name.to_owned()), "{name}: {names:?}");
        }
        assert_eq!(names.len(), 7, "{names:?}");
        for card in state.game.cards_in(game::Zone::Battlefield) {
            let object = state.game.object(*card).unwrap();
            assert!(!object.tapped);
            assert_eq!(object.controller, state.game.card(*card).unwrap().owner);
        }
        let hand = |player: u32| {
            state
                .game
                .cards_in(game::Zone::Hand(game::PlayerId::new(player)))
                .len()
        };
        assert_eq!((hand(0), hand(1)), (2, 1));

        // Zero, one, several.
        for (suffix, expected) in [
            ("cast-put-zero", 1),
            ("cast-empty-hand", 1),
            ("cast-put-one", 2),
            ("cast-put-several", 4),
        ] {
            let (state, error) = play(&card, case_of(scenario(&scenarios, suffix)));
            assert_eq!(error, None, "{suffix}");
            let mine = state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .filter(|card| {
                    state.game.object(**card).unwrap().controller == game::PlayerId::new(0)
                        && state.definitions[*card].name != "Own Battlefield"
                })
                .count();
            assert_eq!(mine, expected, "{suffix}");
        }
    }

    #[test]
    fn ghalta_rejects_ineligible_choices_atomically() {
        let card = ghalta();
        let scenarios = generate_scenarios(&card);
        for suffix in [
            "cast-noneligible-rejected",
            "cast-land-rejected",
            "cast-opponent-hand-rejected",
            "cast-graveyard-rejected",
            "cast-library-rejected",
            "cast-battlefield-rejected",
            "cast-opponent-battlefield-rejected",
            "cast-duplicate-rejected",
        ] {
            let (state, error) = play(&card, case_of(scenario(&scenarios, suffix)));
            assert!(
                matches!(
                    error,
                    Some(EngineError::Game(game::GameError::InvalidEffectChoice(_)))
                ),
                "{suffix}: {error:?}"
            );
            // The trigger is still waiting and nothing moved from any hand.
            assert_eq!(state.stack.len(), 1, "{suffix}");
            assert_eq!(
                state
                    .game
                    .cards_in(game::Zone::Hand(game::PlayerId::new(0)))
                    .len(),
                6,
                "{suffix}"
            );
        }
    }

    #[test]
    fn ghalta_trigger_needs_entry_but_not_its_source_on_resolution() {
        let card = ghalta();
        let scenarios = generate_scenarios(&card);
        let (state, error) = play(
            &card,
            case_of(scenario(&scenarios, "source-leaves-before-resolution")),
        );
        assert_eq!(error, None);
        let names = on_battlefield(&state);
        assert!(!names.contains(&"Ghalta, Stampede Tyrant".to_owned()));
        assert!(
            names.contains(&"Hand First".to_owned()) && names.contains(&"Hand Second".to_owned())
        );
        let (state, _) = play(
            &card,
            case_of(scenario(&scenarios, "source-tapped-before-resolution")),
        );
        assert_eq!(on_battlefield(&state).len(), 7);
        // Put onto the battlefield (not cast), on either player's turn, still triggers.
        for suffix in ["put-onto-battlefield-triggers", "put-on-opponent-turn"] {
            let (state, error) = play(&card, case_of(scenario(&scenarios, suffix)));
            assert_eq!(error, None);
            assert!(on_battlefield(&state).len() > 3, "{suffix}");
            assert!(
                state
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::AbilityPutOnStack(1)))
            );
        }
        // Already on the battlefield: upkeep and first main do nothing.
        for suffix in [
            "already-on-battlefield-no-trigger",
            "already-on-battlefield-opponent-turn-no-trigger",
        ] {
            let (state, error) = play(&card, case_of(scenario(&scenarios, suffix)));
            assert_eq!(error, None);
            assert!(state.events.is_empty(), "{suffix}: {:?}", state.events);
            assert_eq!(on_battlefield(&state).len(), 3);
        }
    }

    #[test]
    fn ghalta_scenarios_verify_and_kill_every_mutation() {
        let card = ghalta();
        let scenarios = generate_scenarios(&card);
        let etb = scenarios
            .iter()
            .filter(|scenario| matches!(scenario.action, ScenarioAction::EntersTrigger { .. }))
            .count();
        assert!(etb >= 20, "{etb}");
        // The trample keyword keeps its executed keyword scenarios.
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.id.starts_with("ability-0-keyword-"))
        );
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        for description in [
            "put-from-hand trigger puts a bounded number",
            "invert put-from-hand trigger optionality",
            "invert put-from-hand trigger tapped",
            "remove put-from-hand trigger card-type filter",
            "change put-from-hand trigger card type",
            "widen put-from-hand trigger card types",
            "restrict put-from-hand trigger to basic cards",
            "replace put-from-hand trigger with search-to-hand",
            "ETB trigger fires at upkeep instead",
            "ETB trigger fires at first main phase instead",
            "ETB trigger fires on death instead",
            "remove ETB trigger",
            "add source-tapped intervening-if",
            "add source-untapped intervening-if",
            "change triggered event",
            "remove intrinsic source keyword",
            "change intrinsic source keyword",
            "make intrinsic keyword activated",
        ] {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == description),
                "missing mutation {description}"
            );
        }
        let survivors = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios[..]
                };
                verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect::<Vec<_>>();
        assert!(survivors.is_empty(), "{survivors:?}");
    }

    #[test]
    fn unsupported_etb_shapes_fail_closed_to_the_definition_only() {
        let base = ghalta();
        let mutate = |change: &dyn Fn(&mut Ability)| {
            let mut card = base.clone();
            change(&mut card.abilities[1]);
            card
        };
        let effect = |change: &dyn Fn(&mut SearchLibraryFilter, &mut bool, &mut Option<usize>)| {
            mutate(&|ability| {
                let Effect::PutFromHandOntoBattlefield {
                    filter,
                    optional,
                    maximum,
                    ..
                } = &mut ability.effects[0]
                else {
                    unreachable!()
                };
                change(filter, optional, maximum);
            })
        };
        let cards = [
            effect(&|_, _, maximum| *maximum = Some(1)),
            effect(&|_, optional, _| *optional = false),
            effect(&|filter, _, _| filter.card_types.clear()),
            effect(&|filter, _, _| filter.card_types = vec![CardType::Land]),
            effect(&|filter, _, _| filter.basic = Some(false)),
            effect(&|filter, _, _| filter.subtypes_any = vec![crate::ir::Subtype::Forest]),
            mutate(&|ability| {
                ability.trigger = Some(Trigger {
                    event: TriggerEvent::EntersBattlefield,
                    condition: Some(crate::ir::Condition::SourceTapped(false)),
                    scope: TriggerScope::Controller,
                })
            }),
            mutate(&|ability| ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer),
            mutate(&|ability| ability.effects = vec![Effect::DrawCards { amount: 0 }]),
            mutate(&|ability| ability.effects.push(Effect::DrawCards { amount: 1 })),
            mutate(&|ability| ability.cost = Cost::TapSource),
        ];
        for card in cards {
            let scenarios = generate_scenarios(&card);
            assert_eq!(scenarios.len(), 1, "{:?}", card.abilities[1]);
            assert!(scenarios[0].expected.definition_json.is_some());
        }
    }
}
