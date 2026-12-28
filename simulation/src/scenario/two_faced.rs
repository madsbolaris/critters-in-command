//! Executed scenarios for two-faced cards (`CardDefinition::other_face`), each run in a
//! registered world (real card instances with definitions) through the engine's real paths,
//! with every choice an explicit validated answer:
//!
//! - Modal double-faced lands (Cragcrown Pathway // Timbercrown Pathway): played with
//!   `GameState::play_land_face` as either face (the land drop, its timing, and its zone rules
//!   are `play_land`'s). Only the chosen face exists on the battlefield (the front taps for {R}
//!   only, the back for {G} only; the other face's ability does not exist); a card left on the
//!   battlefield regains both faces in hand. Playing one without a face choice fails closed
//!   (`MissingFaceChoice`); choosing a face for a one-faced land is `NotModalDoubleFaced`.
//! - Adventurer cards (Monster Manual // Zoological Study): the adventure is cast from hand with
//!   `GameState::cast_adventure` (sorcery timing; never from exile), resolves (mill five, then
//!   the single milled creature card returns, or an explicit choice of one of two or more via
//!   `resolve_top_with_milled_creature_choice`), and is exiled; its owner may then cast Monster
//!   Manual (only the card) from exile, paying its cost. A countered adventure goes to the
//!   graveyard. Monster Manual itself, cast from hand or on the battlefield, has only its own
//!   characteristics: `{1}{G}, {T}: You may put a creature card from your hand onto the
//!   battlefield` (an explicit `Select` / `Decline` answer; no timing restriction at the pinned
//!   commit, so it can be activated at instant speed).
//!
//! The whole shared game, every engine event, the mana pool, and the stack depth are
//! snapshotted, so each mutation is killed by executed behavior. Unsupported shapes fail
//! closed: `generate` returns `None`, which leaves only the definition scenario.

use super::*;
use crate::game::LibrarySearchChoice;
use crate::ir::{CardFace, OtherFace};

/// Which zone a world card starts in. Library cards of one owner are listed top first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "Grizzly Bears", {1}{G} creature 2/2.
    Bears,
    /// "Silvercoat Lion", {1}{W} creature 2/2.
    Lion,
    /// "Island", a land: "{T}: Add {U}."
    Island,
    /// "Colorless Trinket", {2} artifact.
    Trinket,
    /// Head of the Homestead (generated): {3}{G}{W}... a 3/2 whose ETB creates two 1/1 Rabbit
    /// tokens.
    Head,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TfCard {
    pub role: TfRole,
    pub owner: usize,
    pub zone: TfZone,
}

/// One scripted action. Indexes are world indexes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TfStep {
    /// The player plays world land `index` as their land drop with no face choice.
    PlayLand { index: usize, player: usize },
    /// The player plays world land `index` as `face`.
    PlayFace {
        index: usize,
        player: usize,
        face: CardFace,
    },
    /// The player activates ability `ability` of world permanent `index` (mana is paid from
    /// their pool).
    Activate {
        index: usize,
        ability: usize,
        player: usize,
    },
    /// Add these mana symbols' mana to the player's pool (generic as colorless).
    AddMana {
        player: usize,
        mana: Vec<ManaSymbol>,
    },
    /// The player casts world adventurer card `index` as its adventure.
    CastAdventure { index: usize, player: usize },
    /// The player casts world permanent card `index`, paying its exact cost from their pool
    /// (the cost is added to the pool first).
    CastPermanent { index: usize, player: usize },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the top Zoological Study returning world card `index`.
    ResolveMilledChoice(usize),
    /// Resolve the top put-from-hand activation putting these world cards (empty: decline).
    ResolvePut(Vec<usize>),
    /// Counter the top stack object.
    Counter,
    /// Return world card `index` to its owner's hand (a permanent leaving the battlefield).
    Bounce(usize),
    /// Move the turn to its combat phase (not a main phase).
    Combat,
    /// Pass the turn around the table back to the first player's precombat main phase.
    NextOwnMainPhase,
    /// The player casts world adventurer card `index` as its adventure targeting these world
    /// permanents.
    CastAdventureTargeting {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Record world permanent `index`'s current characteristics (power, toughness, keywords)
    /// in the snapshot; the last observation wins.
    Observe(usize),
    /// Record the characteristics of the `ordinal`th creature token on the battlefield (in
    /// creation order) in the snapshot; the last observation wins.
    ObserveToken(usize),
}

#[derive(Clone, Debug)]
pub struct TfScenario {
    pub players: usize,
    pub world: Vec<TfCard>,
    pub steps: Vec<TfStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A modal double-faced card with two land faces.
    ModalLands,
    /// Monster Manual // Zoological Study.
    MonsterManual,
    /// Pollen-Shield Hare // Hare Raising.
    PollenShieldHare,
}

/// The card's shape, `Some(None)` if it is one-faced, or `None` if its faces have an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    match card.other_face.as_deref() {
        None => Some(None),
        Some(OtherFace::ModalBack(back))
            if card.card_types == [CardType::Land] && back.card_types == [CardType::Land] =>
        {
            Some(Some(Shape::ModalLands))
        }
        Some(OtherFace::Adventure(adventure))
            if crate::ir::is_zoological_study_card(adventure)
                && card.card_types == [CardType::Artifact] =>
        {
            Some(Some(Shape::MonsterManual))
        }
        Some(OtherFace::Adventure(_)) if crate::ir::is_pollen_shield_hare_card(card) => {
            Some(Some(Shape::PollenShieldHare))
        }
        // Etali's transforming back face belongs to `etali_saga`.
        Some(OtherFace::TransformBack { .. }) if crate::ir::is_etali_card(card) => Some(None),
        Some(_) => None,
    }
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

fn role_definition(card: &CardDefinition, role: TfRole) -> CardDefinition {
    use ManaSymbol::{Generic, Green, White};
    match role {
        TfRole::UnderTest => card.clone(),
        TfRole::Bears => definition_of(
            "Grizzly Bears",
            vec![CardType::Creature],
            vec![Generic(1), Green],
            2,
            2,
            vec![],
        ),
        TfRole::Lion => definition_of(
            "Silvercoat Lion",
            vec![CardType::Creature],
            vec![Generic(1), White],
            2,
            2,
            vec![],
        ),
        TfRole::Island => definition_of(
            "Island",
            vec![CardType::Land],
            vec![],
            0,
            0,
            vec![Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![Effect::AddMana {
                    mana: ManaSymbol::Blue,
                    amount: 1,
                }],
            }],
        ),
        TfRole::Trinket => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![Generic(2)],
            0,
            0,
            vec![],
        ),
        TfRole::Head => crate::generated::head_of_the_homestead::definition().clone(),
    }
}

type Case = (&'static str, TfScenario, Vec<&'static str>);

fn card(role: TfRole, owner: usize, zone: TfZone) -> TfCard {
    TfCard { role, owner, zone }
}

fn two_player(world: Vec<TfCard>, steps: Vec<TfStep>) -> TfScenario {
    TfScenario {
        players: 2,
        world,
        steps,
    }
}

fn face(index: usize, face: CardFace) -> TfStep {
    TfStep::PlayFace {
        index,
        player: 0,
        face,
    }
}

fn tap(index: usize) -> TfStep {
    TfStep::Activate {
        index,
        ability: 0,
        player: 0,
    }
}

/// The pathway world: 0 the card (A's hand), 1 a second copy (A's hand), 2 Island (A's hand),
/// 3 the card (B's hand).
fn pathway_world() -> Vec<TfCard> {
    use TfRole::*;
    vec![
        card(UnderTest, 0, TfZone::Hand),
        card(UnderTest, 0, TfZone::Hand),
        card(Island, 0, TfZone::Hand),
        card(UnderTest, 1, TfZone::Hand),
    ]
}

fn pathway_cases() -> Vec<Case> {
    use CardFace::{Back, Front};
    use TfStep::*;
    let case = |steps| two_player(pathway_world(), steps);
    vec![
        (
            "front-face-taps-for-red",
            case(vec![face(0, Front), tap(0)]),
            vec![
                "play the front face (Cragcrown Pathway) as the land drop",
                "the front face's {T}: Add {R} is a mana ability (no stack)",
            ],
        ),
        (
            "back-face-taps-for-green",
            case(vec![face(0, Back), tap(0)]),
            vec![
                "play the back face (Timbercrown Pathway) as the land drop",
                "the back face's {T}: Add {G} is a mana ability (no stack)",
            ],
        ),
        (
            "back-face-lacks-the-front-ability",
            case(vec![
                face(0, Back),
                Activate {
                    index: 0,
                    ability: 1,
                    player: 0,
                },
            ]),
            vec!["the unchosen front face does not exist on the battlefield: no {R} ability"],
        ),
        (
            "front-face-enters-untapped",
            case(vec![face(0, Front)]),
            vec![
                "the land enters untapped",
                "it is a land, not a spell: no stack",
            ],
        ),
        (
            "back-face-enters-untapped",
            case(vec![face(0, Back)]),
            vec!["the back face enters untapped"],
        ),
        (
            "missing-face-choice",
            case(vec![PlayLand {
                index: 0,
                player: 0,
            }]),
            vec!["playing a modal double-faced card requires choosing a face"],
        ),
        (
            "one-land-drop",
            case(vec![face(0, Back), face(1, Front)]),
            vec!["either face uses the single land drop"],
        ),
        (
            "wrong-face-on-one-faced-land",
            case(vec![face(2, Back)]),
            vec!["a one-faced land has no back face to choose"],
        ),
        (
            "front-face-choice-on-one-faced-land",
            case(vec![face(2, Front)]),
            vec!["a face choice is only for modal double-faced cards"],
        ),
        (
            "opponent-cannot-play-on-your-turn",
            case(vec![TfStep::PlayFace {
                index: 3,
                player: 1,
                face: Back,
            }]),
            vec!["playing a land needs its owner's own main phase"],
        ),
        (
            "not-during-combat",
            case(vec![Combat, face(0, Front)]),
            vec!["a land is played only in a main phase"],
        ),
        (
            "regains-both-faces-after-leaving",
            case(vec![
                face(0, Back),
                Bounce(0),
                NextOwnMainPhase,
                face(0, Front),
                tap(0),
            ]),
            vec![
                "back in hand it is a modal double-faced card again",
                "it can then be played as the front face and taps for {R}",
            ],
        ),
        (
            "back-again-after-leaving",
            case(vec![
                face(0, Front),
                Bounce(0),
                NextOwnMainPhase,
                face(0, Back),
                tap(0),
            ]),
            vec!["after the front face left, the back face can be played and taps for {G}"],
        ),
        (
            "second-copy-next-turn",
            case(vec![
                face(0, Front),
                NextOwnMainPhase,
                face(1, Back),
                tap(0),
                tap(1),
            ]),
            vec![
                "each copy chooses its face independently",
                "one copy taps for {R} and the other for {G}",
            ],
        ),
    ]
}

/// The Monster Manual world: 0 the card (A's hand or battlefield), 1 Grizzly Bears (A's hand),
/// 2 Colorless Trinket (A's hand), 3 the card (B's hand), then A's library from index 4, top
/// first (with the card on the battlefield: 4 Silvercoat Lion in A's hand instead).
fn manual_world(zone: TfZone, library: &[TfRole]) -> Vec<TfCard> {
    use TfRole::*;
    let mut world = vec![
        card(UnderTest, 0, zone),
        card(Bears, 0, TfZone::Hand),
        card(Trinket, 0, TfZone::Hand),
        card(UnderTest, 1, TfZone::Hand),
    ];
    if zone == TfZone::Battlefield {
        world.push(card(Lion, 0, TfZone::Hand));
    }
    world.extend(library.iter().map(|role| card(*role, 0, TfZone::Library)));
    world
}

fn activate_manual() -> Vec<TfStep> {
    vec![
        TfStep::AddMana {
            player: 0,
            mana: vec![ManaSymbol::Generic(1), ManaSymbol::Green],
        },
        TfStep::Activate {
            index: 0,
            ability: 0,
            player: 0,
        },
    ]
}

fn manual_cases() -> Vec<Case> {
    use TfRole::*;
    use TfStep::*;
    // Libraries, top first, from world index 4.
    let one_creature = [Island, Bears, Island, Island, Island, Lion];
    let two_creatures = [Bears, Island, Lion, Island, Island, Lion];
    let no_creature = [Island, Island, Island, Island, Island, Bears];
    let hand = |library: &[TfRole], steps| two_player(manual_world(TfZone::Hand, library), steps);
    let field = |steps| two_player(manual_world(TfZone::Battlefield, &[]), steps);
    let adventure = || CastAdventure {
        index: 0,
        player: 0,
    };
    let with = |mut steps: Vec<TfStep>, more: Vec<TfStep>| {
        steps.extend(more);
        steps
    };
    vec![
        (
            "adventure-returns-the-only-milled-creature",
            hand(&one_creature, vec![adventure(), Resolve]),
            vec![
                "cast Zoological Study (the adventure) from hand",
                "mill five cards",
                "the single milled creature card returns to hand without a choice",
                "the sixth library card is not milled",
                "the resolved adventure is exiled, not put into the graveyard",
            ],
        ),
        (
            "adventure-two-creatures-need-a-choice",
            hand(&two_creatures, vec![adventure(), Resolve]),
            vec!["with two milled creature cards the controller must choose one"],
        ),
        (
            "adventure-returns-the-chosen-creature",
            hand(&two_creatures, vec![adventure(), ResolveMilledChoice(6)]),
            vec![
                "the chosen milled creature card returns to hand",
                "the other milled creature card stays in the graveyard",
            ],
        ),
        (
            "adventure-choice-must-be-milled",
            hand(&two_creatures, vec![adventure(), ResolveMilledChoice(9)]),
            vec!["a creature card that was not milled cannot be returned"],
        ),
        (
            "adventure-choice-must-be-a-creature",
            hand(&two_creatures, vec![adventure(), ResolveMilledChoice(5)]),
            vec!["a milled noncreature card cannot be returned"],
        ),
        (
            "adventure-no-milled-creature",
            hand(&no_creature, vec![adventure(), Resolve]),
            vec!["with no milled creature card nothing returns"],
        ),
        (
            "adventure-no-creature-rejects-a-choice",
            hand(&no_creature, vec![adventure(), ResolveMilledChoice(9)]),
            vec!["no return choice exists when no creature card was milled"],
        ),
        (
            "adventure-short-library",
            hand(&[Island, Bears], vec![adventure(), Resolve]),
            vec!["with fewer than five cards the whole library is milled"],
        ),
        (
            "cast-manual-from-exile-after-adventure",
            hand(
                &one_creature,
                vec![
                    adventure(),
                    Resolve,
                    CastPermanent {
                        index: 0,
                        player: 0,
                    },
                    Resolve,
                ],
            ),
            vec![
                "after the adventure, Monster Manual may be cast from exile",
                "it is cast as the artifact, paying {3}{G}",
            ],
        ),
        (
            "adventure-not-cast-again-from-exile",
            hand(&one_creature, vec![adventure(), Resolve, adventure()]),
            vec!["an exiled adventurer card cannot be cast as its adventure again"],
        ),
        (
            "countered-adventure-goes-to-graveyard",
            hand(
                &one_creature,
                vec![
                    adventure(),
                    Counter,
                    CastPermanent {
                        index: 0,
                        player: 0,
                    },
                ],
            ),
            vec![
                "a countered adventure goes to the graveyard",
                "it cannot then be cast from the graveyard",
            ],
        ),
        (
            "adventure-is-sorcery-speed-in-combat",
            hand(&one_creature, vec![Combat, adventure()]),
            vec!["Zoological Study is a sorcery: not during combat"],
        ),
        (
            "adventure-is-sorcery-speed-with-a-stack",
            hand(
                &one_creature,
                vec![
                    CastPermanent {
                        index: 1,
                        player: 0,
                    },
                    adventure(),
                ],
            ),
            vec!["Zoological Study is a sorcery: not while the stack is nonempty"],
        ),
        (
            "adventure-only-on-your-turn",
            hand(
                &one_creature,
                vec![CastAdventure {
                    index: 3,
                    player: 1,
                }],
            ),
            vec!["Zoological Study is a sorcery: not on an opponent's turn"],
        ),
        (
            "cast-manual-from-hand",
            hand(
                &one_creature,
                vec![
                    CastPermanent {
                        index: 0,
                        player: 0,
                    },
                    Resolve,
                    adventure(),
                ],
            ),
            vec![
                "Monster Manual is cast from hand as a {3}{G} artifact",
                "on the battlefield it has no adventure to cast",
            ],
        ),
        (
            "bounced-manual-has-its-adventure-again",
            hand(
                &one_creature,
                vec![
                    CastPermanent {
                        index: 0,
                        player: 0,
                    },
                    Resolve,
                    Bounce(0),
                    adventure(),
                    Resolve,
                ],
            ),
            vec!["back in hand the card can be cast as its adventure again"],
        ),
        (
            "put-chosen-creature",
            field(with(activate_manual(), vec![ResolvePut(vec![1])])),
            vec![
                "{1}{G}, {T}: put a creature card from your hand onto the battlefield",
                "the chosen creature enters untapped and is not cast",
            ],
        ),
        (
            "put-declined",
            field(with(activate_manual(), vec![ResolvePut(vec![])])),
            vec![
                "you may: declining leaves the creature in hand",
                "the costs stay paid",
            ],
        ),
        (
            "put-only-one-creature",
            field(with(activate_manual(), vec![ResolvePut(vec![1, 4])])),
            vec!["exactly one creature card per activation"],
        ),
        (
            "put-the-other-creature",
            field(with(activate_manual(), vec![ResolvePut(vec![4])])),
            vec!["the controller chooses which creature card to put"],
        ),
        (
            "put-noncreature-rejected",
            field(with(activate_manual(), vec![ResolvePut(vec![2])])),
            vec!["only a creature card can be put"],
        ),
        (
            "put-needs-mana",
            field(vec![Activate {
                index: 0,
                ability: 0,
                player: 0,
            }]),
            vec!["the activation costs {1}{G}"],
        ),
        (
            "put-needs-green",
            field(vec![
                AddMana {
                    player: 0,
                    mana: vec![ManaSymbol::Generic(2)],
                },
                Activate {
                    index: 0,
                    ability: 0,
                    player: 0,
                },
            ]),
            vec!["two colorless mana do not pay {1}{G}"],
        ),
        (
            "put-taps-once",
            field(with(
                with(activate_manual(), vec![ResolvePut(vec![])]),
                activate_manual(),
            )),
            vec!["the {T} cost: a tapped Monster Manual cannot activate again"],
        ),
        (
            "put-at-instant-speed",
            field(with(
                vec![Combat],
                with(activate_manual(), vec![ResolvePut(vec![1])]),
            )),
            vec!["no timing restriction: the ability can be activated during combat"],
        ),
        (
            "put-with-a-spell-on-the-stack",
            field(with(
                vec![CastPermanent {
                    index: 2,
                    player: 0,
                }],
                with(activate_manual(), vec![ResolvePut(vec![1])]),
            )),
            vec!["no timing restriction: the ability can be activated with a nonempty stack"],
        ),
        (
            "manual-from-hand-has-no-ability-in-hand",
            hand(&one_creature, activate_manual()),
            vec!["the activated ability works only on the battlefield"],
        ),
    ]
}

/// The Pollen-Shield Hare world: 0 the card (A's hand unless `hare` says otherwise), 1 Grizzly
/// Bears (A's battlefield, the usual target), 2 Silvercoat Lion (A's battlefield), 3 Silvercoat
/// Lion (B's battlefield), 4 Colorless Trinket (A's battlefield), 5 Head of the Homestead (A's
/// hand), 6 a second copy of the card (owner and zone from `second`, B's hand if `None`).
fn hare_world(hare: TfZone, second: Option<(usize, TfZone)>) -> Vec<TfCard> {
    use TfRole::*;
    let (second_owner, second_zone) = second.unwrap_or((1, TfZone::Hand));
    vec![
        card(UnderTest, 0, hare),
        card(Bears, 0, TfZone::Battlefield),
        card(Lion, 0, TfZone::Battlefield),
        card(Lion, 1, TfZone::Battlefield),
        card(Trinket, 0, TfZone::Battlefield),
        card(Head, 0, TfZone::Hand),
        card(UnderTest, second_owner, second_zone),
    ]
}

fn hare_cases() -> Vec<Case> {
    use TfStep::*;
    let raising = |targets: Vec<usize>| CastAdventureTargeting {
        index: 0,
        player: 0,
        targets,
    };
    let cast = |index: usize| CastPermanent { index, player: 0 };
    let in_hand = |steps| two_player(hare_world(TfZone::Hand, None), steps);
    let on_field = |steps| two_player(hare_world(TfZone::Battlefield, None), steps);
    // Cast Head of the Homestead and resolve it and its token trigger.
    let head = || vec![cast(5), ResolveAll];
    let with = |mut steps: Vec<TfStep>, more: Vec<TfStep>| {
        steps.extend(more);
        steps
    };
    vec![
        (
            "raising-boosts-by-creatures-you-control",
            in_hand(vec![raising(vec![1]), Resolve, Observe(1)]),
            vec![
                "cast Hare Raising (the adventure) from hand targeting a creature you control",
                "the target gains vigilance until end of turn",
                "the target gets +X/+X, X the number of creatures you control (2: an opponent's creature is not counted)",
                "the resolved adventure is exiled",
            ],
        ),
        (
            "raising-counts-on-resolution",
            in_hand(vec![raising(vec![1]), Bounce(2), Resolve, Observe(1)]),
            vec![
                "X is counted as Hare Raising resolves: a creature that left before then is not counted",
            ],
        ),
        (
            "raising-counts-tokens",
            in_hand(with(head(), vec![raising(vec![1]), Resolve, Observe(1)])),
            vec!["creature tokens you control are counted (X = 5)"],
        ),
        (
            "raising-ends-at-end-of-turn",
            in_hand(vec![
                raising(vec![1]),
                Resolve,
                NextOwnMainPhase,
                Observe(1),
            ]),
            vec!["the boost and vigilance end at end of turn"],
        ),
        (
            "raising-opponents-creature-rejected",
            in_hand(vec![raising(vec![3])]),
            vec!["the target must be a creature you control"],
        ),
        (
            "raising-noncreature-rejected",
            in_hand(vec![raising(vec![4])]),
            vec!["the target must be a creature"],
        ),
        (
            "raising-needs-a-target",
            in_hand(vec![raising(vec![])]),
            vec!["Hare Raising cannot be cast without a target"],
        ),
        (
            "raising-one-target-only",
            in_hand(vec![raising(vec![1, 2])]),
            vec!["exactly one target"],
        ),
        (
            "raising-fizzles-to-graveyard",
            in_hand(vec![raising(vec![1]), Bounce(1), Resolve, cast(0)]),
            vec![
                "with its target gone Hare Raising does not resolve and goes to the graveyard, not exile",
                "the card cannot then be cast from the graveyard",
            ],
        ),
        (
            "cast-hare-from-exile-after-raising",
            in_hand(vec![
                raising(vec![1]),
                Resolve,
                cast(0),
                Resolve,
                Observe(0),
            ]),
            vec![
                "after the adventure, Pollen-Shield Hare may be cast from exile as the {1}{W} creature",
                "it enters as a 2/2 (the anthem does not boost a nontoken creature)",
            ],
        ),
        (
            "raising-is-sorcery-speed",
            in_hand(vec![Combat, raising(vec![1])]),
            vec!["Hare Raising is a sorcery: not during combat"],
        ),
        (
            "raising-only-on-your-turn",
            in_hand(vec![CastAdventureTargeting {
                index: 6,
                player: 1,
                targets: vec![3],
            }]),
            vec!["Hare Raising is a sorcery: not on an opponent's turn"],
        ),
        (
            "untargeted-adventure-cast-rejected",
            in_hand(vec![CastAdventure {
                index: 0,
                player: 0,
            }]),
            vec!["the targeted adventure needs its target chosen as it is cast"],
        ),
        (
            "anthem-boosts-your-creature-tokens",
            on_field(with(head(), vec![ObserveToken(0)])),
            vec![
                "creature tokens you control get +1/+1 (the 1/1 Rabbit tokens are 2/2)",
                "the anthem is static: no stack object",
            ],
        ),
        (
            "anthem-second-token",
            on_field(with(head(), vec![ObserveToken(1)])),
            vec!["every creature token you control gets +1/+1"],
        ),
        (
            "anthem-skips-nontoken-creatures",
            on_field(with(head(), vec![Observe(5)])),
            vec!["a nontoken creature (Head of the Homestead, 3/2) is not boosted"],
        ),
        (
            "anthem-skips-itself",
            on_field(vec![Observe(0)]),
            vec!["Pollen-Shield Hare itself is a nontoken creature: 2/2"],
        ),
        (
            "anthem-only-on-the-battlefield",
            in_hand(with(head(), vec![ObserveToken(0)])),
            vec!["in hand the Hare grants nothing: the tokens are 1/1"],
        ),
        (
            "anthem-ends-when-hare-leaves",
            on_field(with(head(), vec![Bounce(0), ObserveToken(0)])),
            vec!["once the Hare leaves the battlefield the tokens are 1/1 again"],
        ),
        (
            "anthem-skips-opponents-tokens",
            two_player(
                hare_world(TfZone::Hand, Some((1, TfZone::Battlefield))),
                with(head(), vec![ObserveToken(0)]),
            ),
            vec!["an opponent's Pollen-Shield Hare does not boost your tokens"],
        ),
        (
            "two-hares-stack",
            two_player(
                hare_world(TfZone::Battlefield, Some((0, TfZone::Battlefield))),
                with(head(), vec![ObserveToken(0)]),
            ),
            vec!["two Pollen-Shield Hares give your tokens +2/+2"],
        ),
        (
            "raising-from-opponents-hand-rejected",
            in_hand(vec![CastAdventureTargeting {
                index: 6,
                player: 0,
                targets: vec![1],
            }]),
            vec!["only the card's owner may cast its adventure, from their own hand"],
        ),
    ]
}

/// Scenarios for the card, `Some(vec![])` if it is one-faced, or `None` if its faces have an
/// unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::ModalLands => ("modal-lands", pathway_cases()),
        Shape::MonsterManual => ("monster-manual", manual_cases()),
        Shape::PollenShieldHare => ("pollen-shield-hare", hare_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::TwoFaced { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn set_main(state: &mut GameState) -> Result<(), EngineError> {
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()
}

fn world_card(
    world: &[game::CardInstanceId],
    index: usize,
) -> Result<game::CardInstanceId, EngineError> {
    world
        .get(index)
        .copied()
        .ok_or(EngineError::IllegalSelection)
}

fn add_mana(state: &mut GameState, player: usize, mana: &[ManaSymbol]) -> Result<(), EngineError> {
    for symbol in mana {
        let (color, shared, amount) = match *symbol {
            ManaSymbol::Generic(amount) => (ColoredMana::Colorless, game::Mana::Colorless, amount),
            ManaSymbol::White => (ColoredMana::White, game::Mana::White, 1),
            ManaSymbol::Blue => (ColoredMana::Blue, game::Mana::Blue, 1),
            ManaSymbol::Black => (ColoredMana::Black, game::Mana::Black, 1),
            ManaSymbol::Red => (ColoredMana::Red, game::Mana::Red, 1),
            // Hybrid {G/W} (Head of the Homestead) is paid with green.
            ManaSymbol::Green | ManaSymbol::HybridGreenWhite => {
                (ColoredMana::Green, game::Mana::Green, 1)
            }
            _ => return Err(EngineError::UnsupportedCost),
        };
        *state.players[player].mana.entry(color).or_default() += amount;
        state
            .game
            .player_mut(game::PlayerId::new(player as u32))
            .map_err(EngineError::Game)?
            .add_mana(shared, u32::from(amount))
            .map_err(EngineError::Game)?;
    }
    Ok(())
}

fn step_error(
    state: &mut GameState,
    world: &[game::CardInstanceId],
    step: &TfStep,
    observed: &mut Option<PermanentCharacteristics>,
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        TfStep::PlayLand { index, player } => state
            .play_land(
                world_card(world, *index)?,
                *player,
                game::EntryChoice::FirstLegal,
            )
            .err(),
        TfStep::PlayFace {
            index,
            player,
            face,
        } => state
            .play_land_face(
                world_card(world, *index)?,
                *player,
                *face,
                game::EntryChoice::FirstLegal,
            )
            .err(),
        TfStep::Activate {
            index,
            ability,
            player,
        } => {
            let card = world_card(world, *index)?;
            state
                .effective_definition(card)
                .and_then(|definition| {
                    let id = state.legacy_object_id(card)?;
                    state.activate(&definition, *ability, *player, id, &[], &[], None)
                })
                .err()
        }
        TfStep::AddMana { player, mana } => {
            add_mana(state, *player, mana)?;
            None
        }
        TfStep::CastAdventure { index, player } => state
            .cast_adventure(world_card(world, *index)?, *player)
            .err(),
        TfStep::CastPermanent { index, player } => {
            let card = world_card(world, *index)?;
            let cost = state
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?
                .mana_cost
                .clone();
            add_mana(state, *player, &cost)?;
            state.cast_permanent_paying_mana(card, *player).err()
        }
        TfStep::Resolve => state.resolve_top(None).err(),
        TfStep::ResolveMilledChoice(index) => state
            .resolve_top_with_milled_creature_choice(world_card(world, *index)?)
            .err(),
        TfStep::ResolvePut(cards) => {
            let choice = if cards.is_empty() {
                LibrarySearchChoice::Decline
            } else {
                LibrarySearchChoice::Select(
                    cards
                        .iter()
                        .map(|index| world_card(world, *index))
                        .collect::<Result<_, _>>()?,
                )
            };
            state.resolve_top_with_search_choice(None, choice).err()
        }
        TfStep::Counter => state.counter_top().err(),
        TfStep::Bounce(index) => {
            let card = world_card(world, *index)?;
            let owner = state.game.card(card).map_err(EngineError::Game)?.owner;
            state
                .game
                .move_card(card, game::Zone::Hand(owner))
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
        TfStep::Combat => {
            state.game.turn.phase = game::Phase::Combat;
            state.game.turn.step = game::Step::DeclareAttackers;
            state.sync_zone_counts()?;
            None
        }
        TfStep::NextOwnMainPhase => {
            for _ in 0..state.players.len() {
                state.end_turn();
            }
            set_main(state)?;
            None
        }
        TfStep::CastAdventureTargeting {
            index,
            player,
            targets,
        } => {
            let targets = targets
                .iter()
                .map(|target| state.legacy_object_id(world_card(world, *target)?))
                .collect::<Result<Vec<_>, _>>()?;
            state
                .cast_adventure_targeting(world_card(world, *index)?, *player, targets)
                .err()
        }
        TfStep::ResolveAll => {
            let mut error = None;
            for _ in 0..MAX_TWO_FACED_RESOLUTIONS {
                if state.stack.is_empty() {
                    break;
                }
                if let Err(failure) = state.resolve_top(None) {
                    error = Some(failure);
                    break;
                }
            }
            if error.is_none() && !state.stack.is_empty() {
                return Err(EngineError::Game(game::GameError::InvariantViolation(
                    "two-faced scenario exceeded its resolution bound".into(),
                )));
            }
            error
        }
        TfStep::Observe(index) => {
            let id = state.legacy_object_id(world_card(world, *index)?)?;
            *observed = Some(state.characteristics_for(&state.registered_sources(), id)?);
            None
        }
        TfStep::ObserveToken(ordinal) => {
            let card = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .nth(*ordinal)
                .ok_or(EngineError::IllegalSelection)?;
            let id = state.legacy_object_id(card)?;
            *observed = Some(state.characteristics_for(&state.registered_sources(), id)?);
            None
        }
    })
}

/// Bound on `TfStep::ResolveAll`'s resolutions.
const MAX_TWO_FACED_RESOLUTIONS: usize = 16;

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &TfScenario,
    world: &mut Vec<game::CardInstanceId>,
    observed: &mut Option<PermanentCharacteristics>,
) -> Result<Option<EngineError>, EngineError> {
    for entry in &case.world {
        let owner = game::PlayerId::new(entry.owner as u32);
        let zone = match entry.zone {
            TfZone::Battlefield => game::Zone::Battlefield,
            TfZone::Hand => game::Zone::Hand(owner),
            TfZone::Library => game::Zone::Library(owner),
        };
        let id = state.register_card(role_definition(under_test, entry.role), entry.owner, zone)?;
        if entry.zone == TfZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    // Library cards are listed top first: moving each to the bottom in listed order leaves
    // the first listed on top.
    for (entry, id) in case.world.iter().zip(world.iter()) {
        if entry.zone == TfZone::Library {
            state
                .game
                .move_within_library_to_bottom(game::PlayerId::new(entry.owner as u32), *id)
                .map_err(EngineError::Game)?;
        }
    }
    set_main(state)?;
    for step in &case.steps {
        if let Some(error) = step_error(state, world, step, observed)? {
            return Ok(Some(error));
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &TfScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    let mut observed = None;
    match run(&mut state, card, case, &mut world, &mut observed) {
        Ok(error) => snapshot(&state, error, observed.as_ref()),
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
    use crate::engine::Event;
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn pathway_card() -> CardDefinition {
        crate::generated::cragcrown_pathway::definition().clone()
    }

    fn manual_card() -> CardDefinition {
        crate::generated::monster_manual::definition().clone()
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

        fn mana(&self, color: ColoredMana) -> u8 {
            self.state.players[0].mana.get(&color).copied().unwrap_or(0)
        }

        fn name(&self, index: usize) -> &str {
            &self.state.definitions[&self.world[index]].name
        }
    }

    fn play(card: &CardDefinition, cases: Vec<Case>, id: &str) -> Played {
        let (_, case, _) = cases
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, &case, &mut world, &mut None).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn path(id: &str) -> Played {
        play(&pathway_card(), pathway_cases(), id)
    }

    fn manual(id: &str) -> Played {
        play(&manual_card(), manual_cases(), id)
    }

    fn graveyard() -> game::Zone {
        game::Zone::Graveyard(game::PlayerId::new(0))
    }

    fn hand() -> game::Zone {
        game::Zone::Hand(game::PlayerId::new(0))
    }

    #[test]
    fn pathway_plays_either_face_and_only_that_face_exists() {
        let front = path("front-face-taps-for-red");
        assert_eq!(front.error, None);
        assert_eq!(front.zone(0), game::Zone::Battlefield);
        assert_eq!(
            (front.mana(ColoredMana::Red), front.mana(ColoredMana::Green)),
            (1, 0)
        );
        assert_eq!(front.name(0), "Cragcrown Pathway");
        assert!(
            front.state.definitions[&front.world[0]]
                .other_face
                .is_none()
        );
        let back = path("back-face-taps-for-green");
        assert_eq!(back.error, None);
        assert_eq!(
            (back.mana(ColoredMana::Red), back.mana(ColoredMana::Green)),
            (0, 1)
        );
        assert_eq!(back.name(0), "Timbercrown Pathway");
        assert!(
            back.state
                .events
                .contains(&Event::FaceChosen(back.world[0], CardFace::Back))
        );
        assert!(back.state.stack.is_empty());
        assert!(path("back-face-lacks-the-front-ability").error.is_some());
        let untapped = path("back-face-enters-untapped");
        assert!(
            !untapped
                .state
                .game
                .object(untapped.world[0])
                .unwrap()
                .tapped
        );
    }

    #[test]
    fn pathway_face_choice_is_required_and_validated() {
        assert_eq!(
            path("missing-face-choice").error,
            Some(EngineError::MissingFaceChoice)
        );
        assert_eq!(
            path("wrong-face-on-one-faced-land").error,
            Some(EngineError::NotModalDoubleFaced)
        );
        assert_eq!(
            path("front-face-choice-on-one-faced-land").error,
            Some(EngineError::NotModalDoubleFaced)
        );
        let second = path("one-land-drop");
        assert!(second.error.is_some());
        assert_eq!(second.zone(1), hand());
        assert!(path("opponent-cannot-play-on-your-turn").error.is_some());
        assert!(path("not-during-combat").error.is_some());
        // A failed play leaves the card with both faces in hand.
        let failed = path("not-during-combat");
        assert!(
            failed.state.definitions[&failed.world[0]]
                .other_face
                .is_some()
        );
    }

    #[test]
    fn pathway_regains_both_faces_when_it_leaves() {
        for (id, red, green) in [
            ("regains-both-faces-after-leaving", 1, 0),
            ("back-again-after-leaving", 0, 1),
            ("second-copy-next-turn", 1, 1),
        ] {
            let played = path(id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(
                (
                    played.mana(ColoredMana::Red),
                    played.mana(ColoredMana::Green)
                ),
                (red, green),
                "{id}"
            );
        }
    }

    #[test]
    fn zoological_study_mills_five_and_returns_a_creature() {
        let only = manual("adventure-returns-the-only-milled-creature");
        assert_eq!(only.error, None);
        assert_eq!(only.zone(5), hand());
        for index in [4, 6, 7, 8] {
            assert_eq!(only.zone(index), graveyard());
        }
        assert_eq!(only.zone(9), game::Zone::Library(game::PlayerId::new(0)));
        assert_eq!(only.zone(0), game::Zone::Exile);
        assert_eq!(only.name(0), "Monster Manual");
        assert!(only.state.definitions[&only.world[0]].other_face.is_some());
        assert_eq!(
            manual("adventure-two-creatures-need-a-choice").error,
            Some(EngineError::MissingMilledCreatureChoice)
        );
        let chosen = manual("adventure-returns-the-chosen-creature");
        assert_eq!(chosen.error, None);
        assert_eq!(chosen.zone(6), hand());
        assert_eq!(chosen.zone(4), graveyard());
        for id in [
            "adventure-choice-must-be-milled",
            "adventure-choice-must-be-a-creature",
            "adventure-no-creature-rejects-a-choice",
        ] {
            assert_eq!(
                manual(id).error,
                Some(EngineError::IllegalSelection),
                "{id}"
            );
        }
        let none = manual("adventure-no-milled-creature");
        assert_eq!(none.error, None);
        assert_eq!(none.zone(9), game::Zone::Library(game::PlayerId::new(0)));
        let short = manual("adventure-short-library");
        assert_eq!(short.error, None);
        assert_eq!((short.zone(4), short.zone(5)), (graveyard(), hand()));
    }

    #[test]
    fn adventure_exile_casting_and_timing() {
        let cast = manual("cast-manual-from-exile-after-adventure");
        assert_eq!(cast.error, None);
        assert_eq!(cast.zone(0), game::Zone::Battlefield);
        assert!(
            cast.state
                .events
                .contains(&Event::CastFromAdventureExile(cast.world[0], 0))
        );
        assert!(cast.state.definitions[&cast.world[0]].other_face.is_none());
        assert_eq!(
            manual("adventure-not-cast-again-from-exile").error,
            Some(EngineError::IllegalSelection)
        );
        let countered = manual("countered-adventure-goes-to-graveyard");
        assert_eq!(countered.zone(0), graveyard());
        assert!(countered.error.is_some());
        for id in [
            "adventure-is-sorcery-speed-in-combat",
            "adventure-is-sorcery-speed-with-a-stack",
            "adventure-only-on-your-turn",
        ] {
            assert_eq!(
                manual(id).error,
                Some(EngineError::SorceryTimingRequired),
                "{id}"
            );
        }
        let from_hand = manual("cast-manual-from-hand");
        assert_eq!(from_hand.zone(0), game::Zone::Battlefield);
        assert_eq!(from_hand.error, Some(EngineError::NoAdventure));
        let bounced = manual("bounced-manual-has-its-adventure-again");
        assert_eq!(bounced.error, None);
        assert_eq!(bounced.zone(0), game::Zone::Exile);
    }

    #[test]
    fn monster_manual_puts_a_chosen_creature_at_instant_speed() {
        for id in [
            "put-chosen-creature",
            "put-at-instant-speed",
            "put-with-a-spell-on-the-stack",
        ] {
            let put = manual(id);
            assert_eq!(put.error, None, "{id}");
            assert_eq!(put.zone(1), game::Zone::Battlefield, "{id}");
        }
        let declined = manual("put-declined");
        assert_eq!(declined.error, None);
        assert_eq!(declined.zone(1), hand());
        assert!(manual("put-noncreature-rejected").error.is_some());
        let two = manual("put-only-one-creature");
        assert!(two.error.is_some());
        assert_eq!((two.zone(1), two.zone(4)), (hand(), hand()));
        let other = manual("put-the-other-creature");
        assert_eq!(
            (other.zone(1), other.zone(4)),
            (hand(), game::Zone::Battlefield)
        );
        assert!(manual("put-needs-mana").error.is_some());
        assert!(manual("put-needs-green").error.is_some());
        assert!(manual("put-taps-once").error.is_some());
        assert!(
            manual("manual-from-hand-has-no-ability-in-hand")
                .error
                .is_some()
        );
    }

    #[test]
    fn generated_definitions_validate() {
        pathway_card().validate().unwrap();
        manual_card().validate().unwrap();
        hare_card().validate().unwrap();
    }

    fn hare_card() -> CardDefinition {
        crate::generated::pollen_shield_hare::definition().clone()
    }

    /// (error, observed power, toughness, vigilance) of a Pollen-Shield Hare case.
    fn hare(id: &str) -> (Option<String>, Option<i32>, Option<i32>, Option<bool>) {
        let (_, case, _) = hare_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let snapshot = execute(&hare_card(), &case);
        (
            snapshot.activation_error,
            snapshot.permanent_power,
            snapshot.permanent_toughness,
            snapshot.permanent_vigilance,
        )
    }

    #[test]
    fn pollen_shield_hare_anthem_and_hare_raising() {
        let ok =
            |power, toughness, vigilance| (None, Some(power), Some(toughness), Some(vigilance));
        assert_eq!(
            hare("raising-boosts-by-creatures-you-control"),
            ok(4, 4, true)
        );
        assert_eq!(hare("raising-counts-on-resolution"), ok(3, 3, true));
        assert_eq!(hare("raising-counts-tokens"), ok(7, 7, true));
        assert_eq!(hare("raising-ends-at-end-of-turn"), ok(2, 2, false));
        assert_eq!(hare("cast-hare-from-exile-after-raising"), ok(2, 2, false));
        assert_eq!(hare("anthem-boosts-your-creature-tokens"), ok(2, 2, false));
        assert_eq!(hare("anthem-second-token"), ok(2, 2, false));
        assert_eq!(hare("anthem-skips-nontoken-creatures"), ok(3, 2, false));
        assert_eq!(hare("anthem-skips-itself"), ok(2, 2, false));
        assert_eq!(hare("anthem-only-on-the-battlefield"), ok(1, 1, false));
        assert_eq!(hare("anthem-ends-when-hare-leaves"), ok(1, 1, false));
        assert_eq!(hare("anthem-skips-opponents-tokens"), ok(1, 1, false));
        assert_eq!(hare("two-hares-stack"), ok(3, 3, false));
        for (id, error) in [
            ("raising-opponents-creature-rejected", "IllegalSelection"),
            ("raising-noncreature-rejected", "IllegalSelection"),
            ("raising-needs-a-target", "MissingTarget"),
            ("raising-one-target-only", "WrongSelectionCount"),
            ("raising-is-sorcery-speed", "SorceryTimingRequired"),
            ("raising-only-on-your-turn", "SorceryTimingRequired"),
            ("untargeted-adventure-cast-rejected", "MissingTarget"),
            ("raising-from-opponents-hand-rejected", "IllegalSelection"),
        ] {
            assert_eq!(hare(id).0.as_deref(), Some(error), "{id}");
        }
        // A fizzled adventure goes to the graveyard and cannot then be cast.
        let (_, case, _) = hare_cases()
            .into_iter()
            .find(|(name, _, _)| *name == "raising-fizzles-to-graveyard")
            .unwrap();
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, &hare_card(), &case, &mut world, &mut None).unwrap();
        assert!(error.is_some());
        assert_eq!(
            state.game.zone_of(world[0]).unwrap(),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        assert!(state.events.contains(&Event::AbilityFizzled));
    }

    #[test]
    fn two_faced_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in [
            (pathway_card(), 15, 6),
            (manual_card(), 26, 10),
            (hare_card(), 22, 11),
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
    fn unsupported_faces_fail_closed_to_the_definition_only() {
        let mut creature_back = pathway_card();
        if let Some(OtherFace::ModalBack(back)) = creature_back.other_face.as_deref_mut() {
            back.card_types = vec![CardType::Creature];
        }
        assert!(creature_back.validate().is_err());
        assert!(shape(&creature_back).is_none());
        let mut land_adventurer = manual_card();
        land_adventurer.card_types = vec![CardType::Land];
        assert!(land_adventurer.validate().is_err());
        assert!(shape(&land_adventurer).is_none());
    }
}
