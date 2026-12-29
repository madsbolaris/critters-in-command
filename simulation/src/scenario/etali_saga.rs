//! Executed scenarios for Etali, Primal Conqueror and Urza's Saga, each run in a registered
//! world (real card instances with definitions) through the engine's real paths:
//!
//! - Etali (`ir::is_etali_card`): a 7/7 trampler cast for {5}{R}{R}. When it enters, starting
//!   with its controller each player exiles cards from the top of their library until they
//!   exile a nonland card; the trigger resolves only with an explicit ordered cast list
//!   (`resolve_top_with_etali_choice`; plain resolution fails closed). Each listed card must
//!   be one of the exiled nonland cards, at most once; it is cast without paying its mana cost
//!   under Etali's controller (an opponent's card too); free casts the engine can't model
//!   (instants) fail closed; unlisted cards stay exiled. A two-faced card among the exiled
//!   cards fails closed. Its `{9}{G/P}` transform is sorcery-speed; paying Phyrexian mana is
//!   not modeled, so a timely activation fails closed (`UnsupportedPhyrexianMana`) and the
//!   back face never exists on the battlefield.
//! - Urza's Saga (`ir::is_urzas_saga_card`): as it enters (played or put) it gets a lore
//!   counter and chapter I triggers; as its controller's precombat main phase begins it gets
//!   another (chapter II, then III). Chapter I and II grant `{T}: Add {C}` and `{2},{T}:` a
//!   0/0 Construct token with +1/+1 per artifact its controller controls, for as long as the
//!   Saga stays the same object. Chapter III searches for an artifact card with mana cost
//!   exactly {0} or {1} (failing to find is legal), puts it onto the battlefield, and
//!   shuffles; once chapter III has left the stack the Saga is sacrificed.
//!
//! Library cards register in world order, so the last `Library` card of a player is on top.
//! The whole shared game, every engine event, the stack, and mana pools are snapshotted (plus
//! a probed permanent's characteristics), so each mutation is killed by executed behavior.
//! Unsupported shapes fail closed: `generate` returns `None`, which leaves only the
//! definition scenario.

use super::*;
use crate::ir::{CounterType, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EsZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EsRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest: "{T}: Add {G}."
    Forest,
    /// {1}{G} creature 2/2.
    Bear,
    /// {2} artifact.
    Rock,
    /// {0} artifact.
    ZeroRock,
    /// {1} artifact.
    OneRock,
    /// Artifact with no mana cost.
    CostlessRelic,
    /// {1} enchantment (not an artifact).
    OneCharm,
    /// {W} artifact (mana value 1, mana cost not {1}).
    WhiteRock,
    /// {U} instant: "Draw a card."
    Instant,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EsCard {
    pub role: EsRole,
    pub owner: usize,
    pub zone: EsZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EsStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Player casts world permanent `index` from hand, paying its whole cost.
    Cast { index: usize, player: usize },
    /// The owner plays world land `index` from hand as their land drop.
    PlayLand(usize),
    /// Put world card `index` onto the battlefield under its owner's control (not cast).
    Put(usize),
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the top stack object, Etali's trigger, casting world cards `cast` in order.
    Etali { cast: Vec<usize> },
    /// Resolve the top stack object, a library search, selecting world card `select` (`None`:
    /// fail to find).
    Search { select: Option<usize> },
    /// Activate ability `ability` of world permanent `index` (controller's), with an
    /// optional mana choice.
    Activate {
        index: usize,
        ability: usize,
        mana: Option<ColoredMana>,
    },
    /// Put `amount` lore counters on world permanent `index` (setup).
    Lore { index: usize, amount: u32 },
    /// The active player's precombat main phase begins (lore counters, then triggers).
    Main,
    /// The active player's upkeep (no triggers).
    Upkeep,
    /// End the turn (the next player becomes active, in their precombat main phase; the
    /// main-phase beginning is a separate `Main`).
    EndTurn,
    /// Move world card `index` to exile.
    Exile(usize),
    /// Tap world permanent `index`.
    Tap(usize),
}

/// The permanent whose characteristics are snapshotted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EsProbe {
    World(usize),
    /// The most recently created token.
    Token,
}

#[derive(Clone, Debug)]
pub struct EsScenario {
    pub players: usize,
    pub world: Vec<EsCard>,
    pub steps: Vec<EsStep>,
    pub probe: Option<EsProbe>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Etali,
    Saga,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_etali_family_part(ability) || crate::ir::is_urzas_saga_family_part(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_etali_card(card) {
        return Some(Some(Shape::Etali));
    }
    if crate::ir::is_urzas_saga_card(card) {
        return Some(Some(Shape::Saga));
    }
    if card.abilities.iter().any(owns_ability)
        || matches!(
            card.other_face.as_deref(),
            Some(crate::ir::OtherFace::TransformBack { .. })
        )
    {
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

fn role_definition(card: &CardDefinition, role: EsRole) -> CardDefinition {
    use ManaSymbol::{Generic, Green};
    let artifact = |name: &str, cost: Vec<ManaSymbol>| {
        definition_of(name, vec![CardType::Artifact], cost, 0, 0, vec![])
    };
    match role {
        EsRole::UnderTest => card.clone(),
        EsRole::Forest => {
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
            forest.supertypes = vec![crate::ir::Supertype::Basic];
            forest.subtypes = vec![crate::ir::Subtype::Forest];
            forest
        }
        EsRole::Bear => definition_of(
            "Green Bear",
            vec![CardType::Creature],
            vec![Generic(1), Green],
            2,
            2,
            vec![],
        ),
        EsRole::Rock => artifact("Colorless Trinket", vec![Generic(2)]),
        EsRole::ZeroRock => artifact("Zero Trinket", vec![Generic(0)]),
        EsRole::OneRock => artifact("One Trinket", vec![Generic(1)]),
        EsRole::CostlessRelic => artifact("Costless Relic", vec![]),
        EsRole::OneCharm => definition_of(
            "One Charm",
            vec![CardType::Enchantment],
            vec![Generic(1)],
            0,
            0,
            vec![],
        ),
        EsRole::WhiteRock => artifact("White Trinket", vec![ManaSymbol::White]),
        EsRole::Instant => definition_of(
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
    }
}

type Case = (&'static str, EsScenario, Vec<&'static str>);

/// Etali's transform ability index.
const TRANSFORM: usize = 2;
/// Urza's Saga's gained abilities: `{T}: Add {C}` (chapter I) and the Construct ability
/// (chapter II), appended after its four printed abilities.
const SAGA_MANA: usize = 4;
const SAGA_CONSTRUCT: usize = 5;

fn card(role: EsRole, owner: usize, zone: EsZone) -> EsCard {
    EsCard { role, owner, zone }
}

fn scenario(world: Vec<EsCard>, steps: Vec<EsStep>) -> EsScenario {
    EsScenario {
        players: 2,
        world,
        steps,
        probe: None,
    }
}

fn mana(player: usize, color: ColoredMana, amount: u8) -> EsStep {
    EsStep::AddMana {
        player,
        color,
        amount,
    }
}

fn then(mut first: Vec<EsStep>, extra: Vec<EsStep>) -> Vec<EsStep> {
    first.extend(extra);
    first
}

fn etali_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Green, Red};
    use EsRole::*;
    use EsStep::*;
    use EsZone::{Battlefield, Hand, Library};
    let etali_hand = || card(UnderTest, 0, Hand);
    // Etali (world 0) put onto the battlefield: its trigger goes on the stack.
    let put = || vec![Put(0)];
    // A standard pair of libraries: player 0 [Bear (bottom), Forest, Forest (top)], player 1
    // [Bear (bottom), Rock, Forest (top)].
    let libraries = || {
        vec![
            card(UnderTest, 0, Hand),
            card(Bear, 0, Library),
            card(Forest, 0, Library),
            card(Forest, 0, Library),
            card(Bear, 1, Library),
            card(Rock, 1, Library),
            card(Forest, 1, Library),
        ]
    };
    let transform_mana = || vec![mana(0, Green, 1), mana(0, Colorless, 9)];
    vec![
        (
            "cast-for-seven-triggers",
            scenario(
                vec![etali_hand(), card(Bear, 1, Library)],
                vec![
                    mana(0, Red, 2),
                    mana(0, Colorless, 5),
                    Cast {
                        index: 0,
                        player: 0,
                    },
                    Resolve,
                ],
            ),
            vec!["cast.mana-cost", "trigger.enters", "stack"],
        ),
        (
            "cast-needs-two-red",
            scenario(
                vec![etali_hand()],
                vec![
                    mana(0, Red, 1),
                    mana(0, Colorless, 6),
                    Cast {
                        index: 0,
                        player: 0,
                    },
                ],
            ),
            vec!["cast.mana-cost"],
        ),
        (
            "cast-needs-seven",
            scenario(
                vec![etali_hand()],
                vec![
                    mana(0, Red, 2),
                    mana(0, Colorless, 4),
                    Cast {
                        index: 0,
                        player: 0,
                    },
                ],
            ),
            vec!["cast.mana-cost"],
        ),
        (
            "plain-resolution-fails-closed",
            scenario(libraries(), then(put(), vec![Resolve])),
            vec!["effect.etali", "choice.explicit"],
        ),
        (
            "exile-until-nonland-cast-none",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![] }])),
            vec!["effect.etali", "exile.until-nonland", "exile.each-player"],
        ),
        (
            "tapped-etali-trigger-still-resolves",
            scenario(
                libraries(),
                then(put(), vec![Tap(0), Etali { cast: vec![1] }]),
            ),
            vec!["effect.etali", "trigger.no-condition"],
        ),
        (
            "cast-own-creature-free",
            scenario(
                libraries(),
                then(put(), vec![Etali { cast: vec![1] }, Resolve]),
            ),
            vec!["effect.etali", "cast.free", "cast.own"],
        ),
        (
            "cast-opponents-artifact-free",
            scenario(
                libraries(),
                then(put(), vec![Etali { cast: vec![5] }, Resolve]),
            ),
            vec!["effect.etali", "cast.free", "cast.opponents-card"],
        ),
        (
            "cast-both-in-order",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![1, 5] }])),
            vec!["effect.etali", "cast.any-number", "cast.order"],
        ),
        (
            "cast-both-reversed",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![5, 1] }])),
            vec!["effect.etali", "cast.any-number", "cast.order"],
        ),
        (
            "cast-exiled-land-invalid",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![3] }])),
            vec!["effect.etali", "choice.nonland-only"],
        ),
        (
            "cast-twice-invalid",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![1, 1] }])),
            vec!["effect.etali", "choice.once"],
        ),
        (
            "cast-unexiled-card-invalid",
            scenario(libraries(), then(put(), vec![Etali { cast: vec![4] }])),
            vec!["effect.etali", "choice.exiled-only"],
        ),
        (
            "first-nonland-stops-the-exile",
            scenario(
                vec![
                    card(UnderTest, 0, Hand),
                    card(Bear, 0, Library),
                    card(Rock, 0, Library),
                ],
                then(put(), vec![Etali { cast: vec![2] }]),
            ),
            vec!["effect.etali", "exile.until-nonland"],
        ),
        (
            "all-land-library-exiled-entirely",
            scenario(
                vec![
                    card(UnderTest, 0, Hand),
                    card(Forest, 0, Library),
                    card(Forest, 0, Library),
                    card(Bear, 1, Library),
                ],
                then(put(), vec![Etali { cast: vec![3] }]),
            ),
            vec!["effect.etali", "exile.library-runs-out"],
        ),
        (
            "empty-library-exiles-nothing",
            scenario(
                vec![card(UnderTest, 0, Hand), card(Rock, 1, Library)],
                then(put(), vec![Etali { cast: vec![1] }]),
            ),
            vec!["effect.etali", "exile.empty-library"],
        ),
        (
            "instant-free-cast-fails-closed",
            scenario(
                vec![card(UnderTest, 0, Hand), card(Instant, 1, Library)],
                then(put(), vec![Etali { cast: vec![1] }]),
            ),
            vec!["effect.etali", "cast.unsupported"],
        ),
        (
            "two-faced-card-exiled-not-cast",
            scenario(
                vec![card(UnderTest, 0, Hand), card(UnderTest, 1, Library)],
                then(put(), vec![Etali { cast: vec![] }]),
            ),
            vec!["effect.etali", "exile.two-faced"],
        ),
        (
            "two-faced-card-cast-fails-closed",
            scenario(
                vec![card(UnderTest, 0, Hand), card(UnderTest, 1, Library)],
                then(put(), vec![Etali { cast: vec![1] }]),
            ),
            vec!["effect.etali", "cast.unsupported"],
        ),
        (
            "three-players-each-exile",
            EsScenario {
                players: 3,
                world: vec![
                    card(UnderTest, 1, Hand),
                    card(Bear, 0, Library),
                    card(Rock, 1, Library),
                    card(Forest, 2, Library),
                    card(Bear, 2, Library),
                    card(Forest, 2, Library),
                ],
                steps: vec![Put(0), Etali { cast: vec![4, 1] }],
                probe: None,
            },
            vec!["effect.etali", "exile.each-player", "cast.opponents-card"],
        ),
        (
            "transform-fails-closed-on-phyrexian-mana",
            scenario(
                vec![card(UnderTest, 0, Battlefield)],
                then(
                    transform_mana(),
                    vec![Activate {
                        index: 0,
                        ability: TRANSFORM,
                        mana: None,
                    }],
                ),
            ),
            vec!["ability.transform", "cost.phyrexian"],
        ),
        (
            "transform-not-with-a-nonempty-stack",
            scenario(
                vec![card(UnderTest, 0, Hand)],
                then(
                    then(put(), transform_mana()),
                    vec![Activate {
                        index: 0,
                        ability: TRANSFORM,
                        mana: None,
                    }],
                ),
            ),
            vec!["ability.transform", "timing.sorcery"],
        ),
        (
            "transform-not-on-opponents-turn",
            scenario(
                vec![card(UnderTest, 0, Battlefield)],
                then(
                    vec![EndTurn],
                    then(
                        transform_mana(),
                        vec![Activate {
                            index: 0,
                            ability: TRANSFORM,
                            mana: None,
                        }],
                    ),
                ),
            ),
            vec!["ability.transform", "timing.sorcery"],
        ),
        (
            "transform-not-in-upkeep",
            scenario(
                vec![card(UnderTest, 0, Battlefield)],
                then(
                    vec![Upkeep],
                    then(
                        transform_mana(),
                        vec![Activate {
                            index: 0,
                            ability: TRANSFORM,
                            mana: None,
                        }],
                    ),
                ),
            ),
            vec!["ability.transform", "timing.sorcery"],
        ),
    ]
}

fn saga_cases() -> Vec<Case> {
    use ColoredMana::Colorless;
    use EsRole::*;
    use EsStep::*;
    use EsZone::{Battlefield, Hand, Library};
    let saga_hand = || card(UnderTest, 0, Hand);
    let saga_field = || card(UnderTest, 0, Battlefield);
    // Played as the land drop with chapter I resolved.
    let chapter_one = || vec![PlayLand(0), Resolve];
    // Chapter II resolved on the controller's next turn.
    let chapter_two = || then(chapter_one(), vec![EndTurn, EndTurn, Main, Resolve]);
    let construct = || {
        vec![
            mana(0, Colorless, 2),
            Activate {
                index: 0,
                ability: SAGA_CONSTRUCT,
                mana: None,
            },
        ]
    };
    // A Saga already on the battlefield with two lore counters reaches chapter III.
    let chapter_three = || {
        vec![
            Lore {
                index: 0,
                amount: 2,
            },
            Main,
        ]
    };
    // Player 0's library: [Rock (bottom), CostlessRelic, OneCharm, WhiteRock, OneRock,
    // ZeroRock (top)], world indices 1..=6.
    let library = || {
        vec![
            saga_field(),
            card(Rock, 0, Library),
            card(CostlessRelic, 0, Library),
            card(OneCharm, 0, Library),
            card(WhiteRock, 0, Library),
            card(OneRock, 0, Library),
            card(ZeroRock, 0, Library),
        ]
    };
    let probe = |mut case: EsScenario, probe| {
        case.probe = Some(probe);
        case
    };
    vec![
        (
            "played-gets-lore-chapter-one-triggers",
            scenario(vec![saga_hand()], vec![PlayLand(0)]),
            vec!["saga.enters-lore", "chapter.one", "stack"],
        ),
        (
            "put-gets-lore-chapter-one-triggers",
            scenario(vec![saga_hand()], vec![Put(0)]),
            vec!["saga.enters-lore", "chapter.one"],
        ),
        (
            "chapter-one-grants-colorless-mana",
            scenario(
                vec![saga_hand()],
                then(
                    chapter_one(),
                    vec![Activate {
                        index: 0,
                        ability: SAGA_MANA,
                        mana: None,
                    }],
                ),
            ),
            vec!["chapter.one", "gain.mana-ability"],
        ),
        (
            "no-mana-before-chapter-one-resolves",
            scenario(
                vec![saga_hand()],
                vec![
                    PlayLand(0),
                    Activate {
                        index: 0,
                        ability: SAGA_MANA,
                        mana: None,
                    },
                ],
            ),
            vec!["chapter.one", "gain.timing"],
        ),
        (
            "chapter-one-source-gone-gains-nothing",
            scenario(vec![saga_hand()], vec![PlayLand(0), Exile(0), Resolve]),
            vec!["chapter.one", "gain.source-left"],
        ),
        (
            "next-main-phase-adds-lore-chapter-two",
            scenario(
                vec![saga_hand()],
                then(chapter_one(), vec![EndTurn, EndTurn, Main]),
            ),
            vec!["saga.main-phase-lore", "chapter.two"],
        ),
        (
            "opponents-main-phase-adds-no-lore",
            scenario(vec![saga_hand()], then(chapter_one(), vec![EndTurn, Main])),
            vec!["saga.main-phase-lore", "saga.controller-only"],
        ),
        (
            "chapter-two-construct-counts-itself",
            probe(
                scenario(
                    vec![saga_hand()],
                    then(chapter_two(), then(construct(), vec![Resolve])),
                ),
                EsProbe::Token,
            ),
            vec!["chapter.two", "token.construct", "boost.per-artifact"],
        ),
        (
            "construct-counts-controlled-artifacts",
            probe(
                scenario(
                    vec![
                        saga_hand(),
                        card(Rock, 0, Battlefield),
                        card(Rock, 1, Battlefield),
                    ],
                    then(chapter_two(), then(construct(), vec![Resolve])),
                ),
                EsProbe::Token,
            ),
            vec![
                "token.construct",
                "boost.per-artifact",
                "boost.controller-only",
            ],
        ),
        (
            "construct-ability-costs-two",
            scenario(
                vec![saga_hand()],
                then(
                    chapter_two(),
                    vec![
                        mana(0, Colorless, 1),
                        Activate {
                            index: 0,
                            ability: SAGA_CONSTRUCT,
                            mana: None,
                        },
                    ],
                ),
            ),
            vec!["cost.mana"],
        ),
        (
            "construct-ability-needs-untapped-saga",
            scenario(
                vec![saga_hand()],
                then(then(chapter_two(), vec![Tap(0)]), construct()),
            ),
            vec!["cost.tap"],
        ),
        (
            "chapter-three-pending-saga-stays",
            scenario(library(), chapter_three()),
            vec!["chapter.three", "saga.sacrifice-waits"],
        ),
        (
            "chapter-three-finds-zero-cost-artifact",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(6) }]),
            ),
            vec!["chapter.three", "search.zero", "saga.sacrificed"],
        ),
        (
            "chapter-three-finds-one-cost-artifact",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(5) }]),
            ),
            vec!["chapter.three", "search.one"],
        ),
        (
            "chapter-three-two-cost-artifact-illegal",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(1) }]),
            ),
            vec!["chapter.three", "search.filter-cost"],
        ),
        (
            "chapter-three-costless-artifact-illegal",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(2) }]),
            ),
            vec!["chapter.three", "search.filter-no-cost"],
        ),
        (
            "chapter-three-one-cost-enchantment-illegal",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(3) }]),
            ),
            vec!["chapter.three", "search.filter-artifact"],
        ),
        (
            "chapter-three-white-artifact-illegal",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: Some(4) }]),
            ),
            vec!["chapter.three", "search.filter-cost"],
        ),
        (
            "chapter-three-fail-to-find",
            scenario(
                library(),
                then(chapter_three(), vec![Search { select: None }]),
            ),
            vec!["chapter.three", "search.fail-to-find", "saga.sacrificed"],
        ),
        (
            "chapter-three-first-legal",
            scenario(library(), then(chapter_three(), vec![Resolve])),
            vec!["chapter.three", "search.first-legal"],
        ),
        (
            "gained-abilities-end-when-it-leaves",
            scenario(
                vec![saga_hand()],
                then(
                    chapter_one(),
                    vec![
                        Exile(0),
                        Put(0),
                        Activate {
                            index: 0,
                            ability: SAGA_MANA,
                            mana: None,
                        },
                    ],
                ),
            ),
            vec!["gain.duration", "saga.enters-lore"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Etali => ("etali-primal-conqueror", etali_cases()),
        Shape::Saga => ("urzas-saga", saga_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::EtaliSaga { case },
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

fn set_step(
    state: &mut GameState,
    phase: game::Phase,
    step: game::Step,
) -> Result<(), EngineError> {
    state.game.turn.phase = phase;
    state.game.turn.step = step;
    state.sync_zone_counts()
}

fn activate_world(
    state: &mut GameState,
    card: game::CardInstanceId,
    ability_index: usize,
    mana_choice: Option<ColoredMana>,
) -> Result<(), EngineError> {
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
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &EsScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            EsZone::Battlefield => game::Zone::Battlefield,
            EsZone::Hand => game::Zone::Hand(player(entry.owner)),
            EsZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if entry.zone == EsZone::Battlefield {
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
            EsStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            EsStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            EsStep::PlayLand(index) => state
                .play_land(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                )
                .err(),
            EsStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            EsStep::Resolve => state.resolve_top(None).err(),
            EsStep::Etali { cast } => {
                let cast: Vec<_> = cast.iter().map(|index| world[*index]).collect();
                state.resolve_top_with_etali_choice(&cast).err()
            }
            EsStep::Search { select } => state
                .resolve_top_with_search_choice(
                    None,
                    match select {
                        Some(index) => game::LibrarySearchChoice::Select(vec![world[*index]]),
                        None => game::LibrarySearchChoice::Decline,
                    },
                )
                .err(),
            EsStep::Activate {
                index,
                ability,
                mana,
            } => activate_world(state, world[*index], *ability, *mana).err(),
            EsStep::Lore { index, amount } => {
                let object = state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?;
                *object
                    .counters
                    .entry(CounterType::Lore.game_counter_name().to_owned())
                    .or_default() += *amount;
                state.sync_zone_counts()?;
                None
            }
            EsStep::Main => {
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                state.begin_step(TriggerEvent::BeginningOfFirstMain).err()
            }
            EsStep::Upkeep => {
                set_step(state, game::Phase::Beginning, game::Step::Upkeep)?;
                None
            }
            EsStep::EndTurn => {
                state.end_turn();
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                None
            }
            EsStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            EsStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

fn probed(
    state: &GameState,
    world: &[game::CardInstanceId],
    probe: Option<EsProbe>,
) -> Option<crate::engine::PermanentCharacteristics> {
    let card = match probe? {
        EsProbe::World(index) => world.get(index).copied()?,
        EsProbe::Token => state.token_definitions.keys().copied().max()?,
    };
    let id = state.registered_permanents.get(&card).copied()?;
    state
        .characteristics_for(&state.registered_sources(), id)
        .ok()
}

pub(super) fn execute(card: &CardDefinition, case: &EsScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let characteristics = probed(&state, &world, case.probe);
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
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn etali() -> CardDefinition {
        crate::generated::etali_primal_conqueror::definition().clone()
    }

    fn saga() -> CardDefinition {
        crate::generated::urzas_saga::definition().clone()
    }

    struct Played {
        state: GameState,
        error: Option<EngineError>,
        world: Vec<game::CardInstanceId>,
        probe: Option<crate::engine::PermanentCharacteristics>,
    }

    impl Played {
        fn zone(&self, index: usize) -> game::Zone {
            self.state.game.zone_of(self.world[index]).unwrap()
        }

        fn lore(&self, index: usize) -> u32 {
            self.state
                .counters_on(self.world[index], CounterType::Lore)
                .unwrap()
        }

        fn controller(&self, index: usize) -> u32 {
            self.state
                .game
                .object(self.world[index])
                .unwrap()
                .controller
                .get()
        }

        fn stack_cards(&self) -> Vec<game::CardInstanceId> {
            self.state
                .stack
                .iter()
                .filter_map(|item| item.spell_card)
                .collect()
        }
    }

    fn play(card: &CardDefinition, family: &str, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::EtaliSaga { case } = &scenario.action else {
            panic!("{id} is not an Etali/Saga scenario");
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        let probe = probed(&state, &world, case.probe);
        Played {
            state,
            error,
            world,
            probe,
        }
    }

    fn etali_play(id: &str) -> Played {
        play(&etali(), "etali-primal-conqueror", id)
    }

    fn saga_play(id: &str) -> Played {
        play(&saga(), "urzas-saga", id)
    }

    #[test]
    fn etali_is_cast_for_seven_and_triggers() {
        let played = etali_play("cast-for-seven-triggers");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(0), game::Zone::Battlefield);
        assert_eq!(
            played.state.stack.last().unwrap().effects,
            [Effect::EachPlayerExilesUntilNonlandYouMayCastFree]
        );
        assert!(etali_play("cast-needs-two-red").error.is_some());
        assert!(etali_play("cast-needs-seven").error.is_some());
    }

    #[test]
    fn etali_trigger_needs_an_explicit_choice() {
        assert_eq!(
            etali_play("plain-resolution-fails-closed").error,
            Some(EngineError::MissingRandomChoice)
        );
    }

    #[test]
    fn each_player_exiles_until_a_nonland_card() {
        let played = etali_play("exile-until-nonland-cast-none");
        assert_eq!(played.error, None);
        for index in 1..=3 {
            assert_eq!(played.zone(index), game::Zone::Exile, "{index}");
        }
        // Player 1: Forest then Rock exiled; the Bear below stays.
        assert_eq!(played.zone(6), game::Zone::Exile);
        assert_eq!(played.zone(5), game::Zone::Exile);
        assert_eq!(played.zone(4), game::Zone::Library(game::PlayerId::new(1)));
        assert!(played.state.stack.is_empty());
        let first = etali_play("first-nonland-stops-the-exile");
        assert_eq!(first.zone(1), game::Zone::Library(game::PlayerId::new(0)));
        let lands = etali_play("all-land-library-exiled-entirely");
        assert_eq!(lands.error, None);
        assert_eq!(lands.zone(1), game::Zone::Exile);
        assert_eq!(lands.zone(2), game::Zone::Exile);
        assert_eq!(etali_play("empty-library-exiles-nothing").error, None);
    }

    #[test]
    fn chosen_cards_are_cast_free_under_the_controller() {
        let own = etali_play("cast-own-creature-free");
        assert_eq!(own.error, None);
        assert_eq!(own.zone(1), game::Zone::Battlefield);
        assert_eq!(own.controller(1), 0);
        let theirs = etali_play("cast-opponents-artifact-free");
        assert_eq!(theirs.error, None);
        assert_eq!(theirs.zone(5), game::Zone::Battlefield);
        assert_eq!(theirs.controller(5), 0);
        let both = etali_play("cast-both-in-order");
        assert_eq!(both.stack_cards(), vec![both.world[1], both.world[5]]);
        let reversed = etali_play("cast-both-reversed");
        assert_eq!(
            reversed.stack_cards(),
            vec![reversed.world[5], reversed.world[1]]
        );
        let three = etali_play("three-players-each-exile");
        assert_eq!(three.error, None);
        assert_eq!(three.stack_cards().len(), 2);
    }

    #[test]
    fn invalid_or_unsupported_choices_fail_closed() {
        for id in [
            "cast-exiled-land-invalid",
            "cast-twice-invalid",
            "cast-unexiled-card-invalid",
        ] {
            assert_eq!(
                etali_play(id).error,
                Some(EngineError::InvalidEtaliChoice),
                "{id}"
            );
        }
        assert_eq!(
            etali_play("instant-free-cast-fails-closed").error,
            Some(EngineError::UnsupportedCopyOrFreeCast)
        );
        // A two-faced card is exiled by its front face (CR 712.8a); casting it is not modeled.
        let exiled = etali_play("two-faced-card-exiled-not-cast");
        assert_eq!(exiled.error, None);
        assert_eq!(exiled.zone(1), game::Zone::Exile);
        assert_eq!(
            etali_play("two-faced-card-cast-fails-closed").error,
            Some(EngineError::UnsupportedRandomSpellShape)
        );
    }

    #[test]
    fn transform_is_sorcery_speed_and_fails_closed() {
        assert_eq!(
            etali_play("transform-fails-closed-on-phyrexian-mana").error,
            Some(EngineError::UnsupportedPhyrexianMana)
        );
        for id in [
            "transform-not-with-a-nonempty-stack",
            "transform-not-on-opponents-turn",
            "transform-not-in-upkeep",
        ] {
            let error = etali_play(id).error;
            assert!(
                error.is_some() && error != Some(EngineError::UnsupportedPhyrexianMana),
                "{id}: {error:?}"
            );
        }
    }

    #[test]
    fn saga_enters_with_lore_and_chapter_one() {
        for id in [
            "played-gets-lore-chapter-one-triggers",
            "put-gets-lore-chapter-one-triggers",
        ] {
            let played = saga_play(id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.lore(0), 1, "{id}");
            assert_eq!(played.state.stack.len(), 1, "{id}");
        }
        let mana = saga_play("chapter-one-grants-colorless-mana");
        assert_eq!(mana.error, None);
        assert_eq!(
            mana.state.players[0].mana.get(&ColoredMana::Colorless),
            Some(&1)
        );
        assert!(
            saga_play("no-mana-before-chapter-one-resolves")
                .error
                .is_some()
        );
        let gone = saga_play("chapter-one-source-gone-gains-nothing");
        assert_eq!(gone.error, None);
        assert_eq!(gone.zone(0), game::Zone::Exile);
        assert!(
            saga_play("gained-abilities-end-when-it-leaves")
                .error
                .is_some()
        );
    }

    #[test]
    fn main_phase_lore_and_construct() {
        let two = saga_play("next-main-phase-adds-lore-chapter-two");
        assert_eq!(two.lore(0), 2);
        assert_eq!(two.state.stack.len(), 1);
        let opponent = saga_play("opponents-main-phase-adds-no-lore");
        assert_eq!(opponent.lore(0), 1);
        assert!(opponent.state.stack.is_empty());
        let alone = saga_play("chapter-two-construct-counts-itself");
        assert_eq!(alone.error, None);
        let alone = alone.probe.unwrap();
        assert_eq!((alone.power, alone.toughness), (1, 1));
        let counted = saga_play("construct-counts-controlled-artifacts")
            .probe
            .unwrap();
        assert_eq!((counted.power, counted.toughness), (2, 2));
        assert!(saga_play("construct-ability-costs-two").error.is_some());
        assert!(
            saga_play("construct-ability-needs-untapped-saga")
                .error
                .is_some()
        );
    }

    #[test]
    fn chapter_three_searches_then_the_saga_is_sacrificed() {
        let pending = saga_play("chapter-three-pending-saga-stays");
        assert_eq!(pending.lore(0), 3);
        assert_eq!(pending.zone(0), game::Zone::Battlefield);
        for (id, found) in [
            ("chapter-three-finds-zero-cost-artifact", Some(6)),
            ("chapter-three-finds-one-cost-artifact", Some(5)),
            ("chapter-three-fail-to-find", None),
        ] {
            let played = saga_play(id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(
                played.zone(0),
                game::Zone::Graveyard(game::PlayerId::new(0)),
                "{id}"
            );
            if let Some(index) = found {
                assert_eq!(played.zone(index), game::Zone::Battlefield, "{id}");
            }
        }
        for id in [
            "chapter-three-two-cost-artifact-illegal",
            "chapter-three-costless-artifact-illegal",
            "chapter-three-one-cost-enchantment-illegal",
            "chapter-three-white-artifact-illegal",
        ] {
            assert_eq!(
                saga_play(id).error,
                Some(EngineError::IllegalSelection),
                "{id}"
            );
        }
        assert_eq!(saga_play("chapter-three-first-legal").error, None);
    }

    #[test]
    fn near_miss_shapes_are_not_generated() {
        let mut card = etali();
        card.abilities.swap(1, 2);
        assert!(generate(&card).is_none());
        let mut card = saga();
        card.abilities.swap(1, 2);
        assert!(generate(&card).is_none());
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [etali(), saga()] {
            let scenarios = generate_scenarios(&card);
            for mutation in mana_permanent_mutations(&card) {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios[..]
                };
                assert!(
                    !verify_scenarios(&mutation.card, suite).is_empty(),
                    "{} survived: {}",
                    card.name,
                    mutation.description
                );
            }
        }
    }
}
