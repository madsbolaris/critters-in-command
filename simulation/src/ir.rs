use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardDefinition {
    pub name: String,
    pub mana_cost: Vec<ManaSymbol>,
    pub supertypes: Vec<Supertype>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub power: i32,
    pub toughness: i32,
    pub abilities: Vec<Ability>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ManaSymbol {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
    Generic(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Supertype {
    Legendary,
    Basic,
    Snow,
    World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardType {
    Creature,
    Artifact,
    Enchantment,
    Land,
    Instant,
    Sorcery,
    Planeswalker,
    Battle,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Subtype {
    Rabbit,
    Warrior,
    Raccoon,
    Bard,
    Equipment,
    Aura,
    Elemental,
    Forest,
    Mountain,
    Named(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ability {
    pub kind: AbilityKind,
    pub trigger: Option<Trigger>,
    pub activation_condition: Option<Condition>,
    pub cost: Cost,
    pub targets: Vec<TargetSpec>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbilityKind {
    Mana,
    Activated,
    Static,
    Spell,
    Triggered,
    Replacement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trigger {
    pub event: TriggerEvent,
    pub condition: Option<Condition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerEvent {
    EntersBattlefield,
    Dies,
    Upkeep,
    BeginningOfCombat,
    Attacks,
    DealsCombatDamageToPlayer,
    LandPlayed,
    PermanentTapped,
    PermanentTappedForMana,
    SpellCast,
    AbilityActivated,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetSpec {
    pub zones: Vec<Zone>,
    pub filter: ObjectFilter,
    pub minimum: usize,
    pub maximum: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    Command,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectFilter {
    pub controller: Option<ControllerPredicate>,
    pub owner: Option<ControllerPredicate>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub excluded_card_types: Vec<CardType>,
    pub excluded_subtypes: Vec<Subtype>,
    pub token: Option<bool>,
    pub basic: Option<bool>,
    pub minimum_mana_value: Option<u8>,
    pub maximum_mana_value: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchLibraryFilter {
    pub card_types: Vec<CardType>,
    pub subtypes_any: Vec<Subtype>,
    pub basic: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cost {
    None,
    TapSource,
    Mana(Vec<ManaSymbol>),
    PayLife(u8),
    SacrificeSource,
    Discard {
        count: usize,
        filter: ObjectFilter,
    },
    RemoveCounters {
        counter: CounterType,
        amount: u8,
    },
    Composite(Vec<Cost>),
    TapPermanents {
        count: usize,
        filter: PermanentFilter,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermanentFilter {
    pub controller: ControllerPredicate,
    pub token: bool,
    pub untapped: bool,
    pub card_types: Vec<CardType>,
    pub excluded_subtypes: Vec<Subtype>,
    pub minimum_mana_value: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerPredicate {
    You,
    Opponent,
    Any,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    ActiveOpponentsAtLeast(usize),
    YourTurn,
    SourceOnBattlefield,
    CommanderControlled,
    OpponentPresent,
    Threshold {
        filter: ObjectFilter,
        count: usize,
        zone: Zone,
    },
    ManaValueAtLeast(u8),
    XAtLeast(u8),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    Not(Box<Condition>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    UntapDuringUntapStep {
        condition: TurnCondition,
        card_types: Vec<CardType>,
        controller: ControllerPredicate,
    },
    ReduceSpellGenericCost {
        amount: u8,
        card_types: Vec<CardType>,
        optional: bool,
    },
    AdditionalLandPlays {
        amount: u8,
    },
    SelfEntry {
        replacement: EntryReplacement,
    },
    SearchLibraryPut {
        filter: SearchLibraryFilter,
        minimum: usize,
        maximum: usize,
        optional: bool,
        fail_to_find: bool,
        tapped: bool,
        reveal: bool,
        shuffle: bool,
        library_owner: AffectedPlayer,
        destination: Zone,
        destination_controller: AffectedPlayer,
    },
    StaticSourceKeyword {
        keyword: Keyword,
    },
    AddManaAnyColor {
        amount: u8,
    },
    AddMana {
        mana: ManaSymbol,
        amount: u8,
    },
    AddManaChoice {
        choices: Vec<ManaSymbol>,
        amount: u8,
    },
    AddManaCommanderIdentity {
        amount: u8,
    },
    ChangeLife {
        player: AffectedPlayer,
        amount: i16,
    },
    DealDamage {
        player: AffectedPlayer,
        amount: u16,
    },
    DrawCards {
        amount: u8,
    },
    AddCountersToSource {
        counter: CounterType,
        amount: u8,
    },
    GrantKeywordToSource {
        keyword: Keyword,
        duration: Duration,
    },
    AnimatePermanents {
        condition: TurnCondition,
        filter: PermanentFilter,
        power: i32,
        toughness: i32,
        subtype: Subtype,
        keywords: Vec<Keyword>,
        combat_damage_draw: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryReplacement {
    TappedUnlessPaysLife {
        amount: u8,
    },
    TappedUnless {
        condition: Condition,
    },
    OptionalDiscard {
        filter: SearchLibraryFilter,
        otherwise: EntryFailureDestination,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryFailureDestination {
    OwnerGraveyard,
    ControllerGraveyard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AffectedPlayer {
    Controller,
    EachOpponent,
    ActivePlayer,
    TargetPlayer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterType {
    PlusOnePlusOne,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Keyword {
    Flying,
    Reach,
    Trample,
    Indestructible,
    Haste,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duration {
    EndOfTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnCondition {
    YourTurn,
    OtherPlayersTurn,
}

impl CardDefinition {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("card name cannot be empty".into());
        }
        if self.card_types.is_empty() {
            return Err("card must have at least one card type".into());
        }
        if self.abilities.is_empty() {
            return Err("card must have at least one ability".into());
        }
        for ability in &self.abilities {
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::SelfEntry { .. }))
                && (ability.kind != AbilityKind::Replacement
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("self-entry requires an unconditional targetless replacement with no activation cost".into());
            }
            if ability.kind == AbilityKind::Replacement
                && !ability
                    .effects
                    .iter()
                    .all(|effect| matches!(effect, Effect::SelfEntry { .. }))
            {
                return Err("unmapped replacement effect".into());
            }
            for effect in &ability.effects {
                if let Effect::SearchLibraryPut {
                    minimum,
                    maximum,
                    library_owner,
                    destination,
                    destination_controller,
                    ..
                } = effect
                {
                    if maximum == &0 || minimum > maximum {
                        return Err("library search must have valid selection bounds".into());
                    }
                    if *library_owner != AffectedPlayer::Controller
                        || *destination != Zone::Battlefield
                        || *destination_controller != AffectedPlayer::Controller
                    {
                        return Err(
                            "unsupported library search destination or player context".into()
                        );
                    }
                }
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::StaticSourceKeyword { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("intrinsic source keywords require an unconditional, targetless static ability with no cost".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::AdditionalLandPlays { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("additional land plays require an unconditional targetless static ability with no cost".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::UntapDuringUntapStep { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("untap-step permissions require an unconditional targetless static ability with no cost".into());
            }
            if matches!(ability.kind, AbilityKind::Triggered) != ability.trigger.is_some() {
                return Err("triggered abilities must have exactly one trigger".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::ReduceSpellGenericCost { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("spell-cost reduction requires an unconditional targetless static ability with no cost".into());
            }
            if ability.activation_condition.is_some()
                && !matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated)
            {
                return Err(
                    "activation conditions are only valid on activated and mana abilities".into(),
                );
            }
            if ability.targets.iter().any(|target| {
                target.zones.is_empty() || target.maximum == 0 || target.minimum > target.maximum
            }) {
                return Err("target specifications must have valid zones and bounds".into());
            }
            match ability.cost {
                Cost::None
                    if matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated) =>
                {
                    return Err("mana and activated abilities must have a cost".into());
                }
                Cost::TapPermanents { count: 0, .. } => {
                    return Err("tap-permanent cost must select at least one permanent".into());
                }
                Cost::Composite(ref costs) if costs.is_empty() => {
                    return Err("composite cost cannot be empty".into());
                }
                Cost::TapPermanents { .. }
                    if !matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated) =>
                {
                    return Err("non-activated abilities cannot have activation costs".into());
                }
                Cost::TapSource
                    if !matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated) =>
                {
                    return Err("non-activated abilities cannot have activation costs".into());
                }
                _ => {}
            }
            if ability.effects.is_empty() {
                return Err("ability must have at least one effect".into());
            }
        }
        Ok(())
    }
}
