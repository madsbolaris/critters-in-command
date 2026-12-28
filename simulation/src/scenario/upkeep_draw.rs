//! Executed scenarios for Bonehoard Dracosaur, Coercive Portal, and The Immortal Sun, each run
//! in a registered world (real card instances with definitions) through the engine's real
//! paths:
//!
//! - Bonehoard Dracosaur (`ir::is_bonehoard_dracosaur_card`): at the beginning of its
//!   controller's upkeep the trigger goes on the stack; on resolution the top two cards of
//!   their library (as many as it holds) are exiled, that player alone may play them this turn
//!   (a land as the land drop, a permanent spell cast and paid normally; an instant or sorcery
//!   fails closed), and one 3/1 red Dinosaur is created if a land was exiled and one Treasure
//!   if a nonland card was. The permission ends in cleanup and dies with the exiled object.
//! - Coercive Portal (`ir::is_coercive_portal_card`): at the beginning of its controller's
//!   upkeep each player in range votes once, starting with the controller; carnage needs
//!   strictly more votes (sacrifice the Portal if it is still yours, then destroy every
//!   nonland permanent, indestructible ones surviving), otherwise the controller draws a card.
//!   Missing or miscounted votes fail closed.
//! - The Immortal Sun (`ir::is_immortal_sun_card`): after the draw step's normal draw its
//!   trigger draws an additional card; spells its controller casts cost {1} less; creatures
//!   its controller controls get +1/+1; the loyalty-ability lock is static (no planeswalker
//!   loyalty ability exists in the engine to activate).
//!
//! Library cards register in world order, so the last `Library` card of a player is on top.
//! The whole shared game, every engine event, the stack, the mana pool, and the probed
//! permanent's characteristics are snapshotted, so each mutation is killed by executed
//! behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves only the
//! definition scenario.

use super::*;
use crate::ir::{Supertype, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest: "{T}: Add {G}."
    Forest,
    /// {1}{G} creature 2/2.
    Bear,
    /// {G} creature 1/1.
    Elf,
    /// {2} artifact (colorless, not a creature).
    Rock,
    /// {U} instant: "Draw a card."
    Instant,
    /// {2}{W} creature 2/2 with indestructible.
    Indestructible,
    /// Legendary {2}{G} creature 3/3, registered as its owner's commander.
    Commander,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UdCard {
    pub role: UdRole,
    pub owner: usize,
    pub zone: UdZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// The active player's upkeep begins: its triggers go on the stack.
    Upkeep,
    /// The active player's draw step: the normal draw, then its triggers.
    DrawStep,
    /// The active player's precombat main phase.
    Main,
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Resolve the top stack object (a vote) with these votes (true: carnage).
    Votes(Vec<bool>),
    /// Player plays world land `index` (from hand or exile).
    PlayLand {
        index: usize,
        player: usize,
    },
    /// Player casts world permanent `index` (from hand or exile), paying its whole cost.
    Cast {
        index: usize,
        player: usize,
    },
    /// Player casts world instant `index` (from hand or exile).
    CastInstant {
        index: usize,
        player: usize,
    },
    /// Put world card `index` from its owner's hand onto the battlefield (not cast).
    Put(usize),
    Exile(usize),
    /// Move exiled world card `index` to its owner's graveyard and back to exile (a new
    /// object).
    Reexile(usize),
    RemoveAbilities(usize),
    /// Tap world permanent `index`.
    Tap(usize),
    /// World permanent `index` can't be sacrificed.
    ProhibitSacrifice(usize),
    /// Player leaves the game.
    Eliminate(usize),
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
    /// Resolve the top stack object (Sylvan Library's effect) with these answers: draw or
    /// not, then the chosen world cards each with whether 4 life is paid for it.
    Sylvan {
        draw: bool,
        chosen: Vec<(usize, bool)>,
    },
    /// Set a player's life total.
    SetLife {
        player: usize,
        life: i32,
    },
}

/// The permanent whose characteristics are snapshotted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdProbe {
    World(usize),
    /// The `n`th battlefield permanent that is not a world card (a token), battlefield order.
    Token(usize),
}

#[derive(Clone, Debug)]
pub struct UdScenario {
    pub players: usize,
    pub world: Vec<UdCard>,
    pub steps: Vec<UdStep>,
    pub probe: Option<UdProbe>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Dracosaur,
    Portal,
    Sun,
    Library,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_upkeep_draw_family_part(ability)
        || crate::ir::is_dracosaur_upkeep_trigger(ability)
        || crate::ir::is_portal_vote_trigger(ability)
        || crate::ir::is_immortal_sun_draw_trigger(ability)
        || crate::ir::is_sylvan_library_part(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_bonehoard_dracosaur_card(card) {
        return Some(Some(Shape::Dracosaur));
    }
    if crate::ir::is_coercive_portal_card(card) {
        return Some(Some(Shape::Portal));
    }
    if crate::ir::is_immortal_sun_card(card) {
        return Some(Some(Shape::Sun));
    }
    if crate::ir::is_sylvan_library_card(card) {
        return Some(Some(Shape::Library));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
}

fn definition_of(
    name: &str,
    types: Vec<CardType>,
    cost: Vec<ManaSymbol>,
    power: i32,
    toughness: i32,
    abilities: Vec<Ability>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: types,
        subtypes: vec![],
        power,
        toughness,
        abilities,
        other_face: None,
    }
}

fn plain(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

fn role_definition(card: &CardDefinition, role: UdRole) -> CardDefinition {
    match role {
        UdRole::UnderTest => card.clone(),
        UdRole::Forest => {
            let mut forest = definition_of(
                "Forest",
                vec![CardType::Land],
                vec![],
                0,
                0,
                vec![plain(
                    AbilityKind::Mana,
                    Cost::TapSource,
                    vec![Effect::AddMana {
                        mana: ManaSymbol::Green,
                        amount: 1,
                    }],
                )],
            );
            forest.supertypes = vec![Supertype::Basic];
            forest.subtypes = vec![crate::ir::Subtype::Forest];
            forest
        }
        UdRole::Bear => definition_of(
            "Green Bear",
            vec![CardType::Creature],
            vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            2,
            2,
            vec![],
        ),
        UdRole::Elf => definition_of(
            "Green Elf",
            vec![CardType::Creature],
            vec![ManaSymbol::Green],
            1,
            1,
            vec![],
        ),
        UdRole::Rock => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(2)],
            0,
            0,
            vec![],
        ),
        UdRole::Instant => definition_of(
            "Quick Study",
            vec![CardType::Instant],
            vec![ManaSymbol::Blue],
            0,
            0,
            vec![plain(
                AbilityKind::Spell,
                Cost::None,
                vec![Effect::DrawCards { amount: 1 }],
            )],
        ),
        UdRole::Indestructible => definition_of(
            "Stalwart Knight",
            vec![CardType::Creature],
            vec![ManaSymbol::Generic(2), ManaSymbol::White],
            2,
            2,
            vec![plain(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Indestructible,
                }],
            )],
        ),
        UdRole::Commander => {
            let mut commander = definition_of(
                "Test Commander",
                vec![CardType::Creature],
                vec![ManaSymbol::Generic(2), ManaSymbol::Green],
                3,
                3,
                vec![],
            );
            commander.supertypes = vec![Supertype::Legendary];
            commander
        }
    }
}

fn card(role: UdRole, owner: usize, zone: UdZone) -> UdCard {
    UdCard { role, owner, zone }
}

type Case = (&'static str, UdScenario, Vec<&'static str>);

fn scenario(world: Vec<UdCard>, steps: Vec<UdStep>) -> UdScenario {
    UdScenario {
        players: 2,
        world,
        steps,
        probe: None,
    }
}

fn with_players(mut case: UdScenario, players: usize) -> UdScenario {
    case.players = players;
    case
}

fn probed(mut case: UdScenario, probe: UdProbe) -> UdScenario {
    case.probe = Some(probe);
    case
}

fn mana(color: ColoredMana, amount: u8) -> UdStep {
    UdStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

fn play(index: usize) -> UdStep {
    UdStep::PlayLand { index, player: 0 }
}

fn cast(index: usize) -> UdStep {
    UdStep::Cast { index, player: 0 }
}

fn dracosaur_cases() -> Vec<Case> {
    use UdRole::*;
    use UdStep::*;
    use UdZone::*;
    let dracosaur = || card(UnderTest, 0, Battlefield);
    let top = |role| card(role, 0, Library);
    // Upkeep, resolve, then the main phase.
    let exile = || vec![Upkeep, Resolve, Main];
    let then = |extra: Vec<UdStep>| {
        let mut steps = exile();
        steps.extend(extra);
        steps
    };
    vec![
        (
            "trigger-uses-stack",
            scenario(vec![dracosaur(), top(Forest), top(Bear)], vec![Upkeep]),
            vec!["trigger.upkeep", "stack"],
        ),
        (
            "land-and-nonland-make-both-tokens",
            scenario(vec![dracosaur(), top(Forest), top(Bear)], exile()),
            vec![
                "effect.exile-top",
                "token.dinosaur",
                "token.treasure",
                "quantity.two",
            ],
        ),
        (
            "two-lands-make-one-dinosaur",
            scenario(vec![dracosaur(), top(Forest), top(Forest)], exile()),
            vec!["token.dinosaur", "quantity.once-per-kind"],
        ),
        (
            "two-nonlands-make-one-treasure",
            scenario(vec![dracosaur(), top(Bear), top(Rock)], exile()),
            vec!["token.treasure", "quantity.once-per-kind"],
        ),
        (
            "exiles-only-the-top-two",
            scenario(
                vec![dracosaur(), top(Bear), top(Forest), top(Forest)],
                exile(),
            ),
            vec!["quantity.two", "effect.exile-top"],
        ),
        (
            "one-card-library-exiles-one",
            scenario(vec![dracosaur(), top(Forest)], exile()),
            vec!["quantity.library-size", "token.dinosaur"],
        ),
        (
            "empty-library-does-nothing",
            scenario(vec![dracosaur()], exile()),
            vec!["quantity.library-size", "token.none"],
        ),
        (
            "dinosaur-token-is-a-red-3-1",
            probed(
                scenario(vec![dracosaur(), top(Forest), top(Forest)], exile()),
                UdProbe::Token(0),
            ),
            vec!["token.dinosaur", "token.pt"],
        ),
        (
            "plays-exiled-land-as-land-drop",
            scenario(
                vec![dracosaur(), top(Bear), top(Forest)],
                then(vec![play(2)]),
            ),
            vec!["permission.play-land", "zone.exile"],
        ),
        (
            "second-exiled-land-needs-another-land-drop",
            scenario(
                vec![dracosaur(), top(Forest), top(Forest)],
                then(vec![play(1), play(2)]),
            ),
            vec!["permission.play-land", "rule.land-drop"],
        ),
        (
            "exiled-land-uses-the-turns-land-drop",
            scenario(
                vec![dracosaur(), card(Forest, 0, Hand), top(Bear), top(Forest)],
                then(vec![play(1), play(3)]),
            ),
            vec!["rule.land-drop"],
        ),
        (
            "casts-exiled-creature-paying-its-cost",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                then(vec![mana(ColoredMana::Green, 2), cast(2), ResolveAll]),
            ),
            vec!["permission.cast", "cost.paid"],
        ),
        (
            "exiled-creature-still-costs-mana",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                then(vec![mana(ColoredMana::Green, 1), cast(2)]),
            ),
            vec!["cost.paid"],
        ),
        (
            "exiled-instant-fails-closed",
            scenario(
                vec![dracosaur(), top(Forest), top(Instant)],
                then(vec![UdStep::CastInstant {
                    index: 2,
                    player: 0,
                }]),
            ),
            vec!["permission.cast", "fail-closed.instant"],
        ),
        (
            "opponent-cannot-cast-exiled-card",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                then(vec![
                    UdStep::AddMana {
                        player: 1,
                        color: ColoredMana::Green,
                        amount: 2,
                    },
                    UdStep::Cast {
                        index: 2,
                        player: 1,
                    },
                ]),
            ),
            vec!["permission.controller"],
        ),
        (
            "permission-ends-with-the-turn",
            scenario(
                vec![dracosaur(), top(Bear), top(Forest)],
                then(vec![EndTurn, EndTurn, play(2)]),
            ),
            vec!["duration.this-turn", "zone.exile"],
        ),
        (
            "unplayed-cards-stay-exiled",
            scenario(
                vec![dracosaur(), top(Bear), top(Forest)],
                then(vec![EndTurn]),
            ),
            vec!["duration.this-turn", "zone.exile"],
        ),
        (
            "card-that-left-exile-loses-permission",
            scenario(
                vec![dracosaur(), top(Bear), top(Forest)],
                then(vec![Reexile(2), play(2)]),
            ),
            vec!["permission.object"],
        ),
        (
            "library-card-not-exiled-cannot-be-played",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear), top(Bear)],
                then(vec![play(1)]),
            ),
            vec!["quantity.two", "permission.play-land"],
        ),
        (
            "opponents-upkeep-does-not-trigger",
            scenario(
                vec![dracosaur(), top(Forest), card(Bear, 1, Library)],
                vec![EndTurn, Upkeep],
            ),
            vec!["trigger.your-upkeep"],
        ),
        (
            "opponents-dracosaur-exiles-their-library",
            scenario(
                vec![
                    card(UnderTest, 1, Battlefield),
                    top(Forest),
                    card(Bear, 1, Library),
                ],
                vec![EndTurn, Upkeep, Resolve],
            ),
            vec!["trigger.your-upkeep", "effect.exile-top"],
        ),
        (
            "abilities-removed-does-not-trigger",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                vec![RemoveAbilities(0), Upkeep],
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "dracosaur-in-hand-does-not-trigger",
            scenario(
                vec![card(UnderTest, 0, Hand), top(Forest), top(Bear)],
                vec![Upkeep],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "resolves-after-dracosaur-left",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                vec![Upkeep, Exile(0), Resolve],
            ),
            vec!["effect.exile-top", "token.dinosaur", "token.treasure"],
        ),
        (
            "two-dracosaurs-exile-four",
            scenario(
                vec![
                    dracosaur(),
                    dracosaur(),
                    top(Forest),
                    top(Bear),
                    top(Forest),
                    top(Rock),
                ],
                vec![Upkeep, ResolveAll],
            ),
            vec!["trigger.upkeep", "quantity.two"],
        ),
        (
            "tapped-dracosaur-still-triggers",
            scenario(
                vec![dracosaur(), top(Forest), top(Bear)],
                vec![Tap(0), Upkeep, Resolve],
            ),
            vec!["trigger.upkeep", "condition.none"],
        ),
        (
            "dracosaur-is-a-5-5",
            probed(scenario(vec![dracosaur()], vec![]), UdProbe::World(0)),
            vec!["pt"],
        ),
    ]
}

fn portal_cases() -> Vec<Case> {
    use UdRole::*;
    use UdStep::*;
    use UdZone::*;
    let portal = || card(UnderTest, 0, Battlefield);
    let board = || {
        vec![
            portal(),
            card(Bear, 0, Battlefield),
            card(Bear, 1, Battlefield),
            card(Forest, 0, Battlefield),
            card(Rock, 1, Battlefield),
            card(Forest, 0, Library),
            card(Forest, 0, Library),
        ]
    };
    let vote = |votes: Vec<bool>| vec![Upkeep, Votes(votes)];
    vec![
        (
            "trigger-uses-stack",
            scenario(board(), vec![Upkeep]),
            vec!["trigger.upkeep", "stack"],
        ),
        (
            "resolving-without-votes-fails-closed",
            scenario(board(), vec![Upkeep, Resolve]),
            vec!["choice.vote"],
        ),
        (
            "unanimous-homage-draws",
            scenario(board(), vote(vec![false, false])),
            vec!["vote.homage", "effect.draw"],
        ),
        (
            "unanimous-carnage-wipes-nonland-permanents",
            scenario(board(), vote(vec![true, true])),
            vec![
                "vote.carnage",
                "effect.sacrifice-source",
                "effect.destroy-nonland",
                "filter.nonland",
            ],
        ),
        (
            "tie-carnage-first-draws",
            scenario(board(), vote(vec![true, false])),
            vec!["vote.tie", "effect.draw"],
        ),
        (
            "tie-homage-first-draws",
            scenario(board(), vote(vec![false, true])),
            vec!["vote.tie", "effect.draw"],
        ),
        (
            "too-few-votes-fail-closed",
            scenario(board(), vote(vec![true])),
            vec!["choice.vote", "vote.each-player"],
        ),
        (
            "too-many-votes-fail-closed",
            scenario(board(), vote(vec![true, true, true])),
            vec!["choice.vote", "vote.each-player"],
        ),
        (
            "four-players-three-carnage-wipe",
            with_players(scenario(board(), vote(vec![true, true, true, false])), 4),
            vec!["vote.carnage", "vote.each-player", "multiplayer"],
        ),
        (
            "four-players-two-two-tie-draws",
            with_players(scenario(board(), vote(vec![true, false, true, false])), 4),
            vec!["vote.tie", "multiplayer"],
        ),
        (
            "four-players-homage-majority-draws",
            with_players(scenario(board(), vote(vec![true, false, false, false])), 4),
            vec!["vote.homage", "multiplayer"],
        ),
        (
            "eliminated-player-does-not-vote",
            with_players(
                scenario(
                    board(),
                    vec![Eliminate(2), Upkeep, Votes(vec![true, true, false])],
                ),
                4,
            ),
            vec!["vote.each-player", "multiplayer"],
        ),
        (
            "eliminated-player-vote-rejected",
            with_players(
                scenario(
                    board(),
                    vec![Eliminate(2), Upkeep, Votes(vec![true, true, false, false])],
                ),
                4,
            ),
            vec!["vote.each-player", "choice.vote"],
        ),
        (
            "opponents-portal-votes-start-with-its-controller",
            with_players(
                scenario(
                    vec![
                        card(UnderTest, 1, Battlefield),
                        card(Bear, 0, Battlefield),
                        card(Forest, 1, Library),
                    ],
                    vec![EndTurn, Upkeep, Votes(vec![true, true, false])],
                ),
                3,
            ),
            vec!["vote.order", "vote.carnage"],
        ),
        (
            "indestructible-survives-carnage",
            scenario(
                vec![
                    portal(),
                    card(Indestructible, 0, Battlefield),
                    card(Bear, 1, Battlefield),
                ],
                vote(vec![true, true]),
            ),
            vec!["effect.destroy-nonland", "keyword.indestructible"],
        ),
        (
            "portal-gone-before-resolution-still-wipes",
            scenario(board(), vec![Upkeep, Exile(0), Votes(vec![true, true])]),
            vec!["effect.sacrifice-source", "effect.destroy-nonland"],
        ),
        (
            "unsacrificeable-portal-is-destroyed",
            scenario(
                board(),
                vec![ProhibitSacrifice(0), Upkeep, Votes(vec![true, true])],
            ),
            vec!["effect.sacrifice-source", "effect.destroy-nonland"],
        ),
        (
            "commander-on-battlefield-fails-closed",
            scenario(
                vec![portal(), card(Commander, 1, Battlefield)],
                vote(vec![true, true]),
            ),
            vec!["fail-closed.commander"],
        ),
        (
            "homage-with-empty-library-attempts-a-draw",
            scenario(vec![portal()], vote(vec![false, false])),
            vec!["effect.draw", "rule.empty-library"],
        ),
        (
            "opponents-upkeep-does-not-trigger",
            scenario(board(), vec![EndTurn, Upkeep]),
            vec!["trigger.your-upkeep"],
        ),
        (
            "abilities-removed-does-not-trigger",
            scenario(board(), vec![RemoveAbilities(0), Upkeep]),
            vec!["effect.ability-removal"],
        ),
        (
            "portal-in-hand-does-not-trigger",
            scenario(
                vec![card(UnderTest, 0, Hand), card(Forest, 0, Library)],
                vec![Upkeep],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "tapped-portal-still-votes",
            scenario(board(), vec![Tap(0), Upkeep, Votes(vec![false, false])]),
            vec!["trigger.upkeep", "condition.none"],
        ),
        (
            "two-portals-vote-twice",
            scenario(
                vec![
                    portal(),
                    portal(),
                    card(Forest, 0, Library),
                    card(Forest, 0, Library),
                ],
                vec![Upkeep, Votes(vec![false, false]), Votes(vec![false, false])],
            ),
            vec!["trigger.upkeep", "effect.draw"],
        ),
    ]
}

fn sun_cases() -> Vec<Case> {
    use UdRole::*;
    use UdStep::*;
    use UdZone::*;
    let sun = || card(UnderTest, 0, Battlefield);
    let library = |count: usize| {
        (0..count)
            .map(|_| card(Forest, 0, Library))
            .collect::<Vec<_>>()
    };
    let world = |mut cards: Vec<UdCard>, count: usize| {
        cards.extend(library(count));
        cards
    };
    vec![
        (
            "draw-step-trigger-uses-stack",
            scenario(world(vec![sun()], 3), vec![DrawStep]),
            vec!["trigger.draw-step", "stack", "rule.normal-draw"],
        ),
        (
            "draw-step-draws-an-additional-card",
            scenario(world(vec![sun()], 3), vec![DrawStep, Resolve]),
            vec!["trigger.draw-step", "effect.draw", "quantity.one"],
        ),
        (
            "additional-draw-from-empty-library",
            scenario(world(vec![sun()], 1), vec![DrawStep, Resolve]),
            vec!["rule.empty-library", "effect.draw"],
        ),
        (
            "opponents-draw-step-does-not-trigger",
            scenario(
                world(vec![sun(), card(Forest, 1, Library)], 2),
                vec![EndTurn, DrawStep],
            ),
            vec!["trigger.your-draw-step"],
        ),
        (
            "opponents-sun-draws-them-an-additional-card",
            scenario(
                vec![
                    card(UnderTest, 1, Battlefield),
                    card(Forest, 1, Library),
                    card(Forest, 1, Library),
                    card(Forest, 0, Library),
                ],
                vec![EndTurn, DrawStep, Resolve],
            ),
            vec!["trigger.your-draw-step", "effect.draw"],
        ),
        (
            "abilities-removed-does-not-trigger",
            scenario(world(vec![sun()], 3), vec![RemoveAbilities(0), DrawStep]),
            vec!["effect.ability-removal"],
        ),
        (
            "sun-in-hand-does-not-trigger",
            scenario(world(vec![card(UnderTest, 0, Hand)], 3), vec![DrawStep]),
            vec!["zone.battlefield"],
        ),
        (
            "tapped-sun-still-draws",
            scenario(world(vec![sun()], 3), vec![Tap(0), DrawStep, Resolve]),
            vec!["trigger.draw-step", "condition.none"],
        ),
        (
            "upkeep-does-not-trigger",
            scenario(world(vec![sun()], 3), vec![Upkeep]),
            vec!["trigger.draw-step"],
        ),
        (
            "own-creature-gets-plus-one",
            probed(
                scenario(vec![sun(), card(Bear, 0, Battlefield)], vec![]),
                UdProbe::World(1),
            ),
            vec!["effect.pt", "filter.creature", "filter.controller"],
        ),
        (
            "opponents-creature-gets-nothing",
            probed(
                scenario(vec![sun(), card(Bear, 1, Battlefield)], vec![]),
                UdProbe::World(1),
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-sun-boosts-their-creature",
            probed(
                scenario(
                    vec![card(UnderTest, 1, Battlefield), card(Bear, 1, Battlefield)],
                    vec![],
                ),
                UdProbe::World(1),
            ),
            vec!["filter.controller", "effect.pt"],
        ),
        (
            "noncreature-gets-nothing",
            probed(
                scenario(vec![sun(), card(Rock, 0, Battlefield)], vec![]),
                UdProbe::World(1),
            ),
            vec!["filter.creature"],
        ),
        (
            "sun-itself-is-not-boosted",
            probed(scenario(vec![sun()], vec![]), UdProbe::World(0)),
            vec!["filter.creature"],
        ),
        (
            "creature-entering-later-gets-boost",
            probed(
                scenario(vec![sun(), card(Bear, 0, Hand)], vec![Put(1)]),
                UdProbe::World(1),
            ),
            vec!["effect.pt", "duration.source"],
        ),
        (
            "boost-ends-when-sun-leaves",
            probed(
                scenario(vec![sun(), card(Bear, 0, Battlefield)], vec![Exile(0)]),
                UdProbe::World(1),
            ),
            vec!["duration.source"],
        ),
        (
            "boost-ends-when-abilities-removed",
            probed(
                scenario(
                    vec![sun(), card(Bear, 0, Battlefield)],
                    vec![RemoveAbilities(0)],
                ),
                UdProbe::World(1),
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "sun-in-hand-boosts-nothing",
            probed(
                scenario(
                    vec![card(UnderTest, 0, Hand), card(Bear, 0, Battlefield)],
                    vec![],
                ),
                UdProbe::World(1),
            ),
            vec!["duration.source"],
        ),
        (
            "creature-spell-costs-one-less",
            scenario(
                vec![sun(), card(Bear, 0, Hand)],
                vec![mana(ColoredMana::Green, 1), cast(1), ResolveAll],
            ),
            vec!["cost.reduction", "cost.generic"],
        ),
        (
            "artifact-spell-costs-one-less",
            scenario(
                vec![sun(), card(Rock, 0, Hand)],
                vec![mana(ColoredMana::Green, 1), cast(1)],
            ),
            vec!["cost.reduction", "filter.every-spell"],
        ),
        (
            "colored-cost-is-not-reduced",
            scenario(
                vec![sun(), card(Elf, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 1), cast(1)],
            ),
            vec!["cost.generic"],
        ),
        (
            "opponents-spell-is-not-reduced",
            scenario(
                vec![sun(), card(Bear, 1, Hand)],
                vec![
                    EndTurn,
                    UdStep::AddMana {
                        player: 1,
                        color: ColoredMana::Green,
                        amount: 1,
                    },
                    UdStep::Cast {
                        index: 1,
                        player: 1,
                    },
                ],
            ),
            vec!["filter.controller", "cost.reduction"],
        ),
        (
            "boosted-creature-cast-with-reduction",
            probed(
                scenario(
                    vec![sun(), card(Bear, 0, Hand)],
                    vec![mana(ColoredMana::Green, 1), cast(1), ResolveAll],
                ),
                UdProbe::World(1),
            ),
            vec!["cost.reduction", "effect.pt"],
        ),
    ]
}

/// Sylvan Library cases. World 0 is Sylvan Library on A's battlefield; A's library (bottom to
/// top) is Rock (1), Elf (2), Bear (3), Forest (4), so the draw step's normal draw takes the
/// Forest and the two additional draws take the Bear, then the Elf. A's hand holds Quick Study
/// (5), not drawn this turn.
fn library_cases() -> Vec<Case> {
    use UdRole::*;
    use UdStep::*;
    use UdZone::*;
    let world = || {
        vec![
            card(UnderTest, 0, Battlefield),
            card(Rock, 0, Library),
            card(Elf, 0, Library),
            card(Bear, 0, Library),
            card(Forest, 0, Library),
            card(Instant, 0, Hand),
        ]
    };
    let sylvan = |draw: bool, chosen: &[(usize, bool)]| Sylvan {
        draw,
        chosen: chosen.to_vec(),
    };
    vec![
        (
            "draw-step-trigger-uses-stack",
            scenario(world(), vec![DrawStep]),
            vec!["trigger.draw-step", "stack", "rule.normal-draw"],
        ),
        (
            "declining-draws-nothing-more",
            scenario(world(), vec![DrawStep, sylvan(false, &[])]),
            vec!["choice.may", "effect.draw"],
        ),
        (
            "declining-with-chosen-cards-is-illegal",
            scenario(world(), vec![DrawStep, sylvan(false, &[(4, true)])]),
            vec!["choice.may", "choice.validation"],
        ),
        (
            "draw-two-put-both-back",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(3, false), (2, false)])],
            ),
            vec!["effect.draw", "quantity.two", "zone.library-top"],
        ),
        (
            "draw-two-pay-for-both",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(3, true), (2, true)])],
            ),
            vec!["effect.draw", "cost.life", "quantity.four"],
        ),
        (
            "pay-for-one-put-one-back",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(3, true), (2, false)])],
            ),
            vec!["cost.life", "zone.library-top"],
        ),
        (
            "the-normal-draw-can-be-chosen",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(4, false), (3, false)])],
            ),
            vec!["rule.drawn-this-turn", "zone.library-top"],
        ),
        (
            "put-back-order-last-ends-on-top",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(2, false), (3, false)])],
            ),
            vec!["zone.library-top", "choice.order"],
        ),
        (
            "card-not-drawn-this-turn-cannot-be-chosen",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(5, false), (3, false)])],
            ),
            vec!["rule.drawn-this-turn", "choice.validation"],
        ),
        (
            "choosing-one-of-three-is-illegal",
            scenario(world(), vec![DrawStep, sylvan(true, &[(3, false)])]),
            vec!["quantity.two", "choice.validation"],
        ),
        (
            "choosing-three-is-illegal",
            scenario(
                world(),
                vec![
                    DrawStep,
                    sylvan(true, &[(4, false), (3, false), (2, false)]),
                ],
            ),
            vec!["quantity.two", "choice.validation"],
        ),
        (
            "the-same-card-twice-is-illegal",
            scenario(
                world(),
                vec![DrawStep, sylvan(true, &[(3, false), (3, true)])],
            ),
            vec!["choice.validation"],
        ),
        (
            "no-answer-fails-closed",
            scenario(world(), vec![DrawStep, Resolve]),
            vec!["choice.missing"],
        ),
        (
            "two-card-library-draws-one-more",
            scenario(
                vec![
                    card(UnderTest, 0, Battlefield),
                    card(Elf, 0, Library),
                    card(Forest, 0, Library),
                ],
                vec![DrawStep, sylvan(true, &[(2, false), (1, true)])],
            ),
            vec!["rule.empty-library", "effect.draw"],
        ),
        (
            "one-card-library-chooses-only-one",
            scenario(
                vec![card(UnderTest, 0, Battlefield), card(Forest, 0, Library)],
                vec![DrawStep, sylvan(true, &[(1, false)])],
            ),
            vec!["rule.empty-library", "quantity.min"],
        ),
        (
            "too-little-life-cannot-pay",
            scenario(
                world(),
                vec![
                    SetLife { player: 0, life: 3 },
                    DrawStep,
                    sylvan(true, &[(3, true), (2, false)]),
                ],
            ),
            vec!["cost.life", "rule.cannot-pay"],
        ),
        (
            "exactly-four-life-pays-once",
            scenario(
                world(),
                vec![
                    SetLife { player: 0, life: 4 },
                    DrawStep,
                    sylvan(true, &[(3, true), (2, false)]),
                ],
            ),
            vec!["cost.life", "quantity.four"],
        ),
        (
            "four-life-cannot-pay-twice",
            scenario(
                world(),
                vec![
                    SetLife { player: 0, life: 4 },
                    DrawStep,
                    sylvan(true, &[(3, true), (2, true)]),
                ],
            ),
            vec!["cost.life", "rule.cannot-pay"],
        ),
        (
            "cards-drawn-last-turn-are-not-drawn-this-turn",
            scenario(
                vec![
                    card(UnderTest, 0, Battlefield),
                    card(Rock, 0, Library),
                    card(Elf, 0, Library),
                    card(Bear, 0, Library),
                    card(Forest, 0, Library),
                    card(Forest, 1, Library),
                ],
                vec![
                    DrawStep,
                    sylvan(false, &[]),
                    EndTurn,
                    EndTurn,
                    DrawStep,
                    sylvan(true, &[(4, false), (3, false)]),
                ],
            ),
            vec!["rule.drawn-this-turn", "rule.turn-reset"],
        ),
        (
            "opponents-draw-step-does-not-trigger",
            scenario(
                {
                    let mut cards = world();
                    cards.push(card(Forest, 1, Library));
                    cards
                },
                vec![EndTurn, DrawStep],
            ),
            vec!["trigger.your-draw-step"],
        ),
        (
            "abilities-removed-does-not-trigger",
            scenario(world(), vec![RemoveAbilities(0), DrawStep]),
            vec!["effect.ability-removal"],
        ),
        (
            "tapped-library-still-triggers",
            scenario(world(), vec![Tap(0), DrawStep]),
            vec!["trigger.draw-step", "state.tapped"],
        ),
        (
            "library-in-hand-does-not-trigger",
            scenario(
                vec![
                    card(UnderTest, 0, Hand),
                    card(Elf, 0, Library),
                    card(Forest, 0, Library),
                ],
                vec![DrawStep],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "scry-style-answer-is-unexpected-elsewhere",
            scenario(world(), vec![sylvan(true, &[])]),
            vec!["choice.unexpected"],
        ),
    ]
}

/// Scenarios for the card, `Some(vec![])` if it has no family part, or `None` if it has an
/// unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Dracosaur => ("bonehoard-dracosaur", dracosaur_cases()),
        Shape::Portal => ("coercive-portal", portal_cases()),
        Shape::Sun => ("the-immortal-sun", sun_cases()),
        Shape::Library => ("sylvan-library", library_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::UpkeepDraw { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn add_mana(
    state: &mut GameState,
    player: usize,
    color: ColoredMana,
    amount: u8,
) -> Result<(), EngineError> {
    *state.players[player].mana.entry(color).or_default() += amount;
    let shared = match color {
        ColoredMana::White => game::Mana::White,
        ColoredMana::Blue => game::Mana::Blue,
        ColoredMana::Black => game::Mana::Black,
        ColoredMana::Red => game::Mana::Red,
        ColoredMana::Green => game::Mana::Green,
        ColoredMana::Colorless => game::Mana::Colorless,
    };
    state
        .game
        .player_mut(game::PlayerId::new(player as u32))
        .map_err(EngineError::Game)?
        .add_mana(shared, u32::from(amount))
        .map_err(EngineError::Game)
}

/// Upper bound on stack objects resolved per `ResolveAll`.
const MAX_RESOLUTIONS: usize = 16;

fn set_step(
    state: &mut GameState,
    phase: game::Phase,
    step: game::Step,
) -> Result<(), EngineError> {
    state.game.turn.phase = phase;
    state.game.turn.step = step;
    state.sync_zone_counts()
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &UdScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            UdZone::Battlefield => game::Zone::Battlefield,
            UdZone::Hand => game::Zone::Hand(player(entry.owner)),
            UdZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(
            definition,
            entry.owner,
            zone,
            entry.role == UdRole::Commander,
        )?;
        if entry.zone == UdZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
    for step in &case.steps {
        let error = match step {
            UdStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            UdStep::Upkeep => {
                set_step(state, game::Phase::Beginning, game::Step::Upkeep)?;
                state.begin_step(TriggerEvent::Upkeep).err()
            }
            UdStep::DrawStep => {
                set_step(state, game::Phase::Beginning, game::Step::Draw)?;
                state.begin_draw_step().err()
            }
            UdStep::Main => {
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                None
            }
            UdStep::Resolve => state.resolve_top(None).err(),
            UdStep::ResolveAll => {
                let mut error = None;
                for _ in 0..MAX_RESOLUTIONS {
                    if state.stack.is_empty() {
                        break;
                    }
                    if let Err(failure) = state.resolve_top(None) {
                        error = Some(failure);
                        break;
                    }
                }
                error
            }
            UdStep::Votes(votes) => state.resolve_top_with_votes(votes).err(),
            UdStep::PlayLand { index, player } => state
                .play_land(world[*index], *player, game::EntryChoice::FirstLegal)
                .err(),
            UdStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            UdStep::CastInstant { index, player } => state.cast_spell(world[*index], *player).err(),
            UdStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            UdStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            UdStep::Reexile(index) => {
                let owner = player(case.world[*index].owner);
                state
                    .game
                    .move_card(world[*index], game::Zone::Graveyard(owner))
                    .map_err(EngineError::Game)?;
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            UdStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            UdStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            UdStep::ProhibitSacrifice(index) => {
                state.game.prohibited_sacrifices.insert(world[*index]);
                None
            }
            UdStep::Eliminate(index) => {
                state
                    .game
                    .player_mut(player(*index))
                    .map_err(EngineError::Game)?
                    .eliminated = true;
                None
            }
            UdStep::Sylvan { draw, chosen } => state
                .resolve_top_with_sylvan_library_choice(crate::engine::SylvanLibraryChoice {
                    draw: *draw,
                    chosen: chosen
                        .iter()
                        .map(|(index, pay)| (world[*index], *pay))
                        .collect(),
                })
                .err(),
            UdStep::SetLife { player, life } => {
                state.players[*player].life = *life;
                state
                    .game
                    .player_mut(game::PlayerId::new(*player as u32))
                    .map_err(EngineError::Game)?
                    .life = *life;
                None
            }
            UdStep::EndTurn => {
                state.end_turn();
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                None
            }
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

fn probe_id(state: &GameState, world: &[game::CardInstanceId], probe: UdProbe) -> Option<ObjectId> {
    let card = match probe {
        UdProbe::World(index) => *world.get(index)?,
        UdProbe::Token(index) => *state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .filter(|card| !world.contains(card))
            .nth(index)?,
    };
    state.registered_permanents.get(&card).copied()
}

pub(super) fn execute(card: &CardDefinition, case: &UdScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let characteristics = case
                .probe
                .and_then(|probe| probe_id(&state, &world, probe))
                .and_then(|id| {
                    state
                        .characteristics_for(&state.registered_sources(), id)
                        .ok()
                });
            snapshot(&state, error, characteristics.as_ref())
        }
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
    use crate::ir::TriggerScope;
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn dracosaur() -> CardDefinition {
        crate::generated::bonehoard_dracosaur::definition().clone()
    }

    fn portal() -> CardDefinition {
        crate::generated::coercive_portal::definition().clone()
    }

    fn library() -> CardDefinition {
        crate::generated::sylvan_library::definition().clone()
    }

    #[test]
    fn sylvan_library_draws_two_then_pays_life_or_puts_back() {
        let card = library();
        let scenarios = generate_scenarios(&card);
        let family = "sylvan-library";
        let a = gp(0);
        // (id, error, stack depth, A's hand size, A's life, A's library top-first world indices)
        type Expected = (
            &'static str,
            Option<&'static str>,
            usize,
            usize,
            i32,
            Vec<usize>,
        );
        let cases: Vec<Expected> = vec![
            (
                "draw-step-trigger-uses-stack",
                None,
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "declining-draws-nothing-more",
                None,
                0,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "declining-with-chosen-cards-is-illegal",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            ("draw-two-put-both-back", None, 0, 2, 40, vec![2, 3, 1]),
            ("draw-two-pay-for-both", None, 0, 4, 32, vec![1]),
            ("pay-for-one-put-one-back", None, 0, 3, 36, vec![2, 1]),
            (
                "the-normal-draw-can-be-chosen",
                None,
                0,
                2,
                40,
                vec![3, 4, 1],
            ),
            (
                "put-back-order-last-ends-on-top",
                None,
                0,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "card-not-drawn-this-turn-cannot-be-chosen",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "choosing-one-of-three-is-illegal",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "choosing-three-is-illegal",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "the-same-card-twice-is-illegal",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "no-answer-fails-closed",
                Some("MissingSylvanLibraryChoice"),
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            ("two-card-library-draws-one-more", None, 0, 1, 36, vec![2]),
            ("one-card-library-chooses-only-one", None, 0, 0, 40, vec![1]),
            (
                "too-little-life-cannot-pay",
                Some("CannotPayLife"),
                1,
                2,
                3,
                vec![3, 2, 1],
            ),
            ("exactly-four-life-pays-once", None, 0, 3, 0, vec![2, 1]),
            (
                "four-life-cannot-pay-twice",
                Some("CannotPayLife"),
                1,
                2,
                4,
                vec![3, 2, 1],
            ),
            (
                "cards-drawn-last-turn-are-not-drawn-this-turn",
                Some("IllegalSelection"),
                1,
                2,
                40,
                vec![2, 1],
            ),
            (
                "opponents-draw-step-does-not-trigger",
                None,
                0,
                1,
                40,
                vec![4, 3, 2, 1],
            ),
            (
                "abilities-removed-does-not-trigger",
                None,
                0,
                2,
                40,
                vec![3, 2, 1],
            ),
            (
                "tapped-library-still-triggers",
                None,
                1,
                2,
                40,
                vec![3, 2, 1],
            ),
            ("library-in-hand-does-not-trigger", None, 0, 2, 40, vec![1]),
            (
                "scry-style-answer-is-unexpected-elsewhere",
                Some("EmptyStack"),
                0,
                1,
                40,
                vec![4, 3, 2, 1],
            ),
        ];
        assert_eq!(cases.len(), 24);
        for (id, error, stack, hand, life, library) in cases {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(
                played.error.as_ref().map(|error| format!("{error:?}")),
                error.map(str::to_owned),
                "{id}"
            );
            assert_eq!(played.state.stack.len(), stack, "{id}");
            assert_eq!(
                played.state.game.cards_in(game::Zone::Hand(a)).len(),
                hand,
                "{id}"
            );
            assert_eq!(played.state.players[0].life, life, "{id}");
            let top_first: Vec<usize> = played
                .state
                .game
                .cards_in(game::Zone::Library(a))
                .iter()
                .rev()
                .map(|card| played.world.iter().position(|id| id == card).unwrap())
                .collect();
            assert_eq!(top_first, library, "{id}");
        }
    }

    fn sun() -> CardDefinition {
        crate::generated::the_immortal_sun::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], family: &str, id: &str) -> &'a UdScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::UpkeepDraw { case } = &scenario.action else {
            panic!("{id} is not an upkeep/draw scenario");
        };
        case
    }

    struct Played {
        state: GameState,
        error: Option<EngineError>,
        world: Vec<game::CardInstanceId>,
    }

    impl Played {
        fn zone(&self, index: usize) -> game::Zone {
            self.state.game.zone_of(self.world[index]).unwrap()
        }

        fn tokens(&self) -> Vec<String> {
            self.state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .filter(|card| !self.world.contains(card))
                .map(|card| self.state.definitions[card].name.clone())
                .collect()
        }
    }

    fn play_case(card: &CardDefinition, case: &UdScenario) -> Played {
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn gp(index: u32) -> game::PlayerId {
        game::PlayerId::new(index)
    }

    #[test]
    fn dracosaur_exiles_the_top_two_and_makes_one_token_per_kind() {
        let card = dracosaur();
        let scenarios = generate_scenarios(&card);
        let family = "bonehoard-dracosaur";
        let dinosaur = || "Dinosaur Token".to_owned();
        let treasure = || "Treasure Token".to_owned();
        for (id, tokens, exiled) in [
            (
                "land-and-nonland-make-both-tokens",
                vec![dinosaur(), treasure()],
                2,
            ),
            ("two-lands-make-one-dinosaur", vec![dinosaur()], 2),
            ("two-nonlands-make-one-treasure", vec![treasure()], 2),
            ("exiles-only-the-top-two", vec![dinosaur()], 2),
            ("one-card-library-exiles-one", vec![dinosaur()], 1),
            ("empty-library-does-nothing", vec![], 0),
            (
                "resolves-after-dracosaur-left",
                vec![dinosaur(), treasure()],
                3,
            ),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens(), tokens, "{id}");
            assert_eq!(
                played.state.game.cards_in(game::Zone::Exile).len(),
                exiled,
                "{id}"
            );
            assert!(played.state.stack.is_empty(), "{id}");
        }
        // The bottom card of a three-card library stays.
        let played = play_case(
            &card,
            case_of(&scenarios, family, "exiles-only-the-top-two"),
        );
        assert_eq!(played.zone(1), game::Zone::Library(gp(0)));
        assert_eq!(played.zone(2), game::Zone::Exile);
        assert_eq!(played.zone(3), game::Zone::Exile);
        // The Dinosaur token is a red 3/1 Dinosaur.
        let dinosaur_scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-dinosaur-token-is-a-red-3-1"))
            .unwrap();
        assert_eq!(dinosaur_scenario.expected.permanent_power, Some(3));
        assert_eq!(dinosaur_scenario.expected.permanent_toughness, Some(1));
        let played = play_case(
            &card,
            case_of(&scenarios, family, "two-dracosaurs-exile-four"),
        );
        assert_eq!(played.error, None);
        assert_eq!(played.state.game.cards_in(game::Zone::Exile).len(), 4);
        assert_eq!(played.tokens().len(), 4);
    }

    #[test]
    fn dracosaur_lets_only_its_controller_play_the_exiled_cards_this_turn() {
        let card = dracosaur();
        let scenarios = generate_scenarios(&card);
        let family = "bonehoard-dracosaur";
        let played = play_case(
            &card,
            case_of(&scenarios, family, "plays-exiled-land-as-land-drop"),
        );
        assert_eq!(played.error, None);
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        assert_eq!(played.zone(1), game::Zone::Exile);
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "second-exiled-land-needs-another-land-drop",
            ),
        );
        assert!(matches!(played.error, Some(EngineError::Game(_))));
        assert_eq!(played.zone(2), game::Zone::Exile);
        let played = play_case(
            &card,
            case_of(&scenarios, family, "exiled-land-uses-the-turns-land-drop"),
        );
        assert!(matches!(played.error, Some(EngineError::Game(_))));
        assert_eq!(played.zone(1), game::Zone::Battlefield);
        assert_eq!(played.zone(3), game::Zone::Exile);
        let played = play_case(
            &card,
            case_of(&scenarios, family, "casts-exiled-creature-paying-its-cost"),
        );
        assert_eq!(played.error, None);
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        assert!(played.state.players[0].mana.is_empty());
        for (id, error, index, zone) in [
            (
                "exiled-creature-still-costs-mana",
                EngineError::CannotPayMana,
                2,
                game::Zone::Exile,
            ),
            (
                "exiled-instant-fails-closed",
                EngineError::UnsupportedPlayFromExile,
                2,
                game::Zone::Exile,
            ),
            (
                "opponent-cannot-cast-exiled-card",
                EngineError::IllegalSelection,
                2,
                game::Zone::Exile,
            ),
            (
                "card-that-left-exile-loses-permission",
                EngineError::Game(crate::game::GameError::InvariantViolation(
                    "illegal land play timing, controller, zone, or card type".into(),
                )),
                2,
                game::Zone::Exile,
            ),
            (
                "permission-ends-with-the-turn",
                EngineError::Game(crate::game::GameError::InvariantViolation(
                    "illegal land play timing, controller, zone, or card type".into(),
                )),
                2,
                game::Zone::Exile,
            ),
            (
                "library-card-not-exiled-cannot-be-played",
                EngineError::Game(crate::game::GameError::InvariantViolation(
                    "illegal land play timing, controller, zone, or card type".into(),
                )),
                1,
                game::Zone::Library(gp(0)),
            ),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, Some(error), "{id}");
            assert_eq!(played.zone(index), zone, "{id}");
        }
        for (id, stack) in [
            ("trigger-uses-stack", 1),
            ("opponents-upkeep-does-not-trigger", 0),
            ("abilities-removed-does-not-trigger", 0),
            ("dracosaur-in-hand-does-not-trigger", 0),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.state.stack.len(), stack, "{id}");
        }
        // The opponent's Dracosaur exiles from their own library and gives them the tokens.
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "opponents-dracosaur-exiles-their-library",
            ),
        );
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Library(gp(0)));
        assert_eq!(played.zone(2), game::Zone::Exile);
        assert_eq!(played.tokens(), vec!["Treasure Token".to_owned()]);
    }

    #[test]
    fn portal_votes_carnage_only_with_strictly_more_votes() {
        let card = portal();
        let scenarios = generate_scenarios(&card);
        let family = "coercive-portal";
        for (id, error, hand, portal_zone, bears_alive) in [
            (
                "unanimous-homage-draws",
                None,
                1,
                game::Zone::Battlefield,
                true,
            ),
            (
                "unanimous-carnage-wipes-nonland-permanents",
                None,
                0,
                game::Zone::Graveyard(gp(0)),
                false,
            ),
            (
                "tie-carnage-first-draws",
                None,
                1,
                game::Zone::Battlefield,
                true,
            ),
            (
                "tie-homage-first-draws",
                None,
                1,
                game::Zone::Battlefield,
                true,
            ),
            (
                "four-players-three-carnage-wipe",
                None,
                0,
                game::Zone::Graveyard(gp(0)),
                false,
            ),
            (
                "four-players-two-two-tie-draws",
                None,
                1,
                game::Zone::Battlefield,
                true,
            ),
            (
                "four-players-homage-majority-draws",
                None,
                1,
                game::Zone::Battlefield,
                true,
            ),
            (
                "eliminated-player-does-not-vote",
                None,
                0,
                game::Zone::Graveyard(gp(0)),
                false,
            ),
            (
                "resolving-without-votes-fails-closed",
                Some(EngineError::MissingVoteChoice),
                0,
                game::Zone::Battlefield,
                true,
            ),
            (
                "too-few-votes-fail-closed",
                Some(EngineError::InvalidVoteChoice),
                0,
                game::Zone::Battlefield,
                true,
            ),
            (
                "too-many-votes-fail-closed",
                Some(EngineError::InvalidVoteChoice),
                0,
                game::Zone::Battlefield,
                true,
            ),
            (
                "eliminated-player-vote-rejected",
                Some(EngineError::InvalidVoteChoice),
                0,
                game::Zone::Battlefield,
                true,
            ),
            (
                "unsacrificeable-portal-is-destroyed",
                None,
                0,
                game::Zone::Graveyard(gp(0)),
                false,
            ),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, error, "{id}");
            assert_eq!(played.state.players[0].hand_cards, hand, "{id}");
            assert_eq!(played.zone(0), portal_zone, "{id}");
            let alive = |index| played.zone(index) == game::Zone::Battlefield;
            assert_eq!(alive(1), bears_alive, "{id}");
            assert_eq!(alive(2), bears_alive, "{id}");
            assert_eq!(alive(4), bears_alive, "{id}");
            // Lands always survive.
            assert!(alive(3), "{id}");
        }
        // The Portal is sacrificed (not destroyed) unless it can't be.
        let sacrificed = |id: &str| {
            play_case(&card, case_of(&scenarios, family, id))
                .state
                .events
                .iter()
                .any(|event| matches!(event, Event::SourceSacrificed(_)))
        };
        assert!(sacrificed("unanimous-carnage-wipes-nonland-permanents"));
        assert!(!sacrificed("unsacrificeable-portal-is-destroyed"));
        assert!(!sacrificed("portal-gone-before-resolution-still-wipes"));
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "portal-gone-before-resolution-still-wipes",
            ),
        );
        assert_eq!(played.zone(0), game::Zone::Exile);
        assert_eq!(played.zone(1), game::Zone::Graveyard(gp(0)));
        // Votes start with the Portal's controller.
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "opponents-portal-votes-start-with-its-controller",
            ),
        );
        assert_eq!(played.error, None);
        let votes: Vec<_> = played
            .state
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Voted(player, vote) => Some((*player, *vote)),
                _ => None,
            })
            .collect();
        assert_eq!(votes, vec![(1, true), (2, true), (0, false)]);
        assert_eq!(played.zone(0), game::Zone::Graveyard(gp(1)));
        assert_eq!(played.zone(1), game::Zone::Graveyard(gp(0)));
        let played = play_case(
            &card,
            case_of(&scenarios, family, "indestructible-survives-carnage"),
        );
        assert_eq!(played.zone(1), game::Zone::Battlefield);
        assert_eq!(played.zone(2), game::Zone::Graveyard(gp(1)));
        let played = play_case(
            &card,
            case_of(&scenarios, family, "commander-on-battlefield-fails-closed"),
        );
        assert_eq!(played.error, Some(EngineError::UnsupportedTarget));
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "homage-with-empty-library-attempts-a-draw",
            ),
        );
        assert!(played.state.players[0].attempted_empty_draw);
        let played = play_case(&card, case_of(&scenarios, family, "two-portals-vote-twice"));
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].hand_cards, 2);
        for id in [
            "opponents-upkeep-does-not-trigger",
            "abilities-removed-does-not-trigger",
            "portal-in-hand-does-not-trigger",
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert!(played.state.stack.is_empty(), "{id}");
        }
    }

    #[test]
    fn sun_draws_an_additional_card_reduces_spells_and_boosts_creatures() {
        let card = sun();
        let scenarios = generate_scenarios(&card);
        let family = "the-immortal-sun";
        for (id, hand, stack, empty) in [
            ("draw-step-trigger-uses-stack", 1, 1, false),
            ("draw-step-draws-an-additional-card", 2, 0, false),
            ("additional-draw-from-empty-library", 1, 0, true),
            ("opponents-draw-step-does-not-trigger", 0, 0, false),
            ("opponents-sun-draws-them-an-additional-card", 0, 0, false),
            ("abilities-removed-does-not-trigger", 1, 0, false),
            ("sun-in-hand-does-not-trigger", 2, 0, false),
            ("tapped-sun-still-draws", 2, 0, false),
            ("upkeep-does-not-trigger", 0, 0, false),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.state.players[0].hand_cards, hand, "{id}");
            assert_eq!(played.state.stack.len(), stack, "{id}");
            assert_eq!(played.state.players[0].attempted_empty_draw, empty, "{id}");
        }
        let played = play_case(
            &card,
            case_of(
                &scenarios,
                family,
                "opponents-sun-draws-them-an-additional-card",
            ),
        );
        assert_eq!(played.state.players[1].hand_cards, 2);
        for (id, size) in [
            ("own-creature-gets-plus-one", Some(3)),
            ("opponents-creature-gets-nothing", Some(2)),
            ("opponents-sun-boosts-their-creature", Some(3)),
            ("noncreature-gets-nothing", Some(0)),
            ("sun-itself-is-not-boosted", Some(0)),
            ("creature-entering-later-gets-boost", Some(3)),
            ("boost-ends-when-sun-leaves", Some(2)),
            ("boost-ends-when-abilities-removed", Some(2)),
            ("sun-in-hand-boosts-nothing", Some(2)),
            ("boosted-creature-cast-with-reduction", Some(3)),
        ] {
            let scenario = scenarios
                .iter()
                .find(|scenario| scenario.id == format!("{family}-{id}"))
                .unwrap();
            assert_eq!(scenario.expected.permanent_power, size, "{id}");
            assert_eq!(scenario.expected.permanent_toughness, size, "{id}");
        }
        for (id, error) in [
            ("creature-spell-costs-one-less", None),
            ("artifact-spell-costs-one-less", None),
            (
                "colored-cost-is-not-reduced",
                Some(EngineError::CannotPayMana),
            ),
            (
                "opponents-spell-is-not-reduced",
                Some(EngineError::CannotPayMana),
            ),
        ] {
            let played = play_case(&card, case_of(&scenarios, family, id));
            assert_eq!(played.error, error, "{id}");
        }
    }

    #[test]
    fn upkeep_draw_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in [
            (dracosaur(), 26, 12),
            (portal(), 23, 8),
            (sun(), 22, 12),
            (library(), 24, 6),
        ] {
            let scenarios = generate_scenarios(&card);
            assert!(
                scenarios.len() >= minimum_scenarios,
                "{} {}",
                card.name,
                scenarios.len()
            );
            let failures = verify_scenarios(&card, &scenarios);
            assert!(failures.is_empty(), "{failures:?}");
            let mutations = mana_permanent_mutations(&card);
            assert!(
                mutations.len() >= minimum_mutations,
                "{} {}",
                card.name,
                mutations.len()
            );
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
        let mut cards = Vec::new();
        for base in [dracosaur(), portal(), sun(), library()] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[0].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types.push(CardType::Enchantment);
            cards.push(changed);
        }
        let mut three = dracosaur();
        three.abilities[2].effects = vec![Effect::ExileTopMayPlayThisTurnCreateTokensByKind {
            count: 3,
            land_token: crate::ir::TokenDefinition::dinosaur_3_1(),
            nonland_token: crate::ir::TokenDefinition::treasure(),
        }];
        cards.push(three);
        let mut each_upkeep = portal();
        each_upkeep.abilities[0].trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer;
        cards.push(each_upkeep);
        let mut big_anthem = sun();
        big_anthem.abilities[3].effects = vec![Effect::BoostCreaturesYouControl {
            power: 2,
            toughness: 2,
        }];
        cards.push(big_anthem);
        for card in cards {
            // A card that is not exactly one of the three shapes either fails validation or
            // yields only the definition scenario.
            if card.validate().is_ok() {
                assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
            }
        }
    }
}
