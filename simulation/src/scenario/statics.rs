//! Executed scenarios for the entry statics, run in a registered world (real card instances
//! with definitions) through the engine's real cast, entry, and resolution paths:
//!
//! - Anointed Procession and Parallel Lives (`ir::is_token_doubler_card`): Farmer Cotton is
//!   cast for X and its enters trigger creates X Halflings and X Food under the caster's
//!   control; each doubler its controller controls doubles them (Parallel Lives only the
//!   creature tokens); an opponent's doubler or one in hand does nothing.
//! - Impact Tremors (`ir::is_impact_tremors_card`): each creature entering under its
//!   controller's control (cast, put onto the battlefield, or created as a token) triggers 1
//!   damage to each opponent; noncreature permanents and other players' creatures don't.
//! - Panharmonicon (`ir::is_panharmonicon_card`): an artifact or creature entering makes its
//!   controller's triggers of permanents (Farmer Cotton's own enters trigger, Impact Tremors)
//!   trigger an additional time per Panharmonicon.
//! - Warren Warleader (`ir::is_warren_warleader_card`): offspring {2} paid as it is cast makes
//!   a 1/1 token copy (not when unpaid or put onto the battlefield); "whenever you attack"
//!   creates a tapped and attacking Rabbit or gives attacking creatures +1/+1 until end of turn.
//! - Caretaker's Talent (`ir::is_caretakers_talent_card`): one or more tokens its controller
//!   controls entering draws a card at most once each turn; {W} and {3}{W} level-ups at sorcery
//!   speed; becoming level 2 copies a target token its controller controls; level 3 gives its
//!   controller's creature tokens +2/+2.
//! - Clever Concealment (`ir::is_clever_concealment_card`): any number of target nonland
//!   permanents its controller controls phase out (convoke may pay); phased-out permanents are
//!   treated as though they do not exist and phase in, untapping, during their controller's
//!   next untap step without entering the battlefield.
//!
//! The whole shared game, every engine event, life totals, the stack, and mana pools are
//! snapshotted, so each mutation is killed by executed behavior. Unsupported shapes fail
//! closed: `generate` returns `None`, which leaves only the definition scenario.

use super::*;

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Farmer Cotton (generated definition): `{X}{G}{W}`, "When Farmer Cotton enters, create X
    /// 1/1 white Halfling creature tokens and X Food tokens."
    FarmerCotton,
    /// Impact Tremors (generated definition).
    ImpactTremors,
    /// "Green Bear": a {1}{G} 2/2 green creature.
    GreenBear,
    /// "Stone": a {1} noncreature artifact.
    Stone,
    /// "Glyph": a {1}{W} enchantment.
    Glyph,
    /// "Field": a land with no abilities.
    Field,
    /// "Rabbit Scout": a {W} 1/1 Rabbit creature.
    RabbitScout,
    /// Head of the Homestead (generated): a Rabbit Citizen whose ETB creates two 1/1 Rabbit
    /// tokens.
    HeadOfTheHomestead,
    /// "Bird Scout": a {W} 1/1 Bird creature.
    BirdScout,
    /// "Mouse Scout": a {W} 1/1 Mouse creature.
    MouseScout,
    /// "Bat Scout": a {W} 1/1 Bat creature.
    BatScout,
    /// Parallel Lives (generated): doubles creature tokens its controller creates.
    ParallelLives,
    /// Anointed Procession (generated): doubles every token its controller creates.
    AnointedProcession,
    /// Valley Questcaller (generated): other Rabbits, Bats, Birds, and Mice its controller
    /// controls get +1/+1.
    ValleyQuestcaller,
    /// "Big Wurm": a {4}{G}{G} 6/4 green creature.
    BigWurm,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntCard {
    pub role: EntRole,
    pub owner: usize,
    pub zone: EntZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntStep {
    /// Add mana to player 0's pool.
    AddMana { color: ColoredMana, amount: u8 },
    /// Player 0 casts world card `index` announcing X, paying from the pool.
    Cast { index: usize, x: u8 },
    /// Player 0 casts world permanent card `index` (no {X} in its cost), paying from the pool.
    CastPermanent(usize),
    /// World card `index` is put onto the battlefield under `controller`'s control (not cast).
    Put { index: usize, controller: usize },
    /// Queue the target choice (world indexes; empty for "no target") for the next targeted
    /// trigger put on the stack (`GameState::trigger_target_choices`).
    TriggerTargets(Vec<usize>),
    /// Resolve the top stack object answering its "you may" with `bool`.
    ResolveChoosing(bool),
    /// Resolve the whole stack, answering every "you may" with `bool`.
    ResolveAllChoosing(bool),
    /// End the turn (cleanup ends "until end of turn" effects and per-turn counts).
    EndTurn,
    /// Exile world card `index` (from wherever it is).
    Exile(usize),
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Resolve the top stack object answering its scry 1: bottom (`true`) or top.
    ResolveScry(bool),
    /// Resolve the whole stack, answering every scry with `bool` (other objects resolve with no
    /// choices).
    ResolveAllScrying(bool),
    /// Record world permanent `index`'s current characteristics in the snapshot (the last
    /// observation wins).
    Observe(usize),
    /// Record the `ordinal`th battlefield token's characteristics (creation order).
    ObserveToken(usize),
    /// Player 0 casts world instant or sorcery `index`, paying from the pool.
    CastSpell(usize),
    /// Player 0 casts world instant or sorcery `index` announcing X, targeting the `token`th
    /// battlefield token (creation order), paying from the pool.
    CastSpellTargetingToken { index: usize, x: u8, token: usize },
    /// World permanent `index` becomes tapped (as if by an effect; nothing triggers).
    Tap(usize),
    /// Pass the turn around the table back to player 0's precombat main phase (player 0's
    /// permanents are no longer summoning sick).
    NextOwnTurn,
    /// Player 0 activates the first granted ability (`GameState::effective_definition`, the
    /// index after its own abilities) of the `token`th battlefield token (creation order),
    /// choosing `color`.
    TapTokenForMana { token: usize, color: ColoredMana },
    /// Player 0 activates the first granted ability of world permanent `index`, choosing
    /// `color`.
    TapWorldForMana { index: usize, color: ColoredMana },
    /// World permanent `index` is put into its owner's graveyard (as if destroyed), then the
    /// pending dies triggers go on the stack.
    Destroy(usize),
    /// Player 0 activates world permanent `index`'s own ability `ability` (no mana choice).
    ActivateOwn { index: usize, ability: usize },
    /// World permanent `index` (player 0's) deals one combat damage step's damage unblocked to
    /// player 1 (`GameState::deal_unblocked_combat_damage_in_step`).
    UnblockedDamageStep { index: usize, first_strike: bool },
    /// World permanent `index` (player 0's) deals its combat damage unblocked to player 1 in a
    /// single step (`GameState::deal_unblocked_combat_damage`).
    UnblockedDamage(usize),
    /// Player 0 casts world permanent card `index` paying its offspring cost too
    /// (`GameState::cast_permanent_paying_mana_with_offspring`), paying from the pool.
    CastOffspring(usize),
    /// Queue a mode choice (mode index, no targets) for the next modal trigger put on the stack
    /// (`GameState::mode_choices`).
    ChooseMode(usize),
    /// The active player declares world permanents `indexes` as attackers
    /// (`GameState::attackers_declared`).
    Attack(Vec<usize>),
    /// The `ordinal`th battlefield token (creation order, player 0's) deals its combat damage
    /// unblocked to player 1 in a single step (`GameState::deal_unblocked_combat_damage`).
    TokenUnblockedDamage(usize),
    /// Record the `ordinal`th battlefield token copy's characteristics (a token copied from a
    /// card's definition, not created from a `TokenDefinition`; creation order).
    ObserveTokenCopy(usize),
    /// Queue the target choice for the next targeted trigger put on the stack: the
    /// `ordinal`th battlefield tokens (creation order among tokens made from a
    /// `TokenDefinition`, any controller); empty for "no target".
    TriggerTargetTokens(Vec<usize>),
    /// Player 0 casts the world instant `index` paying its mana from the pool, targeting the
    /// world cards `targets` then the `tokens`th battlefield tokens (creation order), tapping
    /// the world creatures `convoke` for convoke (each pays one generic mana).
    CastTargeting {
        index: usize,
        targets: Vec<usize>,
        tokens: Vec<usize>,
        convoke: Vec<usize>,
    },
    /// The engine's untap step for the active player (after `EndTurn`, CR 502).
    UntapStep,
}

#[derive(Clone, Debug)]
pub struct EntScenario {
    pub players: usize,
    pub world: Vec<EntCard>,
    pub steps: Vec<EntStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Doubler,
    Tremors,
    Panharmonicon,
    AuraShards,
    Harvestrite,
    Questcaller,
    SecondHarvest,
    CommonGood,
    Springleaf,
    EnduringVitality,
    GreatHenge,
    Jetmir,
    WarrenWarleader,
    CaretakersTalent,
    CleverConcealment,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_entry_statics_part(ability)
        || crate::ir::is_the_great_henge_part(ability)
        || crate::ir::is_jetmir_part(ability)
        || crate::ir::is_warren_warleader_part(ability)
        || crate::ir::is_caretakers_talent_part(ability)
        || crate::ir::is_clever_concealment_part(ability)
}

/// True if the card is one of this family's whole-card shapes.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    crate::ir::is_entry_statics_card(card)
        || crate::ir::is_enduring_vitality_card(card)
        || crate::ir::is_the_great_henge_card(card)
        || crate::ir::is_jetmir_card(card)
        || crate::ir::is_warren_warleader_card(card)
        || crate::ir::is_caretakers_talent_card(card)
        || crate::ir::is_clever_concealment_card(card)
}

fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_token_doubler_card(card) {
        return Some(Some(Shape::Doubler));
    }
    if crate::ir::is_impact_tremors_card(card) {
        return Some(Some(Shape::Tremors));
    }
    if crate::ir::is_panharmonicon_card(card) {
        return Some(Some(Shape::Panharmonicon));
    }
    if crate::ir::is_aura_shards_card(card) {
        return Some(Some(Shape::AuraShards));
    }
    if crate::ir::is_harvestrite_host_card(card) {
        return Some(Some(Shape::Harvestrite));
    }
    if crate::ir::is_valley_questcaller_card(card) {
        return Some(Some(Shape::Questcaller));
    }
    if crate::ir::is_second_harvest_card(card) {
        return Some(Some(Shape::SecondHarvest));
    }
    if crate::ir::is_for_the_common_good_card(card) {
        return Some(Some(Shape::CommonGood));
    }
    if crate::ir::is_springleaf_parade_card(card) {
        return Some(Some(Shape::Springleaf));
    }
    if crate::ir::is_enduring_vitality_card(card) {
        return Some(Some(Shape::EnduringVitality));
    }
    if crate::ir::is_the_great_henge_card(card) {
        return Some(Some(Shape::GreatHenge));
    }
    if crate::ir::is_jetmir_card(card) {
        return Some(Some(Shape::Jetmir));
    }
    if crate::ir::is_warren_warleader_card(card) {
        return Some(Some(Shape::WarrenWarleader));
    }
    if crate::ir::is_caretakers_talent_card(card) {
        return Some(Some(Shape::CaretakersTalent));
    }
    if crate::ir::is_clever_concealment_card(card) {
        return Some(Some(Shape::CleverConcealment));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
}

fn role_definition(card: &CardDefinition, role: EntRole) -> CardDefinition {
    let plain = |name: &str, cost: Vec<ManaSymbol>, card_types, power, toughness| CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types,
        subtypes: vec![],
        power,
        toughness,
        abilities: vec![],
        other_face: None,
    };
    match role {
        EntRole::UnderTest => card.clone(),
        EntRole::FarmerCotton => crate::generated::farmer_cotton::definition().clone(),
        EntRole::ImpactTremors => crate::generated::impact_tremors::definition().clone(),
        EntRole::GreenBear => plain(
            "Green Bear",
            vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            vec![CardType::Creature],
            2,
            2,
        ),
        EntRole::Stone => plain(
            "Stone",
            vec![ManaSymbol::Generic(1)],
            vec![CardType::Artifact],
            0,
            0,
        ),
        EntRole::Glyph => plain(
            "Glyph",
            vec![ManaSymbol::Generic(1), ManaSymbol::White],
            vec![CardType::Enchantment],
            0,
            0,
        ),
        EntRole::Field => plain("Field", vec![], vec![CardType::Land], 0, 0),
        EntRole::BigWurm => plain(
            "Big Wurm",
            vec![ManaSymbol::Generic(4), ManaSymbol::Green, ManaSymbol::Green],
            vec![CardType::Creature],
            6,
            4,
        ),
        EntRole::RabbitScout => {
            let mut scout = plain(
                "Rabbit Scout",
                vec![ManaSymbol::White],
                vec![CardType::Creature],
                1,
                1,
            );
            scout.subtypes = vec![crate::ir::Subtype::Rabbit];
            scout
        }
        EntRole::HeadOfTheHomestead => {
            crate::generated::head_of_the_homestead::definition().clone()
        }
        EntRole::ParallelLives => crate::generated::parallel_lives::definition().clone(),
        EntRole::ValleyQuestcaller => crate::generated::valley_questcaller::definition().clone(),
        EntRole::AnointedProcession => crate::generated::anointed_procession::definition().clone(),
        EntRole::BirdScout | EntRole::MouseScout | EntRole::BatScout => {
            let (name, kind) = match role {
                EntRole::BirdScout => ("Bird Scout", "BIRD"),
                EntRole::MouseScout => ("Mouse Scout", "MOUSE"),
                _ => ("Bat Scout", "BAT"),
            };
            let mut scout = plain(
                name,
                vec![ManaSymbol::White],
                vec![CardType::Creature],
                1,
                1,
            );
            scout.subtypes = vec![crate::ir::Subtype::Named(kind.into())];
            scout
        }
    }
}

type Case = (&'static str, EntScenario, Vec<&'static str>);

fn card(role: EntRole, owner: usize, zone: EntZone) -> EntCard {
    EntCard { role, owner, zone }
}

fn scenario(players: usize, world: Vec<EntCard>, steps: Vec<EntStep>) -> EntScenario {
    EntScenario {
        players,
        world,
        steps,
    }
}

/// Pay and cast Farmer Cotton (world card `index`) for X, then resolve everything.
fn cotton(index: usize, x: u8) -> Vec<EntStep> {
    let mut steps = vec![
        EntStep::AddMana {
            color: ColoredMana::Green,
            amount: 1,
        },
        EntStep::AddMana {
            color: ColoredMana::White,
            amount: 1,
        },
    ];
    if x > 0 {
        steps.push(EntStep::AddMana {
            color: ColoredMana::Colorless,
            amount: x,
        });
    }
    steps.extend([EntStep::Cast { index, x }, EntStep::ResolveAll]);
    steps
}

fn put(index: usize, controller: usize) -> EntStep {
    EntStep::Put { index, controller }
}

fn doubler_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |doublers: &[(usize, EntZone)]| {
        let mut world = vec![card(FarmerCotton, 0, Hand)];
        world.extend(
            doublers
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "one-doubler-x-one",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 1)),
            vec!["effect.double-tokens", "filter.token-type"],
        ),
        (
            "one-doubler-x-two",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 2)),
            vec!["effect.double-tokens", "filter.token-type"],
        ),
        (
            "two-doublers-multiply",
            scenario(
                2,
                world(&[(0, Battlefield), (0, Battlefield)]),
                cotton(0, 1),
            ),
            vec!["effect.double-tokens", "replacement.stacking"],
        ),
        (
            "x-zero-creates-none",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 0)),
            vec!["effect.double-tokens"],
        ),
        (
            "opponents-doubler-does-nothing",
            scenario(2, world(&[(1, Battlefield)]), cotton(0, 1)),
            vec!["effect.double-tokens", "controller.you"],
        ),
        (
            "doubler-in-hand-does-nothing",
            scenario(2, world(&[(0, Hand)]), cotton(0, 1)),
            vec!["duration.battlefield"],
        ),
        (
            "doubler-for-each-controller",
            scenario(
                2,
                world(&[(0, Battlefield), (1, Battlefield)]),
                cotton(0, 2),
            ),
            vec!["effect.double-tokens", "controller.you"],
        ),
    ]
}

fn tremors_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, Stone, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |tremors: &[(usize, EntZone)]| {
        let mut world = vec![
            card(GreenBear, 0, Hand),
            card(Stone, 0, Hand),
            card(FarmerCotton, 0, Hand),
        ];
        world.extend(
            tremors
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "creature-enters-damages-each-opponent",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(0, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "trigger-uses-stack",
            scenario(3, world(&[(0, Battlefield)]), vec![put(0, 0)]),
            vec!["trigger.creature-enters", "ability.stack"],
        ),
        (
            "opponents-creature-no-trigger",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(0, 1), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "controller.you"],
        ),
        (
            "opponents-tremors-damages-you",
            scenario(
                3,
                world(&[(1, Battlefield)]),
                vec![put(0, 1), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "noncreature-no-trigger",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(1, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "filter.creature"],
        ),
        (
            "cast-creature-and-tokens-each-trigger",
            scenario(3, world(&[(0, Battlefield)]), cotton(2, 2)),
            vec![
                "trigger.creature-enters",
                "trigger.tokens",
                "filter.creature",
            ],
        ),
        (
            "two-tremors-two-triggers",
            scenario(
                3,
                world(&[(0, Battlefield), (0, Battlefield)]),
                vec![put(0, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "tremors-in-hand-no-trigger",
            scenario(3, world(&[(0, Hand)]), vec![put(0, 0), EntStep::ResolveAll]),
            vec!["duration.battlefield"],
        ),
        (
            "tremors-entering-no-trigger",
            scenario(3, world(&[(0, Hand)]), vec![put(3, 0), EntStep::ResolveAll]),
            vec!["trigger.creature-enters", "filter.creature"],
        ),
    ]
}

fn panharmonicon_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, ImpactTremors, Stone, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |pans: &[(usize, EntZone)], tremors: Option<usize>| {
        let mut world = vec![
            card(FarmerCotton, 0, Hand),
            card(GreenBear, 0, Hand),
            card(Stone, 0, Hand),
        ];
        if let Some(owner) = tremors {
            world.push(card(ImpactTremors, owner, Battlefield));
        } else {
            world.push(card(Stone, 1, Hand));
        }
        world.extend(
            pans.iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "enters-trigger-twice",
            scenario(2, world(&[(0, Battlefield)], None), cotton(0, 1)),
            vec!["effect.additional-trigger", "trigger.self-enters"],
        ),
        (
            "both-triggers-on-stack",
            scenario(
                2,
                world(&[(0, Battlefield)], None),
                vec![
                    EntStep::AddMana {
                        color: ColoredMana::Green,
                        amount: 1,
                    },
                    EntStep::AddMana {
                        color: ColoredMana::White,
                        amount: 1,
                    },
                    EntStep::AddMana {
                        color: ColoredMana::Colorless,
                        amount: 2,
                    },
                    EntStep::Cast { index: 0, x: 2 },
                    EntStep::Resolve,
                ],
            ),
            vec!["effect.additional-trigger", "ability.stack"],
        ),
        (
            "two-panharmonicons-three-times",
            scenario(
                2,
                world(&[(0, Battlefield), (0, Battlefield)], None),
                cotton(0, 1),
            ),
            vec!["effect.additional-trigger", "replacement.stacking"],
        ),
        (
            "opponents-panharmonicon-does-nothing",
            scenario(2, world(&[(1, Battlefield)], None), cotton(0, 1)),
            vec!["effect.additional-trigger", "controller.you"],
        ),
        (
            "panharmonicon-in-hand-does-nothing",
            scenario(2, world(&[(0, Hand)], None), cotton(0, 1)),
            vec!["duration.battlefield"],
        ),
        (
            "creature-enters-tremors-twice",
            scenario(
                2,
                world(&[(0, Battlefield)], Some(0)),
                vec![put(1, 0), EntStep::ResolveAll],
            ),
            vec!["effect.additional-trigger", "trigger.other-permanent"],
        ),
        (
            "tokens-each-trigger-tremors-twice",
            scenario(2, world(&[(0, Battlefield)], Some(0)), cotton(0, 1)),
            vec!["effect.additional-trigger", "trigger.tokens"],
        ),
        (
            "opponents-tremors-not-doubled",
            scenario(
                2,
                world(&[(0, Battlefield)], Some(1)),
                vec![put(1, 1), EntStep::ResolveAll],
            ),
            vec!["effect.additional-trigger", "controller.you"],
        ),
    ]
}

/// Aura Shards: "Whenever a creature you control enters, you may destroy target artifact or
/// enchantment." World: 0 Aura Shards (A's battlefield unless stated), 1 Green Bear (A's
/// hand), 2 Stone and 3 Glyph (B's battlefield), 4 Stone (A's hand), 5 Farmer Cotton (A's
/// hand), 6 Green Bear (B's hand), 7 Field and 8 Green Bear (B's battlefield). Targets are
/// chosen as the trigger is put on the stack; the "you may" as it resolves.
fn aura_shards_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, Field, Glyph, GreenBear, Stone, UnderTest};
    use EntStep::{Resolve, ResolveAllChoosing, ResolveChoosing, TriggerTargets};
    use EntZone::{Battlefield, Hand};
    let world = |shards: &[(usize, EntZone)]| {
        let mut world = vec![
            card(UnderTest, 0, Battlefield),
            card(GreenBear, 0, Hand),
            card(Stone, 1, Battlefield),
            card(Glyph, 1, Battlefield),
            card(Stone, 0, Hand),
            card(FarmerCotton, 0, Hand),
            card(GreenBear, 1, Hand),
            card(Field, 1, Battlefield),
            card(GreenBear, 1, Battlefield),
        ];
        world.extend(
            shards
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    let only = |owner: usize, zone: EntZone| {
        let mut world = world(&[]);
        world[0] = card(UnderTest, owner, zone);
        world
    };
    let targets = |indexes: &[usize]| TriggerTargets(indexes.to_vec());
    let mut cotton_steps = vec![targets(&[2]), targets(&[3])];
    cotton_steps.extend(cotton(5, 1));
    cotton_steps.pop();
    cotton_steps.push(ResolveAllChoosing(true));
    vec![
        (
            "creature-enters-destroys-artifact",
            scenario(
                2,
                world(&[]),
                vec![targets(&[2]), put(1, 0), ResolveChoosing(true)],
            ),
            vec![
                "trigger.creature-enters",
                "effect.destroy",
                "target.artifact",
            ],
        ),
        (
            "destroys-enchantment",
            scenario(
                2,
                world(&[]),
                vec![targets(&[3]), put(1, 0), ResolveChoosing(true)],
            ),
            vec!["effect.destroy", "target.enchantment"],
        ),
        (
            "may-decline",
            scenario(
                2,
                world(&[]),
                vec![targets(&[2]), put(1, 0), ResolveChoosing(false)],
            ),
            vec!["effect.optional"],
        ),
        (
            "resolve-without-answer-fails-closed",
            scenario(2, world(&[]), vec![targets(&[2]), put(1, 0), Resolve]),
            vec!["effect.optional"],
        ),
        (
            "trigger-uses-stack",
            scenario(2, world(&[]), vec![targets(&[3]), put(1, 0)]),
            vec![
                "trigger.creature-enters",
                "ability.stack",
                "target.on-trigger",
            ],
        ),
        (
            "missing-target-choice-fails-closed",
            scenario(2, world(&[]), vec![put(1, 0)]),
            vec!["target.on-trigger"],
        ),
        (
            "land-target-rejected",
            scenario(2, world(&[]), vec![targets(&[7]), put(1, 0)]),
            vec!["target.artifact", "target.enchantment"],
        ),
        (
            "creature-target-rejected",
            scenario(2, world(&[]), vec![targets(&[8]), put(1, 0)]),
            vec!["target.artifact", "target.enchantment"],
        ),
        (
            "two-targets-rejected",
            scenario(2, world(&[]), vec![targets(&[2, 3]), put(1, 0)]),
            vec!["target.count"],
        ),
        (
            "can-destroy-itself",
            scenario(
                2,
                world(&[]),
                vec![targets(&[0]), put(1, 0), ResolveChoosing(true)],
            ),
            vec!["effect.destroy", "target.any-controller"],
        ),
        // Aura Shards is itself a legal target, so "no target" is never legal while it is on
        // the battlefield (CR 603.3d).
        (
            "no-target-while-one-is-legal-rejected",
            scenario(2, world(&[]), vec![targets(&[]), put(1, 0)]),
            vec!["target.on-trigger"],
        ),
        (
            "opponents-creature-no-trigger",
            scenario(2, world(&[]), vec![put(6, 1)]),
            vec!["trigger.creature-enters", "controller.you"],
        ),
        (
            "noncreature-no-trigger",
            scenario(2, world(&[]), vec![put(4, 0)]),
            vec!["trigger.creature-enters", "filter.creature"],
        ),
        (
            "creature-and-token-each-trigger",
            scenario(2, world(&[]), cotton_steps),
            vec![
                "trigger.creature-enters",
                "trigger.tokens",
                "effect.destroy",
            ],
        ),
        (
            "two-shards-same-target-second-fizzles",
            scenario(
                2,
                world(&[(0, Battlefield)]),
                vec![
                    targets(&[2]),
                    targets(&[2]),
                    put(1, 0),
                    ResolveAllChoosing(true),
                ],
            ),
            vec!["effect.destroy", "target.recheck"],
        ),
        (
            "opponents-shards-not-for-you",
            scenario(2, only(1, Battlefield), vec![put(1, 0)]),
            vec!["controller.you"],
        ),
        (
            "opponents-shards-triggers-for-opponent",
            scenario(
                2,
                only(1, Battlefield),
                vec![targets(&[2]), put(6, 1), ResolveChoosing(true)],
            ),
            vec!["controller.you", "effect.destroy"],
        ),
        (
            "shards-in-hand-no-trigger",
            scenario(2, only(0, Hand), vec![put(1, 0)]),
            vec!["duration.battlefield"],
        ),
    ]
}

/// Harvestrite Host: "Whenever this or another Rabbit you control enters, target creature you
/// control gets +1/+0 until end of turn. Then draw a card if this is the second time this
/// ability has resolved this turn." World: 0 Harvestrite Host (A's battlefield unless
/// stated), 1-3 Rabbit Scout (A's hand), 4 Green Bear (A's battlefield, the usual target), 5
/// Green Bear (A's hand), 6 Rabbit Scout (B's hand), 7 Green Bear (B's battlefield), 8 Head of
/// the Homestead (A's hand), 9-13 five Fields in A's library. Each Rabbit entering resolves
/// fully before the next.
fn harvestrite_cases() -> Vec<Case> {
    use EntRole::{Field, GreenBear, HeadOfTheHomestead, RabbitScout, UnderTest};
    use EntStep::{EndTurn, Exile, ResolveAll, TriggerTargets};
    use EntZone::{Battlefield, Hand, Library};
    let world = |host: EntZone, extra: &[(usize, EntZone)]| {
        let mut world = vec![
            card(UnderTest, 0, host),
            card(RabbitScout, 0, Hand),
            card(RabbitScout, 0, Hand),
            card(RabbitScout, 0, Hand),
            card(GreenBear, 0, Battlefield),
            card(GreenBear, 0, Hand),
            card(RabbitScout, 1, Hand),
            card(GreenBear, 1, Battlefield),
            card(HeadOfTheHomestead, 0, Hand),
        ];
        world.extend((0..5).map(|_| card(Field, 0, Library)));
        world.extend(
            extra
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    let bear = || TriggerTargets(vec![4]);
    let rabbit = |index: usize| vec![bear(), put(index, 0), ResolveAll];
    let steps = |parts: Vec<Vec<EntStep>>| parts.into_iter().flatten().collect::<Vec<_>>();
    vec![
        (
            "host-enters-boosts-target",
            scenario(2, world(Hand, &[]), rabbit(0)),
            vec![
                "trigger.this-enters",
                "effect.boost-target",
                "target.controlled-creature",
            ],
        ),
        (
            "trigger-uses-stack",
            scenario(2, world(Battlefield, &[]), vec![bear(), put(1, 0)]),
            vec!["trigger.another-rabbit", "ability.stack"],
        ),
        (
            "second-resolution-draws",
            scenario(
                2,
                world(Battlefield, &[]),
                steps(vec![rabbit(1), rabbit(2)]),
            ),
            vec!["effect.draw-second-time", "effect.boost-target"],
        ),
        (
            "third-resolution-does-not-draw",
            scenario(
                2,
                world(Battlefield, &[]),
                steps(vec![rabbit(1), rabbit(2), rabbit(3)]),
            ),
            vec!["effect.draw-second-time"],
        ),
        (
            "non-rabbit-creature-no-trigger",
            scenario(2, world(Battlefield, &[]), vec![put(5, 0), ResolveAll]),
            vec!["filter.rabbit"],
        ),
        (
            "opponents-rabbit-no-trigger",
            scenario(2, world(Battlefield, &[]), vec![put(6, 1), ResolveAll]),
            vec!["controller.you"],
        ),
        (
            "count-resets-at-end-of-turn",
            scenario(
                2,
                world(Battlefield, &[]),
                steps(vec![rabbit(1), vec![EndTurn], rabbit(2)]),
            ),
            vec!["effect.draw-second-time", "duration.turn"],
        ),
        (
            "boost-ends-at-end-of-turn",
            scenario(
                2,
                world(Battlefield, &[]),
                steps(vec![rabbit(1), vec![EndTurn]]),
            ),
            vec!["effect.boost-target", "duration.end-of-turn"],
        ),
        (
            "fizzled-resolution-does-not-count",
            scenario(
                2,
                world(Battlefield, &[]),
                steps(vec![
                    vec![bear(), put(1, 0), Exile(4), ResolveAll],
                    vec![TriggerTargets(vec![0]), put(2, 0), ResolveAll],
                    vec![TriggerTargets(vec![0]), put(3, 0), ResolveAll],
                ]),
            ),
            vec!["target.recheck", "effect.draw-second-time"],
        ),
        (
            "opponents-creature-target-rejected",
            scenario(
                2,
                world(Battlefield, &[]),
                vec![TriggerTargets(vec![7]), put(1, 0)],
            ),
            vec!["target.controlled-creature"],
        ),
        (
            "noncreature-target-rejected",
            scenario(
                2,
                world(Battlefield, &[]),
                vec![TriggerTargets(vec![9]), put(1, 0)],
            ),
            vec!["target.controlled-creature"],
        ),
        (
            "missing-target-choice-fails-closed",
            scenario(2, world(Battlefield, &[]), vec![put(1, 0)]),
            vec!["target.on-trigger"],
        ),
        (
            "head-and-its-rabbit-tokens-each-trigger",
            scenario(
                2,
                world(Battlefield, &[]),
                vec![bear(), bear(), bear(), put(8, 0), ResolveAll],
            ),
            vec![
                "trigger.another-rabbit",
                "trigger.tokens",
                "effect.draw-second-time",
            ],
        ),
        (
            "host-in-hand-no-trigger",
            scenario(2, world(Hand, &[]), vec![put(1, 0), ResolveAll]),
            vec!["duration.battlefield"],
        ),
        (
            "two-hosts-count-separately",
            scenario(
                2,
                world(Battlefield, &[(0, Battlefield)]),
                steps(vec![
                    vec![bear(), bear(), put(1, 0), ResolveAll],
                    vec![bear(), bear(), put(2, 0), ResolveAll],
                ]),
            ),
            vec!["effect.draw-second-time", "trigger.per-source"],
        ),
    ]
}

/// Valley Questcaller: "Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control
/// enter, scry 1. Other Rabbits, Bats, Birds, and Mice you control get +1/+1." World: 0 Valley
/// Questcaller (A's battlefield unless stated), 1 Rabbit Scout, 2 Bird Scout, 3 Mouse Scout, 4
/// Bat Scout, 5 Green Bear (all A's hand), 6 Rabbit Scout (B's hand), 7 Head of the Homestead
/// (A's hand), 8 Green Bear (A's battlefield), 9 Rabbit Scout (A's battlefield), 10 Stone, 11
/// Field (A's library, Field on top), 12 a second Questcaller (A's hand).
fn questcaller_cases() -> Vec<Case> {
    use EntRole::*;
    use EntStep::{Exile, Observe, ObserveToken, ResolveAll, ResolveAllScrying};
    use EntZone::{Battlefield, Hand, Library};
    let world = |questcaller: EntZone| {
        vec![
            card(UnderTest, 0, questcaller),
            card(RabbitScout, 0, Hand),
            card(BirdScout, 0, Hand),
            card(MouseScout, 0, Hand),
            card(BatScout, 0, Hand),
            card(GreenBear, 0, Hand),
            card(RabbitScout, 1, Hand),
            card(HeadOfTheHomestead, 0, Hand),
            card(GreenBear, 0, Battlefield),
            card(RabbitScout, 0, Battlefield),
            card(Stone, 0, Library),
            card(Field, 0, Library),
            card(UnderTest, 0, Hand),
        ]
    };
    let field = || world(Battlefield);
    vec![
        (
            "rabbit-enters-scry-bottom",
            scenario(2, field(), vec![put(1, 0), ResolveAllScrying(true)]),
            vec!["trigger.one-or-more", "filter.rabbit", "effect.scry-bottom"],
        ),
        (
            "rabbit-enters-scry-top",
            scenario(2, field(), vec![put(1, 0), ResolveAllScrying(false)]),
            vec!["trigger.one-or-more", "effect.scry-top"],
        ),
        (
            "scry-needs-an-answer",
            scenario(2, field(), vec![put(1, 0), ResolveAll]),
            vec!["effect.scry-choice"],
        ),
        (
            "scry-uses-stack",
            scenario(2, field(), vec![put(1, 0)]),
            vec!["ability.stack"],
        ),
        (
            "bird-triggers",
            scenario(2, field(), vec![put(2, 0), ResolveAllScrying(true)]),
            vec!["filter.bird"],
        ),
        (
            "mouse-triggers",
            scenario(2, field(), vec![put(3, 0), ResolveAllScrying(true)]),
            vec!["filter.mouse"],
        ),
        (
            "bat-triggers",
            scenario(2, field(), vec![put(4, 0), ResolveAllScrying(true)]),
            vec!["filter.bat"],
        ),
        (
            "other-creature-no-trigger",
            scenario(2, field(), vec![put(5, 0), ResolveAll]),
            vec!["filter.types"],
        ),
        (
            "opponents-rabbit-no-trigger",
            scenario(2, field(), vec![put(6, 1), ResolveAll]),
            vec!["controller.you"],
        ),
        (
            "itself-entering-no-trigger",
            scenario(2, world(Hand), vec![put(0, 0), ResolveAll]),
            vec!["filter.other"],
        ),
        (
            "two-tokens-one-trigger",
            scenario(2, field(), vec![put(7, 0), ResolveAllScrying(true)]),
            vec!["trigger.one-or-more", "trigger.batch"],
        ),
        (
            "two-separate-entries-two-triggers",
            scenario(
                2,
                field(),
                vec![
                    put(1, 0),
                    put(2, 0),
                    EntStep::ResolveScry(true),
                    EntStep::ResolveScry(true),
                    ResolveAll,
                ],
            ),
            vec!["trigger.batch"],
        ),
        (
            "empty-library-no-answer",
            scenario(
                2,
                field(),
                vec![Exile(10), Exile(11), put(1, 0), ResolveAll],
            ),
            vec!["effect.scry-empty"],
        ),
        (
            "questcaller-and-rabbit-together",
            scenario(2, world(Hand), vec![put(0, 0), Observe(9)]),
            vec!["anthem.rabbit", "anthem.enters"],
        ),
        (
            "anthem-boosts-rabbit",
            scenario(2, field(), vec![Observe(9)]),
            vec!["anthem.rabbit"],
        ),
        (
            "anthem-boosts-bird",
            scenario(
                2,
                field(),
                vec![put(2, 0), ResolveAllScrying(false), Observe(2)],
            ),
            vec!["anthem.bird"],
        ),
        (
            "anthem-boosts-mouse",
            scenario(
                2,
                field(),
                vec![put(3, 0), ResolveAllScrying(false), Observe(3)],
            ),
            vec!["anthem.mouse"],
        ),
        (
            "anthem-boosts-bat",
            scenario(
                2,
                field(),
                vec![put(4, 0), ResolveAllScrying(false), Observe(4)],
            ),
            vec!["anthem.bat"],
        ),
        (
            "anthem-skips-other-types",
            scenario(2, field(), vec![Observe(8)]),
            vec!["anthem.types"],
        ),
        (
            "anthem-skips-itself",
            scenario(2, field(), vec![Observe(0)]),
            vec!["anthem.other"],
        ),
        (
            "anthem-skips-opponents-rabbit",
            scenario(2, field(), vec![put(6, 1), ResolveAll, Observe(6)]),
            vec!["anthem.controller"],
        ),
        (
            "anthem-boosts-rabbit-tokens",
            scenario(
                2,
                field(),
                vec![put(7, 0), ResolveAllScrying(false), ObserveToken(0)],
            ),
            vec!["anthem.rabbit", "anthem.tokens"],
        ),
        (
            "anthem-ends-when-it-leaves",
            scenario(2, field(), vec![Exile(0), Observe(9)]),
            vec!["anthem.battlefield"],
        ),
        (
            "two-questcallers-boost-each-other",
            scenario(
                2,
                field(),
                vec![put(12, 0), ResolveAllScrying(false), Observe(0)],
            ),
            vec!["anthem.other", "anthem.stacks"],
        ),
    ]
}

/// Second Harvest cases. World 0 is Second Harvest in A's hand, 1 Farmer Cotton in A's hand
/// (cast for X: X Halflings and X Food), 2 Head of the Homestead in A's hand (put onto the
/// battlefield: two Rabbit tokens), then any doublers.
fn harvest_cases() -> Vec<Case> {
    use EntRole::{AnointedProcession, FarmerCotton, HeadOfTheHomestead, ParallelLives, UnderTest};
    use EntStep::{CastSpell, ObserveToken, ResolveAll};
    use EntZone::{Battlefield, Hand};
    let world = |extra: &[(EntRole, usize, EntZone)]| {
        let mut world = vec![
            card(UnderTest, 0, Hand),
            card(FarmerCotton, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
        ];
        world.extend(
            extra
                .iter()
                .map(|(role, owner, zone)| card(*role, *owner, *zone)),
        );
        world
    };
    let pay = |green: u8, colorless: u8| {
        vec![
            EntStep::AddMana {
                color: ColoredMana::Green,
                amount: green,
            },
            EntStep::AddMana {
                color: ColoredMana::Colorless,
                amount: colorless,
            },
            CastSpell(0),
        ]
    };
    let harvest = || {
        let mut steps = pay(2, 2);
        steps.push(ResolveAll);
        steps
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let head = |controller: usize| vec![put(2, controller), ResolveAll];
    vec![
        (
            "copies-creature-and-noncreature-tokens",
            scenario(2, world(&[]), then(cotton(1, 1), harvest())),
            vec!["effect.token-copy", "filter.token"],
        ),
        (
            "copies-two-rabbits",
            scenario(2, world(&[]), then(head(0), harvest())),
            vec!["effect.token-copy", "quantity.each"],
        ),
        (
            "copy-is-a-one-one-white-rabbit",
            scenario(
                2,
                world(&[]),
                then(then(head(0), harvest()), vec![ObserveToken(2)]),
            ),
            vec!["effect.token-copy", "copy.characteristics"],
        ),
        (
            "copies-every-kind-once",
            scenario(2, world(&[]), then(then(cotton(1, 2), head(0)), harvest())),
            vec!["effect.token-copy", "quantity.each"],
        ),
        (
            "no-tokens-creates-nothing",
            scenario(2, world(&[]), harvest()),
            vec!["effect.token-copy"],
        ),
        (
            "opponents-tokens-are-not-copied",
            scenario(2, world(&[]), then(head(1), harvest())),
            vec!["controller.you"],
        ),
        (
            "parallel-lives-doubles-creature-copies-only",
            scenario(
                2,
                world(&[(ParallelLives, 0, Battlefield)]),
                then(cotton(1, 1), harvest()),
            ),
            vec!["replacement.token-doubler", "effect.token-copy"],
        ),
        (
            "anointed-procession-doubles-every-copy",
            scenario(
                2,
                world(&[(AnointedProcession, 0, Battlefield)]),
                then(cotton(1, 1), harvest()),
            ),
            vec!["replacement.token-doubler", "effect.token-copy"],
        ),
        (
            "opponents-doubler-does-not-apply",
            scenario(
                2,
                world(&[(AnointedProcession, 1, Battlefield)]),
                then(cotton(1, 1), harvest()),
            ),
            vec!["replacement.token-doubler", "controller.you"],
        ),
        (
            "uses-the-stack",
            scenario(2, world(&[]), then(head(0), pay(2, 2))),
            vec!["stack"],
        ),
        (
            "needs-two-green",
            scenario(2, world(&[]), then(head(0), pay(1, 3))),
            vec!["cost.mana"],
        ),
        (
            "needs-four-mana",
            scenario(2, world(&[]), then(head(0), pay(2, 1))),
            vec!["cost.mana"],
        ),
    ]
}

/// For the Common Good cases. World 0 is For the Common Good in A's hand, 1 Farmer Cotton in
/// A's hand (cast for X: X Halflings and X Food), 2 Head of the Homestead in A's hand (put onto
/// the battlefield: two Rabbit tokens), then any doublers. Tokens are targeted by creation
/// order among the battlefield tokens.
fn common_good_cases() -> Vec<Case> {
    use EntRole::{AnointedProcession, FarmerCotton, HeadOfTheHomestead, ParallelLives, UnderTest};
    use EntStep::{EndTurn, Observe, ObserveToken, ResolveAll};
    use EntZone::{Battlefield, Hand};
    let world = |extra: &[(EntRole, usize, EntZone)]| {
        let mut world = vec![
            card(UnderTest, 0, Hand),
            card(FarmerCotton, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
        ];
        world.extend(
            extra
                .iter()
                .map(|(role, owner, zone)| card(*role, *owner, *zone)),
        );
        world
    };
    // Pay {X}{X}{G} with `green` green and `colorless` colorless and cast it for X targeting
    // the `token`th token.
    let pay = |green: u8, colorless: u8, x: u8, token: usize| {
        vec![
            EntStep::AddMana {
                color: ColoredMana::Green,
                amount: green,
            },
            EntStep::AddMana {
                color: ColoredMana::Colorless,
                amount: colorless,
            },
            EntStep::CastSpellTargetingToken { index: 0, x, token },
        ]
    };
    let good = |x: u8, token: usize| {
        let mut steps = pay(1, 2 * x, x, token);
        steps.push(ResolveAll);
        steps
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let head = |controller: usize| vec![put(2, controller), ResolveAll];
    let rabbits = |rest: Vec<EntStep>| scenario(2, world(&[]), then(head(0), rest));
    vec![
        (
            "x-two-copies-a-rabbit-twice",
            rabbits(good(2, 0)),
            vec!["effect.token-copy", "quantity.x", "effect.life"],
        ),
        (
            "x-one-copies-once",
            rabbits(good(1, 1)),
            vec!["effect.token-copy", "quantity.x"],
        ),
        (
            "x-zero-copies-nothing",
            rabbits(then(good(0, 0), vec![ObserveToken(0)])),
            vec!["quantity.x", "effect.indestructible", "effect.life"],
        ),
        (
            "copies-a-food",
            scenario(2, world(&[]), then(cotton(1, 1), good(2, 1))),
            vec!["effect.token-copy", "copy.noncreature"],
        ),
        (
            "noncreature-tokens-gain-indestructible",
            scenario(
                2,
                world(&[]),
                then(then(cotton(1, 1), good(0, 0)), vec![ObserveToken(1)]),
            ),
            vec!["effect.indestructible", "filter.token"],
        ),
        (
            "copies-gain-indestructible",
            rabbits(then(good(1, 0), vec![ObserveToken(2)])),
            vec!["effect.indestructible", "order.then"],
        ),
        (
            "indestructible-lasts-through-opponents-turn",
            rabbits(then(good(1, 0), vec![EndTurn, ObserveToken(0)])),
            vec!["duration.until-your-next-turn"],
        ),
        (
            "indestructible-ends-at-your-next-turn",
            rabbits(then(good(1, 0), vec![EndTurn, EndTurn, ObserveToken(0)])),
            vec!["duration.until-your-next-turn"],
        ),
        (
            "nontoken-permanents-not-indestructible",
            rabbits(then(good(1, 0), vec![Observe(2)])),
            vec!["filter.token"],
        ),
        (
            "opponents-token-is-not-a-target",
            scenario(2, world(&[]), then(head(1), good(1, 0))),
            vec!["target.controller-you"],
        ),
        (
            "opponents-tokens-not-counted-or-indestructible",
            scenario(
                2,
                world(&[]),
                then(
                    then(head(1), cotton(1, 1)),
                    then(good(1, 2), vec![ObserveToken(0)]),
                ),
            ),
            vec!["controller.you", "effect.life"],
        ),
        (
            "parallel-lives-doubles-the-batch-once",
            scenario(
                2,
                world(&[(ParallelLives, 0, Battlefield)]),
                then(head(0), good(2, 0)),
            ),
            vec!["replacement.token-doubler", "quantity.x"],
        ),
        (
            "parallel-lives-skips-a-food-copy",
            scenario(
                2,
                world(&[(ParallelLives, 0, Battlefield)]),
                then(cotton(1, 1), good(1, 2)),
            ),
            vec!["replacement.token-doubler", "copy.noncreature"],
        ),
        (
            "anointed-procession-doubles-the-batch-once",
            scenario(
                2,
                world(&[(AnointedProcession, 0, Battlefield)]),
                then(head(0), good(2, 0)),
            ),
            vec!["replacement.token-doubler", "quantity.x"],
        ),
        ("uses-the-stack", rabbits(pay(1, 2, 1, 0)), vec!["stack"]),
        (
            "each-x-is-paid",
            rabbits(pay(1, 3, 2, 0)),
            vec!["cost.mana", "quantity.x"],
        ),
        ("needs-green", rabbits(pay(0, 3, 1, 0)), vec!["cost.mana"]),
        (
            "needs-a-token-to-target",
            scenario(2, world(&[]), good(1, 0)),
            vec!["target.required"],
        ),
    ]
}

/// Springleaf Parade cases. World 0 is Springleaf Parade in A's hand, 1 Head of the Homestead in
/// A's hand (put onto the battlefield: two Rabbit tokens), 2 Valley Questcaller in A's hand, 3
/// Farmer Cotton in A's hand (cast for X: X Halflings and X Food).
fn springleaf_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, HeadOfTheHomestead, UnderTest, ValleyQuestcaller};
    use EntStep::{Exile, Observe, ObserveToken, ResolveAll};
    use EntZone::Hand;
    let world = || {
        vec![
            card(UnderTest, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
            card(ValleyQuestcaller, 0, Hand),
            card(FarmerCotton, 0, Hand),
        ]
    };
    let pay = |green: u8, colorless: u8, x: u8| {
        vec![
            EntStep::AddMana {
                color: ColoredMana::Green,
                amount: green,
            },
            EntStep::AddMana {
                color: ColoredMana::Colorless,
                amount: colorless,
            },
            EntStep::Cast { index: 0, x },
        ]
    };
    let parade = |x: u8| {
        let mut steps = pay(2, x, x);
        steps.push(ResolveAll);
        steps
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let tap = |token: usize, color: ColoredMana| EntStep::TapTokenForMana { token, color };
    let later = |rest: Vec<EntStep>| then(vec![EntStep::NextOwnTurn], rest);
    vec![
        (
            "x-two-creates-two-shapeshifters",
            scenario(2, world(), parade(2)),
            vec!["effect.token", "quantity.x"],
        ),
        (
            "tapped-parade-still-creates",
            scenario(
                2,
                world(),
                then(
                    pay(2, 1, 1),
                    vec![EntStep::Resolve, EntStep::Tap(0), ResolveAll],
                ),
            ),
            vec!["trigger.no-condition"],
        ),
        (
            "x-zero-creates-none",
            scenario(2, world(), parade(0)),
            vec!["quantity.x"],
        ),
        (
            "shapeshifter-is-every-creature-type",
            scenario(2, world(), then(parade(1), vec![ObserveToken(0)])),
            vec!["token.changeling", "copy.characteristics"],
        ),
        (
            "questcaller-boosts-changelings",
            scenario(
                2,
                world(),
                then(vec![put(2, 0)], then(parade(1), vec![ObserveToken(0)])),
            ),
            vec!["token.changeling", "filter.subtype"],
        ),
        (
            "new-tokens-are-summoning-sick",
            scenario(2, world(), then(parade(1), vec![tap(0, ColoredMana::Red)])),
            vec!["cost.tap", "summoning-sickness"],
        ),
        (
            "shapeshifter-taps-for-blue",
            scenario(
                2,
                world(),
                then(parade(1), later(vec![tap(0, ColoredMana::Blue)])),
            ),
            vec!["grant.mana-ability", "mana.any-color"],
        ),
        (
            "rabbit-tokens-tap-for-white",
            scenario(
                2,
                world(),
                then(
                    vec![put(0, 0), put(1, 0), ResolveAll],
                    later(vec![tap(1, ColoredMana::White)]),
                ),
            ),
            vec!["grant.mana-ability", "filter.token"],
        ),
        (
            "nontoken-creature-has-no-mana-ability",
            scenario(
                2,
                world(),
                then(
                    vec![put(0, 0), put(1, 0), ResolveAll],
                    later(vec![EntStep::TapWorldForMana {
                        index: 1,
                        color: ColoredMana::Green,
                    }]),
                ),
            ),
            vec!["filter.token"],
        ),
        (
            "noncreature-token-has-no-mana-ability",
            scenario(
                2,
                world(),
                then(
                    then(vec![put(0, 0)], cotton(3, 1)),
                    later(vec![tap(1, ColoredMana::Green)]),
                ),
            ),
            vec!["filter.creature"],
        ),
        (
            "creature-token-of-cotton-taps",
            scenario(
                2,
                world(),
                then(
                    then(vec![put(0, 0)], cotton(3, 1)),
                    later(vec![tap(0, ColoredMana::Black)]),
                ),
            ),
            vec!["grant.mana-ability"],
        ),
        (
            "opponents-parade-grants-nothing",
            scenario(
                2,
                world(),
                then(
                    vec![put(0, 1), put(1, 0), ResolveAll],
                    later(vec![tap(0, ColoredMana::White)]),
                ),
            ),
            vec!["controller.you"],
        ),
        (
            "grant-ends-when-parade-leaves",
            scenario(
                2,
                world(),
                then(parade(1), later(vec![Exile(0), tap(0, ColoredMana::Blue)])),
            ),
            vec!["duration.while-on-battlefield"],
        ),
        (
            "parade-itself-is-not-a-creature",
            scenario(2, world(), then(parade(1), vec![Observe(0)])),
            vec!["definition"],
        ),
        (
            "uses-the-stack",
            scenario(2, world(), pay(2, 1, 1)),
            vec!["stack"],
        ),
        (
            "needs-two-green",
            scenario(2, world(), pay(1, 2, 1)),
            vec!["cost.mana"],
        ),
        (
            "each-x-is-paid",
            scenario(2, world(), pay(2, 1, 2)),
            vec!["cost.mana", "quantity.x"],
        ),
    ]
}

/// Warren Warleader: "Offspring {2}. Whenever you attack, choose one -- Create a 1/1 white
/// Rabbit creature token that's tapped and attacking; or Attacking creatures you control get
/// +1/+1 until end of turn." World: 0 Warren Warleader (A's hand), 1 and 3 Green Bears (A's
/// hand), 2 Parallel Lives (A's hand), 4 Green Bear owned by B (B's hand).
fn warren_cases() -> Vec<Case> {
    use EntRole::{GreenBear, ParallelLives, UnderTest};
    use EntStep::{
        Attack, CastOffspring, CastPermanent, ChooseMode, EndTurn, NextOwnTurn, Observe,
        ObserveToken, ObserveTokenCopy, Resolve, ResolveAll, TokenUnblockedDamage,
    };
    use EntZone::Hand;
    let world = || {
        vec![
            card(UnderTest, 0, Hand),
            card(GreenBear, 0, Hand),
            card(ParallelLives, 0, Hand),
            card(GreenBear, 0, Hand),
            card(GreenBear, 1, Hand),
        ]
    };
    let white = |amount: u8| EntStep::AddMana {
        color: ColoredMana::White,
        amount,
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    // Warleader and both of A's Bears on the battlefield, no longer summoning sick.
    let ready = || vec![put(0, 0), put(1, 0), put(3, 0), NextOwnTurn];
    vec![
        (
            "cast-without-offspring-makes-no-copy",
            scenario(
                2,
                world(),
                vec![white(4), CastPermanent(0), ResolveAll, Observe(0)],
            ),
            vec![
                "cost.optional-additional",
                "condition.offspring-paid",
                "definition",
            ],
        ),
        (
            "cast-with-offspring-makes-a-one-one-copy",
            scenario(
                2,
                world(),
                vec![white(6), CastOffspring(0), ResolveAll, ObserveTokenCopy(0)],
            ),
            vec!["cost.optional-additional", "effect.token-copy", "layer.7b"],
        ),
        (
            "offspring-adds-two-to-the-cost",
            scenario(2, world(), vec![white(5), CastOffspring(0)]),
            vec!["cost.optional-additional"],
        ),
        (
            "offspring-trigger-uses-the-stack",
            scenario(2, world(), vec![white(6), CastOffspring(0), Resolve]),
            vec!["trigger.enters", "stack"],
        ),
        (
            "put-onto-battlefield-makes-no-copy",
            scenario(2, world(), vec![put(0, 0), ResolveAll, Observe(0)]),
            vec!["condition.offspring-paid"],
        ),
        (
            "offspring-copy-under-a-doubler-fails-closed",
            scenario(
                2,
                world(),
                vec![put(2, 0), white(6), CastOffspring(0), ResolveAll],
            ),
            vec!["fail-closed"],
        ),
        (
            "rabbit-mode-creates-a-tapped-attacking-rabbit",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![
                        ChooseMode(0),
                        Attack(vec![1]),
                        ResolveAll,
                        TokenUnblockedDamage(0),
                        ObserveToken(0),
                    ],
                ),
            ),
            vec![
                "mode.choice",
                "effect.token-tapped-attacking",
                "combat.damage",
            ],
        ),
        (
            "boost-mode-boosts-attacking-creatures",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![ChooseMode(1), Attack(vec![0, 1]), ResolveAll, Observe(1)],
                ),
            ),
            vec!["mode.choice", "filter.attacking", "duration.end-of-turn"],
        ),
        (
            "boost-mode-skips-nonattacking-creatures",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![ChooseMode(1), Attack(vec![1]), ResolveAll, Observe(3)],
                ),
            ),
            vec!["filter.attacking"],
        ),
        (
            "boost-mode-boosts-the-warleader-when-it-attacks",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![ChooseMode(1), Attack(vec![0]), ResolveAll, Observe(0)],
                ),
            ),
            vec!["filter.attacking", "filter.self-included"],
        ),
        (
            "boost-ends-at-end-of-turn",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![
                        ChooseMode(1),
                        Attack(vec![1]),
                        ResolveAll,
                        EndTurn,
                        Observe(1),
                    ],
                ),
            ),
            vec!["duration.end-of-turn"],
        ),
        (
            "triggers-once-per-combat",
            scenario(
                2,
                world(),
                then(
                    ready(),
                    vec![ChooseMode(0), Attack(vec![0, 1, 3]), ResolveAll],
                ),
            ),
            vec!["trigger.you-attack"],
        ),
        (
            "no-attackers-no-trigger",
            scenario(2, world(), then(ready(), vec![Attack(vec![])])),
            vec!["trigger.you-attack"],
        ),
        (
            "missing-mode-choice-fails-closed",
            scenario(2, world(), then(ready(), vec![Attack(vec![1])])),
            vec!["fail-closed"],
        ),
        (
            "opponents-attack-does-not-trigger",
            scenario(
                2,
                world(),
                vec![put(0, 0), put(4, 1), NextOwnTurn, EndTurn, Attack(vec![4])],
            ),
            vec!["trigger.controller"],
        ),
        (
            "parallel-lives-doubles-the-attacking-rabbit",
            scenario(
                2,
                world(),
                then(
                    vec![put(2, 0)],
                    then(ready(), vec![ChooseMode(0), Attack(vec![1]), ResolveAll]),
                ),
            ),
            vec![
                "replacement.token-doubling",
                "effect.token-tapped-attacking",
            ],
        ),
        (
            "offspring-copy-has-the-attack-trigger",
            scenario(
                2,
                world(),
                vec![
                    white(6),
                    CastOffspring(0),
                    ResolveAll,
                    put(1, 0),
                    NextOwnTurn,
                    ChooseMode(0),
                    ChooseMode(0),
                    Attack(vec![1]),
                    ResolveAll,
                ],
            ),
            vec!["effect.token-copy", "trigger.you-attack"],
        ),
    ]
}

/// Clever Concealment cases. World (all in hand, put onto the battlefield as needed): 0 and 1
/// Clever Concealment (A), 2 Green Bear (A), 3 Glyph (A), 4 Field (A), 5 Green Bear (B), 6
/// Valley Questcaller (A), 7 Rabbit Scout (A), 8 Head of the Homestead (A; its enters trigger
/// creates two 1/1 Rabbit tokens), 9 Big Wurm (A).
fn concealment_cases() -> Vec<Case> {
    use EntRole::{
        BigWurm, Field, Glyph, GreenBear, HeadOfTheHomestead, RabbitScout, UnderTest,
        ValleyQuestcaller,
    };
    use EntStep::{EndTurn, Exile, Observe, Resolve, ResolveAll, Tap, UntapStep};
    use EntZone::Hand;
    let world = || {
        vec![
            card(UnderTest, 0, Hand),
            card(UnderTest, 0, Hand),
            card(GreenBear, 0, Hand),
            card(Glyph, 0, Hand),
            card(Field, 0, Hand),
            card(GreenBear, 1, Hand),
            card(ValleyQuestcaller, 0, Hand),
            card(RabbitScout, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
            card(BigWurm, 0, Hand),
        ]
    };
    let mana = |color: ColoredMana, amount: u8| EntStep::AddMana { color, amount };
    let steps = |parts: Vec<Vec<EntStep>>| parts.into_iter().flatten().collect::<Vec<_>>();
    let pay = || vec![mana(ColoredMana::White, 2), mana(ColoredMana::Colorless, 2)];
    let cast = |index: usize, targets: Vec<usize>, tokens: Vec<usize>| EntStep::CastTargeting {
        index,
        targets,
        tokens,
        convoke: vec![],
    };
    // Cast the first copy targeting `targets` and resolve it.
    let conceal =
        |targets: Vec<usize>| steps(vec![pay(), vec![cast(0, targets, vec![]), ResolveAll]]);
    // Opponent's turn, then A's next turn, each with its untap step.
    let round = || vec![EndTurn, UntapStep, EndTurn, UntapStep];
    let puts = |indexes: &[usize]| {
        indexes
            .iter()
            .map(|index| put(*index, 0))
            .collect::<Vec<_>>()
    };
    vec![
        (
            "cast-for-two-and-two-white",
            scenario(
                2,
                world(),
                steps(vec![pay(), vec![cast(0, vec![], vec![]), ResolveAll]]),
            ),
            vec!["cost.mana"],
        ),
        (
            "needs-two-white",
            scenario(
                2,
                world(),
                vec![
                    mana(ColoredMana::White, 1),
                    mana(ColoredMana::Colorless, 3),
                    cast(0, vec![], vec![]),
                ],
            ),
            vec!["cost.mana"],
        ),
        (
            "convoke-pays-generic",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[2, 9]),
                    vec![
                        mana(ColoredMana::White, 2),
                        EntStep::CastTargeting {
                            index: 0,
                            targets: vec![2],
                            tokens: vec![],
                            convoke: vec![2, 9],
                        },
                        ResolveAll,
                    ],
                ]),
            ),
            vec!["cost.convoke"],
        ),
        (
            "phases-out-target-creature",
            scenario(2, world(), steps(vec![puts(&[2]), conceal(vec![2])])),
            vec!["effect.phase-out", "target.permanent"],
        ),
        (
            "any-number-of-targets",
            scenario(
                2,
                world(),
                steps(vec![puts(&[2, 3, 9]), conceal(vec![2, 3, 9])]),
            ),
            vec!["target.any-number"],
        ),
        (
            "untargeted-permanents-stay",
            scenario(2, world(), steps(vec![puts(&[2, 3, 9]), conceal(vec![3])])),
            vec!["target.any-number"],
        ),
        (
            "no-targets-does-nothing",
            scenario(2, world(), steps(vec![puts(&[2]), conceal(vec![])])),
            vec!["target.any-number"],
        ),
        (
            "uses-the-stack",
            scenario(
                2,
                world(),
                steps(vec![puts(&[2]), pay(), vec![cast(0, vec![2], vec![])]]),
            ),
            vec!["stack"],
        ),
        (
            "land-is-not-a-legal-target",
            scenario(
                2,
                world(),
                steps(vec![puts(&[4]), pay(), vec![cast(0, vec![4], vec![])]]),
            ),
            vec!["filter.nonland"],
        ),
        (
            "opponents-permanent-is-not-a-legal-target",
            scenario(
                2,
                world(),
                steps(vec![vec![put(5, 1)], pay(), vec![cast(0, vec![5], vec![])]]),
            ),
            vec!["controller.you"],
        ),
        (
            "fizzles-without-legal-targets",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[2, 9]),
                    pay(),
                    vec![cast(0, vec![2], vec![]), Exile(2), ResolveAll],
                ]),
            ),
            vec!["target.legality-on-resolution"],
        ),
        (
            "phased-out-is-not-a-legal-target",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[2]),
                    conceal(vec![2]),
                    pay(),
                    vec![cast(1, vec![2], vec![])],
                ]),
            ),
            vec!["phasing.treated-as-nonexistent"],
        ),
        (
            "phased-out-static-stops-applying",
            scenario(
                2,
                world(),
                steps(vec![puts(&[6, 7]), conceal(vec![6]), vec![Observe(7)]]),
            ),
            vec!["phasing.treated-as-nonexistent"],
        ),
        (
            "static-applies-while-phased-in",
            scenario(2, world(), steps(vec![puts(&[6, 7]), vec![Observe(7)]])),
            vec!["phasing.treated-as-nonexistent"],
        ),
        (
            "stays-out-during-opponents-untap",
            scenario(
                2,
                world(),
                steps(vec![puts(&[2]), conceal(vec![2]), vec![EndTurn, UntapStep]]),
            ),
            vec!["phasing.phase-in"],
        ),
        (
            "phases-in-on-controllers-untap",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[2]),
                    vec![Tap(2)],
                    conceal(vec![2]),
                    round(),
                    vec![Observe(2)],
                ]),
            ),
            vec!["phasing.phase-in", "untap"],
        ),
        (
            "static-applies-again-after-phase-in",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[6, 7]),
                    conceal(vec![6]),
                    round(),
                    vec![Observe(7)],
                ]),
            ),
            vec!["phasing.phase-in"],
        ),
        (
            "phase-in-does-not-trigger-enters",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[8]),
                    vec![ResolveAll],
                    conceal(vec![8]),
                    round(),
                    vec![ResolveAll],
                ]),
            ),
            vec!["phasing.not-entering"],
        ),
        (
            "token-phases-out-and-back",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[8]),
                    vec![ResolveAll],
                    pay(),
                    vec![cast(0, vec![], vec![0]), ResolveAll],
                    round(),
                ]),
            ),
            vec!["phasing.token"],
        ),
        (
            "token-stays-phased-out-until-untap",
            scenario(
                2,
                world(),
                steps(vec![
                    puts(&[8]),
                    vec![ResolveAll],
                    pay(),
                    vec![cast(0, vec![], vec![0]), Resolve],
                ]),
            ),
            vec!["phasing.token"],
        ),
    ]
}

/// Caretaker's Talent cases. World: 0 Caretaker's Talent (A's hand), 1 and 2 Head of the
/// Homestead (A's hand; put onto the battlefield, its enters trigger creates two 1/1 Rabbit
/// tokens), 3 Green Bear (A's hand), 4 Head of the Homestead (B's hand), 5 Parallel Lives (A's
/// hand), then five Fields in A's library to draw. Tokens are targeted by creation order.
fn caretaker_cases() -> Vec<Case> {
    use EntRole::{Field, GreenBear, HeadOfTheHomestead, ParallelLives, UnderTest};
    use EntStep::{
        ActivateOwn, CastPermanent, Exile, NextOwnTurn, Observe, ObserveToken, Resolve, ResolveAll,
        TriggerTargetTokens,
    };
    use EntZone::{Hand, Library};
    let world = || {
        let mut world = vec![
            card(UnderTest, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
            card(HeadOfTheHomestead, 0, Hand),
            card(GreenBear, 0, Hand),
            card(HeadOfTheHomestead, 1, Hand),
            card(ParallelLives, 0, Hand),
        ];
        world.extend((0..5).map(|_| card(Field, 0, Library)));
        world
    };
    let mana = |color: ColoredMana, amount: u8| EntStep::AddMana { color, amount };
    let white = |amount: u8| mana(ColoredMana::White, amount);
    let colorless = |amount: u8| mana(ColoredMana::Colorless, amount);
    let steps = |parts: Vec<Vec<EntStep>>| parts.into_iter().flatten().collect::<Vec<_>>();
    // Caretaker's Talent on A's battlefield, then a Head of the Homestead's two Rabbits.
    let talent = || vec![put(0, 0)];
    let rabbits = |index: usize, controller: usize| vec![put(index, controller), ResolveAll];
    let level_two = |token: usize| {
        vec![
            white(1),
            TriggerTargetTokens(vec![token]),
            ActivateOwn {
                index: 0,
                ability: 1,
            },
            ResolveAll,
        ]
    };
    let level_two_untargeted = || {
        vec![
            white(1),
            TriggerTargetTokens(vec![]),
            ActivateOwn {
                index: 0,
                ability: 1,
            },
            ResolveAll,
        ]
    };
    let level_three = || {
        vec![
            white(1),
            colorless(3),
            ActivateOwn {
                index: 0,
                ability: 3,
            },
            ResolveAll,
        ]
    };
    vec![
        (
            "cast-for-two-and-white",
            scenario(
                2,
                world(),
                vec![
                    white(1),
                    colorless(2),
                    CastPermanent(0),
                    ResolveAll,
                    Observe(0),
                ],
            ),
            vec!["cost.mana"],
        ),
        (
            "cast-needs-white",
            scenario(2, world(), vec![colorless(3), CastPermanent(0)]),
            vec!["cost.mana"],
        ),
        (
            "token-entry-draws-a-card",
            scenario(2, world(), steps(vec![talent(), rabbits(1, 0)])),
            vec!["trigger.one-or-more-tokens-enter", "effect.draw"],
        ),
        (
            "draw-uses-the-stack",
            scenario(2, world(), steps(vec![talent(), vec![put(1, 0), Resolve]])),
            vec!["trigger.one-or-more-tokens-enter", "stack"],
        ),
        (
            "only-once-each-turn",
            scenario(
                2,
                world(),
                steps(vec![talent(), rabbits(1, 0), rabbits(2, 0)]),
            ),
            vec!["trigger.limit-once-each-turn"],
        ),
        (
            "again-next-turn",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    vec![NextOwnTurn],
                    rabbits(2, 0),
                ]),
            ),
            vec!["trigger.limit-once-each-turn"],
        ),
        (
            "nontoken-creature-does-not-draw",
            scenario(2, world(), steps(vec![talent(), rabbits(3, 0)])),
            vec!["filter.token"],
        ),
        (
            "opponents-tokens-do-not-draw",
            scenario(2, world(), steps(vec![talent(), rabbits(4, 1)])),
            vec!["controller.you"],
        ),
        (
            "level-two-copies-target-token",
            scenario(
                2,
                world(),
                steps(vec![talent(), rabbits(1, 0), level_two(0)]),
            ),
            vec![
                "class.level",
                "trigger.becomes-class-level",
                "effect.token-copy",
            ],
        ),
        (
            "level-two-copy-draws-next-turn",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    vec![NextOwnTurn],
                    level_two(0),
                ]),
            ),
            vec!["effect.token-copy", "trigger.limit-once-each-turn"],
        ),
        (
            "level-up-uses-the-stack",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    vec![
                        white(1),
                        TriggerTargetTokens(vec![0]),
                        ActivateOwn {
                            index: 0,
                            ability: 1,
                        },
                    ],
                ]),
            ),
            vec!["class.level", "stack"],
        ),
        (
            "level-two-needs-white",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    vec![
                        colorless(1),
                        ActivateOwn {
                            index: 0,
                            ability: 1,
                        },
                    ],
                ]),
            ),
            vec!["cost.mana"],
        ),
        (
            "level-two-is-sorcery-speed",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    vec![
                        put(1, 0),
                        white(1),
                        ActivateOwn {
                            index: 0,
                            ability: 1,
                        },
                    ],
                ]),
            ),
            vec!["timing.sorcery"],
        ),
        (
            "level-two-only-once",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    level_two(0),
                    vec![
                        white(1),
                        ActivateOwn {
                            index: 0,
                            ability: 1,
                        },
                    ],
                ]),
            ),
            vec!["class.level"],
        ),
        (
            "level-three-needs-level-two",
            scenario(
                2,
                world(),
                steps(vec![talent(), rabbits(1, 0), level_three()]),
            ),
            vec!["class.level"],
        ),
        (
            "level-two-does-not-boost",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    level_two(0),
                    vec![ObserveToken(0)],
                ]),
            ),
            vec!["class.level", "effect.boost-tokens"],
        ),
        (
            "level-three-boosts-creature-tokens",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    level_two(0),
                    level_three(),
                    vec![ObserveToken(2)],
                ]),
            ),
            vec!["class.level", "effect.boost-tokens"],
        ),
        (
            "level-three-needs-three-and-white",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    level_two(0),
                    vec![
                        white(1),
                        colorless(2),
                        ActivateOwn {
                            index: 0,
                            ability: 3,
                        },
                    ],
                ]),
            ),
            vec!["cost.mana"],
        ),
        (
            "level-three-skips-nontoken-creatures",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    vec![put(3, 0)],
                    rabbits(1, 0),
                    level_two(0),
                    level_three(),
                    vec![Observe(3)],
                ]),
            ),
            vec!["filter.token"],
        ),
        (
            "level-three-skips-opponents-tokens",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    rabbits(4, 1),
                    level_two(0),
                    level_three(),
                    vec![ObserveToken(2)],
                ]),
            ),
            vec!["controller.you"],
        ),
        (
            "parallel-lives-doubles-the-copy",
            scenario(
                2,
                world(),
                steps(vec![vec![put(5, 0)], talent(), rabbits(1, 0), level_two(0)]),
            ),
            vec!["replacement.token-doubler", "effect.token-copy"],
        ),
        (
            "level-two-without-a-token",
            scenario(2, world(), steps(vec![talent(), level_two_untargeted()])),
            vec!["trigger.becomes-class-level", "target.token-you-control"],
        ),
        (
            "opponents-token-is-not-a-legal-target",
            scenario(
                2,
                world(),
                steps(vec![talent(), rabbits(4, 1), level_two(0)]),
            ),
            vec!["target.token-you-control"],
        ),
        (
            "level-resets-when-it-leaves",
            scenario(
                2,
                world(),
                steps(vec![
                    talent(),
                    rabbits(1, 0),
                    level_two(0),
                    vec![Exile(0), put(0, 0)],
                    level_three(),
                ]),
            ),
            vec!["class.level"],
        ),
    ]
}

/// Jetmir, Nexus of Revels: "Creatures you control get +1/+0 and have vigilance as long as you
/// control three or more creatures. Creatures you control also get +1/+0 and have trample as
/// long as you control six or more creatures. Creatures you control also get +1/+0 and have
/// double strike as long as you control nine or more creatures." World: 0 Jetmir (A's hand),
/// 1-8 Green Bears (A's hand), 9-13 Green Bears owned by B (B's hand), 14 Farmer Cotton (A's
/// hand), 15 Stone (A's hand).
fn jetmir_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, Stone, UnderTest};
    use EntStep::{Exile, Observe, ObserveToken, ResolveAll, UnblockedDamage};
    use EntZone::Hand;
    let world = || {
        let mut world = vec![card(UnderTest, 0, Hand)];
        world.extend((0..8).map(|_| card(GreenBear, 0, Hand)));
        world.extend((0..5).map(|_| card(GreenBear, 1, Hand)));
        world.push(card(FarmerCotton, 0, Hand));
        world.push(card(Stone, 0, Hand));
        world
    };
    // Jetmir and the first `bears` of A's Bears on the battlefield under A's control.
    let mine = |bears: usize| {
        let mut steps = vec![put(0, 0)];
        steps.extend((1..=bears).map(|index| put(index, 0)));
        steps
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let step = |first_strike: bool| EntStep::UnblockedDamageStep {
        index: 1,
        first_strike,
    };
    vec![
        (
            "two-creatures-no-bonus",
            scenario(2, world(), then(mine(1), vec![Observe(1)])),
            vec!["condition.creature-count", "definition"],
        ),
        (
            "jetmir-alone-is-five-four",
            scenario(2, world(), then(mine(1), vec![Observe(0)])),
            vec!["definition"],
        ),
        (
            "three-creatures-plus-one-and-vigilance",
            scenario(2, world(), then(mine(2), vec![Observe(1)])),
            vec!["condition.creature-count", "layer.7c", "layer.6"],
        ),
        (
            "jetmir-boosts-itself",
            scenario(2, world(), then(mine(2), vec![Observe(0)])),
            vec!["filter.self-included"],
        ),
        (
            "five-creatures-still-level-one",
            scenario(2, world(), then(mine(4), vec![Observe(1)])),
            vec!["condition.creature-count"],
        ),
        (
            "six-creatures-plus-two-and-trample",
            scenario(2, world(), then(mine(5), vec![Observe(1)])),
            vec!["condition.creature-count", "keyword.trample"],
        ),
        (
            "eight-creatures-still-level-two",
            scenario(2, world(), then(mine(7), vec![Observe(1)])),
            vec!["condition.creature-count"],
        ),
        (
            "nine-creatures-plus-three-and-double-strike",
            scenario(2, world(), then(mine(8), vec![Observe(1)])),
            vec!["condition.creature-count", "keyword.double-strike"],
        ),
        (
            "opponents-creatures-do-not-count",
            scenario(
                2,
                world(),
                then(mine(1), vec![put(9, 1), put(10, 1), put(11, 1), Observe(1)]),
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-creatures-are-not-boosted",
            scenario(2, world(), then(mine(2), vec![put(9, 1), Observe(9)])),
            vec!["filter.controller"],
        ),
        (
            "creature-tokens-count-and-are-boosted",
            scenario(
                2,
                world(),
                then(vec![put(0, 0)], then(cotton(14, 2), vec![ObserveToken(0)])),
            ),
            vec!["filter.token", "condition.creature-count"],
        ),
        (
            "noncreatures-do-not-count",
            scenario(2, world(), then(mine(1), vec![put(15, 0), Observe(1)])),
            vec!["filter.creature"],
        ),
        (
            "bonus-ends-when-a-creature-leaves",
            scenario(2, world(), then(mine(2), vec![Exile(2), Observe(1)])),
            vec!["condition.creature-count", "duration.while-condition"],
        ),
        (
            "bonus-ends-when-jetmir-leaves",
            scenario(2, world(), then(mine(3), vec![Exile(0), Observe(1)])),
            vec!["duration.while-on-battlefield"],
        ),
        (
            "double-strike-deals-damage-in-both-steps",
            scenario(
                2,
                world(),
                then(mine(8), vec![step(true), ResolveAll, step(false)]),
            ),
            vec!["keyword.double-strike", "combat.damage"],
        ),
        (
            "double-striker-first-strike-step-only",
            scenario(2, world(), then(mine(8), vec![step(true)])),
            vec!["keyword.double-strike", "combat.first-strike-step"],
        ),
        (
            "regular-creature-skips-first-strike-step",
            scenario(
                2,
                world(),
                then(mine(2), vec![step(true), ResolveAll, step(false)]),
            ),
            vec!["combat.damage"],
        ),
        (
            "double-striker-single-step-fails-closed",
            scenario(2, world(), then(mine(8), vec![UnblockedDamage(1)])),
            vec!["fail-closed"],
        ),
    ]
}

/// The Great Henge: "This spell costs {X} less to cast, where X is the greatest power among
/// creatures you control. {T}: Add {G}{G}. You gain 2 life. Whenever a nontoken creature you
/// control enters, put a +1/+1 counter on it and draw a card." World: 0 The Great Henge (A's
/// hand), 1 Green Bear (A's hand), 2 Big Wurm (`wurm`: A's or B's battlefield, or A's hand), 3
/// Green Bear owned by B (B's hand), 4 Farmer Cotton (A's hand), 5-7 Fields (A's library).
fn henge_cases() -> Vec<Case> {
    use EntRole::{BigWurm, FarmerCotton, Field, GreenBear, UnderTest};
    use EntStep::{CastPermanent, Exile, NextOwnTurn, Observe, Resolve, ResolveAll};
    use EntZone::{Battlefield, Hand, Library};
    let world = |wurm_owner: usize, wurm_zone: EntZone| {
        vec![
            card(UnderTest, 0, Hand),
            card(GreenBear, 0, Hand),
            card(BigWurm, wurm_owner, wurm_zone),
            card(GreenBear, 1, Hand),
            card(FarmerCotton, 0, Hand),
            card(Field, 0, Library),
            card(Field, 0, Library),
            card(Field, 0, Library),
        ]
    };
    let mine = || world(0, Hand);
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let mana = |green: u8, colorless: u8| {
        let mut steps = vec![EntStep::AddMana {
            color: ColoredMana::Green,
            amount: green,
        }];
        if colorless > 0 {
            steps.push(EntStep::AddMana {
                color: ColoredMana::Colorless,
                amount: colorless,
            });
        }
        steps
    };
    let cast_henge =
        |green: u8, colorless: u8| then(mana(green, colorless), vec![CastPermanent(0)]);
    let tap_henge = EntStep::ActivateOwn {
        index: 0,
        ability: 1,
    };
    vec![
        (
            "full-cost-without-creatures",
            scenario(
                2,
                mine(),
                then(cast_henge(2, 7), vec![ResolveAll, Observe(0)]),
            ),
            vec!["cost.mana", "cost.reduction", "definition"],
        ),
        (
            "full-cost-needs-nine",
            scenario(2, mine(), cast_henge(2, 6)),
            vec!["cost.mana", "cost.reduction"],
        ),
        (
            "wurm-reduces-by-six",
            scenario(
                2,
                world(0, Battlefield),
                then(cast_henge(2, 1), vec![ResolveAll, Observe(0)]),
            ),
            vec!["cost.reduction", "value.greatest-power"],
        ),
        (
            "greatest-power-not-total",
            scenario(
                2,
                world(0, Battlefield),
                vec![
                    put(1, 0),
                    EntStep::AddMana {
                        color: ColoredMana::Green,
                        amount: 2,
                    },
                    CastPermanent(0),
                ],
            ),
            vec!["value.greatest-power"],
        ),
        (
            "reduction-never-reduces-green",
            scenario(2, world(0, Battlefield), cast_henge(1, 2)),
            vec!["cost.reduction", "cost.generic-only"],
        ),
        (
            "opponents-creature-does-not-reduce",
            scenario(2, world(1, Battlefield), cast_henge(2, 1)),
            vec!["filter.controller", "value.greatest-power"],
        ),
        (
            "taps-for-two-green-and-gains-two",
            scenario(2, mine(), vec![put(0, 0), tap_henge.clone()]),
            vec!["mana.ability", "effect.gain-life"],
        ),
        (
            "henge-mana-casts-bear-which-triggers",
            scenario(
                2,
                mine(),
                vec![
                    put(0, 0),
                    tap_henge,
                    CastPermanent(1),
                    ResolveAll,
                    Observe(1),
                ],
            ),
            vec!["mana.ability", "trigger.creature-enters", "effect.counter"],
        ),
        (
            "nontoken-creature-gets-counter-and-draws",
            scenario(
                2,
                mine(),
                vec![put(0, 0), put(1, 0), ResolveAll, Observe(1)],
            ),
            vec!["trigger.creature-enters", "effect.counter", "effect.draw"],
        ),
        (
            "trigger-uses-the-stack",
            scenario(2, mine(), vec![put(0, 0), put(1, 0)]),
            vec!["trigger.creature-enters", "stack"],
        ),
        (
            "each-creature-triggers-separately",
            scenario(
                2,
                mine(),
                vec![put(0, 0), put(1, 0), put(2, 0), ResolveAll, Observe(2)],
            ),
            vec!["trigger.creature-enters", "effect.counter", "effect.draw"],
        ),
        (
            "creature-tokens-do-not-trigger",
            scenario(2, mine(), then(vec![put(0, 0)], cotton(4, 2))),
            vec!["filter.nontoken"],
        ),
        (
            "opponents-creature-does-not-trigger",
            scenario(2, mine(), vec![put(0, 0), put(3, 1)]),
            vec!["filter.controller"],
        ),
        (
            "henge-itself-entering-does-not-trigger",
            scenario(2, mine(), vec![put(0, 0)]),
            vec!["filter.creature"],
        ),
        (
            "creature-gone-before-resolution-still-draws",
            scenario(2, mine(), vec![put(0, 0), put(1, 0), Exile(1), Resolve]),
            vec!["effect.counter", "zone.same-object", "effect.draw"],
        ),
        (
            "henge-gone-trigger-still-resolves",
            scenario(
                2,
                mine(),
                vec![put(0, 0), put(1, 0), Exile(0), Resolve, Observe(1)],
            ),
            vec!["trigger.independent-of-source"],
        ),
        (
            "henge-mana-on-a-later-turn",
            scenario(
                2,
                mine(),
                vec![
                    put(0, 0),
                    NextOwnTurn,
                    EntStep::ActivateOwn {
                        index: 0,
                        ability: 1,
                    },
                ],
            ),
            vec!["mana.ability"],
        ),
    ]
}

/// Enduring Vitality: vigilance; "Creatures you control have '{T}: Add one mana of any
/// color.'"; "When Enduring Vitality dies, if it was a creature, return it to the battlefield
/// under its owner's control. It's an enchantment." World: 0 Enduring Vitality (A's hand), 1
/// Green Bear (A's hand), 2 Farmer Cotton (A's hand), 3 Impact Tremors (A's hand), 4 a second
/// Enduring Vitality owned by B (B's hand).
fn vitality_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, ImpactTremors, UnderTest};
    use EntStep::{Destroy, Exile, NextOwnTurn, Observe, ResolveAll};
    use EntZone::Hand;
    let world = || {
        vec![
            card(UnderTest, 0, Hand),
            card(GreenBear, 0, Hand),
            card(FarmerCotton, 0, Hand),
            card(ImpactTremors, 0, Hand),
            card(UnderTest, 1, Hand),
        ]
    };
    let then = |mut first: Vec<EntStep>, rest: Vec<EntStep>| {
        first.extend(rest);
        first
    };
    let tap = |index: usize, color: ColoredMana| EntStep::TapWorldForMana { index, color };
    let tap_token = |token: usize, color: ColoredMana| EntStep::TapTokenForMana { token, color };
    let returned = || vec![put(0, 0), Destroy(0), ResolveAll];
    let pay = |green: u8, colorless: u8| {
        vec![
            EntStep::AddMana {
                color: ColoredMana::Green,
                amount: green,
            },
            EntStep::AddMana {
                color: ColoredMana::Colorless,
                amount: colorless,
            },
            EntStep::CastPermanent(0),
        ]
    };
    vec![
        (
            "dies-returns-as-an-enchantment",
            scenario(2, world(), then(returned(), vec![Observe(0)])),
            vec!["trigger.dies", "effect.return", "layer.type-change"],
        ),
        (
            "dies-trigger-uses-the-stack",
            scenario(2, world(), vec![put(0, 0), Destroy(0)]),
            vec!["trigger.dies", "stack"],
        ),
        (
            "returned-enchantment-dies-for-good",
            scenario(2, world(), then(returned(), vec![Destroy(0), ResolveAll])),
            vec!["condition.was-creature"],
        ),
        (
            "exiled-from-graveyard-in-response-stays-exiled",
            scenario(
                2,
                world(),
                vec![put(0, 0), Destroy(0), Exile(0), ResolveAll],
            ),
            vec!["effect.return", "zone.same-object"],
        ),
        (
            "exiled-from-battlefield-does-not-trigger",
            scenario(2, world(), vec![put(0, 0), Exile(0)]),
            vec!["trigger.dies", "zone.graveyard"],
        ),
        (
            "returns-under-its-owners-control",
            scenario(
                2,
                world(),
                vec![put(4, 0), Destroy(4), ResolveAll, Observe(4)],
            ),
            vec!["effect.return", "controller.owner"],
        ),
        (
            "returned-is-not-a-creature-entering",
            scenario(
                2,
                world(),
                then(vec![put(3, 0)], then(returned(), vec![Observe(0)])),
            ),
            vec!["layer.type-change", "trigger.creature-enters"],
        ),
        (
            "has-vigilance",
            scenario(2, world(), vec![put(0, 0), Observe(0)]),
            vec!["keyword.vigilance"],
        ),
        (
            "taps-itself-for-blue",
            scenario(
                2,
                world(),
                vec![put(0, 0), NextOwnTurn, tap(0, ColoredMana::Blue)],
            ),
            vec!["grant.mana-ability", "grant.self"],
        ),
        (
            "nontoken-creature-taps-for-red",
            scenario(
                2,
                world(),
                vec![put(0, 0), put(1, 0), NextOwnTurn, tap(1, ColoredMana::Red)],
            ),
            vec!["grant.mana-ability", "filter.creature"],
        ),
        (
            "creature-token-taps-for-white",
            scenario(
                2,
                world(),
                then(
                    then(vec![put(0, 0)], cotton(2, 1)),
                    vec![NextOwnTurn, tap_token(0, ColoredMana::White)],
                ),
            ),
            vec!["grant.mana-ability", "filter.token"],
        ),
        (
            "noncreature-token-has-no-mana-ability",
            scenario(
                2,
                world(),
                then(
                    then(vec![put(0, 0)], cotton(2, 1)),
                    vec![NextOwnTurn, tap_token(1, ColoredMana::Green)],
                ),
            ),
            vec!["filter.creature"],
        ),
        (
            "returned-enchantment-still-grants-mana",
            scenario(
                2,
                world(),
                then(
                    vec![put(1, 0)],
                    then(returned(), vec![NextOwnTurn, tap(1, ColoredMana::Black)]),
                ),
            ),
            vec!["grant.mana-ability", "duration.while-on-battlefield"],
        ),
        (
            "returned-enchantment-has-no-mana-ability",
            scenario(
                2,
                world(),
                then(returned(), vec![NextOwnTurn, tap(0, ColoredMana::Green)]),
            ),
            vec!["filter.creature", "layer.type-change"],
        ),
        (
            "summoning-sick-creature-cannot-tap",
            scenario(
                2,
                world(),
                vec![
                    put(0, 0),
                    NextOwnTurn,
                    put(1, 0),
                    tap(1, ColoredMana::Green),
                ],
            ),
            vec!["cost.tap", "summoning-sickness"],
        ),
        (
            "opponents-vitality-grants-nothing",
            scenario(
                2,
                world(),
                vec![
                    put(0, 1),
                    put(1, 0),
                    NextOwnTurn,
                    tap(1, ColoredMana::Green),
                ],
            ),
            vec!["controller.you"],
        ),
        (
            "grant-ends-when-vitality-leaves",
            scenario(
                2,
                world(),
                vec![
                    put(0, 0),
                    put(1, 0),
                    NextOwnTurn,
                    Exile(0),
                    tap(1, ColoredMana::Green),
                ],
            ),
            vec!["duration.while-on-battlefield"],
        ),
        (
            "cast-for-one-and-two-green",
            scenario(2, world(), then(pay(2, 1), vec![ResolveAll, Observe(0)])),
            vec!["cost.mana", "definition"],
        ),
        (
            "needs-two-green",
            scenario(2, world(), pay(1, 2)),
            vec!["cost.mana"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Doubler => ("token-doubler", doubler_cases()),
        Shape::Tremors => ("impact-tremors", tremors_cases()),
        Shape::Panharmonicon => ("panharmonicon", panharmonicon_cases()),
        Shape::AuraShards => ("aura-shards", aura_shards_cases()),
        Shape::Harvestrite => ("harvestrite-host", harvestrite_cases()),
        Shape::Questcaller => ("valley-questcaller", questcaller_cases()),
        Shape::SecondHarvest => ("second-harvest", harvest_cases()),
        Shape::CommonGood => ("for-the-common-good", common_good_cases()),
        Shape::Springleaf => ("springleaf-parade", springleaf_cases()),
        Shape::EnduringVitality => ("enduring-vitality", vitality_cases()),
        Shape::GreatHenge => ("the-great-henge", henge_cases()),
        Shape::Jetmir => ("jetmir", jetmir_cases()),
        Shape::WarrenWarleader => ("warren-warleader", warren_cases()),
        Shape::CaretakersTalent => ("caretakers-talent", caretaker_cases()),
        Shape::CleverConcealment => ("clever-concealment", concealment_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::EntryStatics { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn add_mana(state: &mut GameState, color: ColoredMana, amount: u8) -> Result<(), EngineError> {
    *state.players[0].mana.entry(color).or_default() += amount;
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
        .player_mut(game::PlayerId::new(0))
        .map_err(EngineError::Game)?
        .add_mana(shared, u32::from(amount))
        .map_err(EngineError::Game)
}

/// Player 0 activates `card`'s first granted ability (the index after its own abilities in its
/// effective definition) choosing `color`; no granted ability is `UnknownAbility`.
fn tap_for_granted_mana(
    state: &mut GameState,
    card: game::CardInstanceId,
    color: ColoredMana,
) -> Result<(), EngineError> {
    let own = state
        .definitions
        .get(&card)
        .ok_or(EngineError::MissingDefinition)?
        .abilities
        .len();
    let effective = state.effective_definition(card)?;
    let source = state.legacy_object_id(card)?;
    state.activate(&effective, own, 0, source, &[], &[], Some(color))
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 64;

fn step(
    state: &mut GameState,
    step: &EntStep,
    world: &[game::CardInstanceId],
    observed: &mut Option<PermanentCharacteristics>,
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        EntStep::ResolveScry(bottom) => state.resolve_top_with_scry_choice(*bottom).err(),
        EntStep::ResolveAllScrying(bottom) => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                let scries = state.stack.last().is_some_and(|object| {
                    object
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, crate::ir::Effect::Scry { .. }))
                });
                let resolved = if scries {
                    state.resolve_top_with_scry_choice(*bottom)
                } else {
                    state.resolve_top(None)
                };
                if let Err(error) = resolved {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "entry-statics scenario exceeded its resolution bound".into(),
            )));
        }
        EntStep::Observe(index) => {
            let id = state.legacy_object_id(world[*index])?;
            *observed = Some(state.characteristics_for(&state.registered_sources(), id)?);
            None
        }
        EntStep::ObserveToken(ordinal) => {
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
        EntStep::AddMana { color, amount } => add_mana(state, *color, *amount).err(),
        EntStep::Cast { index, x } => state
            .cast_permanent_paying_mana_with_x(world[*index], 0, *x, &[])
            .err(),
        EntStep::CastPermanent(index) => state.cast_permanent_paying_mana(world[*index], 0).err(),
        EntStep::CastSpell(index) => state
            .cast_spell_paying_mana(
                world[*index],
                0,
                crate::engine::ModeChoice {
                    mode: 0,
                    targets: vec![],
                },
                None,
                &[],
            )
            .err(),
        EntStep::TapTokenForMana { token, color } => {
            let Some(card) = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .nth(*token)
            else {
                return Ok(Some(EngineError::IllegalSelection));
            };
            tap_for_granted_mana(state, card, *color).err()
        }
        EntStep::Tap(index) => {
            state
                .game
                .object_mut(world[*index])
                .map_err(EngineError::Game)?
                .tapped = true;
            state.sync_zone_counts()?;
            None
        }
        EntStep::NextOwnTurn => {
            for _ in 0..state.players.len() {
                state.end_turn();
            }
            state.game.turn.phase = game::Phase::PrecombatMain;
            state.game.turn.step = game::Step::Main;
            state.sync_zone_counts()?;
            None
        }
        EntStep::TapWorldForMana { index, color } => {
            tap_for_granted_mana(state, world[*index], *color).err()
        }
        EntStep::CastSpellTargetingToken { index, x, token } => {
            let Some(target) = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .nth(*token)
            else {
                return Ok(Some(EngineError::IllegalSelection));
            };
            let target = state.legacy_object_id(target)?;
            state
                .cast_spell_paying_mana(
                    world[*index],
                    0,
                    crate::engine::ModeChoice {
                        mode: 0,
                        targets: vec![target],
                    },
                    Some(*x),
                    &[],
                )
                .err()
        }
        EntStep::Put { index, controller } => state
            .enter_battlefield(
                world[*index],
                *controller,
                game::EntryChoice::FirstLegal,
                false,
            )
            .err(),
        EntStep::TriggerTargetTokens(ordinals) => {
            let tokens = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .collect::<Vec<_>>();
            let mut targets = Vec::with_capacity(ordinals.len());
            for ordinal in ordinals {
                let Some(card) = tokens.get(*ordinal) else {
                    return Ok(Some(EngineError::IllegalSelection));
                };
                targets.push(state.legacy_object_id(*card)?);
            }
            state.trigger_target_choices.push(targets);
            None
        }
        EntStep::TriggerTargets(indexes) => {
            let mut targets = Vec::with_capacity(indexes.len());
            for index in indexes {
                targets.push(state.legacy_object_id(world[*index])?);
            }
            state.trigger_target_choices.push(targets);
            None
        }
        EntStep::ResolveChoosing(choice) => state.resolve_top_with_cost_choice(*choice).err(),
        EntStep::ResolveAllChoosing(choice) => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                if let Err(error) = state.resolve_top_with_cost_choice(*choice) {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "entry-statics scenario exceeded its resolution bound".into(),
            )));
        }
        EntStep::EndTurn => {
            state.end_turn();
            None
        }
        EntStep::Exile(index) => {
            state
                .game
                .move_card(world[*index], game::Zone::Exile)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
        EntStep::Destroy(index) => {
            let owner = state
                .game
                .card(world[*index])
                .map_err(EngineError::Game)?
                .owner;
            state
                .game
                .move_card(world[*index], game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            state.queue_pending_dies_triggers().err()
        }
        EntStep::CastTargeting {
            index,
            targets,
            tokens,
            convoke,
        } => {
            let mut chosen = Vec::with_capacity(targets.len() + tokens.len());
            for target in targets {
                chosen.push(state.legacy_object_id(world[*target])?);
            }
            let battlefield_tokens = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .collect::<Vec<_>>();
            for ordinal in tokens {
                let Some(card) = battlefield_tokens.get(*ordinal) else {
                    return Ok(Some(EngineError::IllegalSelection));
                };
                chosen.push(state.legacy_object_id(*card)?);
            }
            let mut taps = Vec::with_capacity(convoke.len());
            for creature in convoke {
                taps.push(crate::engine::ConvokeTap {
                    creature: state.legacy_object_id(world[*creature])?,
                    color: None,
                });
            }
            state
                .cast_spell_paying_mana(
                    world[*index],
                    0,
                    crate::engine::ModeChoice {
                        mode: 0,
                        targets: chosen,
                    },
                    None,
                    &taps,
                )
                .err()
        }
        EntStep::UntapStep => state.perform_untap_step().err(),
        EntStep::Resolve => state.resolve_top(None).err(),
        EntStep::UnblockedDamageStep {
            index,
            first_strike,
        } => {
            let id = state.legacy_object_id(world[*index])?;
            state
                .deal_unblocked_combat_damage_in_step(id, 1, *first_strike)
                .err()
        }
        EntStep::UnblockedDamage(index) => {
            let id = state.legacy_object_id(world[*index])?;
            state.deal_unblocked_combat_damage(id, 1).err()
        }
        EntStep::CastOffspring(index) => state
            .cast_permanent_paying_mana_with_offspring(world[*index], 0)
            .err(),
        EntStep::ChooseMode(mode) => {
            state.mode_choices.push(crate::engine::ModeChoice {
                mode: *mode,
                targets: vec![],
            });
            None
        }
        EntStep::Attack(indexes) => {
            let mut attackers = Vec::with_capacity(indexes.len());
            for index in indexes {
                attackers.push(state.legacy_object_id(world[*index])?);
            }
            state.attackers_declared(&attackers).err()
        }
        EntStep::ObserveTokenCopy(ordinal) => {
            let card = state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .copied()
                .filter(|card| {
                    state.game.is_token(*card) && !state.token_definitions.contains_key(card)
                })
                .nth(*ordinal)
                .ok_or(EngineError::IllegalSelection)?;
            let id = state.legacy_object_id(card)?;
            *observed = Some(state.characteristics_for(&state.registered_sources(), id)?);
            None
        }
        EntStep::TokenUnblockedDamage(ordinal) => {
            let Some(card) = state
                .token_definitions
                .keys()
                .copied()
                .filter(|card| state.game.zone_of(*card) == Ok(game::Zone::Battlefield))
                .nth(*ordinal)
            else {
                return Ok(Some(EngineError::IllegalSelection));
            };
            let id = state.legacy_object_id(card)?;
            state.deal_unblocked_combat_damage(id, 1).err()
        }
        EntStep::ActivateOwn { index, ability } => {
            let card = world[*index];
            let definition = state
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?
                .clone();
            let source = state.legacy_object_id(card)?;
            state
                .activate(&definition, *ability, 0, source, &[], &[], None)
                .err()
        }
        EntStep::ResolveAll => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                if let Err(error) = state.resolve_top(None) {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "entry-statics scenario exceeded its resolution bound".into(),
            )));
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &EntScenario,
    world: &mut Vec<game::CardInstanceId>,
    observed: &mut Option<PermanentCharacteristics>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            EntZone::Battlefield => game::Zone::Battlefield,
            EntZone::Hand => game::Zone::Hand(player(entry.owner)),
            EntZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for entry in &case.steps {
        let error = step(state, entry, world, observed)?;
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &EntScenario) -> ScenarioSnapshot {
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
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    struct Played {
        state: GameState,
        error: Option<EngineError>,
    }

    impl Played {
        fn tokens(&self, name: &str, controller: usize) -> usize {
            self.state
                .token_definitions
                .iter()
                .filter(|(card, token)| {
                    token.name == name
                        && self.state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
                        && self.state.game.object(**card).is_ok_and(|object| {
                            object.controller == game::PlayerId::new(controller as u32)
                        })
                })
                .count()
        }

        fn life(&self) -> Vec<i32> {
            self.state
                .players
                .iter()
                .map(|player| player.life)
                .collect()
        }
    }

    fn play(card: &CardDefinition, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| {
                scenario.id.ends_with(&format!("-{id}"))
                    && matches!(scenario.action, ScenarioAction::EntryStatics { .. })
            })
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::EntryStatics { case } = &scenario.action else {
            unreachable!()
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world, &mut None).expect("setup");
        Played { state, error }
    }

    #[test]
    fn aura_shards_may_destroy_a_targeted_artifact_or_enchantment() {
        let card = crate::generated::aura_shards::definition().clone();
        assert!(crate::ir::is_aura_shards_card(&card));
        assert!(card.validate().is_ok());
        let on_battlefield = |played: &Played, name: &str| {
            played
                .state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .filter(|card| played.state.definitions[*card].name == name)
                .count()
        };
        let played = play(&card, "creature-enters-destroys-artifact");
        assert_eq!(played.error, None);
        assert_eq!(on_battlefield(&played, "Stone"), 0);
        assert_eq!(on_battlefield(&played, "Glyph"), 1);
        let played = play(&card, "destroys-enchantment");
        assert_eq!(
            (played.error.clone(), on_battlefield(&played, "Glyph")),
            (None, 0)
        );
        let played = play(&card, "may-decline");
        assert_eq!(
            (played.error.clone(), on_battlefield(&played, "Stone")),
            (None, 1)
        );
        assert_eq!(
            play(&card, "resolve-without-answer-fails-closed").error,
            Some(EngineError::MissingCostChoice)
        );
        let played = play(&card, "trigger-uses-stack");
        assert_eq!((played.error, played.state.stack.len()), (None, 1));
        for id in [
            "missing-target-choice-fails-closed",
            "land-target-rejected",
            "creature-target-rejected",
            "two-targets-rejected",
            "no-target-while-one-is-legal-rejected",
        ] {
            assert!(play(&card, id).error.is_some(), "{id}");
        }
        let played = play(&card, "can-destroy-itself");
        assert_eq!(
            (played.error.clone(), on_battlefield(&played, "Aura Shards")),
            (None, 0)
        );
        for id in [
            "opponents-creature-no-trigger",
            "noncreature-no-trigger",
            "opponents-shards-not-for-you",
            "shards-in-hand-no-trigger",
        ] {
            let played = play(&card, id);
            assert_eq!(
                (played.error.clone(), played.state.stack.len()),
                (None, 0),
                "{id}"
            );
        }
        let played = play(&card, "creature-and-token-each-trigger");
        assert_eq!(played.error, None);
        assert_eq!(
            (
                on_battlefield(&played, "Stone"),
                on_battlefield(&played, "Glyph")
            ),
            (0, 0)
        );
        let played = play(&card, "two-shards-same-target-second-fizzles");
        assert_eq!(
            (played.error.clone(), on_battlefield(&played, "Stone")),
            (None, 0)
        );
        assert!(played.state.events.contains(&Event::AbilityFizzled));
        let played = play(&card, "opponents-shards-triggers-for-opponent");
        assert_eq!(
            (played.error.clone(), on_battlefield(&played, "Stone")),
            (None, 0)
        );
    }

    #[test]
    fn harvestrite_host_counts_past_255_resolutions_in_a_turn() {
        // Slice 42 (Baylen seeds 4540/5381/7729): a token-doubled board had more than 255
        // Rabbits enter in one turn and the `u8` resolution count overflowed. The 301st
        // resolution boosts and, not being the second, draws nothing.
        let card = crate::generated::harvestrite_host::definition().clone();
        let mut played = play(&card, "trigger-uses-stack");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        let source = played.state.stack[0].source_id;
        played
            .state
            .ability_resolutions_this_turn
            .insert(source, 300);
        let hand = |state: &GameState| {
            state
                .game
                .cards_in(game::Zone::Hand(game::PlayerId::new(0)))
                .len()
        };
        let before = hand(&played.state);
        played.state.resolve_top(None).expect("resolves");
        assert_eq!(
            played.state.ability_resolutions_this_turn.get(&source),
            Some(&301)
        );
        assert_eq!(hand(&played.state), before);
    }

    #[test]
    fn harvestrite_host_boosts_and_draws_on_the_second_resolution() {
        let card = crate::generated::harvestrite_host::definition().clone();
        assert!(crate::ir::is_harvestrite_host_card(&card));
        assert!(card.validate().is_ok());
        let hand = |played: &Played| {
            played
                .state
                .game
                .cards_in(game::Zone::Hand(game::PlayerId::new(0)))
                .len()
        };
        let bear_power = |played: &Played| {
            let card = played
                .state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .copied()
                .find(|card| {
                    played.state.definitions[card].name == "Green Bear"
                        && played
                            .state
                            .game
                            .object(*card)
                            .is_ok_and(|object| object.controller == game::PlayerId::new(0))
                })
                .expect("A's bear");
            let id = played.state.legacy_object_id(card).unwrap();
            played
                .state
                .characteristics_for(&played.state.registered_sources(), id)
                .unwrap()
                .power
        };
        // Hand sizes: the world starts A with 3 Rabbit Scouts, a Green Bear, and Head (plus the
        // Host when it starts in hand); every put removes one card from hand.
        let played = play(&card, "host-enters-boosts-target");
        assert_eq!(
            (played.error.clone(), bear_power(&played), hand(&played)),
            (None, 3, 5)
        );
        let played = play(&card, "second-resolution-draws");
        assert_eq!(
            (played.error.clone(), bear_power(&played), hand(&played)),
            (None, 4, 4)
        );
        let played = play(&card, "third-resolution-does-not-draw");
        assert_eq!(
            (played.error.clone(), bear_power(&played), hand(&played)),
            (None, 5, 3)
        );
        let played = play(&card, "count-resets-at-end-of-turn");
        assert_eq!((played.error.clone(), hand(&played)), (None, 3));
        let played = play(&card, "boost-ends-at-end-of-turn");
        assert_eq!((played.error.clone(), bear_power(&played)), (None, 2));
        let played = play(&card, "fizzled-resolution-does-not-count");
        assert_eq!((played.error.clone(), hand(&played)), (None, 3));
        let played = play(&card, "head-and-its-rabbit-tokens-each-trigger");
        assert_eq!(
            (played.error.clone(), bear_power(&played), hand(&played)),
            (None, 5, 5)
        );
        let played = play(&card, "two-hosts-count-separately");
        assert_eq!(
            (played.error.clone(), bear_power(&played), hand(&played)),
            (None, 6, 5)
        );
        for id in [
            "non-rabbit-creature-no-trigger",
            "opponents-rabbit-no-trigger",
            "host-in-hand-no-trigger",
        ] {
            let played = play(&card, id);
            assert_eq!(
                (played.error.clone(), played.state.stack.len()),
                (None, 0),
                "{id}"
            );
            assert_eq!(bear_power(&played), 2, "{id}");
        }
        for id in [
            "opponents-creature-target-rejected",
            "noncreature-target-rejected",
            "missing-target-choice-fails-closed",
        ] {
            assert!(play(&card, id).error.is_some(), "{id}");
        }
    }

    fn procession() -> CardDefinition {
        crate::generated::anointed_procession::definition().clone()
    }

    fn lives() -> CardDefinition {
        crate::generated::parallel_lives::definition().clone()
    }

    fn tremors() -> CardDefinition {
        crate::generated::impact_tremors::definition().clone()
    }

    fn panharmonicon() -> CardDefinition {
        crate::generated::panharmonicon::definition().clone()
    }

    #[test]
    fn doublers_double_tokens_under_their_controller() {
        // (case, Halflings, Food with Anointed Procession, Food with Parallel Lives)
        for (id, halflings, food, lives_food) in [
            ("one-doubler-x-one", 2, 2, 1),
            ("one-doubler-x-two", 4, 4, 2),
            ("two-doublers-multiply", 4, 4, 1),
            ("x-zero-creates-none", 0, 0, 0),
            ("opponents-doubler-does-nothing", 1, 1, 1),
            ("doubler-in-hand-does-nothing", 1, 1, 1),
            ("doubler-for-each-controller", 4, 4, 2),
        ] {
            let played = play(&procession(), id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), food, "{id}");
            assert_eq!(played.tokens("Halfling Token", 1), 0, "{id}");
            let played = play(&lives(), id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), lives_food, "{id}");
        }
    }

    #[test]
    fn impact_tremors_damages_each_opponent_per_creature() {
        let card = tremors();
        for (id, life) in [
            ("creature-enters-damages-each-opponent", vec![40, 39, 39]),
            ("trigger-uses-stack", vec![40, 40, 40]),
            ("opponents-creature-no-trigger", vec![40, 40, 40]),
            ("opponents-tremors-damages-you", vec![39, 40, 39]),
            ("noncreature-no-trigger", vec![40, 40, 40]),
            ("cast-creature-and-tokens-each-trigger", vec![40, 37, 37]),
            ("two-tremors-two-triggers", vec![40, 38, 38]),
            ("tremors-in-hand-no-trigger", vec![40, 40, 40]),
            ("tremors-entering-no-trigger", vec![40, 40, 40]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.life(), life, "{id}");
        }
        assert_eq!(play(&card, "trigger-uses-stack").state.stack.len(), 1);
    }

    #[test]
    fn panharmonicon_adds_entry_trigger_instances() {
        let card = panharmonicon();
        for (id, tokens, life) in [
            ("enters-trigger-twice", 2, vec![40, 40]),
            ("two-panharmonicons-three-times", 3, vec![40, 40]),
            ("opponents-panharmonicon-does-nothing", 1, vec![40, 40]),
            ("panharmonicon-in-hand-does-nothing", 1, vec![40, 40]),
            ("creature-enters-tremors-twice", 0, vec![40, 38]),
            // Cotton (2 triggers) and two Halflings (2 each) = 6 damage; Food doesn't trigger.
            ("tokens-each-trigger-tremors-twice", 2, vec![40, 34]),
            ("opponents-tremors-not-doubled", 0, vec![39, 40]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), tokens, "{id}");
            assert_eq!(played.tokens("Food Token", 0), tokens, "{id}");
            assert_eq!(played.life(), life, "{id}");
        }
        let played = play(&card, "both-triggers-on-stack");
        assert_eq!(played.state.stack.len(), 2);
        assert!(
            played
                .state
                .stack
                .iter()
                .all(|object| object.x_value == Some(2))
        );
    }

    fn questcaller() -> CardDefinition {
        crate::generated::valley_questcaller::definition().clone()
    }

    /// (error, stack depth, A's library top-first names, observed power/toughness).
    type Quest = (Option<String>, usize, Vec<String>, Option<(i32, i32)>);

    fn quest(id: &str) -> Quest {
        let card = questcaller();
        let (_, case, _) = questcaller_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let snapshot = execute(&card, &case);
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let _ = run(&mut state, &card, &case, &mut world, &mut None).expect("setup");
        let library = state
            .game
            .cards_in(game::Zone::Library(game::PlayerId::new(0)))
            .iter()
            .rev()
            .map(|card| state.definitions[card].name.clone())
            .collect();
        (
            snapshot.activation_error,
            snapshot.stack_depth,
            library,
            snapshot.permanent_power.zip(snapshot.permanent_toughness),
        )
    }

    #[test]
    fn valley_questcaller_scries_once_per_batch_and_boosts_its_types() {
        questcaller().validate().unwrap();
        let top_field = vec!["Field".to_owned(), "Stone".to_owned()];
        let bottom_field = vec!["Stone".to_owned(), "Field".to_owned()];
        assert_eq!(
            quest("rabbit-enters-scry-bottom"),
            (None, 0, bottom_field.clone(), None)
        );
        assert_eq!(
            quest("rabbit-enters-scry-top"),
            (None, 0, top_field.clone(), None)
        );
        assert_eq!(
            quest("scry-needs-an-answer").0.as_deref(),
            Some("MissingScryChoice")
        );
        assert_eq!(quest("scry-uses-stack").1, 1);
        for id in ["bird-triggers", "mouse-triggers", "bat-triggers"] {
            assert_eq!(quest(id).2, bottom_field, "{id}");
        }
        for id in [
            "other-creature-no-trigger",
            "opponents-rabbit-no-trigger",
            "itself-entering-no-trigger",
        ] {
            assert_eq!(quest(id), (None, 0, top_field.clone(), None), "{id}");
        }
        // Head of the Homestead (a Rabbit) entering scries once, its two Rabbit tokens entering
        // together once more: two scries to the bottom bring Field back on top (three, one per
        // token, would leave Stone on top).
        assert_eq!(
            quest("two-tokens-one-trigger"),
            (None, 0, top_field.clone(), None)
        );
        // Two separate entries: two scries (Field, then Stone, to the bottom).
        assert_eq!(
            quest("two-separate-entries-two-triggers"),
            (None, 0, top_field.clone(), None)
        );
        assert_eq!(quest("empty-library-no-answer"), (None, 0, vec![], None));
        for (id, size) in [
            ("questcaller-and-rabbit-together", (2, 2)),
            ("anthem-boosts-rabbit", (2, 2)),
            ("anthem-boosts-bird", (2, 2)),
            ("anthem-boosts-mouse", (2, 2)),
            ("anthem-boosts-bat", (2, 2)),
            ("anthem-skips-other-types", (2, 2)),
            ("anthem-skips-itself", (2, 3)),
            ("anthem-skips-opponents-rabbit", (1, 1)),
            ("anthem-boosts-rabbit-tokens", (2, 2)),
            ("anthem-ends-when-it-leaves", (1, 1)),
            ("two-questcallers-boost-each-other", (3, 4)),
        ] {
            assert_eq!(quest(id).3, Some(size), "{id}");
        }
    }

    fn second_harvest() -> CardDefinition {
        crate::generated::second_harvest::definition().clone()
    }

    #[test]
    fn second_harvest_copies_each_controlled_token() {
        let card = second_harvest();
        card.validate().unwrap();
        // (case, A's Halflings, A's Food, A's Rabbits, B's Rabbits)
        for (id, halflings, food, rabbits, theirs) in [
            ("copies-creature-and-noncreature-tokens", 2, 2, 0, 0),
            ("copies-two-rabbits", 0, 0, 4, 0),
            ("copy-is-a-one-one-white-rabbit", 0, 0, 4, 0),
            ("copies-every-kind-once", 4, 4, 4, 0),
            ("no-tokens-creates-nothing", 0, 0, 0, 0),
            ("opponents-tokens-are-not-copied", 0, 0, 0, 2),
            // Parallel Lives: Cotton's Halfling doubled (2), each copied twice (+4); Food once.
            ("parallel-lives-doubles-creature-copies-only", 6, 2, 0, 0),
            // Anointed Procession: 2 + 2, each copied twice.
            ("anointed-procession-doubles-every-copy", 6, 6, 0, 0),
            ("opponents-doubler-does-not-apply", 2, 2, 0, 0),
            ("uses-the-stack", 0, 0, 2, 0),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), food, "{id}");
            assert_eq!(played.tokens("Rabbit Token", 0), rabbits, "{id}");
            assert_eq!(played.tokens("Rabbit Token", 1), theirs, "{id}");
        }
        let snapshot = {
            let (_, case, _) = harvest_cases()
                .into_iter()
                .find(|(name, _, _)| *name == "copy-is-a-one-one-white-rabbit")
                .unwrap();
            execute(&card, &case)
        };
        assert_eq!(
            snapshot.permanent_power.zip(snapshot.permanent_toughness),
            Some((1, 1))
        );
        let (_, case, _) = harvest_cases()
            .into_iter()
            .find(|(name, _, _)| *name == "uses-the-stack")
            .unwrap();
        assert_eq!(execute(&card, &case).stack_depth, 1);
        for id in ["needs-two-green", "needs-four-mana"] {
            let played = play(&card, id);
            assert!(played.error.is_some(), "{id}");
            assert_eq!(played.tokens("Rabbit Token", 0), 2, "{id}");
        }
    }

    fn common_good() -> CardDefinition {
        crate::generated::for_the_common_good::definition().clone()
    }

    fn common_good_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = common_good_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&common_good(), &case)
    }

    #[test]
    fn for_the_common_good_copies_protects_and_gains_life() {
        let card = common_good();
        card.validate().unwrap();
        // (case, A's Halflings, A's Food, A's Rabbits, B's Rabbits, A's life)
        for (id, halflings, food, rabbits, theirs, life) in [
            ("x-two-copies-a-rabbit-twice", 0, 0, 4, 0, 44),
            ("x-one-copies-once", 0, 0, 3, 0, 43),
            ("x-zero-copies-nothing", 0, 0, 2, 0, 42),
            ("copies-a-food", 1, 3, 0, 0, 44),
            ("noncreature-tokens-gain-indestructible", 1, 1, 0, 0, 42),
            ("copies-gain-indestructible", 0, 0, 3, 0, 43),
            (
                "opponents-tokens-not-counted-or-indestructible",
                2,
                1,
                0,
                2,
                43,
            ),
            // Head's two Rabbits doubled (4), then X = 2 copies doubled once (+4).
            ("parallel-lives-doubles-the-batch-once", 0, 0, 8, 0, 48),
            // Cotton's Halfling doubled (2), Food not; one Food copy, not doubled.
            ("parallel-lives-skips-a-food-copy", 2, 2, 0, 0, 44),
            ("anointed-procession-doubles-the-batch-once", 0, 0, 8, 0, 48),
            ("uses-the-stack", 0, 0, 2, 0, 40),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), food, "{id}");
            assert_eq!(played.tokens("Rabbit Token", 0), rabbits, "{id}");
            assert_eq!(played.tokens("Rabbit Token", 1), theirs, "{id}");
            assert_eq!(played.life()[0], life, "{id}");
            assert_eq!(played.life()[1], 40, "{id}");
        }
        for (id, indestructible) in [
            ("x-zero-copies-nothing", true),
            ("noncreature-tokens-gain-indestructible", true),
            ("copies-gain-indestructible", true),
            ("indestructible-lasts-through-opponents-turn", true),
            ("indestructible-ends-at-your-next-turn", false),
            ("nontoken-permanents-not-indestructible", false),
            ("opponents-tokens-not-counted-or-indestructible", false),
        ] {
            assert_eq!(
                common_good_snapshot(id).permanent_indestructible,
                Some(indestructible),
                "{id}"
            );
        }
        assert_eq!(common_good_snapshot("uses-the-stack").stack_depth, 1);
        for id in [
            "opponents-token-is-not-a-target",
            "each-x-is-paid",
            "needs-green",
            "needs-a-token-to-target",
        ] {
            let played = play(&card, id);
            assert!(played.error.is_some(), "{id}");
            assert_eq!(played.life()[0], 40, "{id}");
        }
    }

    fn springleaf() -> CardDefinition {
        crate::generated::springleaf_parade::definition().clone()
    }

    fn springleaf_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = springleaf_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&springleaf(), &case)
    }

    #[test]
    fn springleaf_parade_makes_changelings_and_grants_mana() {
        let card = springleaf();
        card.validate().unwrap();
        for (id, count) in [
            ("x-two-creates-two-shapeshifters", 2),
            ("x-zero-creates-none", 0),
            ("tapped-parade-still-creates", 1),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Shapeshifter Token", 0), count, "{id}");
        }
        let changeling = springleaf_snapshot("shapeshifter-is-every-creature-type");
        for key in [
            "SHAPESHIFTER",
            "RABBIT",
            "BAT",
            "BIRD",
            "MOUSE",
            "ELF",
            "HALFLING",
        ] {
            assert!(
                changeling
                    .permanent_subtypes
                    .iter()
                    .any(|subtype| crate::ir::creature_type_key(subtype) == Some(key)),
                "{key}"
            );
        }
        assert_eq!(changeling.permanent_card_types, vec![CardType::Creature]);
        let boosted = springleaf_snapshot("questcaller-boosts-changelings");
        assert_eq!(
            boosted.permanent_power.zip(boosted.permanent_toughness),
            Some((2, 2))
        );
        for (id, color) in [
            ("shapeshifter-taps-for-blue", ColoredMana::Blue),
            ("rabbit-tokens-tap-for-white", ColoredMana::White),
            ("creature-token-of-cotton-taps", ColoredMana::Black),
        ] {
            let snapshot = springleaf_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert!(
                snapshot.mana.contains(&(color, 1)),
                "{id}: {:?}",
                snapshot.mana
            );
        }
        for id in [
            "new-tokens-are-summoning-sick",
            "nontoken-creature-has-no-mana-ability",
            "noncreature-token-has-no-mana-ability",
            "opponents-parade-grants-nothing",
            "grant-ends-when-parade-leaves",
            "needs-two-green",
            "each-x-is-paid",
        ] {
            assert!(springleaf_snapshot(id).activation_error.is_some(), "{id}");
        }
        assert_eq!(
            springleaf_snapshot("parade-itself-is-not-a-creature").permanent_card_types,
            vec![CardType::Enchantment]
        );
        assert_eq!(springleaf_snapshot("uses-the-stack").stack_depth, 1);
    }

    fn warren() -> CardDefinition {
        crate::generated::warren_warleader::definition().clone()
    }

    fn warren_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = warren_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&warren(), &case)
    }

    #[test]
    fn warren_warleader_offspring_and_attack_modes() {
        let card = warren();
        card.validate().unwrap();
        assert!(crate::ir::is_warren_warleader_card(&card));
        let copies = |played: &Played| {
            played
                .state
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .filter(|card| {
                    played.state.game.is_token(**card)
                        && played.state.definitions[*card].name == "Warren Warleader"
                })
                .count()
        };
        // Offspring.
        let played = play(&card, "cast-without-offspring-makes-no-copy");
        assert_eq!((played.error.clone(), copies(&played)), (None, 0));
        let played = play(&card, "cast-with-offspring-makes-a-one-one-copy");
        assert_eq!((played.error.clone(), copies(&played)), (None, 1));
        let copy = warren_snapshot("cast-with-offspring-makes-a-one-one-copy");
        assert_eq!(
            (copy.permanent_power, copy.permanent_toughness),
            (Some(1), Some(1))
        );
        assert_eq!(
            copy.permanent_subtypes,
            vec![Subtype::Rabbit, Subtype::Named("KNIGHT".into())]
        );
        let original = warren_snapshot("cast-without-offspring-makes-no-copy");
        assert_eq!(
            (original.permanent_power, original.permanent_toughness),
            (Some(4), Some(4))
        );
        let short = warren_snapshot("offspring-adds-two-to-the-cost");
        assert!(short.activation_error.is_some());
        assert_eq!(short.stack_depth, 0);
        assert_eq!(
            warren_snapshot("offspring-trigger-uses-the-stack").stack_depth,
            1
        );
        let played = play(&card, "put-onto-battlefield-makes-no-copy");
        assert_eq!((played.error.clone(), copies(&played)), (None, 0));
        assert_eq!(
            play(&card, "offspring-copy-under-a-doubler-fails-closed").error,
            Some(EngineError::UnsupportedTokenCopy)
        );
        // Whenever you attack.
        let played = play(&card, "rabbit-mode-creates-a-tapped-attacking-rabbit");
        assert_eq!(played.error, None);
        assert_eq!(played.tokens("Rabbit Token", 0), 1);
        assert_eq!(played.life()[1], 39);
        assert_eq!(played.state.attacking.len(), 2);
        let rabbit = warren_snapshot("rabbit-mode-creates-a-tapped-attacking-rabbit");
        assert_eq!(rabbit.tapped_count, 2);
        for (id, power, toughness) in [
            ("boost-mode-boosts-attacking-creatures", 3, 3),
            ("boost-mode-skips-nonattacking-creatures", 2, 2),
            ("boost-mode-boosts-the-warleader-when-it-attacks", 5, 5),
            ("boost-ends-at-end-of-turn", 2, 2),
        ] {
            let snapshot = warren_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(
                (snapshot.permanent_power, snapshot.permanent_toughness),
                (Some(power), Some(toughness)),
                "{id}"
            );
        }
        let played = play(&card, "triggers-once-per-combat");
        assert_eq!(
            (played.error.clone(), played.tokens("Rabbit Token", 0)),
            (None, 1)
        );
        let quiet = warren_snapshot("no-attackers-no-trigger");
        assert_eq!((quiet.activation_error, quiet.stack_depth), (None, 0));
        assert_eq!(
            play(&card, "missing-mode-choice-fails-closed").error,
            Some(EngineError::MissingModeChoice)
        );
        let opposing = warren_snapshot("opponents-attack-does-not-trigger");
        assert_eq!((opposing.activation_error, opposing.stack_depth), (None, 0));
        let played = play(&card, "parallel-lives-doubles-the-attacking-rabbit");
        assert_eq!(
            (played.error.clone(), played.tokens("Rabbit Token", 0)),
            (None, 2)
        );
        assert_eq!(played.state.attacking.len(), 3);
        let played = play(&card, "offspring-copy-has-the-attack-trigger");
        assert_eq!(
            (played.error.clone(), played.tokens("Rabbit Token", 0)),
            (None, 2)
        );
    }

    #[test]
    fn clever_concealment_phases_out_and_back_in() {
        let card = crate::generated::clever_concealment::definition().clone();
        card.validate().unwrap();
        assert!(crate::ir::is_clever_concealment_card(&card));
        let zone = |played: &Played, name: &str| {
            let mut zones = played
                .state
                .definitions
                .iter()
                .filter(|(_, definition)| definition.name == name)
                .map(|(card, _)| played.state.game.zone_of(*card).unwrap())
                // Cards still in a hand (the opponent's Green Bear, an unplayed Big Wurm) are
                // not part of the expectation.
                .filter(|zone| !matches!(zone, game::Zone::Hand(_)))
                .collect::<Vec<_>>();
            zones.sort();
            zones
        };
        let out = game::Zone::PhasedOut;
        let bf = game::Zone::Battlefield;
        for (id, bears, wurm) in [
            ("phases-out-target-creature", vec![out], vec![]),
            ("any-number-of-targets", vec![out], vec![out]),
            ("untargeted-permanents-stay", vec![bf], vec![bf]),
            ("no-targets-does-nothing", vec![bf], vec![]),
            ("uses-the-stack", vec![bf], vec![]),
            (
                "fizzles-without-legal-targets",
                vec![game::Zone::Exile],
                vec![bf],
            ),
            ("stays-out-during-opponents-untap", vec![out], vec![]),
            ("phases-in-on-controllers-untap", vec![bf], vec![]),
            ("convoke-pays-generic", vec![out], vec![bf]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(zone(&played, "Green Bear"), bears, "{id}");
            assert_eq!(zone(&played, "Big Wurm"), wurm, "{id}");
        }
        assert_eq!(
            zone(&play(&card, "any-number-of-targets"), "Glyph"),
            vec![out]
        );
        assert_eq!(
            zone(&play(&card, "untargeted-permanents-stay"), "Glyph"),
            vec![out]
        );
        for (id, error) in [
            ("needs-two-white", EngineError::CannotPayMana),
            ("land-is-not-a-legal-target", EngineError::IllegalSelection),
            (
                "opponents-permanent-is-not-a-legal-target",
                EngineError::IllegalSelection,
            ),
            (
                "phased-out-is-not-a-legal-target",
                EngineError::IllegalSelection,
            ),
        ] {
            assert_eq!(play(&card, id).error, Some(error), "{id}");
        }
        // Phased in: untapped and not summoning sick on its controller's turn.
        let back = play(&card, "phases-in-on-controllers-untap");
        let bear = back
            .state
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == "Green Bear")
            .map(|(card, _)| *card)
            .unwrap();
        let object = back.state.game.object(bear).unwrap();
        assert!(!object.tapped && !object.summoning_sick);
        // Valley Questcaller's anthem: off while phased out, on again after phasing in.
        for (id, size) in [
            ("static-applies-while-phased-in", 2),
            ("phased-out-static-stops-applying", 1),
            ("static-applies-again-after-phase-in", 2),
        ] {
            let snapshot = concealment_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(
                (snapshot.permanent_power, snapshot.permanent_toughness),
                (Some(size), Some(size)),
                "{id}"
            );
        }
        // Phasing in is not entering: still only the two Rabbits; a phased-out token persists.
        assert_eq!(
            play(&card, "phase-in-does-not-trigger-enters").tokens("Rabbit Token", 0),
            2
        );
        assert_eq!(
            play(&card, "token-stays-phased-out-until-untap").tokens("Rabbit Token", 0),
            1
        );
        assert_eq!(
            play(&card, "token-phases-out-and-back").tokens("Rabbit Token", 0),
            2
        );
    }

    fn concealment_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = concealment_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(
            &crate::generated::clever_concealment::definition().clone(),
            &case,
        )
    }

    fn caretaker() -> CardDefinition {
        crate::generated::caretakers_talent::definition().clone()
    }

    fn caretaker_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = caretaker_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&caretaker(), &case)
    }

    #[test]
    fn caretakers_talent_draws_levels_copies_and_boosts() {
        let card = caretaker();
        card.validate().unwrap();
        assert!(crate::ir::is_caretakers_talent_card(&card));
        let drawn = |id: &str| {
            let snapshot = caretaker_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            5 - snapshot.library_cards
        };
        // (case, cards drawn, A's Rabbit tokens)
        for (id, draws, rabbits) in [
            ("token-entry-draws-a-card", 1, 2),
            ("only-once-each-turn", 1, 4),
            ("again-next-turn", 2, 4),
            ("nontoken-creature-does-not-draw", 0, 0),
            ("opponents-tokens-do-not-draw", 0, 0),
            ("level-two-copies-target-token", 1, 3),
            ("level-two-copy-draws-next-turn", 2, 3),
            ("parallel-lives-doubles-the-copy", 1, 6),
        ] {
            assert_eq!(drawn(id), draws, "{id}");
            assert_eq!(play(&card, id).tokens("Rabbit Token", 0), rabbits, "{id}");
        }
        for id in ["draw-uses-the-stack", "level-up-uses-the-stack"] {
            let snapshot = caretaker_snapshot(id);
            assert_eq!(
                (snapshot.activation_error, snapshot.stack_depth),
                (None, 1),
                "{id}"
            );
        }
        for (id, error) in [
            ("cast-needs-white", EngineError::CannotPayMana),
            ("level-two-needs-white", EngineError::CannotPayMana),
            (
                "level-three-needs-three-and-white",
                EngineError::CannotPayMana,
            ),
            (
                "level-two-is-sorcery-speed",
                EngineError::ActivationConditionNotMet,
            ),
            (
                "level-two-only-once",
                EngineError::ActivationConditionNotMet,
            ),
            (
                "level-three-needs-level-two",
                EngineError::ActivationConditionNotMet,
            ),
            (
                "level-resets-when-it-leaves",
                EngineError::ActivationConditionNotMet,
            ),
            (
                "opponents-token-is-not-a-legal-target",
                EngineError::IllegalSelection,
            ),
        ] {
            assert_eq!(play(&card, id).error, Some(error), "{id}");
        }
        // (case, observed power, toughness)
        for (id, power, toughness) in [
            ("cast-for-two-and-white", 0, 0),
            ("level-two-does-not-boost", 1, 1),
            ("level-three-boosts-creature-tokens", 3, 3),
            ("level-three-skips-nontoken-creatures", 2, 2),
            ("level-three-skips-opponents-tokens", 1, 1),
        ] {
            let snapshot = caretaker_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(
                (snapshot.permanent_power, snapshot.permanent_toughness),
                (Some(power), Some(toughness)),
                "{id}"
            );
        }
        let untargeted = play(&card, "level-two-without-a-token");
        // No token to target: the level-2 trigger is removed from the stack (CR 603.3d).
        assert_eq!(
            (
                untargeted.error.clone(),
                untargeted.state.stack.len(),
                untargeted.tokens("Rabbit Token", 0)
            ),
            (None, 0, 0)
        );
    }

    fn jetmir() -> CardDefinition {
        crate::generated::jetmir_nexus_of_revels::definition().clone()
    }

    fn jetmir_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = jetmir_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&jetmir(), &case)
    }

    #[test]
    fn jetmir_tiers_by_controlled_creature_count() {
        let card = jetmir();
        card.validate().unwrap();
        assert!(crate::ir::is_jetmir_card(&card));
        // (case, power, toughness, vigilance, trample, double strike)
        for (id, power, toughness, vigilance, trample, double) in [
            ("two-creatures-no-bonus", 2, 2, false, false, false),
            ("jetmir-alone-is-five-four", 5, 4, false, false, false),
            (
                "three-creatures-plus-one-and-vigilance",
                3,
                2,
                true,
                false,
                false,
            ),
            ("jetmir-boosts-itself", 6, 4, true, false, false),
            ("five-creatures-still-level-one", 3, 2, true, false, false),
            (
                "six-creatures-plus-two-and-trample",
                4,
                2,
                true,
                true,
                false,
            ),
            ("eight-creatures-still-level-two", 4, 2, true, true, false),
            (
                "nine-creatures-plus-three-and-double-strike",
                5,
                2,
                true,
                true,
                true,
            ),
            (
                "opponents-creatures-do-not-count",
                2,
                2,
                false,
                false,
                false,
            ),
            (
                "opponents-creatures-are-not-boosted",
                2,
                2,
                false,
                false,
                false,
            ),
            (
                "creature-tokens-count-and-are-boosted",
                2,
                1,
                true,
                false,
                false,
            ),
            ("noncreatures-do-not-count", 2, 2, false, false, false),
            (
                "bonus-ends-when-a-creature-leaves",
                2,
                2,
                false,
                false,
                false,
            ),
            ("bonus-ends-when-jetmir-leaves", 2, 2, false, false, false),
        ] {
            let snapshot = jetmir_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(
                (
                    snapshot.permanent_power,
                    snapshot.permanent_toughness,
                    snapshot.permanent_vigilance,
                    snapshot.permanent_trample,
                    snapshot.permanent_double_strike,
                ),
                (
                    Some(power),
                    Some(toughness),
                    Some(vigilance),
                    Some(trample),
                    Some(double)
                ),
                "{id}"
            );
        }
        for (id, life) in [
            ("double-strike-deals-damage-in-both-steps", 30),
            ("double-striker-first-strike-step-only", 35),
            ("regular-creature-skips-first-strike-step", 37),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.life()[1], life, "{id}");
        }
        let failed = jetmir_snapshot("double-striker-single-step-fails-closed");
        assert!(failed.activation_error.is_some());
        assert_eq!(failed.life_totals[1], 40);
    }

    fn henge() -> CardDefinition {
        crate::generated::the_great_henge::definition().clone()
    }

    fn henge_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = henge_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&henge(), &case)
    }

    #[test]
    fn the_great_henge_reduces_taps_for_life_and_grows_nontoken_creatures() {
        let card = henge();
        card.validate().unwrap();
        assert!(crate::ir::is_the_great_henge_card(&card));
        for id in ["full-cost-without-creatures", "wurm-reduces-by-six"] {
            let snapshot = henge_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(
                snapshot.permanent_card_types,
                vec![CardType::Artifact],
                "{id}"
            );
            assert!(snapshot.mana.is_empty(), "{id}: {:?}", snapshot.mana);
        }
        for id in [
            "full-cost-needs-nine",
            "greatest-power-not-total",
            "reduction-never-reduces-green",
            "opponents-creature-does-not-reduce",
        ] {
            assert!(henge_snapshot(id).activation_error.is_some(), "{id}");
        }
        let tapped = henge_snapshot("taps-for-two-green-and-gains-two");
        assert_eq!(tapped.activation_error, None);
        assert_eq!(tapped.mana, vec![(ColoredMana::Green, 2)]);
        assert_eq!(tapped.life_totals[0], 42);
        let later = henge_snapshot("henge-mana-on-a-later-turn");
        assert_eq!(later.activation_error, None);
        assert_eq!(later.mana, vec![(ColoredMana::Green, 2)]);
        let cast = henge_snapshot("henge-mana-casts-bear-which-triggers");
        assert_eq!(cast.activation_error, None);
        assert_eq!(
            (cast.permanent_power, cast.permanent_toughness),
            (Some(3), Some(3))
        );
        assert_eq!(cast.life_totals[0], 42);
        let hand = |played: &Played| {
            played
                .state
                .game
                .cards_in(game::Zone::Hand(game::PlayerId::new(0)))
                .len()
        };
        let played = play(&card, "nontoken-creature-gets-counter-and-draws");
        assert_eq!(played.error, None);
        // Henge and the Bear left A's hand (5 cards); one card drawn.
        assert_eq!(hand(&played), 3);
        let bear = henge_snapshot("nontoken-creature-gets-counter-and-draws");
        assert_eq!(
            (bear.permanent_power, bear.permanent_toughness),
            (Some(3), Some(3))
        );
        assert_eq!(henge_snapshot("trigger-uses-the-stack").stack_depth, 1);
        let played = play(&card, "each-creature-triggers-separately");
        assert_eq!(played.error, None);
        assert_eq!(hand(&played), 4 - 2 + 1);
        assert_eq!(
            henge_snapshot("each-creature-triggers-separately").permanent_power,
            Some(7)
        );
        // Farmer Cotton (a nontoken creature) triggers once; its two Halflings don't.
        let tokens = henge_snapshot("creature-tokens-do-not-trigger");
        assert_eq!(tokens.activation_error, None);
        assert_eq!((tokens.stack_depth, tokens.library_cards), (0, 2));
        for id in [
            "opponents-creature-does-not-trigger",
            "henge-itself-entering-does-not-trigger",
        ] {
            let snapshot = henge_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert_eq!(snapshot.stack_depth, 0, "{id}");
            assert_eq!(snapshot.library_cards, 3, "{id}: nothing drawn");
        }
        let played = play(&card, "creature-gone-before-resolution-still-draws");
        assert_eq!(played.error, None);
        assert!(played.state.stack.is_empty());
        assert_eq!(hand(&played), 3);
        let gone = henge_snapshot("henge-gone-trigger-still-resolves");
        assert_eq!(gone.activation_error, None);
        assert_eq!(gone.permanent_power, Some(3));
    }

    fn vitality() -> CardDefinition {
        crate::generated::enduring_vitality::definition().clone()
    }

    fn vitality_snapshot(id: &str) -> ScenarioSnapshot {
        let (_, case, _) = vitality_cases()
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        execute(&vitality(), &case)
    }

    #[test]
    fn enduring_vitality_returns_as_an_enchantment_and_grants_mana() {
        let card = vitality();
        card.validate().unwrap();
        let zone = |played: &Played, index: usize| {
            let ids: Vec<_> = played.state.definitions.keys().copied().collect();
            played.state.game.zone_of(ids[index]).unwrap()
        };
        let returned = vitality_snapshot("dies-returns-as-an-enchantment");
        assert_eq!(returned.activation_error, None);
        assert_eq!(returned.permanent_card_types, vec![CardType::Enchantment]);
        assert!(returned.permanent_subtypes.is_empty());
        let played = play(&card, "dies-returns-as-an-enchantment");
        assert_eq!(zone(&played, 0), game::Zone::Battlefield);
        assert_eq!(
            vitality_snapshot("dies-trigger-uses-the-stack").stack_depth,
            1
        );
        let played = play(&card, "returned-enchantment-dies-for-good");
        assert_eq!(played.error, None);
        assert_eq!(
            zone(&played, 0),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        assert!(played.state.stack.is_empty());
        let played = play(&card, "exiled-from-graveyard-in-response-stays-exiled");
        assert_eq!(played.error, None);
        assert_eq!(zone(&played, 0), game::Zone::Exile);
        assert_eq!(
            vitality_snapshot("exiled-from-battlefield-does-not-trigger").stack_depth,
            0
        );
        let played = play(&card, "returns-under-its-owners-control");
        assert_eq!(played.error, None);
        let ids: Vec<_> = played.state.definitions.keys().copied().collect();
        assert_eq!(
            played.state.game.object(ids[4]).unwrap().controller,
            game::PlayerId::new(1)
        );
        // Impact Tremors triggers for Vitality entering as a creature, not as it returns.
        let played = play(&card, "returned-is-not-a-creature-entering");
        assert_eq!(played.error, None);
        assert_eq!(played.life()[1], 39);
        assert_eq!(
            vitality_snapshot("has-vigilance").permanent_vigilance,
            Some(true)
        );
        for (id, color) in [
            ("taps-itself-for-blue", ColoredMana::Blue),
            ("nontoken-creature-taps-for-red", ColoredMana::Red),
            ("creature-token-taps-for-white", ColoredMana::White),
            ("returned-enchantment-still-grants-mana", ColoredMana::Black),
        ] {
            let snapshot = vitality_snapshot(id);
            assert_eq!(snapshot.activation_error, None, "{id}");
            assert!(
                snapshot.mana.contains(&(color, 1)),
                "{id}: {:?}",
                snapshot.mana
            );
        }
        for id in [
            "noncreature-token-has-no-mana-ability",
            "returned-enchantment-has-no-mana-ability",
            "summoning-sick-creature-cannot-tap",
            "opponents-vitality-grants-nothing",
            "grant-ends-when-vitality-leaves",
            "needs-two-green",
        ] {
            assert!(vitality_snapshot(id).activation_error.is_some(), "{id}");
        }
        assert_eq!(
            vitality_snapshot("cast-for-one-and-two-green").permanent_card_types,
            vec![CardType::Enchantment, CardType::Creature]
        );
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [
            caretaker(),
            warren(),
            jetmir(),
            henge(),
            vitality(),
            procession(),
            lives(),
            tremors(),
            panharmonicon(),
            questcaller(),
            second_harvest(),
            common_good(),
            springleaf(),
        ] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 6, "{}", card.name);
            let mutations = mana_permanent_mutations(&card);
            assert!(!mutations.is_empty(), "{}", card.name);
            for mutation in mutations {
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
