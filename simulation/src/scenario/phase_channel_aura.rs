//! Executed scenarios for three local-ability-variable shapes, each run in a registered world
//! (real card instances with definitions) through the engine's real paths:
//!
//! - Aggravated Assault (`ir::is_aggravated_assault_ability`): "{3}{R}{R}: Untap all creatures
//!   you control. After this main phase, there is an additional combat phase followed by an
//!   additional main phase. Activate only as a sorcery." Activated with `GameState::activate`
//!   (mana paid from the pool, `Condition::SorcerySpeed` checked: own turn, main phase, empty
//!   stack), resolved from the stack, then the turn is walked with `TurnState::finish_main` /
//!   `finish_combat` so the extra combat and main phases are observed in order. Untapping uses
//!   the creatures controlled on resolution (stolen creatures included, creatures entering
//!   later excluded); resolving outside a main phase adds no phases.
//! - Boseiju, Who Endures (`ir::is_boseiju_channel_ability`): its `{T}: Add {G}` mana ability
//!   on the battlefield, and Channel from the hand with `GameState::activate_from_hand`: the
//!   legendary-creature reduction (creatures only, yours only, generic only, never below zero),
//!   the discard cost, the "artifact, enchantment, or nonbasic land an opponent controls"
//!   target (a basic artifact land is still an artifact), and the target controller's optional
//!   search answered with `GameState::resolve_top_with_target_controller_search` (declining
//!   skips the shuffle; only a land card with a basic land type from that player's library).
//! - Wild Growth (`ir::is_wild_growth_card`): the Aura spell cast with
//!   `GameState::cast_spell_with_choice` targeting a land, attached on resolution (or put into
//!   the graveyard if the land left), the Aura state-based action, and the triggered mana
//!   ability adding {G} to the enchanted land's current controller whenever it is tapped for
//!   mana (never for a non-mana tap, never from hand, once per Wild Growth).
//!
//! The whole shared game is snapshotted (zones in order, objects with tapped state, attachment,
//! controllers, the turn's phase, step, combat number, and pending extra phases) together with
//! every engine event, so each mutation is killed by executed behavior. Unsupported shapes fail
//! closed: `generate` returns `None`, which leaves only the definition scenario.

use super::activated::{world_card, world_definition};
use super::*;
use crate::engine::{ModeChoice, TargetControllerSearchChoice};
use crate::ir::Supertype;

/// A world card's role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcaRole {
    Plain,
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Legendary (supertype).
    Legendary,
    /// "{T}: Add {G}." (a mana ability).
    ManaSource,
    /// "{T}: Draw a card." (a non-mana activated ability).
    DrawEngine,
    /// "{T}: Add {G} for each creature you control." (may produce nothing).
    CreatureCounter,
    /// Yavimaya, Cradle of Growth (its generated definition): each land is a Forest.
    Yavimaya,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PcaStep {
    /// Add mana to a player's pool.
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Set the current phase and step.
    Phase(game::Phase, game::Step),
    /// End the current main phase / combat phase (`TurnState::finish_main` / `finish_combat`).
    FinishMain,
    FinishCombat,
    /// End the turn (the next player becomes active), then go to that turn's precombat main.
    EndTurn,
    /// Player activates the card under test's first activated ability on the battlefield.
    Activate {
        index: usize,
        player: usize,
    },
    /// Player activates the card under test's first activated ability from their hand.
    Channel {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player casts the card under test (an Aura) targeting world permanents.
    CastAura {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player casts the card under test as a plain permanent spell (no target).
    CastPermanent {
        index: usize,
        player: usize,
    },
    /// Player activates world permanent `index`'s first mana ability.
    TapForMana {
        index: usize,
        player: usize,
    },
    /// Player activates world permanent `index`'s first non-mana activated ability.
    ActivateOther {
        index: usize,
        player: usize,
    },
    /// Resolve the top stack object with no prompt answers.
    Resolve,
    /// Resolve the top object answering the target controller's land search.
    ResolveSearch {
        search: bool,
        card: Option<usize>,
    },
    /// Counter the top stack object.
    CounterTop,
    /// Tap a world permanent directly (e.g. it attacked).
    Tap(usize),
    /// Exile a world card.
    Exile(usize),
    /// `player` gains control of world permanent `index`.
    GainControl(usize, usize),
    /// Put a world card from its owner's hand onto the battlefield tapped.
    EnterTapped(usize),
    /// Perform state-based actions.
    Sba,
    /// Queue the answer to the next as-enters color choice.
    QueueColor(crate::ir::Color),
    /// The active player declares these world creatures as attackers (combat phase).
    Attack(Vec<usize>),
    /// Blockers are declared: (attacker, blocker) world indices.
    Block(Vec<(usize, usize)>),
}

#[derive(Clone, Debug)]
pub struct PcaScenario {
    pub players: usize,
    pub world: Vec<(WorldCard, PcaRole)>,
    /// Filler cards registered in every player's library before the world's library cards.
    pub library: usize,
    pub steps: Vec<PcaStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    AggravatedAssault,
    Boseiju,
    WildGrowth,
    Sokenzan,
    UtopiaSprawl,
    Eiganjo,
}

/// True if the ability has any part of this family.
fn is_family_ability(ability: &Ability) -> bool {
    // Vitalize's untap-all spell belongs to `spells`.
    if crate::ir::is_vitalize_spell(ability) {
        return false;
    }
    // Equip and eternalize are sorcery-speed too; they belong to `flail_fanatic_vaultborn`.
    if super::flail_fanatic_vaultborn::owns_ability(ability) {
        return false;
    }
    let cost = |cost: &Cost| match cost {
        Cost::DiscardSource | Cost::ManaReducedPerLegendaryCreature(_) => true,
        Cost::Composite(costs) => costs.iter().any(|cost| {
            matches!(
                cost,
                Cost::DiscardSource | Cost::ManaReducedPerLegendaryCreature(_)
            )
        }),
        _ => false,
    };
    ability.activation_condition == Some(crate::ir::Condition::SorcerySpeed)
        || cost(&ability.cost)
        || ability.trigger.as_ref().is_some_and(|trigger| {
            trigger.event == crate::ir::TriggerEvent::EnchantedPermanentTappedForMana
        })
        || ability
            .targets
            .iter()
            .any(|target| target.filter.land_alternative_nonbasic)
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::UntapAllControlledCreatures
                    | Effect::AdditionalCombatAndMainPhase
                    | Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield
                    | Effect::EnchantLand
                    | Effect::AttachToTarget
                    | Effect::AddManaToEnchantedPermanentController { .. }
                    | Effect::CreateTokensWithHasteUntilEndOfTurn { .. }
                    | Effect::EnchantForest
                    | Effect::ChooseColorAsEnters
                    | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
            )
        })
}

/// True if a sibling scenario family must leave this card to `generate` here.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    card.abilities.iter().any(is_family_ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    // Trumpeting Carnosaur's hand ability (discard this card) belongs to `ring_carnosaur`,
    // Etali's sorcery-speed transform to `etali_saga`.
    if !owns_card(card)
        || crate::ir::is_trumpeting_carnosaur_card(card)
        || crate::ir::is_etali_card(card)
    {
        return Some(None);
    }
    if crate::ir::is_wild_growth_card(card) {
        return Some(Some(Shape::WildGrowth));
    }
    if crate::ir::is_utopia_sprawl_card(card) {
        return Some(Some(Shape::UtopiaSprawl));
    }
    if crate::ir::is_sokenzan_card(card) {
        return Some(Some(Shape::Sokenzan));
    }
    if crate::ir::is_eiganjo_card(card) {
        return Some(Some(Shape::Eiganjo));
    }
    let family: Vec<_> = card
        .abilities
        .iter()
        .filter(|ability| is_family_ability(ability))
        .collect();
    let [ability] = family.as_slice() else {
        return None;
    };
    if crate::ir::is_aggravated_assault_ability(ability)
        && card.card_types == [CardType::Enchantment]
        && card.abilities.len() == 1
    {
        return Some(Some(Shape::AggravatedAssault));
    }
    if crate::ir::is_boseiju_channel_ability(ability)
        && card.card_types == [CardType::Land]
        && matches!(
            card.abilities.as_slice(),
            [mana, channel] if mana.kind == AbilityKind::Mana && crate::ir::is_boseiju_channel_ability(channel)
        )
    {
        return Some(Some(Shape::Boseiju));
    }
    None
}

fn entry(
    name: &str,
    card_types: Vec<CardType>,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, PcaRole) {
    (world_card(name, card_types, owner, zone), PcaRole::Plain)
}

fn tapped(mut entry: (WorldCard, PcaRole)) -> (WorldCard, PcaRole) {
    entry.0.tapped = true;
    entry
}

fn role(mut entry: (WorldCard, PcaRole), role: PcaRole) -> (WorldCard, PcaRole) {
    entry.1 = role;
    entry
}

fn under_test(owner: usize, zone: WorldZone) -> (WorldCard, PcaRole) {
    role(
        entry("Card under test", vec![], owner, zone),
        PcaRole::UnderTest,
    )
}

fn land(
    name: &str,
    owner: usize,
    zone: WorldZone,
    basic: bool,
    subtypes: Vec<Subtype>,
) -> (WorldCard, PcaRole) {
    let mut entry = entry(name, vec![CardType::Land], owner, zone);
    entry.0.basic = basic;
    entry.0.subtypes = subtypes;
    entry.0.mana_value = 0;
    entry
}

fn mana(player: usize, color: ColoredMana, amount: u8) -> PcaStep {
    PcaStep::AddMana {
        player,
        color,
        amount,
    }
}

type Case = (&'static str, PcaScenario, Vec<&'static str>);

// ---------------------------------------------------------------------------------------
// Aggravated Assault
// ---------------------------------------------------------------------------------------

const AA: usize = 0;
const OWN_BEAR: usize = 1;
const OWN_WOLF: usize = 2;
const OPPONENT_BEAR: usize = 5;
const LATE_CREATURE: usize = 6;

fn assault_world() -> Vec<(WorldCard, PcaRole)> {
    vec![
        under_test(0, WorldZone::Battlefield),
        tapped(entry(
            "Own Bear",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        )),
        tapped(entry(
            "Own Wolf",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        )),
        entry(
            "Own Untapped Bear",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        ),
        tapped(entry(
            "Own Relic",
            vec![CardType::Artifact],
            0,
            WorldZone::Battlefield,
        )),
        tapped(entry(
            "Opponent Bear",
            vec![CardType::Creature],
            1,
            WorldZone::Battlefield,
        )),
        entry(
            "Late Creature",
            vec![CardType::Creature],
            0,
            WorldZone::Hand,
        ),
    ]
}

fn assault(steps: Vec<PcaStep>) -> PcaScenario {
    PcaScenario {
        players: 2,
        world: assault_world(),
        library: 2,
        steps,
    }
}

/// Exactly {3}{R}{R} for player 0.
fn assault_mana() -> Vec<PcaStep> {
    vec![
        mana(0, ColoredMana::Colorless, 3),
        mana(0, ColoredMana::Red, 2),
    ]
}

fn activate_and_resolve() -> Vec<PcaStep> {
    let mut steps = assault_mana();
    steps.extend([
        PcaStep::Activate {
            index: AA,
            player: 0,
        },
        PcaStep::Resolve,
    ]);
    steps
}

fn with(mut steps: Vec<PcaStep>, more: impl IntoIterator<Item = PcaStep>) -> Vec<PcaStep> {
    steps.extend(more);
    steps
}

fn assault_cases() -> Vec<Case> {
    use PcaStep::{FinishCombat as Fc, FinishMain as Fm};
    let to_postcombat = [Fm, Fc];
    vec![
        (
            "untaps-creatures-adds-phases",
            assault(activate_and_resolve()),
            vec![
                "effect.untap-all-controlled-creatures",
                "effect.additional-combat-and-main",
                "cost.mana",
            ],
        ),
        (
            "uses-the-stack",
            assault(with(
                assault_mana(),
                [PcaStep::Activate {
                    index: AA,
                    player: 0,
                }],
            )),
            vec!["ability.activated-stack", "cost.mana"],
        ),
        (
            "short-one-red",
            assault(vec![
                mana(0, ColoredMana::Colorless, 4),
                mana(0, ColoredMana::Red, 1),
                PcaStep::Activate {
                    index: AA,
                    player: 0,
                },
            ]),
            vec!["cost.mana"],
        ),
        (
            "short-one-generic",
            assault(vec![
                mana(0, ColoredMana::Colorless, 2),
                mana(0, ColoredMana::Red, 2),
                PcaStep::Activate {
                    index: AA,
                    player: 0,
                },
            ]),
            vec!["cost.mana"],
        ),
        (
            "generic-paid-with-red",
            assault(vec![
                mana(0, ColoredMana::Red, 5),
                PcaStep::Activate {
                    index: AA,
                    player: 0,
                },
                PcaStep::Resolve,
            ]),
            vec!["cost.mana"],
        ),
        (
            "precombat-to-first-combat",
            assault(with(activate_and_resolve(), [Fm])),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "precombat-to-postcombat-main",
            assault(with(activate_and_resolve(), [Fm, Fc])),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "precombat-extra-combat",
            assault(with(activate_and_resolve(), [Fm, Fc, Fm])),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "precombat-extra-main",
            assault(with(activate_and_resolve(), [Fm, Fc, Fm, Fc])),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "precombat-then-ending",
            assault(with(activate_and_resolve(), [Fm, Fc, Fm, Fc, Fm])),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "without-activation-ending",
            assault(vec![Fm, Fc, Fm]),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "postcombat-activation",
            assault(with(
                with(to_postcombat.to_vec(), activate_and_resolve()),
                [Fm, Fc],
            )),
            vec!["turn.additional-combat-and-main", "timing.sorcery"],
        ),
        (
            "postcombat-activation-then-ending",
            assault(with(
                with(to_postcombat.to_vec(), activate_and_resolve()),
                [Fm, Fc, Fm],
            )),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "two-activations",
            assault(with(
                with(activate_and_resolve(), activate_and_resolve()),
                [Fm, Fc, Fm, Fc, Fm, Fc],
            )),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "two-activations-then-ending",
            assault(with(
                with(activate_and_resolve(), activate_and_resolve()),
                [Fm, Fc, Fm, Fc, Fm, Fc, Fm],
            )),
            vec!["turn.additional-combat-and-main"],
        ),
        (
            "during-extra-main",
            assault(with(
                with(activate_and_resolve(), [Fm, Fc, Fm, Fc]),
                with(activate_and_resolve(), [Fm, Fc]),
            )),
            vec!["turn.additional-combat-and-main", "timing.sorcery"],
        ),
        (
            "not-during-combat",
            assault(with(
                vec![PcaStep::Phase(game::Phase::Combat, game::Step::BeginCombat)],
                activate_and_resolve(),
            )),
            vec!["timing.sorcery"],
        ),
        (
            "not-during-upkeep",
            assault(with(
                vec![PcaStep::Phase(game::Phase::Beginning, game::Step::Upkeep)],
                activate_and_resolve(),
            )),
            vec!["timing.sorcery"],
        ),
        (
            "not-on-opponents-turn",
            assault(with(vec![PcaStep::EndTurn], activate_and_resolve())),
            vec!["timing.sorcery"],
        ),
        (
            "not-with-nonempty-stack",
            assault(vec![
                mana(0, ColoredMana::Colorless, 6),
                mana(0, ColoredMana::Red, 4),
                PcaStep::Activate {
                    index: AA,
                    player: 0,
                },
                PcaStep::Activate {
                    index: AA,
                    player: 0,
                },
            ]),
            vec!["timing.sorcery"],
        ),
        (
            "opponent-cannot-activate",
            assault(vec![
                mana(1, ColoredMana::Colorless, 3),
                mana(1, ColoredMana::Red, 2),
                PcaStep::Activate {
                    index: AA,
                    player: 1,
                },
            ]),
            vec!["ability.controller"],
        ),
        (
            "late-creature-stays-tapped",
            assault(with(
                activate_and_resolve(),
                [PcaStep::EnterTapped(LATE_CREATURE)],
            )),
            vec!["effect.untap-all-controlled-creatures"],
        ),
        (
            "creature-entering-before-resolution-untaps",
            assault(with(
                assault_mana(),
                [
                    PcaStep::Activate {
                        index: AA,
                        player: 0,
                    },
                    PcaStep::EnterTapped(LATE_CREATURE),
                    PcaStep::Resolve,
                ],
            )),
            vec!["effect.untap-all-controlled-creatures"],
        ),
        (
            "stolen-creature-untaps",
            assault(with(
                vec![PcaStep::GainControl(OPPONENT_BEAR, 0)],
                activate_and_resolve(),
            )),
            vec!["effect.untap-all-controlled-creatures"],
        ),
        (
            "lost-creature-stays-tapped",
            assault(with(
                vec![PcaStep::GainControl(OWN_WOLF, 1)],
                activate_and_resolve(),
            )),
            vec!["effect.untap-all-controlled-creatures"],
        ),
        (
            "attacked-creature-untaps-postcombat",
            assault(with(
                vec![Fm, PcaStep::Tap(OWN_BEAR), Fc],
                with(activate_and_resolve(), [Fm]),
            )),
            vec![
                "effect.untap-all-controlled-creatures",
                "turn.additional-combat-and-main",
            ],
        ),
        (
            "resolves-outside-main-adds-no-phase",
            assault(with(
                assault_mana(),
                [
                    PcaStep::Activate {
                        index: AA,
                        player: 0,
                    },
                    PcaStep::Phase(game::Phase::Combat, game::Step::BeginCombat),
                    PcaStep::Resolve,
                ],
            )),
            vec!["effect.additional-combat-and-main"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Boseiju, Who Endures
// ---------------------------------------------------------------------------------------

const BOSEIJU: usize = 0;
const OPP_RELIC: usize = 1;
const OPP_ANTHEM: usize = 2;
const OPP_DUAL: usize = 3;
const OPP_FOREST: usize = 4;
const OPP_BASIC_ARTIFACT_LAND: usize = 5;
const OWN_RELIC: usize = 6;
const OPP_DARKSTEEL: usize = 7;
const OPP_CREATURE: usize = 8;
const LIB_FOREST: usize = 9;
const LIB_DUAL: usize = 10;
const LIB_WASTES: usize = 11;
const LIB_BEAR: usize = 12;
const LIB_ISLAND: usize = 13;
/// Optional extras appended after the base world.
const EXTRA: usize = 14;

fn boseiju_world(boseiju_zone: WorldZone) -> Vec<(WorldCard, PcaRole)> {
    let mut basic_artifact_land = land(
        "Opponent Basic Artifact Forest",
        1,
        WorldZone::Battlefield,
        true,
        vec![Subtype::Forest],
    );
    basic_artifact_land.0.card_types = vec![CardType::Artifact, CardType::Land];
    let mut darksteel = entry(
        "Opponent Darksteel Relic",
        vec![CardType::Artifact],
        1,
        WorldZone::Battlefield,
    );
    darksteel.0.indestructible = true;
    vec![
        under_test(0, boseiju_zone),
        entry(
            "Opponent Relic",
            vec![CardType::Artifact],
            1,
            WorldZone::Battlefield,
        ),
        entry(
            "Opponent Anthem",
            vec![CardType::Enchantment],
            1,
            WorldZone::Battlefield,
        ),
        land(
            "Opponent Dual",
            1,
            WorldZone::Battlefield,
            false,
            vec![Subtype::Mountain, Subtype::Forest],
        ),
        land(
            "Opponent Forest",
            1,
            WorldZone::Battlefield,
            true,
            vec![Subtype::Forest],
        ),
        basic_artifact_land,
        entry(
            "Own Relic",
            vec![CardType::Artifact],
            0,
            WorldZone::Battlefield,
        ),
        darksteel,
        entry(
            "Opponent Creature",
            vec![CardType::Creature],
            1,
            WorldZone::Battlefield,
        ),
        land(
            "Library Forest",
            1,
            WorldZone::Library,
            true,
            vec![Subtype::Forest],
        ),
        land(
            "Library Dual",
            1,
            WorldZone::Library,
            false,
            vec![Subtype::Mountain, Subtype::Forest],
        ),
        land("Library Wastes", 1, WorldZone::Library, false, vec![]),
        entry(
            "Library Bear",
            vec![CardType::Creature],
            1,
            WorldZone::Library,
        ),
        land(
            "Third Player Island",
            2,
            WorldZone::Library,
            true,
            vec![Subtype::Named("Island".into())],
        ),
    ]
}

fn legend(name: &str, card_types: Vec<CardType>, owner: usize) -> (WorldCard, PcaRole) {
    role(
        entry(name, card_types, owner, WorldZone::Battlefield),
        PcaRole::Legendary,
    )
}

fn boseiju_with(extra: Vec<(WorldCard, PcaRole)>, steps: Vec<PcaStep>) -> PcaScenario {
    let mut world = boseiju_world(WorldZone::Hand);
    world.extend(extra);
    PcaScenario {
        players: 3,
        world,
        library: 3,
        steps,
    }
}

fn boseiju(steps: Vec<PcaStep>) -> PcaScenario {
    boseiju_with(vec![], steps)
}

/// Exactly {1}{G} for player 0.
fn channel_mana() -> Vec<PcaStep> {
    vec![
        mana(0, ColoredMana::Green, 1),
        mana(0, ColoredMana::Colorless, 1),
    ]
}

fn channel(target: usize) -> Vec<PcaStep> {
    with(
        channel_mana(),
        [PcaStep::Channel {
            index: BOSEIJU,
            player: 0,
            targets: vec![target],
        }],
    )
}

fn search(card: Option<usize>) -> PcaStep {
    PcaStep::ResolveSearch { search: true, card }
}

const DECLINE: PcaStep = PcaStep::ResolveSearch {
    search: false,
    card: None,
};

fn boseiju_cases() -> Vec<Case> {
    let green = || mana(0, ColoredMana::Green, 1);
    let channel_relic = || PcaStep::Channel {
        index: BOSEIJU,
        player: 0,
        targets: vec![OPP_RELIC],
    };
    let legend_a = || legend("Legend A", vec![CardType::Creature], 0);
    let legend_b = || legend("Legend B", vec![CardType::Creature], 0);
    vec![
        (
            "destroys-artifact-search-declined",
            boseiju(with(channel(OPP_RELIC), [DECLINE])),
            vec![
                "effect.destroy-target",
                "effect.target-controller-may-search",
                "cost.discard-source",
            ],
        ),
        (
            "destroys-enchantment-searches-forest",
            boseiju(with(channel(OPP_ANTHEM), [search(Some(LIB_FOREST))])),
            vec![
                "effect.destroy-target",
                "effect.target-controller-may-search",
            ],
        ),
        (
            "destroys-nonbasic-land-searches-dual",
            boseiju(with(channel(OPP_DUAL), [search(Some(LIB_DUAL))])),
            vec![
                "target.nonbasic-land",
                "effect.target-controller-may-search",
            ],
        ),
        (
            "search-finds-nothing-still-shuffles",
            boseiju(with(channel(OPP_RELIC), [search(None)])),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "search-rejects-nonland",
            boseiju(with(channel(OPP_RELIC), [search(Some(LIB_BEAR))])),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "search-rejects-land-without-basic-type",
            boseiju(with(channel(OPP_RELIC), [search(Some(LIB_WASTES))])),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "search-rejects-another-library",
            boseiju(with(channel(OPP_RELIC), [search(Some(LIB_ISLAND))])),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "decline-with-card-rejected",
            boseiju(with(
                channel(OPP_RELIC),
                [PcaStep::ResolveSearch {
                    search: false,
                    card: Some(LIB_FOREST),
                }],
            )),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "resolution-needs-search-answer",
            boseiju(with(channel(OPP_RELIC), [PcaStep::Resolve])),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "basic-land-not-targetable",
            boseiju(channel(OPP_FOREST)),
            vec!["target.nonbasic-land"],
        ),
        (
            "basic-artifact-land-targetable",
            boseiju(with(channel(OPP_BASIC_ARTIFACT_LAND), [DECLINE])),
            vec!["target.artifact"],
        ),
        (
            "own-artifact-not-targetable",
            boseiju(channel(OWN_RELIC)),
            vec!["target.opponent-controls"],
        ),
        (
            "creature-not-targetable",
            boseiju(channel(OPP_CREATURE)),
            vec!["target.artifact-enchantment-or-nonbasic-land"],
        ),
        (
            "indestructible-survives-search-still-offered",
            boseiju(with(channel(OPP_DARKSTEEL), [search(Some(LIB_FOREST))])),
            vec![
                "effect.destroy-target",
                "effect.target-controller-may-search",
            ],
        ),
        (
            "target-exiled-fizzles",
            boseiju(with(
                channel(OPP_RELIC),
                [PcaStep::Exile(OPP_RELIC), search(Some(LIB_FOREST))],
            )),
            vec!["target.recheck"],
        ),
        (
            "control-change-third-player-searches",
            boseiju(with(
                channel(OPP_RELIC),
                [PcaStep::GainControl(OPP_RELIC, 2), search(Some(LIB_ISLAND))],
            )),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "control-change-third-player-not-first-library",
            boseiju(with(
                channel(OPP_RELIC),
                [PcaStep::GainControl(OPP_RELIC, 2), search(Some(LIB_FOREST))],
            )),
            vec!["effect.target-controller-may-search"],
        ),
        (
            "control-change-to-activator-fizzles",
            boseiju(with(
                channel(OPP_RELIC),
                [PcaStep::GainControl(OPP_RELIC, 0), search(Some(LIB_FOREST))],
            )),
            vec!["target.opponent-controls", "target.recheck"],
        ),
        (
            "needs-generic-without-legends",
            boseiju(vec![green(), channel_relic()]),
            vec!["cost.legendary-reduction"],
        ),
        (
            "needs-green",
            boseiju(vec![mana(0, ColoredMana::Colorless, 2), channel_relic()]),
            vec!["cost.mana"],
        ),
        (
            "one-legend-reduces",
            boseiju_with(vec![legend_a()], vec![green(), channel_relic(), DECLINE]),
            vec!["cost.legendary-reduction"],
        ),
        (
            "two-legends-floor-at-zero",
            boseiju_with(
                vec![legend_a(), legend_b()],
                vec![green(), mana(0, ColoredMana::Colorless, 1), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "colored-never-reduced",
            boseiju_with(
                vec![legend_a(), legend_b()],
                vec![mana(0, ColoredMana::Colorless, 2), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "legendary-noncreature-does-not-count",
            boseiju_with(
                vec![legend("Legendary Relic", vec![CardType::Artifact], 0)],
                vec![green(), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "opponent-legend-does-not-count",
            boseiju_with(
                vec![legend("Opponent Legend", vec![CardType::Creature], 1)],
                vec![green(), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "nonlegendary-creature-does-not-count",
            boseiju_with(
                vec![entry(
                    "Plain Creature",
                    vec![CardType::Creature],
                    0,
                    WorldZone::Battlefield,
                )],
                vec![green(), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "tapped-legend-counts",
            boseiju_with(vec![tapped(legend_a())], vec![green(), channel_relic()]),
            vec!["cost.legendary-reduction"],
        ),
        (
            "stolen-legend-counts",
            boseiju_with(
                vec![legend("Opponent Legend", vec![CardType::Creature], 1)],
                vec![PcaStep::GainControl(EXTRA, 0), green(), channel_relic()],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "uses-the-stack",
            boseiju(channel(OPP_RELIC)),
            vec!["ability.activated-stack", "cost.discard-source"],
        ),
        (
            "countered-costs-stay-paid",
            boseiju(with(channel(OPP_RELIC), [PcaStep::CounterTop])),
            vec!["cost.discard-source"],
        ),
        (
            "needs-a-target",
            boseiju(with(
                channel_mana(),
                [PcaStep::Channel {
                    index: BOSEIJU,
                    player: 0,
                    targets: vec![],
                }],
            )),
            vec!["target.count"],
        ),
        (
            "only-one-target",
            boseiju(with(
                channel_mana(),
                [PcaStep::Channel {
                    index: BOSEIJU,
                    player: 0,
                    targets: vec![OPP_RELIC, OPP_ANTHEM],
                }],
            )),
            vec!["target.count"],
        ),
        (
            "other-player-cannot-channel",
            boseiju(vec![
                mana(1, ColoredMana::Green, 1),
                mana(1, ColoredMana::Colorless, 1),
                PcaStep::Channel {
                    index: BOSEIJU,
                    player: 1,
                    targets: vec![OWN_RELIC],
                },
            ]),
            vec!["zone.hand"],
        ),
        (
            "not-from-graveyard",
            PcaScenario {
                players: 3,
                world: boseiju_world(WorldZone::Graveyard),
                library: 3,
                steps: channel(OPP_RELIC),
            },
            vec!["zone.hand"],
        ),
        (
            "not-from-battlefield",
            PcaScenario {
                players: 3,
                world: boseiju_world(WorldZone::Battlefield),
                library: 3,
                steps: with(
                    channel(OPP_RELIC),
                    [PcaStep::Activate {
                        index: BOSEIJU,
                        player: 0,
                    }],
                ),
            },
            vec!["zone.hand"],
        ),
        (
            "taps-for-green",
            PcaScenario {
                players: 3,
                world: boseiju_world(WorldZone::Battlefield),
                library: 3,
                steps: vec![PcaStep::TapForMana {
                    index: BOSEIJU,
                    player: 0,
                }],
            },
            vec!["effect.add-mana", "cost.tap-source"],
        ),
        (
            "taps-for-green-once",
            PcaScenario {
                players: 3,
                world: boseiju_world(WorldZone::Battlefield),
                library: 3,
                steps: vec![
                    PcaStep::TapForMana {
                        index: BOSEIJU,
                        player: 0,
                    },
                    PcaStep::TapForMana {
                        index: BOSEIJU,
                        player: 0,
                    },
                ],
            },
            vec!["cost.tap-source"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Wild Growth
// ---------------------------------------------------------------------------------------

const GROWTH: usize = 0;
const OWN_FOREST: usize = 1;
const OPP_LAND: usize = 2;
const OWN_CREATURE: usize = 3;
const DRAW_LAND: usize = 4;
const OWN_MOUNTAIN: usize = 5;
const SECOND_GROWTH: usize = 6;
const COUNTER_LAND: usize = 7;

fn growth_world() -> Vec<(WorldCard, PcaRole)> {
    vec![
        under_test(0, WorldZone::Hand),
        role(
            land(
                "Own Forest",
                0,
                WorldZone::Battlefield,
                true,
                vec![Subtype::Forest],
            ),
            PcaRole::ManaSource,
        ),
        role(
            land(
                "Opponent Forest",
                1,
                WorldZone::Battlefield,
                true,
                vec![Subtype::Forest],
            ),
            PcaRole::ManaSource,
        ),
        entry(
            "Own Creature",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        ),
        role(
            land("Own Library Land", 0, WorldZone::Battlefield, false, vec![]),
            PcaRole::DrawEngine,
        ),
        role(
            land(
                "Own Mountain",
                0,
                WorldZone::Battlefield,
                true,
                vec![Subtype::Mountain],
            ),
            PcaRole::ManaSource,
        ),
        under_test(0, WorldZone::Hand),
        role(
            land(
                "Opponent Creature Counter",
                1,
                WorldZone::Battlefield,
                false,
                vec![],
            ),
            PcaRole::CreatureCounter,
        ),
    ]
}

fn growth(steps: Vec<PcaStep>) -> PcaScenario {
    PcaScenario {
        players: 2,
        world: growth_world(),
        library: 3,
        steps,
    }
}

fn cast_on(index: usize, target: usize) -> PcaStep {
    PcaStep::CastAura {
        index,
        player: 0,
        targets: vec![target],
    }
}

fn tap_for_mana(index: usize, player: usize) -> PcaStep {
    PcaStep::TapForMana { index, player }
}

fn growth_cases() -> Vec<Case> {
    let attach = |target: usize| vec![cast_on(GROWTH, target), PcaStep::Resolve];
    vec![
        (
            "own-land-adds-additional-green",
            growth(with(attach(OWN_FOREST), [tap_for_mana(OWN_FOREST, 0)])),
            vec![
                "trigger.enchanted-tapped-for-mana",
                "effect.add-mana-to-enchanted-controller",
            ],
        ),
        (
            "cast-uses-the-stack",
            growth(vec![cast_on(GROWTH, OWN_FOREST)]),
            vec!["spell.aura-target"],
        ),
        (
            "resolves-attached",
            growth(attach(OWN_FOREST)),
            vec!["effect.attach-to-target"],
        ),
        (
            "opponent-land-gives-opponent-green",
            growth(with(attach(OPP_LAND), [tap_for_mana(OPP_LAND, 1)])),
            vec!["effect.add-mana-to-enchanted-controller"],
        ),
        (
            "other-land-unaffected",
            growth(with(attach(OWN_FOREST), [tap_for_mana(OWN_MOUNTAIN, 0)])),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "two-auras-two-additional",
            growth(with(
                attach(OWN_FOREST),
                [
                    cast_on(SECOND_GROWTH, OWN_FOREST),
                    PcaStep::Resolve,
                    tap_for_mana(OWN_FOREST, 0),
                ],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "creature-not-targetable",
            growth(vec![cast_on(GROWTH, OWN_CREATURE)]),
            vec!["spell.aura-target"],
        ),
        (
            "cast-needs-target",
            growth(vec![PcaStep::CastPermanent {
                index: GROWTH,
                player: 0,
            }]),
            vec!["spell.aura-target"],
        ),
        (
            "target-leaves-aura-graveyard",
            growth(vec![
                cast_on(GROWTH, OWN_FOREST),
                PcaStep::Exile(OWN_FOREST),
                PcaStep::Resolve,
            ]),
            vec!["spell.aura-target", "target.recheck"],
        ),
        (
            "enchanted-land-leaves-sba",
            growth(with(
                attach(OWN_FOREST),
                [PcaStep::Exile(OWN_FOREST), PcaStep::Sba],
            )),
            vec!["static.enchant-land", "sba.aura"],
        ),
        (
            "attached-aura-survives-sba",
            growth(with(attach(OWN_FOREST), [PcaStep::Sba])),
            vec!["static.enchant-land", "sba.aura"],
        ),
        (
            "control-change-new-controller-gets-green",
            growth(with(
                attach(OWN_FOREST),
                [
                    PcaStep::GainControl(OWN_FOREST, 1),
                    tap_for_mana(OWN_FOREST, 1),
                ],
            )),
            vec!["effect.add-mana-to-enchanted-controller"],
        ),
        (
            "non-mana-tap-no-trigger",
            growth(with(
                attach(DRAW_LAND),
                [PcaStep::ActivateOther {
                    index: DRAW_LAND,
                    player: 0,
                }],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "tapped-land-cannot-tap-again",
            growth(with(
                attach(OWN_FOREST),
                [tap_for_mana(OWN_FOREST, 0), tap_for_mana(OWN_FOREST, 0)],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "aura-in-hand-does-nothing",
            growth(vec![tap_for_mana(OWN_FOREST, 0)]),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "land-producing-nothing-no-trigger",
            growth(with(attach(COUNTER_LAND), [tap_for_mana(COUNTER_LAND, 1)])),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "land-producing-mana-triggers",
            growth(with(
                attach(COUNTER_LAND),
                [
                    PcaStep::GainControl(OWN_CREATURE, 1),
                    tap_for_mana(COUNTER_LAND, 1),
                ],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "aura-exiled-no-trigger",
            growth(with(
                attach(OWN_FOREST),
                [PcaStep::Exile(GROWTH), tap_for_mana(OWN_FOREST, 0)],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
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
        Shape::AggravatedAssault => ("aggravated-assault", assault_cases()),
        Shape::Boseiju => ("boseiju", boseiju_cases()),
        Shape::WildGrowth => ("wild-growth", growth_cases()),
        Shape::Sokenzan => ("sokenzan", sokenzan_cases()),
        Shape::UtopiaSprawl => ("utopia-sprawl", utopia_cases()),
        Shape::Eiganjo => ("eiganjo", eiganjo_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::PhaseChannelAura { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------
// Eiganjo, Seat of the Empire
// ---------------------------------------------------------------------------------------

const EIGANJO: usize = 0;
const E_OWN_BEAR: usize = 1;
const E_OPPONENT_BEAR: usize = 2;
const E_OPPONENT_IDLE: usize = 3;
const E_OWN_GIANT: usize = 4;

fn eiganjo_world(owner: usize, zone: WorldZone) -> Vec<(WorldCard, PcaRole)> {
    let creature = |name: &str, owner: usize, power: i32| {
        let mut entry = entry(
            name,
            vec![CardType::Creature],
            owner,
            WorldZone::Battlefield,
        );
        entry.0.power = power;
        entry.0.toughness = power;
        entry
    };
    vec![
        under_test(owner, zone),
        creature("Own Bear", 0, 2),
        creature("Opponent Bear", 1, 2),
        creature("Opponent Idler", 1, 2),
        creature("Own Giant", 0, 5),
    ]
}

fn eiganjo(extra: Vec<(WorldCard, PcaRole)>, steps: Vec<PcaStep>) -> PcaScenario {
    eiganjo_owned(0, extra, steps)
}

fn eiganjo_owned(
    owner: usize,
    extra: Vec<(WorldCard, PcaRole)>,
    steps: Vec<PcaStep>,
) -> PcaScenario {
    let mut world = eiganjo_world(owner, WorldZone::Hand);
    world.extend(extra);
    PcaScenario {
        players: 2,
        world,
        library: 3,
        steps,
    }
}

/// Exactly {2}{W} for `player`.
fn eiganjo_mana(player: usize) -> Vec<PcaStep> {
    vec![
        mana(player, ColoredMana::White, 1),
        mana(player, ColoredMana::Colorless, 2),
    ]
}

fn eiganjo_channel(player: usize, target: usize) -> PcaStep {
    PcaStep::Channel {
        index: EIGANJO,
        player,
        targets: vec![target],
    }
}

/// Into combat: A attacks with the Own Bear and the Own Giant; the Opponent Bear blocks the
/// Own Bear.
fn eiganjo_combat() -> Vec<PcaStep> {
    vec![
        PcaStep::Phase(game::Phase::Combat, game::Step::DeclareAttackers),
        PcaStep::Attack(vec![E_OWN_BEAR, E_OWN_GIANT]),
        PcaStep::Phase(game::Phase::Combat, game::Step::DeclareBlockers),
        PcaStep::Block(vec![(E_OWN_BEAR, E_OPPONENT_BEAR)]),
    ]
}

fn eiganjo_cases() -> Vec<Case> {
    let legend = |name: &str| legend(name, vec![CardType::Creature], 0);
    let fire = |target: usize| {
        with(
            eiganjo_combat(),
            eiganjo_mana(0).into_iter().chain([
                eiganjo_channel(0, target),
                PcaStep::Resolve,
                PcaStep::Sba,
            ]),
        )
    };
    let nodes = || {
        vec![
            "effect.damage-target",
            "target.attacking-or-blocking",
            "cost.discard-source",
        ]
    };
    vec![
        (
            "channel-kills-an-attacking-creature",
            eiganjo(vec![], fire(E_OWN_BEAR)),
            nodes(),
        ),
        (
            "channel-kills-a-blocking-creature",
            eiganjo(vec![], fire(E_OPPONENT_BEAR)),
            nodes(),
        ),
        (
            "four-damage-does-not-kill-a-five-five",
            eiganjo(vec![], fire(E_OWN_GIANT)),
            vec!["effect.damage-target", "quantity.four"],
        ),
        (
            "creature-not-in-combat-is-illegal",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(0)
                        .into_iter()
                        .chain([eiganjo_channel(0, E_OPPONENT_IDLE)]),
                ),
            ),
            vec!["target.attacking-or-blocking"],
        ),
        (
            "main-phase-creature-is-illegal",
            eiganjo(
                vec![],
                with(eiganjo_mana(0), [eiganjo_channel(0, E_OWN_BEAR)]),
            ),
            vec!["target.attacking-or-blocking", "phase.combat"],
        ),
        (
            "attacker-after-combat-is-illegal",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    [PcaStep::Phase(
                        game::Phase::PostcombatMain,
                        game::Step::Main,
                    )]
                    .into_iter()
                    .chain(eiganjo_mana(0))
                    .chain([eiganjo_channel(0, E_OWN_BEAR)]),
                ),
            ),
            vec!["target.attacking-or-blocking", "phase.combat"],
        ),
        (
            "blocker-after-combat-is-illegal",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    [PcaStep::Phase(
                        game::Phase::PostcombatMain,
                        game::Step::Main,
                    )]
                    .into_iter()
                    .chain(eiganjo_mana(0))
                    .chain([eiganjo_channel(0, E_OPPONENT_BEAR)]),
                ),
            ),
            vec!["target.attacking-or-blocking", "phase.combat"],
        ),
        (
            "channel-uses-the-stack-and-discards",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(0)
                        .into_iter()
                        .chain([eiganjo_channel(0, E_OWN_BEAR)]),
                ),
            ),
            vec![
                "cost.discard-source",
                "ability.activated-from-hand",
                "stack",
            ],
        ),
        (
            "channel-needs-a-target",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(0).into_iter().chain([PcaStep::Channel {
                        index: EIGANJO,
                        player: 0,
                        targets: vec![],
                    }]),
                ),
            ),
            vec!["target.count"],
        ),
        (
            "two-targets-are-illegal",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(0).into_iter().chain([
                        PcaStep::Channel {
                            index: EIGANJO,
                            player: 0,
                            targets: vec![E_OWN_BEAR, E_OWN_GIANT],
                        },
                        PcaStep::Resolve,
                        PcaStep::Sba,
                    ]),
                ),
            ),
            vec!["target.count"],
        ),
        (
            "needs-white",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::Colorless, 3),
                        eiganjo_channel(0, E_OWN_BEAR),
                    ],
                ),
            ),
            vec!["cost.mana"],
        ),
        (
            "needs-three-mana",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::White, 1),
                        mana(0, ColoredMana::Colorless, 1),
                        eiganjo_channel(0, E_OWN_BEAR),
                    ],
                ),
            ),
            vec!["cost.mana"],
        ),
        (
            "one-legend-reduces-by-one",
            eiganjo(
                vec![legend("Legend A")],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::White, 1),
                        mana(0, ColoredMana::Colorless, 1),
                        eiganjo_channel(0, E_OWN_BEAR),
                        PcaStep::Resolve,
                        PcaStep::Sba,
                    ],
                ),
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "two-legends-reduce-to-white",
            eiganjo(
                vec![legend("Legend A"), legend("Legend B")],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::White, 1),
                        eiganjo_channel(0, E_OWN_BEAR),
                        PcaStep::Resolve,
                        PcaStep::Sba,
                    ],
                ),
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "legends-never-reduce-the-white",
            eiganjo(
                vec![legend("Legend A"), legend("Legend B"), legend("Legend C")],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::Colorless, 3),
                        eiganjo_channel(0, E_OWN_BEAR),
                    ],
                ),
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "opponents-legends-do-not-reduce",
            eiganjo(
                vec![legend_of("Opponent Legend", 1)],
                with(
                    eiganjo_combat(),
                    [
                        mana(0, ColoredMana::White, 1),
                        mana(0, ColoredMana::Colorless, 1),
                        eiganjo_channel(0, E_OWN_BEAR),
                    ],
                ),
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "defender-channels-at-instant-speed",
            eiganjo_owned(
                1,
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(1).into_iter().chain([
                        eiganjo_channel(1, E_OWN_BEAR),
                        PcaStep::Resolve,
                        PcaStep::Sba,
                    ]),
                ),
            ),
            vec!["ability.instant-timing", "target.any-controller"],
        ),
        (
            "target-gone-does-nothing",
            eiganjo(
                vec![],
                with(
                    eiganjo_combat(),
                    eiganjo_mana(0).into_iter().chain([
                        eiganjo_channel(0, E_OWN_BEAR),
                        PcaStep::Exile(E_OWN_BEAR),
                        PcaStep::Resolve,
                    ]),
                ),
            ),
            vec!["target.illegal-on-resolution"],
        ),
        (
            "not-from-the-battlefield",
            PcaScenario {
                players: 2,
                world: eiganjo_world(0, WorldZone::Battlefield),
                library: 3,
                steps: with(
                    eiganjo_combat(),
                    eiganjo_mana(0)
                        .into_iter()
                        .chain([eiganjo_channel(0, E_OWN_BEAR)]),
                ),
            },
            vec!["ability.activated-from-hand"],
        ),
        (
            "taps-for-white",
            PcaScenario {
                players: 2,
                world: eiganjo_world(0, WorldZone::Battlefield),
                library: 3,
                steps: vec![PcaStep::TapForMana {
                    index: EIGANJO,
                    player: 0,
                }],
            },
            vec!["effect.mana"],
        ),
    ]
}

/// A legendary creature `owner` controls.
fn legend_of(name: &str, owner: usize) -> (WorldCard, PcaRole) {
    legend(name, vec![CardType::Creature], owner)
}

// ---------------------------------------------------------------------------------------
// Sokenzan, Crucible of Defiance
// ---------------------------------------------------------------------------------------

const SOKENZAN: usize = 0;
const SZ_EXTRA: usize = 3;

fn sokenzan_world(owner: usize, zone: WorldZone) -> Vec<(WorldCard, PcaRole)> {
    vec![
        under_test(owner, zone),
        entry(
            "Own Bear",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        ),
        entry(
            "Opponent Bear",
            vec![CardType::Creature],
            1,
            WorldZone::Battlefield,
        ),
    ]
}

fn sokenzan_with(
    owner: usize,
    zone: WorldZone,
    extra: Vec<(WorldCard, PcaRole)>,
    steps: Vec<PcaStep>,
) -> PcaScenario {
    let mut world = sokenzan_world(owner, zone);
    world.extend(extra);
    PcaScenario {
        players: 2,
        world,
        library: 3,
        steps,
    }
}

fn sokenzan(extra: Vec<(WorldCard, PcaRole)>, steps: Vec<PcaStep>) -> PcaScenario {
    sokenzan_with(0, WorldZone::Hand, extra, steps)
}

/// Exactly {3}{R} for `player`.
fn sokenzan_mana(player: usize) -> Vec<PcaStep> {
    vec![
        mana(player, ColoredMana::Red, 1),
        mana(player, ColoredMana::Colorless, 3),
    ]
}

fn sokenzan_channel(player: usize) -> PcaStep {
    PcaStep::Channel {
        index: SOKENZAN,
        player,
        targets: vec![],
    }
}

fn sokenzan_cases() -> Vec<Case> {
    let legend = |name: &str| legend(name, vec![CardType::Creature], 0);
    let channel_resolved = |extra| {
        sokenzan(
            extra,
            with(sokenzan_mana(0), [sokenzan_channel(0), PcaStep::Resolve]),
        )
    };
    let nodes = || {
        vec![
            "effect.create-tokens-with-haste",
            "cost.discard-source",
            "cost.legendary-reduction",
        ]
    };
    vec![
        (
            "channel-creates-two-hasty-spirits",
            channel_resolved(vec![]),
            nodes(),
        ),
        (
            "channel-uses-the-stack",
            sokenzan(vec![], with(sokenzan_mana(0), [sokenzan_channel(0)])),
            vec!["cost.discard-source", "ability.activated-from-hand"],
        ),
        (
            "opponent-channels-tokens-are-theirs",
            sokenzan_with(
                1,
                WorldZone::Hand,
                vec![],
                with(sokenzan_mana(1), [sokenzan_channel(1), PcaStep::Resolve]),
            ),
            vec!["effect.create-tokens-with-haste"],
        ),
        (
            "countered-channel-makes-nothing",
            sokenzan(
                vec![],
                with(sokenzan_mana(0), [sokenzan_channel(0), PcaStep::CounterTop]),
            ),
            vec!["effect.create-tokens-with-haste", "cost.discard-source"],
        ),
        (
            "haste-ends-at-end-of-turn",
            channel_resolved(vec![]).into_steps(vec![PcaStep::EndTurn, PcaStep::EndTurn]),
            vec!["effect.create-tokens-with-haste"],
        ),
        (
            "second-channel-two-more-spirits",
            sokenzan(
                vec![under_test(0, WorldZone::Hand)],
                with(
                    sokenzan_mana(0),
                    [sokenzan_channel(0), PcaStep::Resolve]
                        .into_iter()
                        .chain(sokenzan_mana(0))
                        .chain([
                            PcaStep::Channel {
                                index: SZ_EXTRA,
                                player: 0,
                                targets: vec![],
                            },
                            PcaStep::Resolve,
                        ]),
                ),
            ),
            vec!["effect.create-tokens-with-haste"],
        ),
        (
            "instant-speed-on-opponents-turn",
            sokenzan(
                vec![],
                with(
                    vec![PcaStep::EndTurn],
                    sokenzan_mana(0)
                        .into_iter()
                        .chain([sokenzan_channel(0), PcaStep::Resolve]),
                ),
            ),
            vec!["ability.instant-timing"],
        ),
        (
            "instant-speed-during-combat",
            sokenzan(
                vec![],
                with(
                    vec![PcaStep::Phase(
                        game::Phase::Combat,
                        game::Step::DeclareAttackers,
                    )],
                    sokenzan_mana(0)
                        .into_iter()
                        .chain([sokenzan_channel(0), PcaStep::Resolve]),
                ),
            ),
            vec!["ability.instant-timing"],
        ),
        (
            "one-legend-reduces",
            sokenzan(
                vec![legend("Legend A")],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    mana(0, ColoredMana::Colorless, 2),
                    sokenzan_channel(0),
                    PcaStep::Resolve,
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "three-legends-reduce-to-red",
            sokenzan(
                vec![legend("Legend A"), legend("Legend B"), legend("Legend C")],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    sokenzan_channel(0),
                    PcaStep::Resolve,
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "legends-never-reduce-the-red",
            sokenzan(
                vec![
                    legend("Legend A"),
                    legend("Legend B"),
                    legend("Legend C"),
                    legend("Legend D"),
                    legend("Legend E"),
                ],
                vec![mana(0, ColoredMana::Colorless, 4), sokenzan_channel(0)],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "five-legends-still-need-red",
            sokenzan(
                vec![
                    legend("Legend A"),
                    legend("Legend B"),
                    legend("Legend C"),
                    legend("Legend D"),
                    legend("Legend E"),
                ],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    sokenzan_channel(0),
                    PcaStep::Resolve,
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "opponent-legend-does-not-reduce",
            sokenzan(
                vec![role(
                    entry(
                        "Opponent Legend",
                        vec![CardType::Creature],
                        1,
                        WorldZone::Battlefield,
                    ),
                    PcaRole::Legendary,
                )],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    mana(0, ColoredMana::Colorless, 2),
                    sokenzan_channel(0),
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "legendary-noncreature-does-not-reduce",
            sokenzan(
                vec![legend_noncreature("Legend Relic")],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    mana(0, ColoredMana::Colorless, 2),
                    sokenzan_channel(0),
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "nonlegendary-creature-does-not-reduce",
            sokenzan(
                vec![],
                vec![
                    mana(0, ColoredMana::Red, 1),
                    mana(0, ColoredMana::Colorless, 2),
                    sokenzan_channel(0),
                ],
            ),
            vec!["cost.legendary-reduction"],
        ),
        (
            "needs-red",
            sokenzan(
                vec![],
                vec![mana(0, ColoredMana::Colorless, 4), sokenzan_channel(0)],
            ),
            vec!["cost.mana"],
        ),
        (
            "insufficient-mana-keeps-card",
            sokenzan(
                vec![],
                vec![mana(0, ColoredMana::Red, 1), sokenzan_channel(0)],
            ),
            vec!["cost.mana"],
        ),
        (
            "channel-only-from-hand",
            sokenzan_with(
                0,
                WorldZone::Battlefield,
                vec![],
                with(sokenzan_mana(0), [sokenzan_channel(0)]),
            ),
            vec!["cost.discard-source"],
        ),
        (
            "channel-from-graveyard-not-allowed",
            sokenzan_with(
                0,
                WorldZone::Graveyard,
                vec![],
                with(sokenzan_mana(0), [sokenzan_channel(0)]),
            ),
            vec!["cost.discard-source"],
        ),
        (
            "opponent-cannot-channel-my-card",
            sokenzan(vec![], with(sokenzan_mana(1), [sokenzan_channel(1)])),
            vec!["cost.discard-source"],
        ),
        (
            "taps-for-red-on-battlefield",
            sokenzan_with(
                0,
                WorldZone::Battlefield,
                vec![],
                vec![PcaStep::TapForMana {
                    index: SOKENZAN,
                    player: 0,
                }],
            ),
            vec!["ability.mana"],
        ),
    ]
}

fn legend_noncreature(name: &str) -> (WorldCard, PcaRole) {
    legend(name, vec![CardType::Artifact], 0)
}

impl PcaScenario {
    /// The same scenario with `more` steps appended.
    fn into_steps(mut self, more: Vec<PcaStep>) -> Self {
        self.steps.extend(more);
        self
    }
}

// ---------------------------------------------------------------------------------------
// Utopia Sprawl
// ---------------------------------------------------------------------------------------

const UTOPIA: usize = 0;
const U_FOREST: usize = 1;
const U_OPP_FOREST: usize = 2;
const U_MOUNTAIN: usize = 3;
const U_CREATURE: usize = 4;
const U_DRYAD: usize = 5;
const U_COUNTER_FOREST: usize = 6;
const U_DRAW_FOREST: usize = 7;
const U_SECOND: usize = 8;
const U_YAVIMAYA: usize = 9;
const U_SECOND_FOREST: usize = 10;

fn utopia_world() -> Vec<(WorldCard, PcaRole)> {
    let mut dryad = land(
        "Own Dryad Arbor",
        0,
        WorldZone::Battlefield,
        false,
        vec![Subtype::Forest, Subtype::Named("Dryad".into())],
    );
    dryad.0.card_types = vec![CardType::Creature, CardType::Land];
    dryad.0.power = 1;
    dryad.0.toughness = 1;
    let forest = |name: &str, owner: usize| {
        role(
            land(
                name,
                owner,
                WorldZone::Battlefield,
                true,
                vec![Subtype::Forest],
            ),
            PcaRole::ManaSource,
        )
    };
    vec![
        under_test(0, WorldZone::Hand),
        forest("Own Forest", 0),
        forest("Opponent Forest", 1),
        role(
            land(
                "Own Mountain",
                0,
                WorldZone::Battlefield,
                true,
                vec![Subtype::Mountain],
            ),
            PcaRole::ManaSource,
        ),
        entry(
            "Own Creature",
            vec![CardType::Creature],
            0,
            WorldZone::Battlefield,
        ),
        role(dryad, PcaRole::ManaSource),
        role(
            land(
                "Own Creature Counter Forest",
                0,
                WorldZone::Battlefield,
                false,
                vec![Subtype::Forest],
            ),
            PcaRole::CreatureCounter,
        ),
        role(
            land(
                "Own Draw Forest",
                0,
                WorldZone::Battlefield,
                false,
                vec![Subtype::Forest],
            ),
            PcaRole::DrawEngine,
        ),
        under_test(0, WorldZone::Hand),
        role(
            entry(
                "Yavimaya, Cradle of Growth",
                vec![CardType::Land],
                1,
                WorldZone::Hand,
            ),
            PcaRole::Yavimaya,
        ),
        forest("Own Second Forest", 0),
    ]
}

fn utopia(steps: Vec<PcaStep>) -> PcaScenario {
    PcaScenario {
        players: 2,
        world: utopia_world(),
        library: 3,
        steps,
    }
}

fn utopia_cases() -> Vec<Case> {
    use crate::ir::Color;
    let attach = |index: usize, target: usize, color: Color| {
        vec![
            PcaStep::QueueColor(color),
            PcaStep::CastAura {
                index,
                player: 0,
                targets: vec![target],
            },
            PcaStep::Resolve,
        ]
    };
    let on_forest = |color: Color| attach(UTOPIA, U_FOREST, color);
    let nodes = |extra: &'static str| {
        vec![
            "trigger.enchanted-tapped-for-mana",
            "effect.add-chosen-color-mana",
            extra,
        ]
    };
    vec![
        (
            "chosen-red-adds-red",
            utopia(with(on_forest(Color::Red), [tap_for_mana(U_FOREST, 0)])),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "chosen-white-adds-white",
            utopia(with(on_forest(Color::White), [tap_for_mana(U_FOREST, 0)])),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "chosen-blue-adds-blue",
            utopia(with(on_forest(Color::Blue), [tap_for_mana(U_FOREST, 0)])),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "chosen-black-adds-black",
            utopia(with(on_forest(Color::Black), [tap_for_mana(U_FOREST, 0)])),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "chosen-green-adds-green",
            utopia(with(on_forest(Color::Green), [tap_for_mana(U_FOREST, 0)])),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "cast-uses-the-stack",
            utopia(vec![PcaStep::CastAura {
                index: UTOPIA,
                player: 0,
                targets: vec![U_FOREST],
            }]),
            vec!["spell.aura-target"],
        ),
        (
            "resolution-needs-a-color-answer",
            utopia(vec![
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_FOREST],
                },
                PcaStep::Resolve,
            ]),
            vec!["effect.choose-color-as-enters"],
        ),
        (
            "resolves-attached-with-its-color",
            utopia(on_forest(Color::Red)),
            vec!["effect.attach-to-target", "effect.choose-color-as-enters"],
        ),
        (
            "opponent-forest-gives-opponent-chosen-mana",
            utopia(with(
                attach(UTOPIA, U_OPP_FOREST, Color::Blue),
                [tap_for_mana(U_OPP_FOREST, 1)],
            )),
            nodes("target.forest"),
        ),
        (
            "other-forest-unaffected",
            utopia(with(
                on_forest(Color::Red),
                [tap_for_mana(U_SECOND_FOREST, 0)],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "two-sprawls-keep-their-own-colors",
            utopia(with(
                on_forest(Color::Red),
                attach(U_SECOND, U_FOREST, Color::Blue)
                    .into_iter()
                    .chain([tap_for_mana(U_FOREST, 0)]),
            )),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "two-sprawls-on-different-forests",
            utopia(with(
                on_forest(Color::Red),
                attach(U_SECOND, U_SECOND_FOREST, Color::White)
                    .into_iter()
                    .chain([tap_for_mana(U_FOREST, 0), tap_for_mana(U_SECOND_FOREST, 0)]),
            )),
            nodes("effect.choose-color-as-enters"),
        ),
        (
            "mountain-not-targetable",
            utopia(vec![
                PcaStep::QueueColor(Color::Red),
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_MOUNTAIN],
                },
            ]),
            vec!["target.forest"],
        ),
        (
            "creature-not-targetable",
            utopia(vec![
                PcaStep::QueueColor(Color::Red),
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_CREATURE],
                },
            ]),
            vec!["target.forest"],
        ),
        (
            "forest-creature-land-targetable",
            utopia(with(
                attach(UTOPIA, U_DRYAD, Color::Black),
                [tap_for_mana(U_DRYAD, 0)],
            )),
            nodes("target.forest"),
        ),
        (
            "cast-needs-target",
            utopia(vec![PcaStep::CastPermanent {
                index: UTOPIA,
                player: 0,
            }]),
            vec!["spell.aura-target"],
        ),
        (
            "target-leaves-aura-graveyard-no-color-asked",
            utopia(vec![
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_FOREST],
                },
                PcaStep::Exile(U_FOREST),
                PcaStep::Resolve,
            ]),
            vec!["spell.aura-target", "target.recheck"],
        ),
        (
            "enchanted-forest-leaves-sba",
            utopia(with(
                on_forest(Color::Red),
                [PcaStep::Exile(U_FOREST), PcaStep::Sba],
            )),
            vec!["static.enchant-forest", "sba.aura"],
        ),
        (
            "attached-aura-survives-sba",
            utopia(with(on_forest(Color::Red), [PcaStep::Sba])),
            vec!["static.enchant-forest", "sba.aura"],
        ),
        (
            "control-change-new-controller-gets-chosen-mana",
            utopia(with(
                on_forest(Color::Red),
                [PcaStep::GainControl(U_FOREST, 1), tap_for_mana(U_FOREST, 1)],
            )),
            nodes("effect.add-chosen-color-mana"),
        ),
        (
            "non-mana-tap-no-trigger",
            utopia(with(
                attach(UTOPIA, U_DRAW_FOREST, Color::Red),
                [PcaStep::ActivateOther {
                    index: U_DRAW_FOREST,
                    player: 0,
                }],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "tapped-forest-cannot-tap-again",
            utopia(with(
                on_forest(Color::Red),
                [tap_for_mana(U_FOREST, 0), tap_for_mana(U_FOREST, 0)],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "aura-in-hand-does-nothing",
            utopia(vec![tap_for_mana(U_FOREST, 0)]),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "forest-producing-nothing-no-trigger",
            // Its new controller has no creatures, so it produces no mana at all.
            utopia(with(
                attach(UTOPIA, U_COUNTER_FOREST, Color::Red),
                [
                    PcaStep::GainControl(U_COUNTER_FOREST, 1),
                    tap_for_mana(U_COUNTER_FOREST, 1),
                ],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "forest-producing-mana-triggers",
            utopia(with(
                attach(UTOPIA, U_COUNTER_FOREST, Color::Red),
                [tap_for_mana(U_COUNTER_FOREST, 0)],
            )),
            nodes("target.forest"),
        ),
        (
            "aura-exiled-no-trigger",
            utopia(with(
                on_forest(Color::Red),
                [PcaStep::Exile(UTOPIA), tap_for_mana(U_FOREST, 0)],
            )),
            vec!["trigger.enchanted-tapped-for-mana"],
        ),
        (
            "yavimaya-makes-mountain-targetable",
            utopia(with(
                vec![
                    PcaStep::EnterTapped(U_YAVIMAYA),
                    PcaStep::Sba,
                    PcaStep::QueueColor(Color::Red),
                    PcaStep::CastAura {
                        index: UTOPIA,
                        player: 0,
                        targets: vec![U_MOUNTAIN],
                    },
                    PcaStep::Resolve,
                ],
                [tap_for_mana(U_MOUNTAIN, 0)],
            )),
            vec!["target.forest", "effect.add-chosen-color-mana"],
        ),
        (
            "yavimaya-leaves-aura-falls-off-mountain",
            utopia(vec![
                PcaStep::EnterTapped(U_YAVIMAYA),
                PcaStep::Sba,
                PcaStep::QueueColor(Color::Red),
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_MOUNTAIN],
                },
                PcaStep::Resolve,
                PcaStep::Exile(U_YAVIMAYA),
                PcaStep::Sba,
            ]),
            vec!["static.enchant-forest", "sba.aura"],
        ),
        (
            "mountain-without-yavimaya-not-targetable",
            utopia(vec![
                PcaStep::EnterTapped(U_YAVIMAYA),
                PcaStep::Exile(U_YAVIMAYA),
                PcaStep::QueueColor(Color::Red),
                PcaStep::CastAura {
                    index: UTOPIA,
                    player: 0,
                    targets: vec![U_MOUNTAIN],
                },
            ]),
            vec!["target.forest"],
        ),
    ]
}

fn world_entry_definition(
    card: &CardDefinition,
    entry: &WorldCard,
    role: PcaRole,
) -> CardDefinition {
    if role == PcaRole::UnderTest {
        return card.clone();
    }
    let mut definition = world_definition(entry);
    match role {
        PcaRole::Plain | PcaRole::UnderTest => {}
        PcaRole::Legendary => definition.supertypes.push(Supertype::Legendary),
        PcaRole::ManaSource => definition.abilities.push(Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        }),
        PcaRole::CreatureCounter => definition.abilities.push(Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddManaForEachControlledPermanent {
                mana: ManaSymbol::Green,
                player: crate::ir::AffectedPlayer::Controller,
                card_types: vec![CardType::Creature],
            }],
        }),
        PcaRole::Yavimaya => {
            definition = crate::generated::yavimaya_cradle_of_growth::definition().clone();
        }
        PcaRole::DrawEngine => definition.abilities.push(Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        }),
    }
    definition
}

/// The index of the first ability of `kind` (or 0, so a mutated card fails in the engine).
fn first_ability(definition: &CardDefinition, kind: AbilityKind) -> usize {
    definition
        .abilities
        .iter()
        .position(|ability| ability.kind == kind)
        .unwrap_or(0)
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &PcaScenario,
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
    let mut world = Vec::with_capacity(case.world.len());
    let mut definitions = Vec::with_capacity(case.world.len());
    for (entry, role) in &case.world {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = world_entry_definition(card, entry, *role);
        let id = state.register_card(definition.clone(), entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
        }
        world.push(id);
        definitions.push(definition);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            PcaStep::AddMana {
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
            PcaStep::Phase(phase, step) => {
                state.game.turn.phase = *phase;
                state.game.turn.step = *step;
                None
            }
            PcaStep::FinishMain => state
                .game
                .turn
                .finish_main()
                .map_err(EngineError::Game)
                .err(),
            PcaStep::FinishCombat => {
                if state.game.turn.phase == game::Phase::Combat {
                    state.game.turn.finish_combat();
                    None
                } else {
                    Some(EngineError::UnsupportedCondition)
                }
            }
            PcaStep::EndTurn => {
                state.end_turn();
                state.game.turn.phase = game::Phase::PrecombatMain;
                state.game.turn.step = game::Step::Main;
                None
            }
            PcaStep::Activate { index, player } => {
                let definition = &definitions[*index];
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(
                        definition,
                        first_ability(definition, AbilityKind::Activated),
                        *player,
                        id,
                        &[],
                        &[],
                        None,
                    )
                    .err()
            }
            PcaStep::Channel {
                index,
                player,
                targets,
            } => {
                let targets = targets
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .activate_from_hand(
                        world[*index],
                        first_ability(&definitions[*index], AbilityKind::Activated),
                        *player,
                        &targets,
                    )
                    .err()
            }
            PcaStep::CastAura {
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
            PcaStep::CastPermanent { index, player } => {
                state.cast_permanent(world[*index], *player).err()
            }
            PcaStep::TapForMana { index, player } => {
                let definition = &definitions[*index];
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(
                        definition,
                        first_ability(definition, AbilityKind::Mana),
                        *player,
                        id,
                        &[],
                        &[],
                        None,
                    )
                    .err()
            }
            PcaStep::ActivateOther { index, player } => {
                let definition = &definitions[*index];
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(
                        definition,
                        first_ability(definition, AbilityKind::Activated),
                        *player,
                        id,
                        &[],
                        &[],
                        None,
                    )
                    .err()
            }
            PcaStep::Resolve => state.resolve_top(None).err(),
            PcaStep::ResolveSearch { search, card } => state
                .resolve_top_with_target_controller_search(TargetControllerSearchChoice {
                    search: *search,
                    card: card.map(|index| world[index]),
                })
                .err(),
            PcaStep::CounterTop => state.counter_top().err(),
            PcaStep::Tap(index) => {
                state
                    .game
                    .set_tapped(world[*index], true)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PcaStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PcaStep::GainControl(index, controller) => {
                state
                    .game
                    .gain_control(world[*index], player(*controller))
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PcaStep::EnterTapped(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Battlefield)
                    .map_err(EngineError::Game)?;
                state
                    .game
                    .set_tapped(world[*index], true)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PcaStep::Sba => state.creature_state_based_actions().err(),
            PcaStep::Attack(indexes) => {
                let ids = indexes
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                state.attackers_declared(&ids).err()
            }
            PcaStep::Block(pairs) => {
                let ids = pairs
                    .iter()
                    .map(|(attacker, blocker)| {
                        Ok((
                            state.legacy_object_id(world[*attacker])?,
                            state.legacy_object_id(world[*blocker])?,
                        ))
                    })
                    .collect::<Result<Vec<_>, EngineError>>()?;
                state.declare_blockers(&ids).err()
            }
            PcaStep::QueueColor(color) => {
                state.queue_color_choice(*color);
                None
            }
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &PcaScenario) -> ScenarioSnapshot {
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
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn assault_card() -> CardDefinition {
        crate::generated::aggravated_assault::definition().clone()
    }

    fn boseiju_card() -> CardDefinition {
        crate::generated::boseiju_who_endures::definition().clone()
    }

    fn growth_card() -> CardDefinition {
        crate::generated::wild_growth::definition().clone()
    }

    fn sokenzan_card() -> CardDefinition {
        crate::generated::sokenzan_crucible_of_defiance::definition().clone()
    }

    fn utopia_card() -> CardDefinition {
        crate::generated::utopia_sprawl::definition().clone()
    }

    fn eiganjo_card() -> CardDefinition {
        crate::generated::eiganjo_seat_of_the_empire::definition().clone()
    }

    fn cards() -> [CardDefinition; 6] {
        [
            assault_card(),
            boseiju_card(),
            growth_card(),
            sokenzan_card(),
            utopia_card(),
            eiganjo_card(),
        ]
    }

    #[test]
    fn eiganjo_deals_four_to_an_attacking_or_blocking_creature() {
        let card = eiganjo_card();
        let graveyard = |player: usize| format!(r#"{{"Graveyard":{player}}}"#);
        let battlefield = r#""Battlefield""#.to_owned();
        let hand = |player: usize| format!(r#"{{"Hand":{player}}}"#);
        // (id, error, stack depth, Eiganjo's zone, Own Bear's, Opponent Bear's, Own Giant's)
        type Expected = (
            &'static str,
            Option<&'static str>,
            usize,
            String,
            String,
            String,
            String,
        );
        let cases: Vec<Expected> = vec![
            (
                "channel-kills-an-attacking-creature",
                None,
                0,
                graveyard(0),
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "channel-kills-a-blocking-creature",
                None,
                0,
                graveyard(0),
                battlefield.clone(),
                graveyard(1),
                battlefield.clone(),
            ),
            (
                "four-damage-does-not-kill-a-five-five",
                None,
                0,
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "creature-not-in-combat-is-illegal",
                Some("IllegalSelection"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "main-phase-creature-is-illegal",
                Some("IllegalSelection"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "attacker-after-combat-is-illegal",
                Some("IllegalSelection"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "blocker-after-combat-is-illegal",
                Some("IllegalSelection"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "channel-uses-the-stack-and-discards",
                None,
                1,
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "channel-needs-a-target",
                Some("MissingTarget"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "two-targets-are-illegal",
                Some("WrongSelectionCount"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "needs-white",
                Some("CannotPayMana"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "needs-three-mana",
                Some("CannotPayMana"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "one-legend-reduces-by-one",
                None,
                0,
                graveyard(0),
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "two-legends-reduce-to-white",
                None,
                0,
                graveyard(0),
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "legends-never-reduce-the-white",
                Some("CannotPayMana"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "opponents-legends-do-not-reduce",
                Some("CannotPayMana"),
                0,
                hand(0),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "defender-channels-at-instant-speed",
                None,
                0,
                graveyard(1),
                graveyard(0),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "target-gone-does-nothing",
                None,
                0,
                graveyard(0),
                r#""Exile""#.to_owned(),
                battlefield.clone(),
                battlefield.clone(),
            ),
            (
                "not-from-the-battlefield",
                Some("IllegalSelection"),
                0,
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
                battlefield.clone(),
            ),
        ];
        for (id, error, stack, eiganjo, bear, blocker, giant) in cases {
            let done = run_case(&card, id);
            assert_eq!(done.activation_error.as_deref(), error, "{id}");
            assert_eq!(done.stack_depth, stack, "{id}");
            assert_eq!(zone_of(&done, &card.name), eiganjo, "{id}");
            assert_eq!(zone_of(&done, "Own Bear"), bear, "{id}");
            assert_eq!(zone_of(&done, "Opponent Bear"), blocker, "{id}");
            assert_eq!(zone_of(&done, "Own Giant"), giant, "{id}");
        }
        let white = run_case(&card, "taps-for-white");
        assert_eq!(white.activation_error, None);
        assert_eq!(mana_added(&white), vec![(0, ColoredMana::White, 1)]);
        let giant = game_json(&run_case(&card, "four-damage-does-not-kill-a-five-five"));
        let damage = giant[0]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[1]["name"] == "Own Giant")
            .unwrap()[3]["marked_damage"]
            .clone();
        assert_eq!(damage, serde_json::json!(4));
    }

    fn run_case(card: &CardDefinition, id: &str) -> ScenarioSnapshot {
        let scenario = generate_scenarios(card)
            .into_iter()
            .find(|scenario| scenario.id.ends_with(id))
            .unwrap_or_else(|| panic!("missing scenario {id}"));
        let ScenarioAction::PhaseChannelAura { case } = &scenario.action else {
            panic!("{id} is not a phase/channel/aura scenario");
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

    fn turn(snapshot: &ScenarioSnapshot) -> serde_json::Value {
        game_json(snapshot)[4].clone()
    }

    fn zone_of(snapshot: &ScenarioSnapshot, name: &str) -> String {
        let json = game_json(snapshot);
        let card = json[0]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[1]["name"] == name)
            .unwrap_or_else(|| panic!("no card {name}"));
        card[2].to_string()
    }

    fn tapped(snapshot: &ScenarioSnapshot, name: &str) -> bool {
        let json = game_json(snapshot);
        json[0]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[1]["name"] == name)
            .unwrap_or_else(|| panic!("no card {name}"))[3]["tapped"]
            .as_bool()
            .unwrap()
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
                    matches!(scenario.action, ScenarioAction::PhaseChannelAura { .. })
                })
                .count();
            assert!(family > 10, "{}", card.name);
            // Only Boseiju's `{T}: Add {G}` also gets the generic mana-ability scenarios.
            let others = scenarios.len() - 1 - family;
            assert_eq!(
                others,
                if card.name.starts_with("Boseiju")
                    || card.name.starts_with("Sokenzan")
                    || card.name.starts_with("Eiganjo")
                {
                    13
                } else {
                    0
                },
                "{}",
                card.name
            );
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
            assert!(mutations.len() >= 8, "{}: {}", card.name, mutations.len());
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
    fn aggravated_assault_untaps_and_sequences_phases() {
        let card = assault_card();
        let done = run_case(&card, "untaps-creatures-adds-phases");
        assert_eq!(done.activation_error, None);
        assert!(!tapped(&done, "Own Bear") && !tapped(&done, "Own Wolf"));
        assert!(tapped(&done, "Own Relic") && tapped(&done, "Opponent Bear"));
        assert_eq!(turn(&done)["additional_combat_main_pairs"], 1);
        assert!(done.mana.is_empty());
        for (id, phase, combat) in [
            ("precombat-to-first-combat", "Combat", 1),
            ("precombat-to-postcombat-main", "PostcombatMain", 1),
            ("precombat-extra-combat", "Combat", 2),
            ("precombat-extra-main", "PostcombatMain", 2),
            ("precombat-then-ending", "Ending", 2),
            ("without-activation-ending", "Ending", 1),
            ("postcombat-activation", "PostcombatMain", 2),
            ("postcombat-activation-then-ending", "Ending", 2),
            ("two-activations", "PostcombatMain", 3),
            ("two-activations-then-ending", "Ending", 3),
            ("during-extra-main", "PostcombatMain", 3),
        ] {
            let snapshot = run_case(&card, id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(turn(&snapshot)["phase"], phase, "{id}");
            assert_eq!(turn(&snapshot)["combat_number"], combat, "{id}");
        }
        for id in [
            "not-during-combat",
            "not-during-upkeep",
            "not-on-opponents-turn",
            "not-with-nonempty-stack",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("ActivationConditionNotMet"),
                "{id}"
            );
        }
        for id in ["short-one-red", "short-one-generic"] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("CannotPayMana"),
                "{id}"
            );
        }
        assert_eq!(
            run_case(&card, "generic-paid-with-red").activation_error,
            None
        );
        assert_eq!(run_case(&card, "uses-the-stack").stack_depth, 1);
        assert!(
            run_case(&card, "opponent-cannot-activate")
                .activation_error
                .is_some()
        );
        assert!(tapped(
            &run_case(&card, "late-creature-stays-tapped"),
            "Late Creature"
        ));
        assert!(!tapped(
            &run_case(&card, "creature-entering-before-resolution-untaps"),
            "Late Creature"
        ));
        assert!(!tapped(
            &run_case(&card, "stolen-creature-untaps"),
            "Opponent Bear"
        ));
        assert!(tapped(
            &run_case(&card, "lost-creature-stays-tapped"),
            "Own Wolf"
        ));
        let outside = run_case(&card, "resolves-outside-main-adds-no-phase");
        assert!(!tapped(&outside, "Own Bear"));
        assert!(turn(&outside).get("additional_combat_main_pairs").is_none());
        let attacked = run_case(&card, "attacked-creature-untaps-postcombat");
        assert!(!tapped(&attacked, "Own Bear"));
        assert_eq!(turn(&attacked)["combat_number"], 2);
    }

    #[test]
    fn boseiju_channel_costs_targets_and_search() {
        let card = boseiju_card();
        let declined = run_case(&card, "destroys-artifact-search-declined");
        assert_eq!(declined.activation_error, None);
        assert_eq!(zone_of(&declined, "Opponent Relic"), r#"{"Graveyard":1}"#);
        assert_eq!(zone_of(&declined, &card.name), r#"{"Graveyard":0}"#);
        assert!(
            declined
                .events
                .contains(&Event::TargetControllerSearchDeclined(1))
        );
        let found = run_case(&card, "destroys-enchantment-searches-forest");
        assert_eq!(zone_of(&found, "Library Forest"), r#""Battlefield""#);
        assert!(!tapped(&found, "Library Forest"));
        assert!(found.events.contains(&Event::LibrarySearchedAndShuffled(1)));
        assert_eq!(
            zone_of(
                &run_case(&card, "destroys-nonbasic-land-searches-dual"),
                "Library Dual"
            ),
            r#""Battlefield""#
        );
        for id in [
            "search-rejects-nonland",
            "search-rejects-land-without-basic-type",
            "search-rejects-another-library",
            "decline-with-card-rejected",
            "basic-land-not-targetable",
            "own-artifact-not-targetable",
            "creature-not-targetable",
            "control-change-third-player-not-first-library",
            "other-player-cannot-channel",
            "not-from-graveyard",
            "not-from-battlefield",
            "taps-for-green-once",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("IllegalSelection"),
                "{id}"
            );
        }
        assert_eq!(
            run_case(&card, "resolution-needs-search-answer")
                .activation_error
                .as_deref(),
            Some("MissingSearchChoice")
        );
        for id in [
            "needs-generic-without-legends",
            "needs-green",
            "colored-never-reduced",
            "legendary-noncreature-does-not-count",
            "opponent-legend-does-not-count",
            "nonlegendary-creature-does-not-count",
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some("CannotPayMana"),
                "{id}"
            );
        }
        for id in [
            "one-legend-reduces",
            "tapped-legend-counts",
            "stolen-legend-counts",
            "basic-artifact-land-targetable",
            "uses-the-stack",
            "countered-costs-stay-paid",
        ] {
            assert_eq!(run_case(&card, id).activation_error, None, "{id}");
        }
        let floor = run_case(&card, "two-legends-floor-at-zero");
        assert_eq!(floor.activation_error, None);
        assert_eq!(floor.mana, vec![(ColoredMana::Colorless, 1)]);
        let survives = run_case(&card, "indestructible-survives-search-still-offered");
        assert_eq!(
            zone_of(&survives, "Opponent Darksteel Relic"),
            r#""Battlefield""#
        );
        assert_eq!(zone_of(&survives, "Library Forest"), r#""Battlefield""#);
        let fizzled = run_case(&card, "target-exiled-fizzles");
        assert!(fizzled.events.contains(&Event::AbilityFizzled));
        assert_eq!(zone_of(&fizzled, "Library Forest"), r#"{"Library":1}"#);
        let third = run_case(&card, "control-change-third-player-searches");
        assert_eq!(zone_of(&third, "Third Player Island"), r#""Battlefield""#);
        assert!(
            run_case(&card, "control-change-to-activator-fizzles")
                .events
                .contains(&Event::AbilityFizzled)
        );
        let countered = run_case(&card, "countered-costs-stay-paid");
        assert_eq!(zone_of(&countered, "Opponent Relic"), r#""Battlefield""#);
        assert_eq!(zone_of(&countered, &card.name), r#"{"Graveyard":0}"#);
        assert_eq!(
            mana_added(&run_case(&card, "taps-for-green")),
            vec![(0, ColoredMana::Green, 1)]
        );
    }

    #[test]
    fn wild_growth_attaches_and_adds_green() {
        let card = growth_card();
        let own = run_case(&card, "own-land-adds-additional-green");
        assert_eq!(own.activation_error, None);
        assert_eq!(own.mana, vec![(ColoredMana::Green, 2)]);
        assert_eq!(own.stack_depth, 0);
        let opponent = run_case(&card, "opponent-land-gives-opponent-green");
        assert_eq!(
            mana_added(&opponent),
            vec![(1, ColoredMana::Green, 1), (1, ColoredMana::Green, 1)]
        );
        assert!(opponent.mana.is_empty());
        assert_eq!(
            run_case(&card, "other-land-unaffected").mana,
            vec![(ColoredMana::Green, 1)]
        );
        assert_eq!(
            run_case(&card, "two-auras-two-additional").mana,
            vec![(ColoredMana::Green, 3)]
        );
        assert_eq!(
            run_case(&card, "creature-not-targetable")
                .activation_error
                .as_deref(),
            Some("IllegalSelection")
        );
        assert_eq!(
            run_case(&card, "cast-needs-target")
                .activation_error
                .as_deref(),
            Some("MissingTarget")
        );
        let fizzled = run_case(&card, "target-leaves-aura-graveyard");
        assert!(fizzled.events.contains(&Event::AbilityFizzled));
        assert_eq!(zone_of(&fizzled, &card.name), r#"{"Graveyard":0}"#);
        let sba = run_case(&card, "enchanted-land-leaves-sba");
        assert_eq!(
            game_json(&sba)[0]
                .as_array()
                .unwrap()
                .iter()
                .filter(|entry| entry[1]["name"] == card.name.as_str()
                    && entry[2] == serde_json::json!({"Graveyard": 0}))
                .count(),
            1
        );
        let kept = run_case(&card, "attached-aura-survives-sba");
        assert!(
            !kept
                .events
                .iter()
                .any(|event| matches!(event, Event::PermanentPutIntoGraveyard(_)))
        );
        assert_eq!(
            mana_added(&run_case(&card, "control-change-new-controller-gets-green")),
            vec![(1, ColoredMana::Green, 1), (1, ColoredMana::Green, 1)]
        );
        assert!(mana_added(&run_case(&card, "non-mana-tap-no-trigger")).is_empty());
        let twice = run_case(&card, "tapped-land-cannot-tap-again");
        assert_eq!(twice.activation_error.as_deref(), Some("IllegalSelection"));
        assert_eq!(twice.mana, vec![(ColoredMana::Green, 2)]);
        assert_eq!(
            run_case(&card, "aura-in-hand-does-nothing").mana,
            vec![(ColoredMana::Green, 1)]
        );
        assert_eq!(
            run_case(&card, "aura-exiled-no-trigger").mana,
            vec![(ColoredMana::Green, 1)]
        );
        assert_eq!(run_case(&card, "cast-uses-the-stack").stack_depth, 1);
        let nothing = run_case(&card, "land-producing-nothing-no-trigger");
        assert_eq!(nothing.activation_error, None);
        assert!(mana_added(&nothing).is_empty());
        assert_eq!(
            mana_added(&run_case(&card, "land-producing-mana-triggers")),
            vec![(1, ColoredMana::Green, 1), (1, ColoredMana::Green, 1)]
        );
    }

    fn objects_named(snapshot: &ScenarioSnapshot, name: &str) -> Vec<serde_json::Value> {
        game_json(snapshot)[0]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| entry[1]["name"] == name)
            .cloned()
            .collect()
    }

    #[test]
    fn sokenzan_channel_makes_two_hasty_spirits_with_legendary_reduction() {
        let card = sokenzan_card();
        let done = run_case(&card, "channel-creates-two-hasty-spirits");
        assert_eq!(done.activation_error, None);
        assert_eq!(done.stack_depth, 0);
        assert!(done.mana.is_empty());
        assert_eq!(zone_of(&done, &card.name), r#"{"Graveyard":0}"#);
        let spirits = objects_named(&done, "Spirit Token");
        assert_eq!(spirits.len(), 2);
        for spirit in &spirits {
            assert_eq!(spirit[2], serde_json::json!("Battlefield"));
            assert_eq!(spirit[3]["controller"], serde_json::json!(0));
            assert_eq!(spirit[3]["granted_keywords"], serde_json::json!(["Haste"]));
        }
        assert_eq!(
            done.events
                .iter()
                .filter(|event| matches!(event, Event::TokenCreated(_, 0)))
                .count(),
            2
        );
        let used_stack = run_case(&card, "channel-uses-the-stack");
        assert_eq!(used_stack.stack_depth, 1);
        assert!(objects_named(&used_stack, "Spirit Token").is_empty());
        let opponent = run_case(&card, "opponent-channels-tokens-are-theirs");
        assert!(
            objects_named(&opponent, "Spirit Token")
                .iter()
                .all(|spirit| spirit[3]["controller"] == serde_json::json!(1))
        );
        assert!(
            objects_named(
                &run_case(&card, "countered-channel-makes-nothing"),
                "Spirit Token"
            )
            .is_empty()
        );
        let ended = run_case(&card, "haste-ends-at-end-of-turn");
        assert!(
            objects_named(&ended, "Spirit Token")
                .iter()
                .all(|spirit| spirit[3].get("granted_keywords").is_none())
        );
        assert_eq!(objects_named(&ended, "Spirit Token").len(), 2);
        let twice = run_case(&card, "second-channel-two-more-spirits");
        assert_eq!(twice.activation_error, None);
        assert_eq!(objects_named(&twice, "Spirit Token").len(), 4);
        for id in [
            "instant-speed-on-opponents-turn",
            "instant-speed-during-combat",
            "one-legend-reduces",
            "three-legends-reduce-to-red",
            "five-legends-still-need-red",
        ] {
            let case = run_case(&card, id);
            assert_eq!(case.activation_error, None, "{id}");
            assert_eq!(objects_named(&case, "Spirit Token").len(), 2, "{id}");
            assert!(case.mana.is_empty(), "{id}");
        }
        for (id, error) in [
            ("legends-never-reduce-the-red", "CannotPayMana"),
            ("opponent-legend-does-not-reduce", "CannotPayMana"),
            ("legendary-noncreature-does-not-reduce", "CannotPayMana"),
            ("nonlegendary-creature-does-not-reduce", "CannotPayMana"),
            ("needs-red", "CannotPayMana"),
            ("insufficient-mana-keeps-card", "CannotPayMana"),
            ("channel-only-from-hand", "IllegalSelection"),
            ("channel-from-graveyard-not-allowed", "IllegalSelection"),
            ("opponent-cannot-channel-my-card", "IllegalSelection"),
        ] {
            let case = run_case(&card, id);
            assert_eq!(case.activation_error.as_deref(), Some(error), "{id}");
            assert!(objects_named(&case, "Spirit Token").is_empty(), "{id}");
        }
        assert_eq!(
            zone_of(&run_case(&card, "insufficient-mana-keeps-card"), &card.name),
            r#"{"Hand":0}"#
        );
        assert_eq!(
            run_case(&card, "taps-for-red-on-battlefield").mana,
            vec![(ColoredMana::Red, 1)]
        );
    }

    #[test]
    fn utopia_sprawl_adds_the_chosen_color_to_the_enchanted_forests_controller() {
        let card = utopia_card();
        let color = |case: &str| run_case(&card, case).mana;
        assert_eq!(
            color("chosen-red-adds-red"),
            vec![(ColoredMana::Red, 1), (ColoredMana::Green, 1)]
        );
        assert_eq!(
            color("chosen-white-adds-white"),
            vec![(ColoredMana::White, 1), (ColoredMana::Green, 1)]
        );
        assert_eq!(
            color("chosen-blue-adds-blue"),
            vec![(ColoredMana::Blue, 1), (ColoredMana::Green, 1)]
        );
        assert_eq!(
            color("chosen-black-adds-black"),
            vec![(ColoredMana::Black, 1), (ColoredMana::Green, 1)]
        );
        assert_eq!(
            color("chosen-green-adds-green"),
            vec![(ColoredMana::Green, 2)]
        );
        assert_eq!(
            color("two-sprawls-keep-their-own-colors"),
            vec![
                (ColoredMana::Blue, 1),
                (ColoredMana::Red, 1),
                (ColoredMana::Green, 1)
            ]
        );
        assert_eq!(
            color("two-sprawls-on-different-forests"),
            vec![
                (ColoredMana::White, 1),
                (ColoredMana::Red, 1),
                (ColoredMana::Green, 2)
            ]
        );
        assert_eq!(
            color("other-forest-unaffected"),
            vec![(ColoredMana::Green, 1)]
        );
        let opponent = run_case(&card, "opponent-forest-gives-opponent-chosen-mana");
        assert_eq!(
            mana_added(&opponent),
            vec![(1, ColoredMana::Green, 1), (1, ColoredMana::Blue, 1)]
        );
        assert!(opponent.mana.is_empty());
        assert_eq!(
            mana_added(&run_case(
                &card,
                "control-change-new-controller-gets-chosen-mana"
            )),
            vec![(1, ColoredMana::Green, 1), (1, ColoredMana::Red, 1)]
        );
        assert_eq!(
            mana_added(&run_case(&card, "forest-creature-land-targetable")),
            vec![(0, ColoredMana::Green, 1), (0, ColoredMana::Black, 1)]
        );
        assert_eq!(
            mana_added(&run_case(&card, "forest-producing-mana-triggers")),
            // Two creatures (Own Creature and the Dryad Arbor) make {G}{G}, then the bonus.
            vec![(0, ColoredMana::Green, 2), (0, ColoredMana::Red, 1)]
        );
        for id in [
            "forest-producing-nothing-no-trigger",
            "non-mana-tap-no-trigger",
        ] {
            let case = run_case(&card, id);
            assert_eq!(case.activation_error, None, "{id}");
            assert!(
                mana_added(&case)
                    .iter()
                    .all(|(_, mana, _)| *mana != ColoredMana::Red),
                "{id}"
            );
        }
        assert_eq!(
            color("aura-in-hand-does-nothing"),
            vec![(ColoredMana::Green, 1)]
        );
        assert_eq!(
            color("aura-exiled-no-trigger"),
            vec![(ColoredMana::Green, 1)]
        );
        let twice = run_case(&card, "tapped-forest-cannot-tap-again");
        assert_eq!(twice.activation_error.as_deref(), Some("IllegalSelection"));
        for (id, error) in [
            ("mountain-not-targetable", "IllegalSelection"),
            ("creature-not-targetable", "IllegalSelection"),
            (
                "mountain-without-yavimaya-not-targetable",
                "IllegalSelection",
            ),
            ("cast-needs-target", "MissingTarget"),
            ("resolution-needs-a-color-answer", "MissingColorChoice"),
        ] {
            assert_eq!(
                run_case(&card, id).activation_error.as_deref(),
                Some(error),
                "{id}"
            );
        }
        assert_eq!(run_case(&card, "cast-uses-the-stack").stack_depth, 1);
        let fizzled = run_case(&card, "target-leaves-aura-graveyard-no-color-asked");
        assert_eq!(fizzled.activation_error, None);
        assert!(fizzled.events.contains(&Event::AbilityFizzled));
        assert_eq!(zone_of(&fizzled, &card.name), r#"{"Graveyard":0}"#);
        let attached = run_case(&card, "resolves-attached-with-its-color");
        assert!(
            attached
                .events
                .iter()
                .any(|event| matches!(event, Event::ColorChosen(_, crate::ir::Color::Red)))
        );
        let sba = run_case(&card, "enchanted-forest-leaves-sba");
        assert_eq!(zone_of(&sba, &card.name), r#"{"Graveyard":0}"#);
        let kept = run_case(&card, "attached-aura-survives-sba");
        assert_eq!(zone_of(&kept, &card.name), r#""Battlefield""#);
        // Yavimaya makes the Mountain a Forest (so it is enchantable and taps for the bonus);
        // when Yavimaya leaves the Aura is put into the graveyard.
        assert_eq!(
            mana_added(&run_case(&card, "yavimaya-makes-mountain-targetable"))
                .iter()
                .filter(|(_, mana, _)| *mana == ColoredMana::Red)
                .count(),
            1
        );
        let fell = run_case(&card, "yavimaya-leaves-aura-falls-off-mountain");
        assert_eq!(zone_of(&fell, &card.name), r#"{"Graveyard":0}"#);
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let mut no_combat = assault_card();
        no_combat.abilities[0].effects.pop();
        assert_eq!(shape(&no_combat), None);
        let mut plain_channel = boseiju_card();
        plain_channel.abilities[1].cost =
            Cost::Mana(vec![ManaSymbol::Generic(1), ManaSymbol::Green]);
        assert_eq!(shape(&plain_channel), None);
        let mut no_enchant = growth_card();
        no_enchant.abilities.remove(1);
        assert_eq!(shape(&no_enchant), None);
        assert!(generate(&no_enchant).is_none());
        assert_eq!(
            shape(&crate::generated::sol_ring::definition().clone()),
            Some(None)
        );
    }
}
