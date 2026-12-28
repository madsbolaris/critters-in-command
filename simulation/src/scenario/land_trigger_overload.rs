//! Executed scenarios for three cards with no previously mapped ability constructor, each run
//! in a registered world (real card instances with definitions) through the engine's real
//! paths:
//!
//! - Yavimaya, Cradle of Growth (`ir::is_yavimaya_card`): "Each land is a Forest in addition to
//!   its other land types." Every land (any controller, Yavimaya included) gets the Forest
//!   subtype (probed through `GameState::characteristics_for`, and through a "target Forest"
//!   activation) and the Forest's "{T}: Add {G}." (activated through
//!   `GameState::effective_definition`) unless it already has that exact ability; nonlands
//!   are unaffected; nothing applies while Yavimaya is in hand, gone, or without abilities.
//! - Burgeoning (`ir::is_burgeoning_card`): "Whenever an opponent plays a land, you may put a
//!   land card from your hand onto the battlefield." Lands are played with
//!   `GameState::play_land`; the trigger uses the stack and resolves with the controller's
//!   optional choice (`resolve_top_with_search_choice`: first land, a chosen land, decline, or
//!   an illegal nonland choice). Its controller's own land plays, lands put onto the
//!   battlefield by effects (including Burgeoning's own put), and a Burgeoning without
//!   abilities never trigger; the put land enters untapped under Burgeoning's controller.
//! - Vandalblast (`ir::is_vandalblast_card`): "Destroy target artifact you don't control.
//!   Overload {4}{R}." Cast with `GameState::cast_spell_with_choice` (target legality: an
//!   artifact, not yours, not hexproof; rechecked on resolution) or `cast_spell_overloaded`
//!   (the overload cost paid from the pool; on resolution every artifact the caster doesn't
//!   control is destroyed, hexproof included, indestructible excepted, decided on
//!   resolution).
//!
//! The whole shared game is snapshotted (zones in order, objects with tapped state and
//! controllers) together with every engine event, player 0's pool, and the probed permanent's
//! characteristics, so each mutation is killed by executed behavior. Unsupported shapes fail
//! closed: `generate` returns `None`, which leaves only the definition scenario.

use super::activated::{world_card, world_definition};
use super::*;
use crate::engine::ModeChoice;
use crate::game::CardInstanceId;
use crate::ir::{ObjectFilter, TargetSpec, Zone};

/// A world card's role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LtoRole {
    Plain,
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "{T}: Add {R}." (a mana ability).
    RedSource,
    /// "{T}: Add {G}." (a mana ability, exactly the Forest's intrinsic one).
    GreenSource,
    /// "{T}: Untap target Forest." (a non-mana activated ability whose target filter requires
    /// the Forest subtype).
    ForestUntapper,
    /// Hexproof (a static keyword).
    Hexproof,
    /// A commander (registered with the commander flag).
    Commander,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LtoStep {
    /// Add mana to a player's pool.
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// End the turn (the next player becomes active), then go to that turn's precombat main.
    EndTurn,
    /// Player plays world land `index` from their hand (the special action).
    PlayLand { index: usize, player: usize },
    /// Put world card `index` from its owner's hand onto the battlefield by an effect (not
    /// played).
    PutOntoBattlefield { index: usize, player: usize },
    /// Player activates world permanent `index`'s `nth` mana ability of its effective
    /// definition (own abilities, then granted ones).
    TapForMana {
        index: usize,
        player: usize,
        nth: usize,
    },
    /// Player activates world permanent `index`'s first non-mana activated ability targeting
    /// world permanents.
    Activate {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player casts world spell `index` normally targeting world permanents.
    Cast {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player casts world spell `index` for its overload cost.
    CastOverloaded { index: usize, player: usize },
    /// Resolve the top stack object with the first legal choice.
    Resolve,
    /// Resolve the top object declining the optional put.
    ResolveDecline,
    /// Resolve the top object choosing these world cards.
    ResolveSelect(Vec<usize>),
    /// Exile a world card.
    Exile(usize),
    /// `player` gains control of world permanent `index`.
    GainControl(usize, usize),
    /// World permanent `index` loses all abilities.
    RemoveAbilities(usize),
}

#[derive(Clone, Debug)]
pub struct LtoScenario {
    pub players: usize,
    pub world: Vec<(WorldCard, LtoRole)>,
    /// Filler cards registered in every player's library before the world's library cards.
    pub library: usize,
    pub steps: Vec<LtoStep>,
    /// The world permanent whose characteristics are snapshotted at the end, if any.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Yavimaya,
    Burgeoning,
    Vandalblast,
}

/// True if the ability has any part of this family.
fn is_family_ability(ability: &Ability) -> bool {
    // Crop Rotation's sacrifice cost belongs to `spells`.
    (ability.kind == AbilityKind::Spell
        && ability.cost != Cost::None
        && !crate::ir::is_crop_rotation_spell(ability))
        || crate::ir::is_vandalblast_spell(ability)
        || ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == crate::ir::TriggerEvent::OpponentPlaysLand)
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::AllLandsHaveBasicLandType { .. } | Effect::DestroyEach { .. }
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
    if crate::ir::is_yavimaya_card(card) {
        return Some(Some(Shape::Yavimaya));
    }
    if crate::ir::is_burgeoning_card(card) {
        return Some(Some(Shape::Burgeoning));
    }
    if crate::ir::is_vandalblast_card(card) {
        return Some(Some(Shape::Vandalblast));
    }
    None
}

fn entry(
    name: &str,
    card_types: Vec<CardType>,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, LtoRole) {
    (world_card(name, card_types, owner, zone), LtoRole::Plain)
}

fn role(mut entry: (WorldCard, LtoRole), role: LtoRole) -> (WorldCard, LtoRole) {
    entry.1 = role;
    entry
}

fn tapped(mut entry: (WorldCard, LtoRole)) -> (WorldCard, LtoRole) {
    entry.0.tapped = true;
    entry
}

fn under_test(owner: usize, zone: WorldZone) -> (WorldCard, LtoRole) {
    role(
        entry("Card under test", vec![], owner, zone),
        LtoRole::UnderTest,
    )
}

fn land(name: &str, owner: usize, zone: WorldZone, subtypes: Vec<Subtype>) -> (WorldCard, LtoRole) {
    let mut entry = entry(name, vec![CardType::Land], owner, zone);
    entry.0.subtypes = subtypes;
    entry.0.mana_value = 0;
    entry
}

fn mana(player: usize, color: ColoredMana, amount: u8) -> LtoStep {
    LtoStep::AddMana {
        player,
        color,
        amount,
    }
}

type Case = (&'static str, LtoScenario, Vec<&'static str>);

// ---------------------------------------------------------------------------------------
// Yavimaya, Cradle of Growth
// ---------------------------------------------------------------------------------------

const YAVIMAYA: usize = 0;
const OWN_MOUNTAIN: usize = 1;
const OWN_FOREST: usize = 2;
const OWN_PLAIN_LAND: usize = 3;
const OWN_RELIC: usize = 4;
const OPPONENT_LAND: usize = 5;
const UNTAPPER: usize = 6;
const LATE_LAND: usize = 7;

fn yavimaya_world(zone: WorldZone, controller: usize) -> Vec<(WorldCard, LtoRole)> {
    vec![
        under_test(controller, zone),
        role(
            land(
                "Own Mountain",
                0,
                WorldZone::Battlefield,
                vec![Subtype::Mountain],
            ),
            LtoRole::RedSource,
        ),
        role(
            land(
                "Own Forest",
                0,
                WorldZone::Battlefield,
                vec![Subtype::Forest],
            ),
            LtoRole::GreenSource,
        ),
        land("Own Plain Land", 0, WorldZone::Battlefield, vec![]),
        entry(
            "Own Relic",
            vec![CardType::Artifact],
            0,
            WorldZone::Battlefield,
        ),
        land("Opponent Land", 1, WorldZone::Battlefield, vec![]),
        role(
            entry(
                "Forest Untapper",
                vec![CardType::Artifact],
                0,
                WorldZone::Battlefield,
            ),
            LtoRole::ForestUntapper,
        ),
        land("Late Land", 0, WorldZone::Hand, vec![]),
    ]
}

fn yavimaya_in(zone: WorldZone, steps: Vec<LtoStep>, probe: Option<usize>) -> LtoScenario {
    LtoScenario {
        players: 2,
        world: yavimaya_world(zone, 0),
        library: 2,
        steps,
        probe,
    }
}

fn yavimaya(steps: Vec<LtoStep>, probe: Option<usize>) -> LtoScenario {
    yavimaya_in(WorldZone::Battlefield, steps, probe)
}

fn tap(index: usize, player: usize, nth: usize) -> LtoStep {
    LtoStep::TapForMana { index, player, nth }
}

fn untap_forest(target: usize) -> LtoStep {
    LtoStep::Activate {
        index: UNTAPPER,
        player: 0,
        targets: vec![target],
    }
}

fn yavimaya_cases() -> Vec<Case> {
    let mut tapped_world = yavimaya(vec![untap_forest(OWN_PLAIN_LAND), LtoStep::Resolve], None);
    tapped_world.world[OWN_PLAIN_LAND] = tapped(tapped_world.world[OWN_PLAIN_LAND].clone());
    let mut opponent_yavimaya = yavimaya(vec![tap(OWN_PLAIN_LAND, 0, 0)], Some(OWN_PLAIN_LAND));
    opponent_yavimaya.world = yavimaya_world(WorldZone::Battlefield, 1);
    vec![
        (
            "yavimaya-taps-for-green",
            yavimaya(vec![tap(YAVIMAYA, 0, 0)], Some(YAVIMAYA)),
            vec!["effect.land-type", "effect.intrinsic-mana"],
        ),
        (
            "plain-land-taps-for-green",
            yavimaya(vec![tap(OWN_PLAIN_LAND, 0, 0)], Some(OWN_PLAIN_LAND)),
            vec!["effect.land-type", "effect.intrinsic-mana"],
        ),
        (
            "mountain-keeps-red",
            yavimaya(vec![tap(OWN_MOUNTAIN, 0, 0)], Some(OWN_MOUNTAIN)),
            vec!["effect.in-addition"],
        ),
        (
            "mountain-also-taps-for-green",
            yavimaya(vec![tap(OWN_MOUNTAIN, 0, 1)], Some(OWN_MOUNTAIN)),
            vec!["effect.intrinsic-mana", "effect.in-addition"],
        ),
        (
            "forest-gets-no-second-ability",
            yavimaya(vec![tap(OWN_FOREST, 0, 1)], Some(OWN_FOREST)),
            vec!["effect.intrinsic-mana-once"],
        ),
        (
            "forest-taps-once-for-green",
            yavimaya(vec![tap(OWN_FOREST, 0, 0)], Some(OWN_FOREST)),
            vec!["effect.intrinsic-mana-once"],
        ),
        (
            "opponents-land-taps-for-green",
            yavimaya(vec![tap(OPPONENT_LAND, 1, 0)], Some(OPPONENT_LAND)),
            vec!["effect.all-lands"],
        ),
        (
            "opponents-yavimaya-affects-your-lands",
            opponent_yavimaya,
            vec!["effect.all-lands"],
        ),
        (
            "nonland-unaffected",
            yavimaya(vec![tap(OWN_RELIC, 0, 0)], Some(OWN_RELIC)),
            vec!["filter.land"],
        ),
        (
            "targetable-as-forest",
            tapped_world,
            vec!["effect.land-type"],
        ),
        (
            "nonland-not-a-forest-target",
            yavimaya(vec![untap_forest(OWN_RELIC)], None),
            vec!["filter.land"],
        ),
        (
            "in-hand-does-nothing",
            yavimaya_in(
                WorldZone::Hand,
                vec![tap(OWN_PLAIN_LAND, 0, 0)],
                Some(OWN_PLAIN_LAND),
            ),
            vec!["duration.source"],
        ),
        (
            "in-hand-not-a-forest-target",
            yavimaya_in(WorldZone::Hand, vec![untap_forest(OWN_PLAIN_LAND)], None),
            vec!["duration.source"],
        ),
        (
            "played-then-applies",
            yavimaya_in(
                WorldZone::Hand,
                vec![
                    LtoStep::PlayLand {
                        index: YAVIMAYA,
                        player: 0,
                    },
                    tap(OWN_PLAIN_LAND, 0, 0),
                ],
                Some(OWN_PLAIN_LAND),
            ),
            vec!["duration.source"],
        ),
        (
            "late-land-is-a-forest",
            yavimaya(
                vec![
                    LtoStep::PlayLand {
                        index: LATE_LAND,
                        player: 0,
                    },
                    tap(LATE_LAND, 0, 0),
                ],
                Some(LATE_LAND),
            ),
            vec!["effect.all-lands"],
        ),
        (
            "gone-does-nothing",
            yavimaya(
                vec![LtoStep::Exile(YAVIMAYA), tap(OWN_PLAIN_LAND, 0, 0)],
                Some(OWN_PLAIN_LAND),
            ),
            vec!["duration.source"],
        ),
        (
            "abilities-removed-does-nothing",
            yavimaya(
                vec![
                    LtoStep::RemoveAbilities(YAVIMAYA),
                    tap(OWN_PLAIN_LAND, 0, 0),
                ],
                Some(OWN_PLAIN_LAND),
            ),
            vec!["duration.source", "effect.ability-removal"],
        ),
        (
            "probe-yavimaya-only",
            yavimaya(vec![], Some(YAVIMAYA)),
            vec!["effect.land-type"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Burgeoning
// ---------------------------------------------------------------------------------------

const BURGEONING: usize = 0;
const OWN_CREATURE_CARD: usize = 1;
const OWN_LAND: usize = 2;
const OWN_LAND_TWO: usize = 3;
const OPPONENT_HAND_LAND: usize = 4;
const OPPONENT_HAND_LAND_TWO: usize = 5;
const OWN_HAND_PLAYABLE: usize = 6;
const OPPONENT_BURGEONING: usize = 7;
const OPPONENT_CREATURE_CARD: usize = 8;

fn burgeoning_world() -> Vec<(WorldCard, LtoRole)> {
    vec![
        under_test(0, WorldZone::Battlefield),
        entry(
            "Own Creature Card",
            vec![CardType::Creature],
            0,
            WorldZone::Hand,
        ),
        land("Own Land", 0, WorldZone::Hand, vec![]),
        land("Own Land Two", 0, WorldZone::Hand, vec![Subtype::Forest]),
        land("Opponent Land", 1, WorldZone::Hand, vec![]),
        land("Opponent Land Two", 1, WorldZone::Hand, vec![]),
        land("Own Playable Land", 0, WorldZone::Hand, vec![]),
        under_test(1, WorldZone::Hand),
        entry(
            "Opponent Creature Card",
            vec![CardType::Creature],
            1,
            WorldZone::Hand,
        ),
    ]
}

fn burgeoning(steps: Vec<LtoStep>) -> LtoScenario {
    LtoScenario {
        players: 2,
        world: burgeoning_world(),
        library: 2,
        steps,
        probe: None,
    }
}

/// Player 1's turn begins and they play a land.
fn opponent_plays() -> Vec<LtoStep> {
    vec![
        LtoStep::EndTurn,
        LtoStep::PlayLand {
            index: OPPONENT_HAND_LAND,
            player: 1,
        },
    ]
}

fn with(mut steps: Vec<LtoStep>, more: impl IntoIterator<Item = LtoStep>) -> Vec<LtoStep> {
    steps.extend(more);
    steps
}

fn burgeoning_cases() -> Vec<Case> {
    // Player 1's own Burgeoning on the battlefield too (it entered without being played).
    let both = |steps: Vec<LtoStep>| {
        burgeoning(with(
            vec![LtoStep::PutOntoBattlefield {
                index: OPPONENT_BURGEONING,
                player: 1,
            }],
            steps,
        ))
    };
    vec![
        (
            "opponent-land-puts-first-land",
            burgeoning(with(opponent_plays(), [LtoStep::Resolve])),
            vec![
                "trigger.opponent-plays-land",
                "effect.put-from-hand",
                "filter.land-card",
            ],
        ),
        (
            "trigger-uses-the-stack",
            burgeoning(opponent_plays()),
            vec!["trigger.opponent-plays-land", "ability.stack"],
        ),
        (
            "may-decline",
            burgeoning(with(opponent_plays(), [LtoStep::ResolveDecline])),
            vec!["effect.optional"],
        ),
        (
            "chooses-the-second-land",
            burgeoning(with(
                opponent_plays(),
                [LtoStep::ResolveSelect(vec![OWN_LAND_TWO])],
            )),
            vec!["effect.put-from-hand", "effect.choice"],
        ),
        (
            "only-one-land",
            burgeoning(with(
                opponent_plays(),
                [LtoStep::ResolveSelect(vec![OWN_LAND, OWN_LAND_TWO])],
            )),
            vec!["effect.maximum"],
        ),
        (
            "not-a-creature-card",
            burgeoning(with(
                opponent_plays(),
                [LtoStep::ResolveSelect(vec![OWN_CREATURE_CARD])],
            )),
            vec!["filter.land-card"],
        ),
        (
            "not-an-opponents-card",
            burgeoning(with(
                opponent_plays(),
                [LtoStep::ResolveSelect(vec![OPPONENT_HAND_LAND_TWO])],
            )),
            vec!["effect.put-from-hand"],
        ),
        (
            "own-land-play-does-not-trigger",
            burgeoning(vec![LtoStep::PlayLand {
                index: OWN_HAND_PLAYABLE,
                player: 0,
            }]),
            vec!["trigger.opponent-plays-land"],
        ),
        (
            "land-put-by-effect-does-not-trigger",
            burgeoning(vec![
                LtoStep::EndTurn,
                LtoStep::PutOntoBattlefield {
                    index: OPPONENT_HAND_LAND,
                    player: 1,
                },
            ]),
            vec!["trigger.opponent-plays-land"],
        ),
        (
            "opponent-nonland-entry-does-not-trigger",
            burgeoning(vec![
                LtoStep::EndTurn,
                LtoStep::PutOntoBattlefield {
                    index: OPPONENT_CREATURE_CARD,
                    player: 1,
                },
            ]),
            vec!["trigger.opponent-plays-land"],
        ),
        (
            "put-land-is-not-played",
            both(with(opponent_plays(), [LtoStep::Resolve])),
            vec!["trigger.opponent-plays-land", "effect.put-from-hand"],
        ),
        (
            "opponents-burgeoning-on-your-land",
            both(vec![
                LtoStep::PlayLand {
                    index: OWN_HAND_PLAYABLE,
                    player: 0,
                },
                LtoStep::Resolve,
            ]),
            vec!["trigger.opponent-plays-land", "effect.put-from-hand"],
        ),
        (
            "resolves-after-source-leaves",
            burgeoning(with(
                opponent_plays(),
                [LtoStep::Exile(BURGEONING), LtoStep::Resolve],
            )),
            vec!["ability.stack"],
        ),
        (
            "abilities-removed-does-not-trigger",
            burgeoning(with(
                vec![LtoStep::RemoveAbilities(BURGEONING)],
                opponent_plays(),
            )),
            vec!["trigger.opponent-plays-land", "effect.ability-removal"],
        ),
        (
            "control-changed-follows-controller",
            burgeoning(with(
                vec![LtoStep::GainControl(BURGEONING, 1)],
                opponent_plays(),
            )),
            vec!["trigger.opponent-plays-land"],
        ),
        (
            "stolen-triggers-on-original-owner",
            burgeoning(vec![
                LtoStep::GainControl(BURGEONING, 1),
                LtoStep::PlayLand {
                    index: OWN_HAND_PLAYABLE,
                    player: 0,
                },
                LtoStep::Resolve,
            ]),
            vec!["trigger.opponent-plays-land", "effect.put-from-hand"],
        ),
        (
            "two-land-plays-two-triggers",
            burgeoning({
                let mut steps = opponent_plays();
                steps.extend([
                    LtoStep::Resolve,
                    LtoStep::EndTurn,
                    LtoStep::EndTurn,
                    LtoStep::PlayLand {
                        index: OPPONENT_HAND_LAND_TWO,
                        player: 1,
                    },
                    LtoStep::Resolve,
                ]);
                steps
            }),
            vec!["trigger.opponent-plays-land"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Vandalblast
// ---------------------------------------------------------------------------------------

const VANDALBLAST: usize = 0;
const OPPONENT_RELIC: usize = 1;
const OPPONENT_RELIC_TWO: usize = 2;
const OWN_ARTIFACT: usize = 3;
const OPPONENT_CREATURE: usize = 4;
const OPPONENT_INDESTRUCTIBLE: usize = 5;
const OPPONENT_HEXPROOF: usize = 6;
const OPPONENT_ENCHANTMENT: usize = 7;

fn vandalblast_world() -> Vec<(WorldCard, LtoRole)> {
    let mut indestructible = entry(
        "Opponent Indestructible Relic",
        vec![CardType::Artifact],
        1,
        WorldZone::Battlefield,
    );
    indestructible.0.indestructible = true;
    vec![
        under_test(0, WorldZone::Hand),
        entry(
            "Opponent Relic",
            vec![CardType::Artifact],
            1,
            WorldZone::Battlefield,
        ),
        entry(
            "Opponent Relic Two",
            vec![CardType::Artifact, CardType::Creature],
            1,
            WorldZone::Battlefield,
        ),
        entry(
            "Own Artifact",
            vec![CardType::Artifact],
            0,
            WorldZone::Battlefield,
        ),
        entry(
            "Opponent Creature",
            vec![CardType::Creature],
            1,
            WorldZone::Battlefield,
        ),
        indestructible,
        role(
            entry(
                "Opponent Hexproof Relic",
                vec![CardType::Artifact],
                1,
                WorldZone::Battlefield,
            ),
            LtoRole::Hexproof,
        ),
        entry(
            "Opponent Enchantment",
            vec![CardType::Enchantment],
            1,
            WorldZone::Battlefield,
        ),
    ]
}

fn vandalblast(steps: Vec<LtoStep>) -> LtoScenario {
    LtoScenario {
        players: 2,
        world: vandalblast_world(),
        library: 2,
        steps,
        probe: None,
    }
}

fn cast_at(target: usize) -> LtoStep {
    LtoStep::Cast {
        index: VANDALBLAST,
        player: 0,
        targets: vec![target],
    }
}

/// Exactly {4}{R} for player 0.
fn overload_mana() -> Vec<LtoStep> {
    vec![
        mana(0, ColoredMana::Colorless, 4),
        mana(0, ColoredMana::Red, 1),
    ]
}

fn overload() -> LtoStep {
    LtoStep::CastOverloaded {
        index: VANDALBLAST,
        player: 0,
    }
}

fn vandalblast_cases() -> Vec<Case> {
    let mut commander = vandalblast(with(overload_mana(), [overload(), LtoStep::Resolve]));
    commander.world[OPPONENT_RELIC].1 = LtoRole::Commander;
    vec![
        (
            "destroys-target-opponent-artifact",
            vandalblast(vec![cast_at(OPPONENT_RELIC), LtoStep::Resolve]),
            vec!["effect.destroy-target", "target.artifact-you-dont-control"],
        ),
        (
            "destroys-artifact-creature",
            vandalblast(vec![cast_at(OPPONENT_RELIC_TWO), LtoStep::Resolve]),
            vec!["target.artifact-you-dont-control"],
        ),
        (
            "normal-cast-uses-the-stack",
            vandalblast(vec![cast_at(OPPONENT_RELIC)]),
            vec!["spell.stack"],
        ),
        (
            "cannot-target-own-artifact",
            vandalblast(vec![cast_at(OWN_ARTIFACT)]),
            vec!["target.artifact-you-dont-control"],
        ),
        (
            "cannot-target-creature",
            vandalblast(vec![cast_at(OPPONENT_CREATURE)]),
            vec!["target.artifact-you-dont-control"],
        ),
        (
            "cannot-target-enchantment",
            vandalblast(vec![cast_at(OPPONENT_ENCHANTMENT)]),
            vec!["target.artifact-you-dont-control"],
        ),
        (
            "cannot-target-hexproof",
            vandalblast(vec![cast_at(OPPONENT_HEXPROOF)]),
            vec!["target.hexproof"],
        ),
        (
            "needs-a-target",
            vandalblast(vec![LtoStep::Cast {
                index: VANDALBLAST,
                player: 0,
                targets: vec![],
            }]),
            vec!["target.artifact-you-dont-control"],
        ),
        (
            "indestructible-target-survives",
            vandalblast(vec![cast_at(OPPONENT_INDESTRUCTIBLE), LtoStep::Resolve]),
            vec!["effect.destroy-target"],
        ),
        (
            "target-gone-fizzles",
            vandalblast(vec![
                cast_at(OPPONENT_RELIC),
                LtoStep::Exile(OPPONENT_RELIC),
                LtoStep::Resolve,
            ]),
            vec!["target.recheck"],
        ),
        (
            "target-now-yours-fizzles",
            vandalblast(vec![
                cast_at(OPPONENT_RELIC),
                LtoStep::GainControl(OPPONENT_RELIC, 0),
                LtoStep::Resolve,
            ]),
            vec!["target.recheck"],
        ),
        (
            "overload-destroys-each",
            vandalblast(with(overload_mana(), [overload(), LtoStep::Resolve])),
            vec!["effect.destroy-each", "cost.overload", "overload.no-target"],
        ),
        (
            "overload-uses-the-stack",
            vandalblast(with(overload_mana(), [overload()])),
            vec!["spell.stack", "cost.overload"],
        ),
        (
            "overload-short-one-generic",
            vandalblast(vec![
                mana(0, ColoredMana::Colorless, 3),
                mana(0, ColoredMana::Red, 1),
                overload(),
            ]),
            vec!["cost.overload"],
        ),
        (
            "overload-needs-red",
            vandalblast(vec![
                mana(0, ColoredMana::Colorless, 4),
                mana(0, ColoredMana::Green, 1),
                overload(),
            ]),
            vec!["cost.overload"],
        ),
        (
            "overload-generic-paid-with-red",
            vandalblast(vec![
                mana(0, ColoredMana::Red, 5),
                overload(),
                LtoStep::Resolve,
            ]),
            vec!["cost.overload"],
        ),
        (
            "overload-with-spare-mana",
            vandalblast(vec![
                mana(0, ColoredMana::Colorless, 5),
                mana(0, ColoredMana::Red, 2),
                overload(),
            ]),
            vec!["cost.overload"],
        ),
        (
            "overload-decided-on-resolution",
            vandalblast(with(
                overload_mana(),
                [
                    overload(),
                    LtoStep::GainControl(OWN_ARTIFACT, 1),
                    LtoStep::GainControl(OPPONENT_RELIC, 0),
                    LtoStep::Resolve,
                ],
            )),
            vec!["effect.destroy-each"],
        ),
        (
            "overload-commander-fails-closed",
            commander,
            vec!["effect.destroy-each"],
        ),
    ]
}

/// Scenarios for the family, `Some(vec![])` if the card has none of its parts, or `None` if it
/// has an unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Yavimaya => ("yavimaya", yavimaya_cases()),
        Shape::Burgeoning => ("burgeoning", burgeoning_cases()),
        Shape::Vandalblast => ("vandalblast", vandalblast_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::LandTriggerOverload { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn single_mana(mana: ManaSymbol) -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddMana { mana, amount: 1 }],
    }
}

fn world_entry_definition(
    card: &CardDefinition,
    entry: &WorldCard,
    role: LtoRole,
) -> CardDefinition {
    if role == LtoRole::UnderTest {
        return card.clone();
    }
    let mut definition = world_definition(entry);
    match role {
        LtoRole::Plain | LtoRole::UnderTest | LtoRole::Commander => {}
        LtoRole::RedSource => definition.abilities.push(single_mana(ManaSymbol::Red)),
        LtoRole::GreenSource => definition.abilities.push(single_mana(ManaSymbol::Green)),
        LtoRole::Hexproof => definition.abilities.push(Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Hexproof,
            }],
        }),
        LtoRole::ForestUntapper => definition.abilities.push(Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![TargetSpec {
                zones: vec![Zone::Battlefield],
                filter: ObjectFilter {
                    controller: None,
                    owner: None,
                    card_types: vec![],
                    subtypes: vec![Subtype::Forest],
                    excluded_card_types: vec![],
                    excluded_subtypes: vec![],
                    token: None,
                    basic: None,
                    minimum_mana_value: None,
                    maximum_mana_value: None,
                    land_alternative_nonbasic: false,
                    keyword: None,
                    combat: None,
                },
                minimum: 1,
                maximum: 1,
            }],
            effects: vec![Effect::UntapTarget],
        }),
    }
    definition
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &LtoScenario,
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
    for (entry, role) in &case.world {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = world_entry_definition(card, entry, *role);
        let id = state.register_card_with_commander(
            definition,
            entry.owner,
            zone,
            *role == LtoRole::Commander,
        )?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            LtoStep::AddMana {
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
            LtoStep::EndTurn => {
                state.end_turn();
                state.game.turn.phase = game::Phase::PrecombatMain;
                state.game.turn.step = game::Step::Main;
                None
            }
            LtoStep::PlayLand { index, player } => state
                .play_land(world[*index], *player, game::EntryChoice::FirstLegal)
                .err(),
            LtoStep::PutOntoBattlefield { index, player } => state
                .enter_battlefield(world[*index], *player, game::EntryChoice::FirstLegal, false)
                .err(),
            LtoStep::TapForMana { index, player, nth } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                match definition
                    .abilities
                    .iter()
                    .enumerate()
                    .filter(|(_, ability)| ability.kind == AbilityKind::Mana)
                    .nth(*nth)
                {
                    Some((ability, _)) => state
                        .activate(&definition, ability, *player, id, &[], &[], None)
                        .err(),
                    None => Some(EngineError::UnknownAbility),
                }
            }
            LtoStep::Activate {
                index,
                player,
                targets,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                let targets = targets
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                match definition
                    .abilities
                    .iter()
                    .position(|ability| ability.kind == AbilityKind::Activated)
                {
                    Some(ability) => state
                        .activate(&definition, ability, *player, id, &[], &targets, None)
                        .err(),
                    None => Some(EngineError::UnknownAbility),
                }
            }
            LtoStep::Cast {
                index,
                player,
                targets,
            } => {
                let targets = targets
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .cast_spell_with_choice(world[*index], *player, ModeChoice { mode: 0, targets })
                    .err()
            }
            LtoStep::CastOverloaded { index, player } => {
                state.cast_spell_overloaded(world[*index], *player).err()
            }
            LtoStep::Resolve => state.resolve_top(None).err(),
            LtoStep::ResolveDecline => state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
                .err(),
            LtoStep::ResolveSelect(cards) => state
                .resolve_top_with_search_choice(
                    None,
                    LibrarySearchChoice::Select(cards.iter().map(|index| world[*index]).collect()),
                )
                .err(),
            LtoStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            LtoStep::GainControl(index, controller) => {
                state
                    .game
                    .gain_control(world[*index], player(*controller))
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            LtoStep::RemoveAbilities(index) => {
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

pub(super) fn execute(card: &CardDefinition, case: &LtoScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            // The probed permanent's characteristics, if it is (still) on the battlefield.
            let probed = case
                .probe
                .and_then(|index| world.get(index))
                .and_then(|card| state.registered_permanents.get(card))
                .and_then(|id| {
                    state
                        .characteristics_for(&state.registered_sources(), *id)
                        .ok()
                });
            snapshot(&state, error, probed.as_ref())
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

    fn yavimaya_card() -> CardDefinition {
        crate::generated::yavimaya_cradle_of_growth::definition().clone()
    }

    fn burgeoning_card() -> CardDefinition {
        crate::generated::burgeoning::definition().clone()
    }

    fn vandalblast_card() -> CardDefinition {
        crate::generated::vandalblast::definition().clone()
    }

    fn cards() -> [CardDefinition; 3] {
        [yavimaya_card(), burgeoning_card(), vandalblast_card()]
    }

    fn run_case(card: &CardDefinition, id: &str) -> ScenarioSnapshot {
        let scenario = generate_scenarios(card)
            .into_iter()
            .find(|scenario| scenario.id.ends_with(id))
            .unwrap_or_else(|| panic!("missing scenario {id}"));
        let ScenarioAction::LandTriggerOverload { case } = &scenario.action else {
            panic!("{id} is not a land/trigger/overload scenario");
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

    fn mana_added(snapshot: &ScenarioSnapshot) -> Vec<(usize, ColoredMana, u8)> {
        snapshot
            .events
            .iter()
            .filter_map(|event| match event {
                Event::ManaAdded(player, color, amount) => Some((*player, *color, *amount)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn every_card_generates_only_this_family_and_passes() {
        for card in cards() {
            card.validate().unwrap();
            let scenarios = generate_scenarios(&card);
            let family = scenarios
                .iter()
                .filter(|scenario| {
                    matches!(scenario.action, ScenarioAction::LandTriggerOverload { .. })
                })
                .count();
            assert!(family > 10, "{}", card.name);
            let others: Vec<_> = scenarios
                .iter()
                .skip(1)
                .filter(|scenario| {
                    !matches!(scenario.action, ScenarioAction::LandTriggerOverload { .. })
                })
                .map(|scenario| scenario.id.clone())
                .collect();
            // Yavimaya, a land, also gets the generic land-play scenarios.
            if !card.name.starts_with("Yavimaya") {
                assert!(others.is_empty(), "{}: {others:?}", card.name);
            }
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
            assert!(mutations.len() >= 4, "{}: {}", card.name, mutations.len());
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
    fn yavimaya_makes_every_land_a_forest() {
        let card = yavimaya_card();
        let own = run_case(&card, "yavimaya-taps-for-green");
        assert_eq!(own.activation_error, None);
        assert_eq!(mana_added(&own), [(0, ColoredMana::Green, 1)]);
        assert!(own.permanent_subtypes.contains(&Subtype::Forest));
        let plain = run_case(&card, "plain-land-taps-for-green");
        assert_eq!(mana_added(&plain), [(0, ColoredMana::Green, 1)]);
        let mountain = run_case(&card, "mountain-keeps-red");
        assert_eq!(mana_added(&mountain), [(0, ColoredMana::Red, 1)]);
        assert_eq!(
            mountain.permanent_subtypes,
            [Subtype::Mountain, Subtype::Forest]
        );
        let extra = run_case(&card, "mountain-also-taps-for-green");
        assert_eq!(mana_added(&extra), [(0, ColoredMana::Green, 1)]);
        let forest = run_case(&card, "forest-gets-no-second-ability");
        assert_eq!(forest.activation_error.as_deref(), Some("UnknownAbility"));
        assert_eq!(forest.permanent_subtypes, [Subtype::Forest]);
        let opponent = run_case(&card, "opponents-land-taps-for-green");
        assert_eq!(mana_added(&opponent), [(1, ColoredMana::Green, 1)]);
        let theirs = run_case(&card, "opponents-yavimaya-affects-your-lands");
        assert_eq!(mana_added(&theirs), [(0, ColoredMana::Green, 1)]);
        let relic = run_case(&card, "nonland-unaffected");
        assert_eq!(relic.activation_error.as_deref(), Some("UnknownAbility"));
        assert!(!relic.permanent_subtypes.contains(&Subtype::Forest));
        assert_eq!(
            run_case(&card, "targetable-as-forest").activation_error,
            None
        );
        assert_eq!(
            run_case(&card, "nonland-not-a-forest-target")
                .activation_error
                .as_deref(),
            Some("IllegalSelection")
        );
        for id in [
            "in-hand-does-nothing",
            "gone-does-nothing",
            "abilities-removed-does-nothing",
        ] {
            let snapshot = run_case(&card, id);
            assert_eq!(
                snapshot.activation_error.as_deref(),
                Some("UnknownAbility"),
                "{id}"
            );
            assert!(snapshot.permanent_subtypes.is_empty(), "{id}");
        }
        assert_eq!(
            run_case(&card, "in-hand-not-a-forest-target")
                .activation_error
                .as_deref(),
            Some("IllegalSelection")
        );
        let played = run_case(&card, "played-then-applies");
        assert_eq!(mana_added(&played), [(0, ColoredMana::Green, 1)]);
        let late = run_case(&card, "late-land-is-a-forest");
        assert_eq!(mana_added(&late), [(0, ColoredMana::Green, 1)]);
    }

    #[test]
    fn burgeoning_puts_a_land_when_an_opponent_plays_one() {
        let card = burgeoning_card();
        let put = run_case(&card, "opponent-land-puts-first-land");
        assert_eq!(put.activation_error, None);
        assert_eq!(zone_of(&put, "Own Land"), "\"Battlefield\"");
        assert_eq!(card_entry(&put, "Own Land")[3]["tapped"], false);
        assert_eq!(
            zone_of(&put, "Own Land Two"),
            zone_of(&put, "Own Creature Card")
        );
        assert_eq!(put.stack_depth, 0);
        assert_eq!(run_case(&card, "trigger-uses-the-stack").stack_depth, 1);
        let declined = run_case(&card, "may-decline");
        assert_eq!(declined.activation_error, None);
        assert_ne!(zone_of(&declined, "Own Land"), "\"Battlefield\"");
        let second = run_case(&card, "chooses-the-second-land");
        assert_eq!(zone_of(&second, "Own Land Two"), "\"Battlefield\"");
        assert_ne!(zone_of(&second, "Own Land"), "\"Battlefield\"");
        for id in [
            "only-one-land",
            "not-a-creature-card",
            "not-an-opponents-card",
        ] {
            assert!(run_case(&card, id).activation_error.is_some(), "{id}");
        }
        for id in [
            "own-land-play-does-not-trigger",
            "land-put-by-effect-does-not-trigger",
            "opponent-nonland-entry-does-not-trigger",
            "abilities-removed-does-not-trigger",
            "control-changed-follows-controller",
        ] {
            let snapshot = run_case(&card, id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(snapshot.stack_depth, 0, "{id}");
        }
        // Player 0's land put by Burgeoning is not played: player 1's Burgeoning stays quiet.
        let both = run_case(&card, "put-land-is-not-played");
        assert_eq!(both.stack_depth, 0);
        assert_eq!(zone_of(&both, "Own Land"), "\"Battlefield\"");
        let theirs = run_case(&card, "opponents-burgeoning-on-your-land");
        assert_eq!(zone_of(&theirs, "Opponent Land"), "\"Battlefield\"");
        assert_eq!(card_entry(&theirs, "Opponent Land")[3]["controller"], 1);
        let gone = run_case(&card, "resolves-after-source-leaves");
        assert_eq!(zone_of(&gone, "Own Land"), "\"Battlefield\"");
        let stolen = run_case(&card, "stolen-triggers-on-original-owner");
        assert_eq!(zone_of(&stolen, "Opponent Land"), "\"Battlefield\"");
        let twice = run_case(&card, "two-land-plays-two-triggers");
        assert_eq!(zone_of(&twice, "Own Land"), "\"Battlefield\"");
        assert_eq!(zone_of(&twice, "Own Land Two"), "\"Battlefield\"");
    }

    #[test]
    fn vandalblast_destroys_target_or_each() {
        let card = vandalblast_card();
        let one = run_case(&card, "destroys-target-opponent-artifact");
        assert_eq!(one.activation_error, None);
        assert!(zone_of(&one, "Opponent Relic").contains("Graveyard"));
        assert!(zone_of(&one, "Vandalblast").contains("Graveyard"));
        assert_eq!(zone_of(&one, "Opponent Relic Two"), "\"Battlefield\"");
        for id in [
            "cannot-target-own-artifact",
            "cannot-target-creature",
            "cannot-target-enchantment",
            "cannot-target-hexproof",
            "needs-a-target",
        ] {
            assert!(run_case(&card, id).activation_error.is_some(), "{id}");
        }
        let sturdy = run_case(&card, "indestructible-target-survives");
        assert_eq!(
            zone_of(&sturdy, "Opponent Indestructible Relic"),
            "\"Battlefield\""
        );
        for id in ["target-gone-fizzles", "target-now-yours-fizzles"] {
            let snapshot = run_case(&card, id);
            assert!(
                snapshot
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::AbilityFizzled)),
                "{id}"
            );
        }
        let each = run_case(&card, "overload-destroys-each");
        assert_eq!(each.activation_error, None);
        for name in [
            "Opponent Relic",
            "Opponent Relic Two",
            "Opponent Hexproof Relic",
        ] {
            assert!(zone_of(&each, name).contains("Graveyard"), "{name}");
        }
        for name in [
            "Own Artifact",
            "Opponent Creature",
            "Opponent Indestructible Relic",
            "Opponent Enchantment",
        ] {
            assert_eq!(zone_of(&each, name), "\"Battlefield\"", "{name}");
        }
        assert!(each.mana.is_empty());
        for id in ["overload-short-one-generic", "overload-needs-red"] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("CannotPayMana"),
                "{id}"
            );
        }
        assert_eq!(
            run_case(&card, "overload-generic-paid-with-red").activation_error,
            None
        );
        let spare = run_case(&card, "overload-with-spare-mana");
        // Generic is paid in the engine's fixed WUBRGC order after the colored symbols.
        assert_eq!(spare.mana, [(ColoredMana::Colorless, 2)]);
        let late = run_case(&card, "overload-decided-on-resolution");
        assert!(zone_of(&late, "Own Artifact").contains("Graveyard"));
        assert_eq!(zone_of(&late, "Opponent Relic"), "\"Battlefield\"");
        assert_eq!(
            run_case(&card, "overload-commander-fails-closed")
                .activation_error
                .as_deref(),
            Some("UnsupportedTarget")
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let mut yavimaya = yavimaya_card();
        yavimaya.subtypes.push(Subtype::Forest);
        let mut burgeoning = burgeoning_card();
        burgeoning.card_types = vec![CardType::Artifact];
        let mut vandalblast = vandalblast_card();
        vandalblast.card_types = vec![CardType::Instant];
        for card in [yavimaya, burgeoning, vandalblast] {
            assert!(card.validate().is_err(), "{}", card.name);
            assert_eq!(generate_scenarios(&card).len(), 1, "{}", card.name);
        }
    }
}
