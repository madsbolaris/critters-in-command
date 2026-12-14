//! Executed scenarios for two cards with no previously mapped ability constructor, each run in
//! a registered world (real card instances with definitions) through the engine's real paths:
//!
//! - Mole Module (`ir::is_mole_module_card`): "Menace. Whenever this Vehicle deals combat damage
//!   to a player, mill four cards. You may put a permanent card from among them onto the
//!   battlefield. Crew 2". Crew is activated with `GameState::activate` and a selection of
//!   creatures (total power, untapped, another creature you control; summoning sickness
//!   doesn't matter) and resolves through the stack; the crewed Vehicle is an artifact creature
//!   until end of turn (probed through `characteristics_for` and `can_attack`). Blocks are
//!   checked with `GameState::validate_blocks` (menace), combat damage with
//!   `GameState::deal_unblocked_combat_damage` (life loss, then the trigger on the stack), and
//!   the trigger resolves with the controller's choice (`resolve_top_with_search_choice`: the
//!   first milled permanent card, a chosen one, declining, or an illegal choice). The put card
//!   enters through the shared entry path (entry replacements, ETB triggers, Displaced
//!   Dinosaurs).
//! - Displaced Dinosaurs (`ir::is_displaced_dinosaurs_card`): "As a historic permanent you
//!   control enters, it becomes a 7/7 Dinosaur creature in addition to its other types."
//!   Permanents enter by being put onto the battlefield (`enter_battlefield`), cast
//!   (`cast_permanent`), or created as tokens; the animation applies only to historic
//!   permanents entering under Displaced's controller while Displaced is on the battlefield
//!   with its abilities, lasts as long as the object (also after Displaced leaves), makes the
//!   permanent a summoning-sick creature (its {T} mana ability can't be activated), and is
//!   layered by timestamp against Bello, Bard of the Brambles' animation.
//!
//! The whole shared game is snapshotted (zones in order, objects with tapped state,
//! controllers, crew and entry animations) together with every engine event, life totals, and
//! the probed permanent's characteristics and attack legality, so each mutation is killed by
//! executed behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves
//! only the definition scenario.

use super::activated::{world_card, world_definition};
use super::*;
use crate::game::CardInstanceId;
use crate::ir::{EntryReplacement, Supertype, TokenDefinition, Trigger, TriggerEvent};

/// A world card's role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VhRole {
    Plain,
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Bello, Bard of the Brambles (its generated definition).
    Bello,
    /// Displaced Dinosaurs (its generated definition), when the card under test is Mole Module.
    Displaced,
    /// Legendary (supertype).
    Legendary,
    /// Legendary, with "{T}: Add {G}.".
    LegendaryGreenSource,
    /// "{T}: Add {G}." (a mana ability).
    GreenSource,
    /// "{T}: Create a Treasure token." (a non-mana activated ability).
    TreasureMaker,
    /// "This enters tapped." (an entry replacement).
    EntersTapped,
    /// "When this enters, draw a card." (an ETB trigger).
    EtbDraw,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VhStep {
    /// Add mana to a player's pool.
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// End the turn (the next player becomes active), then go to that turn's precombat main.
    EndTurn,
    /// Put world card `index` onto the battlefield under `player`'s control by an effect.
    Put { index: usize, player: usize },
    /// Player casts world permanent card `index` from their hand.
    Cast { index: usize, player: usize },
    /// Player activates world permanent `index`'s first non-mana activated ability, selecting
    /// world permanents `crew` for its cost.
    Activate {
        index: usize,
        player: usize,
        crew: Vec<usize>,
    },
    /// Player activates world permanent `index`'s first mana ability.
    TapForMana { index: usize, player: usize },
    /// Check this block declaration: (attacker, blocker) world indexes.
    Blocks(Vec<(usize, usize)>),
    /// World permanent `attacker`, unblocked, deals combat damage to `defender`.
    Damage { attacker: usize, defender: usize },
    /// Resolve the top stack object with the first legal choice.
    Resolve,
    /// Resolve the top object declining the optional put.
    ResolveDecline,
    /// Resolve the top object choosing these world cards.
    ResolveSelect(Vec<usize>),
    /// Exile a world card.
    Exile(usize),
    /// World permanent `index` loses all abilities.
    RemoveAbilities(usize),
}

#[derive(Clone, Debug)]
pub struct VhScenario {
    pub players: usize,
    pub world: Vec<(WorldCard, VhRole)>,
    /// Filler instants registered at the bottom of every player's library, before the world's
    /// library cards (the last registered library card is on top).
    pub library: usize,
    /// World battlefield permanents that start summoning sick (all others don't).
    pub sick: Vec<usize>,
    pub steps: Vec<VhStep>,
    /// The world permanent whose characteristics and attack legality are snapshotted.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    MoleModule,
    DisplacedDinosaurs,
}

/// True if the ability has any part of this family.
fn is_family_ability(ability: &Ability) -> bool {
    matches!(ability.cost, Cost::CrewPower(_))
        || ability.trigger.as_ref().is_some_and(|trigger| {
            trigger.event == crate::ir::TriggerEvent::DealsCombatDamageToPlayer
        })
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::StaticSourceKeyword {
                    keyword: Keyword::Menace
                } | Effect::BecomesArtifactCreatureUntilEndOfTurn
                    | Effect::MillThenMayPutPermanentFromMilled { .. }
                    | Effect::HistoricEntersAsCreature { .. }
            )
        })
}

/// True if a sibling scenario family must leave this ability to `generate` here.
pub(super) fn owns_ability(ability: &Ability) -> bool {
    is_family_ability(ability)
}

/// True if a sibling scenario family must leave this card to `generate` here.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    card.abilities.iter().any(is_family_ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if !owns_card(card) {
        return Some(None);
    }
    if crate::ir::is_mole_module_card(card) {
        return Some(Some(Shape::MoleModule));
    }
    if crate::ir::is_displaced_dinosaurs_card(card) {
        return Some(Some(Shape::DisplacedDinosaurs));
    }
    None
}

fn entry(
    name: &str,
    card_types: Vec<CardType>,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, VhRole) {
    (world_card(name, card_types, owner, zone), VhRole::Plain)
}

fn role(mut entry: (WorldCard, VhRole), role: VhRole) -> (WorldCard, VhRole) {
    entry.1 = role;
    entry
}

fn sized(mut entry: (WorldCard, VhRole), power: i32, toughness: i32) -> (WorldCard, VhRole) {
    entry.0.power = power;
    entry.0.toughness = toughness;
    entry
}

fn noncreature(
    name: &str,
    card_type: CardType,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, VhRole) {
    sized(entry(name, vec![card_type], owner, zone), 0, 0)
}

fn creature(name: &str, power: i32, owner: usize, zone: WorldZone) -> (WorldCard, VhRole) {
    sized(
        entry(name, vec![CardType::Creature], owner, zone),
        power,
        power,
    )
}

fn under_test(owner: usize, zone: WorldZone) -> (WorldCard, VhRole) {
    role(
        entry("Card under test", vec![], owner, zone),
        VhRole::UnderTest,
    )
}

fn crew(index: usize, crew: Vec<usize>) -> VhStep {
    VhStep::Activate {
        index,
        player: 0,
        crew,
    }
}

fn put(index: usize) -> VhStep {
    VhStep::Put { index, player: 0 }
}

fn with(mut steps: Vec<VhStep>, more: impl IntoIterator<Item = VhStep>) -> Vec<VhStep> {
    steps.extend(more);
    steps
}

type Case = (&'static str, VhScenario, Vec<&'static str>);

// ---------------------------------------------------------------------------------------
// Mole Module
// ---------------------------------------------------------------------------------------

const MOLE: usize = 0;
const BEAR: usize = 1;
const CUB: usize = 2;
const CUB_TWO: usize = 3;
const RELIC: usize = 4;
const OPPONENT_BEAR: usize = 5;
const OPPONENT_WOLF: usize = 6;
const DISPLACED: usize = 7;
// Library, bottom to top: the top four are milled first-to-last as TOP, SECOND, THIRD, FOURTH.
const FIFTH: usize = 8;
const FOURTH: usize = 9;
const THIRD: usize = 10;
const SECOND: usize = 11;
const TOP: usize = 12;

/// The Mole Module world. Library order (top first): an instant, a creature card, a land card
/// that enters tapped, an artifact card with an ETB draw, then a creature card that is not
/// milled.
fn mole_world(displaced: WorldZone) -> Vec<(WorldCard, VhRole)> {
    vec![
        under_test(0, WorldZone::Battlefield),
        creature("Bear", 2, 0, WorldZone::Battlefield),
        creature("Cub", 1, 0, WorldZone::Battlefield),
        creature("Cub Two", 1, 0, WorldZone::Battlefield),
        noncreature("Relic", CardType::Artifact, 0, WorldZone::Battlefield),
        creature("Opponent Bear", 2, 1, WorldZone::Battlefield),
        creature("Opponent Wolf", 2, 1, WorldZone::Battlefield),
        role(creature("Displaced", 7, 0, displaced), VhRole::Displaced),
        creature("Unmilled Creature", 3, 0, WorldZone::Library),
        role(
            noncreature("Milled Relic", CardType::Artifact, 0, WorldZone::Library),
            VhRole::EtbDraw,
        ),
        role(
            noncreature("Milled Land", CardType::Land, 0, WorldZone::Library),
            VhRole::EntersTapped,
        ),
        creature("Milled Creature", 3, 0, WorldZone::Library),
        noncreature("Milled Instant", CardType::Instant, 0, WorldZone::Library),
    ]
}

fn mole_in(displaced: WorldZone, steps: Vec<VhStep>, probe: Option<usize>) -> VhScenario {
    VhScenario {
        players: 2,
        world: mole_world(displaced),
        library: 2,
        sick: vec![],
        steps,
        probe,
    }
}

fn mole(steps: Vec<VhStep>, probe: Option<usize>) -> VhScenario {
    mole_in(WorldZone::Hand, steps, probe)
}

/// Crew with the Bear and resolve.
fn crewed() -> Vec<VhStep> {
    vec![crew(MOLE, vec![BEAR]), VhStep::Resolve]
}

/// Crew, resolve, and deal combat damage to player 1 (the trigger is then on the stack).
fn connected() -> Vec<VhStep> {
    with(
        crewed(),
        [VhStep::Damage {
            attacker: MOLE,
            defender: 1,
        }],
    )
}

fn mole_cases() -> Vec<Case> {
    let mut sick_mole = mole(crewed(), Some(MOLE));
    sick_mole.sick = vec![MOLE];
    let mut sick_crew = mole(crewed(), Some(MOLE));
    sick_crew.sick = vec![BEAR];
    let mut tapped_crew = mole(crewed(), Some(MOLE));
    tapped_crew.world[BEAR].0.tapped = true;
    let mut short_library = mole(with(connected(), [VhStep::Resolve]), None);
    short_library.library = 0;
    short_library.world.truncate(SECOND);
    let mut bello = mole(vec![], Some(MOLE));
    bello.world[DISPLACED] = role(
        creature("Bello", 3, 0, WorldZone::Battlefield),
        VhRole::Bello,
    );
    vec![
        (
            "not-a-creature-until-crewed",
            mole(vec![], Some(MOLE)),
            vec!["crew.vehicle"],
        ),
        (
            "crew-makes-artifact-creature",
            mole(crewed(), Some(MOLE)),
            vec!["cost.crew", "effect.becomes-creature"],
        ),
        (
            "crew-uses-the-stack",
            mole(vec![crew(MOLE, vec![BEAR])], Some(MOLE)),
            vec!["cost.crew"],
        ),
        (
            "crew-needs-total-power-two",
            mole(vec![crew(MOLE, vec![CUB])], Some(MOLE)),
            vec!["cost.crew-power"],
        ),
        (
            "crew-sums-power",
            mole(
                vec![crew(MOLE, vec![CUB, CUB_TWO]), VhStep::Resolve],
                Some(MOLE),
            ),
            vec!["cost.crew-power"],
        ),
        (
            "crew-taps-every-chosen-creature",
            mole(
                vec![crew(MOLE, vec![BEAR, CUB]), VhStep::Resolve],
                Some(CUB),
            ),
            vec!["cost.crew"],
        ),
        (
            "summoning-sick-creature-can-crew",
            sick_crew,
            vec!["cost.crew-sickness"],
        ),
        (
            "tapped-creature-cannot-crew",
            tapped_crew,
            vec!["cost.crew-untapped"],
        ),
        (
            "noncreature-cannot-crew",
            mole(vec![crew(MOLE, vec![BEAR, RELIC])], Some(MOLE)),
            vec!["cost.crew-creature"],
        ),
        (
            "opponents-creature-cannot-crew",
            mole(vec![crew(MOLE, vec![OPPONENT_BEAR])], Some(MOLE)),
            vec!["cost.crew-yours"],
        ),
        (
            "cannot-crew-itself",
            mole(with(crewed(), [crew(MOLE, vec![MOLE])]), Some(MOLE)),
            vec!["cost.crew-another"],
        ),
        (
            "crew-ends-at-end-of-turn",
            mole(with(crewed(), [VhStep::EndTurn]), Some(MOLE)),
            vec!["effect.until-end-of-turn"],
        ),
        (
            "crewed-the-turn-it-entered-cannot-attack",
            sick_mole,
            vec!["crew.summoning-sickness"],
        ),
        (
            "uncrewed-deals-no-combat-damage",
            mole(
                vec![VhStep::Damage {
                    attacker: MOLE,
                    defender: 1,
                }],
                Some(MOLE),
            ),
            vec!["crew.vehicle"],
        ),
        (
            "menace-one-blocker-illegal",
            mole(
                with(crewed(), [VhStep::Blocks(vec![(MOLE, OPPONENT_BEAR)])]),
                Some(MOLE),
            ),
            vec!["keyword.menace"],
        ),
        (
            "menace-two-blockers-legal",
            mole(
                with(
                    crewed(),
                    [VhStep::Blocks(vec![
                        (MOLE, OPPONENT_BEAR),
                        (MOLE, OPPONENT_WOLF),
                    ])],
                ),
                Some(MOLE),
            ),
            vec!["keyword.menace"],
        ),
        (
            "combat-damage-triggers",
            mole(connected(), Some(MOLE)),
            vec!["trigger.combat-damage", "creature.power"],
        ),
        (
            "mills-four-puts-first-permanent",
            mole(with(connected(), [VhStep::Resolve]), Some(SECOND)),
            vec!["effect.mill-four", "effect.put-permanent"],
        ),
        (
            "puts-chosen-artifact-with-etb",
            mole(
                with(connected(), [VhStep::ResolveSelect(vec![FOURTH])]),
                Some(FOURTH),
            ),
            vec!["effect.put-permanent", "effect.put-entry-triggers"],
        ),
        (
            "puts-land-with-its-entry-replacement",
            mole(
                with(connected(), [VhStep::ResolveSelect(vec![THIRD])]),
                Some(THIRD),
            ),
            vec!["effect.put-permanent", "effect.put-entry-replacements"],
        ),
        (
            "may-decline",
            mole(with(connected(), [VhStep::ResolveDecline]), None),
            vec!["effect.may"],
        ),
        (
            "cannot-put-instant",
            mole(with(connected(), [VhStep::ResolveSelect(vec![TOP])]), None),
            vec!["effect.permanent-card"],
        ),
        (
            "cannot-put-unmilled-card",
            mole(
                with(connected(), [VhStep::ResolveSelect(vec![FIFTH])]),
                None,
            ),
            vec!["effect.from-among-milled"],
        ),
        (
            "cannot-put-two",
            mole(
                with(connected(), [VhStep::ResolveSelect(vec![SECOND, FOURTH])]),
                None,
            ),
            vec!["effect.put-one"],
        ),
        ("mills-what-it-can", short_library, vec!["effect.mill-four"]),
        (
            "resolves-after-mole-leaves",
            mole(
                with(connected(), [VhStep::Exile(MOLE), VhStep::Resolve]),
                Some(SECOND),
            ),
            vec!["effect.put-permanent"],
        ),
        (
            "abilities-removed-no-trigger",
            mole(
                with(
                    crewed(),
                    [
                        VhStep::RemoveAbilities(MOLE),
                        VhStep::Damage {
                            attacker: MOLE,
                            defender: 1,
                        },
                    ],
                ),
                Some(MOLE),
            ),
            vec!["trigger.combat-damage"],
        ),
        (
            "put-artifact-under-displaced-is-a-dinosaur",
            mole_in(
                WorldZone::Battlefield,
                with(connected(), [VhStep::ResolveSelect(vec![FOURTH])]),
                Some(FOURTH),
            ),
            vec!["effect.put-permanent", "effect.put-entry-replacements"],
        ),
        (
            "bello-animates-without-crew",
            bello,
            vec!["crew.vehicle", "creature.power"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Displaced Dinosaurs
// ---------------------------------------------------------------------------------------

const DINOSAURS: usize = 0;
const ARTIFACT: usize = 1;
const LEGEND: usize = 2;
const SAGA: usize = 3;
const LEGENDARY_CREATURE: usize = 4;
const ENCHANTMENT: usize = 5;
const PLAIN_CREATURE: usize = 6;
const ROCK: usize = 7;
const TREASURE_MAKER: usize = 8;
const BIG_ARTIFACT: usize = 9;
const BELLO: usize = 10;
const OLD_ARTIFACT: usize = 11;
const LEGENDARY_LAND: usize = 12;

fn displaced_world(dinosaurs: WorldZone, dinosaurs_owner: usize) -> Vec<(WorldCard, VhRole)> {
    let mut saga = noncreature("Saga", CardType::Enchantment, 0, WorldZone::Hand);
    saga.0.subtypes = vec![crate::ir::saga_subtype()];
    let mut big = noncreature("Big Artifact", CardType::Artifact, 0, WorldZone::Hand);
    big.0.mana_value = 4;
    let mut land = role(
        noncreature("Legendary Land", CardType::Land, 0, WorldZone::Hand),
        VhRole::LegendaryGreenSource,
    );
    land.0.mana_value = 0;
    let mut legendary_creature = role(
        creature("Legendary Creature", 2, 0, WorldZone::Hand),
        VhRole::Legendary,
    );
    legendary_creature.0.subtypes = vec![Subtype::Warrior];
    vec![
        under_test(dinosaurs_owner, dinosaurs),
        // Free to cast (`GameState::cast_permanent` casts only free permanents).
        {
            let mut artifact = noncreature("Artifact", CardType::Artifact, 0, WorldZone::Hand);
            artifact.0.mana_value = 0;
            artifact
        },
        role(
            noncreature("Legend", CardType::Enchantment, 0, WorldZone::Hand),
            VhRole::Legendary,
        ),
        saga,
        legendary_creature,
        noncreature("Enchantment", CardType::Enchantment, 0, WorldZone::Hand),
        creature("Plain Creature", 2, 0, WorldZone::Hand),
        role(
            noncreature("Rock", CardType::Artifact, 0, WorldZone::Hand),
            VhRole::GreenSource,
        ),
        role(
            noncreature(
                "Treasure Maker",
                CardType::Enchantment,
                0,
                WorldZone::Battlefield,
            ),
            VhRole::TreasureMaker,
        ),
        big,
        role(creature("Bello", 3, 0, WorldZone::Hand), VhRole::Bello),
        noncreature(
            "Old Artifact",
            CardType::Artifact,
            0,
            WorldZone::Battlefield,
        ),
        land,
    ]
}

fn displaced(steps: Vec<VhStep>, probe: Option<usize>) -> VhScenario {
    VhScenario {
        players: 2,
        world: displaced_world(WorldZone::Battlefield, 0),
        library: 2,
        sick: vec![],
        steps,
        probe,
    }
}

fn displaced_cases() -> Vec<Case> {
    let mut in_hand = displaced(vec![put(ARTIFACT)], Some(ARTIFACT));
    in_hand.world = displaced_world(WorldZone::Hand, 0);
    let mut theirs = displaced(vec![put(ARTIFACT)], Some(ARTIFACT));
    theirs.world = displaced_world(WorldZone::Battlefield, 1);
    let mut bello_first = displaced(vec![put(BIG_ARTIFACT)], Some(BIG_ARTIFACT));
    bello_first.world[BELLO].0.zone = WorldZone::Battlefield;
    // Bello is registered after Displaced and the other battlefield cards, but before the
    // artifact enters.
    vec![
        (
            "displaced-is-a-7-7-dinosaur",
            displaced(vec![], Some(DINOSAURS)),
            vec!["card.characteristics"],
        ),
        (
            "artifact-becomes-7-7-dinosaur",
            displaced(vec![put(ARTIFACT)], Some(ARTIFACT)),
            vec![
                "effect.creature",
                "effect.dinosaur",
                "effect.base-7-7",
                "historic.artifact",
            ],
        ),
        (
            "animated-artifact-is-summoning-sick",
            displaced(vec![put(ARTIFACT)], Some(ARTIFACT)),
            vec!["effect.creature"],
        ),
        (
            "legendary-becomes-7-7",
            displaced(vec![put(LEGEND)], Some(LEGEND)),
            vec!["historic.legendary"],
        ),
        (
            "saga-becomes-7-7",
            displaced(vec![put(SAGA)], Some(SAGA)),
            vec!["historic.saga"],
        ),
        (
            "legendary-creature-becomes-7-7-in-addition",
            displaced(vec![put(LEGENDARY_CREATURE)], Some(LEGENDARY_CREATURE)),
            vec!["effect.in-addition", "effect.base-7-7"],
        ),
        (
            "legendary-land-becomes-creature-land",
            displaced(vec![put(LEGENDARY_LAND)], Some(LEGENDARY_LAND)),
            vec!["effect.in-addition", "historic.legendary"],
        ),
        (
            "nonhistoric-enchantment-unaffected",
            displaced(vec![put(ENCHANTMENT)], Some(ENCHANTMENT)),
            vec!["historic.only"],
        ),
        (
            "nonhistoric-creature-unaffected",
            displaced(vec![put(PLAIN_CREATURE)], Some(PLAIN_CREATURE)),
            vec!["historic.only"],
        ),
        (
            "cast-artifact-becomes-7-7",
            displaced(
                vec![
                    VhStep::Cast {
                        index: ARTIFACT,
                        player: 0,
                    },
                    VhStep::Resolve,
                ],
                Some(ARTIFACT),
            ),
            vec!["effect.any-entry"],
        ),
        (
            "treasure-token-becomes-7-7",
            displaced(
                vec![
                    VhStep::Activate {
                        index: TREASURE_MAKER,
                        player: 0,
                        crew: vec![],
                    },
                    VhStep::Resolve,
                ],
                None,
            ),
            vec!["historic.token"],
        ),
        (
            "animated-rock-cannot-tap-for-mana",
            displaced(
                vec![
                    put(ROCK),
                    VhStep::TapForMana {
                        index: ROCK,
                        player: 0,
                    },
                ],
                Some(ROCK),
            ),
            vec!["effect.creature"],
        ),
        (
            "animated-legendary-land-cannot-tap-for-mana",
            displaced(
                vec![
                    put(LEGENDARY_LAND),
                    VhStep::TapForMana {
                        index: LEGENDARY_LAND,
                        player: 0,
                    },
                ],
                Some(LEGENDARY_LAND),
            ),
            vec!["effect.creature"],
        ),
        (
            "rock-taps-after-a-turn-cycle",
            displaced(
                vec![
                    put(ROCK),
                    VhStep::EndTurn,
                    VhStep::EndTurn,
                    VhStep::TapForMana {
                        index: ROCK,
                        player: 0,
                    },
                ],
                Some(ROCK),
            ),
            vec!["effect.creature"],
        ),
        (
            "already-on-battlefield-unaffected",
            displaced(vec![], Some(OLD_ARTIFACT)),
            vec!["effect.as-enters"],
        ),
        (
            "opponents-historic-unaffected",
            displaced(
                vec![VhStep::Put {
                    index: ARTIFACT,
                    player: 1,
                }],
                Some(ARTIFACT),
            ),
            vec!["effect.you-control"],
        ),
        (
            "opponents-displaced-ignores-yours",
            theirs,
            vec!["effect.you-control"],
        ),
        (
            "in-hand-does-nothing",
            in_hand,
            vec!["effect.on-battlefield"],
        ),
        (
            "abilities-removed-does-nothing",
            displaced(
                vec![VhStep::RemoveAbilities(DINOSAURS), put(ARTIFACT)],
                Some(ARTIFACT),
            ),
            vec!["effect.on-battlefield"],
        ),
        (
            "lasts-after-displaced-leaves",
            displaced(
                vec![put(ARTIFACT), VhStep::Exile(DINOSAURS)],
                Some(ARTIFACT),
            ),
            vec!["effect.duration"],
        ),
        (
            "ends-when-the-object-leaves",
            displaced(
                vec![
                    put(ARTIFACT),
                    VhStep::Exile(DINOSAURS),
                    VhStep::Exile(ARTIFACT),
                    put(ARTIFACT),
                ],
                Some(ARTIFACT),
            ),
            vec!["effect.duration"],
        ),
        (
            "earlier-bello-is-overridden",
            bello_first,
            vec!["effect.timestamp"],
        ),
        (
            "later-bello-overrides",
            displaced(vec![put(BIG_ARTIFACT), put(BELLO)], Some(BIG_ARTIFACT)),
            vec!["effect.timestamp"],
        ),
        (
            "later-bello-inactive-on-opponents-turn",
            displaced(
                vec![put(BIG_ARTIFACT), put(BELLO), VhStep::EndTurn],
                Some(BIG_ARTIFACT),
            ),
            vec!["effect.timestamp"],
        ),
        (
            "bello-itself-becomes-7-7",
            displaced(vec![put(BELLO)], Some(BELLO)),
            vec!["historic.legendary", "effect.base-7-7"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::MoleModule => ("mole-module", mole_cases()),
        Shape::DisplacedDinosaurs => ("displaced-dinosaurs", displaced_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::VehicleHistoric { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn plain_ability(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

fn world_entry_definition(
    card: &CardDefinition,
    entry: &WorldCard,
    role: VhRole,
) -> CardDefinition {
    match role {
        VhRole::UnderTest => return card.clone(),
        VhRole::Bello => {
            return crate::generated::bello_bard_of_the_brambles::definition().clone();
        }
        VhRole::Displaced => return crate::generated::displaced_dinosaurs::definition().clone(),
        _ => {}
    }
    let mut definition = world_definition(entry);
    match role {
        VhRole::Plain | VhRole::UnderTest | VhRole::Bello | VhRole::Displaced => {}
        VhRole::Legendary => definition.supertypes.push(Supertype::Legendary),
        VhRole::LegendaryGreenSource => {
            definition.supertypes.push(Supertype::Legendary);
            definition.abilities.push(plain_ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }],
            ));
        }
        VhRole::GreenSource => definition.abilities.push(plain_ability(
            AbilityKind::Mana,
            Cost::TapSource,
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        )),
        VhRole::TreasureMaker => definition.abilities.push(plain_ability(
            AbilityKind::Activated,
            Cost::TapSource,
            vec![Effect::CreateToken {
                token: TokenDefinition::treasure(),
                amount: 1,
            }],
        )),
        VhRole::EntersTapped => definition.abilities.push(plain_ability(
            AbilityKind::Replacement,
            Cost::None,
            vec![Effect::SelfEntry {
                replacement: EntryReplacement::AlwaysTapped,
            }],
        )),
        VhRole::EtbDraw => {
            let mut ability = plain_ability(
                AbilityKind::Triggered,
                Cost::None,
                vec![Effect::DrawCards { amount: 1 }],
            );
            ability.trigger = Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            });
            definition.abilities.push(ability);
        }
    }
    definition
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &VhScenario,
    world: &mut Vec<CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for owner in 0..case.players {
        for index in 0..case.library {
            let filler = world_card(
                &format!("Library {owner}-{index}"),
                vec![CardType::Instant],
                owner,
                WorldZone::Library,
            );
            state.register_card(
                world_definition(&filler),
                owner,
                game::Zone::Library(player(owner)),
            )?;
        }
    }
    for (index, (entry, role)) in case.world.iter().enumerate() {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = world_entry_definition(card, entry, *role);
        let id = state.register_card(definition, entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = case.sick.contains(&index);
            object.tapped = entry.tapped;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            VhStep::AddMana {
                player,
                color,
                amount,
            } => {
                *state.players[*player].mana.entry(*color).or_default() += amount;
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
                    .player_mut(game::PlayerId::new(*player as u32))
                    .map_err(EngineError::Game)?
                    .add_mana(shared, u32::from(*amount))
                    .map_err(EngineError::Game)?;
                None
            }
            VhStep::EndTurn => {
                state.end_turn();
                state.game.turn.phase = game::Phase::PrecombatMain;
                state.game.turn.step = game::Step::Main;
                // Cleanup ended the crew effect in the shared game; refresh the views.
                state.sync_zone_counts()?;
                None
            }
            VhStep::Put { index, player } => state
                .enter_battlefield(world[*index], *player, game::EntryChoice::FirstLegal, false)
                .err(),
            VhStep::Cast { index, player } => state.cast_permanent(world[*index], *player).err(),
            VhStep::Activate {
                index,
                player,
                crew,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                let selected = crew
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                match definition
                    .abilities
                    .iter()
                    .position(|ability| ability.kind == AbilityKind::Activated)
                {
                    Some(ability) => state
                        .activate(&definition, ability, *player, id, &selected, &[], None)
                        .err(),
                    None => Some(EngineError::UnknownAbility),
                }
            }
            VhStep::TapForMana { index, player } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                match definition
                    .abilities
                    .iter()
                    .position(|ability| ability.kind == AbilityKind::Mana)
                {
                    Some(ability) => state
                        .activate(&definition, ability, *player, id, &[], &[], None)
                        .err(),
                    None => Some(EngineError::UnknownAbility),
                }
            }
            VhStep::Blocks(blocks) => {
                let blocks = blocks
                    .iter()
                    .map(|(attacker, blocker)| {
                        Ok((
                            state.legacy_object_id(world[*attacker])?,
                            state.legacy_object_id(world[*blocker])?,
                        ))
                    })
                    .collect::<Result<Vec<_>, EngineError>>()?;
                state.validate_blocks(&blocks).err()
            }
            VhStep::Damage { attacker, defender } => {
                let id = state.legacy_object_id(world[*attacker])?;
                state.deal_unblocked_combat_damage(id, *defender).err()
            }
            VhStep::Resolve => state.resolve_top(None).err(),
            VhStep::ResolveDecline => state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
                .err(),
            VhStep::ResolveSelect(cards) => state
                .resolve_top_with_search_choice(
                    None,
                    LibrarySearchChoice::Select(cards.iter().map(|index| world[*index]).collect()),
                )
                .err(),
            VhStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            VhStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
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

pub(super) fn execute(card: &CardDefinition, case: &VhScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            // The probed permanent's characteristics and attack legality, if it is (still) on
            // the battlefield.
            let probed = case
                .probe
                .and_then(|index| world.get(index))
                .and_then(|card| state.registered_permanents.get(card))
                .copied();
            let characteristics = probed.and_then(|id| {
                state
                    .characteristics_for(&state.registered_sources(), id)
                    .ok()
            });
            let mut result = snapshot(&state, error, characteristics.as_ref());
            result.attack_legal = probed.and_then(|id| state.can_attack(id).ok());
            result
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

    fn mole_card() -> CardDefinition {
        crate::generated::mole_module::definition().clone()
    }

    fn displaced_card() -> CardDefinition {
        crate::generated::displaced_dinosaurs::definition().clone()
    }

    fn cards() -> [CardDefinition; 2] {
        [mole_card(), displaced_card()]
    }

    fn run_case(card: &CardDefinition, id: &str) -> ScenarioSnapshot {
        let scenario = generate_scenarios(card)
            .into_iter()
            .find(|scenario| scenario.id.ends_with(id))
            .unwrap_or_else(|| panic!("missing scenario {id}"));
        let ScenarioAction::VehicleHistoric { case } = &scenario.action else {
            panic!("{id} is not a vehicle/historic scenario");
        };
        execute(card, case)
    }

    fn game_json(snapshot: &ScenarioSnapshot) -> serde_json::Value {
        serde_json::from_str(
            snapshot
                .search_game_json
                .as_ref()
                .expect("registered world"),
        )
        .unwrap()
    }

    fn card_entry(snapshot: &ScenarioSnapshot, name: &str) -> serde_json::Value {
        game_json(snapshot)[0]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[1]["name"] == name)
            .unwrap_or_else(|| panic!("no card {name}"))
            .clone()
    }

    fn zone_of(snapshot: &ScenarioSnapshot, name: &str) -> String {
        card_entry(snapshot, name)[2].to_string()
    }

    fn is_creature(snapshot: &ScenarioSnapshot) -> bool {
        snapshot.permanent_card_types.contains(&CardType::Creature)
    }

    fn dinosaur_7_7(snapshot: &ScenarioSnapshot) -> bool {
        is_creature(snapshot)
            && snapshot
                .permanent_subtypes
                .contains(&crate::ir::dinosaur_subtype())
            && snapshot.permanent_power == Some(7)
            && snapshot.permanent_toughness == Some(7)
    }

    #[test]
    fn every_card_generates_only_this_family_and_passes() {
        for card in cards() {
            card.validate().unwrap();
            let scenarios = generate_scenarios(&card);
            let family = scenarios
                .iter()
                .filter(|scenario| {
                    matches!(scenario.action, ScenarioAction::VehicleHistoric { .. })
                })
                .count();
            assert!(family > 20, "{}", card.name);
            let others: Vec<_> = scenarios
                .iter()
                .skip(1)
                .filter(|scenario| {
                    !matches!(scenario.action, ScenarioAction::VehicleHistoric { .. })
                })
                .map(|scenario| scenario.id.clone())
                .collect();
            assert!(others.is_empty(), "{}: {others:?}", card.name);
            assert!(
                verify_scenarios(&card, &scenarios).is_empty(),
                "{}",
                card.name
            );
        }
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in cards() {
            let scenarios = generate_scenarios(&card);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 6, "{}: {}", card.name, mutations.len());
            let surviving: Vec<_> = mutations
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
                .collect();
            assert!(surviving.is_empty(), "{}: {surviving:?}", card.name);
        }
    }

    #[test]
    fn mole_module_crews_attacks_and_mills() {
        let card = mole_card();
        let idle = run_case(&card, "not-a-creature-until-crewed");
        assert_eq!(idle.permanent_card_types, [CardType::Artifact]);
        assert_eq!(idle.attack_legal, Some(false));
        let crewed = run_case(&card, "crew-makes-artifact-creature");
        assert_eq!(crewed.activation_error, None);
        assert_eq!(
            crewed.permanent_card_types,
            [CardType::Artifact, CardType::Creature]
        );
        assert_eq!(
            (crewed.permanent_power, crewed.permanent_toughness),
            (Some(6), Some(6))
        );
        assert_eq!(crewed.attack_legal, Some(true));
        assert_eq!(card_entry(&crewed, "Bear")[3]["tapped"], true);
        let pending = run_case(&card, "crew-uses-the-stack");
        assert_eq!(pending.stack_depth, 1);
        assert!(!is_creature(&pending));
        assert_eq!(
            run_case(&card, "crew-needs-total-power-two")
                .activation_error
                .as_deref(),
            Some("IllegalSelection")
        );
        assert!(is_creature(&run_case(&card, "crew-sums-power")));
        let both = run_case(&card, "crew-taps-every-chosen-creature");
        assert_eq!(card_entry(&both, "Cub")[3]["tapped"], true);
        assert!(is_creature(&run_case(
            &card,
            "summoning-sick-creature-can-crew"
        )));
        for id in [
            "tapped-creature-cannot-crew",
            "noncreature-cannot-crew",
            "opponents-creature-cannot-crew",
            "cannot-crew-itself",
            "menace-one-blocker-illegal",
            "uncrewed-deals-no-combat-damage",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("IllegalSelection"),
                "{id}"
            );
        }
        assert_eq!(
            run_case(&card, "menace-two-blockers-legal").activation_error,
            None
        );
        let ended = run_case(&card, "crew-ends-at-end-of-turn");
        assert_eq!(ended.permanent_card_types, [CardType::Artifact]);
        let sick = run_case(&card, "crewed-the-turn-it-entered-cannot-attack");
        assert!(is_creature(&sick));
        assert_eq!(sick.attack_legal, Some(false));
        let hit = run_case(&card, "combat-damage-triggers");
        assert_eq!(hit.life_totals, [40, 34]);
        assert_eq!(hit.stack_depth, 1);
        let put = run_case(&card, "mills-four-puts-first-permanent");
        assert_eq!(put.activation_error, None);
        assert_eq!(zone_of(&put, "Milled Creature"), "\"Battlefield\"");
        for name in ["Milled Instant", "Milled Land", "Milled Relic"] {
            assert!(zone_of(&put, name).contains("Graveyard"), "{name}");
        }
        assert!(zone_of(&put, "Unmilled Creature").contains("Library"));
        assert_eq!(card_entry(&put, "Milled Creature")[3]["controller"], 0);
        let relic = run_case(&card, "puts-chosen-artifact-with-etb");
        assert_eq!(zone_of(&relic, "Milled Relic"), "\"Battlefield\"");
        assert_eq!(relic.stack_depth, 1);
        assert!(!is_creature(&relic));
        let land = run_case(&card, "puts-land-with-its-entry-replacement");
        assert_eq!(zone_of(&land, "Milled Land"), "\"Battlefield\"");
        assert_eq!(card_entry(&land, "Milled Land")[3]["tapped"], true);
        let declined = run_case(&card, "may-decline");
        assert_eq!(declined.activation_error, None);
        assert!(zone_of(&declined, "Milled Creature").contains("Graveyard"));
        for id in [
            "cannot-put-instant",
            "cannot-put-unmilled-card",
            "cannot-put-two",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("IllegalSelection"),
                "{id}"
            );
        }
        let short = run_case(&card, "mills-what-it-can");
        assert_eq!(short.activation_error, None);
        assert_eq!(zone_of(&short, "Milled Land"), "\"Battlefield\"");
        assert_eq!(short.library_cards, 0);
        let gone = run_case(&card, "resolves-after-mole-leaves");
        assert_eq!(zone_of(&gone, "Milled Creature"), "\"Battlefield\"");
        let silent = run_case(&card, "abilities-removed-no-trigger");
        assert_eq!(silent.life_totals, [40, 34]);
        assert_eq!(silent.stack_depth, 0);
        let dinosaur = run_case(&card, "put-artifact-under-displaced-is-a-dinosaur");
        assert!(dinosaur_7_7(&dinosaur));
        let bello = run_case(&card, "bello-animates-without-crew");
        assert_eq!(bello.activation_error, None);
        assert_eq!(bello.permanent_power, Some(4));
        assert_eq!(bello.attack_legal, Some(true));
    }

    #[test]
    fn displaced_dinosaurs_animates_historic_entries() {
        let card = displaced_card();
        assert!(dinosaur_7_7(&run_case(
            &card,
            "displaced-is-a-7-7-dinosaur"
        )));
        let artifact = run_case(&card, "artifact-becomes-7-7-dinosaur");
        assert!(dinosaur_7_7(&artifact));
        assert_eq!(
            artifact.permanent_card_types,
            [CardType::Artifact, CardType::Creature]
        );
        assert_eq!(artifact.attack_legal, Some(false));
        for id in [
            "legendary-becomes-7-7",
            "saga-becomes-7-7",
            "legendary-land-becomes-creature-land",
            "cast-artifact-becomes-7-7",
            "lasts-after-displaced-leaves",
            "earlier-bello-is-overridden",
            "later-bello-inactive-on-opponents-turn",
            "bello-itself-becomes-7-7",
        ] {
            assert!(dinosaur_7_7(&run_case(&card, id)), "{id}");
        }
        let warrior = run_case(&card, "legendary-creature-becomes-7-7-in-addition");
        assert!(dinosaur_7_7(&warrior));
        assert!(warrior.permanent_subtypes.contains(&Subtype::Warrior));
        for id in [
            "nonhistoric-enchantment-unaffected",
            "nonhistoric-creature-unaffected",
            "already-on-battlefield-unaffected",
            "opponents-historic-unaffected",
            "opponents-displaced-ignores-yours",
            "in-hand-does-nothing",
            "abilities-removed-does-nothing",
            "ends-when-the-object-leaves",
        ] {
            assert!(!dinosaur_7_7(&run_case(&card, id)), "{id}");
        }
        assert_eq!(
            run_case(&card, "nonhistoric-creature-unaffected").permanent_power,
            Some(2)
        );
        let treasure = run_case(&card, "treasure-token-becomes-7-7");
        let token = card_entry(&treasure, "Treasure Token");
        assert_eq!(token[3]["entry_animations"][0]["power"], 7);
        for id in [
            "animated-rock-cannot-tap-for-mana",
            "animated-legendary-land-cannot-tap-for-mana",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("IllegalSelection"),
                "{id}"
            );
        }
        assert_eq!(
            run_case(&card, "rock-taps-after-a-turn-cycle").activation_error,
            None
        );
        let earlier = run_case(&card, "earlier-bello-is-overridden");
        assert_eq!(earlier.permanent_haste, Some(true));
        assert_eq!(earlier.attack_legal, Some(true));
        let later = run_case(&card, "later-bello-overrides");
        assert_eq!(
            (later.permanent_power, later.permanent_toughness),
            (Some(4), Some(4))
        );
        assert!(
            later
                .permanent_subtypes
                .contains(&crate::ir::dinosaur_subtype())
        );
        assert!(later.permanent_subtypes.contains(&Subtype::Elemental));
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let mut mole = mole_card();
        mole.subtypes.clear();
        let mut dinosaurs = displaced_card();
        dinosaurs.supertypes.push(Supertype::Legendary);
        for card in [mole, dinosaurs] {
            assert!(card.validate().is_err(), "{}", card.name);
            assert_eq!(generate_scenarios(&card).len(), 1, "{}", card.name);
        }
    }
}
