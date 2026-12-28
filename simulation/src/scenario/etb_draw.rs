//! Executed scenarios for the ETB-draw slice's four ability shapes:
//!
//! - an unconditional ETB draw: "when this enters, draw N cards" (Coveted Jewel;
//!   `EntersBattlefield` trigger with no condition and a single `DrawCards`);
//! - Coveted Jewel's "whenever one or more creatures an opponent controls attack you and
//!   aren't blocked, that player draws N cards and gains control of this. Untap it."
//!   (`ir::is_attack_steal_trigger`);
//! - The Mightstone and Weakstone's modal ETB: "choose one — draw N; or target creature gets
//!   +X/+Y until end of turn" (`ir::is_modal_draw_or_boost_trigger`);
//! - Powerstone mana: "{T}: Add {C}{C}. This mana can't be spent to cast nonartifact spells."
//!   (`ir::is_restricted_mana_ability`), spent here on an activated ability (abilities may
//!   spend it; the spell restriction is exercised by the goldfish tests, since this engine
//!   casts only free permanents).
//!
//! Every scenario runs in a registered world (real card instances with definitions) through
//! the engine's real paths: a permanent spell resolving or a put onto the battlefield queues
//! ETB triggers (modal ones with an explicit `ModeChoice`), `GameState::blockers_declared`
//! queues the attack trigger, and the source's own mana ability is activated. The whole shared
//! game (zones, objects with controllers, tapped state, and boosts, every player's pool) is
//! snapshotted with the probed creature's characteristics, so draw amounts, the drawing player,
//! the control change, the untap, the modes, the boost, its duration, the targets, and the
//! mana restriction are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::engine::{AttackTarget, DeclaredAttack, ModeChoice};
use crate::ir::{Trigger, TriggerEvent, TriggerScope};

/// A world card's extra role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtbRole {
    Plain,
    /// A noncreature artifact with "{2}: Draw a card." (an activated ability with a generic
    /// mana cost, which restricted mana may pay).
    Spender,
    /// A planeswalker (attackable; placed with fixture loyalty).
    Planeswalker,
}

/// A permanent or card in the scenario: source copy `i` or world card `i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtbRef {
    Source(usize),
    World(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtbDefender {
    Player(usize),
    /// World planeswalker `i`.
    Planeswalker(usize),
}

/// One attacking world creature after blockers are declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EtbAttack {
    pub attacker: usize,
    pub defender: EtbDefender,
    pub blocked: bool,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EtbDrawStep {
    /// Cast source copy `i` from player 0's hand; the permanent spell resolves and enters.
    CastSource(usize),
    /// Put source copy `i` onto the battlefield from player 0's hand (not cast).
    PutSource(usize),
    /// Queue the mode (zero-based) and targets for the next modal trigger.
    ChooseMode(usize, Vec<EtbRef>),
    /// Blockers are declared for these attacks (the active player's creatures).
    Attack(Vec<EtbAttack>),
    /// The given player becomes the active player.
    SetActive(usize),
    /// Tap a battlefield permanent directly (setup between actions).
    Tap(EtbRef),
    /// Mark damage on a battlefield world permanent.
    Damage(usize, u32),
    /// The controller of source copy `i` activates its first ability that adds restricted
    /// mana, or else its first mana ability (choosing green for any-color mana).
    TapSourceForMana(usize),
    /// Player 0 activates world Spender `i`'s "{2}: Draw a card."
    ActivateSpender(usize),
    /// Exile a permanent or card.
    Exile(EtbRef),
    /// Source copy `i` loses all abilities.
    RemoveSourceAbilities(usize),
    /// Begin the upkeep and then the precombat main phase (with their triggers).
    BeginSteps,
    /// Finish the turn (cleanup ends "until end of turn" effects).
    EndTurn,
    /// Resolve the whole stack.
    ResolveAll,
}

#[derive(Clone, Debug)]
pub struct EtbDrawScenario {
    pub players: usize,
    pub active: usize,
    /// For each copy of the card under test (owned by player 0): whether it starts on the
    /// battlefield (otherwise in player 0's hand).
    pub sources_on_battlefield: Vec<bool>,
    pub world: Vec<(WorldCard, EtbRole)>,
    /// Cards in each player's library (registered, so draws move real cards).
    pub library: usize,
    pub steps: Vec<EtbDrawStep>,
    pub probe: Option<EtbRef>,
}

/// The card's family abilities.
#[derive(Clone, Copy, Debug, Default)]
struct Family {
    draw: Option<usize>,
    modal: Option<usize>,
    steal: Option<usize>,
    restricted: Option<usize>,
    /// Hare Apparent's per-named-creature token trigger.
    named_tokens: Option<usize>,
    /// Craterhoof Behemoth's keyword-and-boost trigger.
    overrun: Option<usize>,
    /// Head of the Homestead's "when this enters, create N <creature token>s".
    tokens: Option<usize>,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn is_etb_draw_family(ability: &Ability) -> bool {
    // Modal spells belong to the spell family (`spells`).
    // Harvestrite Host's targeted boost-and-draw trigger belongs to `statics`.
    ability.kind != AbilityKind::Spell
        && !crate::ir::is_harvestrite_host_trigger(ability)
        && !crate::ir::is_warren_warleader_part(ability)
        && is_etb_draw_family_shape(ability)
}

fn is_etb_draw_family_shape(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Modal { .. }
                | Effect::BoostTarget { .. }
                | Effect::PlayerDrawsCards { .. }
                | Effect::GainControlOfSource { .. }
                | Effect::AddRestrictedMana { .. }
                | Effect::CreateTokensPerOtherControlledCreatureNamed { .. }
                | Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn
        ) || (matches!(
            effect,
            Effect::DrawCards { .. } | Effect::CreateToken { .. }
        ) && ability.kind == AbilityKind::Triggered
            && ability.trigger.as_ref().is_some_and(|trigger| {
                trigger.event == TriggerEvent::EntersBattlefield && trigger.condition.is_none()
            }))
    }) || ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| trigger.event == TriggerEvent::OpponentCreaturesAttackYouUnblocked)
}

fn is_unconditional_etb_draw(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && matches!(ability.effects.as_slice(), [Effect::DrawCards { amount }] if *amount > 0)
}

/// The family's abilities, or `None` if any family ability has an unsupported shape or a kind
/// appears twice.
fn family(card: &CardDefinition) -> Option<Family> {
    let mut family = Family::default();
    for (index, ability) in card.abilities.iter().enumerate() {
        if !is_etb_draw_family(ability) {
            continue;
        }
        let slot = if is_unconditional_etb_draw(ability) {
            &mut family.draw
        } else if crate::ir::is_modal_draw_or_boost_trigger(ability) {
            &mut family.modal
        } else if crate::ir::is_attack_steal_trigger(ability) {
            &mut family.steal
        } else if crate::ir::is_restricted_mana_ability(ability) {
            &mut family.restricted
        } else if crate::ir::is_etb_named_count_token_trigger(ability) {
            &mut family.named_tokens
        } else if crate::ir::is_controlled_creatures_overrun_trigger(ability) {
            &mut family.overrun
        } else if crate::ir::is_etb_creature_tokens_trigger(ability) {
            &mut family.tokens
        } else {
            return None;
        };
        if slot.replace(index).is_some() {
            return None;
        }
    }
    Some(family)
}

fn creature(name: &str, power: i32, owner: usize, zone: WorldZone) -> (WorldCard, EtbRole) {
    let mut card = world_card(name, vec![CardType::Creature], owner, zone);
    card.power = power;
    card.toughness = power;
    (card, EtbRole::Plain)
}

fn scenario(sources: &[bool], world: Vec<(WorldCard, EtbRole)>) -> EtbDrawScenario {
    EtbDrawScenario {
        players: 2,
        active: 0,
        sources_on_battlefield: sources.to_vec(),
        world,
        library: 6,
        steps: vec![],
        probe: None,
    }
}

fn with(mut case: EtbDrawScenario, steps: Vec<EtbDrawStep>) -> EtbDrawScenario {
    case.steps = steps;
    case
}

type Case = (&'static str, EtbDrawScenario, Vec<&'static str>);

fn draw_cases() -> Vec<Case> {
    use EtbDrawStep::*;
    let hand = || scenario(&[false], vec![]);
    vec![
        (
            "cast-draws",
            with(hand(), vec![CastSource(0), ResolveAll]),
            vec!["trigger.enters", "effect.draw"],
        ),
        (
            "put-draws",
            with(hand(), vec![PutSource(0), ResolveAll]),
            vec!["trigger.enters", "effect.draw"],
        ),
        (
            "trigger-uses-stack",
            with(hand(), vec![PutSource(0)]),
            vec!["trigger.enters", "ability.stack"],
        ),
        (
            "two-copies-draw-twice",
            with(
                scenario(&[false, false], vec![]),
                vec![PutSource(0), PutSource(1), ResolveAll],
            ),
            vec!["trigger.enters", "effect.draw"],
        ),
        (
            "short-library",
            {
                let mut case = with(hand(), vec![PutSource(0), ResolveAll]);
                case.library = 1;
                case
            },
            vec!["effect.draw", "player.empty-library"],
        ),
        (
            "on-battlefield-no-draw-at-steps",
            with(scenario(&[true], vec![]), vec![BeginSteps, ResolveAll]),
            vec!["trigger.enters"],
        ),
        (
            "source-left-before-resolution-still-draws",
            with(
                hand(),
                vec![PutSource(0), Exile(EtbRef::Source(0)), ResolveAll],
            ),
            vec!["ability.stack", "effect.draw"],
        ),
    ]
}

fn steal_cases(draw: bool) -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let attack = |attacker: usize, defender: EtbDefender, blocked: bool| EtbAttack {
        attacker,
        defender,
        blocked,
    };
    let to_you = |attacker: usize| attack(attacker, EtbDefender::Player(0), false);
    let world = || {
        vec![
            creature("Raider", 2, 1, Battlefield),
            creature("Raider B", 3, 1, Battlefield),
        ]
    };
    // The opponent's turn; the Jewel starts tapped so the untap is observable.
    let base = || {
        let mut case = scenario(&[true], world());
        case.active = 1;
        case
    };
    let steal = |extra: Vec<EtbDrawStep>| {
        let mut steps = vec![Tap(EtbRef::Source(0)), Attack(vec![to_you(0)])];
        steps.extend(extra);
        with(base(), steps)
    };
    let mut cases = vec![
        (
            "unblocked-attacker-steals",
            steal(vec![ResolveAll]),
            vec![
                "trigger.attack-unblocked",
                "effect.draw-player",
                "effect.gain-control",
                "effect.untap",
            ],
        ),
        (
            "trigger-uses-stack",
            steal(vec![]),
            vec!["trigger.attack-unblocked", "ability.stack"],
        ),
        (
            "blocked-attacker-no-trigger",
            with(
                base(),
                vec![
                    Tap(EtbRef::Source(0)),
                    Attack(vec![attack(0, EtbDefender::Player(0), true)]),
                    ResolveAll,
                ],
            ),
            vec!["trigger.attack-unblocked"],
        ),
        (
            "two-unblocked-trigger-once",
            with(base(), vec![Attack(vec![to_you(0), to_you(1)]), ResolveAll]),
            vec!["trigger.attack-unblocked", "trigger.once"],
        ),
        (
            "one-blocked-one-unblocked-triggers",
            with(
                base(),
                vec![
                    Attack(vec![attack(0, EtbDefender::Player(0), true), to_you(1)]),
                    ResolveAll,
                ],
            ),
            vec!["trigger.attack-unblocked"],
        ),
        (
            "attack-on-other-player-no-trigger",
            {
                let mut case = with(
                    base(),
                    vec![
                        Attack(vec![attack(0, EtbDefender::Player(2), false)]),
                        ResolveAll,
                    ],
                );
                case.players = 3;
                case
            },
            vec!["trigger.defender"],
        ),
        (
            "attack-on-your-planeswalker-no-trigger",
            {
                let mut walker = world_card("Walker", vec![CardType::Planeswalker], 0, Battlefield);
                walker.power = 0;
                walker.toughness = 0;
                let mut case = base();
                case.world.push((walker, EtbRole::Planeswalker));
                with(
                    case,
                    vec![
                        Attack(vec![attack(0, EtbDefender::Planeswalker(2), false)]),
                        ResolveAll,
                    ],
                )
            },
            vec!["trigger.defender"],
        ),
        (
            "own-attack-no-trigger",
            {
                let mut case = scenario(&[true], vec![creature("Own Raider", 2, 0, Battlefield)]);
                case.steps = vec![
                    Attack(vec![attack(0, EtbDefender::Player(1), false)]),
                    ResolveAll,
                ];
                case
            },
            vec!["trigger.opponent"],
        ),
        (
            "source-left-before-resolution-attacker-still-draws",
            steal(vec![Exile(EtbRef::Source(0)), ResolveAll]),
            vec!["effect.source-reference", "effect.draw-player"],
        ),
        (
            "abilities-removed-no-trigger",
            with(
                base(),
                vec![
                    RemoveSourceAbilities(0),
                    Attack(vec![to_you(0)]),
                    ResolveAll,
                ],
            ),
            vec!["effect.abilities-removed"],
        ),
        (
            "new-controller-taps-for-mana",
            steal(vec![ResolveAll, TapSourceForMana(0)]),
            vec!["effect.gain-control", "cost.controller"],
        ),
        (
            "stolen-jewel-triggers-for-its-new-controller",
            {
                let mut case = base();
                case.world
                    .push(creature("Avenger", 2, 0, WorldZone::Battlefield));
                with(
                    case,
                    vec![
                        Attack(vec![to_you(0)]),
                        ResolveAll,
                        SetActive(0),
                        Attack(vec![attack(2, EtbDefender::Player(1), false)]),
                        ResolveAll,
                    ],
                )
            },
            vec!["effect.gain-control", "trigger.controller"],
        ),
        (
            "old-controller-no-longer-triggers",
            {
                let mut case = base();
                case.players = 3;
                with(
                    case,
                    vec![
                        Attack(vec![to_you(0)]),
                        ResolveAll,
                        Attack(vec![attack(1, EtbDefender::Player(0), false)]),
                        ResolveAll,
                    ],
                )
            },
            vec!["effect.gain-control", "trigger.controller"],
        ),
    ];
    if draw {
        // Gaining control is not entering: the ETB draw does not trigger again.
        cases.push((
            "steal-does-not-retrigger-etb",
            steal(vec![ResolveAll, BeginSteps, ResolveAll]),
            vec!["trigger.enters", "effect.gain-control"],
        ));
    }
    cases
}

fn modal_cases() -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let target = |index: usize| vec![EtbRef::World(index)];
    let world = || {
        vec![
            creature("Five", 5, 1, Battlefield),
            creature("Seven", 7, 1, Battlefield),
            creature("Own Six", 6, 0, Battlefield),
            (
                world_card("Relic", vec![CardType::Artifact], 1, Battlefield),
                EtbRole::Plain,
            ),
            {
                let (mut card, role) = creature("Sturdy", 5, 1, Battlefield);
                card.indestructible = true;
                (card, role)
            },
        ]
    };
    let hand = || scenario(&[false], world());
    let cast = |choice: EtbDrawStep, extra: Vec<EtbDrawStep>| {
        let mut steps = vec![choice, CastSource(0)];
        steps.extend(extra);
        with(hand(), steps)
    };
    let probed = |mut case: EtbDrawScenario, index: usize| {
        case.probe = Some(EtbRef::World(index));
        case
    };
    vec![
        (
            "draw-mode-on-cast",
            cast(ChooseMode(0, vec![]), vec![ResolveAll]),
            vec!["effect.modal", "effect.draw"],
        ),
        (
            "draw-mode-source-left-still-draws",
            cast(
                ChooseMode(0, vec![]),
                vec![Exile(EtbRef::Source(0)), ResolveAll],
            ),
            vec!["ability.stack", "effect.draw"],
        ),
        (
            "draw-mode-on-put",
            with(
                hand(),
                vec![ChooseMode(0, vec![]), PutSource(0), ResolveAll],
            ),
            vec!["effect.modal", "trigger.enters"],
        ),
        (
            "boost-kills-five-toughness",
            cast(ChooseMode(1, target(0)), vec![ResolveAll]),
            vec!["effect.modal", "effect.boost", "sba.toughness"],
        ),
        (
            "boost-shrinks-seven",
            probed(cast(ChooseMode(1, target(1)), vec![ResolveAll]), 1),
            vec!["effect.boost", "target.creature"],
        ),
        (
            "boost-own-creature",
            probed(cast(ChooseMode(1, target(2)), vec![ResolveAll]), 2),
            vec!["effect.boost", "target.controller"],
        ),
        (
            "boost-ends-at-cleanup",
            probed(cast(ChooseMode(1, target(1)), vec![ResolveAll, EndTurn]), 1),
            vec!["effect.boost", "duration.end-of-turn"],
        ),
        (
            "boost-kills-indestructible",
            cast(ChooseMode(1, target(4)), vec![ResolveAll]),
            vec!["effect.boost", "sba.toughness"],
        ),
        (
            "boost-with-damage-destroys",
            with(
                hand(),
                vec![
                    Damage(2, 1),
                    ChooseMode(1, target(2)),
                    CastSource(0),
                    ResolveAll,
                ],
            ),
            vec!["effect.boost", "sba.damage"],
        ),
        (
            "boost-target-left-fizzles",
            cast(
                ChooseMode(1, target(1)),
                vec![Exile(EtbRef::World(1)), ResolveAll],
            ),
            vec!["target.recheck", "effect.boost"],
        ),
        (
            "boost-mode-uses-stack",
            cast(ChooseMode(1, target(1)), vec![]),
            vec!["ability.stack", "effect.modal"],
        ),
        (
            "boost-noncreature-target-illegal",
            cast(ChooseMode(1, target(3)), vec![ResolveAll]),
            vec!["target.creature"],
        ),
        (
            "boost-without-target-illegal",
            cast(ChooseMode(1, vec![]), vec![ResolveAll]),
            vec!["target.count"],
        ),
        (
            "draw-mode-with-target-illegal",
            cast(ChooseMode(0, target(0)), vec![ResolveAll]),
            vec!["effect.modal", "target.count"],
        ),
        (
            "no-mode-chosen-illegal",
            with(hand(), vec![CastSource(0), ResolveAll]),
            vec!["effect.modal"],
        ),
        (
            "third-mode-illegal",
            cast(ChooseMode(2, vec![]), vec![ResolveAll]),
            vec!["effect.modal"],
        ),
        (
            "on-battlefield-no-trigger-at-steps",
            with(scenario(&[true], world()), vec![BeginSteps, ResolveAll]),
            vec!["trigger.enters"],
        ),
    ]
}

fn restricted_cases() -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let spender = || {
        (
            world_card("Spender", vec![CardType::Artifact], 0, Battlefield),
            EtbRole::Spender,
        )
    };
    vec![
        (
            "tap-adds-restricted-mana",
            with(scenario(&[true], vec![]), vec![TapSourceForMana(0)]),
            vec!["effect.restricted-mana", "effect.mana-amount"],
        ),
        (
            "restricted-mana-pays-activation",
            with(
                scenario(&[true], vec![spender()]),
                vec![TapSourceForMana(0), ActivateSpender(0), ResolveAll],
            ),
            vec!["effect.restricted-mana", "cost.mana"],
        ),
        (
            "restricted-mana-pays-once",
            with(
                scenario(&[true], vec![spender()]),
                vec![
                    TapSourceForMana(0),
                    ActivateSpender(0),
                    ResolveAll,
                    ActivateSpender(0),
                ],
            ),
            vec!["effect.restricted-mana", "effect.mana-amount"],
        ),
        (
            "two-sources-pay-twice",
            with(
                scenario(&[true, true], vec![spender()]),
                vec![
                    TapSourceForMana(0),
                    TapSourceForMana(1),
                    ActivateSpender(0),
                    ActivateSpender(0),
                    ResolveAll,
                ],
            ),
            vec!["effect.restricted-mana", "cost.mana"],
        ),
    ]
}

/// Head of the Homestead's "when this enters, create N <creature token>s": cast or put onto
/// the battlefield, the trigger uses the stack and its controller creates the tokens on
/// resolution (even if the source has left); each copy triggers once; a copy already on the
/// battlefield does not trigger again at later steps; an opponent's creature entering does not
/// trigger it.
fn etb_token_cases() -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let hand = || scenario(&[false], vec![creature("Grizzly", 2, 1, Battlefield)]);
    vec![
        (
            "cast-creates-tokens",
            with(hand(), vec![CastSource(0), ResolveAll]),
            vec!["trigger.enters", "effect.create-token"],
        ),
        (
            "put-creates-tokens",
            with(hand(), vec![PutSource(0), ResolveAll]),
            vec!["trigger.enters", "effect.create-token"],
        ),
        (
            "trigger-uses-stack",
            with(hand(), vec![PutSource(0)]),
            vec!["trigger.enters", "ability.stack"],
        ),
        (
            "two-copies-create-twice",
            with(
                scenario(&[false, false], vec![]),
                vec![PutSource(0), PutSource(1), ResolveAll],
            ),
            vec!["trigger.enters", "effect.create-token"],
        ),
        (
            "source-left-still-creates",
            with(
                hand(),
                vec![PutSource(0), Exile(EtbRef::Source(0)), ResolveAll],
            ),
            vec!["ability.stack", "effect.create-token"],
        ),
        (
            "on-battlefield-no-tokens-at-steps",
            with(
                scenario(&[true], vec![]),
                vec![BeginSteps, ResolveAll, EndTurn],
            ),
            vec!["trigger.enters"],
        ),
    ]
}

/// Hare Apparent's "create a Rabbit for each other creature you control named <name>":
/// copies of the card under test are the named creatures (player 0's); the world adds a named
/// opponent creature, a named noncreature, and an unnamed creature, none of which count.
fn named_token_cases(name: &str) -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let named_opponent = || creature(name, 2, 1, Battlefield);
    let named_artifact = || {
        (
            world_card(name, vec![CardType::Artifact], 0, Battlefield),
            EtbRole::Plain,
        )
    };
    let unnamed = || creature("Grizzly", 2, 0, Battlefield);
    let world = || vec![named_opponent(), named_artifact(), unnamed()];
    let last = |sources: &[bool]| sources.len() - 1;
    let enter = |sources: &[bool], cast: bool, extra: Vec<EtbDrawStep>| {
        let index = last(sources);
        let mut steps = vec![if cast {
            CastSource(index)
        } else {
            PutSource(index)
        }];
        steps.extend(extra);
        with(scenario(sources, world()), steps)
    };
    vec![
        (
            "alone-creates-none",
            enter(&[false], true, vec![ResolveAll]),
            vec!["trigger.enters", "effect.count-other"],
        ),
        (
            "one-other-creates-one",
            enter(&[true, false], true, vec![ResolveAll]),
            vec![
                "trigger.enters",
                "effect.create-token",
                "effect.count-other",
            ],
        ),
        (
            "three-others-create-three",
            enter(&[true, true, true, false], true, vec![ResolveAll]),
            vec!["effect.create-token", "effect.count-other"],
        ),
        (
            "put-also-triggers",
            enter(&[true, true, false], false, vec![ResolveAll]),
            vec!["trigger.enters", "effect.create-token"],
        ),
        (
            "trigger-uses-stack",
            enter(&[true, false], true, vec![]),
            vec!["trigger.enters", "ability.stack"],
        ),
        (
            "counted-on-resolution-other-left",
            enter(
                &[true, true, false],
                false,
                vec![Exile(EtbRef::Source(0)), ResolveAll],
            ),
            vec!["ability.stack", "effect.count-on-resolution"],
        ),
        (
            "source-left-still-counts-others",
            enter(
                &[true, true, false],
                false,
                vec![Exile(EtbRef::Source(2)), ResolveAll],
            ),
            vec!["ability.stack", "effect.count-other"],
        ),
        (
            "two-enter-together-each-counts-the-other",
            with(
                scenario(&[false, false], world()),
                vec![PutSource(0), PutSource(1), ResolveAll],
            ),
            vec!["effect.count-on-resolution", "effect.count-other"],
        ),
        (
            "rabbits-are-not-counted",
            with(
                scenario(&[true, false, false], world()),
                vec![PutSource(1), ResolveAll, PutSource(2), ResolveAll],
            ),
            vec!["effect.count-name", "effect.create-token"],
        ),
        (
            "on-battlefield-no-trigger-at-steps",
            with(
                scenario(&[true, true], world()),
                vec![BeginSteps, ResolveAll],
            ),
            vec!["trigger.enters"],
        ),
    ]
}

/// Craterhoof Behemoth's "creatures you control gain <keyword> and get +X/+X until end of
/// turn, where X is the number of creatures you control": player 0 controls a 2/2 and a 3/3
/// (plus an artifact, which is not counted); the opponent controls a 4/4.
fn overrun_cases() -> Vec<Case> {
    use EtbDrawStep::*;
    use WorldZone::Battlefield;
    let world = || {
        vec![
            creature("Two", 2, 0, Battlefield),
            creature("Three", 3, 0, Battlefield),
            creature("Their Four", 4, 1, Battlefield),
            (
                world_card("Relic", vec![CardType::Artifact], 0, Battlefield),
                EtbRole::Plain,
            ),
        ]
    };
    let probed = |sources: &[bool], steps: Vec<EtbDrawStep>, probe: EtbRef| {
        let mut case = with(scenario(sources, world()), steps);
        case.probe = Some(probe);
        case
    };
    vec![
        (
            "cast-pumps-and-grants",
            probed(&[false], vec![CastSource(0), ResolveAll], EtbRef::World(0)),
            vec!["trigger.enters", "effect.boost-count", "effect.keyword"],
        ),
        (
            "source-itself-pumped",
            probed(&[false], vec![CastSource(0), ResolveAll], EtbRef::Source(0)),
            vec!["effect.boost-count", "effect.keyword"],
        ),
        (
            "put-also-triggers",
            probed(&[false], vec![PutSource(0), ResolveAll], EtbRef::World(1)),
            vec!["trigger.enters", "effect.boost-count"],
        ),
        (
            "opponent-creature-unaffected",
            probed(&[false], vec![CastSource(0), ResolveAll], EtbRef::World(2)),
            vec!["effect.controller"],
        ),
        (
            "trigger-uses-stack",
            probed(&[false], vec![CastSource(0)], EtbRef::World(0)),
            vec!["ability.stack"],
        ),
        (
            "counted-on-resolution",
            probed(
                &[false],
                vec![PutSource(0), Exile(EtbRef::World(1)), ResolveAll],
                EtbRef::World(0),
            ),
            vec!["ability.stack", "effect.count-on-resolution"],
        ),
        (
            "source-left-still-resolves",
            probed(
                &[false],
                vec![PutSource(0), Exile(EtbRef::Source(0)), ResolveAll],
                EtbRef::World(0),
            ),
            vec!["ability.stack", "effect.boost-count"],
        ),
        (
            "two-copies-stack",
            probed(
                &[false, false],
                vec![PutSource(0), PutSource(1), ResolveAll],
                EtbRef::World(0),
            ),
            vec!["effect.boost-count", "effect.count-on-resolution"],
        ),
        (
            // The second copy enters after the first trigger resolved (its own trigger is
            // still on the stack): the first trigger's affected set was fixed (CR 611.2c).
            "affected-set-locked",
            probed(
                &[false, false],
                vec![PutSource(0), ResolveAll, PutSource(1)],
                EtbRef::Source(1),
            ),
            vec!["effect.affected-locked", "duration.end-of-turn"],
        ),
        (
            "ends-at-cleanup",
            probed(
                &[false],
                vec![CastSource(0), ResolveAll, EndTurn],
                EtbRef::World(0),
            ),
            vec!["duration.end-of-turn"],
        ),
        (
            "on-battlefield-no-trigger-at-steps",
            probed(&[true], vec![BeginSteps, ResolveAll], EtbRef::World(0)),
            vec!["trigger.enters"],
        ),
    ]
}

/// Scenarios for the family, `Some(vec![])` if the card has none of its abilities, or `None`
/// if it has an unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let family = family(card)?;
    let mut groups = Vec::new();
    if let Some(index) = family.draw {
        groups.push((index, "etb-draw", draw_cases()));
    }
    if let Some(index) = family.steal {
        groups.push((index, "attack-steal", steal_cases(family.draw.is_some())));
    }
    if let Some(index) = family.modal {
        groups.push((index, "modal", modal_cases()));
    }
    if let Some(index) = family.restricted {
        groups.push((index, "restricted-mana", restricted_cases()));
    }
    if let Some(index) = family.named_tokens {
        let name = match card.abilities[index].effects.as_slice() {
            [Effect::CreateTokensPerOtherControlledCreatureNamed { name, .. }] => name.clone(),
            _ => return None,
        };
        groups.push((index, "named-tokens", named_token_cases(&name)));
    }
    if let Some(index) = family.overrun {
        groups.push((index, "overrun", overrun_cases()));
    }
    if let Some(index) = family.tokens {
        groups.push((index, "etb-tokens", etb_token_cases()));
    }
    let mut scenarios = Vec::new();
    for (ability_index, name, cases) in groups {
        for (id, case, nodes) in cases {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-{name}-{id}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::EtbDraw { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

fn etb_definition(card: &WorldCard, role: EtbRole) -> CardDefinition {
    let mut definition = world_definition(card);
    match role {
        EtbRole::Plain | EtbRole::Planeswalker => {}
        EtbRole::Spender => definition.abilities.push(Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Mana(vec![ManaSymbol::Generic(2)]),
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        }),
    }
    definition
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

fn resolve_all(state: &mut GameState) -> Result<Option<EngineError>, EngineError> {
    for _ in 0..MAX_RESOLUTIONS {
        if state.stack.is_empty() {
            return Ok(None);
        }
        if let Err(error) =
            state.resolve_top_with_search_choice(None, LibrarySearchChoice::FirstLegal)
        {
            return Ok(Some(error));
        }
    }
    Err(EngineError::Game(game::GameError::InvariantViolation(
        "ETB-draw scenario exceeded its resolution bound".into(),
    )))
}

fn cast(
    state: &mut GameState,
    card: game::CardInstanceId,
    controller: usize,
) -> Result<Option<EngineError>, EngineError> {
    state
        .game
        .move_card(card, game::Zone::Stack)
        .map_err(EngineError::Game)?;
    state
        .game
        .object_mut(card)
        .map_err(EngineError::Game)?
        .controller = game::PlayerId::new(controller as u32);
    state.stack.push(crate::engine::StackObject {
        controller,
        source_id: 1,
        effects: vec![],
        spell_card: Some(card),
        targets: Vec::new(),
        target_specs: Vec::new(),
        intervening_if: None,
        source_colors: Vec::new(),
        x_value: None,
        reference: None,
        target_player: None,
        cant_be_countered: false,
    });
    state.events.push(Event::SpellPutOnStack(card, controller));
    state.sync_zone_counts()?;
    Ok(state.resolve_top(None).err())
}

/// Activate `ability_index` of a registered battlefield card by its current controller.
fn activate(
    state: &mut GameState,
    card: game::CardInstanceId,
    ability_index: usize,
    mana_choice: Option<ColoredMana>,
) -> Option<EngineError> {
    (|| {
        let definition = state
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        if state.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Battlefield {
            return Err(EngineError::UnknownPermanent);
        }
        let controller = state
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .controller
            .get() as usize;
        let source = state.legacy_object_id(card)?;
        state.activate(
            &definition,
            ability_index,
            controller,
            source,
            &[],
            &[],
            mana_choice,
        )
    })()
    .err()
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions and the probed characteristics.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &EtbDrawScenario,
) -> Result<(Option<EngineError>, Option<PermanentCharacteristics>), EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for owner in 0..case.players {
        for index in 0..case.library {
            let card = world_card(
                &format!("Library {owner}-{index}"),
                vec![CardType::Land],
                owner,
                WorldZone::Library,
            );
            state.register_card(
                world_definition(&card),
                owner,
                game::Zone::Library(player(owner)),
            )?;
        }
    }
    let mut sources = Vec::new();
    for on_battlefield in &case.sources_on_battlefield {
        let zone = if *on_battlefield {
            game::Zone::Battlefield
        } else {
            game::Zone::Hand(player(0))
        };
        let id = state.register_card(card.clone(), 0, zone)?;
        if *on_battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        sources.push(id);
    }
    let mut world = Vec::with_capacity(case.world.len());
    for (entry, role) in &case.world {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let id = state.register_card(etb_definition(entry, *role), entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
            super::activated::seed_world_loyalty(object, entry);
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    let card_of = |reference: EtbRef| match reference {
        EtbRef::Source(index) => sources[index],
        EtbRef::World(index) => world[index],
    };
    for step in &case.steps {
        let error = match step {
            EtbDrawStep::CastSource(index) => cast(state, sources[*index], 0)?,
            EtbDrawStep::PutSource(index) => state
                .enter_battlefield(sources[*index], 0, game::EntryChoice::FirstLegal, false)
                .err(),
            EtbDrawStep::ChooseMode(mode, targets) => {
                let targets = targets
                    .iter()
                    .map(|target| state.legacy_object_id(card_of(*target)))
                    .collect::<Result<Vec<_>, _>>()?;
                state.mode_choices.push(ModeChoice {
                    mode: *mode,
                    targets,
                });
                None
            }
            EtbDrawStep::Attack(attacks) => {
                let mut declared = Vec::new();
                for attack in attacks {
                    declared.push(DeclaredAttack {
                        attacker: state.legacy_object_id(world[attack.attacker])?,
                        defender: match attack.defender {
                            EtbDefender::Player(player) => AttackTarget::Player(player),
                            EtbDefender::Planeswalker(index) => {
                                AttackTarget::Planeswalker(state.legacy_object_id(world[index])?)
                            }
                        },
                        blocked: attack.blocked,
                    });
                }
                state.blockers_declared(&declared).err()
            }
            EtbDrawStep::SetActive(active) => {
                state.active_player = *active;
                state.game.turn.active_player = player(*active);
                None
            }
            EtbDrawStep::Tap(reference) => {
                state
                    .game
                    .object_mut(card_of(*reference))
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            EtbDrawStep::Damage(index, amount) => {
                state
                    .game
                    .mark_damage(world[*index], *amount)
                    .map_err(EngineError::Game)?;
                None
            }
            EtbDrawStep::TapSourceForMana(index) => {
                let abilities = &card.abilities;
                let ability = abilities
                    .iter()
                    .position(|ability| {
                        ability
                            .effects
                            .iter()
                            .any(|effect| matches!(effect, Effect::AddRestrictedMana { .. }))
                    })
                    .or_else(|| {
                        abilities
                            .iter()
                            .position(|ability| ability.kind == AbilityKind::Mana)
                    });
                match ability {
                    None => Some(EngineError::UnknownAbility),
                    // Restricted mana ignores the color choice.
                    Some(ability) => {
                        activate(state, sources[*index], ability, Some(ColoredMana::Green))
                    }
                }
            }
            EtbDrawStep::ActivateSpender(index) => {
                let ability = state
                    .definitions
                    .get(&world[*index])
                    .map_or(0, |definition| definition.abilities.len().saturating_sub(1));
                activate(state, world[*index], ability, None)
            }
            EtbDrawStep::Exile(reference) => {
                state
                    .game
                    .move_card(card_of(*reference), game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            EtbDrawStep::RemoveSourceAbilities(index) => {
                state
                    .game
                    .object_mut(sources[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            EtbDrawStep::BeginSteps => {
                let mut error = None;
                for (phase, game_step, event) in [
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
                    state.game.turn.step = game_step;
                    if let Err(failure) = state.begin_step(event) {
                        error = Some(failure);
                        break;
                    }
                    if let Some(failure) = resolve_all(state)? {
                        error = Some(failure);
                        break;
                    }
                }
                error
            }
            EtbDrawStep::EndTurn => {
                state.end_turn();
                state.sync_zone_counts()?;
                None
            }
            EtbDrawStep::ResolveAll => resolve_all(state)?,
        };
        if error.is_some() {
            return Ok((error, None));
        }
    }
    let probed = match case.probe {
        None => None,
        Some(reference) => {
            let card = card_of(reference);
            if state.game.zone_of(card) == Ok(game::Zone::Battlefield) {
                let id = state.legacy_object_id(card)?;
                Some(state.characteristics_for(&state.registered_sources(), id)?)
            } else {
                None
            }
        }
    };
    Ok((None, probed))
}

pub(super) fn execute(card: &CardDefinition, case: &EtbDrawScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok((error, probed)) => snapshot(&state, error, probed.as_ref()),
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
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn jewel() -> CardDefinition {
        crate::generated::coveted_jewel::definition().clone()
    }

    fn mightstone() -> CardDefinition {
        crate::generated::the_mightstone_and_weakstone::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], suffix: &str) -> &'a EtbDrawScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with(suffix))
            .unwrap_or_else(|| panic!("missing {suffix}"));
        let ScenarioAction::EtbDraw { case } = &scenario.action else {
            panic!("{suffix} is not an ETB-draw scenario");
        };
        case
    }

    fn play(
        card: &CardDefinition,
        case: &EtbDrawScenario,
    ) -> (
        GameState,
        Option<EngineError>,
        Option<PermanentCharacteristics>,
    ) {
        let mut state = GameState::new(case.players);
        let (error, probed) = run(&mut state, card, case).expect("setup succeeds");
        (state, error, probed)
    }

    fn drawn(state: &GameState, player: usize) -> usize {
        state
            .events
            .iter()
            .filter(|event| matches!(event, Event::CardDrawn(drawer) if *drawer == player))
            .count()
    }

    /// The controller of the (first) copy of the card under test, if on the battlefield.
    fn source_controller(state: &GameState, name: &str) -> Option<usize> {
        state
            .definitions
            .iter()
            .find(|(card, definition)| {
                definition.name == name && state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
            })
            .map(|(card, _)| state.game.object(*card).unwrap().controller.get() as usize)
    }

    fn source_tapped(state: &GameState, name: &str) -> bool {
        state
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == name)
            .is_some_and(|(card, _)| state.game.object(*card).unwrap().tapped)
    }

    #[test]
    fn family_recognizes_both_cards() {
        let jewel = family(&jewel()).expect("supported");
        assert_eq!(jewel.draw, Some(0));
        assert_eq!(jewel.steal, Some(2));
        assert!(jewel.modal.is_none() && jewel.restricted.is_none());
        let stone = family(&mightstone()).expect("supported");
        assert_eq!(stone.modal, Some(0));
        assert_eq!(stone.restricted, Some(1));
        assert!(stone.draw.is_none() && stone.steal.is_none());
    }

    #[test]
    fn jewel_draws_three_on_entry() {
        let card = jewel();
        let scenarios = generate_scenarios(&card);
        for (id, draws) in [
            ("etb-draw-cast-draws", 3),
            ("etb-draw-put-draws", 3),
            ("etb-draw-trigger-uses-stack", 0),
            ("etb-draw-two-copies-draw-twice", 6),
            ("etb-draw-short-library", 1),
            ("etb-draw-on-battlefield-no-draw-at-steps", 0),
            ("etb-draw-source-left-before-resolution-still-draws", 3),
        ] {
            let (state, error, _) = play(&card, case_of(&scenarios, id));
            assert_eq!(error, None, "{id}");
            assert_eq!(drawn(&state, 0), draws, "{id}");
        }
        let (state, _, _) = play(&card, case_of(&scenarios, "etb-draw-short-library"));
        assert!(state.players[0].attempted_empty_draw);
    }

    #[test]
    fn jewel_attack_trigger_steals_draws_and_untaps() {
        let card = jewel();
        let scenarios = generate_scenarios(&card);
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "attack-steal-unblocked-attacker-steals"),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 1), 3);
        assert_eq!(drawn(&state, 0), 0);
        assert_eq!(source_controller(&state, "Coveted Jewel"), Some(1));
        assert!(!source_tapped(&state, "Coveted Jewel"));
        for (id, triggered) in [
            ("attack-steal-blocked-attacker-no-trigger", false),
            ("attack-steal-two-unblocked-trigger-once", true),
            ("attack-steal-one-blocked-one-unblocked-triggers", true),
            ("attack-steal-attack-on-other-player-no-trigger", false),
            ("attack-steal-attack-on-your-planeswalker-no-trigger", false),
            ("attack-steal-own-attack-no-trigger", false),
            ("attack-steal-abilities-removed-no-trigger", false),
        ] {
            let (state, error, _) = play(&card, case_of(&scenarios, id));
            assert_eq!(error, None, "{id}");
            let attacker_draws = drawn(&state, state.active_player);
            assert_eq!(attacker_draws, if triggered { 3 } else { 0 }, "{id}");
            assert_eq!(
                source_controller(&state, "Coveted Jewel"),
                Some(if triggered { 1 } else { 0 }),
                "{id}"
            );
        }
        let (state, _, _) = play(
            &card,
            case_of(&scenarios, "attack-steal-trigger-uses-stack"),
        );
        assert_eq!(state.stack.len(), 1);
        assert_eq!(source_controller(&state, "Coveted Jewel"), Some(0));
        let (state, error, _) = play(
            &card,
            case_of(
                &scenarios,
                "attack-steal-source-left-before-resolution-attacker-still-draws",
            ),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 1), 3);
        assert_eq!(source_controller(&state, "Coveted Jewel"), None);
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "attack-steal-new-controller-taps-for-mana"),
        );
        assert_eq!(error, None);
        assert_eq!(state.players[1].mana.get(&ColoredMana::Green), Some(&3));
        let (state, error, _) = play(
            &card,
            case_of(
                &scenarios,
                "attack-steal-stolen-jewel-triggers-for-its-new-controller",
            ),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 1), 3);
        assert_eq!(drawn(&state, 0), 3);
        assert_eq!(source_controller(&state, "Coveted Jewel"), Some(0));
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "attack-steal-old-controller-no-longer-triggers"),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 1), 3);
        assert_eq!(source_controller(&state, "Coveted Jewel"), Some(1));
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "attack-steal-steal-does-not-retrigger-etb"),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 1), 3);
    }

    #[test]
    fn mightstone_modes_draw_or_shrink() {
        let card = mightstone();
        let scenarios = generate_scenarios(&card);
        let (state, error, _) = play(&card, case_of(&scenarios, "modal-draw-mode-on-cast"));
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 0), 2);
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "modal-boost-kills-five-toughness"),
        );
        assert_eq!(error, None);
        assert_eq!(drawn(&state, 0), 0);
        assert!(
            state
                .events
                .iter()
                .any(|event| matches!(event, Event::PermanentPutIntoGraveyard(_)))
        );
        let (_, error, probed) = play(&card, case_of(&scenarios, "modal-boost-shrinks-seven"));
        assert_eq!(error, None);
        let probed = probed.expect("Seven survives");
        assert_eq!((probed.power, probed.toughness), (2, 2));
        let (_, _, probed) = play(&card, case_of(&scenarios, "modal-boost-ends-at-cleanup"));
        let probed = probed.expect("Seven survives");
        assert_eq!((probed.power, probed.toughness), (7, 7));
        let (_, _, probed) = play(&card, case_of(&scenarios, "modal-boost-own-creature"));
        let probed = probed.expect("Own Six survives");
        assert_eq!((probed.power, probed.toughness), (1, 1));
        for (id, error) in [
            (
                "modal-boost-noncreature-target-illegal",
                EngineError::IllegalSelection,
            ),
            (
                "modal-boost-without-target-illegal",
                EngineError::WrongSelectionCount,
            ),
            (
                "modal-draw-mode-with-target-illegal",
                EngineError::WrongSelectionCount,
            ),
            (
                "modal-no-mode-chosen-illegal",
                EngineError::MissingModeChoice,
            ),
            ("modal-third-mode-illegal", EngineError::IllegalSelection),
        ] {
            let (_, actual, _) = play(&card, case_of(&scenarios, id));
            assert_eq!(actual, Some(error), "{id}");
        }
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "modal-boost-target-left-fizzles"),
        );
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::AbilityFizzled));
    }

    #[test]
    fn powerstone_mana_is_restricted_and_pays_activations() {
        let card = mightstone();
        let scenarios = generate_scenarios(&card);
        let (state, error, _) = play(
            &card,
            case_of(&scenarios, "restricted-mana-tap-adds-restricted-mana"),
        );
        assert_eq!(error, None);
        assert_eq!(state.players[0].restricted_mana, 2);
        assert!(state.players[0].mana.is_empty());
        let (state, error, _) = play(
            &card,
            case_of(
                &scenarios,
                "restricted-mana-restricted-mana-pays-activation",
            ),
        );
        assert_eq!(error, None);
        assert_eq!(state.players[0].restricted_mana, 0);
        assert_eq!(drawn(&state, 0), 1);
        let (_, error, _) = play(
            &card,
            case_of(&scenarios, "restricted-mana-restricted-mana-pays-once"),
        );
        assert_eq!(error, Some(EngineError::CannotPayMana));
    }

    #[test]
    fn scenarios_verify_and_kill_every_mutation() {
        for card in [jewel(), mightstone()] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 20, "{}: {}", card.name, scenarios.len());
            let failures = verify_scenarios(&card, &scenarios);
            assert!(failures.is_empty(), "{}: {failures:?}", card.name);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 10, "{}: {}", card.name, mutations.len());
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
            assert!(survivors.is_empty(), "{}: {survivors:?}", card.name);
        }
    }

    #[test]
    fn unsupported_shapes_fail_closed_to_the_definition_only() {
        let jewel = jewel();
        let stone = mightstone();
        let mutate = |base: &CardDefinition, index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = base.clone();
            change(&mut card.abilities[index]);
            card
        };
        let cards = [
            mutate(&jewel, 0, &|ability| {
                ability.effects.push(Effect::DrawCards { amount: 1 })
            }),
            mutate(&jewel, 2, &|ability| {
                ability.effects.pop();
            }),
            mutate(&jewel, 2, &|ability| {
                ability.effects[0] = Effect::PlayerDrawsCards {
                    player: crate::ir::AffectedPlayer::Controller,
                    amount: 3,
                }
            }),
            mutate(&stone, 0, &|ability| {
                let Effect::Modal { modes } = &mut ability.effects[0] else {
                    unreachable!()
                };
                modes.swap(0, 1);
            }),
            mutate(&stone, 1, &|ability| ability.cost = Cost::PayLife(1)),
            {
                let mut card = jewel.clone();
                card.abilities.push(jewel.abilities[0].clone());
                card
            },
        ];
        for card in cards {
            assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
        }
    }
}
