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
    /// The card's second set of characteristics, if it has two (`OtherFace`). The definition's
    /// own fields are the characteristics the card has everywhere except where that other face
    /// was chosen: the front face of a modal double-faced card (CR 712.8a), or the adventurer
    /// card's normal characteristics (CR 715.4). `None` for every one-faced card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_face: Option<Box<OtherFace>>,
}

/// The second face of a two-faced card, extracted from XMage's multi-face card classes. The
/// face is a complete one-faced `CardDefinition` (its own `other_face` is `None`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OtherFace {
    /// The back face of a modal double-faced card (CR 712; XMage `ModalDoubleFacedCard`'s
    /// right half). Its owner chooses which face to play or cast (CR 712.12); only the chosen
    /// face's characteristics exist on the stack and battlefield (CR 712.8d-e), and the card
    /// has only its front face's characteristics in every other zone (CR 712.8a). Only
    /// modal double-faced cards with two land faces are supported (`GameState::play_land_face`).
    ModalBack(CardDefinition),
    /// The adventure of an adventurer card (CR 715; XMage `AdventureCard.getSpellCard()`, an
    /// `AdventureSpellCard` with subtype Adventure). Cast from hand as the adventure
    /// (`GameState::cast_adventure`), the spell has only the adventure's characteristics; as it
    /// resolves it is exiled instead of put into the graveyard, and its owner may later cast
    /// the card (not the adventure) from exile (CR 715.4).
    Adventure(CardDefinition),
    /// The back face of a transforming double-faced card (CR 712; XMage
    /// `TransformingDoubleFacedCard`'s right half), with its color indicator (CR 204: the back
    /// face has no mana cost). The card is always cast or played as its front face; only the
    /// front face exists on the stack and battlefield until it transforms. Transforming is not
    /// modeled (`Effect::TransformSource` fails closed), so the back face never exists on the
    /// battlefield. Only valid in Etali, Primal Conqueror's exact shape (`is_etali_card`).
    TransformBack {
        face: CardDefinition,
        color_indicator: Vec<Color>,
    },
}

/// Which face of a modal double-faced card is chosen as it is played (CR 712.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardFace {
    Front,
    Back,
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
    /// `{X}` in a spell's mana cost (CR 107.3): the caster announces X as the spell is cast
    /// (`engine::GameState::cast_spell_with_x`) and it is 0 everywhere else (CR 202.3e, 107.3b),
    /// so it adds 0 to mana value off the stack. Only valid as the single `{X}` of an X spell's
    /// printed cost (`is_x_spell`); never in an activation or optional cost.
    X,
    /// Phyrexian green `{G/P}` (CR 107.4f): payable with {G} or 2 life. Mana value 1, green.
    /// Paying it is not modeled: any cost containing it fails closed
    /// (`EngineError::UnsupportedPhyrexianMana`). Only valid in Etali, Primal Conqueror's
    /// transform cost (`is_etali_transform_ability`).
    PhyrexianGreen,
    /// Hybrid green-white `{G/W}` (CR 107.4e): payable with {G} or {W}. Mana value 1; the
    /// card is both green and white (CR 202.2d) and it counts toward devotion to each (CR
    /// 700.5). Only valid in a card's printed mana cost (validated): never in an activation,
    /// optional, or additional cost, nor as mana an effect adds.
    HybridGreenWhite,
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
    /// An intervening-if clause (CR 603.4, XMage `withInterveningIf`): the ability triggers
    /// only if the condition holds when the event occurs, and does nothing if it no longer
    /// holds on resolution. Hints attached to an effect's optional-cost prompt
    /// (`withChooseHint`) are never represented here.
    pub condition: Option<Condition>,
    /// Whose beginning-of-step/phase event triggers the ability. `Controller` is XMage's
    /// default `TargetController.YOU` ("your upkeep"); `EachPlayer` is
    /// `TargetController.EACH_PLAYER` ("each player's precombat main phase"). Events that are
    /// not a beginning of a step or phase are always `Controller` (validated).
    #[serde(default)]
    pub scope: TriggerScope,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerScope {
    #[default]
    Controller,
    EachPlayer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerEvent {
    EntersBattlefield,
    Dies,
    Upkeep,
    Draw,
    BeginningOfCombat,
    BeginningOfFirstMain,
    Attacks,
    DealsCombatDamageToPlayer,
    LandPlayed,
    PermanentTapped,
    PermanentTappedForMana,
    SpellCast,
    AbilityActivated,
    /// "Whenever a creature with power `minimum_power` or greater you control enters" (XMage
    /// `EntersBattlefieldAllTriggeredAbility` with a controlled-creature power filter, Garruk's
    /// Uprising). Triggers once per qualifying creature that enters under the source's
    /// controller's control, including creatures entering simultaneously with the source; power
    /// is read from the creature's characteristics right after it enters. Validated to an
    /// unconditional, controller-scoped, untargeted, cost-free trigger whose single effect is
    /// `DrawCards`.
    ControlledCreatureEnters {
        minimum_power: u8,
    },
    /// "Whenever one or more creatures an opponent controls attack you and aren't blocked"
    /// (Coveted Jewel's card-local `CovetedJewelTriggeredAbility` at the pinned XMage
    /// commit). Checked once per declare-blockers step, after blockers are declared (XMage
    /// listens for `DECLARE_BLOCKERS_STEP`): it triggers once (no matter how many creatures)
    /// if at least one attacking creature on the battlefield is controlled by an opponent of
    /// the source's controller, attacks that controller (not a planeswalker), and is not
    /// blocked. "That player" is the event's player, the active (attacking) player, who stays
    /// the active player until the ability resolves in the same step. Validated to exactly
    /// Coveted Jewel's shape (`is_attack_steal_trigger`).
    OpponentCreaturesAttackYouUnblocked,
    /// "Whenever enchanted land is tapped for mana" (XMage `EnchantedTappedTriggeredManaAbility`,
    /// a `TriggeredManaAbility`): the permanent the source Aura is attached to is tapped to pay
    /// the `{T}` cost of one of its mana abilities, by whoever controls it. The ability is a
    /// mana ability (CR 605.1b): it does not use the stack and resolves immediately after the
    /// triggering mana ability. Only valid in Wild Growth's shape (`is_wild_growth_card`).
    EnchantedPermanentTappedForMana,
    /// "Whenever an opponent plays a land" (Burgeoning's card-local
    /// `BurgeoningTriggeredAbility` at the pinned XMage commit: `LAND_PLAYED`, triggering if the
    /// played land's permanent exists and its controller is an opponent of the source's
    /// controller). Only playing a land (CR 305.1, the special action) is this event; a land
    /// put onto the battlefield by an effect is not played. Only valid in Burgeoning's shape
    /// (`is_burgeoning_trigger`).
    OpponentPlaysLand,
    /// "Whenever you attack" (XMage `AttacksWithCreaturesTriggeredAbility(effect, 1)`,
    /// `DECLARED_ATTACKERS`): the source's controller is the attacking player and declared at
    /// least one attacking creature. Triggers once per combat, no matter how many creatures
    /// attack. Only valid in Cosmic Cube's, Tyrranax Rex's, and Warren Warleader's shapes
    /// (`is_cosmic_cube_card`, `is_tyrranax_rex_card`, `is_warren_warleader_card`).
    YouAttack,
    /// Ward's trigger (XMage `WardAbility`, `TARGETED`): the source permanent becomes the
    /// target of a spell or ability an opponent of its controller controls. Only valid in
    /// Cosmic Cube's shape (`is_cosmic_cube_card`).
    BecomesTargetOfOpponentObject,
    /// "Whenever you activate an ability, if it isn't a mana ability" (XMage
    /// `ActivateAbilityTriggeredAbility` with `FilterActivatedOrTriggeredAbility` +
    /// `NotManaAbilityPredicate`, `ACTIVATED_ABILITY`): the source's controller activated a
    /// non-mana activated ability (from any zone) and it was put on the stack. Only valid in
    /// Rings of Brighthearth's shape (`is_rings_of_brighthearth_card`).
    YouActivateNonManaAbility,
    /// "Whenever you tap a permanent for {C}" (Forsaken Monument's card-local
    /// `ForsakenMonumentTriggeredManaAbility`, a `TriggeredManaAbility` on `TAPPED_FOR_MANA`):
    /// a mana ability with a {T} cost of a permanent was activated by the source's controller
    /// and produced at least one colorless mana (`getMana().getColorless() > 0`), once per
    /// activation however much {C} it made. The trigger is a mana ability (CR 605.1b): it does
    /// not use the stack and resolves immediately after the triggering mana ability. Only valid
    /// in Forsaken Monument's shape (`is_forsaken_monument_card`).
    YouTapPermanentForColorlessMana,
    /// "Whenever you cast a colorless spell" (XMage `SpellCastControllerTriggeredAbility` with
    /// a colorless `FilterSpell`, not optional): a spell with no color that the source's
    /// controller cast goes on the stack above it. Only valid in Forsaken Monument's shape.
    YouCastColorlessSpell,
    /// "Whenever this or another creature with power `minimum_power` or greater you control
    /// enters" (XMage `EntersBattlefieldThisOrAnotherTriggeredAbility(effect,
    /// FilterControlledCreaturePermanent + PowerPredicate(OR_GREATER, N), false, false)`, whose
    /// `FilterPermanentThisOrAnother` matches the source itself unconditionally and any other
    /// permanent through the controlled-creature power filter): triggers once when the source
    /// itself enters (whatever its power), and once per other creature entering under the
    /// source's controller's control whose power right after it entered is at least N. Only
    /// valid in Vaultborn Tyrant's shape (`is_vaultborn_tyrant_card`).
    ThisOrAnotherControlledCreatureEnters {
        minimum_power: u8,
    },
    /// "Whenever this or another Rabbit you control enters" (Harvestrite Host: XMage
    /// `EntersBattlefieldThisOrAnotherTriggeredAbility(effect, new FilterPermanent(SubType.RABBIT,
    /// "Rabbit"), false, true)`): triggers once when the source itself enters, and once per other
    /// permanent entering under the source's controller's control whose subtypes right after it
    /// entered include Rabbit. Only valid in Harvestrite Host's shape
    /// (`is_harvestrite_host_card`).
    ThisOrAnotherControlledRabbitEnters,
    /// "Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter"
    /// (Valley Questcaller: XMage `EntersBattlefieldOneOrMoreTriggeredAbility(effect, filter,
    /// TargetController.YOU)`, a zone-change batch trigger): triggers once per batch of
    /// permanents that entered together (while one stack object resolved, or one action) if
    /// at least one of them is another permanent the source's controller controls whose
    /// subtypes include Rabbit, Bat, Bird, or Mouse. Only valid in Valley Questcaller's shape
    /// (`is_valley_questcaller_card`).
    OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter,
    /// "Whenever equipped creature dies" (Skullclamp: XMage `DiesAttachedTriggeredAbility(
    /// effect, "equipped creature")`): triggers when the creature (card or token) the source
    /// Equipment was attached to goes from the battlefield to a graveyard while the Equipment
    /// stays on the battlefield with its abilities; the trigger is controlled by the
    /// Equipment's controller. Only valid in Skullclamp's shape (`is_skullclamp_card`).
    EquippedCreatureDies,
    /// "Whenever one or more tokens you control enter, ... This ability triggers only once each
    /// turn." (XMage `EntersBattlefieldOneOrMoreTriggeredAbility(effect,
    /// FILTER_PERMANENT_TOKENS, TargetController.YOU).setTriggersLimitEachTurn(1)`): once per
    /// batch of permanents entering at the same time, if any of them is a token its controller
    /// controls right after entering, and at most once each turn per source object. Only valid
    /// in Caretaker's Talent's shape (`is_caretakers_talent_card`).
    OneOrMoreControlledTokensEnterOncePerTurn,
    /// "When this Class becomes level N" (XMage `BecomesClassLevelTriggeredAbility(effect, N)`):
    /// the source Class's level-up ability resolved, making it level N. Only valid in
    /// Caretaker's Talent's shape (`is_caretakers_talent_card`).
    SourceBecomesClassLevel(u8),
    /// A Saga's chapter ability (CR 714.2b, XMage `ChapterTriggeredAbility`): triggers when
    /// lore counters are put on the source and their number goes from below `chapter` to
    /// `chapter` or more. Only valid in Urza's Saga's shape (`is_urzas_saga_card`).
    SagaChapter {
        chapter: u8,
    },
    /// "Whenever a creature you control enters" (XMage `EntersBattlefieldControlledTriggeredAbility(
    /// Zone.BATTLEFIELD, effect, StaticFilters.FILTER_PERMANENT_A_CREATURE, false)`): triggers
    /// once per creature that enters under the source's controller's control (including
    /// creatures entering simultaneously with the source, CR 603.6a), whatever its power; the
    /// entering permanent's card types are read right after it entered. Only valid in Impact
    /// Tremors' shape (`is_impact_tremors_card`).
    CreatureEntersUnderYourControl,
    /// "Whenever a nontoken creature you control enters" (The Great Henge: XMage
    /// `EntersBattlefieldControlledTriggeredAbility(Zone.BATTLEFIELD, effect,
    /// StaticFilters.FILTER_CREATURE_NON_TOKEN, false, SetTargetPointer.PERMANENT)`): triggers
    /// once per nontoken creature that enters under the source's controller's control
    /// (including creatures entering simultaneously with the source, CR 603.6a); the entering
    /// permanent's card types are read right after it entered, and the trigger refers to that
    /// permanent (`Effect::PutPlusOneCounterOnEnteredPermanent`). Only valid in The Great
    /// Henge's shape (`is_the_great_henge_card`).
    NontokenCreatureEntersUnderYourControl,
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
    /// The `Land` entry of `card_types` admits only nonbasic lands, while every other listed
    /// card type still admits any object of that type (XMage `Predicates.or(ARTIFACT,
    /// ENCHANTMENT, Predicates.and(Predicates.not(BASIC), LAND))`, Boseiju, Who Endures): a
    /// basic land that is also an artifact still matches as an artifact. Requires `Land` in
    /// `card_types` and no `basic` restriction; only valid in `boseiju_channel_target`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub land_alternative_nonbasic: bool,
    /// The object must currently have this keyword (XMage `AbilityPredicate(<Keyword>Ability
    /// .class)`, e.g. `StaticFilters.FILTER_CREATURE_FLYING`), read from a registered
    /// battlefield permanent's characteristics under every continuous effect (granted keywords
    /// included). Any other object, and every non-targeting use of the filter, fails closed.
    /// Only valid in `creature_with_flying_target`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword: Option<Keyword>,
    /// The object must currently be in combat (XMage `TargetAttackingOrBlockingCreature`:
    /// `AttackingPredicate` or `BlockingPredicate`): a registered battlefield permanent in the
    /// engine's attacking or recorded blocking creatures while the combat phase lasts. Any
    /// other object, and every non-targeting use of the filter, fails closed. Only valid in
    /// `attacking_or_blocking_creature_target` (Eiganjo, Seat of the Empire).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<CombatStatus>,
}

/// A combat-status target predicate (`ObjectFilter::combat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatStatus {
    /// Attacking or blocking.
    AttackingOrBlocking,
}

fn is_false(value: &bool) -> bool {
    !*value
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
    /// "Discard this card" (XMage `DiscardSourceCost`): the source card is discarded from its
    /// controller's hand as a cost, so the ability can only be activated from the hand.
    /// Only valid in Boseiju's channel shape (`is_boseiju_channel_ability`).
    DiscardSource,
    /// A mana cost whose generic part costs {1} less for each legendary creature the
    /// activating player controls (XMage `LegendaryCreatureCostAdjuster`: `CardUtil.reduceCost`
    /// by the count of `FilterControlledCreaturePermanent` + legendary, read from the current
    /// battlefield as the cost is determined), never below {0}; colored symbols are never
    /// reduced. Only valid in Boseiju's channel shape.
    ManaReducedPerLegendaryCreature(Vec<ManaSymbol>),
    TapPermanents {
        count: usize,
        filter: PermanentFilter,
    },
    SacrificeTarget {
        filter: PermanentFilter,
    },
    /// "Untap N tapped creatures you control" (XMage `UntapTargetCost(new
    /// TargetControlledPermanent(N, filter))` with the filter "tapped creature you control",
    /// `TappedPredicate.TAPPED`): the activating player chooses exactly `count` distinct tapped
    /// creatures they control as the cost is paid (the choice does not target) and untaps
    /// them. Only valid in Halo Fountain (`is_halo_fountain_card`).
    UntapTappedCreatures {
        count: usize,
    },
    /// Crew N's cost (CR 702.122a, XMage `CrewCost`): "Tap any number of other untapped
    /// creatures you control with total power N or greater." The activating player chooses the
    /// creatures (summoning sickness doesn't matter: this is not a {T} cost of theirs); each
    /// must be another untapped creature they control, and the chosen creatures' current
    /// power must total at least N. Only valid in Mole Module's crew ability
    /// (`is_mole_module_card`).
    CrewPower(u8),
    /// "Exile this card from your graveyard" (XMage `ExileSourceFromGraveCost`): the source
    /// card is exiled from its owner's graveyard as a cost, so the ability can only be
    /// activated from the graveyard. Only valid in Fanatic of Rhonas's eternalize ability
    /// (`is_fanatic_of_rhonas_eternalize`).
    ExileSourceFromGraveyard,
    /// A loyalty cost (CR 606.4, XMage `LoyaltyAbility` / `PayLoyaltyCost`): `+N` puts N
    /// loyalty counters on the source planeswalker, `-N` removes N (it can't be paid with fewer
    /// than N), `0` changes nothing. An ability with this cost is a loyalty ability: it can be
    /// activated only by the source's controller, any time they could cast a sorcery, and only
    /// if no loyalty ability of that permanent has been activated this turn (CR 606.3). Only
    /// valid in a supported planeswalker's exact shape (`is_planeswalker_card`).
    Loyalty(i8),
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
    /// The trigger source is tapped (Mana Vault's draw trigger) or untapped
    /// (Blinkmoth Urn's first-main trigger).
    SourceTapped(bool),
    /// You control a creature with at least this much power (Ferocious).
    ControlsCreatureWithPowerAtLeast(u8),
    /// You control at least this many artifacts (Metalcraft: XMage `MetalcraftCondition`,
    /// `containsControlled(artifact filter, source, game, 3)`), counted from the battlefield
    /// at check time over every permanent you control whose current card types include
    /// artifact (tokens and animated artifacts included; the source itself counts only if
    /// it is an artifact). Validated to exactly two shapes (Inventors' Fair): the
    /// intervening-if of a controller-scoped upkeep life-gain trigger, and the activation
    /// restriction of a `{N}, {T}, sacrifice this` search-for-an-artifact-to-hand ability.
    ControlsArtifactsAtLeast(u8),
    ManaValueAtLeast(u8),
    XAtLeast(u8),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    Not(Box<Condition>),
    /// "Activate only as a sorcery" (CR 602.5d, XMage `TimingRule.SORCERY`): the activating
    /// player is the active player, it is a main phase, and the stack is empty. Only valid as
    /// the activation condition of Aggravated Assault's shape (`is_aggravated_assault_ability`).
    SorcerySpeed,
    /// "If it's not a token" (XMage `SourceMatchesFilterCondition(FilterPermanent +
    /// TokenPredicate.FALSE)`, read from the source permanent or its last known information):
    /// the trigger source was not a token. Only valid as the intervening-if of Vaultborn
    /// Tyrant's dies trigger (`is_vaultborn_tyrant_dies_trigger`).
    SourceIsNotToken,
    /// "If it was a creature" (Enduring Glimmer, XMage `EnduringGlimmerTriggeredAbility.
    /// checkInterveningIfClause`: the permanent that left the battlefield `isCreature`): the
    /// died source's last known information had the creature type. Only valid as the
    /// intervening-if of Enduring Vitality's dies trigger (`is_enduring_vitality_card`).
    SourceWasCreature,
    /// "If you cast it" (XMage `CastFromEverywhereSourceCondition`): the source permanent
    /// entered the battlefield as a resolving spell (from any zone it was cast from), and it
    /// is still that object. Only valid as the intervening-if of The One Ring's ETB trigger
    /// (`is_one_ring_protection_trigger`).
    SourceWasCast,
    /// "If its offspring cost was paid" (XMage `OffspringCondition`: the source's spell carried
    /// the offspring cost tag): the source permanent entered from a resolving spell whose
    /// offspring cost was paid, and it is still that object. Paying a cost is a past event, so
    /// once true as the trigger is queued it stays true on resolution. Only valid as the
    /// intervening-if of Warren Warleader's offspring trigger (`is_warren_warleader_card`).
    OffspringPaid,
    /// "Level N" activation restriction of a Class's level-up ability (XMage
    /// `ClassLevelAbility(N, cost)`: activatable only if the Class is level N-1, CR 716.2a): the
    /// source permanent's current class level is exactly this value. A Class is level 1 unless
    /// a level-up ability resolved for that object (CR 716.3). Only valid in Caretaker's
    /// Talent's shape (`is_caretakers_talent_card`).
    ClassLevelIs(u8),
    /// "If an opponent controls more lands than you" (XMage `OpponentControlsMoreCondition(
    /// StaticFilters.FILTER_LANDS)`): some opponent of the controller controls more permanents
    /// whose current card types include land than the controller does, counted at check time.
    /// Only valid in Claim Jumper's ETB trigger (`is_claim_jumper_trigger`).
    OpponentControlsMoreLands,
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
    UntapTarget,
    /// Untap this source (Mana Vault's upkeep trigger, if you pay).
    UntapSource,
    /// A `DoIfCostPaid` effect performs its inner effect only if its
    /// controller pays the cost; if they cannot or decline, nothing happens.
    DoIfCostPaid {
        cost: Cost,
        effect: Box<Effect>,
    },
    /// The source never untaps during its controller's untap step.
    DoesNotUntapDuringControllersUntapStep,
    DestroyAll {
        filter: PermanentFilter,
        no_regen: bool,
    },
    /// "Then if <condition>, repeat this process once." (Claim Jumper: XMage
    /// `ConditionalOneShotEffect(SearchLibraryPutInPlayEffect(target, true, false, true),
    /// condition)`): if the ability's preceding `SearchLibraryPut` was not declined (an optional
    /// search declined, or the whole optional trigger declined, does nothing more) and
    /// `condition` holds now, perform that same search again, which may itself be declined.
    /// The repeat is answered by the next queued search choice
    /// (`GameState::resolve_top_with_search_choices`), or by first-legal when the whole
    /// resolution is first-legal. Only valid in Claim Jumper's ETB trigger.
    RepeatPreviousSearchIf {
        condition: Condition,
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
    PutFromHandOntoBattlefield {
        filter: SearchLibraryFilter,
        /// The controller may put fewer than `maximum` cards, including none. A
        /// non-optional put must put as many eligible cards as it can, up to `maximum`.
        optional: bool,
        tapped: bool,
        /// Maximum number of cards to put. `Some(1)` is the standard
        /// single-card effect; `None` is unbounded: with `optional`, "any number"
        /// (Ghalta, a zero-minimum choice); without it, every eligible card.
        maximum: Option<usize>,
    },
    SearchLibraryPutInHand {
        filter: SearchLibraryFilter,
        reveal: bool,
    },
    ReturnFromGraveyardToHandTarget,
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
    /// `player` adds one `mana` for each permanent they control that has any of
    /// `card_types`, counted on resolution (Blinkmoth Urn: the active player adds {C} for
    /// each artifact they control). The same player both counts and receives the mana; only
    /// `Controller` and `ActivePlayer` are valid, and only as the single effect of an
    /// untargeted triggered ability (it uses the stack; it is not a mana ability).
    AddManaForEachControlledPermanent {
        mana: ManaSymbol,
        player: AffectedPlayer,
        card_types: Vec<CardType>,
    },
    ChangeLife {
        player: AffectedPlayer,
        amount: i16,
    },
    DealDamage {
        player: AffectedPlayer,
        amount: u16,
    },
    DealDamageToTarget {
        amount: u16,
    },
    DrawCards {
        amount: u8,
    },
    /// `player` draws `amount` cards (XMage `DrawCardTargetEffect` whose target pointer is a
    /// fixed player). A player who has left the game draws nothing. Only valid inside Coveted
    /// Jewel's attack trigger (`is_attack_steal_trigger`), where `player` is the active
    /// (attacking) player.
    PlayerDrawsCards {
        player: AffectedPlayer,
        amount: u8,
    },
    /// `player` gains control of this source indefinitely (XMage
    /// `TargetPlayerGainControlSourceEffect`: a `GainControlTargetEffect(Duration.Custom)`
    /// fixed to the source permanent). Does nothing if the source is no longer the same
    /// object on the battlefield (`getSourcePermanentIfItStillExists`) or `player` has left
    /// the game. Only valid inside Coveted Jewel's attack trigger.
    GainControlOfSource {
        player: AffectedPlayer,
    },
    /// "Choose one —" (XMage `Ability.addMode`): exactly one mode is chosen as the ability is
    /// put on the stack (CR 700.2a), together with that mode's targets; a mode whose targets
    /// can't be chosen can't be chosen. Only the chosen mode's effects resolve, and only its
    /// targets are rechecked (CR 608.2b). Validated to exactly The Mightstone and Weakstone's
    /// ETB shape (`is_modal_draw_or_boost_trigger`): mode 1 draws N, mode 2 gives target
    /// creature +X/+Y until end of turn.
    Modal {
        modes: Vec<AbilityMode>,
    },
    /// Target creature gets `power`/`toughness` until end of turn (XMage
    /// `BoostTargetEffect(power, toughness)`, `Duration.EndOfTurn`, layer 7c). A creature whose
    /// toughness becomes 0 or less is put into its owner's graveyard as a state-based action
    /// (CR 704.5f; indestructible doesn't prevent it). Only valid inside the second mode of a
    /// `Modal` ETB (`is_modal_draw_or_boost_trigger`).
    BoostTarget {
        power: i32,
        toughness: i32,
        duration: Duration,
    },
    /// Add `amount` `mana` that can be spent only as `restriction` allows (XMage
    /// `ConditionalColorlessManaAbility(amount, PowerstoneToken.makeBuilder())`: "{T}: Add
    /// {C}{C}. This mana can't be spent to cast nonartifact spells."). It sits in a separate
    /// restricted part of the pool, empties with the pool, and may pay any cost except a
    /// nonartifact spell's. Validated to the single effect of a `{T}` mana ability with
    /// colorless mana.
    AddRestrictedMana {
        mana: ManaSymbol,
        amount: u8,
        restriction: ManaRestriction,
    },
    /// Add `amount` mana of one color (chosen as the mana ability resolves) that can be spent
    /// only to cast a spell `condition` allows (XMage `ConditionalAnyColorManaAbility(new
    /// TapSourceCost(), amount, <card-local ConditionalManaBuilder>, true)`). With
    /// `spell_cant_be_countered`, a spell cast with any of this mana can't be countered (the
    /// card's watcher + `ContinuousRuleModifyingEffect` stopping `COUNTER`). It sits in a
    /// separate conditional part of the pool, empties with the pool, and never pays an
    /// activation cost. Only valid in Delighted Halfling's and Cavern of Souls' shapes
    /// (`is_conditional_mana_card`).
    AddConditionalManaAnyColor {
        amount: u8,
        condition: SpellManaCondition,
        spell_cant_be_countered: bool,
    },
    /// "Choose a color. Add an amount of mana of that color equal to `count`." (Nykthos's
    /// `NykthosDynamicManaEffect`, Three Tree City's `ThreeTreeCityManaEffect`). The color is
    /// the mana choice; a count of zero adds nothing. Only valid in Nykthos's and Three Tree
    /// City's shapes (`is_conditional_mana_card`).
    AddChosenColorManaPerCount {
        count: ChosenColorManaCount,
    },
    AddCountersToSource {
        counter: CounterType,
        amount: u8,
    },
    GrantKeywordToSource {
        keyword: Keyword,
        duration: Duration,
    },
    GainAbilityTarget {
        keyword: Keyword,
        duration: Duration,
    },
    /// "Creatures [you control] have <keyword>" (XMage `GainAbilityControlledEffect` /
    /// `GainAbilityAllEffect` with `Duration.WhileOnBattlefield`): a static grant to every
    /// creature whose controller matches `controller` relative to the source's controller,
    /// for as long as the source is on the battlefield with its abilities. Validated to a
    /// single-effect, unconditional, targetless static ability with no cost.
    GrantKeywordToCreatures {
        keyword: Keyword,
        controller: ControllerPredicate,
    },
    /// "Lands you control have '<ability>'" (XMage `GainAbilityControlledEffect(<ability>,
    /// Duration.WhileOnBattlefield, StaticFilters.FILTER_LANDS)`, Bootleggers' Stash): a
    /// layer-6 static grant of an activated ability to every land permanent controlled by the
    /// source's controller, for as long as the source is on the battlefield with its
    /// abilities. The granted ability's source is the land (it taps the land). Validated to a
    /// single-effect static ability whose granted ability is exactly `{T}: Create a Treasure
    /// token` (`is_land_treasure_ability`).
    GrantAbilityToControlledLands {
        ability: Box<Ability>,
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
    /// "Create `amount` <token>" (XMage `CreateTokenEffect(new <Token>())`, amount 1): the
    /// ability's controller creates the tokens on resolution; they enter under that player's
    /// control, who also owns them (CR 111.2), untapped and summoning sick. A token that leaves
    /// the battlefield ceases to exist (CR 111.7, 704.5d) and is never a card in any other
    /// zone. Validated to exactly one shape: the single effect of an untargeted,
    /// unconditional activated ability whose cost is `{mana}, {T}, <one additional cost>`
    /// (Trading Post's Goat, Hammer of Purphoros's Golem), creating one creature token; or the
    /// single effect of Urza's Saga's chapter II grant (`urzas_saga_construct_ability`, `{2},
    /// {T}`), creating XMage's Construct (`TokenDefinition::karn_construct`).
    CreateToken {
        token: TokenDefinition,
        amount: u8,
    },
    /// "Create X <token>" (XMage `CreateTokenEffect(new <Token>(), GetXValue.instance)`): the
    /// resolving spell's controller creates as many of the token as the X announced on cast
    /// (none for X = 0), each entering under their control and owned by them (CR 111.2).
    /// Only valid as the first effect of the X-token spell shape (`is_x_token_spell`).
    CreateTokensByX {
        token: TokenDefinition,
    },
    /// "Create a number of <token> equal to the number of other creatures you control named
    /// <name>" (XMage `CreateTokenEffect(new <Token>(), new PermanentsOnBattlefieldCount(filter))`
    /// with `FilterControlledCreaturePermanent` + `AnotherPredicate` + `NamePredicate(name)`):
    /// counted once on resolution among the battlefield creatures the ability's controller
    /// controls, excluding the source permanent itself; the controller creates that many
    /// tokens (none for zero). Only valid as the single effect of an ETB trigger
    /// (`is_etb_named_count_token_trigger`).
    CreateTokensPerOtherControlledCreatureNamed {
        token: TokenDefinition,
        name: String,
    },
    /// "Creatures you control get +X/+X until end of turn, where X is the number of creatures
    /// you control" (XMage `BoostControlledEffect(CreaturesYouControlCount.PLURAL, ..PLURAL,
    /// Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_CREATURES, false)`): on resolution
    /// X is counted and the affected creatures are fixed (`init` with `affectedObjectsSet`,
    /// CR 608.2h / 611.2c). Only valid in the Craterhoof trigger
    /// (`is_controlled_creatures_overrun_trigger`).
    BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn,
    /// "You win the game" (XMage `WinGameSourceControllerEffect`, `Player.won`): every other
    /// player loses (CR 104.2b, 800.4); nothing happens if the controller has already lost.
    /// Only valid in Halo Fountain's third ability (`is_halo_fountain_card`).
    WinGame,
    /// Destroy the single target permanent (XMage `DestroyTargetEffect()`, CR 701.8): it moves
    /// to its owner's graveyard unless it is indestructible (regeneration is not represented).
    /// A commander target fails closed (its command-zone replacement is not modeled). Only
    /// valid in Beast Within's spell (`is_destroy_and_beast_spell`), Abrade's second mode
    /// (`is_modal_damage_or_destroy_artifact_spell`), Krosan Grip, Boseiju, Who Endures'
    /// channel (`is_boseiju_channel_ability`), and Vandalblast's normal spell ability
    /// (`is_vandalblast_spell`).
    DestroyTarget,
    /// "You may destroy target <permanent>" (Aura Shards: the trigger's XMage `optional` flag
    /// with `DestroyTargetEffect()`): the target is chosen as the trigger is put on the stack;
    /// as it resolves, if the target is still legal, the controller chooses whether to destroy
    /// it (`GameState::resolve_top_with_cost_choice`; no answer fails closed). Only valid in
    /// Aura Shards' trigger (`is_aura_shards_trigger`).
    MayDestroyTarget,
    /// "Then draw `amount` cards if this is the `times`th time this ability has resolved this
    /// turn" (XMage `IfAbilityHasResolvedXTimesEffect(times, DrawCardSourceControllerEffect)`
    /// with `AbilityResolvedWatcher`): the source object's resolutions of this ability this turn
    /// are counted as it starts resolving (after the target recheck: a fizzled one does not
    /// count; a new object starts over; the count resets at end of turn), and the controller
    /// draws only on exactly the `times`th. Only valid in Harvestrite Host's trigger.
    DrawCardsIfAbilityResolvedTimesThisTurn {
        times: u8,
        amount: u8,
    },
    /// "Its controller creates <token>" (XMage `CreateTokenControllerTargetEffect(token)`):
    /// the controller of the single target permanent creates `amount` tokens, read from the
    /// permanent if it is still on the battlefield, otherwise from its last known information
    /// (`getControllerOfFirstTargetOrLKI`). Only valid as Beast Within's second effect.
    CreateTokenForTargetController {
        token: TokenDefinition,
        amount: u8,
    },
    /// "The owner of target permanent shuffles it into their library" (Chaos Warp's card-local
    /// `ChaosWarpShuffleIntoLibraryEffect`): the permanent moves to the top of its owner's
    /// library (a token ceases to exist there, CR 111.7), then that library is shuffled with
    /// the shared deterministic RNG. A commander target fails closed. Only valid as Chaos
    /// Warp's first effect (`is_chaos_warp_spell`).
    ShuffleTargetIntoOwnersLibrary,
    /// "…then reveals the top card of their library. If it's a permanent card, they put it
    /// onto the battlefield." (Chaos Warp's `ChaosWarpRevealEffect`): the target's owner, from
    /// last known information, reveals the top card of their library (nothing if it is
    /// empty); a permanent card (`FilterPermanentCard`: not an instant or sorcery) is put onto
    /// the battlefield under that owner's control, untapped, through the shared entry path.
    /// Only valid as Chaos Warp's second effect.
    OwnerRevealsTopPermanentOntoBattlefield,
    /// "Search your library and/or graveyard for a <card_types> card with mana value X or less
    /// and put it onto the battlefield. If you search your library this way, shuffle." (XMage
    /// `SearchLibraryGraveyardWithLessMVPutIntoPlay(filter)`): on resolution the controller
    /// may search their library (then it is shuffled, whether or not a card was found); only
    /// if no card was found that way may they choose a card from their graveyard. The card
    /// (mana value counting `{X}` as 0) is revealed and put onto the battlefield under the
    /// controller's control through the shared entry path. Only valid as Finale of
    /// Devastation's first effect (`is_finale_of_devastation_spell`).
    SearchLibraryOrGraveyardPutWithManaValueAtMostX {
        card_types: Vec<CardType>,
    },
    /// "Search your library for a <card_types> card with mana value X or less, put it onto the
    /// battlefield, then shuffle." (XMage `SearchLibraryWithLessCMCPutInPlayEffect(filter)`):
    /// on resolution the controller searches their library (finding nothing is legal), puts
    /// the chosen card (mana value counting `{X}` as 0) onto the battlefield under their
    /// control through the shared entry path, then shuffles. Only valid as the single effect of
    /// Chord of Calling's spell (`is_chord_of_calling_spell`).
    SearchLibraryPutWithManaValueAtMostX {
        card_types: Vec<CardType>,
    },
    /// "If X is `threshold` or more, <effects>": performs `effects` in order only if the
    /// resolving spell's announced X is at least `threshold`. Only valid inside the X-spell
    /// shapes (`is_x_spell`).
    IfXAtLeast {
        threshold: u16,
        effects: Vec<Effect>,
    },
    /// "Creatures you control get +X/+X until end of turn" (XMage `BoostControlledEffect(x, x,
    /// Duration.EndOfTurn)`): the affected creatures are fixed on resolution (CR 611.2c), X is
    /// the resolving spell's. Only valid inside Finale of Devastation's `IfXAtLeast`.
    BoostControlledCreaturesByXUntilEndOfTurn,
    /// "Creatures you control get +`power`/+`toughness` until end of turn" (XMage
    /// `BoostControlledEffect(power, toughness, Duration.EndOfTurn,
    /// StaticFilters.FILTER_PERMANENT_CREATURES)`): the affected creatures are fixed on
    /// resolution (CR 611.2c). Only valid in Cabaretti Charm's second mode
    /// (`is_cabaretti_charm_spell`).
    BoostControlledCreaturesUntilEndOfTurn {
        power: i32,
        toughness: i32,
    },
    /// "<source> deals damage equal to the number of creatures you control to target creature
    /// or planeswalker" (XMage `DamageTargetEffect(CreaturesYouControlCount.PLURAL)`): the count
    /// is read on resolution (CR 608.2h), then dealt like `DealDamageToTarget`. Only valid in
    /// Cabaretti Charm's first mode (`is_cabaretti_charm_spell`).
    DealDamageToTargetPerControlledCreature,
    /// "Creatures you control gain <keyword> until end of turn" (XMage
    /// `GainAbilityControlledEffect(keyword, Duration.EndOfTurn, new FilterCreaturePermanent())`):
    /// the affected creatures are fixed on resolution (CR 611.2c). Only valid inside Finale of
    /// Devastation's `IfXAtLeast`, the X-token spell shape (`is_x_token_spell`), and the
    /// Craterhoof trigger (`is_controlled_creatures_overrun_trigger`).
    GainKeywordControlledCreaturesUntilEndOfTurn {
        keyword: Keyword,
    },
    /// "Deals X damage to each creature without <keyword>" (Subterranean Tremors' card-local
    /// effect: `permanent.damage(x, …, preventable = true)` to every active creature lacking
    /// `except_keyword`, including granted keywords). Damage from a red source to a creature
    /// with protection from red is prevented (CR 702.16e); X = 0 deals no damage. Lethal
    /// damage is checked as a state-based action after the whole spell resolves. Only valid
    /// as Subterranean Tremors' first effect (`is_subterranean_tremors_spell`).
    DamageEachCreatureX {
        except_keyword: Option<Keyword>,
    },
    /// "Permanents you control gain <keyword> until end of turn" (XMage `GainAbilityAllEffect(
    /// keyword, Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_PERMANENT, false)`): a
    /// layer 6 effect from a resolving spell, so the affected set is every permanent of any
    /// type the resolving spell's controller controls at that moment and never changes
    /// afterward (CR 611.2c): permanents entering later are not affected, permanents that
    /// change controller stay affected. Only valid as one of Heroic Intervention's two effects
    /// (`is_heroic_intervention_spell`).
    GrantKeywordToControlledPermanentsUntilEndOfTurn {
        keyword: Keyword,
    },
    /// Split second (CR 702.61), the static ability of a spell on the stack (XMage
    /// `SplitSecondAbility`, zone STACK): as long as the spell is on the stack, players can't
    /// cast spells or activate abilities that aren't mana abilities. Special actions (playing a
    /// land), mana abilities, and triggered abilities are unaffected. Only valid as the single
    /// effect of Krosan Grip's static ability (`is_split_second_ability`).
    SplitSecond,
    /// Convoke (CR 702.51, XMage `ConvokeAbility`): the static ability of a spell, letting its
    /// controller tap untapped creatures they control while paying its cost, each paying for
    /// {1} or one mana of that creature's color (`engine::GameState::pay_spell_cost`). Only
    /// valid as the single effect of a convoke static ability (`is_convoke_ability`) on an
    /// instant or sorcery (`CardDefinition::validate`).
    Convoke,
    /// "Look at the top `count` cards of your library. You may reveal a card matching
    /// `filter` from among them and put it into your hand. Put the rest on the bottom of your
    /// library in any order." (XMage `LookLibraryAndPickControllerEffect(count, 1, filter,
    /// PutCards.HAND, PutCards.BOTTOM_ANY)`): fewer cards are looked at if the library is
    /// shorter; the pick is optional and only offered if a looked-at card matches; the rest go
    /// to the bottom in the order chosen, the last chosen being bottommost. Only valid as the
    /// single effect of Commune with Dinosaurs (`is_commune_with_dinosaurs_spell`).
    LookAtTopCardsPickToHandRestToBottom {
        count: u8,
        filter: CardTypeOrSubtypeFilter,
    },
    /// "Untap all creatures you control" (XMage `UntapAllControllerEffect(
    /// FILTER_CONTROLLED_CREATURES)`, source included): on resolution every creature the
    /// ability's controller controls at that moment untaps; creatures entering or changing
    /// control afterward are unaffected. Only valid in Aggravated Assault's shape.
    UntapAllControlledCreatures,
    /// "Return all creature cards with mana value `maximum_mana_value` or less from your
    /// graveyard to the battlefield." (XMage `ReturnFromYourGraveyardToBattlefieldAllEffect(
    /// FilterCreatureCard + ManaValuePredicate(FEWER_THAN, maximum + 1))`): on resolution every
    /// such card in its controller's graveyard enters untapped under their control at once
    /// (`moveCards`), each through the shared entry path; their enters triggers trigger
    /// together after the spell resolves. Only valid as Raise the Past's single effect
    /// (`is_raise_the_past_spell`).
    ReturnCreatureCardsFromGraveyardToBattlefield {
        maximum_mana_value: u8,
    },
    /// "After this main phase, there is an additional combat phase followed by an additional
    /// main phase" (XMage `AddCombatAndMainPhaseEffect`). Does nothing unless it resolves in a
    /// main phase. XMage inserts the pair after the next postcombat main phase played (this
    /// one if it is postcombat, else the regular postcombat main): the phase-type sequence of
    /// the turn is the same as the rules' (CR 500.8, 505.1a: an additional main phase after
    /// combat is a postcombat main phase). Only valid in Aggravated Assault's shape.
    AdditionalCombatAndMainPhase,
    /// "That player may search their library for a land card with a basic land type, put it
    /// onto the battlefield, then shuffle." (XMage `SearchLibraryPutInPlayTargetControllerEffect(
    /// new TargetCardInLibrary(land with Plains/Island/Swamp/Mountain/Forest), false, ...)`):
    /// the controller of the single target, read from the permanent if it is still there or
    /// from last known information, chooses whether to search; if they do, they may find one
    /// such land card, which enters untapped under their control, then they shuffle. Declining
    /// skips the shuffle. Only valid as the second effect of Boseiju's channel shape.
    TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield,
    /// "Its controller may search their library for a basic land card, put that card onto
    /// the battlefield tapped, then shuffle." (XMage `SearchLibraryPutInPlayTargetController
    /// Effect(true)`: `FILTER_CARD_BASIC_LAND`, tapped): the controller of the single target,
    /// read before the earlier effect (the exile) moves it, chooses whether to search; if
    /// they do, they may find one basic land card, which enters tapped under their control,
    /// then they shuffle. Declining skips the shuffle. Only valid as the second effect of
    /// Path to Exile's shape (`is_exile_removal_spell`).
    TargetControllerMaySearchBasicLandOntoBattlefieldTapped,
    /// "Exile target creature." (XMage `ExileTargetEffect`): the single target permanent is
    /// exiled. Only valid as the first effect of Path to Exile's shape.
    ExileTarget,
    /// "Exile target creature. Its controller gains life equal to its power." (XMage
    /// `ExileAndGainLifeEqualPowerTargetEffect`): the target's power and controller are read
    /// from the permanent (or its last known information), it is exiled, then that player
    /// gains that much life (nothing if the power is 0 or less). Only valid as Swords to
    /// Plowshares' single effect.
    ExileTargetControllerGainsLifeEqualPower,
    /// "Enchant land" (XMage `EnchantAbility(new TargetLandPermanent())`): this Aura can only
    /// be attached to a land; it is put into its owner's graveyard as a state-based action if
    /// it is attached to an illegal object or to nothing (CR 303.4d, 704.5m). Only valid in
    /// Wild Growth's shape.
    EnchantLand,
    /// An Aura spell's resolution (XMage `AttachEffect(Outcome.AddAbility)` on the spell
    /// ability): the Aura enters the battlefield attached to its single target (CR 303.4f,
    /// 608.3a); if the target is illegal on resolution the spell does nothing and goes to the
    /// graveyard (CR 608.3b). Only valid in Wild Growth's shape.
    AttachToTarget,
    /// "Its controller adds an additional `mana`" (XMage `AddManaToManaPoolTargetControllerEffect`
    /// fixed to the controller of the enchanted permanent when the trigger is checked): adds
    /// `amount` `mana` to the pool of the player who controls the enchanted permanent. Only
    /// valid in Wild Growth's mana trigger.
    AddManaToEnchantedPermanentController {
        mana: ManaSymbol,
        amount: u8,
    },
    /// "Create `amount` <token>. They gain haste until end of turn." (Sokenzan, Crucible of
    /// Defiance's card-local `SokenzanCrucibleOfDefianceEffect`: `SpiritToken.putOntoBattlefield`
    /// then `GainAbilityTargetEffect(HasteAbility)` fixed to exactly the created tokens, until
    /// end of turn): the controller creates the tokens, which have haste until end of turn.
    /// Only valid as the single effect of Sokenzan's channel (`is_sokenzan_channel_ability`).
    CreateTokensWithHasteUntilEndOfTurn {
        token: TokenDefinition,
        amount: u8,
    },
    /// "Enchant Forest" (XMage `EnchantAbility(TargetPermanent(FilterPermanent(SubType.FOREST)))`):
    /// this Aura can only be attached to a permanent with the subtype Forest (a land with the
    /// Forest type, or any other permanent that has it); it is put into its owner's graveyard
    /// as a state-based action if attached to an illegal object or to nothing (CR 704.5m).
    /// Only valid in Utopia Sprawl's shape (`is_utopia_sprawl_card`).
    EnchantForest,
    /// "As this enters, choose a color." (XMage `AsEntersBattlefieldAbility(new
    /// ChooseColorEffect(Outcome.Detriment))`): a replacement-style choice made by the
    /// controller as the permanent enters; the color is remembered for that object only (a new
    /// object after any zone change chooses again). Only valid in Utopia Sprawl's shape.
    ChooseColorAsEnters,
    /// "Its controller adds `amount` mana of the chosen color" (Utopia Sprawl's card-local
    /// `UtopiaSprawlEffect`): adds `amount` mana of the color this permanent chose as it entered
    /// to the pool of the player who controls the enchanted permanent. Only valid in Utopia
    /// Sprawl's mana trigger.
    AddManaOfChosenColorToEnchantedPermanentController {
        amount: u8,
    },
    /// "This spell can't be countered." (XMage `CantBeCounteredSourceAbility`: a static ability
    /// that functions on the stack only; any attempt to counter this spell does nothing). Only
    /// valid in Tyrranax Rex's shape (`is_tyrranax_rex_card`).
    CantBeCounteredSource,
    /// "Each land is a <subtype> in addition to its other land types" (XMage
    /// `AddBasicLandTypeAllLandsEffect(subtype)`, layer 4, `Duration.WhileOnBattlefield`): while
    /// the source is on the battlefield with its abilities, every land permanent (any
    /// controller, the source included) has the subtype and the basic land type's intrinsic
    /// mana ability (CR 305.6: Forest, "{T}: Add {G}."), which XMage adds only if the land does
    /// not already have that exact ability (`containsRule`). Only `Subtype::Forest` is valid,
    /// as the single effect of Yavimaya, Cradle of Growth's static ability
    /// (`is_all_lands_forest_ability`).
    AllLandsHaveBasicLandType {
        subtype: Subtype,
    },
    /// "Destroy each <filter>" — an overloaded "destroy target" (XMage `OverloadAbility`'s
    /// `OverloadedEffect` wrapping `DestroyTargetEffect` with the spell's target made
    /// not-targeting): on resolution every battlefield permanent matching `filter` relative to
    /// the spell's controller is destroyed simultaneously, except indestructible ones.
    /// Nothing is targeted (CR 702.96b), so hexproof, shroud, and protection don't apply. A
    /// matching commander fails closed (its command-zone replacement is not modeled). Only
    /// valid as the single effect of Vandalblast's overload spell ability (`is_vandalblast_card`).
    DestroyEach {
        filter: ObjectFilter,
    },
    /// "This Vehicle becomes an artifact creature until end of turn" (Crew's effect, XMage
    /// `AddCardTypeSourceEffect(Duration.EndOfTurn, ARTIFACT, CREATURE)`, layer 4): on
    /// resolution the source permanent, if it is still the same object on the battlefield,
    /// gains the artifact and creature card types until the cleanup step (CR 514.2). Its
    /// power and toughness are its printed ones (CR 301.7b). Only valid as the single effect
    /// of Mole Module's crew ability (`is_mole_module_card`).
    BecomesArtifactCreatureUntilEndOfTurn,
    /// "Mill <count> cards. You may put a permanent card from among them onto the battlefield."
    /// (Mole Module's card-local `MoleModuleEffect`: `player.millCards(4)`, then
    /// `TargetCard(0, 1, Zone.ALL, FILTER_CARD_PERMANENT)` chosen among the milled cards, moved
    /// to the battlefield under the controller's control). The controller mills as many
    /// cards as they can (fewer if their library is smaller; milling never loses the game),
    /// then may choose at most one milled card that is a permanent card and is still in the
    /// graveyard; it enters untapped unless its own entry replacements say otherwise, is not
    /// played, and its entry triggers apply. Only valid as the single effect of Mole Module's
    /// combat-damage trigger (`is_mole_module_card`).
    MillThenMayPutPermanentFromMilled {
        count: u8,
    },
    /// "As a historic permanent you control enters, it becomes a <power>/<toughness> <subtype>
    /// creature in addition to its other types." (Displaced Dinosaurs' card-local
    /// `DisplacedDinosaursEntersBattlefieldEffect`, a replacement effect of a static ability):
    /// while the source is on the battlefield with its abilities, each other permanent (card or
    /// token) entering under the source's controller's control that is historic as it enters
    /// (artifact, legendary, or Saga: XMage `MageObject.isHistoric`) gets, for as long as it
    /// stays the same object (`Duration.Custom` with a `FixedTarget` on the entering object),
    /// the creature type (layer 4), the subtype (layer 4), and base power and toughness
    /// <power>/<toughness> (layer 7b, timestamped as it enters). The effects persist after the
    /// source leaves. The source itself is never affected. Only valid as the single effect of
    /// Displaced Dinosaurs' static ability (`is_displaced_dinosaurs_card`).
    HistoricEntersAsCreature {
        power: i32,
        toughness: i32,
        subtype: Subtype,
    },
    /// Ward's "counter it unless that player pays <cost>" (XMage `WardAbility(cost, false)`'s
    /// `CounterUnlessPaysEffect`): on resolution, the spell or ability whose targeting made the
    /// ward trigger (`TriggerEvent::BecomesTargetOfOpponentObject`) is countered unless its
    /// controller pays `cost` (a generic mana cost). If that object is no longer on the stack,
    /// nothing happens. Only valid as the single effect of Cosmic Cube's ward
    /// (`is_cosmic_cube_card`).
    CounterTargetingObjectUnlessItsControllerPays {
        cost: Cost,
    },
    /// "Look at the top <count> cards of your library. You may cast a spell from among them
    /// with mana value less than or equal to the greatest power among attacking creatures you
    /// control without paying its mana cost. Put the rest on the bottom of your library in a
    /// random order." (Cosmic Cube's card-local `CosmicCubeEffect`: the greatest power is read
    /// on resolution from the attacking creatures the controller controls, 0 if none; lands are
    /// never cast; the cast card leaves the library before the rest go to the bottom.) Only
    /// valid as the single effect of Cosmic Cube's attack trigger (`is_cosmic_cube_card`).
    LookAtTopMayCastFreeByGreatestAttackingPower {
        count: u8,
    },
    /// "Copy that ability. You may choose new targets for the copy." (XMage
    /// `CopyStackObjectEffect` with the trigger's `SetTargetPointer.SPELL`): the activated
    /// ability that triggered the source (`TriggerEvent::YouActivateNonManaAbility`) is copied
    /// on the stack under the trigger's controller, from the ability on the stack or its last
    /// known information if it already left; the copy keeps its targets unless new legal ones
    /// are chosen, and its costs are not paid again. Only valid as the inner effect of Rings of
    /// Brighthearth's `DoIfCostPaid` (`is_rings_of_brighthearth_card`).
    CopyTriggeringAbility,
    /// "Put your commander into your hand from the command zone" (Command Beacon's card-local
    /// `CommandBeaconEffect`: `getCommanderCardsFromCommandZone(controller,
    /// COMMANDER_OR_OATHBREAKER)`): with no commander of the controller's in the command zone
    /// nothing happens; with exactly one it moves to its owner's hand (it is not cast, so no
    /// commander tax is paid; the tax count is unchanged and applies again only to a later cast
    /// from the command zone); with two (partner) XMage asks which, which is not modeled and
    /// fails closed. Only valid as the single effect of Command Beacon's activated ability
    /// (`is_command_beacon_card`).
    PutCommanderFromCommandZoneIntoHand,
    /// "Add one mana of any type that a land you control could produce" (XMage
    /// `AnyColorLandsProduceManaAbility(TargetController.YOU, false)`): the types are the
    /// union, over every land permanent the controller controls other than the source (tapped
    /// or not), of the types its current mana abilities can produce (an any-color ability is
    /// the five colors, never colorless; a commander-identity ability is the identity's
    /// colors); the controller chooses one of them (a single type is automatic). With no
    /// producible type XMage adds nothing; that case, and a land whose mana ability's types
    /// cannot be determined exactly, fail closed. Only valid as the single effect of the mana
    /// ability of Horizon of Progress (`is_horizon_of_progress_card`) or Reflecting Pool
    /// (`is_reflecting_pool_card`).
    AddManaOfAnyTypeYourOtherLandsCouldProduce,
    /// "Colorless creatures you control get +`power`/+`toughness`" (XMage
    /// `BoostControlledEffect(power, toughness, Duration.WhileOnBattlefield, colorless creature
    /// filter)`, layer 7c): while the source is on the battlefield with its abilities, every
    /// creature (after type-changing effects) its controller controls that has no color
    /// (including the source if it is one) gets the boost. Only valid as the single effect of
    /// the static ability of Forsaken Monument (`is_forsaken_monument_card`).
    BoostColorlessCreaturesYouControl {
        power: i32,
        toughness: i32,
    },
    /// "Exile the top `count` cards of your library. You may play them this turn. If you exiled
    /// a land card this way, create `land_token`. If you exiled a nonland card this way, create
    /// `nonland_token`." (Bonehoard Dracosaur's card-local `BoneahoardDracosaurEffect`): the
    /// controller exiles as many of the top cards as the library holds (none if empty: nothing
    /// else happens); the cards that actually reached exile may be played (lands, as the land
    /// drop; spells, cast and paid normally) by that player only, from exile, until the end of
    /// the turn (cleanup), after which they stay exiled; then one `land_token` if any exiled
    /// card is a land and one `nonland_token` if any is not (each at most once, regardless of
    /// how many such cards). Only valid as the single effect of Bonehoard Dracosaur's upkeep
    /// trigger (`is_bonehoard_dracosaur_card`).
    ExileTopMayPlayThisTurnCreateTokensByKind {
        count: u8,
        land_token: TokenDefinition,
        nonland_token: TokenDefinition,
    },
    /// "Starting with you, each player votes for carnage or homage. If carnage gets more votes,
    /// sacrifice this and destroy all nonland permanents. If homage gets more votes or the
    /// vote is tied, draw a card." (Coercive Portal's card-local `CoercivePortalEffect`, XMage
    /// `TwoChoiceVote`): every player in range votes once, in turn order from the ability's
    /// controller; carnage wins only with strictly more votes than homage. On carnage the
    /// source is sacrificed only if it is still the same permanent on the battlefield under the
    /// ability's controller, then every nonland permanent (any controller, tokens included,
    /// the source if it was not sacrificed) is destroyed (indestructible ones survive). On
    /// homage or a tie the ability's controller draws one card. Only valid as the single
    /// effect of Coercive Portal's upkeep trigger (`is_coercive_portal_card`).
    VoteCarnageOrHomage,
    /// "Players can't activate planeswalkers' loyalty abilities." (The Immortal Sun's card-local
    /// `TheImmortalSunCantActivateEffect`: a rule-modifying effect on `ACTIVATE_ABILITY` that
    /// applies when the source is a planeswalker and the ability a loyalty ability.) The engine
    /// models no planeswalker loyalty abilities, so no activation exists to forbid; the rule
    /// is carried in the IR and any definition that gains a loyalty ability must fail closed
    /// before it can be activated. Only valid in The Immortal Sun's shape
    /// (`is_immortal_sun_card`).
    PlayersCantActivateLoyaltyAbilities,
    /// "Creatures you control get +`power`/+`toughness`" (XMage `BoostControlledEffect(power,
    /// toughness, Duration.WhileOnBattlefield)` with the default creature filter, layer 7c):
    /// while the source is on the battlefield with its abilities, every creature its
    /// controller controls (including a source that is a creature) gets the boost. Only valid
    /// as the single effect of The Immortal Sun's anthem (`is_immortal_sun_card`).
    BoostCreaturesYouControl {
        power: i32,
        toughness: i32,
    },
    /// "Creature tokens you control get +`power`/+`toughness`" (XMage
    /// `BoostControlledEffect(power, toughness, Duration.WhileOnBattlefield,
    /// StaticFilters.FILTER_CREATURE_TOKENS, false)`, layer 7c): while the source is on the
    /// battlefield with its abilities, every creature token its controller controls gets the
    /// boost (a nontoken source does not). Only valid as the single effect of Pollen-Shield
    /// Hare's static ability (`is_pollen_shield_hare_card`).
    BoostCreatureTokensYouControl {
        power: i32,
        toughness: i32,
    },
    /// "Target ... gets +X/+X until end of turn, where X is the number of creatures you
    /// control" (XMage `BoostTargetEffect(CreaturesYouControlCount.PLURAL,
    /// CreaturesYouControlCount.PLURAL)`, `Duration.EndOfTurn`, layer 7c): X is counted on
    /// resolution (CR 608.2h) and fixed. Only valid in Hare Raising (`is_hare_raising_card`).
    BoostTargetPerControlledCreatureUntilEndOfTurn,
    /// Ravenous's "This creature enters with X +1/+1 counters on it" (XMage `RavenousAbility`
    /// = `EntersBattlefieldAbility(new EntersBattlefieldWithXCountersEffect(P1P1))`, CR 702.156a,
    /// 614.1c): a replacement applied as the permanent enters from its resolving spell, X the
    /// value it was cast with (0 when it enters any other way). Only valid in Jacked Rabbit's
    /// shape (`is_jacked_rabbit_card`).
    EntersWithXPlusOneCounters,
    /// "Scry `amount`" (CR 701.22, XMage `ScryEffect(amount, false)`): only `amount` 1 is
    /// modeled: the controller looks at the top card of their library and leaves it or puts
    /// it on the bottom (`GameState::resolve_top_with_scry_choice`; no answer fails closed
    /// with `MissingScryChoice`); an empty library needs no answer. Only valid in Valley
    /// Questcaller's trigger.
    Scry {
        amount: u8,
    },
    /// "Other Rabbits, Bats, Birds, and Mice you control get +`power`/+`toughness`" (XMage
    /// `BoostControlledEffect(power, toughness, WhileOnBattlefield, filter, true)`, layer 7c):
    /// every other creature the source's controller controls whose subtypes (after
    /// type-changing effects) include Rabbit, Bat, Bird, or Mouse. Only valid in Valley
    /// Questcaller's static ability.
    BoostOtherControlledRabbitsBatsBirdsMice {
        power: i32,
        toughness: i32,
    },
    /// "Equipped creature gets +`power`/+`toughness`" (XMage `BoostEquippedEffect(power,
    /// toughness)`, layer 7c): while the source Equipment is on the battlefield with its
    /// abilities and attached to a creature, that creature gets the boost (a negative
    /// toughness boost can make it die to the state-based action). Only valid in Skullclamp's
    /// static ability (`is_skullclamp_card`).
    /// Sylvan Library's draw-step effect (card-local `SylvanLibraryEffect`, the optional
    /// `BeginningOfDrawTriggeredAbility(effect, true)`): on resolution the controller may draw
    /// two cards; if they do, they choose `min(2, n)` of the `n` cards in their hand drawn this
    /// turn and, for each, pay 4 life (only with at least 4 life and life payment allowed) or
    /// put it on top of their library. Answered with
    /// `GameState::resolve_top_with_sylvan_library_choice`; no answer is
    /// `MissingSylvanLibraryChoice`. Only valid in Sylvan Library's shape
    /// (`is_sylvan_library_card`).
    MayDrawTwoThenPayLifeOrPutBackDrawnCards,
    /// "For each token you control, create a token that's a copy of that permanent." (Second
    /// Harvest's card-local `SecondHarvestEffect`: `CreateTokenCopyTargetEffect` per token the
    /// controller controls on resolution): each copy is a separate creation, so token doublers
    /// apply to each. A token's copiable values are the characteristics its creating effect
    /// defined (its `TokenDefinition`, or the card definition a copy effect gave it); counters,
    /// damage, attachments, and non-copy effects are not copied. Only valid in Second
    /// Harvest's shape (`is_second_harvest_card`).
    CreateTokenCopyOfEachControlledToken,
    /// "Create X tokens that are copies of target token you control." (For the Common Good's
    /// card-local `ForTheCommonGoodEffect`: one `CreateTokenCopyTargetEffect` of X tokens): a
    /// single creation of X copies, so a token doubler doubles the batch once; X = 0 creates
    /// nothing. Copiable values as for `CreateTokenCopyOfEachControlledToken`. Only valid in
    /// For the Common Good's shape (`is_for_the_common_good_card`).
    CreateXTokenCopiesOfTarget,
    /// "Creature tokens you control have '{T}: Add one mana of any color.'" (Springleaf
    /// Parade's `GainAbilityControlledEffect(new AnyColorManaAbility(), WhileOnBattlefield,
    /// FILTER_CREATURE_TOKENS)`, layer 6): every creature token its controller controls has
    /// `any_color_mana_ability` (granted after its own abilities; summoning sickness applies to
    /// the {T} cost). Only valid in Springleaf Parade's shape (`is_springleaf_parade_card`).
    ControlledCreatureTokensHaveAnyColorMana,
    /// "Creatures you control have '{T}: Add one mana of any color.'" (Enduring Vitality's
    /// `GainAbilityControlledEffect(new AnyColorManaAbility(), WhileOnBattlefield,
    /// FILTER_PERMANENT_CREATURES)`, layer 6): every creature its controller controls (after
    /// type-changing effects, the source itself included while it is a creature) has
    /// `any_color_mana_ability`, granted after its own abilities; summoning sickness applies to
    /// the {T} cost. Only valid in Enduring Vitality's shape (`is_enduring_vitality_card`).
    ControlledCreaturesHaveAnyColorMana,
    /// Enduring Glimmer's "return it to the battlefield under its owner's control. It's an
    /// enchantment." (XMage `EnduringGlimmerReturnEffect` + `EnduringGlimmerTypeEffect`): if the
    /// died card is still in its owner's graveyard as the object that died (CR 400.7), it is
    /// put onto the battlefield under its owner's control, and as it enters (and for as long as
    /// it remains that object) it is an enchantment only, with only its enchantment subtypes
    /// (layer 4; `ObjectState::returned_as_enchantment`). Only valid as Enduring Vitality's dies
    /// trigger (`is_enduring_vitality_card`).
    ReturnDiedSourceAsEnchantment,
    /// "This spell costs {X} less to cast, where X is the greatest power among creatures you
    /// control." (The Great Henge's card-local `TheGreatHengeCostReductionEffect`, a
    /// `SimpleStaticAbility(Zone.ALL, ...)` `CostModificationEffectImpl(REDUCE_COST)` with
    /// `GreatestAmongPermanentsValue.POWER_CONTROLLED_CREATURES`): while casting the source
    /// card as a spell, its generic cost is reduced by the greatest current power (after every
    /// continuous effect; 0 if negative or no creature) among creatures its caster controls.
    /// Never reduces colored symbols. Only valid in The Great Henge's shape
    /// (`is_the_great_henge_card`).
    ReduceSourceSpellCostByGreatestControlledPower,
    /// Jetmir, Nexus of Revels' card-local `JetmirNexusOfRevelsEffect` (a `ContinuousEffectImpl`
    /// on layers 6 and 7c): with `level = min(N / step, 3)` where N is the number of creatures
    /// its controller controls (after type-changing effects), each creature its controller
    /// controls gets +level/+0 (layer 7c) and has vigilance (level >= 1), trample (level >= 2),
    /// and double strike (level 3) (layer 6). Only valid with `step` 3 in Jetmir's shape
    /// (`is_jetmir_card`).
    TieredControlledCreatureAnthem {
        step: u8,
    },
    /// Offspring `cost` (XMage `OffspringAbility(cost)`, CR 702.175a): an optional additional
    /// cost of the source creature spell (`OptionalAdditionalCostImpl`, not repeatable). Paying
    /// it as the spell is cast is recorded for the permanent it becomes; its "when this creature
    /// enters, if its offspring cost was paid" trigger is the separate `Condition::OffspringPaid`
    /// ability. A static marker that never resolves. Only valid in Warren Warleader's shape
    /// (`is_warren_warleader_card`).
    OffspringCost {
        cost: Vec<ManaSymbol>,
    },
    /// Offspring's "create a 1/1 token copy of it" (XMage `OffspringEffect`:
    /// `CreateTokenCopyTargetEffect` with base power and toughness 1/1 of the source permanent):
    /// the trigger's controller creates one token copy of the source's copiable values (its
    /// definition) whose base power and toughness are 1/1. A source that left the battlefield
    /// would be read from its last known information, which is not modeled: that fails closed.
    /// Only valid in Warren Warleader's shape (`is_warren_warleader_card`).
    CreateOneOneTokenCopyOfSource,
    /// "Create `amount` `token`s that are tapped and attacking" (XMage `CreateTokenEffect(token,
    /// amount, true, true)`, CR 508.4): the tokens enter tapped and attacking (they were never
    /// declared as attackers, so "whenever ... attacks" abilities don't trigger). Only valid in
    /// Warren Warleader's "whenever you attack" first mode (`is_warren_warleader_card`).
    CreateTokensTappedAndAttacking {
        token: TokenDefinition,
        amount: u16,
    },
    /// "Attacking creatures you control get +`power`/+`toughness` until end of turn" (XMage
    /// `BoostControlledEffect(power, toughness, Duration.EndOfTurn,
    /// StaticFilters.FILTER_ATTACKING_CREATURES)`): the affected set (creatures the controller
    /// controls that are attacking) is fixed on resolution (CR 611.2c). Only valid in Warren
    /// Warleader's "whenever you attack" second mode (`is_warren_warleader_card`).
    BoostAttackingCreaturesYouControlUntilEndOfTurn {
        power: i32,
        toughness: i32,
    },
    /// A Class's level-up resolution (XMage `ClassLevelAbility`'s `SetClassLevelEffect`, CR
    /// 716.2a): the source permanent becomes level `level` (if it is still that object), then
    /// its "when this Class becomes level `level`" triggers. Only valid in Caretaker's Talent's
    /// shape (`is_caretakers_talent_card`).
    GainClassLevel {
        level: u8,
    },
    /// "Create a token that's a copy of target token you control" (XMage
    /// `CreateTokenCopyTargetEffect()`): one token copy of the target's copiable values (a
    /// token made from a `TokenDefinition` is created again, so a doubler applies; a copy of a
    /// card's definition under a doubler fails closed). Only valid in Caretaker's Talent's level
    /// 2 trigger (`is_caretakers_talent_card`).
    CreateTokenCopyOfTarget,
    /// "Creature tokens you control get +`power`/+`toughness`" gained at class level `level`
    /// (XMage `GainClassAbilitySourceEffect(BoostControlledEffect(power, toughness,
    /// WhileOnBattlefield, FILTER_CREATURE_TOKENS), level)`, layer 7c): applies only while the
    /// source Class is level `level` or higher. Only valid in Caretaker's Talent's shape
    /// (`is_caretakers_talent_card`).
    BoostCreatureTokensYouControlAtClassLevel {
        level: u8,
        power: i32,
        toughness: i32,
    },
    /// "Put a +1/+1 counter on it" (The Great Henge: `AddCountersTargetEffect(P1P1)` with the
    /// target pointer set to the entered permanent): one +1/+1 counter on the permanent whose
    /// entering triggered the ability, if it is still on the battlefield as that object (CR
    /// 400.7); otherwise nothing. Only valid as the first effect of The Great Henge's
    /// `NontokenCreatureEntersUnderYourControl` trigger (`is_the_great_henge_trigger`).
    PutPlusOneCounterOnEnteredPermanent,
    /// "Then tokens you control gain indestructible until your next turn."
    /// (`GainAbilityControlledEffect(IndestructibleAbility, Duration.UntilYourNextTurn,
    /// FILTER_PERMANENT_TOKENS)`): the affected tokens are fixed on resolution (CR 611.2c), and
    /// the grant ends as the controller's next turn begins (CR 611.2b), when an affected token
    /// changes zones, or when it loses all abilities. Only valid in For the Common Good's shape.
    ControlledTokensGainIndestructibleUntilYourNextTurn,
    /// "You gain 1 life for each token you control." (`GainLifeEffect(PermanentsOnBattlefield
    /// Count(token you control))`), counted on resolution after the effects before it. Only
    /// valid in For the Common Good's shape.
    GainLifePerControlledToken,
    BoostEquippedCreature {
        power: i32,
        toughness: i32,
    },
    /// "Create a number of `token`s equal to this creature's power" (XMage
    /// `CreateTokenEffect(token, SourcePermanentPowerValue.NOT_NEGATIVE)`): the source's power on
    /// resolution, negative counting as 0. A source that left the battlefield would be read
    /// from its last known information, which is not modeled: that fails closed. Only valid in
    /// Jacked Rabbit's attack trigger (`is_jacked_rabbit_card`).
    CreateTokensEqualToSourcePower {
        token: TokenDefinition,
    },
    /// "If `condition`, you may [pay `cost`] rather than pay this spell's mana cost" (XMage
    /// `AlternativeCostSourceAbility`, CR 118.9): the caster of this instant may cast it for
    /// `cost` instead of its mana cost while `condition` holds as it is cast. Only valid as the
    /// single effect of the costless static ability of Deflecting Swat (`CommanderControlled`,
    /// `WithoutPayingManaCost`) or Force of Vigor (`Not(YourTurn)`, exile a green card from your
    /// hand); see `is_deflecting_swat_card` / `is_force_of_vigor_card`.
    AlternativeCost {
        condition: Condition,
        cost: AlternativeSpellCost,
    },
    /// "You may choose new targets for target spell or ability." (XMage
    /// `ChooseNewTargetsTargetEffect()` with `TargetStackObject()`, CR 115.7d): on resolution,
    /// for each target of the targeted stack object (in order) the resolving spell's controller
    /// may keep it or change it to another single object that is a legal target for that
    /// object's target (never one of the object's original targets of that target, never a
    /// duplicate). Only valid as Deflecting Swat's spell effect.
    ChooseNewTargetsForTargetStackObject,
    /// "Change the target of target spell or ability with a single target." (XMage
    /// `ChooseNewTargetsTargetEffect(true, true)` with `TargetStackObject` filtered by
    /// `NumberOfTargetsPredicate(1)`, CR 115.7a): the targeted stack object must have exactly
    /// one target (checked when cast and on resolution); its target must be changed to another
    /// legal target if one exists, otherwise it stays. Only valid as Untimely Malfunction's
    /// second mode.
    ChangeTargetOfTargetSingleTargetStackObject,
    /// "Target creature(s) can't block this turn." (XMage `CantBlockTargetEffect(EndOfTurn)`):
    /// each target creature that is still legal can't be declared as a blocker until the end
    /// of this turn. Only valid as Untimely Malfunction's third mode.
    CantBlockTargetThisTurn,
    /// "Any number of target nonland permanents you control phase out" (XMage
    /// `PhaseOutTargetEffect()`, CR 702.26): each still-legal target phases out at once; it is
    /// treated as though it does not exist until it phases in during its controller's next
    /// untap step. Only valid in Clever Concealment's shape (`is_clever_concealment_card`).
    PhaseOutTarget,
    /// "Counter target spell. Choose 1, 2, or 3 at random. Its controller mills that many
    /// cards, then exiles cards from the top of their library until they exile a nonland card
    /// with a different name than that spell. They may cast that card without paying its mana
    /// cost. Then they put the exiled cards on the bottom of their library in a random order."
    /// (Tibalt's Trickery's card-local `TibaltsTrickeryEffect`). The random number, the
    /// may-cast answer, and the random bottom order are explicit validated choices
    /// (`GameState::resolve_top_with_trickery_choice`); nothing is random in the engine. As
    /// XMage does, the counter's result is ignored (an uncounterable spell stays on the stack
    /// and the rest still happens). Only valid as Tibalt's Trickery's single spell effect with
    /// `stack_object_target` (the engine only targets spells on the stack).
    CounterTargetSpellMillRandomExileUntilMayCastFree,
    /// "Counter target spell." (XMage `CounterTargetEffect` with a `TargetSpell` target): if
    /// the target spell is still on the stack and still legal (CR 608.2b), it is put into its
    /// owner's graveyard; a spell that can't be countered stays. Only valid as the single
    /// spell effect of Counterspell's or Negate's shape (`is_counter_target_spell_card`).
    CounterTargetSpell,
    /// ", then discard a card at random. If an artifact card was discarded this way, {this}
    /// deals `amount` damage to each opponent." (Reckless Handling's card-local
    /// `RecklessHandlingEffect`): with an empty hand nothing happens; otherwise exactly one
    /// card of the controller's hand (an explicit validated choice standing for the random
    /// pick) is discarded, and if it is an artifact card each opponent is dealt `amount`
    /// damage. Only valid as Reckless Handling's second spell effect, after its artifact
    /// tutor.
    DiscardAtRandomIfArtifactDamageEachOpponent {
        amount: u16,
    },
    /// "Discard a card at random" (XMage `DiscardControllerEffect(1, true)`): with a nonempty
    /// hand the controller discards exactly one card of it (an explicit validated choice
    /// standing for the random pick); with an empty hand nothing happens. Only valid as
    /// Gamble's second spell effect, after its tutor.
    DiscardAtRandom,
    /// "Add {mana} for each card in target opponent's hand." (Jeska's Will's card-local
    /// `JeskasWillEffect`, `Mana.RedMana(hand size)`): the controller adds one `mana` per card
    /// in the targeted opponent's hand as the effect resolves (nothing for an empty hand or an
    /// opponent that is no longer a legal target). Only valid as Jeska's Will's first mode.
    AddManaForEachCardInTargetOpponentHand {
        mana: ManaSymbol,
    },
    /// "Exile the top `count` cards of your library. You may play them this turn."
    /// (`ExileTopXMayPlayUntilEffect(count, Duration.EndOfTurn)`): the controller exiles as
    /// many of the top cards as the library holds (none if empty), and may play the cards that
    /// reached exile (lands as the land drop, spells cast and paid normally) from exile until
    /// the end of the turn, after which they stay exiled. Only valid as Jeska's Will's second
    /// mode.
    ExileTopMayPlayThisTurn {
        count: u8,
    },
    /// "Mill `count` cards, then return a creature card milled this way to your hand." (Zoological
    /// Study's card-local `ZoologicalStudyEffect`): the controller mills as many cards as they
    /// can (fewer from a smaller library); of the milled cards that are creature cards (XMage
    /// `FILTER_CARD_CREATURE`), none returns nothing, exactly one returns to hand with no
    /// choice, and two or more need the controller's explicit validated choice of exactly one
    /// (`GameState::resolve_top_with_milled_creature_choice`; the return is not optional). Only
    /// valid as Zoological Study's single spell effect (`is_zoological_study_card`).
    MillThenReturnCreatureMilledToHand {
        count: u8,
    },
    /// "As this enters, choose a creature type." (XMage `AsEntersBattlefieldAbility(new
    /// ChooseCreatureTypeEffect(Outcome.PutCreatureInPlay))`): the controller's explicit
    /// answer (`engine::GameState::queue_creature_type_choice`) is required as the permanent
    /// enters and must be one of XMage's creature types (`creature_type_key`); it is
    /// remembered for that object only (a new object after any zone change chooses again).
    /// Only valid as Belbe's Portal's first ability (`is_belbes_portal_card`) and as Cavern of
    /// Souls' and Three Tree City's first ability (`is_conditional_mana_card`).
    ChooseCreatureTypeAsEnters,
    /// "You may put a creature card of the chosen type from your hand onto the battlefield."
    /// (XMage `PutCardFromHandOntoBattlefieldEffect(FilterCreatureCard + ChosenSubtypePredicate)`):
    /// on resolution the controller may put at most one creature card from their hand whose
    /// printed subtypes include the source's chosen creature type onto the battlefield (an
    /// explicit answer, `engine::GameState::resolve_top_with_chosen_type_put`; declining, or
    /// having no such card, does nothing). Only valid as Belbe's Portal's activated ability.
    PutCreatureCardOfChosenTypeFromHandOntoBattlefield,
    /// "Search your library for an artifact card with a mana ability or a basic land card,
    /// reveal it, put it into your hand, then shuffle." (Moonsilver Key's
    /// `SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter), true)` with the card-local
    /// `MoonsilverKeyPredicate`): a card is legal if it is a basic land card, or an artifact card
    /// with a mana ability (`card_has_mana_ability`; an artifact for which that cannot be
    /// determined fails closed). Fail to find is always legal. Only valid as Moonsilver Key's
    /// activated ability.
    SearchLibraryPutInHandManaArtifactOrBasicLand {
        reveal: bool,
    },
    /// "You may look at the top card of your library any time." (XMage
    /// `LookAtTopCardOfLibraryAnyTimeEffect`): information only, no gameplay effect. Only valid
    /// as Mystic Forge's first ability (`is_mystic_forge_card`).
    LookAtTopCardOfLibraryAnyTime,
    /// "You may cast artifact spells and colorless spells from the top of your library." (XMage
    /// `PlayFromTopOfLibraryEffect(FilterNonlandCard + (colorless OR artifact))`): while the
    /// source is on the battlefield with its abilities, its controller may cast the top card of
    /// their library if it is a nonland card that is an artifact or colorless, through the
    /// normal cast path (costs paid, sorcery timing; `engine::GameState::cast_permanent_paying_mana`).
    /// Lands on top are never playable this way. Only valid as Mystic Forge's second ability.
    CastArtifactAndColorlessSpellsFromTopOfLibrary,
    /// "Exile the top `count` cards of your library." (XMage
    /// `ExileCardsFromTopOfLibraryControllerEffect(count)`): as many as the library holds (none:
    /// nothing happens). Only valid as Mystic Forge's activated ability (count 1).
    ExileTopCardsOfLibrary {
        count: u8,
    },
    /// "Equipped creature gets +1/+1 for each color among permanents you control." (XMage
    /// `BoostEquippedEffect(ColorsAmongControlledPermanentsCount.ALL_PERMANENTS, ...)`, layer
    /// 7c): while the source Equipment is on the battlefield with its abilities and attached
    /// to a creature, that creature gets +N/+N where N is the number of colors in the union of
    /// the colors of every permanent the source's controller controls (colorless permanents
    /// add none; a multicolored permanent adds each of its colors once). Only valid as
    /// Conqueror's Flail's first ability (`is_conquerors_flail_card`).
    BoostEquippedCreaturePerColorAmongPermanentsYouControl,
    /// "As long as this is attached to a creature, your opponents can't cast spells during
    /// your turn." (Conqueror's Flail's card-local `ConquerorsFlailEffect`, a
    /// `ContinuousRuleModifyingEffectImpl` on `CAST_SPELL`): a player can't cast a spell if
    /// the source's controller is the active player, the caster is an opponent of that
    /// controller, and the source is on the battlefield attached to a permanent that is
    /// currently a creature. Only valid as Conqueror's Flail's second ability.
    OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature,
    /// Equip's effect (XMage `EquipAbility`'s `AttachEffect(Outcome, "Equip")`): on
    /// resolution, if the source Equipment is still the same object on the battlefield and
    /// its single target (a creature its activator controls) is still legal, the Equipment
    /// becomes attached to that creature (moving from any creature it was attached to;
    /// re-equipping the same creature does nothing). Only valid as Conqueror's Flail's equip
    /// ability (`is_conquerors_flail_equip`).
    AttachSourceEquipmentToTarget,
    /// Eternalize's effect (XMage `EternalizeEffect`): the source card's owner creates a
    /// token that's a copy of the card (its printed copiable values: name, types, subtypes,
    /// abilities), except it's a 4/4 black Zombie in addition to its other creature types
    /// with no mana cost (mana value 0). The card is read from wherever it is (it was exiled
    /// as a cost). Only valid as Fanatic of Rhonas's eternalize ability
    /// (`is_fanatic_of_rhonas_eternalize`).
    EternalizeSourceCard,
    /// "Create a token that's a copy of it, except it's an artifact in addition to its other
    /// types." (Vaultborn Tyrant's card-local `VaultbornTyrantCreateCopyEffect`:
    /// `CreateTokenCopyTargetEffect(controller, CardType.ARTIFACT, false)` with the source's
    /// last known information as the saved permanent): the dies trigger's controller creates
    /// one token copying the died permanent's copiable values (its printed card; counters,
    /// damage, attachments, and non-copy effects are not copied), with the artifact card type
    /// added. Only valid as Vaultborn Tyrant's dies trigger (`is_vaultborn_tyrant_dies_trigger`).
    CreateArtifactTokenCopyOfSource,
    /// "You gain protection from everything until your next turn" (XMage
    /// `GainAbilityControllerEffect(new ProtectionFromEverythingAbility(),
    /// Duration.UntilYourNextTurn)`): until the controller's next turn begins, the controller
    /// can't be the target of spells or abilities (their own included) and all damage that
    /// would be dealt to them is prevented (CR 702.16b, 702.16e, 702.16j). Life loss is not
    /// damage and still happens. Only valid in The One Ring's ETB trigger.
    ControllerGainsProtectionFromEverythingUntilYourNextTurn,
    /// "You lose 1 life for each `counter` counter on this" (XMage
    /// `LoseLifeSourceControllerEffect(new CountersSourceCount(counter))`), counted on
    /// resolution from the source permanent or its last known information. Only valid in The
    /// One Ring's upkeep trigger.
    ControllerLosesLifePerSourceCounter {
        counter: CounterType,
    },
    /// "Draw a card for each `counter` counter on this" (XMage
    /// `DrawCardSourceControllerEffect(new CountersSourceCount(counter))`), counted on
    /// resolution from the source permanent or its last known information. Only valid in The
    /// One Ring's tap ability, after its `AddCountersToSource`.
    DrawCardsPerSourceCounter {
        counter: CounterType,
    },
    /// Discover N (CR 701.57, XMage `DiscoverEffect(N)`): exile cards from the top of your
    /// library until you exile a nonland card with mana value N or less; cast it without
    /// paying its mana cost or put it into your hand; put the rest on the bottom in a random
    /// order. Resolved only with explicit answers (`GameState::resolve_top_with_discover_choice`);
    /// every other path fails closed. Only valid in Trumpeting Carnosaur's ETB trigger.
    Discover {
        amount: u8,
    },
    /// "If you both own and control this and a creature named `partner`, exile them, then meld
    /// them into `melded`" (XMage `MeldEffect(partner, melded)`, CR 701.42, 712.4): checked on
    /// resolution. If the source permanent is gone, or its controller doesn't both own and
    /// control it and a permanent named `partner`, nothing happens (the ability's costs stay
    /// paid). If the pair exists, the meld itself (exile both, return them as one melded
    /// permanent) is not modeled and resolution fails closed (`EngineError::UnsupportedMeld`).
    /// Only valid as Hanweir Battlements' meld ability (`is_hanweir_meld_ability`).
    MeldSourceWith {
        partner: String,
        melded: String,
    },
    /// "Each player exiles cards from the top of their library until they exile a nonland
    /// card. You may cast any number of spells from among the nonland cards exiled this way
    /// without paying their mana costs." (Etali, Primal Conqueror's card-local
    /// `EtaliPrimalConquerorEffect`). Resolved only with an explicit ordered cast list
    /// (`GameState::resolve_top_with_etali_choice`); plain resolution fails closed. Free casts
    /// the engine can't model (instants, sorceries, Auras, X costs) fail closed. Only valid in
    /// Etali's ETB trigger (`is_etali_etb_trigger`).
    EachPlayerExilesUntilNonlandYouMayCastFree,
    /// "Transform this" (XMage `TransformSourceEffect`, CR 701.28). Transforming is not modeled:
    /// resolution fails closed (`EngineError::UnsupportedTransform`). Only valid in Etali,
    /// Primal Conqueror's transform ability (`is_etali_transform_ability`).
    TransformSource,
    /// "They get that many poison counters" (Etali, Primal Sickness's card-local
    /// `EtaliPrimalSicknessEffect`): the damaged player gets as many poison counters as the
    /// combat damage dealt. Only valid on Etali's back face (`is_etali_card`), which never
    /// exists on the battlefield (transforming fails closed); resolving it fails closed.
    DamagedPlayerGetsPoisonCountersEqualToDamage,
    /// A Saga's rules (CR 714, XMage `SagaAbility`): as it enters and as its controller's
    /// precombat main phase begins (after the draw step), a lore counter is put on it; once it
    /// has at least `final_chapter` lore counters and is not the source of a chapter ability
    /// that triggered but hasn't left the stack, its controller sacrifices it (CR 714.4). Only
    /// valid in Urza's Saga's shape (`is_urzas_saga_card`).
    SagaLoreCounters {
        final_chapter: u8,
    },
    /// "This gains <ability>" for as long as it remains this object (XMage
    /// `GainAbilitySourceEffect(ability, Duration.Custom)`): on resolution, if the source is
    /// still on the battlefield as the same object, it gains `ability`, appended after its
    /// other abilities; the grant ends when it leaves. Only valid in Urza's Saga's chapter I
    /// and II abilities (`is_urzas_saga_card`).
    SourceGainsAbility {
        ability: Box<Ability>,
    },
    /// "Search your library for an artifact card with mana cost <one of `costs`>, put it onto
    /// the battlefield, then shuffle." (XMage `SearchLibraryPutInPlayEffect(new
    /// TargetCardInLibrary(filter))` with Urza's Saga's card-local predicate: the card's mana
    /// cost symbols joined are exactly one of `costs`, so a card with no mana cost never
    /// matches). At most one card; failing to find is legal. Only valid in Urza's Saga's
    /// chapter III ability (`is_urzas_saga_card`).
    SearchLibraryPutArtifactWithManaCost {
        costs: Vec<Vec<ManaSymbol>>,
    },
    /// "This creature gets +1/+1 for each artifact you control." (XMage `BoostSourceEffect(
    /// ArtifactYouControlCount, ArtifactYouControlCount, WhileOnBattlefield)`, layer 7c): only
    /// valid as the single static ability of XMage's `KarnConstructToken`
    /// (`TokenDefinition::karn_construct`).
    BoostSourcePerArtifactYouControl,
    /// "This creature's power and toughness are each equal to the number of <count>." (XMage
    /// `SimpleStaticAbility(Zone.ALL, new SetBasePowerToughnessSourceEffect(<count>))`, a
    /// characteristic-defining ability, layer 7a, CR 604.3, 613.4a): while the source is on
    /// the battlefield with its abilities, its base power and toughness are both the count,
    /// read continuously from the current battlefield (setting effects, boosts, and counters
    /// apply on top). Only valid in Burrowguard Mentor's and Regal Bunnicorn's shapes
    /// (`is_cda_power_toughness_card`).
    SetBasePowerToughnessSourcePerCount {
        count: PowerToughnessCount,
    },
    /// "If an effect would create one or more tokens under your control, it creates twice that
    /// many of those tokens instead." (XMage `CreateTwiceThatManyTokensEffect`, a
    /// `CREATE_TOKEN` replacement multiplying the event's tokens by 2 when the token's
    /// controller is the source's controller.) While the source is on the battlefield with its
    /// abilities, every token creation under its controller's control makes twice as many;
    /// several such effects multiply (CR 616.1: each applies once, 2 x 2 = 4). With
    /// `creature_tokens_only` only creature tokens are doubled (Parallel Lives' oracle text,
    /// "one or more creature tokens"; XMage's pinned `ParallelLives` reuses the unfiltered
    /// effect, a known divergence this definition does not copy). Only valid as the single
    /// static ability of a token doubler (`is_token_doubler_card`).
    CreateTwiceThatManyTokens {
        creature_tokens_only: bool,
    },
    /// "If an artifact or creature entering causes a triggered ability of a permanent you
    /// control to trigger, that ability triggers an additional time." (Panharmonicon's
    /// card-local `PanharmoniconEffect`, a `NUMBER_OF_TRIGGERS` replacement: the trigger's
    /// controller is the source's controller, the triggering event is an artifact or creature
    /// entering the battlefield, and the trigger's source is a permanent on the battlefield.)
    /// Each such effect adds one more instance. Only valid in Panharmonicon's shape
    /// (`is_panharmonicon_card`).
    EntersTriggersTriggerAdditionalTime,
}

/// The alternative cost of an `Effect::AlternativeCost`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlternativeSpellCost {
    /// "Cast this spell without paying its mana cost" (XMage `AlternativeCostSourceAbility(null,
    /// ...)`): no cost at all.
    WithoutPayingManaCost,
    /// "Exile a `color` card from your hand" (XMage `ExileFromHandCost(new
    /// TargetCardInHand(FilterOwnedCard + ColorPredicate))`): exactly one other card of that
    /// color (by its mana cost) from the caster's hand is exiled as the cost.
    ExileCardFromHand { color: Color },
}

/// A card filter satisfied by a card that has any of `card_types` **or** any of `subtypes`
/// (XMage `Predicates.or(CardType.X.getPredicate(), SubType.Y.getPredicate(), ...)`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardTypeOrSubtypeFilter {
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
}

impl CardTypeOrSubtypeFilter {
    pub fn matches(&self, card: &CardDefinition) -> bool {
        self.card_types
            .iter()
            .any(|kind| card.card_types.contains(kind))
            || self
                .subtypes
                .iter()
                .any(|subtype| card.subtypes.contains(subtype))
    }
}

/// One mode of a modal ability: the targets chosen if this mode is chosen and the effects it
/// performs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityMode {
    pub targets: Vec<TargetSpec>,
    pub effects: Vec<Effect>,
}

/// How restricted mana may be spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaRestriction {
    /// Powerstone mana (XMage `PowerstoneTokenManaCondition`): can't be spent to cast a
    /// nonartifact spell. Activated abilities and artifact spells may spend it.
    NoNonartifactSpells,
}

/// What conditional mana (`Effect::AddConditionalManaAnyColor`) may be spent on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellManaCondition {
    /// Delighted Halfling's `DelightedHalflingManaCondition`: only to cast a spell that is
    /// legendary (never an activated ability).
    LegendarySpell,
    /// Cavern of Souls' `CavernOfSoulsManaCondition`: only to cast a creature spell with the
    /// creature type the source chose as it entered (read when the mana is produced).
    CreatureSpellOfChosenType,
}

/// The count `Effect::SetBasePowerToughnessSourcePerCount` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerToughnessCount {
    /// Burrowguard Mentor: XMage `CreaturesYouControlCount.PLURAL`, the creatures the
    /// source's controller controls (itself included).
    CreaturesYouControl,
    /// Regal Bunnicorn: XMage `PermanentsOnBattlefieldCount(filter)` with the card-local
    /// `FilterControlledPermanent` restricted by `Predicates.not(CardType.LAND.getPredicate())`:
    /// the nonland permanents the source's controller controls (itself included).
    NonlandPermanentsYouControl,
}

/// The amount `Effect::AddChosenColorManaPerCount` adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChosenColorManaCount {
    /// Nykthos: your devotion to the chosen color (XMage `DevotionCount`: the mana symbols of
    /// that color in the mana costs of permanents you control).
    DevotionToChosenColor,
    /// Three Tree City: the number of creatures you control of the creature type the source
    /// chose as it entered (`ChosenSubtypePredicate.TRUE`).
    CreaturesYouControlOfChosenType,
}

/// A token's copiable characteristics as XMage's `TokenImpl` subclass defines them (name,
/// card types, subtypes, colors, power/toughness, keyword abilities). Tokens have no mana cost
/// (mana value 0) and no supertypes here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenDefinition {
    /// XMage's token name, e.g. "Goat Token"; the permanent's name on the battlefield.
    pub name: String,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    /// Empty for a colorless token.
    pub colors: Vec<Color>,
    pub power: i32,
    pub toughness: i32,
    pub keywords: Vec<Keyword>,
    /// Non-keyword abilities the token is created with. Empty for creature tokens; exactly
    /// the Treasure mana ability for a Treasure (`TokenDefinition::treasure`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<Ability>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

impl TokenDefinition {
    /// The token's characteristics as a battlefield `CardDefinition` (no abilities; keyword
    /// abilities become intrinsic `StaticSourceKeyword` statics).
    pub fn card_definition(&self) -> CardDefinition {
        CardDefinition {
            name: self.name.clone(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: self.card_types.clone(),
            subtypes: self.subtypes.clone(),
            power: self.power,
            toughness: self.toughness,
            abilities: self
                .keywords
                .iter()
                .map(|keyword| Ability {
                    kind: AbilityKind::Static,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::StaticSourceKeyword { keyword: *keyword }],
                })
                .chain(self.abilities.iter().cloned())
                .collect(),
            other_face: None,
        }
    }

    /// XMage's `TreasureToken`: "Treasure Token", a colorless Treasure artifact token with
    /// `TreasureAbility(false)` = "{T}, Sacrifice this artifact: Add one mana of any color."
    /// (`ActivatedManaAbilityImpl` with `AddManaOfAnyColorEffect`, `TapSourceCost` then
    /// `SacrificeSourceCost`; the same IR as Lotus Petal's mana ability).
    pub fn treasure() -> Self {
        Self {
            name: "Treasure Token".into(),
            card_types: vec![CardType::Artifact],
            subtypes: vec![Subtype::Named("Treasure".into())],
            colors: vec![],
            power: 0,
            toughness: 0,
            keywords: vec![],
            abilities: vec![treasure_mana_ability()],
        }
    }

    /// XMage's `KarnConstructToken`: "Construct Token", a 0/0 colorless Construct artifact
    /// creature token with "This token gets +1/+1 for each artifact you control."
    pub fn karn_construct() -> Self {
        Self {
            name: "Construct Token".into(),
            card_types: vec![CardType::Artifact, CardType::Creature],
            subtypes: vec![Subtype::Named("Construct".into())],
            colors: vec![],
            power: 0,
            toughness: 0,
            keywords: vec![],
            abilities: vec![Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::BoostSourcePerArtifactYouControl],
            }],
        }
    }

    /// XMage's `DragonToken`: "Dragon Token", a 4/4 red Dragon creature token with flying.
    pub fn dragon_4_4_flying() -> Self {
        Self {
            name: "Dragon Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named("Dragon".into())],
            colors: vec![Color::Red],
            power: 4,
            toughness: 4,
            keywords: vec![Keyword::Flying],
            abilities: vec![],
        }
    }

    /// XMage's `Dinosaur31Token`: "Dinosaur Token", a 3/1 red Dinosaur creature token.
    pub fn dinosaur_3_1() -> Self {
        Self {
            name: "Dinosaur Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named("Dinosaur".into())],
            colors: vec![Color::Red],
            power: 3,
            toughness: 1,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// XMage's `SpiritToken`: "Spirit Token", a 1/1 colorless Spirit creature token.
    pub fn spirit() -> Self {
        Self {
            name: "Spirit Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named("Spirit".into())],
            colors: vec![],
            power: 1,
            toughness: 1,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// XMage's `BeastToken`: "Beast Token", a 3/3 green Beast creature token.
    pub fn beast() -> Self {
        Self {
            name: "Beast Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named("Beast".into())],
            colors: vec![Color::Green],
            power: 3,
            toughness: 3,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// XMage's `ForestDryadToken`: "Forest Dryad Token", a 1/1 green Forest Dryad land
    /// creature token (`CardType.LAND` then `CardType.CREATURE`, `SubType.FOREST` then
    /// `SubType.DRYAD`) with `GreenManaAbility` = "{T}: Add {G}." (the same IR as a Forest's
    /// mana ability). It is a creature, so its `{T}` ability is subject to summoning sickness.
    pub fn forest_dryad() -> Self {
        Self {
            name: "Forest Dryad Token".into(),
            card_types: vec![CardType::Land, CardType::Creature],
            subtypes: vec![
                Subtype::Named("Forest".into()),
                Subtype::Named("Dryad".into()),
            ],
            colors: vec![Color::Green],
            power: 1,
            toughness: 1,
            keywords: vec![],
            abilities: vec![Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }],
            }],
        }
    }

    fn plain_creature(name: &str, subtype: &str, colors: Vec<Color>, size: i32) -> Self {
        Self {
            name: name.into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named(subtype.into())],
            colors,
            power: size,
            toughness: size,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// XMage's `ElephantToken`: "Elephant Token", a 3/3 green Elephant creature token.
    pub fn elephant() -> Self {
        Self::plain_creature("Elephant Token", "Elephant", vec![Color::Green], 3)
    }

    /// XMage's `RabbitToken`: "Rabbit Token", a 1/1 white Rabbit creature token.
    pub fn rabbit() -> Self {
        Self::plain_creature("Rabbit Token", "Rabbit", vec![Color::White], 1)
    }

    /// XMage's `WarriorToken`: "Warrior Token", a 1/1 white Warrior creature token.
    pub fn warrior() -> Self {
        Self::plain_creature("Warrior Token", "Warrior", vec![Color::White], 1)
    }

    /// XMage's `HalflingToken`: "Halfling Token", a 1/1 white Halfling creature token.
    pub fn halfling() -> Self {
        Self::plain_creature("Halfling Token", "Halfling", vec![Color::White], 1)
    }

    /// XMage's `ShapeshifterColorlessToken`: "Shapeshifter Token", a 1/1 colorless Shapeshifter
    /// creature token with changeling. Changeling is a characteristic-defining ability (CR
    /// 702.73a, 604.3): the token is every creature type, applied in layer 4 before any
    /// ability-removing effect, so it is represented by giving the token every creature type
    /// XMage knows (`CREATURE_TYPES`, Shapeshifter first) as printed subtypes. Every subtype
    /// check in the IR then sees each type exactly as XMage's `isAllCreatureTypes` does; no IR
    /// effect asks whether a permanent has the changeling ability itself.
    pub fn shapeshifter_changeling() -> Self {
        let mut subtypes = vec![Subtype::Named("Shapeshifter".into())];
        subtypes.extend(
            CREATURE_TYPES
                .lines()
                .filter(|line| !line.starts_with('#'))
                .filter_map(|line| line.split_once('\t'))
                .filter(|(constant, _)| *constant != "SHAPESHIFTER")
                .map(|(_, description)| Subtype::Named(description.into())),
        );
        Self {
            name: "Shapeshifter Token".into(),
            card_types: vec![CardType::Creature],
            subtypes,
            colors: vec![],
            power: 1,
            toughness: 1,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// XMage's `FoodToken`: "Food Token", a colorless Food artifact token with `FoodAbility` =
    /// "{2}, {T}, Sacrifice this artifact: You gain 3 life." (`food_ability`).
    pub fn food() -> Self {
        Self {
            name: "Food Token".into(),
            card_types: vec![CardType::Artifact],
            subtypes: vec![Subtype::Named("Food".into())],
            colors: vec![],
            power: 0,
            toughness: 0,
            keywords: vec![],
            abilities: vec![food_ability()],
        }
    }

    /// XMage's `SoldierLifelinkToken`: "Soldier Token", a 1/1 white Soldier creature token with
    /// lifelink.
    pub fn soldier_lifelink() -> Self {
        Self {
            keywords: vec![Keyword::Lifelink],
            ..Self::plain_creature("Soldier Token", "Soldier", vec![Color::White], 1)
        }
    }

    /// XMage's `CitizenGreenWhiteToken`: "Citizen Token", a 1/1 green and white Citizen
    /// creature token (`color.setGreen(true)` then `color.setWhite(true)`).
    pub fn citizen_green_white() -> Self {
        Self::plain_creature(
            "Citizen Token",
            "Citizen",
            vec![Color::Green, Color::White],
            1,
        )
    }

    /// XMage's `SubterraneanTremorsLizardToken`: "Lizard Token", an 8/8 red Lizard creature
    /// token.
    pub fn subterranean_tremors_lizard() -> Self {
        Self {
            name: "Lizard Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![Subtype::Named("Lizard".into())],
            colors: vec![Color::Red],
            power: 8,
            toughness: 8,
            keywords: vec![],
            abilities: vec![],
        }
    }

    /// The token is a well-formed creature token: a name ending in " Token", the creature
    /// type, no duplicate types, subtypes, colors, or keywords, nonnegative power and
    /// toughness, and no non-keyword abilities; or it is exactly XMage's Treasure
    /// (`TokenDefinition::treasure`, the only supported noncreature token), Construct
    /// (`TokenDefinition::karn_construct`, whose static boost is its only non-keyword ability),
    /// or Forest Dryad (`TokenDefinition::forest_dryad`, the only supported land token).
    pub fn validate(&self) -> Result<(), String> {
        if *self == Self::treasure()
            || *self == Self::karn_construct()
            || *self == Self::forest_dryad()
            || *self == Self::food()
        {
            return Ok(());
        }
        if !self.abilities.is_empty() {
            return Err(
                "only the exact Treasure and Construct tokens may carry non-keyword abilities"
                    .into(),
            );
        }
        fn unique<T: PartialEq>(values: &[T]) -> bool {
            values
                .iter()
                .enumerate()
                .all(|(index, value)| !values[..index].contains(value))
        }
        if !self.name.ends_with(" Token") || self.name.trim() != self.name {
            return Err("token names must end in \" Token\"".into());
        }
        if !self.card_types.contains(&CardType::Creature)
            || self.card_types.iter().any(|kind| {
                matches!(
                    kind,
                    CardType::Land | CardType::Instant | CardType::Sorcery | CardType::Battle
                )
            })
        {
            return Err(
                "only creature tokens (optionally artifact or enchantment) and the exact Treasure token are supported".into(),
            );
        }
        if !unique(&self.card_types)
            || !unique(&self.subtypes)
            || !unique(&self.colors)
            || !unique(&self.keywords)
        {
            return Err("token types, subtypes, colors, and keywords must be unique".into());
        }
        if self.power < 0 || self.toughness < 0 {
            return Err("token power and toughness must be nonnegative".into());
        }
        Ok(())
    }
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
    AlwaysTapped,
    /// "This permanent enters with N counters of a kind on it" (XMage
    /// `EntersBattlefieldWithCountersAbility`, CR 614.1c / 122.6): a replacement effect
    /// applied as the permanent enters, not an enters-the-battlefield trigger.
    WithCounters {
        counter: CounterType,
        amount: u8,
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
    Wish,
    /// Burden counters (XMage `CounterType.BURDEN`). Only valid in The One Ring's shape
    /// (`is_the_one_ring_card`).
    Burden,
    /// Lore counters (XMage `CounterType.LORE`, CR 714). Only valid in Urza's Saga's shape
    /// (`is_urzas_saga_card`).
    Lore,
    /// Loyalty counters (XMage `CounterType.LOYALTY`, CR 306.5, 209): a planeswalker's starting
    /// loyalty and its loyalty costs. Only valid in a supported planeswalker's exact shape
    /// (`is_planeswalker_card`).
    Loyalty,
}

impl CounterType {
    /// The key used for this counter kind in the shared game's per-object counter map.
    pub fn game_counter_name(self) -> &'static str {
        match self {
            Self::PlusOnePlusOne => "+1/+1",
            Self::Wish => "wish",
            Self::Burden => "burden",
            Self::Lore => "lore",
            Self::Loyalty => "loyalty",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Keyword {
    Flying,
    Reach,
    Trample,
    Indestructible,
    Haste,
    FirstStrike,
    /// Attacking doesn't cause this creature to tap (CR 702.20b).
    Vigilance,
    /// Double strike (CR 702.4): this creature deals both first-strike and regular combat
    /// damage. Only ever granted by Jetmir, Nexus of Revels (`Effect::TieredControlledCreatureAnthem`,
    /// `is_jetmir_card`); no printed or other granted double strike is mapped.
    DoubleStrike,
    /// Protection from a color (CR 702.16): it can't be blocked by creatures of that color,
    /// can't be the target of spells or abilities from sources of that color, damage from
    /// such sources is prevented, and it can't be enchanted/equipped/fortified by them. The
    /// engine models the targeting and blocking parts (see `engine::GameState`).
    ProtectionFrom(Color),
    /// Hexproof (CR 702.11): the permanent can't be the target of spells or abilities opponents
    /// control. Only ever granted until end of turn (`GrantKeywordToControlledPermanentsUntilEndOfTurn`);
    /// no printed or static hexproof is mapped.
    Hexproof,
    /// Menace (CR 702.111, XMage `MenaceAbility` = `CantBeBlockedByOneEffect(2)`): this
    /// creature can't be blocked except by two or more creatures. Only valid as Mole Module's
    /// intrinsic keyword (`is_mole_module_card`).
    Menace,
    /// Toxic N (CR 702.164, XMage `ToxicAbility(N)`): a player dealt combat damage by this
    /// creature also gets N poison counters (once per instance, independent of the damage
    /// amount, if at least 1 damage is dealt). Only valid as Tyrranax Rex's intrinsic keyword
    /// (`is_tyrranax_rex_card`).
    Toxic(u8),
    /// "This creature can't be blocked." (XMage `CantBeBlockedSourceAbility`, a static
    /// `CantBeBlockedSourceEffect` on the battlefield): no creature can block it (CR 509.1b).
    /// Printed only (Slither Blade, Triton Shorestalker, Mist-Cloaked Herald); lost with its
    /// abilities like every keyword.
    CantBeBlocked,
    /// Lifelink (CR 702.15, XMage `LifelinkAbility`): damage dealt by this source also causes
    /// its controller to gain that much life. Only valid as a keyword of XMage's
    /// `SoldierLifelinkToken` (`TokenDefinition::soldier_lifelink`), whose only damage is
    /// combat damage.
    Lifelink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duration {
    EndOfTurn,
    /// Until the controller's next turn begins (CR 611.2b).
    UntilYourNextTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnCondition {
    YourTurn,
    OtherPlayersTurn,
}

impl CardDefinition {
    pub fn validate(&self) -> Result<(), String> {
        // An Adventure spell exists only as an adventurer card's adventure face.
        if self.subtypes.contains(&adventure_subtype()) {
            return Err(
                "the Adventure subtype is only valid on an adventurer card's adventure face".into(),
            );
        }
        // Planeswalkers (loyalty, loyalty abilities, damage removing loyalty) are modeled only
        // for the supported exact shapes; any other planeswalker fails closed.
        if self.card_types.contains(&CardType::Planeswalker) && !is_planeswalker_card(self) {
            return Err(
                "planeswalkers are only supported in an exact supported shape (Sarkhan Unbroken)"
                    .into(),
            );
        }
        // A supported planeswalker is an exact, whole-card shape (`is_planeswalker_card`); the
        // generic per-ability shape rules (which predate loyalty abilities) do not apply to
        // it. Its tokens are still validated.
        if is_planeswalker_card(self) {
            for ability in &self.abilities {
                for effect in &ability.effects {
                    if let Effect::CreateToken { token, .. } = effect {
                        token.validate()?;
                    }
                }
            }
            return Ok(());
        }
        self.validate_characteristics()?;
        validate_other_face(self)
    }

    /// This definition with only `face`'s characteristics (CR 712.8d-e): the front face is the
    /// definition without its other face, the back face is the modal double-faced card's back.
    /// `None` if `face` is the back of a card that is not modal double-faced.
    pub fn modal_face(&self, face: CardFace) -> Option<CardDefinition> {
        match (face, self.other_face.as_deref()) {
            (CardFace::Front, Some(OtherFace::ModalBack(_))) => Some(self.front_face()),
            (CardFace::Back, Some(OtherFace::ModalBack(back))) => Some(back.clone()),
            _ => None,
        }
    }

    /// This definition without its other face: the characteristics a two-faced card has on
    /// the stack or battlefield when its front face (or its adventurer card, not the adventure)
    /// was chosen.
    pub fn front_face(&self) -> CardDefinition {
        let mut front = self.clone();
        front.other_face = None;
        front
    }

    /// The adventure face of an adventurer card.
    pub fn adventure_face(&self) -> Option<&CardDefinition> {
        match self.other_face.as_deref() {
            Some(OtherFace::Adventure(adventure)) => Some(adventure),
            _ => None,
        }
    }

    fn validate_characteristics(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("card name cannot be empty".into());
        }
        if self.card_types.is_empty() {
            return Err("card must have at least one card type".into());
        }
        if self.abilities.is_empty() {
            return Err("card must have at least one ability".into());
        }
        let x_symbols = self
            .mana_cost
            .iter()
            .filter(|symbol| **symbol == ManaSymbol::X)
            .count();
        let x_spell = self.abilities.iter().any(is_x_spell);
        let x_token_spell = self.abilities.iter().any(is_x_token_spell);
        if x_spell
            && (self.card_types != [CardType::Sorcery]
                || self.abilities.len() != 1
                || x_symbols != 1)
        {
            return Err("X-spell shapes are only valid as the single ability of a sorcery whose mana cost has exactly one {X}".into());
        }
        // Convoke (`is_convoke_ability`) is only valid as the first ability of an instant or
        // sorcery whose other ability is one of the convoke spell shapes below.
        let convoke_parts = self
            .abilities
            .iter()
            .filter(|ability| ability.effects.contains(&Effect::Convoke))
            .count();
        let convoke = convoke_parts > 0;
        if convoke
            && !(convoke_parts == 1
                && self.abilities.len() == 2
                && is_convoke_ability(&self.abilities[0])
                && matches!(
                    self.card_types.as_slice(),
                    [CardType::Instant] | [CardType::Sorcery]
                )
                && (is_x_token_spell(&self.abilities[1])
                    || is_chord_of_calling_spell(&self.abilities[1])
                    || is_clever_concealment_card(self)))
        {
            return Err("convoke is only valid as the first ability of an instant or sorcery whose spell ability is the X-token or the X creature-search shape, or Clever Concealment's phase-out".into());
        }
        let spell_abilities = self.abilities.len() - usize::from(convoke);
        if x_token_spell
            && (!matches!(
                self.card_types.as_slice(),
                [CardType::Instant] | [CardType::Sorcery]
            ) || spell_abilities != 1
                || x_symbols != 1)
        {
            return Err("the X-token spell shape is only valid as the single ability (after convoke) of an instant or sorcery whose mana cost has exactly one {X}".into());
        }
        let chord = self.abilities.iter().any(is_chord_of_calling_spell);
        if chord && (!convoke || x_symbols != 1) {
            return Err("the X creature-search spell shape is only valid after convoke on an instant or sorcery whose mana cost has exactly one {X}".into());
        }
        let x_etb_tokens = self.abilities.iter().any(is_etb_x_tokens_trigger);
        if x_etb_tokens
            && (x_symbols != 1
                || self.card_types.iter().any(|kind| {
                    matches!(kind, CardType::Instant | CardType::Sorcery | CardType::Land)
                }))
        {
            return Err("the X-token ETB trigger shape is only valid on a permanent card whose mana cost has exactly one {X}".into());
        }
        let ravenous = x_symbols == 1 && is_jacked_rabbit_card(self);
        // For the Common Good ({X}{X}{G}): each {X} is paid as X generic (CR 107.3).
        let common_good = x_symbols == 2 && is_for_the_common_good_card(self);
        if x_symbols > 0
            && !x_spell
            && !x_token_spell
            && !x_etb_tokens
            && !chord
            && !ravenous
            && !common_good
        {
            return Err("{X} mana costs require exactly Finale of Devastation's, Subterranean Tremors', the X-token spell, or the X-token ETB trigger shape".into());
        }
        let token_spell = self.abilities.iter().any(is_token_spell);
        if token_spell
            && (!matches!(
                self.card_types.as_slice(),
                [CardType::Instant] | [CardType::Sorcery]
            ) || self.abilities.len() != 1)
        {
            return Err("the token spell shape is only valid as the single ability of an instant or sorcery".into());
        }
        for ability in &self.abilities {
            let mentions_x = cost_mentions_x(&ability.cost)
                || ability.effects.iter().any(|effect| {
                    effect_mentions_x(effect)
                        && !((is_x_spell(ability)
                            || is_x_token_spell(ability)
                            || is_etb_x_tokens_trigger(ability)
                            || is_chord_of_calling_spell(ability))
                            && is_x_spell_effect(effect))
                });
            if mentions_x {
                return Err("{X} and X-dependent effects are only valid inside Finale of Devastation's, Subterranean Tremors', or the X-token spell shape".into());
            }
            if ability_mentions_hybrid(ability)
                && !(is_wooded_bastion_filter_ability(ability) && is_wooded_bastion_card(self))
            {
                return Err("hybrid {G/W} mana is only valid in a card's printed mana cost or Wooded Bastion's filter mana abilities".into());
            }
            if ability_mentions_claim_jumper_parts(ability)
                && !(is_claim_jumper_trigger(ability) && is_claim_jumper_card(self))
            {
                return Err("the opponent-controls-more-lands condition and the repeated search are only valid in Claim Jumper's ETB trigger".into());
            }
        }
        for ability in &self.abilities {
            // Every EntryReplacement, including AlwaysTapped, lives only inside SelfEntry, so
            // this rule is what restricts AlwaysTapped to an unconditional Replacement ability.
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
            if ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::SelfEntry {
                        replacement: EntryReplacement::WithCounters { amount: 0, .. }
                    }
                )
            }) {
                return Err("entering with counters requires at least one counter".into());
            }
            if ability.kind == AbilityKind::Replacement
                && !ability
                    .effects
                    .iter()
                    .all(|effect| matches!(effect, Effect::SelfEntry { .. }))
                && !(is_jacked_rabbit_card(self)
                    && ability.effects == [Effect::EntersWithXPlusOneCounters])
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
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::DoesNotUntapDuringControllersUntapStep))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("does-not-untap requires an unconditional targetless static ability with no cost".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::GrantKeywordToCreatures { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || !is_keyword_grant_set(&ability.effects))
            {
                return Err("creature keyword grants require an unconditional targetless static ability with no cost whose effects all grant distinct keywords to the same creatures".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::GrantAbilityToControlledLands { .. }))
                && (ability.kind != AbilityKind::Static
                    || ability.cost != Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || !matches!(
                        ability.effects.as_slice(),
                        [Effect::GrantAbilityToControlledLands { ability }]
                            if is_land_treasure_ability(ability)
                    ))
            {
                return Err("land ability grants require an unconditional targetless static ability with no cost whose single effect grants exactly {T}: Create a Treasure token".into());
            }
            let attack_steal_parts = ability.trigger.as_ref().is_some_and(|trigger| {
                trigger.event == TriggerEvent::OpponentCreaturesAttackYouUnblocked
            }) || ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::PlayerDrawsCards { .. } | Effect::GainControlOfSource { .. }
                )
            });
            if attack_steal_parts && !is_attack_steal_trigger(ability) {
                return Err("opponent-attack control-change triggers require exactly Coveted Jewel's shape: an unconditional controller-scoped targetless trigger whose effects are the active player drawing at least one card, gaining control of the source, then untapping it".into());
            }
            let spell_parts = ability.kind == AbilityKind::Spell
                && (!ability.targets.is_empty()
                    || ability
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, Effect::Modal { .. })))
                || ability.effects.iter().any(is_removal_spell_effect)
                || ability.effects.iter().any(|effect| {
                    matches!(effect, Effect::Modal { modes } if modes
                        .iter()
                        .any(|mode| mode.effects.iter().any(is_removal_spell_effect)))
                });
            validate_phase_channel_aura_parts(self, ability)?;
            validate_land_trigger_overload_parts(self, ability)?;
            validate_vehicle_historic_parts(self, ability)?;
            validate_cube_rings_parts(self, ability)?;
            validate_lands_family_parts(self, ability)?;
            validate_upkeep_draw_parts(self, ability)?;
            validate_alt_cost_modal_parts(self, ability)?;
            validate_random_spell_parts(self, ability)?;
            validate_jeskas_will_parts(self, ability)?;
            validate_ring_carnosaur_parts(self, ability)?;
            validate_hanweir_parts(self, ability)?;
            validate_etali_parts(self, ability)?;
            validate_urzas_saga_parts(self, ability)?;
            validate_planeswalker_parts(self, ability)?;
            validate_zoological_study_parts(self, ability)?;
            validate_portal_key_forge_parts(self, ability)?;
            validate_entry_statics_parts(self, ability)?;
            validate_conditional_mana_parts(self, ability)?;
            validate_cda_power_toughness_parts(self, ability)?;
            validate_cabaretti_charm_parts(self, ability)?;
            validate_keyword_target_parts(self, ability)?;
            validate_halo_fountain_parts(self, ability)?;
            validate_etb_count_parts(ability)?;
            validate_flail_fanatic_vaultborn_parts(self, ability)?;
            let alt_cost_modal_spell =
                is_alt_cost_modal_spell(ability) && is_alt_cost_modal_card(self);
            let random_spell = is_random_spell(ability) && is_random_spell_card(self);
            let jeskas_will_spell = is_jeskas_will_spell(ability) && is_jeskas_will_card(self);
            let zoological_study_spell =
                is_zoological_study_spell(ability) && is_zoological_study_card(self);
            let hare_raising_spell = is_hare_raising_spell(ability) && is_hare_raising_card(self);
            let counter_spell =
                is_counter_target_spell(ability) && is_counter_target_spell_card(self);
            let modal_charm_spell = (is_cabaretti_charm_spell(ability)
                && is_cabaretti_charm_card(self))
                || (is_pawpatch_formation_spell(ability) && is_pawpatch_formation_card(self));
            if ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::ExileTarget
                        | Effect::ExileTargetControllerGainsLifeEqualPower
                        | Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped
                )
            }) && !(is_exile_removal_spell(ability) && is_exile_removal_card(self))
            {
                return Err(
                    "exile-target effects are only valid in Swords to Plowshares' or Path to Exile's shape"
                        .into(),
                );
            }
            if ability.effects.contains(&Effect::CounterTargetSpell) && !counter_spell {
                return Err(
                    "counter target spell is only valid in Counterspell's or Negate's shape".into(),
                );
            }
            if spell_parts
                && !counter_spell
                && !alt_cost_modal_spell
                && !random_spell
                && !jeskas_will_spell
                && !zoological_study_spell
                && !hare_raising_spell
                && !modal_charm_spell
                && !is_removal_spell(ability)
                && !is_aura_attach_land_spell(ability)
                && !is_aura_attach_forest_spell(ability)
                && !is_boseiju_channel_ability(ability)
                && !is_vandalblast_card_spell(self, ability)
                && !is_for_the_common_good_card(self)
                && !is_clever_concealment_card(self)
            {
                return Err("targeted and modal spells require exactly one of Beast Within's, Abrade's, or Chaos Warp's shapes: destroy target permanent and its controller creates a token; choose one of damage to target creature or destroy target artifact; or shuffle target permanent into its owner's library and reveal the top card".into());
            }
            if is_removal_spell(ability)
                && !(is_krosan_grip_card(self)
                    || (self.card_types == [CardType::Instant] && self.abilities.len() == 1))
            {
                return Err(
                    "removal spell shapes are only valid as the single ability of an instant (Krosan Grip: after its split second ability)"
                        .into(),
                );
            }
            if ability.effects.iter().any(mentions_utility_or_split_second) {
                let heroic = is_heroic_intervention_spell(ability)
                    && self.card_types == [CardType::Instant]
                    && self.abilities.len() == 1;
                let commune = is_commune_with_dinosaurs_spell(ability)
                    && self.card_types == [CardType::Sorcery]
                    && self.abilities.len() == 1;
                let raise = is_raise_the_past_spell(ability)
                    && self.card_types == [CardType::Sorcery]
                    && self.abilities.len() == 1;
                let split_second = is_split_second_ability(ability) && is_krosan_grip_card(self);
                if !(heroic || commune || raise || split_second) {
                    return Err("grant-until-end-of-turn, split second, look-and-pick, and return-all-from-graveyard effects require exactly Heroic Intervention's instant, Krosan Grip's split second ability, or Commune with Dinosaurs' or Raise the Past's sorcery shape".into());
                }
            }
            let untimely_malfunction_spell =
                is_untimely_malfunction_spell(ability) && is_untimely_malfunction_card(self);
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::Modal { .. } | Effect::BoostTarget { .. }))
                && !is_modal_draw_or_boost_trigger(ability)
                && !is_modal_damage_or_destroy_artifact_spell(ability)
                && !untimely_malfunction_spell
                && !jeskas_will_spell
                && !modal_charm_spell
                && !(is_harvestrite_host_trigger(ability) && is_harvestrite_host_card(self))
                && !(ability.effects == [warren_warleader_attack_modes()]
                    && is_warren_warleader_card(self))
            {
                return Err("modal effects and target boosts require exactly The Mightstone and Weakstone's shape: an unconditional controller-scoped targetless ETB trigger whose single effect chooses between drawing at least one card and target creature getting +X/+Y until end of turn".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::AddRestrictedMana { .. }))
                && !is_restricted_mana_ability(ability)
            {
                return Err("restricted mana requires an unconditional {T} mana ability whose single effect adds at least one colorless mana".into());
            }
            if let Some(trigger) = &ability.trigger
                && matches!(trigger.event, TriggerEvent::ControlledCreatureEnters { .. })
                && (ability.kind != AbilityKind::Triggered
                    || ability.cost != Cost::None
                    || trigger.condition.is_some()
                    || trigger.scope != TriggerScope::Controller
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || !matches!(ability.effects.as_slice(), [Effect::DrawCards { amount }] if *amount > 0))
            {
                return Err("controlled-creature-enters triggers require an unconditional controller-scoped targetless trigger whose single effect draws at least one card".into());
            }
            let metalcraft_trigger = ability.trigger.as_ref().is_some_and(|trigger| {
                condition_mentions_artifact_count(trigger.condition.as_ref())
            });
            let metalcraft_activation =
                condition_mentions_artifact_count(ability.activation_condition.as_ref());
            if ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::SelfEntry {
                        replacement: EntryReplacement::TappedUnless { condition }
                    } if condition_mentions_artifact_count(Some(condition))
                )
            }) {
                return Err("controls-artifacts conditions are not valid entry conditions".into());
            }
            if metalcraft_trigger && !is_metalcraft_upkeep_life_gain(ability) {
                return Err("controls-artifacts intervening-if requires a controller-scoped upkeep trigger with no cost or targets whose single effect is gaining at least 1 life".into());
            }
            if metalcraft_activation && !is_metalcraft_tutor(ability) {
                return Err("controls-artifacts activation conditions require an untargeted activated ability costing {N}, {T}, and sacrificing the source whose single effect searches for an artifact card to hand".into());
            }
            if let Some(token) = ability.effects.iter().find_map(|effect| match effect {
                Effect::CreateToken { token, .. } => Some(token),
                _ => None,
            }) {
                let etb_tokens =
                    is_etb_creature_tokens_trigger(ability) && is_etb_tokens_creature_card(self);
                if !is_costed_token_activation(ability)
                    && !is_token_spell(ability)
                    && !is_halo_fountain_card(self)
                    && !etb_tokens
                {
                    return Err("token creation requires an untargeted unconditional activated ability costing {mana}, {T}, and one additional cost whose single effect creates one token (or a creature's plain ETB trigger creating creature tokens)".into());
                }
                token.validate()?;
            }
            if matches!(ability.kind, AbilityKind::Triggered) != ability.trigger.is_some() {
                return Err("triggered abilities must have exactly one trigger".into());
            }
            if ability.kind == AbilityKind::Triggered && ability.cost != Cost::None {
                return Err("triggered abilities cannot have activation costs".into());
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
            let targeted_activation = ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::UntapTarget
                        | Effect::GainAbilityTarget { .. }
                        | Effect::ReturnFromGraveyardToHandTarget
                        | Effect::DealDamageToTarget { .. }
                )
            });
            if targeted_activation
                && !hare_raising_spell
                && (ability.kind != AbilityKind::Activated
                    || ability.cost == Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || ability.targets.len() != 1
                    || ability.effects.len() != 1)
            {
                return Err("targeted activated effects require an unconditional activated ability with a cost, exactly one target, and exactly one effect".into());
            }
            let targetless_activation = ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::DestroyAll { .. }
                        | Effect::PutFromHandOntoBattlefield { .. }
                        | Effect::SearchLibraryPutInHand { .. }
                )
            });
            // Put-from-hand effects are also the resolution of ETB triggers
            // (Ghalta) with no cost.
            let triggered_put_from_hand = ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::PutFromHandOntoBattlefield { .. }))
                && ability.kind == AbilityKind::Triggered
                && ability.cost == Cost::None
                && ability.trigger.is_some()
                && ability.activation_condition.is_none()
                && ability.targets.is_empty()
                && ability.effects.len() == 1;
            if targetless_activation
                && !random_spell
                && !((ability.kind == AbilityKind::Activated
                    && ability.cost != Cost::None
                    && ability.trigger.is_none()
                    && (ability.activation_condition.is_none() || metalcraft_activation)
                    && ability.targets.is_empty()
                    && ability.effects.len() == 1)
                    || triggered_put_from_hand)
            {
                return Err("targetless activated effects require an unconditional targetless activated ability with a cost and exactly one effect".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::UntapSource))
                && !is_attack_steal_trigger(ability)
                && (ability.kind != AbilityKind::Triggered
                    || ability.cost != Cost::None
                    || ability.trigger.is_none()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("untap-source effects require a triggered ability with no cost and exactly one effect".into());
            }
            if ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::DoIfCostPaid { .. }))
                && (ability.kind != AbilityKind::Triggered
                    || ability.cost != Cost::None
                    || ability.trigger.is_none()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1)
            {
                return Err("do-if-cost-paid effects require a triggered ability with no cost and exactly one effect".into());
            }
            if ability.effects.iter().any(|effect| {
                matches!(effect, Effect::DoIfCostPaid { effect, .. } if !matches!(**effect, Effect::UntapSource | Effect::CopyTriggeringAbility))
            }) {
                return Err("do-if-cost-paid inner effects must be untap-source or copy-that-ability".into());
            }
            if let Some(trigger) = &ability.trigger
                && trigger.scope == TriggerScope::EachPlayer
                && trigger.event != TriggerEvent::BeginningOfFirstMain
            {
                return Err(
                    "each-player trigger scope is only valid for beginning-of-first-main triggers"
                        .into(),
                );
            }
            if let Some(Effect::AddManaForEachControlledPermanent {
                mana,
                player,
                card_types,
            }) = ability
                .effects
                .iter()
                .find(|effect| matches!(effect, Effect::AddManaForEachControlledPermanent { .. }))
                && (ability.kind != AbilityKind::Triggered
                    || ability.cost != Cost::None
                    || ability.trigger.is_none()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1
                    || matches!(mana, ManaSymbol::Generic(_))
                    || !matches!(
                        player,
                        AffectedPlayer::Controller | AffectedPlayer::ActivePlayer
                    )
                    || card_types.is_empty())
            {
                return Err("mana-for-each-permanent requires a single-effect untargeted triggered ability, a non-generic mana symbol, the controller or active player, and at least one card type".into());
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
                // Crop Rotation's additional "sacrifice a land" spell cost.
                Cost::SacrificeTarget { .. }
                    if !(matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated)
                        || is_crop_rotation_spell(ability) && is_crop_rotation_card(self)) =>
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

/// Coveted Jewel's "whenever one or more creatures an opponent controls attack you and aren't
/// blocked, that player draws N cards and gains control of this. Untap it.": an
/// unconditional, controller-scoped, targetless, cost-free trigger on
/// `OpponentCreaturesAttackYouUnblocked` whose effects are exactly, in XMage's order, the
/// active player drawing N >= 1 cards, the active player gaining control of the source, and
/// untapping the source.
pub fn is_attack_steal_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::OpponentCreaturesAttackYouUnblocked,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && matches!(
            ability.effects.as_slice(),
            [
                Effect::PlayerDrawsCards {
                    player: AffectedPlayer::ActivePlayer,
                    amount,
                },
                Effect::GainControlOfSource {
                    player: AffectedPlayer::ActivePlayer,
                },
                Effect::UntapSource,
            ] if *amount > 0
        )
}

/// XMage's `TargetCreaturePermanent()`: exactly one creature permanent on the battlefield,
/// any controller.
pub fn creature_permanent_target() -> TargetSpec {
    TargetSpec {
        zones: vec![Zone::Battlefield],
        filter: ObjectFilter {
            controller: None,
            owner: None,
            card_types: vec![CardType::Creature],
            subtypes: vec![],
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
    }
}

/// The Mightstone and Weakstone's "When this enters, choose one — • Draw N cards. • Target
/// creature gets +X/+Y until end of turn.": an unconditional, controller-scoped, targetless,
/// cost-free ETB trigger whose single effect is a `Modal` with exactly those two modes in that
/// order (draw N >= 1 with no targets; `BoostTarget` until end of turn with exactly one
/// `creature_permanent_target`).
pub fn is_modal_draw_or_boost_trigger(ability: &Ability) -> bool {
    let [Effect::Modal { modes }] = ability.effects.as_slice() else {
        return false;
    };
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
        && matches!(
            modes.as_slice(),
            [draw, boost]
                if draw.targets.is_empty()
                    && matches!(draw.effects.as_slice(), [Effect::DrawCards { amount }] if *amount > 0)
                    && boost.targets == [creature_permanent_target()]
                    && matches!(
                        boost.effects.as_slice(),
                        [Effect::BoostTarget { duration: Duration::EndOfTurn, .. }]
                    )
        )
}

/// Effects that exist only inside the removal-spell shapes (`is_removal_spell`).
pub fn is_removal_spell_effect(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::DestroyTarget
            | Effect::CreateTokenForTargetController { .. }
            | Effect::ShuffleTargetIntoOwnersLibrary
            | Effect::OwnerRevealsTopPermanentOntoBattlefield
    )
}

/// XMage's `TargetPermanent()`: exactly one permanent on the battlefield, any controller.
pub fn any_permanent_target() -> TargetSpec {
    TargetSpec {
        zones: vec![Zone::Battlefield],
        filter: ObjectFilter {
            controller: None,
            owner: None,
            card_types: vec![],
            subtypes: vec![],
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
    }
}

/// XMage's `TargetArtifactPermanent()`: exactly one artifact permanent, any controller.
pub fn artifact_permanent_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.card_types = vec![CardType::Artifact];
    target
}

/// A spell ability (no trigger, cost, or activation condition).
fn is_plain_spell_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Spell
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
}

/// Beast Within's "Destroy target permanent. Its controller creates a 3/3 green Beast creature
/// token.": a spell with exactly one `any_permanent_target` whose effects are, in XMage's
/// order, `DestroyTarget` then the target's controller creating exactly one valid creature
/// token.
pub fn is_destroy_and_beast_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [any_permanent_target()]
        && matches!(
            ability.effects.as_slice(),
            [
                Effect::DestroyTarget,
                Effect::CreateTokenForTargetController { token, amount: 1 },
            ] if token.validate().is_ok() && token.abilities.is_empty()
        )
}

/// Abrade's "Choose one — • Abrade deals N damage to target creature. • Destroy target
/// artifact.": a targetless spell whose single effect is a `Modal` with exactly those two modes
/// in XMage's order (N >= 1 damage to one `creature_permanent_target`; `DestroyTarget` of one
/// `artifact_permanent_target`).
pub fn is_modal_damage_or_destroy_artifact_spell(ability: &Ability) -> bool {
    let [Effect::Modal { modes }] = ability.effects.as_slice() else {
        return false;
    };
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            modes.as_slice(),
            [damage, destroy]
                if damage.targets == [creature_permanent_target()]
                    && matches!(damage.effects.as_slice(), [Effect::DealDamageToTarget { amount }] if *amount > 0)
                    && destroy.targets == [artifact_permanent_target()]
                    && destroy.effects == [Effect::DestroyTarget]
        )
}

/// Chaos Warp's "The owner of target permanent shuffles it into their library, then reveals
/// the top card of their library. If it's a permanent card, they put it onto the
/// battlefield.": a spell with exactly one `any_permanent_target` whose effects are exactly
/// `ShuffleTargetIntoOwnersLibrary` then `OwnerRevealsTopPermanentOntoBattlefield`.
pub fn is_chaos_warp_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [any_permanent_target()]
        && ability.effects
            == [
                Effect::ShuffleTargetIntoOwnersLibrary,
                Effect::OwnerRevealsTopPermanentOntoBattlefield,
            ]
}

/// XMage's `TargetPermanent(StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT)`: exactly
/// one artifact or enchantment permanent (an artifact enchantment qualifies once), any
/// controller.
pub fn artifact_or_enchantment_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.card_types = vec![CardType::Artifact, CardType::Enchantment];
    target
}

/// Krosan Grip's "Destroy target artifact or enchantment.": a spell with exactly one
/// `artifact_or_enchantment_target` whose single effect is `DestroyTarget`.
pub fn is_krosan_grip_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [artifact_or_enchantment_target()]
        && ability.effects == [Effect::DestroyTarget]
}

/// The static ability "Split second": unconditional, costless, targetless, whose single
/// effect is `SplitSecond`.
pub fn is_split_second_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects == [Effect::SplitSecond]
}

/// Chord of Calling's "Search your library for a creature card with mana value X or less, put
/// it onto the battlefield, then shuffle.": a targetless plain spell whose single effect is
/// `SearchLibraryPutWithManaValueAtMostX` of creature cards.
pub fn is_chord_of_calling_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::SearchLibraryPutWithManaValueAtMostX {
                card_types: vec![CardType::Creature],
            }]
}

/// Farmer Cotton's whole-card shape: a permanent card whose mana cost has exactly one `{X}` and
/// whose only ability is the X-token ETB trigger (`is_etb_x_tokens_trigger`).
pub fn is_x_cost_etb_tokens_card(card: &CardDefinition) -> bool {
    !card
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery | CardType::Land))
        && card
            .mana_cost
            .iter()
            .filter(|symbol| **symbol == ManaSymbol::X)
            .count()
            == 1
        && matches!(card.abilities.as_slice(), [ability] if is_etb_x_tokens_trigger(ability))
}

/// March of the Multitudes' and Chord of Calling's whole-card shape: an instant or sorcery
/// whose mana cost has exactly one `{X}`, with convoke then the X-token spell
/// (`is_x_token_spell`) or Chord of Calling's spell (`is_chord_of_calling_spell`, instants
/// only).
pub fn is_convoke_x_spell_card(card: &CardDefinition) -> bool {
    card.mana_cost
        .iter()
        .filter(|symbol| **symbol == ManaSymbol::X)
        .count()
        == 1
        && match card.abilities.as_slice() {
            [convoke, spell] if is_convoke_ability(convoke) => {
                (is_x_token_spell(spell)
                    && matches!(
                        card.card_types.as_slice(),
                        [CardType::Instant] | [CardType::Sorcery]
                    ))
                    || (is_chord_of_calling_spell(spell) && card.card_types == [CardType::Instant])
            }
            _ => false,
        }
}

/// The convoke static ability (`Effect::Convoke`).
pub fn is_convoke_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects == [Effect::Convoke]
}

/// The card has convoke: one of its abilities is the convoke static ability.
pub fn has_convoke(card: &CardDefinition) -> bool {
    card.abilities.iter().any(is_convoke_ability)
}

/// Krosan Grip: an instant with exactly the split second static ability then its
/// `is_krosan_grip_spell` spell ability (the order of its XMage constructor).
pub fn is_krosan_grip_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && matches!(
            card.abilities.as_slice(),
            [split, spell] if is_split_second_ability(split) && is_krosan_grip_spell(spell)
        )
}

/// One of the four targeted removal-spell shapes.
pub fn is_removal_spell(ability: &Ability) -> bool {
    is_exile_removal_spell(ability)
        || is_destroy_and_beast_spell(ability)
        || is_modal_damage_or_destroy_artifact_spell(ability)
        || is_chaos_warp_spell(ability)
        || is_krosan_grip_spell(ability)
}

/// Effects that exist only inside the utility-spell shapes (`is_utility_spell`).
pub fn is_utility_spell_effect(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn { .. }
            | Effect::LookAtTopCardsPickToHandRestToBottom { .. }
            | Effect::ReturnCreatureCardsFromGraveyardToBattlefield { .. }
    )
}

/// Heroic Intervention's "Permanents you control gain hexproof and indestructible until end of
/// turn.": a targetless spell whose effects are exactly the hexproof grant then the
/// indestructible grant.
pub fn is_heroic_intervention_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                    keyword: Keyword::Hexproof,
                },
                Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                    keyword: Keyword::Indestructible,
                },
            ]
}

/// Commune with Dinosaurs' filter: "a Dinosaur or land card".
pub fn dinosaur_or_land_filter() -> CardTypeOrSubtypeFilter {
    CardTypeOrSubtypeFilter {
        card_types: vec![CardType::Land],
        subtypes: vec![Subtype::Named("Dinosaur".into())],
    }
}

/// Commune with Dinosaurs' "Look at the top five cards of your library. You may reveal a
/// Dinosaur or land card from among them and put it into your hand. Put the rest on the bottom
/// of your library in any order.": a targetless spell whose single effect is exactly the
/// five-card look with `dinosaur_or_land_filter`.
pub fn is_commune_with_dinosaurs_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::LookAtTopCardsPickToHandRestToBottom {
                count: 5,
                filter: dinosaur_or_land_filter(),
            }]
}

/// Vitalize's "Untap all creatures you control." (`UntapAllControllerEffect(
/// StaticFilters.FILTER_PERMANENT_CREATURE, ...)`: every creature its controller controls on
/// resolution untaps): a targetless spell whose single effect is
/// `UntapAllControlledCreatures`.
pub fn is_vitalize_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects == [Effect::UntapAllControlledCreatures]
}

/// Raise the Past's "Return all creature cards with mana value 2 or less from your graveyard
/// to the battlefield.": a targetless spell whose single effect is
/// `ReturnCreatureCardsFromGraveyardToBattlefield` with maximum mana value 2.
pub fn is_raise_the_past_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::ReturnCreatureCardsFromGraveyardToBattlefield {
                maximum_mana_value: 2,
            }]
}

/// One of the utility-spell shapes: Heroic Intervention and Vitalize (instants), Commune with
/// Dinosaurs and Raise the Past (sorceries).
pub fn is_utility_spell(ability: &Ability) -> bool {
    is_heroic_intervention_spell(ability)
        || is_commune_with_dinosaurs_spell(ability)
        || is_vitalize_spell(ability)
        || is_raise_the_past_spell(ability)
}

/// The utility-spell shapes cast as instants (`is_utility_spell`).
pub fn is_instant_utility_spell(ability: &Ability) -> bool {
    is_heroic_intervention_spell(ability) || is_vitalize_spell(ability)
}

/// An effect or any effect nested inside it is a utility-spell effect or `SplitSecond`.
fn mentions_utility_or_split_second(effect: &Effect) -> bool {
    is_utility_spell_effect(effect)
        || matches!(effect, Effect::SplitSecond)
        || match effect {
            Effect::DoIfCostPaid { effect, .. } => mentions_utility_or_split_second(effect),
            Effect::IfXAtLeast { effects, .. } => {
                effects.iter().any(mentions_utility_or_split_second)
            }
            Effect::Modal { modes } => modes
                .iter()
                .any(|mode| mode.effects.iter().any(mentions_utility_or_split_second)),
            _ => false,
        }
}

/// Effects that exist only inside the X-spell shapes (`is_x_spell`), at any nesting depth.
pub fn is_x_spell_effect(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { .. }
            | Effect::SearchLibraryPutWithManaValueAtMostX { .. }
            | Effect::IfXAtLeast { .. }
            | Effect::BoostControlledCreaturesByXUntilEndOfTurn
            | Effect::DamageEachCreatureX { .. }
            | Effect::CreateTokensByX { .. }
    )
}

/// XMage's `FilterArtifactPermanent("all artifacts")` as a `DestroyAll` filter: every artifact
/// permanent, any controller, tokens included.
pub fn all_artifacts_filter() -> PermanentFilter {
    PermanentFilter {
        controller: ControllerPredicate::Any,
        token: false,
        untapped: false,
        card_types: vec![CardType::Artifact],
        excluded_subtypes: vec![],
        minimum_mana_value: None,
    }
}

/// Finale of Devastation's "Search your library and/or graveyard for a creature card with mana
/// value X or less and put it onto the battlefield. If you search your library this way,
/// shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until end of
/// turn.": a targetless spell whose effects are exactly the creature-card search then one
/// `IfXAtLeast` (threshold >= 1) of the +X/+X boost followed by the haste grant.
pub fn is_finale_of_devastation_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [
                Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { card_types },
                Effect::IfXAtLeast { threshold, effects },
            ] if card_types == &[CardType::Creature]
                && *threshold > 0
                && effects.as_slice()
                    == [
                        Effect::BoostControlledCreaturesByXUntilEndOfTurn,
                        Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                            keyword: Keyword::Haste,
                        },
                    ]
        )
}

/// Subterranean Tremors' "deals X damage to each creature without flying. If X is 4 or more,
/// destroy all artifacts. If X is 8 or more, create an 8/8 red Lizard creature token.": a
/// targetless spell whose effects are exactly X damage to each creature without flying, an
/// `IfXAtLeast` (threshold >= 1) destroying all artifacts (`all_artifacts_filter`, regeneration
/// allowed), then an `IfXAtLeast` (threshold >= 1) creating one valid ability-less creature
/// token for the controller.
pub fn is_subterranean_tremors_spell(ability: &Ability) -> bool {
    let [
        Effect::DamageEachCreatureX {
            except_keyword: Some(Keyword::Flying),
        },
        Effect::IfXAtLeast {
            threshold: destroy_threshold,
            effects: destroy,
        },
        Effect::IfXAtLeast {
            threshold: token_threshold,
            effects: create,
        },
    ] = ability.effects.as_slice()
    else {
        return false;
    };
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && *destroy_threshold > 0
        && *token_threshold > 0
        && destroy.as_slice()
            == [Effect::DestroyAll {
                filter: all_artifacts_filter(),
                no_regen: false,
            }]
        && matches!(
            create.as_slice(),
            [Effect::CreateToken { token, amount: 1 }]
                if token.validate().is_ok() && token.abilities.is_empty()
        )
}

/// One of the two X-sorcery shapes.
pub fn is_x_spell(ability: &Ability) -> bool {
    is_finale_of_devastation_spell(ability) || is_subterranean_tremors_spell(ability)
}

/// A token a spell may create: a valid creature token without non-keyword abilities, or
/// exactly the Forest Dryad land creature (whose only ability is its Forest mana ability).
fn is_plain_creature_token(token: &TokenDefinition) -> bool {
    token.validate().is_ok()
        && (token.abilities.is_empty() || *token == TokenDefinition::forest_dryad())
}

/// "Create <N> <token>." as a whole spell (Hop to It's three Rabbits): a targetless plain
/// spell whose single effect is `CreateToken` of one to many valid creature tokens.
pub fn is_token_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [Effect::CreateToken { token, amount }] if *amount > 0 && is_plain_creature_token(token)
        )
}

/// "Create X <token>." optionally followed by "Creatures you control gain indestructible until
/// end of turn." (Secure the Wastes, Awaken the Woods' creature tokens, Grand Crescendo): a
/// targetless plain spell whose effects are `CreateTokensByX` of a valid token, then
/// optionally the indestructible grant to creatures the controller controls (which includes
/// the tokens just created).
pub fn is_x_token_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && match ability.effects.as_slice() {
            [Effect::CreateTokensByX { token }] => is_plain_creature_token(token),
            [
                Effect::CreateTokensByX { token },
                Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                    keyword: Keyword::Indestructible,
                },
            ] => is_plain_creature_token(token),
            _ => false,
        }
}

/// An unconditional, controller-scoped, cost-free, targetless "when this enters" trigger whose
/// effects are exactly `effects`.
fn is_plain_etb_trigger_with(ability: &Ability, effects: impl FnOnce(&[Effect]) -> bool) -> bool {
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
        && effects(&ability.effects)
}

/// Hare Apparent's "When this creature enters, create a number of <token> equal to the number
/// of other creatures you control named <name>.": a plain ETB trigger whose single effect is
/// `CreateTokensPerOtherControlledCreatureNamed` of a valid ability-less creature token and a
/// nonempty name.
pub fn is_etb_named_count_token_trigger(ability: &Ability) -> bool {
    is_plain_etb_trigger_with(ability, |effects| {
        matches!(
            effects,
            [Effect::CreateTokensPerOtherControlledCreatureNamed { token, name }]
                if is_plain_creature_token(token)
                    && token.abilities.is_empty()
                    && !name.trim().is_empty()
        )
    })
}

/// Craterhoof Behemoth's "When this enters, creatures you control gain <keyword> and get
/// +X/+X until end of turn, where X is the number of creatures you control.": a plain ETB
/// trigger whose effects are exactly the keyword grant then the per-creature boost.
pub fn is_controlled_creatures_overrun_trigger(ability: &Ability) -> bool {
    is_plain_etb_trigger_with(ability, |effects| {
        matches!(
            effects,
            [
                Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. },
                Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn,
            ]
        )
    })
}

/// Farmer Cotton's "When this enters, create X <token> and X <token>." (XMage
/// `EntersBattlefieldTriggeredAbility(new CreateTokenEffect(new <Token>(),
/// GetXValue.instance).withAdditionalTokens(...))`): a plain ETB trigger whose effects are one
/// or more `CreateTokensByX`, each of a plain ability-less creature token or exactly the Food
/// token. X is the value announced when the permanent was cast (CR 107.3m: 0 if it was not
/// cast). Only valid on a permanent card whose mana cost has exactly one `{X}`.
pub fn is_etb_x_tokens_trigger(ability: &Ability) -> bool {
    is_plain_etb_trigger_with(ability, |effects| {
        !effects.is_empty()
            && effects.iter().all(|effect| {
                matches!(effect, Effect::CreateTokensByX { token }
                    if (is_plain_creature_token(token) && token.abilities.is_empty())
                        || *token == TokenDefinition::food())
            })
    })
}

/// An ability using an effect that only the ETB token/overrun trigger shapes may contain at
/// top level.
fn mentions_etb_count_effect(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::CreateTokensPerOtherControlledCreatureNamed { .. }
                | Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn
                | Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. }
        )
    })
}

fn validate_etb_count_parts(ability: &Ability) -> Result<(), String> {
    if mentions_etb_count_effect(ability)
        && !is_etb_named_count_token_trigger(ability)
        && !is_controlled_creatures_overrun_trigger(ability)
        && !is_x_token_spell(ability)
        && !is_flawless_maneuver_spell(ability)
    {
        return Err("per-named-creature tokens, per-creature boosts, and controlled-creature keyword grants require exactly Hare Apparent's or Craterhoof Behemoth's ETB trigger shape (or the X-token spell's or Flawless Maneuver's indestructible grant)".into());
    }
    Ok(())
}

/// The cost mentions `{X}` anywhere (it never may: X is only announced for spells).
fn cost_mentions_x(cost: &Cost) -> bool {
    match cost {
        Cost::Mana(symbols) => symbols.contains(&ManaSymbol::X),
        Cost::Composite(costs) => costs.iter().any(cost_mentions_x),
        _ => false,
    }
}

/// An effect (or a nested effect, cost, or token ability) mentions `{X}` or an X-spell effect.
fn effect_mentions_x(effect: &Effect) -> bool {
    is_x_spell_effect(effect)
        || match effect {
            Effect::DoIfCostPaid { cost, effect } => {
                cost_mentions_x(cost) || effect_mentions_x(effect)
            }
            Effect::Modal { modes } => modes
                .iter()
                .any(|mode| mode.effects.iter().any(effect_mentions_x)),
            Effect::CreateToken { token, .. }
            | Effect::CreateTokenForTargetController { token, .. } => {
                token.abilities.iter().any(ability_mentions_x)
            }
            Effect::GrantAbilityToControlledLands { ability } => ability_mentions_x(ability),
            Effect::AddMana { mana, .. }
            | Effect::AddManaForEachControlledPermanent { mana, .. }
            | Effect::AddRestrictedMana { mana, .. } => *mana == ManaSymbol::X,
            Effect::AddManaChoice { choices, .. } => choices.contains(&ManaSymbol::X),
            _ => false,
        }
}

fn ability_mentions_x(ability: &Ability) -> bool {
    cost_mentions_x(&ability.cost) || ability.effects.iter().any(effect_mentions_x)
}

/// The ability mentions hybrid `{G/W}` anywhere — in any (nested) cost, mode, mana it adds, or
/// token ability. It never may: hybrid is only modeled in a card's printed mana cost. Scanning
/// the whole definition keeps this fail-closed for every cost and effect shape.
fn ability_mentions_hybrid(ability: &Ability) -> bool {
    format!("{ability:?}").contains("HybridGreenWhite")
}

/// A Powerstone-style mana ability: unconditional, `{T}`, targetless, whose single effect adds
/// N >= 1 colorless mana restricted by a `ManaRestriction`.
pub fn is_restricted_mana_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.cost == Cost::TapSource
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [Effect::AddRestrictedMana {
                mana: ManaSymbol::Colorless,
                amount,
                restriction: ManaRestriction::NoNonartifactSpells,
            }] if *amount > 0
        )
}

/// `{mana}, {T}, <additional cost>` with a nonempty mana part and exactly one additional
/// cost: discard one card, pay N >= 1 life, or sacrifice one permanent you control of a
/// single card type (Trading Post's and Hammer of Purphoros's activations, XMage
/// `GenericManaCost`/`ManaCostsImpl` + `TapSourceCost` + `DiscardTargetCost` /
/// `PayLifeCost` / `SacrificeTargetCost`, paid in that order).
pub fn costed_activation_extra(cost: &Cost) -> Option<&Cost> {
    let Cost::Composite(costs) = cost else {
        return None;
    };
    let [Cost::Mana(symbols), Cost::TapSource, extra] = costs.as_slice() else {
        return None;
    };
    let extra_supported = match extra {
        Cost::Discard { count: 1, filter } => *filter == any_card_filter(),
        Cost::PayLife(amount) => *amount > 0,
        Cost::SacrificeTarget { filter } => {
            filter.controller == ControllerPredicate::You
                && !filter.token
                && !filter.untapped
                && filter.card_types.len() == 1
                && filter.excluded_subtypes.is_empty()
                && filter.minimum_mana_value.is_none()
        }
        _ => false,
    };
    (!symbols.is_empty()
        && symbols
            .iter()
            .all(|symbol| !matches!(symbol, ManaSymbol::Generic(0)))
        && extra_supported)
        .then_some(extra)
}

/// The unrestricted card filter (`TargetCardInHand()`: any card).
pub fn any_card_filter() -> ObjectFilter {
    ObjectFilter {
        controller: None,
        owner: None,
        card_types: vec![],
        subtypes: vec![],
        excluded_card_types: vec![],
        excluded_subtypes: vec![],
        token: None,
        basic: None,
        minimum_mana_value: None,
        maximum_mana_value: None,
        land_alternative_nonbasic: false,
        keyword: None,
        combat: None,
    }
}

/// A creature keyword grant (Akroma's Memorial's "flying, first strike, vigilance, trample,
/// haste, and protection from black and from red"): one or more `GrantKeywordToCreatures`
/// effects, all for the same controller predicate, with pairwise distinct keywords.
pub fn is_keyword_grant_set(effects: &[Effect]) -> bool {
    let mut keywords = Vec::new();
    let mut controllers = Vec::new();
    for effect in effects {
        let Effect::GrantKeywordToCreatures {
            keyword,
            controller,
        } = effect
        else {
            return false;
        };
        if keywords.contains(keyword) {
            return false;
        }
        keywords.push(*keyword);
        controllers.push(*controller);
    }
    !keywords.is_empty() && controllers.iter().all(|value| *value == controllers[0])
}

/// The Treasure's mana ability: `{T}, Sacrifice this artifact: Add one mana of any color.`
pub fn treasure_mana_ability() -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource]),
        targets: vec![],
        effects: vec![Effect::AddManaAnyColor { amount: 1 }],
    }
}

/// XMage's `FoodAbility`: "{2}, {T}, Sacrifice this artifact: You gain 3 life."
/// (`ActivatedAbilityImpl` with `GainLifeEffect(3)`, `GenericManaCost(2)`, then `TapSourceCost`
/// and `SacrificeSourceCost`): an activated ability that uses the stack.
pub fn food_ability() -> Ability {
    Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(2)]),
            Cost::TapSource,
            Cost::SacrificeSource,
        ]),
        targets: vec![],
        effects: vec![Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            amount: 3,
        }],
    }
}

/// The ability Bootleggers' Stash grants to lands: `{T}: Create a Treasure token.` (XMage
/// `SimpleActivatedAbility(new CreateTokenEffect(new TreasureToken()), new TapSourceCost())`:
/// an activated ability that uses the stack, untargeted and unconditional).
pub fn land_treasure_ability() -> Ability {
    Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::CreateToken {
            token: TokenDefinition::treasure(),
            amount: 1,
        }],
    }
}

/// True if `ability` is exactly `land_treasure_ability`.
pub fn is_land_treasure_ability(ability: &Ability) -> bool {
    *ability == land_treasure_ability()
}

/// "{mana}, {T}, <additional cost>: Create a <token>" (Trading Post, Hammer of Purphoros): an
/// untargeted, unconditional activated ability with a `costed_activation_extra` cost whose
/// single effect creates exactly one token.
fn is_costed_token_activation(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && costed_activation_extra(&ability.cost).is_some()
        && matches!(
            ability.effects.as_slice(),
            [Effect::CreateToken { amount: 1, .. }]
        )
}

/// True if the condition is, or contains, `ControlsArtifactsAtLeast`.
fn condition_mentions_artifact_count(condition: Option<&Condition>) -> bool {
    match condition {
        Some(Condition::ControlsArtifactsAtLeast(_)) => true,
        Some(Condition::And(conditions) | Condition::Or(conditions)) => conditions
            .iter()
            .any(|condition| condition_mentions_artifact_count(Some(condition))),
        Some(Condition::Not(condition)) => condition_mentions_artifact_count(Some(condition)),
        _ => false,
    }
}

/// "At the beginning of your upkeep, if you control N or more artifacts, you gain M life"
/// (Inventors' Fair): the metalcraft intervening-if stands alone (never nested), N >= 1.
fn is_metalcraft_upkeep_life_gain(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger.as_ref().is_some_and(|trigger| {
            trigger.event == TriggerEvent::Upkeep
                && trigger.scope == TriggerScope::Controller
                && matches!(trigger.condition, Some(Condition::ControlsArtifactsAtLeast(count)) if count > 0)
        })
        && matches!(
            ability.effects.as_slice(),
            [Effect::ChangeLife { player: AffectedPlayer::Controller, amount }] if *amount > 0
        )
}

/// "{N}, {T}, Sacrifice this: Search your library for an artifact card, reveal it, put it into
/// your hand, then shuffle. Activate only if you control M or more artifacts" (Inventors'
/// Fair): exactly that cost order with generic-only mana, the restriction stands alone
/// (never nested), M >= 1. The restriction is checked on activation only (CR 602.5b); the
/// ability resolves even if the artifact count drops in response.
fn is_metalcraft_tutor(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.targets.is_empty()
        && matches!(ability.activation_condition, Some(Condition::ControlsArtifactsAtLeast(count)) if count > 0)
        && matches!(
            &ability.cost,
            Cost::Composite(costs)
                if matches!(
                    costs.as_slice(),
                    [Cost::Mana(symbols), Cost::TapSource, Cost::SacrificeSource]
                        if !symbols.is_empty()
                            && symbols.iter().all(|symbol| matches!(symbol, ManaSymbol::Generic(_)))
                )
        )
        && matches!(
            ability.effects.as_slice(),
            [Effect::SearchLibraryPutInHand {
                filter: SearchLibraryFilter { card_types, subtypes_any, basic: None },
                reveal: true,
            }] if card_types.as_slice() == [CardType::Artifact] && subtypes_any.is_empty()
        )
}

/// Aggravated Assault's "{3}{R}{R}: Untap all creatures you control. After this main phase,
/// there is an additional combat phase followed by an additional main phase. Activate only as
/// a sorcery.": an untargeted activated ability whose cost is a nonempty mana cost without
/// {X}, whose activation condition is `SorcerySpeed`, and whose effects are exactly
/// `UntapAllControlledCreatures` then `AdditionalCombatAndMainPhase` (XMage's order).
pub fn is_aggravated_assault_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.targets.is_empty()
        && matches!(&ability.cost, Cost::Mana(symbols) if is_plain_mana_cost(symbols))
        && ability.effects
            == [
                Effect::UntapAllControlledCreatures,
                Effect::AdditionalCombatAndMainPhase,
            ]
}

/// A nonempty mana cost with no {X} and no zero generic symbol.
fn is_plain_mana_cost(symbols: &[ManaSymbol]) -> bool {
    !symbols.is_empty()
        && symbols
            .iter()
            .all(|symbol| !matches!(symbol, ManaSymbol::X | ManaSymbol::Generic(0)))
}

/// Boseiju, Who Endures' channel target, XMage's card-local `filterDestroy`: "artifact,
/// enchantment, or nonbasic land an opponent controls" (exactly one permanent).
pub fn boseiju_channel_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.controller = Some(ControllerPredicate::Opponent);
    target.filter.card_types = vec![CardType::Artifact, CardType::Enchantment, CardType::Land];
    target.filter.land_alternative_nonbasic = true;
    target
}

/// Swords to Plowshares' or Path to Exile's spell ability: a plain spell ability with exactly
/// one `creature_permanent_target` whose effects are exactly
/// `ExileTargetControllerGainsLifeEqualPower` (Swords) or `ExileTarget` then
/// `TargetControllerMaySearchBasicLandOntoBattlefieldTapped` (Path).
pub fn is_exile_removal_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [creature_permanent_target()]
        && (ability.effects == [Effect::ExileTargetControllerGainsLifeEqualPower]
            || ability.effects
                == [
                    Effect::ExileTarget,
                    Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped,
                ])
}

/// Swords to Plowshares or Path to Exile: a nonlegendary {W} instant whose only ability is
/// `is_exile_removal_spell`. In no goldfish deck: they reach the goldfish only as Etali hits.
pub fn is_exile_removal_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_exile_removal_spell(spell))
}

/// XMage's `StaticFilters.FILTER_CARD_BASIC_LAND`: a basic land card.
pub fn basic_land_card_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![CardType::Land],
        subtypes_any: vec![],
        basic: Some(true),
    }
}

/// Boseiju, Who Endures' "Channel — {1}{G}, Discard this card: Destroy target artifact,
/// enchantment, or nonbasic land an opponent controls. That player may search their library
/// for a land card with a basic land type, put it onto the battlefield, then shuffle. This
/// ability costs {1} less to activate for each legendary creature you control." (XMage
/// `ChannelAbility`: zone HAND, instant timing, `ManaCostsImpl` then `DiscardSourceCost`):
/// an unconditional activated ability with exactly one `boseiju_channel_target`, cost
/// `Composite([ManaReducedPerLegendaryCreature(<plain mana>), DiscardSource])`, and effects
/// exactly `DestroyTarget` then `TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield`.
pub fn is_boseiju_channel_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets == [boseiju_channel_target()]
        && matches!(
            &ability.cost,
            Cost::Composite(costs) if matches!(
                costs.as_slice(),
                [Cost::ManaReducedPerLegendaryCreature(symbols), Cost::DiscardSource]
                    if is_plain_mana_cost(symbols)
            )
        )
        && ability.effects
            == [
                Effect::DestroyTarget,
                Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield,
            ]
}

/// Boseiju's search filter, XMage's card-local `filterSearch`: "land card with a basic land
/// type" (a land card with any of the subtypes Plains, Island, Swamp, Mountain, Forest).
pub fn land_with_basic_land_type_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![CardType::Land],
        subtypes_any: vec![
            Subtype::Named("Plains".into()),
            Subtype::Named("Island".into()),
            Subtype::Named("Swamp".into()),
            Subtype::Mountain,
            Subtype::Forest,
        ],
        basic: None,
    }
}

/// XMage's `TargetLandPermanent()`: exactly one land permanent, any controller.
pub fn land_permanent_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.card_types = vec![CardType::Land];
    target
}

/// An Aura spell's "enchant land" spell ability (XMage `getSpellAbility().addTarget(
/// new TargetLandPermanent())` + `addEffect(new AttachEffect(Outcome.AddAbility))`): a spell
/// ability with exactly one `land_permanent_target` whose single effect is `AttachToTarget`.
pub fn is_aura_attach_land_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [land_permanent_target()]
        && ability.effects == [Effect::AttachToTarget]
}

/// The static "Enchant land" ability: unconditional, costless, targetless, whose single effect
/// is `EnchantLand`.
pub fn is_enchant_land_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects == [Effect::EnchantLand]
}

/// "Whenever enchanted land is tapped for mana, its controller adds an additional <mana>.": an
/// unconditional, controller-scoped, targetless, cost-free trigger on
/// `EnchantedPermanentTappedForMana` whose single effect adds at least one non-generic,
/// non-X mana to the enchanted permanent's controller.
pub fn is_enchanted_land_mana_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EnchantedPermanentTappedForMana,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && matches!(
            ability.effects.as_slice(),
            [Effect::AddManaToEnchantedPermanentController { mana, amount }]
                if *amount > 0 && !matches!(mana, ManaSymbol::Generic(_) | ManaSymbol::X)
        )
}

/// Wild Growth: a supertype-less Aura enchantment whose abilities are exactly, in XMage's
/// constructor order, the enchant-land spell ability (`is_aura_attach_land_spell`), the
/// "Enchant land" static ability, and the enchanted-land mana trigger.
pub fn is_wild_growth_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.subtypes == [Subtype::Aura]
        && card.supertypes.is_empty()
        && matches!(
            card.abilities.as_slice(),
            [spell, enchant, trigger]
                if is_aura_attach_land_spell(spell)
                    && is_enchant_land_ability(enchant)
                    && is_enchanted_land_mana_trigger(trigger)
        )
}

/// XMage `new TargetPermanent(new FilterPermanent(SubType.FOREST, "Forest"))`: exactly one
/// permanent with the subtype Forest (any type, any controller).
pub fn forest_permanent_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.subtypes = vec![Subtype::Forest];
    target
}

/// An Aura spell's "enchant Forest" spell ability: a spell ability with exactly one
/// `forest_permanent_target` whose single effect is `AttachToTarget`.
pub fn is_aura_attach_forest_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [forest_permanent_target()]
        && ability.effects == [Effect::AttachToTarget]
}

/// A costless, targetless, unconditional static ability with exactly the single `effect`.
fn is_plain_static_ability(ability: &Ability, effect: &Effect) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects == std::slice::from_ref(effect)
}

/// "Whenever enchanted Forest is tapped for mana, its controller adds an additional mana of the
/// chosen color.": an unconditional, controller-scoped, targetless, cost-free trigger on
/// `EnchantedPermanentTappedForMana` whose single effect adds one mana of the chosen color.
pub fn is_utopia_mana_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EnchantedPermanentTappedForMana,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::AddManaOfChosenColorToEnchantedPermanentController { amount: 1 }]
}

/// Utopia Sprawl: a supertype-less {G} Aura enchantment whose abilities are exactly, in XMage's
/// constructor order, the enchant-Forest spell ability, "Enchant Forest", the as-enters color
/// choice, and the chosen-color mana trigger.
pub fn is_utopia_sprawl_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.subtypes == [Subtype::Aura]
        && card.supertypes.is_empty()
        && card.mana_cost == [ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [spell, enchant, choose, trigger]
                if is_aura_attach_forest_spell(spell)
                    && is_plain_static_ability(enchant, &Effect::EnchantForest)
                    && is_plain_static_ability(choose, &Effect::ChooseColorAsEnters)
                    && is_utopia_mana_trigger(trigger)
        )
}

/// XMage's `TargetAttackingOrBlockingCreature()`: exactly one attacking or blocking creature on
/// the battlefield, any controller.
pub fn attacking_or_blocking_creature_target() -> TargetSpec {
    let mut target = creature_permanent_target();
    target.filter.combat = Some(CombatStatus::AttackingOrBlocking);
    target
}

/// Eiganjo, Seat of the Empire's "Channel — {2}{W}, Discard this card: It deals 4 damage to
/// target attacking or blocking creature. This ability costs {1} less to activate for each
/// legendary creature you control." (XMage `ChannelAbility("{2}{W}", DamageTargetEffect(4))`
/// with `TargetAttackingOrBlockingCreature` and `LegendaryCreatureCostAdjuster`; its
/// `InfoEffect` is text only): an unconditional activated ability from the hand (instant timing) with cost
/// `Composite([ManaReducedPerLegendaryCreature({2}{W}), DiscardSource])`, one
/// `attacking_or_blocking_creature_target`, and the single effect `DealDamageToTarget { 4 }`.
pub fn is_eiganjo_channel_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets == [attacking_or_blocking_creature_target()]
        && ability.cost
            == Cost::Composite(vec![
                Cost::ManaReducedPerLegendaryCreature(vec![
                    ManaSymbol::Generic(2),
                    ManaSymbol::White,
                ]),
                Cost::DiscardSource,
            ])
        && ability.effects == [Effect::DealDamageToTarget { amount: 4 }]
}

/// Eiganjo, Seat of the Empire: a legendary land (no subtypes) with exactly `{T}: Add {W}`
/// then its channel ability.
pub fn is_eiganjo_card(card: &CardDefinition) -> bool {
    card.name == "Eiganjo, Seat of the Empire"
        && card.card_types == [CardType::Land]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [mana, channel] if mana.kind == AbilityKind::Mana
                && mana.trigger.is_none()
                && mana.activation_condition.is_none()
                && mana.cost == Cost::TapSource
                && mana.targets.is_empty()
                && mana.effects
                    == [Effect::AddMana {
                        mana: ManaSymbol::White,
                        amount: 1,
                    }]
                && is_eiganjo_channel_ability(channel)
        )
}

/// Sokenzan, Crucible of Defiance's "Channel — {3}{R}, Discard this card: Create two 1/1
/// colorless Spirit creature tokens. They gain haste until end of turn. This ability costs {1}
/// less to activate for each legendary creature you control." (XMage `ChannelAbility`: zone
/// HAND, instant timing, `ManaCostsImpl` then `DiscardSourceCost`, `LegendaryCreatureCostAdjuster`):
/// an unconditional, targetless activated ability with cost
/// `Composite([ManaReducedPerLegendaryCreature(<plain mana>), DiscardSource])` and the single
/// effect `CreateTokensWithHasteUntilEndOfTurn` of two Spirit tokens.
pub fn is_sokenzan_channel_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(
            &ability.cost,
            Cost::Composite(costs) if matches!(
                costs.as_slice(),
                [Cost::ManaReducedPerLegendaryCreature(symbols), Cost::DiscardSource]
                    if is_plain_mana_cost(symbols)
            )
        )
        && ability.effects
            == [Effect::CreateTokensWithHasteUntilEndOfTurn {
                token: TokenDefinition::spirit(),
                amount: 2,
            }]
}

/// Sokenzan, Crucible of Defiance: a legendary land (no subtypes) with exactly `{T}: Add {R}`
/// then its channel ability.
pub fn is_sokenzan_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && matches!(
            card.abilities.as_slice(),
            [mana, channel]
                if mana.kind == AbilityKind::Mana
                    && mana.cost == Cost::TapSource
                    && mana.trigger.is_none()
                    && mana.activation_condition.is_none()
                    && mana.targets.is_empty()
                    && mana.effects == [Effect::AddMana { mana: ManaSymbol::Red, amount: 1 }]
                    && is_sokenzan_channel_ability(channel)
        )
}

/// Tyrranax Rex: a nonlegendary Phyrexian Dinosaur creature whose abilities are exactly, in
/// XMage's constructor order, "This spell can't be countered.", trample, ward {N}
/// (`is_ward_ability`), haste, and toxic N.
pub fn is_tyrranax_rex_card(card: &CardDefinition) -> bool {
    let keyword = |ability: &Ability, keyword: Keyword| {
        is_plain_static_ability(ability, &Effect::StaticSourceKeyword { keyword })
    };
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes
            == [
                Subtype::Named("PHYREXIAN".into()),
                Subtype::Named("DINOSAUR".into()),
            ]
        && card.power > 0
        && card.toughness > 0
        && matches!(
            card.abilities.as_slice(),
            [uncounterable, trample, ward, haste, toxic]
                if is_plain_static_ability(uncounterable, &Effect::CantBeCounteredSource)
                    && keyword(trample, Keyword::Trample)
                    && is_ward_ability(ward)
                    && keyword(haste, Keyword::Haste)
                    && matches!(
                        toxic.effects.as_slice(),
                        [Effect::StaticSourceKeyword { keyword: Keyword::Toxic(amount) }]
                            if *amount > 0 && keyword(toxic, Keyword::Toxic(*amount))
                    )
        )
}

/// Yavimaya, Cradle of Growth's "Each land is a Forest in addition to its other land types.":
/// an unconditional, costless, targetless static ability whose single effect is
/// `AllLandsHaveBasicLandType { subtype: Forest }`.
pub fn is_all_lands_forest_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::AllLandsHaveBasicLandType {
                subtype: Subtype::Forest,
            }]
}

/// Yavimaya, Cradle of Growth: a subtype-less land (no intrinsic mana ability of its own; it
/// is a Forest through its own effect) whose single ability is `is_all_lands_forest_ability`.
pub fn is_yavimaya_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && matches!(card.abilities.as_slice(), [ability] if is_all_lands_forest_ability(ability))
}

/// The intrinsic mana ability of a Forest (CR 305.6): "{T}: Add {G}." — what
/// `AllLandsHaveBasicLandType { subtype: Forest }` gives every land.
/// XMage's `AnyColorManaAbility`: "{T}: Add one mana of any color."
pub fn any_color_mana_ability() -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddManaAnyColor { amount: 1 }],
    }
}

/// Springleaf Parade: a {X}{G}{G} enchantment whose abilities are exactly "When this enchantment
/// enters, create X 1/1 colorless Shapeshifter creature tokens with changeling." and "Creature
/// tokens you control have '{T}: Add one mana of any color.'"
pub fn is_springleaf_parade_card(card: &CardDefinition) -> bool {
    card.name == "Springleaf Parade"
        && card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::X, ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [etb, grant] if is_plain_etb_trigger_with(etb, |effects| {
                    effects == [Effect::CreateTokensByX {
                        token: TokenDefinition::shapeshifter_changeling(),
                    }]
                })
                && grant.kind == AbilityKind::Static
                && grant.trigger.is_none()
                && grant.activation_condition.is_none()
                && grant.cost == Cost::None
                && grant.targets.is_empty()
                && grant.effects == [Effect::ControlledCreatureTokensHaveAnyColorMana]
        )
}

/// XMage's enchantment subtypes (`SubTypeSet.EnchantmentType`), the subtypes a permanent keeps
/// when an effect makes it "an enchantment" only (`retainAllEnchantmentSubTypes`).
pub fn is_enchantment_subtype(subtype: &Subtype) -> bool {
    match subtype {
        Subtype::Aura => true,
        Subtype::Named(name) => matches!(
            name.to_ascii_uppercase().as_str(),
            "AURA"
                | "BACKGROUND"
                | "CARTOUCHE"
                | "CASE"
                | "CLASS"
                | "CURSE"
                | "PLAN"
                | "ROLE"
                | "ROOM"
                | "RUNE"
                | "SAGA"
                | "SHARD"
                | "SHRINE"
        ),
        _ => false,
    }
}

/// Enduring Vitality's dies trigger: "When Enduring Vitality dies, if it was a creature, return
/// it to the battlefield under its owner's control. It's an enchantment." (XMage
/// `EnduringGlimmerTriggeredAbility`).
pub fn is_enduring_glimmer_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Dies,
                condition: Some(Condition::SourceWasCreature),
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::ReturnDiedSourceAsEnchantment]
}

/// Enduring Vitality: a nonlegendary {1}{G}{G} 3/3 Elk Glimmer enchantment creature whose
/// abilities are exactly vigilance, "Creatures you control have '{T}: Add one mana of any
/// color.'", and `is_enduring_glimmer_trigger`.
pub fn is_enduring_vitality_card(card: &CardDefinition) -> bool {
    card.name == "Enduring Vitality"
        && card.card_types == [CardType::Enchantment, CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes
            == [
                Subtype::Named("ELK".into()),
                Subtype::Named("GLIMMER".into()),
            ]
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 3
        && card.toughness == 3
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [vigilance, grant, dies]
                if is_plain_static_ability(
                    vigilance,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Vigilance }
                ) && is_plain_static_ability(grant, &Effect::ControlledCreaturesHaveAnyColorMana)
                    && is_enduring_glimmer_trigger(dies)
        )
}

/// Whether the ability carries a part only Enduring Vitality may have: its creature mana
/// grant, its return-as-enchantment effect, or the was-a-creature condition.
pub fn is_enduring_vitality_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::ControlledCreaturesHaveAnyColorMana | Effect::ReturnDiedSourceAsEnchantment
        )
    }) || ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| trigger.condition == Some(Condition::SourceWasCreature))
        || ability.activation_condition == Some(Condition::SourceWasCreature)
}

/// Jetmir, Nexus of Revels: a legendary {1}{R}{G}{W} 5/4 Cat Demon creature whose only ability
/// is the plain static `TieredControlledCreatureAnthem { step: 3 }`.
pub fn is_jetmir_card(card: &CardDefinition) -> bool {
    card.name == "Jetmir, Nexus of Revels"
        && card.card_types == [CardType::Creature]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes == [Subtype::Named("CAT".into()), Subtype::Named("DEMON".into())]
        && card.mana_cost
            == [
                ManaSymbol::Generic(1),
                ManaSymbol::Red,
                ManaSymbol::Green,
                ManaSymbol::White,
            ]
        && card.power == 5
        && card.toughness == 4
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [anthem]
        if is_plain_static_ability(
            anthem,
            &Effect::TieredControlledCreatureAnthem { step: 3 }
        ))
}

/// Warren Warleader: a nonlegendary {2}{W}{W} 4/4 Rabbit Knight creature whose abilities are
/// exactly, in XMage's order, Offspring {2} (the static `OffspringCost` marker, then its
/// controller-scoped "when this enters, if its offspring cost was paid, create a 1/1 token copy
/// of it" trigger) and "Whenever you attack, choose one -- create a 1/1 white Rabbit creature
/// token that's tapped and attacking; or attacking creatures you control get +1/+1 until end
/// of turn."
pub fn is_warren_warleader_card(card: &CardDefinition) -> bool {
    let plain = |ability: &Ability| {
        ability.activation_condition.is_none()
            && ability.cost == Cost::None
            && ability.targets.is_empty()
    };
    card.name == "Warren Warleader"
        && card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Named("KNIGHT".into())]
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::White, ManaSymbol::White]
        && card.power == 4
        && card.toughness == 4
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [offspring, copy, attack]
                if is_plain_static_ability(
                    offspring,
                    &Effect::OffspringCost {
                        cost: vec![ManaSymbol::Generic(2)],
                    },
                )
                    && copy.kind == AbilityKind::Triggered
                    && plain(copy)
                    && copy.trigger
                        == Some(Trigger {
                            event: TriggerEvent::EntersBattlefield,
                            condition: Some(Condition::OffspringPaid),
                            scope: TriggerScope::Controller,
                        })
                    && copy.effects == [Effect::CreateOneOneTokenCopyOfSource]
                    && attack.kind == AbilityKind::Triggered
                    && plain(attack)
                    && attack.trigger
                        == Some(Trigger {
                            event: TriggerEvent::YouAttack,
                            condition: None,
                            scope: TriggerScope::Controller,
                        })
                    && attack.effects == [warren_warleader_attack_modes()]
        )
}

/// Warren Warleader's "whenever you attack" modes, in XMage's order.
pub fn warren_warleader_attack_modes() -> Effect {
    Effect::Modal {
        modes: vec![
            AbilityMode {
                targets: vec![],
                effects: vec![Effect::CreateTokensTappedAndAttacking {
                    token: TokenDefinition::rabbit(),
                    amount: 1,
                }],
            },
            AbilityMode {
                targets: vec![],
                effects: vec![Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn {
                    power: 1,
                    toughness: 1,
                }],
            },
        ],
    }
}

/// Whether the ability carries a part only Warren Warleader may have.
pub fn is_warren_warleader_part(ability: &Ability) -> bool {
    fn part(effect: &Effect) -> bool {
        match effect {
            Effect::OffspringCost { .. }
            | Effect::CreateOneOneTokenCopyOfSource
            | Effect::CreateTokensTappedAndAttacking { .. }
            | Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn { .. } => true,
            Effect::Modal { modes } => modes.iter().any(|mode| mode.effects.iter().any(part)),
            _ => false,
        }
    }
    ability.effects.iter().any(part)
        || ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.condition == Some(Condition::OffspringPaid))
}

/// Clever Concealment's target: any number (XMage `TargetPermanent(0, Integer.MAX_VALUE,
/// filter)`) of nonland permanents you control.
pub fn any_number_of_nonland_permanents_you_control_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.controller = Some(ControllerPredicate::You);
    target.filter.excluded_card_types = vec![CardType::Land];
    target.minimum = 0;
    target.maximum = usize::MAX;
    target
}

/// Clever Concealment: a {2}{W}{W} instant with convoke whose spell ability is exactly "Any
/// number of target nonland permanents you control phase out."
pub fn is_clever_concealment_card(card: &CardDefinition) -> bool {
    card.name == "Clever Concealment"
        && card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::White, ManaSymbol::White]
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [convoke, spell]
                if is_plain_static_ability(convoke, &Effect::Convoke)
                    && spell.kind == AbilityKind::Spell
                    && spell.trigger.is_none()
                    && spell.activation_condition.is_none()
                    && spell.cost == Cost::None
                    && spell.targets == [any_number_of_nonland_permanents_you_control_target()]
                    && spell.effects == [Effect::PhaseOutTarget]
        )
}

/// Whether the ability carries a part only Clever Concealment may have (phasing).
pub fn is_clever_concealment_part(ability: &Ability) -> bool {
    ability.effects.contains(&Effect::PhaseOutTarget)
}

/// Caretaker's Talent's "token you control" target (XMage `FilterControlledPermanent` +
/// `TokenPredicate.TRUE`, one permanent).
pub fn token_you_control_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.controller = Some(ControllerPredicate::You);
    target.filter.token = Some(true);
    target
}

/// Caretaker's Talent: a {2}{W} Class enchantment whose abilities are exactly, in XMage's order
/// (the reminder ability omitted): "Whenever one or more tokens you control enter, draw a card.
/// This ability triggers only once each turn."; "{W}: Level 2"; "When this Class becomes level
/// 2, create a token that's a copy of target token you control."; "{3}{W}: Level 3"; and level
/// 3's "Creature tokens you control get +2/+2."
pub fn is_caretakers_talent_card(card: &CardDefinition) -> bool {
    let level_up = |ability: &Ability, cost: Vec<ManaSymbol>, from: u8| {
        ability.kind == AbilityKind::Activated
            && ability.trigger.is_none()
            && ability.activation_condition
                == Some(Condition::And(vec![
                    Condition::SorcerySpeed,
                    Condition::ClassLevelIs(from),
                ]))
            && ability.cost == Cost::Mana(cost)
            && ability.targets.is_empty()
            && ability.effects == [Effect::GainClassLevel { level: from + 1 }]
    };
    let triggered = |ability: &Ability, event: TriggerEvent| {
        ability.kind == AbilityKind::Triggered
            && ability.trigger
                == Some(Trigger {
                    event,
                    condition: None,
                    scope: TriggerScope::Controller,
                })
            && ability.activation_condition.is_none()
            && ability.cost == Cost::None
    };
    card.name == "Caretaker's Talent"
        && card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Named("CLASS".into())]
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::White]
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [draw, level2, copy, level3, anthem]
                if triggered(draw, TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn)
                    && draw.targets.is_empty()
                    && draw.effects == [Effect::DrawCards { amount: 1 }]
                    && level_up(level2, vec![ManaSymbol::White], 1)
                    && triggered(copy, TriggerEvent::SourceBecomesClassLevel(2))
                    && copy.targets == [token_you_control_target()]
                    && copy.effects == [Effect::CreateTokenCopyOfTarget]
                    && level_up(
                        level3,
                        vec![ManaSymbol::Generic(3), ManaSymbol::White],
                        2,
                    )
                    && is_plain_static_ability(
                        anthem,
                        &Effect::BoostCreatureTokensYouControlAtClassLevel {
                            level: 3,
                            power: 2,
                            toughness: 2,
                        },
                    )
        )
}

/// Whether the ability carries a part only Caretaker's Talent may have.
pub fn is_caretakers_talent_part(ability: &Ability) -> bool {
    fn condition_part(condition: &Condition) -> bool {
        match condition {
            Condition::ClassLevelIs(_) => true,
            Condition::And(conditions) | Condition::Or(conditions) => {
                conditions.iter().any(condition_part)
            }
            Condition::Not(condition) => condition_part(condition),
            _ => false,
        }
    }
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::GainClassLevel { .. }
                | Effect::CreateTokenCopyOfTarget
                | Effect::BoostCreatureTokensYouControlAtClassLevel { .. }
        )
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn
                | TriggerEvent::SourceBecomesClassLevel(_)
        ) || trigger.condition.as_ref().is_some_and(condition_part)
    }) || ability
        .activation_condition
        .as_ref()
        .is_some_and(condition_part)
}

/// Whether the ability carries a part only Jetmir may have: its tiered anthem or any double
/// strike keyword.
pub fn is_jetmir_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(effect, Effect::TieredControlledCreatureAnthem { .. })
            || format!("{effect:?}").contains("DoubleStrike")
    })
}

/// The Great Henge's "{T}: Add {G}{G}. You gain 2 life." (XMage `SimpleManaAbility(Zone.
/// BATTLEFIELD, Mana.GreenMana(2), TapSourceCost)` + `GainLifeEffect(2)`).
pub fn the_great_henge_mana_ability() -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![
            Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 2,
            },
            Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount: 2,
            },
        ],
    }
}

/// The Great Henge's "Whenever a nontoken creature you control enters, put a +1/+1 counter on
/// it and draw a card.": an unconditional, controller-scoped, targetless, cost-free trigger on
/// `NontokenCreatureEntersUnderYourControl` whose effects are exactly the counter on the
/// entered permanent, then drawing one card.
pub fn is_the_great_henge_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::NontokenCreatureEntersUnderYourControl,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::PutPlusOneCounterOnEnteredPermanent,
                Effect::DrawCards { amount: 1 },
            ]
}

/// The Great Henge: a legendary {7}{G}{G} artifact with no subtypes whose abilities are exactly
/// the plain static `ReduceSourceSpellCostByGreatestControlledPower`,
/// `the_great_henge_mana_ability`, and `is_the_great_henge_trigger`.
pub fn is_the_great_henge_card(card: &CardDefinition) -> bool {
    card.name == "The Great Henge"
        && card.card_types == [CardType::Artifact]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(7), ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [reduction, mana, trigger]
                if is_plain_static_ability(
                    reduction,
                    &Effect::ReduceSourceSpellCostByGreatestControlledPower
                ) && *mana == the_great_henge_mana_ability()
                    && is_the_great_henge_trigger(trigger)
        )
}

/// Whether the ability carries a part only The Great Henge may have.
pub fn is_the_great_henge_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::ReduceSourceSpellCostByGreatestControlledPower
                | Effect::PutPlusOneCounterOnEnteredPermanent
        )
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        trigger.event == TriggerEvent::NontokenCreatureEntersUnderYourControl
    })
}

pub fn forest_mana_ability() -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddMana {
            mana: ManaSymbol::Green,
            amount: 1,
        }],
    }
}

/// XMage's `StaticFilters.FILTER_CARD_LAND_A` ("a land card") as a hand filter.
pub fn land_card_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![CardType::Land],
        subtypes_any: vec![],
        basic: None,
    }
}

/// Burgeoning's "Whenever an opponent plays a land, you may put a land card from your hand
/// onto the battlefield." (XMage `BurgeoningTriggeredAbility` with
/// `PutCardFromHandOntoBattlefieldEffect(FILTER_CARD_LAND_A)`: `chooseUse`, then one land card
/// from the controller's hand, put onto the battlefield untapped under their control): an
/// unconditional, controller-scoped, targetless, cost-free trigger on `OpponentPlaysLand` whose
/// single effect is an optional, untapped, at-most-one `PutFromHandOntoBattlefield` of a land
/// card. The put land is not played (no land drop used, no `OpponentPlaysLand` event).
pub fn is_burgeoning_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::OpponentPlaysLand,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::PutFromHandOntoBattlefield {
                filter: land_card_filter(),
                optional: true,
                tapped: false,
                maximum: Some(1),
            }]
}

/// Burgeoning: a supertype- and subtype-less enchantment whose single ability is
/// `is_burgeoning_trigger`.
pub fn is_burgeoning_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && matches!(card.abilities.as_slice(), [ability] if is_burgeoning_trigger(ability))
}

/// Vandalblast's local `FILTER` ("artifact you don't control": `FilterArtifactPermanent` +
/// `TargetController.NOT_YOU`) as a single-permanent target: exactly one artifact permanent a
/// player other than the spell's controller controls.
pub fn artifact_you_dont_control_target() -> TargetSpec {
    let mut target = artifact_permanent_target();
    target.filter.controller = Some(ControllerPredicate::Opponent);
    target
}

/// Vandalblast's normal spell ability, "Destroy target artifact you don't control.": a plain
/// spell ability with exactly one `artifact_you_dont_control_target` whose single effect is
/// `DestroyTarget`.
pub fn is_vandalblast_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [artifact_you_dont_control_target()]
        && ability.effects == [Effect::DestroyTarget]
}

/// Vandalblast's overload spell ability, "Overload {4}{R}" (XMage `OverloadAbility`, a
/// `SpellAbility` with `SpellAbilityType.BASE_ALTERNATE`): a spell ability whose `cost` is the
/// alternative mana cost paid instead of the card's mana cost (CR 702.96a; a nonempty mana
/// cost without {X}), untargeted, whose single effect destroys each permanent matching the
/// normal ability's target filter (`DestroyEach`).
pub fn is_vandalblast_overload(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Spell
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(&ability.cost, Cost::Mana(symbols) if is_plain_mana_cost(symbols))
        && ability.effects
            == [Effect::DestroyEach {
                filter: artifact_you_dont_control_target().filter,
            }]
}

/// Vandalblast: a sorcery whose abilities are exactly, in XMage's order, the normal targeted
/// spell ability (`is_vandalblast_spell`) and the overload spell ability
/// (`is_vandalblast_overload`). The two are alternative ways to cast the one card.
pub fn is_vandalblast_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.subtypes.is_empty()
        && card.supertypes.is_empty()
        && matches!(
            card.abilities.as_slice(),
            [spell, overload] if is_vandalblast_spell(spell) && is_vandalblast_overload(overload)
        )
}

/// Vandalblast's normal spell ability on exactly Vandalblast's card.
fn is_vandalblast_card_spell(card: &CardDefinition, ability: &Ability) -> bool {
    is_vandalblast_spell(ability) && is_vandalblast_card(card)
}

/// Validate the Yavimaya, Burgeoning, and Vandalblast parts: each may appear only in its exact
/// card shape.
fn validate_land_trigger_overload_parts(
    card: &CardDefinition,
    ability: &Ability,
) -> Result<(), String> {
    if ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::AllLandsHaveBasicLandType { .. }))
        && !is_yavimaya_card(card)
    {
        return Err("all-lands-have-a-basic-land-type requires exactly Yavimaya, Cradle of Growth's shape: a subtype-less land whose single static ability makes each land a Forest".into());
    }
    if ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| trigger.event == TriggerEvent::OpponentPlaysLand)
        && !(is_burgeoning_trigger(ability) && is_burgeoning_card(card))
    {
        return Err("opponent-plays-a-land triggers require exactly Burgeoning's shape: an enchantment whose single ability is \"whenever an opponent plays a land, you may put a land card from your hand onto the battlefield\"".into());
    }
    let overload_parts = (ability.kind == AbilityKind::Spell && ability.cost != Cost::None)
        || ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::DestroyEach { .. }));
    let crop_rotation = is_crop_rotation_spell(ability) && is_crop_rotation_card(card);
    if (overload_parts && !crop_rotation || is_vandalblast_spell(ability))
        && !is_vandalblast_card(card)
    {
        return Err("alternative-cost spell abilities, destroy-each, and destroy-target-artifact-you-don't-control require exactly Vandalblast's shape: a sorcery with the targeted spell ability and its overload".into());
    }
    Ok(())
}

/// XMage `SubType.VEHICLE` as extracted (`xmage::convert_subtype`).
pub fn vehicle_subtype() -> Subtype {
    Subtype::Named("VEHICLE".into())
}

/// XMage `SubType.DINOSAUR` as extracted (`xmage::convert_subtype`).
pub fn dinosaur_subtype() -> Subtype {
    Subtype::Named("DINOSAUR".into())
}

/// XMage `SubType.SAGA` as extracted (`xmage::convert_subtype`).
pub fn saga_subtype() -> Subtype {
    Subtype::Named("SAGA".into())
}

/// Whether an object with these characteristics is historic (CR 700.6, XMage
/// `MageObject.isHistoric`): an artifact, legendary, or a Saga.
pub fn is_historic(
    card_types: &[CardType],
    supertypes: &[Supertype],
    subtypes: &[Subtype],
) -> bool {
    card_types.contains(&CardType::Artifact)
        || supertypes.contains(&Supertype::Legendary)
        || subtypes.contains(&saga_subtype())
}

/// Mole Module's "Menace" (XMage `MenaceAbility(false)`): an unconditional, costless,
/// targetless static ability whose single effect is `StaticSourceKeyword { Menace }`.
pub fn is_menace_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::StaticSourceKeyword {
                keyword: Keyword::Menace,
            }]
}

/// Mole Module's "Whenever this Vehicle deals combat damage to a player, mill four cards. You
/// may put a permanent card from among them onto the battlefield." (XMage
/// `DealsCombatDamageToAPlayerTriggeredAbility(new MoleModuleEffect(), false)`): an
/// unconditional, controller-scoped, targetless, cost-free trigger on
/// `DealsCombatDamageToPlayer` (the source itself dealt combat damage to a player) whose single
/// effect is `MillThenMayPutPermanentFromMilled { count: 4 }`.
pub fn is_mole_module_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::DealsCombatDamageToPlayer,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::MillThenMayPutPermanentFromMilled { count: 4 }]
}

/// Crew N (XMage `CrewAbility(N)`): an unconditional, targetless activated ability costing
/// `CrewPower(N)` (N at least 1) whose single effect is
/// `BecomesArtifactCreatureUntilEndOfTurn`. It may be activated any time its controller has
/// priority (no timing restriction), and any number of times.
pub fn is_crew_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(ability.cost, Cost::CrewPower(power) if power > 0)
        && ability.effects == [Effect::BecomesArtifactCreatureUntilEndOfTurn]
}

/// Mole Module: a supertype-less artifact Vehicle with positive printed power and toughness
/// whose abilities are exactly, in XMage's order, menace (`is_menace_ability`), the
/// combat-damage mill trigger (`is_mole_module_trigger`), and crew (`is_crew_ability`).
pub fn is_mole_module_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes == [vehicle_subtype()]
        && card.power > 0
        && card.toughness > 0
        && matches!(
            card.abilities.as_slice(),
            [menace, trigger, crew]
                if is_menace_ability(menace)
                    && is_mole_module_trigger(trigger)
                    && is_crew_ability(crew)
        )
}

/// Displaced Dinosaurs' "As a historic permanent you control enters, it becomes a 7/7 Dinosaur
/// creature in addition to its other types.": an unconditional, costless, targetless static
/// ability whose single effect is `HistoricEntersAsCreature { 7, 7, Dinosaur }`.
pub fn is_displaced_dinosaurs_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::HistoricEntersAsCreature {
                power: 7,
                toughness: 7,
                subtype: dinosaur_subtype(),
            }]
}

/// Displaced Dinosaurs: a supertype-less Dinosaur creature whose single ability is
/// `is_displaced_dinosaurs_ability`.
pub fn is_displaced_dinosaurs_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [dinosaur_subtype()]
        && card.power > 0
        && card.toughness > 0
        && matches!(card.abilities.as_slice(), [ability] if is_displaced_dinosaurs_ability(ability))
}

fn cost_mentions_crew(cost: &Cost) -> bool {
    match cost {
        Cost::CrewPower(_) => true,
        Cost::Composite(parts) => parts.iter().any(cost_mentions_crew),
        _ => false,
    }
}

/// Validate the Mole Module and Displaced Dinosaurs parts: menace, crew, the crew effect, the
/// combat-damage trigger, the mill-put, and the historic entry animation may appear only in
/// their exact card shapes.
fn validate_vehicle_historic_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    let mentions_menace = serde_json::to_string(ability)
        .map_err(|error| error.to_string())?
        .contains("\"Menace\"");
    let mole_parts = mentions_menace
        || cost_mentions_crew(&ability.cost)
        || ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == TriggerEvent::DealsCombatDamageToPlayer)
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::BecomesArtifactCreatureUntilEndOfTurn
                    | Effect::MillThenMayPutPermanentFromMilled { .. }
            )
        });
    if mole_parts && !is_mole_module_card(card) {
        return Err("menace, crew, becomes-an-artifact-creature, combat-damage-to-a-player triggers, and mill-then-put require exactly Mole Module's shape: an artifact Vehicle with menace, the mill-four combat-damage trigger, and crew".into());
    }
    if ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::HistoricEntersAsCreature { .. }))
        && !is_displaced_dinosaurs_card(card)
    {
        return Err("historic-enters-as-a-creature requires exactly Displaced Dinosaurs' shape: a Dinosaur creature whose single static ability makes each historic permanent you control enter as a 7/7 Dinosaur creature".into());
    }
    Ok(())
}

/// Ward N with a generic mana cost (XMage `WardAbility(new ManaCostsImpl<>("{N}"), false)`):
/// an unconditional, controller-scoped, targetless, cost-free trigger on
/// `BecomesTargetOfOpponentObject` whose single effect is
/// `CounterTargetingObjectUnlessItsControllerPays` with a single positive generic mana symbol.
pub fn is_ward_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::BecomesTargetOfOpponentObject,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && matches!(
            ability.effects.as_slice(),
            [Effect::CounterTargetingObjectUnlessItsControllerPays { cost: Cost::Mana(symbols) }]
                if matches!(symbols.as_slice(), [ManaSymbol::Generic(amount)] if *amount > 0)
        )
}

/// The ward cost's generic amount (`is_ward_ability`).
pub fn ward_generic(ability: &Ability) -> Option<u8> {
    if !is_ward_ability(ability) {
        return None;
    }
    match ability.effects.as_slice() {
        [
            Effect::CounterTargetingObjectUnlessItsControllerPays {
                cost: Cost::Mana(symbols),
            },
        ] => match symbols.as_slice() {
            [ManaSymbol::Generic(amount)] => Some(*amount),
            _ => None,
        },
        _ => None,
    }
}

/// Cosmic Cube's "Whenever you attack, look at the top six cards of your library. You may cast
/// a spell from among them with mana value less than or equal to the greatest power among
/// attacking creatures you control without paying its mana cost. Put the rest on the bottom of
/// your library in a random order." (XMage `AttacksWithCreaturesTriggeredAbility(new
/// CosmicCubeEffect(), 1)`): an unconditional, controller-scoped, targetless, cost-free,
/// mandatory trigger on `YouAttack` whose single effect is
/// `LookAtTopMayCastFreeByGreatestAttackingPower { count: 6 }`.
pub fn is_cosmic_cube_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::YouAttack,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::LookAtTopMayCastFreeByGreatestAttackingPower { count: 6 }]
}

/// Cosmic Cube: a supertype-less, subtype-less artifact (no power or toughness) whose
/// abilities are exactly, in XMage's order, ward with a generic cost (`is_ward_ability`) and
/// the attack trigger (`is_cosmic_cube_trigger`).
pub fn is_cosmic_cube_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [ward, trigger] if is_ward_ability(ward) && is_cosmic_cube_trigger(trigger)
        )
}

/// Rings of Brighthearth's "Whenever you activate an ability, if it isn't a mana ability, you
/// may pay {N}. If you do, copy that ability. You may choose new targets for the copy."
/// (XMage `ActivateAbilityTriggeredAbility(new DoIfCostPaid(new CopyStackObjectEffect(), new
/// ManaCostsImpl<>("{N}")), filter, SetTargetPointer.SPELL)`): an unconditional,
/// controller-scoped, targetless, cost-free trigger on `YouActivateNonManaAbility` whose single
/// effect is `DoIfCostPaid` with a single positive generic mana cost around
/// `CopyTriggeringAbility`.
pub fn is_rings_of_brighthearth_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::YouActivateNonManaAbility,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && matches!(
            ability.effects.as_slice(),
            [Effect::DoIfCostPaid { cost: Cost::Mana(symbols), effect }]
                if matches!(symbols.as_slice(), [ManaSymbol::Generic(amount)] if *amount > 0)
                    && **effect == Effect::CopyTriggeringAbility
        )
}

/// Rings of Brighthearth: a supertype-less, subtype-less artifact whose single ability is
/// `is_rings_of_brighthearth_trigger`.
pub fn is_rings_of_brighthearth_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [trigger] if is_rings_of_brighthearth_trigger(trigger)
        )
}

/// `{T}: Add {C}.` (XMage `ColorlessManaAbility`): an unconditional, targetless mana ability
/// with a {T} cost whose single effect adds one colorless mana.
pub fn is_tap_for_colorless_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost == Cost::TapSource
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 1,
            }]
}

/// Command Beacon's second ability: `{T}, Sacrifice this: Put your commander into your hand
/// from the command zone.` (an activated ability using the stack).
pub fn is_command_beacon_activation(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost == Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource])
        && ability.targets.is_empty()
        && ability.effects == [Effect::PutCommanderFromCommandZoneIntoHand]
}

/// Command Beacon: a supertype-less, subtype-less, costless land whose abilities are exactly,
/// in XMage's constructor order, `{T}: Add {C}` and the command-zone-to-hand activation.
pub fn is_command_beacon_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [mana, activation]
                if is_tap_for_colorless_ability(mana) && is_command_beacon_activation(activation)
        )
}

/// Horizon of Progress's first ability: `{T}, Pay 1 life: Add one mana of any type that a land
/// you control could produce.` (a mana ability; XMage adds `PayLifeCost(1)` after the tap).
pub fn is_horizon_mana_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost == Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)])
        && ability.targets.is_empty()
        && ability.effects == [Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce]
}

/// Horizon of Progress's second ability: `{3}, {T}: You may put a land card from your hand onto
/// the battlefield tapped.`
pub fn is_horizon_put_land_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(3)]),
                Cost::TapSource,
            ])
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::PutFromHandOntoBattlefield {
                filter: land_card_filter(),
                optional: true,
                tapped: true,
                maximum: Some(1),
            }]
}

/// Horizon of Progress's third ability: `{1}, {T}, Sacrifice this: Draw a card.`
pub fn is_horizon_draw_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
                Cost::SacrificeSource,
            ])
        && ability.targets.is_empty()
        && ability.effects == [Effect::DrawCards { amount: 1 }]
}

/// Horizon of Progress: a supertype-less, subtype-less land whose abilities are exactly the
/// three above, in XMage's constructor order.
pub fn is_horizon_of_progress_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [mana, put, draw]
                if is_horizon_mana_ability(mana)
                    && is_horizon_put_land_ability(put)
                    && is_horizon_draw_ability(draw)
        )
}

/// Horizon Canopy: a supertype-less, subtype-less land with two separate pay-life mana
/// abilities (`{T}, Pay 1 life: Add {G}.` and `{T}, Pay 1 life: Add {W}.`) followed by the
/// shared `{1}, {T}, Sacrifice this: Draw a card.` ability (Horizon of Progress's third).
pub fn is_horizon_canopy_card(card: &CardDefinition) -> bool {
    let pay_life_mana = |ability: &Ability, color: ManaSymbol| {
        ability.kind == AbilityKind::Mana
            && ability.trigger.is_none()
            && ability.activation_condition.is_none()
            && ability.cost == Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)])
            && ability.targets.is_empty()
            && ability.effects
                == [Effect::AddMana {
                    mana: color,
                    amount: 1,
                }]
    };
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [green, white, draw]
                if pay_life_mana(green, ManaSymbol::Green)
                    && pay_life_mana(white, ManaSymbol::White)
                    && is_horizon_draw_ability(draw)
        )
}

/// Reflecting Pool: a supertype-less, subtype-less land whose only ability is `{T}: Add one
/// mana of any type that a land you control could produce.` (XMage
/// `AnyColorLandsProduceManaAbility(TargetController.YOU, false)` with no added cost: Horizon of
/// Progress's mana ability without the life payment).
pub fn is_reflecting_pool_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [mana] if mana.kind == AbilityKind::Mana
                && mana.trigger.is_none()
                && mana.activation_condition.is_none()
                && mana.cost == Cost::TapSource
                && mana.targets.is_empty()
                && mana.effects == [Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce]
        )
}

/// Sungrass Prairie's only ability: `{1}, {T}: Add {G}{W}.` (XMage `SimpleManaAbility` with
/// `Mana(1, 0, 0, 0, 1, 0, 0, 0)` and a `{1}` cost, then an added `TapSourceCost`): one mana
/// ability whose mana cost is paid from the pool as it is activated.
pub fn is_sungrass_prairie_mana_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
            ])
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                },
                Effect::AddMana {
                    mana: ManaSymbol::White,
                    amount: 1,
                },
            ]
}

/// Wooded Bastion's filter mana abilities, in printed order: `{G/W}, {T}: Add {G}{G}`,
/// `{G}{W}`, or `{W}{W}` (XMage three `SimpleManaAbility(Zone.BATTLEFIELD, <mana>, new
/// ManaCostsImpl<>("{G/W}"))`, each with an added `TapSourceCost`): the hybrid activation cost
/// is paid from the pool with green or white mana as the ability is activated.
pub fn wooded_bastion_filter_abilities() -> [Ability; 3] {
    let filter = |effects: Vec<Effect>| Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::HybridGreenWhite]),
            Cost::TapSource,
        ]),
        targets: vec![],
        effects,
    };
    let add = |mana: ManaSymbol, amount: u8| Effect::AddMana { mana, amount };
    [
        filter(vec![add(ManaSymbol::Green, 2)]),
        filter(vec![add(ManaSymbol::Green, 1), add(ManaSymbol::White, 1)]),
        filter(vec![add(ManaSymbol::White, 2)]),
    ]
}

/// One of `wooded_bastion_filter_abilities`.
pub fn is_wooded_bastion_filter_ability(ability: &Ability) -> bool {
    wooded_bastion_filter_abilities().contains(ability)
}

/// Wooded Bastion: a supertype-less, subtype-less land whose abilities are `{T}: Add {C}.`
/// then `wooded_bastion_filter_abilities` in order.
pub fn is_wooded_bastion_card(card: &CardDefinition) -> bool {
    let [colorless, filters @ ..] = card.abilities.as_slice() else {
        return false;
    };
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && colorless.kind == AbilityKind::Mana
        && colorless.trigger.is_none()
        && colorless.activation_condition.is_none()
        && colorless.cost == Cost::TapSource
        && colorless.targets.is_empty()
        && colorless.effects
            == [Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 1,
            }]
        && filters == wooded_bastion_filter_abilities()
}

/// Sungrass Prairie: a supertype-less, subtype-less land whose only ability is
/// `is_sungrass_prairie_mana_ability`.
pub fn is_sungrass_prairie_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [mana] if is_sungrass_prairie_mana_ability(mana))
}

/// Forsaken Monument's anthem: `Colorless creatures you control get +2/+2.`
pub fn is_forsaken_monument_anthem(ability: &Ability) -> bool {
    is_plain_static_ability(
        ability,
        &Effect::BoostColorlessCreaturesYouControl {
            power: 2,
            toughness: 2,
        },
    )
}

/// Forsaken Monument's mana trigger: `Whenever you tap a permanent for {C}, add an additional
/// {C}.`
pub fn is_forsaken_monument_mana_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::YouTapPermanentForColorlessMana,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 1,
            }]
}

/// Forsaken Monument's spell trigger: `Whenever you cast a colorless spell, you gain 2 life.`
pub fn is_forsaken_monument_spell_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::YouCastColorlessSpell,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount: 2,
            }]
}

/// Forsaken Monument: a legendary {5} artifact whose abilities are exactly, in XMage's
/// constructor order, the colorless-creature anthem, the colorless-mana trigger, and the
/// colorless-spell life gain.
pub fn is_forsaken_monument_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(5)]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [anthem, mana, life]
                if is_forsaken_monument_anthem(anthem)
                    && is_forsaken_monument_mana_trigger(mana)
                    && is_forsaken_monument_spell_trigger(life)
        )
}

/// Whether the ability carries a part only Command Beacon, Horizon of Progress, or Forsaken
/// Monument may have.
pub fn is_lands_family_part(ability: &Ability) -> bool {
    matches!(
        ability.trigger.as_ref().map(|trigger| trigger.event),
        Some(TriggerEvent::YouTapPermanentForColorlessMana | TriggerEvent::YouCastColorlessSpell)
    ) || ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::PutCommanderFromCommandZoneIntoHand
                | Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce
                | Effect::BoostColorlessCreaturesYouControl { .. }
        )
    })
}

/// Validate the Command Beacon, Horizon of Progress, and Forsaken Monument parts: each may
/// appear only in its exact card shape.
fn validate_lands_family_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_lands_family_part(ability)
        && !is_command_beacon_card(card)
        && !is_horizon_of_progress_card(card)
        && !is_reflecting_pool_card(card)
        && !is_forsaken_monument_card(card)
    {
        return Err("command-zone-to-hand, any-type-your-lands-could-produce mana, colorless-creature anthems, and colorless mana or spell triggers require exactly Command Beacon's, Horizon of Progress's, Reflecting Pool's, or Forsaken Monument's card shape".into());
    }
    Ok(())
}

/// Bonehoard Dracosaur's upkeep trigger: "At the beginning of your upkeep, exile the top two
/// cards of your library. You may play them this turn. If you exiled a land card this way,
/// create a 3/1 red Dinosaur creature token. If you exiled a nonland card this way, create a
/// Treasure token."
pub fn is_dracosaur_upkeep_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Upkeep,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::ExileTopMayPlayThisTurnCreateTokensByKind {
                count: 2,
                land_token: TokenDefinition::dinosaur_3_1(),
                nonland_token: TokenDefinition::treasure(),
            }]
}

/// Bonehoard Dracosaur: a nonlegendary {3}{R}{R} Dinosaur Dragon creature 5/5 whose abilities
/// are exactly, in XMage's constructor order, flying, first strike, and the upkeep trigger.
pub fn is_bonehoard_dracosaur_card(card: &CardDefinition) -> bool {
    let keyword = |ability: &Ability, keyword: Keyword| {
        is_plain_static_ability(ability, &Effect::StaticSourceKeyword { keyword })
    };
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes
            == [
                Subtype::Named("DINOSAUR".into()),
                Subtype::Named("DRAGON".into()),
            ]
        && card.mana_cost == [ManaSymbol::Generic(3), ManaSymbol::Red, ManaSymbol::Red]
        && card.power == 5
        && card.toughness == 5
        && matches!(
            card.abilities.as_slice(),
            [flying, first_strike, upkeep]
                if keyword(flying, Keyword::Flying)
                    && keyword(first_strike, Keyword::FirstStrike)
                    && is_dracosaur_upkeep_trigger(upkeep)
        )
}

/// Coercive Portal's upkeep vote trigger (the "Will of the council" ability word is cosmetic).
pub fn is_portal_vote_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Upkeep,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::VoteCarnageOrHomage]
}

/// Coercive Portal: a nonlegendary colorless {4} artifact whose only ability is the upkeep
/// vote trigger.
pub fn is_coercive_portal_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(4)]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [vote] if is_portal_vote_trigger(vote))
}

/// The Immortal Sun's draw-step trigger: "At the beginning of your draw step, draw an
/// additional card."
pub fn is_immortal_sun_draw_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Draw,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::DrawCards { amount: 1 }]
}

/// The Immortal Sun: a legendary colorless {6} artifact whose abilities are exactly, in XMage's
/// constructor order, the loyalty-ability lock, the extra draw, the {1} spell cost reduction
/// (every spell, generic only, not optional), and the +1/+1 creature anthem.
pub fn is_immortal_sun_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(6)]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [lock, draw, cost, anthem]
                if is_plain_static_ability(lock, &Effect::PlayersCantActivateLoyaltyAbilities)
                    && is_immortal_sun_draw_trigger(draw)
                    && is_plain_static_ability(
                        cost,
                        &Effect::ReduceSpellGenericCost {
                            amount: 1,
                            card_types: vec![],
                            optional: false,
                        },
                    )
                    && is_plain_static_ability(
                        anthem,
                        &Effect::BoostCreaturesYouControl {
                            power: 1,
                            toughness: 1,
                        },
                    )
        )
}

/// Whether the ability carries a part only Bonehoard Dracosaur, Coercive Portal, or The
/// Immortal Sun may have.
pub fn is_upkeep_draw_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::ExileTopMayPlayThisTurnCreateTokensByKind { .. }
                | Effect::VoteCarnageOrHomage
                | Effect::PlayersCantActivateLoyaltyAbilities
                | Effect::BoostCreaturesYouControl { .. }
        )
    })
}

/// Validate the Bonehoard Dracosaur, Coercive Portal, and The Immortal Sun parts: each may
/// appear only in its exact card shape.
fn validate_upkeep_draw_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_upkeep_draw_family_part(ability)
        && !is_bonehoard_dracosaur_card(card)
        && !is_coercive_portal_card(card)
        && !is_immortal_sun_card(card)
    {
        return Err("exile-and-play upkeep triggers, carnage-or-homage votes, loyalty-ability locks, and creature anthems require exactly Bonehoard Dracosaur's, Coercive Portal's, or The Immortal Sun's card shape".into());
    }
    Ok(())
}

/// XMage's `TargetStackObject()` (also with a `FilterStackObject` whose extra predicate lives
/// in the effect, Untimely Malfunction): exactly one spell or ability on the stack.
pub fn stack_object_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.zones = vec![Zone::Stack];
    target
}

/// Force of Vigor's `TargetPermanent(0, 2, FilterArtifactOrEnchantmentPermanent, false)`: up
/// to two distinct artifact and/or enchantment permanents, any controller.
pub fn up_to_two_artifacts_or_enchantments_target() -> TargetSpec {
    let mut target = artifact_or_enchantment_target();
    target.minimum = 0;
    target.maximum = 2;
    target
}

/// Untimely Malfunction's `TargetCreaturePermanent(1, 2)`: one or two distinct creatures, any
/// controller.
pub fn one_or_two_creatures_target() -> TargetSpec {
    let mut target = creature_permanent_target();
    target.minimum = 1;
    target.maximum = 2;
    target
}

/// The static ability carrying an `Effect::AlternativeCost` (no cost, trigger, activation
/// condition, or targets).
pub fn is_alternative_cost_ability(
    ability: &Ability,
    condition: &Condition,
    cost: &AlternativeSpellCost,
) -> bool {
    ability.kind == AbilityKind::Static
        && ability.cost == Cost::None
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [Effect::AlternativeCost { condition: c, cost: k }] if c == condition && k == cost
        )
}

/// Deflecting Swat's spell ability: "You may choose new targets for target spell or ability."
pub fn is_deflecting_swat_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [stack_object_target()]
        && ability.effects == [Effect::ChooseNewTargetsForTargetStackObject]
}

/// Deflecting Swat: a nonlegendary {2}{R} instant whose abilities are exactly, in XMage's
/// constructor order, "If you control a commander, you may cast this spell without paying its
/// mana cost." and `is_deflecting_swat_spell`.
pub fn is_deflecting_swat_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [alternative, spell]
                if is_alternative_cost_ability(
                    alternative,
                    &Condition::CommanderControlled,
                    &AlternativeSpellCost::WithoutPayingManaCost,
                ) && is_deflecting_swat_spell(spell)
        )
}

/// Force of Vigor's spell ability: "Destroy up to two target artifacts and/or enchantments."
pub fn is_force_of_vigor_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [up_to_two_artifacts_or_enchantments_target()]
        && ability.effects == [Effect::DestroyTarget]
}

/// Force of Vigor: a nonlegendary {2}{G}{G} instant whose abilities are exactly, in XMage's
/// constructor order, "If it's not your turn, you may exile a green card from your hand rather
/// than pay this spell's mana cost." and `is_force_of_vigor_spell`.
pub fn is_force_of_vigor_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [alternative, spell]
                if is_alternative_cost_ability(
                    alternative,
                    &Condition::Not(Box::new(Condition::YourTurn)),
                    &AlternativeSpellCost::ExileCardFromHand { color: Color::Green },
                ) && is_force_of_vigor_spell(spell)
        )
}

/// Untimely Malfunction's spell ability: "Choose one — • Destroy target artifact. • Change the
/// target of target spell or ability with a single target. • One or two target creatures can't
/// block this turn.", the three modes in XMage's order.
pub fn is_untimely_malfunction_spell(ability: &Ability) -> bool {
    let [Effect::Modal { modes }] = ability.effects.as_slice() else {
        return false;
    };
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            modes.as_slice(),
            [destroy, change, cant_block]
                if destroy.targets == [artifact_permanent_target()]
                    && destroy.effects == [Effect::DestroyTarget]
                    && change.targets == [stack_object_target()]
                    && change.effects == [Effect::ChangeTargetOfTargetSingleTargetStackObject]
                    && cant_block.targets == [one_or_two_creatures_target()]
                    && cant_block.effects == [Effect::CantBlockTargetThisTurn]
        )
}

/// Untimely Malfunction: a nonlegendary {1}{R} instant whose only ability is
/// `is_untimely_malfunction_spell`.
pub fn is_untimely_malfunction_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_untimely_malfunction_spell(spell))
}

/// One of Deflecting Swat, Force of Vigor, or Untimely Malfunction.
pub fn is_alt_cost_modal_card(card: &CardDefinition) -> bool {
    is_deflecting_swat_card(card)
        || is_force_of_vigor_card(card)
        || is_untimely_malfunction_card(card)
        || is_flawless_maneuver_card(card)
}

/// Flawless Maneuver's spell ability: "Creatures you control gain indestructible until end of
/// turn." (`GainAbilityControlledEffect(IndestructibleAbility.getInstance(), Duration.EndOfTurn,
/// StaticFilters.FILTER_PERMANENT_CREATURES)`: the affected creatures are fixed on resolution,
/// CR 611.2c); untargeted.
pub fn is_flawless_maneuver_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                keyword: Keyword::Indestructible,
            }]
}

/// Flawless Maneuver: a nonlegendary {2}{W} instant whose abilities are exactly, in XMage's
/// constructor order, "If you control a commander, you may cast this spell without paying its
/// mana cost." and `is_flawless_maneuver_spell`.
pub fn is_flawless_maneuver_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [alternative, spell]
                if is_alternative_cost_ability(
                    alternative,
                    &Condition::CommanderControlled,
                    &AlternativeSpellCost::WithoutPayingManaCost,
                ) && is_flawless_maneuver_spell(spell)
        )
}

/// One of the three spell abilities of `is_alt_cost_modal_card`.
pub fn is_alt_cost_modal_spell(ability: &Ability) -> bool {
    is_deflecting_swat_spell(ability)
        || is_force_of_vigor_spell(ability)
        || is_untimely_malfunction_spell(ability)
        || is_flawless_maneuver_spell(ability)
}

fn is_alt_cost_modal_effect(effect: &Effect) -> bool {
    match effect {
        Effect::AlternativeCost { .. }
        | Effect::ChooseNewTargetsForTargetStackObject
        | Effect::ChangeTargetOfTargetSingleTargetStackObject
        | Effect::CantBlockTargetThisTurn => true,
        Effect::DoIfCostPaid { effect, .. } => is_alt_cost_modal_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_alt_cost_modal_effect),
        Effect::Modal { modes } => modes.iter().any(|mode| {
            mode.effects.iter().any(is_alt_cost_modal_effect)
                || mode.targets.iter().any(is_alt_cost_modal_target)
        }),
        _ => false,
    }
}

fn is_alt_cost_modal_target(target: &TargetSpec) -> bool {
    target.zones.contains(&Zone::Stack)
        || *target == up_to_two_artifacts_or_enchantments_target()
        || *target == one_or_two_creatures_target()
}

/// Whether the ability carries a part only Deflecting Swat, Force of Vigor, or Untimely
/// Malfunction may have (an alternative cost, a stack-object target, the new-targets or
/// change-the-target effects, the can't-block effect, or the up-to-two / one-or-two targets).
pub fn is_alt_cost_modal_family_part(ability: &Ability) -> bool {
    // Tibalt's Trickery's exact spell ability also targets a spell on the stack; it belongs
    // to the random-spell family (`is_random_spell_family_part`).
    !is_tibalts_trickery_spell(ability)
        && !is_counter_target_spell(ability)
        && (ability.effects.iter().any(is_alt_cost_modal_effect)
            || ability.targets.iter().any(is_alt_cost_modal_target))
}

/// Validate the Deflecting Swat, Force of Vigor, and Untimely Malfunction parts: each may
/// appear only in its exact card shape.
fn validate_alt_cost_modal_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_alt_cost_modal_family_part(ability) && !is_alt_cost_modal_card(card) {
        return Err("alternative costs, stack-object targets, new-target and change-the-target effects, can't-block effects, and up-to-two or one-or-two targets require exactly Deflecting Swat's, Force of Vigor's, or Untimely Malfunction's card shape".into());
    }
    Ok(())
}

/// XMage's `StaticFilters.FILTER_CARD_ARTIFACT_AN` as a library-search filter: any artifact
/// card (Reckless Handling's tutor).
pub fn artifact_card_search_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![CardType::Artifact],
        subtypes_any: vec![],
        basic: None,
    }
}

/// Tibalt's Trickery's spell ability: `TargetSpell()` (a spell on the stack, the engine's
/// `stack_object_target`) with the single card-local effect
/// `CounterTargetSpellMillRandomExileUntilMayCastFree`.
pub fn is_tibalts_trickery_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [stack_object_target()]
        && ability.effects == [Effect::CounterTargetSpellMillRandomExileUntilMayCastFree]
}

/// Tibalt's Trickery: a nonlegendary {1}{R} instant whose only ability is
/// `is_tibalts_trickery_spell`.
pub fn is_tibalts_trickery_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_tibalts_trickery_spell(spell))
}

/// Reckless Handling's spell ability, in XMage's order: "Search your library for an artifact
/// card, reveal it, put it into your hand, shuffle" (`SearchLibraryPutInHandEffect(new
/// TargetCardInLibrary(FILTER_CARD_ARTIFACT_AN), true)`), then the card-local "discard a card
/// at random. If an artifact card was discarded this way, Reckless Handling deals 2 damage to
/// each opponent."; untargeted.
pub fn is_reckless_handling_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::SearchLibraryPutInHand {
                    filter: artifact_card_search_filter(),
                    reveal: true,
                },
                Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 2 },
            ]
}

/// Reckless Handling: a nonlegendary {1}{R} sorcery whose only ability is
/// `is_reckless_handling_spell`.
pub fn is_reckless_handling_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_reckless_handling_spell(spell))
}

/// XMage's `new TargetCardInLibrary()` as a library-search filter: any card (Gamble's tutor).
pub fn any_card_search_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![],
        subtypes_any: vec![],
        basic: None,
    }
}

/// Gamble's spell ability, in XMage's order: "Search your library for a card, put that card
/// into your hand" (`SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false)`: no
/// reveal, shuffles), then "discard a card at random" (`DiscardControllerEffect(1, true)`);
/// untargeted.
pub fn is_gamble_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::SearchLibraryPutInHand {
                    filter: any_card_search_filter(),
                    reveal: false,
                },
                Effect::DiscardAtRandom,
            ]
}

/// Gamble: a nonlegendary {R} sorcery whose only ability is `is_gamble_spell`.
pub fn is_gamble_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_gamble_spell(spell))
}

/// XMage's `TargetSpell(StaticFilters.FILTER_SPELL_NON_CREATURE)`: exactly one noncreature
/// spell on the stack.
pub fn noncreature_spell_target() -> TargetSpec {
    let mut target = stack_object_target();
    target.filter.excluded_card_types = vec![CardType::Creature];
    target
}

/// Counterspell's ("Counter target spell.", `TargetSpell()`) or Negate's ("Counter target
/// noncreature spell.", `TargetSpell(FILTER_SPELL_NON_CREATURE)`) spell ability: a plain spell
/// ability whose single effect is `CounterTargetSpell` with that single target.
pub fn is_counter_target_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.effects == [Effect::CounterTargetSpell]
        && (ability.targets == [stack_object_target()]
            || ability.targets == [noncreature_spell_target()])
}

/// Counterspell ({U}{U}, any spell) or Negate ({1}{U}, a noncreature spell): a nonlegendary
/// instant whose only ability is `is_counter_target_spell` with its own target. In no goldfish
/// deck: they reach the goldfish only as Etali, Primal Conqueror hits.
pub fn is_counter_target_spell_card(card: &CardDefinition) -> bool {
    let [spell] = card.abilities.as_slice() else {
        return false;
    };
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.power == 0
        && card.toughness == 0
        && is_counter_target_spell(spell)
        && ((card.mana_cost == [ManaSymbol::Blue, ManaSymbol::Blue]
            && spell.targets == [stack_object_target()])
            || (card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Blue]
                && spell.targets == [noncreature_spell_target()]))
}

/// Demonic Tutor's spell ability: "Search your library for a card and put that card into
/// your hand. Then shuffle." (`SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false,
/// true)`: no reveal; the third argument only changes the rules text); untargeted.
pub fn is_demonic_tutor_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::SearchLibraryPutInHand {
                filter: any_card_search_filter(),
                reveal: false,
            }]
}

/// Demonic Tutor: a nonlegendary {1}{B} sorcery whose only ability is
/// `is_demonic_tutor_spell`. It is in no goldfish deck; it reaches the goldfish only as an
/// Etali, Primal Conqueror hit from an opponent's library.
pub fn is_demonic_tutor_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Black]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_demonic_tutor_spell(spell))
}

/// Eladamri's Call's `FilterCard("creature card")` with `CardType.CREATURE.getPredicate()` as
/// a library-search filter: any creature card.
pub fn creature_card_search_filter() -> SearchLibraryFilter {
    SearchLibraryFilter {
        card_types: vec![CardType::Creature],
        subtypes_any: vec![],
        basic: None,
    }
}

/// Eladamri's Call's spell ability: "Search your library for a creature card, reveal it, put
/// it into your hand, then shuffle." (`SearchLibraryPutInHandEffect(new TargetCardInLibrary(
/// filter), true, true)`: revealed; the third argument only changes the rules text);
/// untargeted.
pub fn is_eladamris_call_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::SearchLibraryPutInHand {
                filter: creature_card_search_filter(),
                reveal: true,
            }]
}

/// Eladamri's Call: a nonlegendary {G}{W} instant whose only ability is
/// `is_eladamris_call_spell`.
pub fn is_eladamris_call_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Green, ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_eladamris_call_spell(spell))
}

/// One of Tibalt's Trickery, Reckless Handling, Gamble, Demonic Tutor, or Eladamri's Call (the
/// tutors share the family's search-to-hand resolution, without the random discard).
pub fn is_random_spell_card(card: &CardDefinition) -> bool {
    is_tibalts_trickery_card(card)
        || is_reckless_handling_card(card)
        || is_gamble_card(card)
        || is_demonic_tutor_card(card)
        || is_eladamris_call_card(card)
}

/// One of the spell abilities of `is_random_spell_card`.
pub fn is_random_spell(ability: &Ability) -> bool {
    is_tibalts_trickery_spell(ability)
        || is_reckless_handling_spell(ability)
        || is_gamble_spell(ability)
        || is_demonic_tutor_spell(ability)
        || is_eladamris_call_spell(ability)
}

/// XMage's `TargetOpponent()`: exactly one opponent player. Players are not objects in any
/// zone, so the spec has no zones; only the engine's player-target casts
/// (`GameState::cast_jeskas_will`) accept it.
pub fn opponent_player_target() -> TargetSpec {
    TargetSpec {
        zones: vec![],
        filter: ObjectFilter {
            controller: Some(ControllerPredicate::Opponent),
            owner: None,
            card_types: vec![],
            subtypes: vec![],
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
    }
}

/// Jeska's Will's spell ability, in XMage's mode order: a single `Modal` whose first mode is
/// `JeskasWillEffect` with `TargetOpponent()` ("Add {R} for each card in target opponent's
/// hand.") and whose second is `ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn)` with no
/// targets. "Choose one. If you control a commander as you cast this spell, you may choose
/// both instead." (`setMoreCondition(2, ControlACommanderCondition.instance)`) is the card's
/// fixed rule, applied by `GameState::cast_jeskas_will`.
pub fn is_jeskas_will_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [Effect::Modal { modes }]
                if modes.len() == 2
                    && modes[0].targets == [opponent_player_target()]
                    && modes[0].effects
                        == [Effect::AddManaForEachCardInTargetOpponentHand {
                            mana: ManaSymbol::Red,
                        }]
                    && modes[1].targets.is_empty()
                    && modes[1].effects == [Effect::ExileTopMayPlayThisTurn { count: 3 }]
        )
}

/// Jeska's Will: a nonlegendary {2}{R} sorcery whose only ability is `is_jeskas_will_spell`.
pub fn is_jeskas_will_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [spell] if is_jeskas_will_spell(spell))
}

fn is_jeskas_will_effect(effect: &Effect) -> bool {
    match effect {
        Effect::AddManaForEachCardInTargetOpponentHand { .. }
        | Effect::ExileTopMayPlayThisTurn { .. } => true,
        Effect::DoIfCostPaid { effect, .. } => is_jeskas_will_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_jeskas_will_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_jeskas_will_effect)),
        _ => false,
    }
}

/// Whether the ability carries a part only Jeska's Will may have (the per-card-in-hand mana
/// effect, the exile-top-may-play effect, or a player target spec) or is its exact spell.
pub fn is_jeskas_will_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(is_jeskas_will_effect)
        || is_jeskas_will_spell(ability)
        || ability.targets.contains(&opponent_player_target())
        || ability.effects.iter().any(|effect| {
            matches!(effect, Effect::Modal { modes }
                if modes.iter().any(|mode| mode.targets.contains(&opponent_player_target())))
        })
}

/// Validate Jeska's Will's parts: each may appear only in its exact card shape.
fn validate_jeskas_will_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_jeskas_will_family_part(ability) && !is_jeskas_will_card(card) {
        return Err("per-card-in-hand mana, exile-top-may-play, and opponent player targets require exactly Jeska's Will's card shape".into());
    }
    Ok(())
}

/// XMage's `TargetCreatureOrPlaneswalker()`: exactly one creature or planeswalker on the
/// battlefield, any controller.
pub fn creature_or_planeswalker_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.card_types = vec![CardType::Creature, CardType::Planeswalker];
    target
}

/// The One Ring's "When The One Ring enters, if you cast it, you gain protection from
/// everything until your next turn.": a controller-scoped ETB trigger with the intervening-if
/// `SourceWasCast` and the single effect
/// `ControllerGainsProtectionFromEverythingUntilYourNextTurn`.
pub fn is_one_ring_protection_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: Some(Condition::SourceWasCast),
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn]
}

/// The One Ring's "At the beginning of your upkeep, you lose 1 life for each burden counter
/// on The One Ring.": an unconditional controller-scoped upkeep trigger.
pub fn is_one_ring_upkeep_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Upkeep,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [Effect::ControllerLosesLifePerSourceCounter {
                counter: CounterType::Burden,
            }]
}

/// The One Ring's "{T}: Put a burden counter on The One Ring, then draw a card for each burden
/// counter on The One Ring.": an unconditional targetless activated ability costing `{T}`.
pub fn is_one_ring_draw_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.cost == Cost::TapSource
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.effects
            == [
                Effect::AddCountersToSource {
                    counter: CounterType::Burden,
                    amount: 1,
                },
                Effect::DrawCardsPerSourceCounter {
                    counter: CounterType::Burden,
                },
            ]
}

/// The One Ring: a legendary {4} artifact whose abilities are exactly, in XMage's constructor
/// order, indestructible, the protection ETB trigger, the burden upkeep trigger, and the
/// burden draw ability.
pub fn is_the_one_ring_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes == [Supertype::Legendary]
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(4)]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [indestructible, protection, upkeep, draw]
                if is_plain_static_ability(
                    indestructible,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Indestructible },
                )
                    && is_one_ring_protection_trigger(protection)
                    && is_one_ring_upkeep_trigger(upkeep)
                    && is_one_ring_draw_ability(draw)
        )
}

/// Trumpeting Carnosaur's "When this creature enters, discover 5.": an unconditional
/// controller-scoped ETB trigger whose single effect is `Discover { amount: 5 }`.
pub fn is_carnosaur_discover_trigger(ability: &Ability) -> bool {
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
        && ability.effects == [Effect::Discover { amount: 5 }]
}

/// Trumpeting Carnosaur's "{2}{R}, Discard this card: It deals 3 damage to target creature or
/// planeswalker." (XMage `SimpleActivatedAbility(Zone.HAND, DamageTargetEffect(3),
/// ManaCostsImpl("{2}{R}"))` + `DiscardSourceCost` + `TargetCreatureOrPlaneswalker`): an
/// unconditional activated ability from the hand (instant timing) with cost
/// `Composite([Mana({2}{R}), DiscardSource])`, one `creature_or_planeswalker_target`, and the
/// single effect `DealDamageToTarget { amount: 3 }`.
pub fn is_carnosaur_hand_damage_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets == [creature_or_planeswalker_target()]
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Red]),
                Cost::DiscardSource,
            ])
        && ability.effects == [Effect::DealDamageToTarget { amount: 3 }]
}

/// Trumpeting Carnosaur: a nonlegendary {4}{R}{R} Dinosaur creature 7/6 whose abilities are
/// exactly, in XMage's constructor order, trample, the discover ETB trigger, and the hand
/// damage ability.
pub fn is_trumpeting_carnosaur_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Named("DINOSAUR".into())]
        && card.mana_cost == [ManaSymbol::Generic(4), ManaSymbol::Red, ManaSymbol::Red]
        && card.power == 7
        && card.toughness == 6
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [trample, discover, damage]
                if is_plain_static_ability(
                    trample,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Trample },
                )
                    && is_carnosaur_discover_trigger(discover)
                    && is_carnosaur_hand_damage_ability(damage)
        )
}

fn is_ring_carnosaur_effect(effect: &Effect) -> bool {
    match effect {
        Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn
        | Effect::ControllerLosesLifePerSourceCounter { .. }
        | Effect::DrawCardsPerSourceCounter { .. }
        | Effect::Discover { .. }
        | Effect::AddCountersToSource {
            counter: CounterType::Burden,
            ..
        } => true,
        Effect::DoIfCostPaid { effect, .. } => is_ring_carnosaur_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_ring_carnosaur_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_ring_carnosaur_effect)),
        _ => false,
    }
}

fn condition_mentions_source_was_cast(condition: &Condition) -> bool {
    match condition {
        Condition::SourceWasCast => true,
        Condition::And(conditions) | Condition::Or(conditions) => {
            conditions.iter().any(condition_mentions_source_was_cast)
        }
        Condition::Not(condition) => condition_mentions_source_was_cast(condition),
        _ => false,
    }
}

fn cost_mentions_burden(cost: &Cost) -> bool {
    match cost {
        Cost::RemoveCounters {
            counter: CounterType::Burden,
            ..
        } => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_burden),
        _ => false,
    }
}

/// Whether the ability carries a part only The One Ring or Trumpeting Carnosaur may have
/// (player protection, burden counters, per-counter life loss or draw, "if you cast it", or
/// discover), or is one of their exact abilities.
pub fn is_ring_carnosaur_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(is_ring_carnosaur_effect)
        || ability
            .trigger
            .as_ref()
            .and_then(|trigger| trigger.condition.as_ref())
            .is_some_and(condition_mentions_source_was_cast)
        || ability
            .activation_condition
            .as_ref()
            .is_some_and(condition_mentions_source_was_cast)
        || cost_mentions_burden(&ability.cost)
        || is_one_ring_protection_trigger(ability)
        || is_one_ring_upkeep_trigger(ability)
        || is_one_ring_draw_ability(ability)
        || is_carnosaur_discover_trigger(ability)
        || is_carnosaur_hand_damage_ability(ability)
}

/// Validate The One Ring's and Trumpeting Carnosaur's parts: each may appear only in its exact
/// card shape.
fn validate_ring_carnosaur_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_ring_carnosaur_family_part(ability)
        && !is_the_one_ring_card(card)
        && !is_trumpeting_carnosaur_card(card)
    {
        return Err("player protection, burden counters, per-counter life loss and draws, \"if you cast it\", and discover require exactly The One Ring's or Trumpeting Carnosaur's card shape".into());
    }
    Ok(())
}

/// Hanweir Battlements' meld partner and melded card names (XMage `MeldEffect("Hanweir
/// Garrison", "Hanweir, the Writhing Township")`).
pub const HANWEIR_MELD_PARTNER: &str = "Hanweir Garrison";
pub const HANWEIR_MELDED: &str = "Hanweir, the Writhing Township";

/// Hanweir Battlements' "{R}, {T}: Target creature gains haste until end of turn.": an
/// unconditional activated ability costing `Composite([Mana({R}), TapSource])` with one
/// `creature_permanent_target` and the single effect `GainAbilityTarget(Haste, EndOfTurn)`.
pub fn is_hanweir_haste_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost == Cost::Composite(vec![Cost::Mana(vec![ManaSymbol::Red]), Cost::TapSource])
        && ability.targets == [creature_permanent_target()]
        && ability.effects
            == [Effect::GainAbilityTarget {
                keyword: Keyword::Haste,
                duration: Duration::EndOfTurn,
            }]
}

/// Hanweir Battlements' "{3}{R}{R}, {T}: If you both own and control Hanweir Battlements and a
/// creature named Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing
/// Township.": an unconditional targetless activated ability costing
/// `Composite([Mana({3}{R}{R}), TapSource])` whose single effect is `MeldSourceWith` the exact
/// Hanweir names.
pub fn is_hanweir_meld_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![
                    ManaSymbol::Generic(3),
                    ManaSymbol::Red,
                    ManaSymbol::Red,
                ]),
                Cost::TapSource,
            ])
        && ability.effects
            == [Effect::MeldSourceWith {
                partner: HANWEIR_MELD_PARTNER.into(),
                melded: HANWEIR_MELDED.into(),
            }]
}

/// Hanweir Battlements: a nonbasic, nonlegendary land with no subtypes whose abilities are
/// exactly, in XMage's constructor order, `{T}: Add {C}`, the haste ability, and the meld
/// ability.
pub fn is_hanweir_battlements_card(card: &CardDefinition) -> bool {
    card.name == "Hanweir Battlements"
        && card.card_types == [CardType::Land]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [mana, haste, meld]
                if *mana == Ability {
                    kind: AbilityKind::Mana,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::TapSource,
                    targets: vec![],
                    effects: vec![Effect::AddMana {
                        mana: ManaSymbol::Colorless,
                        amount: 1,
                    }],
                }
                    && is_hanweir_haste_ability(haste)
                    && is_hanweir_meld_ability(meld)
        )
}

/// Whether the ability carries a meld effect (only Hanweir Battlements' exact meld ability
/// may).
pub fn is_hanweir_family_part(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::MeldSourceWith { .. }))
        || is_hanweir_meld_ability(ability)
}

/// Validate meld: it may appear only as Hanweir Battlements' exact meld ability.
fn validate_hanweir_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_hanweir_family_part(ability)
        && !(is_hanweir_meld_ability(ability) && is_hanweir_battlements_card(card))
    {
        return Err("meld requires exactly Hanweir Battlements' card shape".into());
    }
    Ok(())
}

fn plain_trigger(event: TriggerEvent) -> Option<Trigger> {
    Some(Trigger {
        event,
        condition: None,
        scope: TriggerScope::Controller,
    })
}

fn is_plain_triggered(ability: &Ability, event: TriggerEvent, effect: &Effect) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger == plain_trigger(event)
        && ability.effects == std::slice::from_ref(effect)
}

/// Etali, Primal Conqueror's "When Etali, Primal Conqueror enters the battlefield, each player
/// exiles cards from the top of their library until they exile a nonland card. You may cast
/// any number of spells from among the nonland cards exiled this way without paying their mana
/// costs.": an unconditional controller-scoped ETB trigger whose single effect is
/// `EachPlayerExilesUntilNonlandYouMayCastFree`.
pub fn is_etali_etb_trigger(ability: &Ability) -> bool {
    is_plain_triggered(
        ability,
        TriggerEvent::EntersBattlefield,
        &Effect::EachPlayerExilesUntilNonlandYouMayCastFree,
    )
}

/// Etali's "{9}{G/P}: Transform Etali. Activate only as a sorcery." (XMage
/// `ActivateAsSorceryActivatedAbility(new TransformSourceEffect(), new
/// ManaCostsImpl<>("{9}{G/P}"))`): a targetless activated ability with activation condition
/// `SorcerySpeed`, cost `Mana({9}{G/P})`, and the single effect `TransformSource`.
pub fn is_etali_transform_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.targets.is_empty()
        && ability.cost == Cost::Mana(vec![ManaSymbol::Generic(9), ManaSymbol::PhyrexianGreen])
        && ability.effects == [Effect::TransformSource]
}

/// Etali, Primal Sickness's "Whenever Etali, Primal Sickness deals combat damage to a player,
/// they get that many poison counters." (XMage `DealsCombatDamageToAPlayerTriggeredAbility(
/// new EtaliPrimalSicknessEffect(), false, true)`).
pub fn is_etali_poison_trigger(ability: &Ability) -> bool {
    is_plain_triggered(
        ability,
        TriggerEvent::DealsCombatDamageToPlayer,
        &Effect::DamagedPlayerGetsPoisonCountersEqualToDamage,
    )
}

/// Etali, Primal Sickness (Etali's back face): a legendary 11/11 Phyrexian Elder Dinosaur
/// creature with no mana cost whose abilities are exactly trample, indestructible, and the
/// poison trigger.
fn is_etali_back_face(face: &CardDefinition) -> bool {
    face.name == "Etali, Primal Sickness"
        && face.mana_cost.is_empty()
        && face.supertypes == [Supertype::Legendary]
        && face.card_types == [CardType::Creature]
        && face.subtypes
            == [
                Subtype::Named("PHYREXIAN".into()),
                Subtype::Named("ELDER".into()),
                Subtype::Named("DINOSAUR".into()),
            ]
        && face.power == 11
        && face.toughness == 11
        && face.other_face.is_none()
        && matches!(
            face.abilities.as_slice(),
            [trample, indestructible, poison]
                if is_plain_static_ability(
                    trample,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Trample },
                )
                    && is_plain_static_ability(
                        indestructible,
                        &Effect::StaticSourceKeyword { keyword: Keyword::Indestructible },
                    )
                    && is_etali_poison_trigger(poison)
        )
}

/// Etali, Primal Conqueror: a legendary {5}{R}{R} 7/7 Elder Dinosaur creature whose abilities
/// are exactly, in XMage's constructor order, trample, the exile-and-cast ETB trigger, and the
/// transform ability, with Etali, Primal Sickness (color indicator red and green) as its
/// transforming back face.
pub fn is_etali_card(card: &CardDefinition) -> bool {
    card.name == "Etali, Primal Conqueror"
        && card.mana_cost == [ManaSymbol::Generic(5), ManaSymbol::Red, ManaSymbol::Red]
        && card.supertypes == [Supertype::Legendary]
        && card.card_types == [CardType::Creature]
        && card.subtypes
            == [
                Subtype::Named("ELDER".into()),
                Subtype::Named("DINOSAUR".into()),
            ]
        && card.power == 7
        && card.toughness == 7
        && matches!(
            card.other_face.as_deref(),
            Some(OtherFace::TransformBack { face, color_indicator })
                if is_etali_back_face(face)
                    && *color_indicator == [Color::Red, Color::Green]
        )
        && matches!(
            card.abilities.as_slice(),
            [trample, etb, transform]
                if is_plain_static_ability(
                    trample,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Trample },
                )
                    && is_etali_etb_trigger(etb)
                    && is_etali_transform_ability(transform)
        )
}

fn cost_mentions_phyrexian(cost: &Cost) -> bool {
    match cost {
        Cost::Mana(symbols) => symbols.contains(&ManaSymbol::PhyrexianGreen),
        Cost::Composite(costs) => costs.iter().any(cost_mentions_phyrexian),
        _ => false,
    }
}

/// Whether the ability carries a part only Etali may have (the exile-and-cast effect,
/// transforming, poison counters equal to damage, Phyrexian mana), or is one of its exact
/// abilities.
pub fn is_etali_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::EachPlayerExilesUntilNonlandYouMayCastFree
                | Effect::TransformSource
                | Effect::DamagedPlayerGetsPoisonCountersEqualToDamage
        )
    }) || cost_mentions_phyrexian(&ability.cost)
        || is_etali_etb_trigger(ability)
        || is_etali_transform_ability(ability)
}

/// Validate Etali's parts: each may appear only in Etali's exact card shape (its back face's
/// abilities are checked by `is_etali_card` through `validate_other_face`).
fn validate_etali_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_etali_family_part(ability) && !is_etali_card(card) {
        return Err("exile-and-cast-free, transform, poison-equal-to-damage, and Phyrexian mana require exactly Etali, Primal Conqueror's card shape".into());
    }
    Ok(())
}

/// XMage `SubType.URZAS` as extracted (`xmage::convert_subtype`).
pub fn urzas_subtype() -> Subtype {
    Subtype::Named("URZAS".into())
}

/// Urza's Saga's chapter I grant: "{T}: Add {C}." (XMage `ColorlessManaAbility`).
pub fn urzas_saga_mana_ability() -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddMana {
            mana: ManaSymbol::Colorless,
            amount: 1,
        }],
    }
}

/// Urza's Saga's chapter II grant: "{2}, {T}: Create a 0/0 colorless Construct artifact
/// creature token with 'This creature gets +1/+1 for each artifact you control.'" (XMage
/// `SimpleActivatedAbility(new CreateTokenEffect(new KarnConstructToken()), new
/// GenericManaCost(2))` + `TapSourceCost`).
pub fn urzas_saga_construct_ability() -> Ability {
    Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(2)]),
            Cost::TapSource,
        ]),
        targets: vec![],
        effects: vec![Effect::CreateToken {
            token: TokenDefinition::karn_construct(),
            amount: 1,
        }],
    }
}

/// Urza's Saga's chapter III search filter: mana cost exactly {0} or exactly {1}.
pub fn urzas_saga_search_costs() -> Vec<Vec<ManaSymbol>> {
    vec![vec![ManaSymbol::Generic(0)], vec![ManaSymbol::Generic(1)]]
}

/// Urza's Saga: an Urza's Saga enchantment land with no mana cost whose abilities are exactly,
/// in XMage's order, the Saga rules (three chapters; XMage `SagaAbility` is added after its
/// chapter effects, but its rules are listed first here), chapter I (gains `{T}: Add {C}`),
/// chapter II (gains the Construct ability), and chapter III (the {0}-or-{1} artifact search).
pub fn is_urzas_saga_card(card: &CardDefinition) -> bool {
    card.name == "Urza's Saga"
        && card.mana_cost.is_empty()
        && card.supertypes.is_empty()
        && card.card_types == [CardType::Enchantment, CardType::Land]
        && card.subtypes == [urzas_subtype(), saga_subtype()]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [saga, one, two, three]
                if is_plain_static_ability(saga, &Effect::SagaLoreCounters { final_chapter: 3 })
                    && is_plain_triggered(
                        one,
                        TriggerEvent::SagaChapter { chapter: 1 },
                        &Effect::SourceGainsAbility {
                            ability: Box::new(urzas_saga_mana_ability()),
                        },
                    )
                    && is_plain_triggered(
                        two,
                        TriggerEvent::SagaChapter { chapter: 2 },
                        &Effect::SourceGainsAbility {
                            ability: Box::new(urzas_saga_construct_ability()),
                        },
                    )
                    && is_plain_triggered(
                        three,
                        TriggerEvent::SagaChapter { chapter: 3 },
                        &Effect::SearchLibraryPutArtifactWithManaCost {
                            costs: urzas_saga_search_costs(),
                        },
                    )
        )
}

fn is_urzas_saga_effect(effect: &Effect) -> bool {
    match effect {
        Effect::SagaLoreCounters { .. }
        | Effect::SourceGainsAbility { .. }
        | Effect::SearchLibraryPutArtifactWithManaCost { .. }
        | Effect::BoostSourcePerArtifactYouControl
        | Effect::AddCountersToSource {
            counter: CounterType::Lore,
            ..
        } => true,
        Effect::CreateToken { token, .. } => *token == TokenDefinition::karn_construct(),
        Effect::DoIfCostPaid { effect, .. } => is_urzas_saga_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_urzas_saga_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_urzas_saga_effect)),
        _ => false,
    }
}

fn cost_mentions_lore(cost: &Cost) -> bool {
    match cost {
        Cost::RemoveCounters {
            counter: CounterType::Lore,
            ..
        } => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_lore),
        _ => false,
    }
}

/// Whether the ability carries a part only Urza's Saga may have (Saga rules, chapter
/// triggers, lore counters, gained abilities, the mana-cost artifact search, the Construct
/// token or its per-artifact boost).
pub fn is_urzas_saga_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(is_urzas_saga_effect)
        || matches!(
            ability.trigger,
            Some(Trigger {
                event: TriggerEvent::SagaChapter { .. },
                ..
            })
        )
        || cost_mentions_lore(&ability.cost)
}

/// Validate Urza's Saga's parts: each may appear only in its exact card shape.
fn validate_urzas_saga_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_urzas_saga_family_part(ability) && !is_urzas_saga_card(card) {
        return Err("Saga rules, chapter abilities, lore counters, gained abilities, the mana-cost artifact search, and the Construct token require exactly Urza's Saga's card shape".into());
    }
    Ok(())
}

/// A planeswalker's starting loyalty (CR 306.5b, XMage `setStartingLoyalty(n)`): the
/// intrinsic replacement "this permanent enters with n loyalty counters on it", represented
/// like any other self-entry counters replacement.
pub fn starting_loyalty_ability(loyalty: u8) -> Ability {
    Ability {
        kind: AbilityKind::Replacement,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::SelfEntry {
            replacement: EntryReplacement::WithCounters {
                counter: CounterType::Loyalty,
                amount: loyalty,
            },
        }],
    }
}

/// A loyalty ability (XMage `LoyaltyAbility(effect, loyalty)`): an untargeted,
/// unconditional activated ability whose only cost is the loyalty cost.
pub fn loyalty_ability(loyalty: i8, effects: Vec<Effect>) -> Ability {
    Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::Loyalty(loyalty),
        targets: vec![],
        effects,
    }
}

/// Sarkhan Unbroken's -8 search: "any number of Dragon creature cards" (XMage `FilterCard`
/// with only `SubType.DRAGON.getPredicate()`, so any card with the Dragon subtype; the
/// "creature" in its text is not a predicate), put onto the battlefield untapped under its
/// controller's control, then shuffle (XMage `SearchLibraryPutInPlayEffect(new
/// TargetCardInLibrary(0, Integer.MAX_VALUE, dragonFilter))`: not optional, always shuffles,
/// not revealed).
pub fn sarkhan_unbroken_dragon_search() -> Effect {
    Effect::SearchLibraryPut {
        filter: SearchLibraryFilter {
            card_types: vec![],
            subtypes_any: vec![Subtype::Named("DRAGON".into())],
            basic: None,
        },
        minimum: 0,
        maximum: i32::MAX as usize,
        optional: false,
        fail_to_find: true,
        tapped: false,
        reveal: false,
        shuffle: true,
        library_owner: AffectedPlayer::Controller,
        destination: Zone::Battlefield,
        destination_controller: AffectedPlayer::Controller,
    }
}

/// Sarkhan Unbroken: a {2}{G}{U}{R} legendary Sarkhan planeswalker with starting loyalty 4
/// whose abilities are exactly, in XMage's order: "+1: Draw a card, then add one mana of any
/// color." (`DrawCardSourceControllerEffect(1)` + `AddManaOfAnyColorEffect()`), "-2: Create a
/// 4/4 red Dragon creature token with flying." (`CreateTokenEffect(new DragonToken(), 1)`),
/// and "-8: Search your library for any number of Dragon creature cards, put them onto the
/// battlefield, then shuffle." The starting loyalty is listed first.
pub fn is_sarkhan_unbroken_card(card: &CardDefinition) -> bool {
    card.name == "Sarkhan Unbroken"
        && card.mana_cost
            == [
                ManaSymbol::Generic(2),
                ManaSymbol::Green,
                ManaSymbol::Blue,
                ManaSymbol::Red,
            ]
        && card.supertypes == [Supertype::Legendary]
        && card.card_types == [CardType::Planeswalker]
        && card.subtypes == [Subtype::Named("SARKHAN".into())]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && card.abilities
            == [
                starting_loyalty_ability(4),
                loyalty_ability(
                    1,
                    vec![
                        Effect::DrawCards { amount: 1 },
                        Effect::AddManaAnyColor { amount: 1 },
                    ],
                ),
                loyalty_ability(
                    -2,
                    vec![Effect::CreateToken {
                        token: TokenDefinition::dragon_4_4_flying(),
                        amount: 1,
                    }],
                ),
                loyalty_ability(-8, vec![sarkhan_unbroken_dragon_search()]),
            ]
}

/// Every supported planeswalker card shape. Loyalty counters and loyalty abilities are valid
/// only in one of these.
pub fn is_planeswalker_card(card: &CardDefinition) -> bool {
    is_sarkhan_unbroken_card(card)
}

/// The starting loyalty of a supported planeswalker (its loyalty entry replacement).
pub fn starting_loyalty(card: &CardDefinition) -> Option<u8> {
    card.abilities
        .iter()
        .find_map(|ability| match ability.effects.as_slice() {
            [
                Effect::SelfEntry {
                    replacement:
                        EntryReplacement::WithCounters {
                            counter: CounterType::Loyalty,
                            amount,
                        },
                },
            ] if ability.kind == AbilityKind::Replacement => Some(*amount),
            _ => None,
        })
}

fn cost_mentions_loyalty(cost: &Cost) -> bool {
    match cost {
        Cost::Loyalty(_)
        | Cost::RemoveCounters {
            counter: CounterType::Loyalty,
            ..
        } => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_loyalty),
        _ => false,
    }
}

fn effect_mentions_loyalty(effect: &Effect) -> bool {
    match effect {
        Effect::SelfEntry {
            replacement:
                EntryReplacement::WithCounters {
                    counter: CounterType::Loyalty,
                    ..
                },
        }
        | Effect::AddCountersToSource {
            counter: CounterType::Loyalty,
            ..
        } => true,
        Effect::CreateToken { token, .. } => *token == TokenDefinition::dragon_4_4_flying(),
        Effect::DoIfCostPaid { cost, effect } => {
            cost_mentions_loyalty(cost) || effect_mentions_loyalty(effect)
        }
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(effect_mentions_loyalty),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(effect_mentions_loyalty)),
        _ => false,
    }
}

/// Whether the ability carries a part only a supported planeswalker may have (loyalty
/// counters, a loyalty cost, the Dragon token).
pub fn is_planeswalker_family_part(ability: &Ability) -> bool {
    cost_mentions_loyalty(&ability.cost) || ability.effects.iter().any(effect_mentions_loyalty)
}

/// Validate planeswalker parts: each may appear only in a supported planeswalker's exact
/// shape, and a planeswalker card must be one of those shapes.
fn validate_planeswalker_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_planeswalker_family_part(ability) && !is_planeswalker_card(card) {
        return Err("loyalty counters, loyalty abilities, and the Dragon token require a supported planeswalker's exact card shape (Sarkhan Unbroken)".into());
    }
    Ok(())
}

fn is_random_spell_effect(effect: &Effect) -> bool {
    match effect {
        Effect::CounterTargetSpellMillRandomExileUntilMayCastFree
        | Effect::DiscardAtRandomIfArtifactDamageEachOpponent { .. }
        | Effect::DiscardAtRandom => true,
        Effect::DoIfCostPaid { effect, .. } => is_random_spell_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_random_spell_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_random_spell_effect)),
        _ => false,
    }
}

/// Whether the ability carries a part only Tibalt's Trickery or Reckless Handling may have
/// (the counter-mill-exile-cast effect or the random discard-and-damage effect), or is one of
/// their exact spell abilities.
pub fn is_random_spell_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(is_random_spell_effect) || is_random_spell(ability)
}

/// XMage's `SubType.ADVENTURE`, the subtype of every adventure face (`AdventureSpellCard`).
pub fn adventure_subtype() -> Subtype {
    Subtype::Named("ADVENTURE".into())
}

/// Validate a two-faced card's other face (CR 712, 715). Each face must be a complete valid
/// one-faced definition with its own name. A modal double-faced card is supported only with
/// two land faces (the engine plays either face as the land drop); an adventurer card must be
/// a nonland permanent card whose adventure is an untargeted instant or sorcery with subtype
/// Adventure and a single spell ability of an exact supported shape (`is_zoological_study_card`).
fn validate_other_face(card: &CardDefinition) -> Result<(), String> {
    let Some(other) = card.other_face.as_deref() else {
        return Ok(());
    };
    let face = match other {
        OtherFace::ModalBack(face) | OtherFace::Adventure(face) => face,
        OtherFace::TransformBack { face, .. } => face,
    };
    if face.other_face.is_some() {
        return Err("a card face cannot have another face".into());
    }
    if face.name == card.name {
        return Err("a card's two faces must have different names".into());
    }
    match other {
        OtherFace::ModalBack(back) => {
            back.validate()?;
            if card.card_types != [CardType::Land] || back.card_types != [CardType::Land] {
                return Err(
                    "modal double-faced cards are only supported with two land faces".into(),
                );
            }
            if !card.mana_cost.is_empty() || !back.mana_cost.is_empty() {
                return Err("land faces have no mana cost".into());
            }
        }
        // The back face's characteristics and abilities are checked exactly by `is_etali_card`
        // (its poison trigger is valid only there, so the per-ability validators, which see a
        // face alone, are not run on it).
        OtherFace::TransformBack { .. } => {
            if !is_etali_card(card) {
                return Err(
                    "transforming double-faced cards are only supported in Etali, Primal Conqueror's exact shape"
                        .into(),
                );
            }
        }
        OtherFace::Adventure(adventure) => {
            if adventure.subtypes != [adventure_subtype()] {
                return Err("an adventure face has exactly the Adventure subtype".into());
            }
            adventure.validate_characteristics()?;
            let supported = is_zoological_study_card(adventure)
                || (is_hare_raising_card(adventure) && is_pollen_shield_hare_card(card));
            if !supported {
                return Err(
                    "adventures are only supported in Zoological Study's or Hare Raising's exact shape"
                        .into(),
                );
            }
            if card
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Land | CardType::Instant | CardType::Sorcery))
            {
                return Err("an adventurer card must be a nonland permanent card".into());
            }
        }
    }
    Ok(())
}

/// Zoological Study's spell ability (Monster Manual's adventure; card-local
/// `ZoologicalStudyEffect`): "Mill five cards, then return a creature card milled this way to
/// your hand." Untargeted.
pub fn is_zoological_study_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && ability.effects == [Effect::MillThenReturnCreatureMilledToHand { count: 5 }]
}

/// Zoological Study: the {2}{G} Sorcery — Adventure face of Monster Manual whose only ability
/// is `is_zoological_study_spell`.
pub fn is_zoological_study_card(card: &CardDefinition) -> bool {
    card.name == "Zoological Study"
        && card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes == [adventure_subtype()]
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [spell] if is_zoological_study_spell(spell))
}

/// Validate the Zoological Study part: the mill-then-return effect may appear only in its exact
/// adventure face shape.
fn validate_zoological_study_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::MillThenReturnCreatureMilledToHand { .. }))
        && !is_zoological_study_card(card)
    {
        return Err(
            "mill-then-return-a-creature requires exactly Zoological Study's adventure shape"
                .into(),
        );
    }
    if ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::BoostTargetPerControlledCreatureUntilEndOfTurn
        )
    }) && !is_hare_raising_card(card)
    {
        return Err(
            "+X/+X per creature you control to a target requires exactly Hare Raising's adventure shape"
                .into(),
        );
    }
    if is_valley_questcaller_part(ability) && !is_valley_questcaller_card(card) {
        return Err(
            "batched Rabbit/Bat/Bird/Mouse enter triggers, scry, and their anthem require exactly Valley Questcaller's card shape"
                .into(),
        );
    }
    if ability
        .effects
        .contains(&Effect::CreateTokenCopyOfEachControlledToken)
        && !is_second_harvest_card(card)
    {
        return Err("copy-each-token effects require exactly Second Harvest's card shape".into());
    }
    if ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::CreateXTokenCopiesOfTarget
                | Effect::ControlledTokensGainIndestructibleUntilYourNextTurn
                | Effect::GainLifePerControlledToken
        )
    }) && !is_for_the_common_good_card(card)
    {
        return Err("For the Common Good's effects require exactly its card shape".into());
    }
    if ability
        .effects
        .contains(&Effect::ControlledCreatureTokensHaveAnyColorMana)
        && !is_springleaf_parade_card(card)
    {
        return Err("granting creature tokens an any-color mana ability requires exactly Springleaf Parade's card shape".into());
    }
    if is_clever_concealment_part(ability) && !is_clever_concealment_card(card) {
        return Err("phasing out targets requires exactly Clever Concealment's card shape".into());
    }
    if is_caretakers_talent_part(ability) && !is_caretakers_talent_card(card) {
        return Err("class levels, level-gated token anthems, once-each-turn token-entry draws, and token copies of a target token require exactly Caretaker's Talent's card shape".into());
    }
    if is_warren_warleader_part(ability) && !is_warren_warleader_card(card) {
        return Err("offspring costs and triggers, tapped-and-attacking tokens, and attacking-creature boosts require exactly Warren Warleader's card shape".into());
    }
    if is_jetmir_part(ability) && !is_jetmir_card(card) {
        return Err("tiered controlled-creature anthems and double strike require exactly Jetmir, Nexus of Revels' card shape".into());
    }
    if is_the_great_henge_part(ability) && !is_the_great_henge_card(card) {
        return Err("greatest-power self cost reductions, nontoken-creature-enters triggers, and counters on the entered permanent require exactly The Great Henge's card shape".into());
    }
    if is_enduring_vitality_part(ability) && !is_enduring_vitality_card(card) {
        return Err("granting creatures an any-color mana ability, was-a-creature conditions, and returning as an enchantment require exactly Enduring Vitality's card shape".into());
    }
    if is_sylvan_library_part(ability) && !is_sylvan_library_card(card) {
        return Err(
            "draw-two pay-life-or-put-back draw-step effects require exactly Sylvan Library's card shape"
                .into(),
        );
    }
    if is_skullclamp_part(ability) && !is_skullclamp_card(card) {
        return Err(
            "equipped-creature fixed boosts and equipped-creature-dies triggers require exactly Skullclamp's card shape"
                .into(),
        );
    }
    if is_jacked_rabbit_part(ability) && !is_jacked_rabbit_card(card) {
        return Err(
            "Ravenous X counters, X-at-least trigger conditions, attack triggers, and tokens equal to the source's power require exactly Jacked Rabbit's card shape"
                .into(),
        );
    }
    if ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::BoostCreatureTokensYouControl { .. }))
        && !is_pollen_shield_hare_card(card)
    {
        return Err(
            "creature-token anthems require exactly Pollen-Shield Hare's card shape".into(),
        );
    }
    Ok(())
}

/// Jacked Rabbit: a nonlegendary {X}{1}{W} 1/2 Rabbit Warrior creature whose abilities are
/// exactly, in XMage's order, Ravenous (`EntersWithXPlusOneCounters` replacement, then the
/// controller-scoped "when this enters, if X is 5 or more, draw a card" trigger) and "Whenever
/// this creature attacks, create a number of 1/1 white Rabbit creature tokens equal to its
/// power."
pub fn is_jacked_rabbit_card(card: &CardDefinition) -> bool {
    let plain = |ability: &Ability| {
        ability.activation_condition.is_none()
            && ability.cost == Cost::None
            && ability.targets.is_empty()
    };
    card.name == "Jacked Rabbit"
        && card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Warrior]
        && card.mana_cost == [ManaSymbol::X, ManaSymbol::Generic(1), ManaSymbol::White]
        && card.power == 1
        && card.toughness == 2
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [counters, draw, attack]
                if counters.kind == AbilityKind::Replacement
                    && counters.trigger.is_none()
                    && plain(counters)
                    && counters.effects == [Effect::EntersWithXPlusOneCounters]
                    && draw.kind == AbilityKind::Triggered
                    && plain(draw)
                    && draw.trigger
                        == Some(Trigger {
                            event: TriggerEvent::EntersBattlefield,
                            condition: Some(Condition::XAtLeast(5)),
                            scope: TriggerScope::Controller,
                        })
                    && draw.effects == [Effect::DrawCards { amount: 1 }]
                    && attack.kind == AbilityKind::Triggered
                    && plain(attack)
                    && attack.trigger
                        == Some(Trigger {
                            event: TriggerEvent::Attacks,
                            condition: None,
                            scope: TriggerScope::Controller,
                        })
                    && attack.effects
                        == [Effect::CreateTokensEqualToSourcePower {
                            token: TokenDefinition::rabbit(),
                        }]
        )
}

/// The creature types Valley Questcaller's trigger and anthem look for.
pub const QUESTCALLER_TYPES: [&str; 4] = ["RABBIT", "BAT", "BIRD", "MOUSE"];

/// Whether `subtypes` include a Rabbit, Bat, Bird, or Mouse (`QUESTCALLER_TYPES`).
pub fn has_questcaller_type(subtypes: &[Subtype]) -> bool {
    subtypes.iter().any(|subtype| {
        creature_type_key(subtype).is_some_and(|key| QUESTCALLER_TYPES.contains(&key))
    })
}

/// Valley Questcaller: a nonlegendary {1}{W} 2/3 Rabbit Warrior whose abilities are exactly
/// "Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter, scry 1."
/// and "Other Rabbits, Bats, Birds, and Mice you control get +1/+1."
pub fn is_valley_questcaller_card(card: &CardDefinition) -> bool {
    card.name == "Valley Questcaller"
        && card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Warrior]
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::White]
        && card.power == 2
        && card.toughness == 3
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [scry, anthem]
                if scry.kind == AbilityKind::Triggered
                    && scry.activation_condition.is_none()
                    && scry.cost == Cost::None
                    && scry.targets.is_empty()
                    && scry.trigger
                        == Some(Trigger {
                            event: TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter,
                            condition: None,
                            scope: TriggerScope::Controller,
                        })
                    && scry.effects == [Effect::Scry { amount: 1 }]
                    && is_plain_static_ability(
                        anthem,
                        &Effect::BoostOtherControlledRabbitsBatsBirdsMice {
                            power: 1,
                            toughness: 1,
                        },
                    )
        )
}

/// Whether the ability carries a part only Valley Questcaller may have.
pub fn is_valley_questcaller_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Scry { .. } | Effect::BoostOtherControlledRabbitsBatsBirdsMice { .. }
        )
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        trigger.event == TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter
    })
}

/// Second Harvest: a {2}{G}{G} instant whose only ability is the spell ability "For each token
/// you control, create a token that's a copy of that permanent."
pub fn is_second_harvest_card(card: &CardDefinition) -> bool {
    card.name == "Second Harvest"
        && card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [spell] if is_plain_spell_ability(spell)
                && spell.targets.is_empty()
                && spell.effects == [Effect::CreateTokenCopyOfEachControlledToken]
        )
}

/// XMage's `FilterControlledPermanent("token you control")` + `TokenPredicate.TRUE` as a
/// target: one token permanent its controller controls.
pub fn controlled_token_target() -> TargetSpec {
    TargetSpec {
        zones: vec![Zone::Battlefield],
        filter: ObjectFilter {
            controller: Some(ControllerPredicate::You),
            owner: None,
            card_types: vec![],
            subtypes: vec![],
            excluded_card_types: vec![],
            excluded_subtypes: vec![],
            token: Some(true),
            basic: None,
            minimum_mana_value: None,
            maximum_mana_value: None,
            land_alternative_nonbasic: false,
            keyword: None,
            combat: None,
        },
        minimum: 1,
        maximum: 1,
    }
}

/// For the Common Good: a {X}{X}{G} sorcery whose only ability is the spell ability "Create X
/// tokens that are copies of target token you control. Then tokens you control gain
/// indestructible until your next turn. You gain 1 life for each token you control."
pub fn is_for_the_common_good_card(card: &CardDefinition) -> bool {
    card.name == "For the Common Good"
        && card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::X, ManaSymbol::X, ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [spell] if is_plain_spell_ability(spell)
                && spell.targets == [controlled_token_target()]
                && spell.effects == [
                    Effect::CreateXTokenCopiesOfTarget,
                    Effect::ControlledTokensGainIndestructibleUntilYourNextTurn,
                    Effect::GainLifePerControlledToken,
                ]
        )
}

/// Sylvan Library: a {1}{G} enchantment whose only ability is "At the beginning of your draw
/// step, you may draw two additional cards. If you do, choose two cards in your hand drawn this
/// turn. For each of those cards, pay 4 life or put the card on top of your library."
pub fn is_sylvan_library_card(card: &CardDefinition) -> bool {
    card.name == "Sylvan Library"
        && card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [library] if library.kind == AbilityKind::Triggered
                && library.activation_condition.is_none()
                && library.cost == Cost::None
                && library.targets.is_empty()
                && library.trigger
                    == Some(Trigger {
                        event: TriggerEvent::Draw,
                        condition: None,
                        scope: TriggerScope::Controller,
                    })
                && library.effects == [Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards]
        )
}

/// Whether the ability carries a part only Sylvan Library may have.
pub fn is_sylvan_library_part(ability: &Ability) -> bool {
    ability
        .effects
        .contains(&Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards)
}

/// Skullclamp's "Equip {1}" (XMage `EquipAbility(Outcome.AddAbility, new GenericManaCost(1),
/// false)`): `is_conquerors_flail_equip`'s shape costing {1}.
pub fn is_skullclamp_equip(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.cost == Cost::Mana(vec![ManaSymbol::Generic(1)])
        && ability.targets == [controlled_creature_permanent_target()]
        && ability.effects == [Effect::AttachSourceEquipmentToTarget]
}

/// Skullclamp: a nonlegendary {1} artifact — Equipment whose abilities are exactly, in XMage's
/// order, "Equipped creature gets +1/-1.", "Whenever equipped creature dies, draw two cards.",
/// and "Equip {1}" (`is_skullclamp_equip`).
pub fn is_skullclamp_card(card: &CardDefinition) -> bool {
    card.name == "Skullclamp"
        && card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Equipment]
        && card.mana_cost == [ManaSymbol::Generic(1)]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [boost, dies, equip]
                if is_plain_static_ability(
                    boost,
                    &Effect::BoostEquippedCreature {
                        power: 1,
                        toughness: -1,
                    },
                ) && dies.kind == AbilityKind::Triggered
                    && dies.activation_condition.is_none()
                    && dies.cost == Cost::None
                    && dies.targets.is_empty()
                    && dies.trigger
                        == Some(Trigger {
                            event: TriggerEvent::EquippedCreatureDies,
                            condition: None,
                            scope: TriggerScope::Controller,
                        })
                    && dies.effects == [Effect::DrawCards { amount: 2 }]
                    && is_skullclamp_equip(equip)
        )
}

/// Whether the ability carries a part only Skullclamp may have.
pub fn is_skullclamp_part(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::BoostEquippedCreature { .. }))
        || ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == TriggerEvent::EquippedCreatureDies)
}

/// Whether the ability carries a part only Jacked Rabbit may have.
pub fn is_jacked_rabbit_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::EntersWithXPlusOneCounters | Effect::CreateTokensEqualToSourcePower { .. }
        )
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        trigger.event == TriggerEvent::Attacks
            || matches!(trigger.condition, Some(Condition::XAtLeast(_)))
    })
}

/// Hare Raising's spell ability (Pollen-Shield Hare's adventure): "Target creature you control
/// gains vigilance and gets +X/+X until end of turn, where X is the number of creatures you
/// control." (XMage `GainAbilityTargetEffect(VigilanceAbility)` then
/// `BoostTargetEffect(CreaturesYouControlCount.PLURAL, ..PLURAL)` with
/// `TargetControlledCreaturePermanent()`).
pub fn is_hare_raising_spell(ability: &Ability) -> bool {
    is_plain_spell_ability(ability)
        && ability.targets == [creature_you_control_target()]
        && ability.effects
            == [
                Effect::GainAbilityTarget {
                    keyword: Keyword::Vigilance,
                    duration: Duration::EndOfTurn,
                },
                Effect::BoostTargetPerControlledCreatureUntilEndOfTurn,
            ]
}

/// Hare Raising: the {G} Sorcery — Adventure face of Pollen-Shield Hare whose only ability is
/// `is_hare_raising_spell`.
pub fn is_hare_raising_card(card: &CardDefinition) -> bool {
    card.name == "Hare Raising"
        && card.card_types == [CardType::Sorcery]
        && card.supertypes.is_empty()
        && card.subtypes == [adventure_subtype()]
        && card.mana_cost == [ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [spell] if is_hare_raising_spell(spell))
}

/// Pollen-Shield Hare: a nonlegendary {1}{W} 2/2 Rabbit creature whose only ability is
/// "Creature tokens you control get +1/+1", with Hare Raising as its adventure (or, on the
/// stack or battlefield as the card, its front face alone).
pub fn is_pollen_shield_hare_card(card: &CardDefinition) -> bool {
    card.name == "Pollen-Shield Hare"
        && card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit]
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::White]
        && card.power == 2
        && card.toughness == 2
        && matches!(
            card.abilities.as_slice(),
            [anthem] if is_plain_static_ability(
                anthem,
                &Effect::BoostCreatureTokensYouControl {
                    power: 1,
                    toughness: 1,
                },
            )
        )
        && match card.other_face.as_deref() {
            None => true,
            Some(OtherFace::Adventure(adventure)) => is_hare_raising_card(adventure),
            Some(_) => false,
        }
}

/// Validate the Tibalt's Trickery and Reckless Handling parts: each may appear only in its
/// exact card shape.
fn validate_random_spell_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if ability.effects.iter().any(is_random_spell_effect) && !is_random_spell_card(card) {
        return Err("counter-mill-exile-cast and discard-at-random effects require exactly Tibalt's Trickery's or Reckless Handling's card shape".into());
    }
    Ok(())
}

/// XMage's creature types at the pinned commit (`SubType.getCreatureTypes()`, the list
/// `ChoiceCreatureType` offers), one `CONSTANT<TAB>description` row each.
const CREATURE_TYPES: &str = include_str!("../references/xmage/creature-types.tsv");

/// The canonical key (XMage's `SubType` constant name, e.g. `GOBLIN`) of a creature type, or
/// `None` if `subtype` is not one of XMage's creature types. Card subtypes are imported as the
/// constant name (`Subtype::Named("GOBLIN")`) and token subtypes as the description
/// (`Subtype::Named("Goblin")`); both name the same type. The built-in variants map to their
/// constants (`Equipment`, `Aura`, `Forest`, and `Mountain` are not creature types).
pub fn creature_type_key(subtype: &Subtype) -> Option<&'static str> {
    let name = match subtype {
        Subtype::Rabbit => "RABBIT",
        Subtype::Warrior => "WARRIOR",
        Subtype::Raccoon => "RACCOON",
        Subtype::Bard => "BARD",
        Subtype::Elemental => "ELEMENTAL",
        Subtype::Equipment | Subtype::Aura | Subtype::Forest | Subtype::Mountain => return None,
        Subtype::Named(name) => name.as_str(),
    };
    CREATURE_TYPES
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .find(|(constant, description)| *constant == name || *description == name)
        .map(|(constant, _)| constant)
}

/// XMage's `FilterCreatureCard` + `ChosenSubtypePredicate.TRUE` for a card in hand: a creature
/// card whose printed subtypes include the creature type `chosen` (a `creature_type_key`).
/// Changeling ("all creature types") and type-changing effects on cards in hand are not
/// representable in the IR, so printed subtypes are exact.
pub fn is_creature_card_of_type(card: &CardDefinition, chosen: &str) -> bool {
    card.card_types.contains(&CardType::Creature)
        && card
            .subtypes
            .iter()
            .any(|subtype| creature_type_key(subtype) == Some(chosen))
}

fn effect_adds_mana(effect: &Effect) -> bool {
    match effect {
        Effect::AddManaAnyColor { .. }
        | Effect::AddMana { .. }
        | Effect::AddManaChoice { .. }
        | Effect::AddManaCommanderIdentity { .. }
        | Effect::AddManaForEachControlledPermanent { .. }
        | Effect::AddRestrictedMana { .. }
        | Effect::AddConditionalManaAnyColor { .. }
        | Effect::AddChosenColorManaPerCount { .. }
        | Effect::AddManaToEnchantedPermanentController { .. }
        | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
        | Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => true,
        Effect::DoIfCostPaid { effect, .. } => effect_adds_mana(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(effect_adds_mana),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(effect_adds_mana)),
        _ => false,
    }
}

/// Whether a card has a mana ability (XMage `getAbilities(game).anyMatch(ManaAbility.class::
/// isInstance)`, Moonsilver Key's predicate), exactly or not at all:
///
/// - any `AbilityKind::Mana` ability is one (XMage's `ActivatedManaAbilityImpl`s);
/// - a triggered ability that adds mana and triggers on a permanent being tapped for mana is a
///   triggered mana ability (CR 605.1b; XMage `TriggeredManaAbility`, e.g. Forsaken Monument);
/// - Blinkmoth Urn's beginning-of-precombat-main trigger adds mana but is not one (XMage
///   `BeginningOfFirstMainTriggeredAbility`);
/// - any other ability that adds mana cannot be classified: `None` (fail closed).
pub fn card_has_mana_ability(card: &CardDefinition) -> Option<bool> {
    let mut undetermined = false;
    for ability in &card.abilities {
        if ability.kind == AbilityKind::Mana {
            return Some(true);
        }
        if !ability.effects.iter().any(effect_adds_mana) {
            continue;
        }
        match (
            ability.kind,
            ability.trigger.as_ref().map(|trigger| trigger.event),
        ) {
            (
                AbilityKind::Triggered,
                Some(
                    TriggerEvent::PermanentTappedForMana
                    | TriggerEvent::EnchantedPermanentTappedForMana
                    | TriggerEvent::YouTapPermanentForColorlessMana,
                ),
            ) => return Some(true),
            (AbilityKind::Triggered, Some(TriggerEvent::BeginningOfFirstMain)) => {}
            _ => undetermined = true,
        }
    }
    (!undetermined).then_some(false)
}

/// Moonsilver Key's `MoonsilverKeyPredicate`: a basic land card (`Some(true)`), or an artifact
/// card with a mana ability (`card_has_mana_ability`; `None` when that cannot be determined).
pub fn is_mana_artifact_or_basic_land(card: &CardDefinition) -> Option<bool> {
    if card.card_types.contains(&CardType::Land) && card.supertypes.contains(&Supertype::Basic) {
        return Some(true);
    }
    if !card.card_types.contains(&CardType::Artifact) {
        return Some(false);
    }
    card_has_mana_ability(card)
}

/// Mystic Forge's cast filter (`FilterNonlandCard` + `ColorlessPredicate` OR artifact): a
/// nonland card with a mana cost that is an artifact or colorless (no colored mana symbol in its mana cost; the
/// IR has no color indicators or devoid).
pub fn is_mystic_forge_castable(card: &CardDefinition) -> bool {
    let colorless = card.mana_cost.iter().all(|symbol| {
        matches!(
            symbol,
            ManaSymbol::Generic(_) | ManaSymbol::Colorless | ManaSymbol::X
        )
    });
    // XMage's `PlayFromTopOfLibraryEffect.applies` refuses spells with no mana cost
    // (`spell.getManaCosts().isEmpty()`), so a card with no mana cost (not {0}) is never
    // castable this way.
    !card.card_types.contains(&CardType::Land)
        && !card.mana_cost.is_empty()
        && (card.card_types.contains(&CardType::Artifact) || colorless)
}

fn is_plain_activated_ability(ability: &Ability, cost: &Cost, effect: &Effect) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.cost == *cost
        && ability.effects == std::slice::from_ref(effect)
}

fn is_plain_artifact(card: &CardDefinition, generic: u8) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(generic)]
        && card.power == 0
        && card.toughness == 0
}

/// Belbe's Portal's "{3}, {T}: You may put a creature card of the chosen type from your hand
/// onto the battlefield." (`SimpleActivatedAbility(effect, ManaCostsImpl("{3}"))` then
/// `TapSourceCost`).
pub fn is_belbes_portal_activation(ability: &Ability) -> bool {
    is_plain_activated_ability(
        ability,
        &Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(3)]),
            Cost::TapSource,
        ]),
        &Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield,
    )
}

/// Belbe's Portal: a nonlegendary {5} artifact whose abilities are exactly the as-enters
/// creature-type choice and `is_belbes_portal_activation`.
pub fn is_belbes_portal_card(card: &CardDefinition) -> bool {
    is_plain_artifact(card, 5)
        && matches!(
            card.abilities.as_slice(),
            [choose, put] if is_plain_static_ability(choose, &Effect::ChooseCreatureTypeAsEnters)
                && is_belbes_portal_activation(put)
        )
}

/// Moonsilver Key's "{1}, {T}, Sacrifice this: Search your library for an artifact card with a
/// mana ability or a basic land card, reveal it, put it into your hand, then shuffle."
/// (`GenericManaCost(1)`, then `TapSourceCost`, then `SacrificeSourceCost`).
pub fn is_moonsilver_key_activation(ability: &Ability) -> bool {
    is_plain_activated_ability(
        ability,
        &Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(1)]),
            Cost::TapSource,
            Cost::SacrificeSource,
        ]),
        &Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { reveal: true },
    )
}

/// Moonsilver Key: a nonlegendary {2} artifact whose only ability is
/// `is_moonsilver_key_activation`.
pub fn is_moonsilver_key_card(card: &CardDefinition) -> bool {
    is_plain_artifact(card, 2)
        && matches!(card.abilities.as_slice(), [key] if is_moonsilver_key_activation(key))
}

/// Mystic Forge's "{T}, Pay 1 life: Exile the top card of your library." (`TapSourceCost`, then
/// `PayLifeCost(1)`).
pub fn is_mystic_forge_activation(ability: &Ability) -> bool {
    is_plain_activated_ability(
        ability,
        &Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]),
        &Effect::ExileTopCardsOfLibrary { count: 1 },
    )
}

/// Mystic Forge: a nonlegendary {4} artifact whose abilities are exactly, in XMage's order, the
/// look-at-top static, the cast-from-top static, and `is_mystic_forge_activation`.
pub fn is_mystic_forge_card(card: &CardDefinition) -> bool {
    is_plain_artifact(card, 4)
        && matches!(
            card.abilities.as_slice(),
            [look, cast, exile]
                if is_plain_static_ability(look, &Effect::LookAtTopCardOfLibraryAnyTime)
                    && is_plain_static_ability(
                        cast,
                        &Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary
                    )
                    && is_mystic_forge_activation(exile)
        )
}

/// Anointed Procession ({3}{W}) or Parallel Lives ({3}{G}): a nonlegendary enchantment with
/// no subtypes whose only ability is the plain static `Effect::CreateTwiceThatManyTokens`
/// (Parallel Lives doubles creature tokens only).
pub fn is_token_doubler_card(card: &CardDefinition) -> bool {
    let creature_tokens_only = match card.mana_cost.as_slice() {
        [ManaSymbol::Generic(3), ManaSymbol::White] => false,
        [ManaSymbol::Generic(3), ManaSymbol::Green] => true,
        _ => return false,
    };
    card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [ability] if is_plain_static_ability(
            ability,
            &Effect::CreateTwiceThatManyTokens { creature_tokens_only }
        ))
}

/// Panharmonicon: a nonlegendary {4} artifact whose only ability is the plain static
/// `Effect::EntersTriggersTriggerAdditionalTime`.
pub fn is_panharmonicon_card(card: &CardDefinition) -> bool {
    is_plain_artifact(card, 4)
        && matches!(card.abilities.as_slice(), [ability]
            if is_plain_static_ability(ability, &Effect::EntersTriggersTriggerAdditionalTime))
}

/// Impact Tremors' "Whenever a creature you control enters, this enchantment deals 1 damage to
/// each opponent.": an unconditional, controller-scoped, targetless, cost-free trigger on
/// `CreatureEntersUnderYourControl` whose single effect is 1 damage to each opponent.
pub fn is_impact_tremors_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::CreatureEntersUnderYourControl,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::DealDamage {
                player: AffectedPlayer::EachOpponent,
                amount: 1,
            }]
}

/// Impact Tremors: a nonlegendary {1}{R} enchantment with no subtypes whose only ability is
/// `is_impact_tremors_trigger`.
pub fn is_impact_tremors_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Red]
        && card.power == 0
        && card.toughness == 0
        && matches!(card.abilities.as_slice(), [ability] if is_impact_tremors_trigger(ability))
}

/// Aura Shards' "Whenever a creature you control enters, you may destroy target artifact or
/// enchantment." (XMage `EntersBattlefieldControlledTriggeredAbility(Zone.BATTLEFIELD, new
/// DestroyTargetEffect(), StaticFilters.FILTER_PERMANENT_CREATURE, true)` +
/// `TargetPermanent(FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT)`): an unconditional,
/// controller-scoped, cost-free trigger on `CreatureEntersUnderYourControl` with exactly one
/// `artifact_or_enchantment_target` whose single effect is `MayDestroyTarget`.
pub fn is_aura_shards_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::CreatureEntersUnderYourControl,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets == [artifact_or_enchantment_target()]
        && ability.effects == [Effect::MayDestroyTarget]
}

/// XMage's `TargetControlledCreaturePermanent()`: exactly one creature permanent the
/// ability's controller controls.
pub fn creature_you_control_target() -> TargetSpec {
    let mut target = creature_permanent_target();
    target.filter.controller = Some(ControllerPredicate::You);
    target
}

/// Harvestrite Host's "Whenever this or another Rabbit you control enters, target creature you
/// control gets +1/+0 until end of turn. Then draw a card if this is the second time this
/// ability has resolved this turn.": an unconditional, controller-scoped, cost-free trigger on
/// `ThisOrAnotherControlledRabbitEnters` with one `creature_you_control_target`, whose effects
/// are +1/+0 until end of turn to the target then the second-resolution draw.
pub fn is_harvestrite_host_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets == [creature_you_control_target()]
        && is_harvestrite_host_effects(&ability.effects)
}

pub(crate) fn is_harvestrite_host_effects(effects: &[Effect]) -> bool {
    effects
        == [
            Effect::BoostTarget {
                power: 1,
                toughness: 0,
                duration: Duration::EndOfTurn,
            },
            Effect::DrawCardsIfAbilityResolvedTimesThisTurn {
                times: 2,
                amount: 1,
            },
        ]
}

/// Harvestrite Host: a nonlegendary {2}{W} 3/3 Rabbit Citizen creature whose only ability is
/// `is_harvestrite_host_trigger`.
pub fn is_harvestrite_host_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Named("CITIZEN".into())]
        && card.mana_cost == [ManaSymbol::Generic(2), ManaSymbol::White]
        && card.power == 3
        && card.toughness == 3
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [ability] if is_harvestrite_host_trigger(ability))
}

/// Aura Shards: a nonlegendary {1}{G}{W} enchantment with no subtypes whose only ability is
/// `is_aura_shards_trigger`.
pub fn is_aura_shards_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Green, ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [ability] if is_aura_shards_trigger(ability))
}

/// Whether the ability carries a part only a token doubler, Panharmonicon, Impact Tremors, or
/// Aura Shards may have.
pub fn is_entry_statics_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::CreateTwiceThatManyTokens { .. }
                | Effect::EntersTriggersTriggerAdditionalTime
                | Effect::MayDestroyTarget
                | Effect::DrawCardsIfAbilityResolvedTimesThisTurn { .. }
        )
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::CreatureEntersUnderYourControl
                | TriggerEvent::ThisOrAnotherControlledRabbitEnters
        )
    }) || is_valley_questcaller_part(ability)
        || ability
            .effects
            .contains(&Effect::CreateTokenCopyOfEachControlledToken)
        || ability
            .effects
            .contains(&Effect::CreateXTokenCopiesOfTarget)
}

/// One of the token doublers, Panharmonicon, or Impact Tremors.
pub fn is_entry_statics_card(card: &CardDefinition) -> bool {
    is_token_doubler_card(card)
        || is_panharmonicon_card(card)
        || is_impact_tremors_card(card)
        || is_aura_shards_card(card)
        || is_harvestrite_host_card(card)
        || is_valley_questcaller_card(card)
        || is_second_harvest_card(card)
        || is_for_the_common_good_card(card)
}

/// "{T}: Add one mana of any color. Spend this mana only to cast <condition>, and that spell
/// can't be countered." (`ConditionalAnyColorManaAbility(new TapSourceCost(), 1, builder,
/// true)`): an unconditional targetless `{T}` mana ability adding one conditional mana.
pub fn is_conditional_any_color_mana_ability(
    ability: &Ability,
    condition: SpellManaCondition,
) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost == Cost::TapSource
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::AddConditionalManaAnyColor {
                amount: 1,
                condition,
                spell_cant_be_countered: true,
            }]
}

/// "{2}, {T}: Choose a color. Add an amount of mana of that color equal to <count>."
/// (`ActivatedManaAbilityImpl(Zone.BATTLEFIELD, effect, new GenericManaCost(2))` then
/// `TapSourceCost`).
pub fn is_chosen_color_count_mana_ability(ability: &Ability, count: ChosenColorManaCount) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2)]),
                Cost::TapSource,
            ])
        && ability.targets.is_empty()
        && ability.effects == [Effect::AddChosenColorManaPerCount { count }]
}

fn is_plain_land(card: &CardDefinition, legendary: bool) -> bool {
    card.card_types == [CardType::Land]
        && card.supertypes
            == if legendary {
                vec![Supertype::Legendary]
            } else {
                vec![]
            }
        && card.subtypes.is_empty()
        && card.mana_cost.is_empty()
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
}

/// Delighted Halfling: a nonlegendary {G} 1/2 Halfling Citizen creature with exactly `{T}: Add
/// {C}` and the legendary-spell conditional any-color mana ability.
pub fn is_delighted_halfling_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.mana_cost == [ManaSymbol::Green]
        && card.power == 1
        && card.toughness == 2
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [colorless, conditional] if is_tap_for_colorless_ability(colorless)
                && is_conditional_any_color_mana_ability(
                    conditional,
                    SpellManaCondition::LegendarySpell,
                )
        )
}

/// Cavern of Souls: a nonlegendary land with exactly the as-enters creature-type choice,
/// `{T}: Add {C}`, and the chosen-type creature-spell conditional any-color mana ability.
pub fn is_cavern_of_souls_card(card: &CardDefinition) -> bool {
    is_plain_land(card, false)
        && matches!(
            card.abilities.as_slice(),
            [choose, colorless, conditional]
                if is_plain_static_ability(choose, &Effect::ChooseCreatureTypeAsEnters)
                    && is_tap_for_colorless_ability(colorless)
                    && is_conditional_any_color_mana_ability(
                        conditional,
                        SpellManaCondition::CreatureSpellOfChosenType,
                    )
        )
}

/// Nykthos, Shrine to Nyx: a legendary land with exactly `{T}: Add {C}` and `{2}, {T}:` mana
/// of a chosen color equal to your devotion to it.
pub fn is_nykthos_card(card: &CardDefinition) -> bool {
    is_plain_land(card, true)
        && matches!(
            card.abilities.as_slice(),
            [colorless, devotion] if is_tap_for_colorless_ability(colorless)
                && is_chosen_color_count_mana_ability(
                    devotion,
                    ChosenColorManaCount::DevotionToChosenColor,
                )
        )
}

/// Three Tree City: a legendary land with exactly the as-enters creature-type choice, `{T}:
/// Add {C}`, and `{2}, {T}:` mana of a chosen color equal to the number of creatures you
/// control of the chosen type.
pub fn is_three_tree_city_card(card: &CardDefinition) -> bool {
    is_plain_land(card, true)
        && matches!(
            card.abilities.as_slice(),
            [choose, colorless, count]
                if is_plain_static_ability(choose, &Effect::ChooseCreatureTypeAsEnters)
                    && is_tap_for_colorless_ability(colorless)
                    && is_chosen_color_count_mana_ability(
                        count,
                        ChosenColorManaCount::CreaturesYouControlOfChosenType,
                    )
        )
}

/// One of Delighted Halfling, Cavern of Souls, Nykthos, or Three Tree City.
pub fn is_conditional_mana_card(card: &CardDefinition) -> bool {
    is_delighted_halfling_card(card)
        || is_cavern_of_souls_card(card)
        || is_nykthos_card(card)
        || is_three_tree_city_card(card)
}

/// Whether the ability carries a part only `is_conditional_mana_card` shapes may have.
pub fn is_conditional_mana_part(ability: &Ability) -> bool {
    ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::AddConditionalManaAnyColor { .. } | Effect::AddChosenColorManaPerCount { .. }
        )
    })
}

fn validate_conditional_mana_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_conditional_mana_part(ability) && !is_conditional_mana_card(card) {
        return Err("conditional any-color mana and chosen-color-per-count mana require exactly Delighted Halfling's, Cavern of Souls', Nykthos's, or Three Tree City's card shape".into());
    }
    Ok(())
}

fn validate_entry_statics_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_entry_statics_part(ability) && !is_entry_statics_card(card) {
        return Err("token-doubling, additional-entry-trigger, and creature-enters damage parts require exactly a token doubler's, Panharmonicon's, or Impact Tremors' card shape".into());
    }
    Ok(())
}

/// Burrowguard Mentor: a nonlegendary {G}{W} 0/0 Rabbit Soldier creature whose abilities are
/// exactly, in XMage's constructor order, trample and "Burrowguard Mentor's power and
/// toughness are each equal to the number of creatures you control."
pub fn is_burrowguard_mentor_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Named("SOLDIER".into())]
        && card.mana_cost == [ManaSymbol::Green, ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [trample, cda]
                if is_plain_static_ability(
                    trample,
                    &Effect::StaticSourceKeyword {
                        keyword: Keyword::Trample,
                    },
                ) && is_plain_static_ability(
                    cda,
                    &Effect::SetBasePowerToughnessSourcePerCount {
                        count: PowerToughnessCount::CreaturesYouControl,
                    },
                )
        )
}

/// Regal Bunnicorn: a nonlegendary {1}{W} 0/0 Rabbit Unicorn creature whose only ability is
/// "Regal Bunnicorn's power and toughness are each equal to the number of nonland permanents
/// you control."
pub fn is_regal_bunnicorn_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Rabbit, Subtype::Named("UNICORN".into())]
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [cda] if is_plain_static_ability(
                cda,
                &Effect::SetBasePowerToughnessSourcePerCount {
                    count: PowerToughnessCount::NonlandPermanentsYouControl,
                },
            )
        )
}

/// Burrowguard Mentor or Regal Bunnicorn.
pub fn is_cda_power_toughness_card(card: &CardDefinition) -> bool {
    is_burrowguard_mentor_card(card) || is_regal_bunnicorn_card(card)
}

/// Whether the ability carries a characteristic-defining power/toughness effect.
pub fn is_cda_power_toughness_part(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::SetBasePowerToughnessSourcePerCount { .. }))
}

fn validate_cda_power_toughness_parts(
    card: &CardDefinition,
    ability: &Ability,
) -> Result<(), String> {
    if is_cda_power_toughness_part(ability) && !is_cda_power_toughness_card(card) {
        return Err("characteristic-defining power/toughness requires exactly Burrowguard Mentor's or Regal Bunnicorn's card shape".into());
    }
    Ok(())
}

/// Cabaretti Charm's spell ability: "Choose one — • Cabaretti Charm deals damage equal to the
/// number of creatures you control to target creature or planeswalker. • Creatures you
/// control get +1/+1 and gain trample until end of turn. • Create two 1/1 green and white
/// Citizen creature tokens." (XMage's first mode on the spell ability, then two `addMode`
/// modes in that order.)
pub fn is_cabaretti_charm_spell(ability: &Ability) -> bool {
    let [Effect::Modal { modes }] = ability.effects.as_slice() else {
        return false;
    };
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            modes.as_slice(),
            [damage, overrun, tokens]
                if damage.targets == [creature_or_planeswalker_target()]
                    && damage.effects == [Effect::DealDamageToTargetPerControlledCreature]
                    && overrun.targets.is_empty()
                    && overrun.effects
                        == [
                            Effect::BoostControlledCreaturesUntilEndOfTurn {
                                power: 1,
                                toughness: 1,
                            },
                            Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                                keyword: Keyword::Trample,
                            },
                        ]
                    && tokens.targets.is_empty()
                    && tokens.effects
                        == [Effect::CreateToken {
                            token: TokenDefinition::citizen_green_white(),
                            amount: 2,
                        }]
        )
}

/// Cabaretti Charm: a nonlegendary {R}{G}{W} instant whose only ability is
/// `is_cabaretti_charm_spell`.
pub fn is_cabaretti_charm_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Red, ManaSymbol::Green, ManaSymbol::White]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [spell] if is_cabaretti_charm_spell(spell))
}

/// Whether the ability carries an effect only Cabaretti Charm may have.
pub fn is_cabaretti_charm_part(ability: &Ability) -> bool {
    fn part(effect: &Effect) -> bool {
        match effect {
            Effect::BoostControlledCreaturesUntilEndOfTurn { .. }
            | Effect::DealDamageToTargetPerControlledCreature => true,
            Effect::Modal { modes } => modes.iter().any(|mode| mode.effects.iter().any(part)),
            _ => false,
        }
    }
    ability.effects.iter().any(part)
}

fn validate_cabaretti_charm_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_cabaretti_charm_part(ability) && !is_cabaretti_charm_card(card) {
        return Err("per-creature target damage and fixed controlled-creature boosts require exactly Cabaretti Charm's card shape".into());
    }
    Ok(())
}

/// XMage's `TargetPermanent(StaticFilters.FILTER_CREATURE_FLYING)`: exactly one creature with
/// flying on the battlefield, any controller.
pub fn creature_with_flying_target() -> TargetSpec {
    let mut target = creature_permanent_target();
    target.filter.keyword = Some(Keyword::Flying);
    target
}

/// XMage's `TargetEnchantmentPermanent()`: exactly one enchantment on the battlefield, any
/// controller.
pub fn enchantment_permanent_target() -> TargetSpec {
    let mut target = any_permanent_target();
    target.filter.card_types = vec![CardType::Enchantment];
    target
}

/// Pawpatch Formation's spell ability: "Choose one — • Destroy target creature with flying.
/// • Destroy target enchantment. • Draw a card. Create a Food token." (XMage's first mode on
/// the spell ability, then two `addMode` modes in that order.)
pub fn is_pawpatch_formation_spell(ability: &Ability) -> bool {
    let [Effect::Modal { modes }] = ability.effects.as_slice() else {
        return false;
    };
    is_plain_spell_ability(ability)
        && ability.targets.is_empty()
        && matches!(
            modes.as_slice(),
            [flier, enchantment, food]
                if flier.targets == [creature_with_flying_target()]
                    && flier.effects == [Effect::DestroyTarget]
                    && enchantment.targets == [enchantment_permanent_target()]
                    && enchantment.effects == [Effect::DestroyTarget]
                    && food.targets.is_empty()
                    && food.effects
                        == [
                            Effect::DrawCards { amount: 1 },
                            Effect::CreateToken {
                                token: TokenDefinition::food(),
                                amount: 1,
                            },
                        ]
        )
}

/// Pawpatch Formation: a nonlegendary {1}{G} instant whose only ability is
/// `is_pawpatch_formation_spell`.
pub fn is_pawpatch_formation_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [spell] if is_pawpatch_formation_spell(spell))
}

fn validate_keyword_target_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    let keyword_target = ability
        .targets
        .iter()
        .chain(ability.effects.iter().flat_map(|effect| match effect {
            Effect::Modal { modes } => modes.iter().flat_map(|mode| mode.targets.iter()).collect(),
            _ => Vec::new(),
        }))
        .any(|target| target.filter.keyword.is_some());
    if keyword_target && !is_pawpatch_formation_card(card) {
        return Err(
            "keyword-predicate targets require exactly Pawpatch Formation's card shape".into(),
        );
    }
    let combat_target = ability
        .targets
        .iter()
        .chain(ability.effects.iter().flat_map(|effect| match effect {
            Effect::Modal { modes } => modes.iter().flat_map(|mode| mode.targets.iter()).collect(),
            _ => Vec::new(),
        }))
        .any(|target| target.filter.combat.is_some());
    if combat_target && !is_eiganjo_card(card) {
        return Err(
            "attacking-or-blocking targets require exactly Eiganjo, Seat of the Empire's card shape"
                .into(),
        );
    }
    Ok(())
}

/// XMage's `StaticFilters.FILTER_LAND` as a `SacrificeTargetCost` filter: one land the
/// caster controls.
pub fn sacrifice_a_land_filter() -> PermanentFilter {
    PermanentFilter {
        controller: ControllerPredicate::You,
        token: false,
        untapped: false,
        card_types: vec![CardType::Land],
        excluded_subtypes: vec![],
        minimum_mana_value: None,
    }
}

/// Crop Rotation's spell ability: "As an additional cost to cast this spell, sacrifice a land.
/// Search your library for a land card, put that card onto the battlefield, then shuffle."
/// (XMage `addCost(new SacrificeTargetCost(StaticFilters.FILTER_LAND))` and
/// `SearchLibraryPutInPlayEffect(new TargetCardInLibrary(new FilterLandCard()), false, true)`:
/// untapped, not revealed, not optional, failing to find is legal, always shuffles.)
pub fn is_crop_rotation_spell(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Spell
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.cost
            == Cost::SacrificeTarget {
                filter: sacrifice_a_land_filter(),
            }
        && ability.effects
            == [Effect::SearchLibraryPut {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Land],
                    subtypes_any: vec![],
                    basic: None,
                },
                minimum: 1,
                maximum: 1,
                optional: false,
                fail_to_find: true,
                tapped: false,
                reveal: false,
                shuffle: true,
                library_owner: AffectedPlayer::Controller,
                destination: Zone::Battlefield,
                destination_controller: AffectedPlayer::Controller,
            }]
}

/// Crop Rotation: a nonlegendary {G} instant whose only ability is `is_crop_rotation_spell`.
pub fn is_crop_rotation_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Instant]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Green]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [spell] if is_crop_rotation_spell(spell))
}

/// "When this creature enters, create N <creature token>s." (XMage
/// `EntersBattlefieldTriggeredAbility(new CreateTokenEffect(new <Token>(), N))`, Head of the
/// Homestead): an unconditional, controller-scoped, cost-free, targetless ETB trigger whose
/// single effect creates N >= 1 of one creature token with no abilities (its controller
/// creates them, untapped, CR 111.2).
pub fn is_etb_creature_tokens_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [Effect::CreateToken { token, amount }]
                if *amount >= 1
                    && token.card_types == [CardType::Creature]
                    && token.abilities.is_empty()
                    && token.keywords.is_empty()
        )
}

/// A creature (no other card type, no other face) whose only ability is
/// `is_etb_creature_tokens_trigger`.
pub fn is_etb_tokens_creature_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.other_face.is_none()
        && matches!(card.abilities.as_slice(), [ability] if is_etb_creature_tokens_trigger(ability))
}

/// The ability mentions `Condition::OpponentControlsMoreLands` or
/// `Effect::RepeatPreviousSearchIf` anywhere (scanned from the whole ability so every nested
/// condition, cost, and effect shape is covered).
fn ability_mentions_claim_jumper_parts(ability: &Ability) -> bool {
    let text = format!("{ability:?}");
    text.contains("OpponentControlsMoreLands") || text.contains("RepeatPreviousSearchIf")
}

/// Claim Jumper's Plains search: XMage `SearchLibraryPutInPlayEffect(new
/// TargetCardInLibrary(filter), true)` with `filter = new FilterCard("Plains card")` +
/// `SubType.PLAINS.getPredicate()` (any card with the Plains subtype): one card, failing to find
/// is legal, onto the battlefield tapped under its controller's control, not revealed, then
/// shuffle. `optional` is the optional trigger's "you may" for the first search (declining it
/// declines the whole ability, so nothing is shuffled) and the repeat's own optional flag.
pub fn claim_jumper_plains_search() -> Effect {
    Effect::SearchLibraryPut {
        filter: SearchLibraryFilter {
            card_types: vec![],
            subtypes_any: vec![Subtype::Named("Plains".into())],
            basic: None,
        },
        minimum: 1,
        maximum: 1,
        optional: true,
        fail_to_find: true,
        tapped: true,
        reveal: false,
        shuffle: true,
        library_owner: AffectedPlayer::Controller,
        destination: Zone::Battlefield,
        destination_controller: AffectedPlayer::Controller,
    }
}

/// Claim Jumper's "When Claim Jumper enters, if an opponent controls more lands than you, you
/// may search your library for a Plains card and put it onto the battlefield tapped. Then if
/// an opponent controls more lands than you, repeat this process once. If you search your
/// library this way, shuffle.": a controller-scoped ETB trigger with that intervening-if, no
/// cost or targets, whose effects are the optional Plains search then
/// `RepeatPreviousSearchIf` with the same condition.
pub fn is_claim_jumper_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: Some(Condition::OpponentControlsMoreLands),
                scope: TriggerScope::Controller,
            })
        && ability.activation_condition.is_none()
        && ability.cost == Cost::None
        && ability.targets.is_empty()
        && ability.effects
            == [
                claim_jumper_plains_search(),
                Effect::RepeatPreviousSearchIf {
                    condition: Condition::OpponentControlsMoreLands,
                },
            ]
}

/// Claim Jumper: a creature whose abilities are vigilance then `is_claim_jumper_trigger`.
pub fn is_claim_jumper_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [vigilance, trigger]
                if is_plain_static_ability(
                    vigilance,
                    &Effect::StaticSourceKeyword { keyword: Keyword::Vigilance },
                ) && is_claim_jumper_trigger(trigger)
        )
}

/// One of Belbe's Portal, Moonsilver Key, or Mystic Forge.
pub fn is_portal_key_forge_card(card: &CardDefinition) -> bool {
    is_belbes_portal_card(card) || is_moonsilver_key_card(card) || is_mystic_forge_card(card)
}

fn is_portal_key_forge_effect(effect: &Effect) -> bool {
    match effect {
        Effect::ChooseCreatureTypeAsEnters
        | Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield
        | Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { .. }
        | Effect::LookAtTopCardOfLibraryAnyTime
        | Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary
        | Effect::ExileTopCardsOfLibrary { .. } => true,
        Effect::DoIfCostPaid { effect, .. } => is_portal_key_forge_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_portal_key_forge_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_portal_key_forge_effect)),
        _ => false,
    }
}

/// Whether the ability carries a part only Belbe's Portal, Moonsilver Key, or Mystic Forge may
/// have.
pub fn is_portal_key_forge_family_part(ability: &Ability) -> bool {
    ability.effects.iter().any(is_portal_key_forge_effect)
}

/// Validate the Belbe's Portal, Moonsilver Key, and Mystic Forge parts: each may appear only
/// in its exact card shape.
fn validate_portal_key_forge_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    // Cavern of Souls and Three Tree City also choose a creature type as they enter.
    if is_portal_key_forge_family_part(ability)
        && !is_portal_key_forge_card(card)
        && !(is_conditional_mana_card(card)
            && is_plain_static_ability(ability, &Effect::ChooseCreatureTypeAsEnters))
    {
        return Err("chosen-creature-type, mana-artifact-or-basic-land search, look-at-top, cast-from-top, and exile-top effects require exactly Belbe's Portal's, Moonsilver Key's, or Mystic Forge's card shape".into());
    }
    Ok(())
}

/// One of Halo Fountain's activated abilities: an untargeted, unconditional activated ability
/// costing exactly `mana`, `{T}`, then untapping `count` tapped creatures, with exactly
/// `effects`.
fn is_halo_activation(
    ability: &Ability,
    mana: &[ManaSymbol],
    count: usize,
    effects: &[Effect],
) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(mana.to_vec()),
                Cost::TapSource,
                Cost::UntapTappedCreatures { count },
            ])
        && ability.effects == effects
}

/// Halo Fountain: a nonlegendary {2}{W} artifact whose abilities are exactly, in XMage's
/// order, `{W}, {T}, untap a tapped creature you control: create a Citizen token`, `{W}{W},
/// {T}, untap two: draw a card`, and `{W}{W}{W}{W}{W}, {T}, untap fifteen: you win the game`.
pub fn is_halo_fountain_card(card: &CardDefinition) -> bool {
    use ManaSymbol::White;
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && card.mana_cost == [ManaSymbol::Generic(2), White]
        && card.power == 0
        && card.toughness == 0
        && card.other_face.is_none()
        && matches!(
            card.abilities.as_slice(),
            [token, draw, win]
                if is_halo_activation(
                    token,
                    &[White],
                    1,
                    &[Effect::CreateToken {
                        token: TokenDefinition::citizen_green_white(),
                        amount: 1,
                    }],
                ) && is_halo_activation(
                    draw,
                    &[White, White],
                    2,
                    &[Effect::DrawCards { amount: 1 }],
                ) && is_halo_activation(
                    win,
                    &[White, White, White, White, White],
                    15,
                    &[Effect::WinGame],
                )
        )
}

/// An ability that uses a Halo Fountain-only cost or effect.
pub fn is_halo_fountain_part(ability: &Ability) -> bool {
    fn mentions(cost: &Cost) -> bool {
        match cost {
            Cost::UntapTappedCreatures { .. } => true,
            Cost::Composite(costs) => costs.iter().any(mentions),
            _ => false,
        }
    }
    mentions(&ability.cost)
        || ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::WinGame))
}

fn validate_halo_fountain_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    if is_halo_fountain_part(ability) && !is_halo_fountain_card(card) {
        return Err("untapping tapped creatures as a cost and winning the game require exactly Halo Fountain's card shape".into());
    }
    Ok(())
}

/// XMage's `TargetControlledCreaturePermanent()`: exactly one creature permanent the
/// activating player controls (Equip's default target).
pub fn controlled_creature_permanent_target() -> TargetSpec {
    let mut target = creature_permanent_target();
    target.filter.controller = Some(ControllerPredicate::You);
    target
}

/// Conqueror's Flail's "Equip {2}" (XMage `EquipAbility(Outcome.BoostCreature, new
/// GenericManaCost(2), false)`): an activated ability costing {2}, activated only as a sorcery,
/// targeting one creature you control, whose single effect attaches the source to it.
pub fn is_conquerors_flail_equip(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.cost == Cost::Mana(vec![ManaSymbol::Generic(2)])
        && ability.targets == [controlled_creature_permanent_target()]
        && ability.effects == [Effect::AttachSourceEquipmentToTarget]
}

/// Conqueror's Flail: a nonlegendary {2} artifact — Equipment whose abilities are exactly, in
/// XMage's order, the per-color equipped boost, the cast prohibition, and
/// `is_conquerors_flail_equip`.
pub fn is_conquerors_flail_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Artifact]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Equipment]
        && card.mana_cost == [ManaSymbol::Generic(2)]
        && card.power == 0
        && card.toughness == 0
        && matches!(
            card.abilities.as_slice(),
            [boost, prohibit, equip]
                if is_plain_static_ability(
                    boost,
                    &Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl
                ) && is_plain_static_ability(
                    prohibit,
                    &Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature
                ) && is_conquerors_flail_equip(equip)
        )
}

/// A `{T}: Add {G}` mana ability (XMage `GreenManaAbility`), optionally with the Ferocious
/// restriction and amount.
fn is_green_tap_mana_ability(ability: &Ability, amount: u8, condition: Option<Condition>) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.activation_condition == condition
        && ability.cost == Cost::TapSource
        && ability.targets.is_empty()
        && ability.effects
            == [Effect::AddMana {
                mana: ManaSymbol::Green,
                amount,
            }]
}

/// Fanatic of Rhonas's "Eternalize {2}{G}{G}" (XMage `EternalizeAbility(new
/// ManaCostsImpl<>("{2}{G}{G}"), this)`: zone GRAVEYARD, the mana cost then
/// `ExileSourceFromGraveCost`, `TimingRule.SORCERY`).
pub fn is_fanatic_of_rhonas_eternalize(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.targets.is_empty()
        && ability.cost
            == Cost::Composite(vec![
                Cost::Mana(vec![
                    ManaSymbol::Generic(2),
                    ManaSymbol::Green,
                    ManaSymbol::Green,
                ]),
                Cost::ExileSourceFromGraveyard,
            ])
        && ability.effects == [Effect::EternalizeSourceCard]
}

/// Fanatic of Rhonas: a nonlegendary {1}{G} 1/4 Snake Druid creature whose abilities are
/// exactly `{T}: Add {G}.`, Ferocious `{T}: Add {G}{G}{G}{G}.` (XMage
/// `ActivateIfConditionManaAbility` + `FerociousCondition`: activate only if you control a
/// creature with power 4 or greater), and `is_fanatic_of_rhonas_eternalize`.
pub fn is_fanatic_of_rhonas_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes
            == [
                Subtype::Named("SNAKE".into()),
                Subtype::Named("DRUID".into()),
            ]
        && card.mana_cost == [ManaSymbol::Generic(1), ManaSymbol::Green]
        && card.power == 1
        && card.toughness == 4
        && matches!(
            card.abilities.as_slice(),
            [green, ferocious, eternalize]
                if is_green_tap_mana_ability(green, 1, None)
                    && is_green_tap_mana_ability(
                        ferocious,
                        4,
                        Some(Condition::ControlsCreatureWithPowerAtLeast(4))
                    )
                    && is_fanatic_of_rhonas_eternalize(eternalize)
        )
}

/// Vaultborn Tyrant's "Whenever this or another creature with power 4 or greater you control
/// enters, you gain 3 life and draw a card."
pub fn is_vaultborn_tyrant_enters_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power: 4 },
                condition: None,
                scope: TriggerScope::Controller,
            })
        && ability.effects
            == [
                Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 3,
                },
                Effect::DrawCards { amount: 1 },
            ]
}

/// Vaultborn Tyrant's "When this dies, if it's not a token, create a token that's a copy of
/// it, except it's an artifact in addition to its other types." (XMage
/// `DiesSourceTriggeredAbility(...).withInterveningIf(SourceMatchesFilterCondition(not token))`).
pub fn is_vaultborn_tyrant_dies_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.trigger
            == Some(Trigger {
                event: TriggerEvent::Dies,
                condition: Some(Condition::SourceIsNotToken),
                scope: TriggerScope::Controller,
            })
        && ability.effects == [Effect::CreateArtifactTokenCopyOfSource]
}

/// Vaultborn Tyrant: a nonlegendary {5}{G}{G} 6/6 Dinosaur creature whose abilities are
/// exactly trample, `is_vaultborn_tyrant_enters_trigger`, and `is_vaultborn_tyrant_dies_trigger`.
pub fn is_vaultborn_tyrant_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Creature]
        && card.supertypes.is_empty()
        && card.subtypes == [Subtype::Named("DINOSAUR".into())]
        && card.mana_cost == [ManaSymbol::Generic(5), ManaSymbol::Green, ManaSymbol::Green]
        && card.power == 6
        && card.toughness == 6
        && is_vaultborn_tyrant_shape(card)
}

/// Vaultborn Tyrant's abilities, in XMage's order.
fn is_vaultborn_tyrant_shape(card: &CardDefinition) -> bool {
    matches!(
        card.abilities.as_slice(),
        [trample, enters, dies]
            if is_plain_static_ability(
                trample,
                &Effect::StaticSourceKeyword { keyword: Keyword::Trample }
            ) && is_vaultborn_tyrant_enters_trigger(enters)
                && is_vaultborn_tyrant_dies_trigger(dies)
    )
}

/// The token copy a Vaultborn Tyrant's dies trigger creates (`Effect::
/// CreateArtifactTokenCopyOfSource`): the printed Vaultborn Tyrant with the artifact type added
/// (`[Artifact, Creature]`). Its abilities are Vaultborn Tyrant's, so its dies trigger exists
/// but never triggers (it is a token).
pub fn is_vaultborn_tyrant_token_copy(card: &CardDefinition) -> bool {
    let mut printed = card.clone();
    printed
        .card_types
        .retain(|kind| *kind != CardType::Artifact);
    card.card_types == [CardType::Artifact, CardType::Creature]
        && is_vaultborn_tyrant_card(&printed)
}

/// The token Fanatic of Rhonas's eternalize creates (`Effect::EternalizeSourceCard`): the
/// printed Fanatic of Rhonas with no mana cost, 4/4, and Zombie appended to its subtypes (its
/// color, black, is not part of the card definition; the engine records it).
pub fn is_eternalized_fanatic_of_rhonas(card: &CardDefinition) -> bool {
    let mut printed = card.clone();
    printed.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Green];
    printed.power = 1;
    printed.toughness = 4;
    printed.subtypes.pop();
    card.mana_cost.is_empty()
        && card.power == 4
        && card.toughness == 4
        && card.subtypes.last() == Some(&Subtype::Named("ZOMBIE".into()))
        && is_fanatic_of_rhonas_card(&printed)
}

/// One of Conqueror's Flail, Fanatic of Rhonas, or Vaultborn Tyrant.
pub fn is_flail_fanatic_vaultborn_card(card: &CardDefinition) -> bool {
    is_conquerors_flail_card(card)
        || is_fanatic_of_rhonas_card(card)
        || is_vaultborn_tyrant_card(card)
}

/// A card definition the engine may hold for this family: one of the three printed cards, or
/// one of the two token copies the family creates.
pub fn is_flail_fanatic_vaultborn_object(card: &CardDefinition) -> bool {
    is_flail_fanatic_vaultborn_card(card)
        || is_vaultborn_tyrant_token_copy(card)
        || is_eternalized_fanatic_of_rhonas(card)
}

fn is_flail_fanatic_vaultborn_effect(effect: &Effect) -> bool {
    match effect {
        Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl
        | Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature
        | Effect::AttachSourceEquipmentToTarget
        | Effect::EternalizeSourceCard
        | Effect::CreateArtifactTokenCopyOfSource => true,
        Effect::DoIfCostPaid { effect, .. } => is_flail_fanatic_vaultborn_effect(effect),
        Effect::IfXAtLeast { effects, .. } => effects.iter().any(is_flail_fanatic_vaultborn_effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(is_flail_fanatic_vaultborn_effect)),
        _ => false,
    }
}

fn cost_mentions_graveyard_exile(cost: &Cost) -> bool {
    match cost {
        Cost::ExileSourceFromGraveyard => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_graveyard_exile),
        _ => false,
    }
}

fn condition_mentions_not_token(condition: &Condition) -> bool {
    match condition {
        Condition::SourceIsNotToken => true,
        Condition::And(conditions) | Condition::Or(conditions) => {
            conditions.iter().any(condition_mentions_not_token)
        }
        Condition::Not(condition) => condition_mentions_not_token(condition),
        _ => false,
    }
}

/// Whether the ability carries a part only Conqueror's Flail, Fanatic of Rhonas, or Vaultborn
/// Tyrant may have: their effects, the graveyard-exile cost, the this-or-another enters
/// trigger, a dies trigger, or the not-a-token condition.
pub fn is_flail_fanatic_vaultborn_family_part(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(is_flail_fanatic_vaultborn_effect)
        || cost_mentions_graveyard_exile(&ability.cost)
        || ability.trigger.as_ref().is_some_and(|trigger| {
            matches!(
                trigger.event,
                TriggerEvent::ThisOrAnotherControlledCreatureEnters { .. } | TriggerEvent::Dies
            ) || trigger
                .condition
                .as_ref()
                .is_some_and(condition_mentions_not_token)
        })
        || ability
            .activation_condition
            .as_ref()
            .is_some_and(condition_mentions_not_token)
}

/// Whether the ability is one of the family's two sorcery-speed activations (equip,
/// eternalize) on its exact card.
fn is_flail_fanatic_sorcery_activation(card: &CardDefinition, ability: &Ability) -> bool {
    (is_conquerors_flail_card(card) && is_conquerors_flail_equip(ability))
        || (is_skullclamp_card(card) && is_skullclamp_equip(ability))
        || (is_fanatic_of_rhonas_card(card) && is_fanatic_of_rhonas_eternalize(ability))
}

/// Validate the Conqueror's Flail, Fanatic of Rhonas, and Vaultborn Tyrant parts: each may
/// appear only in its exact card shape.
fn validate_flail_fanatic_vaultborn_parts(
    card: &CardDefinition,
    ability: &Ability,
) -> Result<(), String> {
    let shared_with_other_card = (is_skullclamp_card(card) && is_skullclamp_equip(ability))
        || (is_enduring_vitality_card(card) && is_enduring_glimmer_trigger(ability));
    if is_flail_fanatic_vaultborn_family_part(ability)
        && !is_flail_fanatic_vaultborn_object(card)
        && !shared_with_other_card
    {
        return Err("equipped-creature color boost, opponents-can't-cast, equip attach, eternalize, graveyard-exile costs, this-or-another enters triggers, dies triggers, not-a-token conditions, and artifact token copies require exactly Conqueror's Flail's, Fanatic of Rhonas's, or Vaultborn Tyrant's card shape".into());
    }
    Ok(())
}

fn effect_mentions_cube_rings(effect: &Effect) -> bool {
    match effect {
        Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
        | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. }
        | Effect::CopyTriggeringAbility => true,
        Effect::DoIfCostPaid { effect, .. } => effect_mentions_cube_rings(effect),
        Effect::Modal { modes } => modes
            .iter()
            .any(|mode| mode.effects.iter().any(effect_mentions_cube_rings)),
        _ => false,
    }
}

/// Validate the Cosmic Cube and Rings of Brighthearth parts: ward, the attack trigger, its
/// look-and-cast, the activation trigger, and the copy may appear only in their exact card
/// shapes.
fn validate_cube_rings_parts(card: &CardDefinition, ability: &Ability) -> Result<(), String> {
    let event = ability.trigger.as_ref().map(|trigger| trigger.event);
    let cube_part = matches!(
        event,
        Some(TriggerEvent::YouAttack | TriggerEvent::BecomesTargetOfOpponentObject)
    ) || ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
                | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. }
        )
    });
    let warren_attack = event == Some(TriggerEvent::YouAttack) && is_warren_warleader_card(card);
    if cube_part && !is_cosmic_cube_card(card) && !is_tyrranax_rex_card(card) && !warren_attack {
        return Err("ward, whenever-you-attack triggers, and look-and-cast-free require exactly Cosmic Cube's shape: an artifact with ward {N} and the look-at-six attack trigger".into());
    }
    let rings_part = event == Some(TriggerEvent::YouActivateNonManaAbility)
        || ability.effects.iter().any(|effect| {
            effect_mentions_cube_rings(effect)
                && !matches!(
                    effect,
                    Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
                        | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. }
                )
        });
    if rings_part && !is_rings_of_brighthearth_card(card) {
        return Err("activate-an-ability triggers and copy-that-ability require exactly Rings of Brighthearth's shape: an artifact whose single trigger may pay {N} to copy the activated non-mana ability".into());
    }
    Ok(())
}

/// Whether the cost is or contains a channel-only part (`DiscardSource`,
/// `ManaReducedPerLegendaryCreature`).
fn cost_mentions_channel(cost: &Cost) -> bool {
    match cost {
        Cost::DiscardSource | Cost::ManaReducedPerLegendaryCreature(_) => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_channel),
        _ => false,
    }
}

/// Whether the condition is or contains `SorcerySpeed`.
fn condition_mentions_sorcery_speed(condition: &Condition) -> bool {
    match condition {
        Condition::SorcerySpeed => true,
        Condition::And(conditions) | Condition::Or(conditions) => {
            conditions.iter().any(condition_mentions_sorcery_speed)
        }
        Condition::Not(condition) => condition_mentions_sorcery_speed(condition),
        _ => false,
    }
}

/// Validate the Aggravated Assault, Boseiju, and Wild Growth parts: each may appear only in its
/// exact shape.
fn validate_phase_channel_aura_parts(
    card: &CardDefinition,
    ability: &Ability,
) -> Result<(), String> {
    let sorcery_speed = ability
        .activation_condition
        .as_ref()
        .is_some_and(condition_mentions_sorcery_speed)
        || ability
            .trigger
            .as_ref()
            .and_then(|trigger| trigger.condition.as_ref())
            .is_some_and(condition_mentions_sorcery_speed)
        || ability.effects.iter().any(|effect| {
            matches!(effect, Effect::SelfEntry {
                replacement: EntryReplacement::TappedUnless { condition },
            } if condition_mentions_sorcery_speed(condition))
        });
    let assault_parts = sorcery_speed
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::UntapAllControlledCreatures | Effect::AdditionalCombatAndMainPhase
            )
        });
    let etali_transform = is_etali_transform_ability(ability) && is_etali_card(card);
    let vitalize = is_vitalize_spell(ability) && card.card_types == [CardType::Instant];
    // Caretaker's Talent's level-ups are sorcery-speed (CR 716.2a); the card shape pins them.
    let class_level_up = is_caretakers_talent_card(card)
        && ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::GainClassLevel { .. }));
    if assault_parts
        && !is_aggravated_assault_ability(ability)
        && !is_flail_fanatic_sorcery_activation(card, ability)
        && !etali_transform
        && !vitalize
        && !class_level_up
    {
        return Err("sorcery-speed activation, untap-all-creatures, and additional combat-and-main-phase require exactly Aggravated Assault's shape: an untargeted activated ability with a mana cost, activated only as a sorcery, that untaps all creatures you control then adds an additional combat phase followed by an additional main phase".into());
    }
    let channel_parts = cost_mentions_channel(&ability.cost)
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield
            )
        })
        || ability
            .targets
            .iter()
            .any(|target| target.filter.land_alternative_nonbasic);
    let channel_shape = is_boseiju_channel_ability(ability)
        || (is_eiganjo_channel_ability(ability) && is_eiganjo_card(card))
        || (is_sokenzan_channel_ability(ability) && is_sokenzan_card(card))
        || (is_carnosaur_hand_damage_ability(ability) && is_trumpeting_carnosaur_card(card));
    if channel_parts && !channel_shape {
        return Err("discard-this-card costs, legendary-creature cost reduction, nonbasic-land target alternatives, and target-controller land searches require exactly Boseiju, Who Endures', Sokenzan, Crucible of Defiance's, or Trumpeting Carnosaur's hand-activated shape".into());
    }
    if ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::CreateTokensWithHasteUntilEndOfTurn { .. }))
        && !(is_sokenzan_channel_ability(ability) && is_sokenzan_card(card))
    {
        return Err("create-tokens-with-haste requires exactly Sokenzan, Crucible of Defiance's shape: a legendary land whose single channel ability creates two Spirit tokens".into());
    }
    let utopia_parts = ability.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::EnchantForest
                | Effect::ChooseColorAsEnters
                | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
        )
    }) || ability.targets.contains(&forest_permanent_target());
    if utopia_parts && !is_utopia_sprawl_card(card) {
        return Err("enchant Forest, choose-a-color-as-enters, and chosen-color enchanted-Forest mana triggers require exactly Utopia Sprawl's shape: an Aura enchantment with an enchant-Forest spell, Enchant Forest, an as-enters color choice, and a whenever-enchanted-Forest-is-tapped-for-mana trigger".into());
    }
    let rex_parts = ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::CantBeCounteredSource))
        || format!("{:?}", ability.effects).contains("Toxic(");
    if rex_parts && !is_tyrranax_rex_card(card) {
        return Err("can't-be-countered and toxic require exactly Tyrranax Rex's shape: a Phyrexian Dinosaur creature with can't be countered, trample, ward {N}, haste, and toxic N".into());
    }
    let aura_parts = ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| trigger.event == TriggerEvent::EnchantedPermanentTappedForMana)
        || ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::EnchantLand
                    | Effect::AttachToTarget
                    | Effect::AddManaToEnchantedPermanentController { .. }
            )
        });
    if aura_parts && !is_wild_growth_card(card) && !is_utopia_sprawl_card(card) {
        return Err("enchant land, attach-to-target, and enchanted-land mana triggers require exactly Wild Growth's shape: an Aura enchantment with an enchant-land spell, Enchant land, and a whenever-enchanted-land-is-tapped-for-mana trigger adding mana to its controller".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_rings_parts_validate_only_exact_shapes() {
        let cube = crate::generated::cosmic_cube::definition().clone();
        let rings = crate::generated::rings_of_brighthearth::definition().clone();
        cube.validate().unwrap();
        rings.validate().unwrap();
        let rejects = |card: CardDefinition| assert!(card.validate().is_err(), "{card:?}");
        let mut creature = cube.clone();
        creature.card_types.push(CardType::Creature);
        rejects(creature);
        let mut no_ward = cube.clone();
        no_ward.abilities.remove(0);
        rejects(no_ward);
        let mut ward_zero = cube.clone();
        ward_zero.abilities[0].effects =
            vec![Effect::CounterTargetingObjectUnlessItsControllerPays {
                cost: Cost::Mana(vec![ManaSymbol::Generic(0)]),
            }];
        rejects(ward_zero);
        let mut look_five = cube.clone();
        look_five.abilities[1].effects =
            vec![Effect::LookAtTopMayCastFreeByGreatestAttackingPower { count: 5 }];
        rejects(look_five);
        let mut reordered = cube.clone();
        reordered.abilities.swap(0, 1);
        rejects(reordered);
        let mut legendary = rings.clone();
        legendary.supertypes.push(Supertype::Legendary);
        rejects(legendary);
        let mut free_copy = rings.clone();
        free_copy.abilities[0].effects = vec![Effect::CopyTriggeringAbility];
        rejects(free_copy);
        let mut life_copy = rings.clone();
        life_copy.abilities[0].effects = vec![Effect::DoIfCostPaid {
            cost: Cost::PayLife(2),
            effect: Box::new(Effect::CopyTriggeringAbility),
        }];
        rejects(life_copy);
        let mut conditional = rings.clone();
        conditional.abilities[0].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn);
        rejects(conditional);
        // The parts on other cards.
        let mut cube_with_rings = cube.clone();
        cube_with_rings.abilities.push(rings.abilities[0].clone());
        rejects(cube_with_rings);
        let mut rings_with_ward = rings;
        rings_with_ward.abilities.push(cube.abilities[0].clone());
        rejects(rings_with_ward);
        assert_eq!(ward_generic(&cube.abilities[0]), Some(2));
        assert_eq!(ward_generic(&cube.abilities[1]), None);
    }

    #[test]
    fn vehicle_historic_parts_validate_only_exact_shapes() {
        let mole = crate::generated::mole_module::definition().clone();
        let dinosaurs = crate::generated::displaced_dinosaurs::definition().clone();
        mole.validate().unwrap();
        dinosaurs.validate().unwrap();
        let rejects = |card: CardDefinition| assert!(card.validate().is_err(), "{card:?}");
        // Mole Module parts on other shapes.
        let mut creature = mole.clone();
        creature.card_types.push(CardType::Creature);
        rejects(creature);
        let mut no_vehicle = mole.clone();
        no_vehicle.subtypes.clear();
        rejects(no_vehicle);
        let mut no_menace = mole.clone();
        no_menace.abilities.remove(0);
        rejects(no_menace);
        let mut no_crew = mole.clone();
        no_crew.abilities.pop();
        rejects(no_crew);
        let mut crew_zero = mole.clone();
        crew_zero.abilities[2].cost = Cost::CrewPower(0);
        rejects(crew_zero);
        let mut crew_with_mana = mole.clone();
        crew_with_mana.abilities[2].cost = Cost::Composite(vec![
            Cost::CrewPower(2),
            Cost::Mana(vec![ManaSymbol::Generic(1)]),
        ]);
        rejects(crew_with_mana);
        let mut mill_three = mole.clone();
        mill_three.abilities[1].effects =
            vec![Effect::MillThenMayPutPermanentFromMilled { count: 3 }];
        rejects(mill_three);
        let mut conditional = mole.clone();
        conditional.abilities[1].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn);
        rejects(conditional);
        let mut reordered = mole.clone();
        reordered.abilities.swap(0, 2);
        rejects(reordered);
        // A combat-damage trigger, menace, or crew effect elsewhere.
        let mut damage_draw = dinosaurs.clone();
        damage_draw.abilities.push(Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::DealsCombatDamageToPlayer,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        });
        rejects(damage_draw);
        let mut menace = dinosaurs.clone();
        menace.abilities.push(is_menace_ability_fixture());
        rejects(menace);
        // Displaced Dinosaurs' animation on other shapes.
        let mut six = dinosaurs.clone();
        six.abilities[0].effects = vec![Effect::HistoricEntersAsCreature {
            power: 6,
            toughness: 6,
            subtype: dinosaur_subtype(),
        }];
        rejects(six);
        let mut legendary = dinosaurs.clone();
        legendary.supertypes.push(Supertype::Legendary);
        rejects(legendary);
        let mut artifact = dinosaurs.clone();
        artifact.card_types = vec![CardType::Artifact];
        rejects(artifact);
        let mut on_mole = mole;
        on_mole.abilities.push(dinosaurs.abilities[0].clone());
        rejects(on_mole);
        assert!(is_historic(&[CardType::Artifact], &[], &[]));
        assert!(is_historic(&[CardType::Land], &[Supertype::Legendary], &[]));
        assert!(is_historic(
            &[CardType::Enchantment],
            &[],
            &[saga_subtype()]
        ));
        assert!(!is_historic(
            &[CardType::Creature],
            &[],
            &[dinosaur_subtype()]
        ));
    }

    fn is_menace_ability_fixture() -> Ability {
        Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Menace,
            }],
        }
    }

    #[test]
    fn land_trigger_overload_parts_validate_only_exact_shapes() {
        let yavimaya = crate::generated::yavimaya_cradle_of_growth::definition().clone();
        let burgeoning = crate::generated::burgeoning::definition().clone();
        let vandalblast = crate::generated::vandalblast::definition().clone();
        for card in [&yavimaya, &burgeoning, &vandalblast] {
            card.validate().unwrap();
        }
        let rejects = |card: CardDefinition| assert!(card.validate().is_err(), "{card:?}");
        let mut island = yavimaya.clone();
        island.abilities[0].effects[0] = Effect::AllLandsHaveBasicLandType {
            subtype: Subtype::Named("Island".into()),
        };
        rejects(island);
        let mut on_artifact = yavimaya.clone();
        on_artifact.card_types = vec![CardType::Artifact];
        rejects(on_artifact);
        let mut with_mana = yavimaya.clone();
        with_mana.abilities.push(forest_mana_ability());
        rejects(with_mana);
        let mut triggered = yavimaya;
        triggered.abilities[0].kind = AbilityKind::Activated;
        triggered.abilities[0].cost = Cost::TapSource;
        rejects(triggered);
        let mut tapped = burgeoning.clone();
        if let Effect::PutFromHandOntoBattlefield { tapped, .. } =
            &mut tapped.abilities[0].effects[0]
        {
            *tapped = true;
        }
        rejects(tapped);
        let mut any_card = burgeoning.clone();
        if let Effect::PutFromHandOntoBattlefield { filter, .. } =
            &mut any_card.abilities[0].effects[0]
        {
            filter.card_types.clear();
        }
        rejects(any_card);
        let mut conditional = burgeoning.clone();
        conditional.abilities[0].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn);
        rejects(conditional);
        let mut creature = burgeoning;
        creature.card_types.push(CardType::Creature);
        rejects(creature);
        let mut instant = vandalblast.clone();
        instant.card_types = vec![CardType::Instant];
        rejects(instant);
        let mut no_overload = vandalblast.clone();
        no_overload.abilities.pop();
        rejects(no_overload);
        let mut overload_only = vandalblast.clone();
        overload_only.abilities.remove(0);
        rejects(overload_only);
        let mut x_overload = vandalblast.clone();
        x_overload.abilities[1].cost = Cost::Mana(vec![ManaSymbol::X, ManaSymbol::Red]);
        rejects(x_overload);
        let mut wide_each = vandalblast.clone();
        wide_each.abilities[1].effects[0] = Effect::DestroyEach {
            filter: artifact_permanent_target().filter,
        };
        rejects(wide_each);
        let mut wide_target = vandalblast.clone();
        wide_target.abilities[0].targets = vec![artifact_permanent_target()];
        rejects(wide_target);
        let mut costed_spell = vandalblast;
        costed_spell.abilities[0].cost = Cost::Mana(vec![ManaSymbol::Red]);
        rejects(costed_spell);
        // The parts are rejected on any other card.
        let mut stray = crate::generated::abrade::definition().clone();
        stray.abilities.push(Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::AllLandsHaveBasicLandType {
                subtype: Subtype::Forest,
            }],
        });
        rejects(stray);
    }

    #[test]
    fn phase_channel_aura_parts_validate_only_exact_shapes() {
        let assault = crate::generated::aggravated_assault::definition().clone();
        let boseiju = crate::generated::boseiju_who_endures::definition().clone();
        let growth = crate::generated::wild_growth::definition().clone();
        for card in [&assault, &boseiju, &growth] {
            card.validate().unwrap();
        }
        let rejects = |card: CardDefinition| assert!(card.validate().is_err(), "{card:?}");
        let mut swapped = assault.clone();
        swapped.abilities[0].effects.swap(0, 1);
        rejects(swapped);
        let mut targeted = assault.clone();
        targeted.abilities[0].targets.push(any_permanent_target());
        rejects(targeted);
        let mut x_cost = assault.clone();
        x_cost.abilities[0].cost = Cost::Mana(vec![ManaSymbol::X, ManaSymbol::Red]);
        rejects(x_cost);
        let mut sorcery_mana = assault.clone();
        sorcery_mana.abilities[0].effects = vec![Effect::AddMana {
            mana: ManaSymbol::Red,
            amount: 1,
        }];
        rejects(sorcery_mana);
        let mut untap_only = assault;
        untap_only.abilities[0].activation_condition = None;
        rejects(untap_only);
        let mut no_discard = boseiju.clone();
        no_discard.abilities[1].cost =
            Cost::ManaReducedPerLegendaryCreature(vec![ManaSymbol::Generic(1), ManaSymbol::Green]);
        rejects(no_discard);
        let mut basic_alternative_elsewhere = boseiju.clone();
        basic_alternative_elsewhere.abilities[1].effects.pop();
        rejects(basic_alternative_elsewhere);
        let mut wrong_target = boseiju;
        wrong_target.abilities[1].targets[0].filter.controller = None;
        rejects(wrong_target);
        let mut not_aura = growth.clone();
        not_aura.subtypes.clear();
        rejects(not_aura);
        let mut creature_target = growth.clone();
        creature_target.abilities[0].targets[0].filter.card_types = vec![CardType::Creature];
        rejects(creature_target);
        let mut generic_bonus = growth.clone();
        generic_bonus.abilities[2].effects = vec![Effect::AddManaToEnchantedPermanentController {
            mana: ManaSymbol::Generic(1),
            amount: 1,
        }];
        rejects(generic_bonus);
        let mut no_trigger = growth;
        no_trigger.abilities.pop();
        rejects(no_trigger);
    }

    #[test]
    fn sokenzan_utopia_sprawl_and_rex_validate_only_exact_shapes() {
        let sokenzan = crate::generated::sokenzan_crucible_of_defiance::definition().clone();
        let utopia = crate::generated::utopia_sprawl::definition().clone();
        let rex = crate::generated::tyrranax_rex::definition().clone();
        for card in [&sokenzan, &utopia, &rex] {
            card.validate().unwrap();
        }
        let rejects = |card: CardDefinition| assert!(card.validate().is_err(), "{card:?}");
        let mut plain_cost = sokenzan.clone();
        plain_cost.abilities[1].cost = Cost::Mana(vec![ManaSymbol::Generic(3), ManaSymbol::Red]);
        rejects(plain_cost);
        let mut no_haste = sokenzan.clone();
        no_haste.abilities[1].effects = vec![Effect::CreateToken {
            token: TokenDefinition::spirit(),
            amount: 2,
        }];
        rejects(no_haste);
        let mut three_spirits = sokenzan.clone();
        if let Effect::CreateTokensWithHasteUntilEndOfTurn { amount, .. } =
            &mut three_spirits.abilities[1].effects[0]
        {
            *amount = 3;
        }
        rejects(three_spirits);
        let mut targeted = sokenzan.clone();
        targeted.abilities[1].targets.push(any_permanent_target());
        rejects(targeted);
        let mut not_land = sokenzan;
        not_land.card_types = vec![CardType::Artifact];
        rejects(not_land);

        let mut any_permanent = utopia.clone();
        any_permanent.abilities[1].effects = vec![Effect::EnchantForest];
        any_permanent.abilities[0].targets = vec![any_permanent_target()];
        rejects(any_permanent);
        let mut no_choice = utopia.clone();
        no_choice.abilities.remove(2);
        rejects(no_choice);
        let mut fixed = utopia.clone();
        fixed.abilities[3].effects = vec![Effect::AddManaToEnchantedPermanentController {
            mana: ManaSymbol::Green,
            amount: 1,
        }];
        rejects(fixed);
        let mut two_mana = utopia;
        two_mana.abilities[3].effects =
            vec![Effect::AddManaOfChosenColorToEnchantedPermanentController { amount: 2 }];
        rejects(two_mana);

        let mut no_toxic = rex.clone();
        no_toxic.abilities.pop();
        rejects(no_toxic);
        let mut zero_toxic = rex.clone();
        zero_toxic.abilities[4].effects = vec![Effect::StaticSourceKeyword {
            keyword: Keyword::Toxic(0),
        }];
        rejects(zero_toxic);
        let mut no_uncounterable = rex.clone();
        no_uncounterable.abilities.remove(0);
        rejects(no_uncounterable);
        let mut not_dinosaur = rex;
        not_dinosaur.subtypes.clear();
        rejects(not_dinosaur);
    }

    const TARGETED: &str = "targeted activated effects";
    const TARGETLESS: &str = "targetless activated effects";
    const SELF_ENTRY: &str = "self-entry requires";
    const ACTIVATION_COST: &str = "non-activated abilities cannot have activation costs";

    fn permanent_filter() -> PermanentFilter {
        PermanentFilter {
            controller: ControllerPredicate::You,
            token: false,
            untapped: false,
            card_types: vec![CardType::Creature],
            excluded_subtypes: vec![],
            minimum_mana_value: None,
        }
    }

    fn search_filter() -> SearchLibraryFilter {
        SearchLibraryFilter {
            card_types: vec![CardType::Creature],
            subtypes_any: vec![],
            basic: None,
        }
    }

    fn target() -> TargetSpec {
        TargetSpec {
            zones: vec![Zone::Battlefield],
            filter: ObjectFilter {
                controller: None,
                owner: None,
                card_types: vec![CardType::Creature],
                subtypes: vec![],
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
        }
    }

    fn ability(kind: AbilityKind, cost: Cost, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability {
            kind,
            trigger: None,
            activation_condition: None,
            cost,
            targets,
            effects: vec![effect],
        }
    }

    fn card(ability: Ability) -> CardDefinition {
        CardDefinition {
            name: "Test Card".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![ability],
            other_face: None,
        }
    }

    fn rejected(definition: &CardDefinition, prefix: &str) -> bool {
        definition
            .validate()
            .is_err_and(|error| error.starts_with(prefix))
    }

    fn targeted_effects() -> Vec<Effect> {
        vec![
            Effect::UntapTarget,
            Effect::GainAbilityTarget {
                keyword: Keyword::Haste,
                duration: Duration::EndOfTurn,
            },
            Effect::ReturnFromGraveyardToHandTarget,
            Effect::DealDamageToTarget { amount: 2 },
        ]
    }

    fn targetless_effects() -> Vec<Effect> {
        vec![
            Effect::DestroyAll {
                filter: permanent_filter(),
                no_regen: true,
            },
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(),
                optional: true,
                tapped: false,
                maximum: Some(1),
            },
            Effect::SearchLibraryPutInHand {
                filter: search_filter(),
                reveal: true,
            },
        ]
    }

    #[test]
    fn accepts_well_formed_targeted_activated_effects() {
        for effect in targeted_effects() {
            let definition = card(ability(
                AbilityKind::Activated,
                Cost::TapSource,
                vec![target()],
                effect.clone(),
            ));
            assert_eq!(definition.validate(), Ok(()), "{effect:?}");
        }
    }

    #[test]
    fn accepts_well_formed_targetless_activated_effects() {
        for effect in targetless_effects() {
            let definition = card(ability(
                AbilityKind::Activated,
                Cost::Mana(vec![ManaSymbol::Generic(2)]),
                vec![],
                effect.clone(),
            ));
            assert_eq!(definition.validate(), Ok(()), "{effect:?}");
        }
    }

    #[test]
    fn accepts_sacrifice_target_cost_on_activated_and_mana_abilities() {
        let sacrifice = Cost::SacrificeTarget {
            filter: permanent_filter(),
        };
        let activated = card(ability(
            AbilityKind::Activated,
            Cost::Composite(vec![Cost::TapSource, sacrifice.clone()]),
            vec![],
            Effect::DestroyAll {
                filter: permanent_filter(),
                no_regen: false,
            },
        ));
        assert_eq!(activated.validate(), Ok(()));
        let mana = card(ability(
            AbilityKind::Mana,
            sacrifice,
            vec![],
            Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            },
        ));
        assert_eq!(mana.validate(), Ok(()));
    }

    #[test]
    fn accepts_always_tapped_self_entry_replacement() {
        let definition = card(ability(
            AbilityKind::Replacement,
            Cost::None,
            vec![],
            Effect::SelfEntry {
                replacement: EntryReplacement::AlwaysTapped,
            },
        ));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn validates_enters_with_counters_replacement() {
        let with = |kind, amount| {
            card(ability(
                kind,
                Cost::None,
                vec![],
                Effect::SelfEntry {
                    replacement: EntryReplacement::WithCounters {
                        counter: CounterType::Wish,
                        amount,
                    },
                },
            ))
        };
        assert_eq!(with(AbilityKind::Replacement, 3).validate(), Ok(()));
        assert!(rejected(
            &with(AbilityKind::Replacement, 0),
            "entering with counters requires"
        ));
        // Entering with counters is a replacement, never an ETB trigger or activated cost.
        assert!(rejected(&with(AbilityKind::Static, 3), SELF_ENTRY));
        assert!(rejected(&with(AbilityKind::Activated, 3), SELF_ENTRY));
        assert_eq!(CounterType::Wish.game_counter_name(), "wish");
        assert_eq!(CounterType::PlusOnePlusOne.game_counter_name(), "+1/+1");
    }

    #[test]
    fn accepts_wish_counter_cost() {
        let definition = card(ability(
            AbilityKind::Activated,
            Cost::RemoveCounters {
                counter: CounterType::Wish,
                amount: 1,
            },
            vec![],
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(),
                optional: false,
                tapped: false,
                maximum: Some(1),
            },
        ));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn rejects_targeted_effect_without_exactly_one_target() {
        for effect in targeted_effects() {
            for targets in [vec![], vec![target(), target()]] {
                let definition = card(ability(
                    AbilityKind::Activated,
                    Cost::TapSource,
                    targets,
                    effect.clone(),
                ));
                assert!(rejected(&definition, TARGETED), "{effect:?}");
            }
        }
    }

    #[test]
    fn rejects_targeted_effect_on_static_ability() {
        for effect in targeted_effects() {
            let definition = card(ability(
                AbilityKind::Static,
                Cost::None,
                vec![target()],
                effect.clone(),
            ));
            assert!(rejected(&definition, TARGETED), "{effect:?}");
        }
    }

    #[test]
    fn rejects_new_activated_effects_without_cost_or_with_extra_effects() {
        for effect in targeted_effects() {
            let free = card(ability(
                AbilityKind::Activated,
                Cost::None,
                vec![target()],
                effect.clone(),
            ));
            assert!(rejected(&free, TARGETED), "{effect:?}");
            let mut doubled = ability(
                AbilityKind::Activated,
                Cost::TapSource,
                vec![target()],
                effect.clone(),
            );
            doubled.effects.push(Effect::DrawCards { amount: 1 });
            assert!(rejected(&card(doubled), TARGETED), "{effect:?}");
        }
        for effect in targetless_effects() {
            let free = card(ability(
                AbilityKind::Activated,
                Cost::None,
                vec![],
                effect.clone(),
            ));
            assert!(rejected(&free, TARGETLESS), "{effect:?}");
        }
    }

    #[test]
    fn rejects_targetless_effect_with_target() {
        for effect in targetless_effects() {
            let definition = card(ability(
                AbilityKind::Activated,
                Cost::TapSource,
                vec![target()],
                effect.clone(),
            ));
            assert!(rejected(&definition, TARGETLESS), "{effect:?}");
        }
    }

    #[test]
    fn rejects_sacrifice_target_cost_on_static_ability() {
        let definition = card(ability(
            AbilityKind::Static,
            Cost::SacrificeTarget {
                filter: permanent_filter(),
            },
            vec![],
            Effect::DrawCards { amount: 1 },
        ));
        assert!(rejected(&definition, ACTIVATION_COST));
    }

    #[test]
    fn rejects_always_tapped_outside_replacement_ability() {
        for (kind, cost) in [
            (AbilityKind::Static, Cost::None),
            (AbilityKind::Activated, Cost::TapSource),
        ] {
            let definition = card(ability(
                kind,
                cost,
                vec![],
                Effect::SelfEntry {
                    replacement: EntryReplacement::AlwaysTapped,
                },
            ));
            assert!(rejected(&definition, SELF_ENTRY), "{kind:?}");
        }
    }

    fn triggered(trigger: Trigger, effect: Effect) -> Ability {
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(trigger),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![effect],
        }
    }

    fn upkeep_trigger() -> Trigger {
        Trigger {
            event: TriggerEvent::Upkeep,
            condition: None,
            scope: crate::ir::TriggerScope::Controller,
        }
    }

    #[test]
    fn accepts_put_from_hand_on_triggered_ability_with_any_number() {
        let definition = card(triggered(
            Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            },
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(),
                optional: true,
                tapped: false,
                maximum: None,
            },
        ));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn accepts_do_if_cost_paid_untap_on_upkeep_trigger() {
        let definition = card(triggered(
            upkeep_trigger(),
            Effect::DoIfCostPaid {
                cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                effect: Box::new(Effect::UntapSource),
            },
        ));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn accepts_untap_source_on_triggered_ability() {
        let definition = card(triggered(upkeep_trigger(), Effect::UntapSource));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn accepts_does_not_untap_on_static_ability() {
        let definition = card(ability(
            AbilityKind::Static,
            Cost::None,
            vec![],
            Effect::DoesNotUntapDuringControllersUntapStep,
        ));
        assert_eq!(definition.validate(), Ok(()));
    }

    #[test]
    fn rejects_triggered_ability_with_activation_cost() {
        let mut with_cost = triggered(upkeep_trigger(), Effect::DrawCards { amount: 1 });
        with_cost.cost = Cost::TapSource;
        let definition = card(with_cost);
        assert!(
            definition
                .validate()
                .is_err_and(|error| error.starts_with("triggered abilities cannot have"))
        );
    }

    #[test]
    fn rejects_do_if_cost_paid_with_non_untap_inner_effect() {
        let definition = card(triggered(
            upkeep_trigger(),
            Effect::DoIfCostPaid {
                cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                effect: Box::new(Effect::DrawCards { amount: 1 }),
            },
        ));
        assert!(
            definition
                .validate()
                .is_err_and(|error| error.starts_with("do-if-cost-paid inner effects"))
        );
    }

    #[test]
    fn rejects_do_if_cost_paid_on_activated_ability() {
        let definition = card(ability(
            AbilityKind::Activated,
            Cost::TapSource,
            vec![],
            Effect::DoIfCostPaid {
                cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                effect: Box::new(Effect::UntapSource),
            },
        ));
        assert!(
            definition
                .validate()
                .is_err_and(|error| error.starts_with("do-if-cost-paid effects require"))
        );
    }

    #[test]
    fn rejects_does_not_untap_on_triggered_ability() {
        let definition = card(triggered(
            upkeep_trigger(),
            Effect::DoesNotUntapDuringControllersUntapStep,
        ));
        assert!(
            definition
                .validate()
                .is_err_and(|error| error.starts_with("does-not-untap requires"))
        );
    }

    #[test]
    fn rejects_put_from_hand_triggered_ability_with_cost_or_target() {
        let mut with_cost = triggered(
            Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            },
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(),
                optional: true,
                tapped: false,
                maximum: None,
            },
        );
        with_cost.cost = Cost::Mana(vec![ManaSymbol::Generic(1)]);
        // The triggered-cost rule fires first and is the more specific error.
        assert!(
            card(with_cost)
                .validate()
                .is_err_and(|error| error.starts_with("triggered abilities cannot have"))
        );
        let mut with_target = triggered(
            Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            },
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(),
                optional: true,
                tapped: false,
                maximum: None,
            },
        );
        with_target.targets = vec![target()];
        assert!(rejected(&card(with_target), TARGETLESS));
    }

    #[test]
    fn validates_garruks_uprising_creature_enters_trigger_and_keyword_grant() {
        let garruk = crate::generated::garruks_uprising::definition();
        garruk.validate().unwrap();
        let enters = |change: &dyn Fn(&mut Ability)| {
            let mut card = garruk.clone();
            change(&mut card.abilities[2]);
            card
        };
        const ENTERS: &str = "controlled-creature-enters triggers";
        for card in [
            enters(&|ability| {
                ability.trigger.as_mut().unwrap().condition = Some(Condition::YourTurn)
            }),
            enters(&|ability| ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer),
            enters(&|ability| ability.targets = vec![target()]),
            enters(&|ability| ability.activation_condition = Some(Condition::YourTurn)),
            enters(&|ability| ability.effects = vec![Effect::DrawCards { amount: 0 }]),
            enters(&|ability| ability.effects.push(Effect::DrawCards { amount: 1 })),
            enters(&|ability| ability.effects = vec![Effect::UntapSource]),
            enters(&|ability| {
                ability.kind = AbilityKind::Activated;
                ability.cost = Cost::TapSource;
            }),
        ] {
            let error = card.validate().unwrap_err();
            assert!(
                error.contains(ENTERS) || error.contains("trigger"),
                "{error}"
            );
        }
        const GRANT: &str = "creature keyword grants";
        let grant = |change: &dyn Fn(&mut Ability)| {
            let mut card = garruk.clone();
            change(&mut card.abilities[1]);
            card
        };
        for card in [
            grant(&|ability| ability.kind = AbilityKind::Triggered),
            grant(&|ability| ability.cost = Cost::TapSource),
            grant(&|ability| ability.activation_condition = Some(Condition::YourTurn)),
            grant(&|ability| ability.targets = vec![target()]),
            grant(&|ability| ability.effects.push(Effect::DrawCards { amount: 1 })),
        ] {
            assert!(rejected(&card, GRANT), "{:?}", card.abilities[1]);
        }
    }

    #[test]
    fn validates_inventors_fair_metalcraft_shapes_only() {
        let fair = crate::generated::inventors_fair::definition();
        fair.validate().unwrap();
        let change = |index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = fair.clone();
            change(&mut card.abilities[index]);
            card
        };
        for card in [
            // Upkeep trigger: other event, scope, effect, amount, threshold, nesting, extras.
            change(0, &|ability| {
                ability.trigger.as_mut().unwrap().event = TriggerEvent::Draw
            }),
            change(0, &|ability| {
                ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer
            }),
            change(0, &|ability| {
                ability.effects = vec![Effect::DrawCards { amount: 1 }]
            }),
            change(0, &|ability| {
                ability.effects = vec![Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 0,
                }]
            }),
            change(0, &|ability| {
                ability.trigger.as_mut().unwrap().condition =
                    Some(Condition::ControlsArtifactsAtLeast(0))
            }),
            change(0, &|ability| {
                ability.trigger.as_mut().unwrap().condition = Some(Condition::Not(Box::new(
                    Condition::ControlsArtifactsAtLeast(3),
                )))
            }),
            change(0, &|ability| ability.targets = vec![target()]),
            // Tutor: cost order and components, non-generic mana, filter, reveal, threshold.
            change(2, &|ability| {
                ability.cost = Cost::Composite(vec![
                    Cost::TapSource,
                    Cost::Mana(vec![ManaSymbol::Generic(4)]),
                    Cost::SacrificeSource,
                ])
            }),
            change(2, &|ability| {
                ability.cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(4)]),
                    Cost::TapSource,
                ])
            }),
            change(2, &|ability| {
                ability.cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Green]),
                    Cost::TapSource,
                    Cost::SacrificeSource,
                ])
            }),
            change(2, &|ability| {
                ability.effects = vec![Effect::SearchLibraryPutInHand {
                    filter: SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                }]
            }),
            change(2, &|ability| {
                ability.effects = vec![Effect::SearchLibraryPutInHand {
                    filter: SearchLibraryFilter {
                        card_types: vec![CardType::Artifact],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: false,
                }]
            }),
            change(2, &|ability| {
                ability.activation_condition = Some(Condition::ControlsArtifactsAtLeast(0))
            }),
            change(2, &|ability| ability.targets = vec![target()]),
        ] {
            assert!(card.validate().is_err(), "{:?}", card.abilities);
        }
    }

    #[test]
    fn removal_spell_shapes_are_exact() {
        let beast = crate::generated::beast_within::definition().clone();
        let abrade = crate::generated::abrade::definition().clone();
        let warp = crate::generated::chaos_warp::definition().clone();
        for card in [&beast, &abrade, &warp] {
            card.validate().unwrap();
            assert!(is_removal_spell(&card.abilities[0]), "{}", card.name);
        }
        let edit = |base: &CardDefinition, change: &dyn Fn(&mut CardDefinition)| {
            let mut card = base.clone();
            change(&mut card);
            card
        };
        let invalid = [
            edit(&beast, &|card| card.card_types = vec![CardType::Sorcery]),
            edit(&beast, &|card| {
                let ability = card.abilities[0].clone();
                card.abilities.push(ability);
            }),
            edit(&beast, &|card| card.abilities[0].effects.swap(0, 1)),
            edit(&beast, &|card| {
                card.abilities[0].targets = vec![creature_permanent_target()]
            }),
            edit(&beast, &|card| {
                if let Effect::CreateTokenForTargetController { amount, .. } =
                    &mut card.abilities[0].effects[1]
                {
                    *amount = 2;
                }
            }),
            edit(&beast, &|card| card.abilities[0].cost = Cost::TapSource),
            edit(&beast, &|card| {
                card.abilities[0].kind = AbilityKind::Activated
            }),
            edit(&abrade, &|card| {
                let Effect::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    unreachable!()
                };
                modes.swap(0, 1);
            }),
            edit(&abrade, &|card| {
                let Effect::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    unreachable!()
                };
                modes[1].targets = vec![any_permanent_target()];
            }),
            edit(&abrade, &|card| {
                card.abilities[0].targets = vec![any_permanent_target()];
            }),
            edit(&warp, &|card| card.abilities[0].effects.swap(0, 1)),
            edit(&warp, &|card| {
                card.abilities[0].effects.pop();
            }),
            edit(&warp, &|card| card.abilities[0].targets.clear()),
            edit(&warp, &|card| {
                card.abilities[0].effects = vec![Effect::DestroyTarget];
            }),
        ];
        for card in invalid {
            assert!(card.validate().is_err(), "{:?}", card.abilities);
        }
    }

    #[test]
    fn x_spell_shapes_are_exact() {
        let finale = crate::generated::finale_of_devastation::definition().clone();
        let tremors = crate::generated::subterranean_tremors::definition().clone();
        for card in [&finale, &tremors] {
            card.validate().unwrap();
            assert!(is_x_spell(&card.abilities[0]), "{}", card.name);
            assert!(!is_removal_spell(&card.abilities[0]), "{}", card.name);
        }
        let edit = |base: &CardDefinition, change: &dyn Fn(&mut CardDefinition)| {
            let mut card = base.clone();
            change(&mut card);
            card
        };
        let invalid = [
            edit(&finale, &|card| card.card_types = vec![CardType::Instant]),
            edit(&finale, &|card| {
                card.mana_cost.retain(|symbol| *symbol != ManaSymbol::X)
            }),
            edit(&finale, &|card| card.mana_cost.push(ManaSymbol::X)),
            edit(&finale, &|card| {
                let ability = card.abilities[0].clone();
                card.abilities.push(ability);
            }),
            edit(&finale, &|card| card.abilities[0].effects.swap(0, 1)),
            edit(&finale, &|card| {
                card.abilities[0].effects[0] =
                    Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                        card_types: vec![CardType::Artifact],
                    };
            }),
            edit(&finale, &|card| {
                if let Effect::IfXAtLeast { effects, .. } = &mut card.abilities[0].effects[1] {
                    effects.pop();
                }
            }),
            edit(&finale, &|card| {
                if let Effect::IfXAtLeast { threshold, .. } = &mut card.abilities[0].effects[1] {
                    *threshold = 0;
                }
            }),
            edit(&finale, &|card| {
                card.abilities[0].targets = vec![any_permanent_target()]
            }),
            edit(&finale, &|card| {
                card.abilities[0].kind = AbilityKind::Activated
            }),
            edit(&tremors, &|card| {
                card.abilities[0].effects[0] = Effect::DamageEachCreatureX {
                    except_keyword: None,
                };
            }),
            edit(&tremors, &|card| {
                card.abilities[0].effects.remove(2);
            }),
            edit(&tremors, &|card| {
                if let Effect::IfXAtLeast { effects, .. } = &mut card.abilities[0].effects[1] {
                    effects[0] = Effect::DestroyAll {
                        filter: all_artifacts_filter(),
                        no_regen: true,
                    };
                }
            }),
            edit(&tremors, &|card| {
                if let Effect::IfXAtLeast { effects, .. } = &mut card.abilities[0].effects[2] {
                    effects[0] = Effect::CreateToken {
                        token: TokenDefinition::treasure(),
                        amount: 1,
                    };
                }
            }),
            // {X} or X effects outside the X-spell shapes.
            edit(&crate::generated::abrade::definition().clone(), &|card| {
                card.mana_cost.insert(0, ManaSymbol::X);
            }),
            edit(
                &crate::generated::beast_within::definition().clone(),
                &|card| {
                    card.abilities[0].effects.push(Effect::DamageEachCreatureX {
                        except_keyword: Some(Keyword::Flying),
                    });
                },
            ),
            edit(
                &crate::generated::nevinyrrals_disk::definition().clone(),
                &|card| {
                    card.abilities
                        .iter_mut()
                        .find(|ability| ability.kind == AbilityKind::Activated)
                        .unwrap()
                        .cost = Cost::Mana(vec![ManaSymbol::X]);
                },
            ),
        ];
        for card in invalid {
            assert!(card.validate().is_err(), "{:?}", card.abilities);
        }
    }
    #[test]
    fn utility_spell_shapes_are_exact() {
        let heroic = crate::generated::heroic_intervention::definition().clone();
        let grip = crate::generated::krosan_grip::definition().clone();
        let commune = crate::generated::commune_with_dinosaurs::definition().clone();
        for card in [&heroic, &grip, &commune] {
            card.validate().unwrap();
        }
        assert!(is_heroic_intervention_spell(&heroic.abilities[0]));
        assert!(is_utility_spell(&commune.abilities[0]));
        assert!(is_krosan_grip_card(&grip));
        assert!(is_removal_spell(&grip.abilities[1]));
        assert!(!is_removal_spell(&grip.abilities[0]));
        assert!(is_split_second_ability(&grip.abilities[0]));
        // Without split second the same destroy spell is a different, valid single-ability
        // instant (Naturalize's shape); its absence is caught by the scenarios and mutations.
        let mut naturalize = grip.clone();
        naturalize.abilities.remove(0);
        naturalize.validate().unwrap();
        assert!(!is_krosan_grip_card(&naturalize));
        let edit = |base: &CardDefinition, change: &dyn Fn(&mut CardDefinition)| {
            let mut card = base.clone();
            change(&mut card);
            card
        };
        let invalid = [
            edit(&heroic, &|card| card.card_types = vec![CardType::Sorcery]),
            edit(&heroic, &|card| {
                card.abilities[0].effects.pop();
            }),
            edit(&heroic, &|card| card.abilities[0].effects.swap(0, 1)),
            edit(&heroic, &|card| {
                card.abilities[0].effects[1] =
                    Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                        keyword: Keyword::Hexproof,
                    };
            }),
            edit(&heroic, &|card| {
                card.abilities[0].targets = vec![any_permanent_target()]
            }),
            edit(&heroic, &|card| {
                let ability = card.abilities[0].clone();
                card.abilities.push(ability);
            }),
            edit(&grip, &|card| {
                card.abilities.remove(1);
            }),
            edit(&grip, &|card| card.abilities.swap(0, 1)),
            edit(&grip, &|card| card.card_types = vec![CardType::Sorcery]),
            edit(&grip, &|card| {
                card.abilities[0].kind = AbilityKind::Activated
            }),
            edit(&grip, &|card| card.abilities[0].cost = Cost::TapSource),
            edit(&grip, &|card| {
                card.abilities[1].targets[0].filter.card_types = vec![CardType::Artifact]
            }),
            edit(&grip, &|card| {
                let split = card.abilities[0].clone();
                card.abilities.insert(0, split);
            }),
            // Split second on another instant.
            edit(&crate::generated::abrade::definition().clone(), &|card| {
                card.abilities.insert(
                    0,
                    Ability {
                        kind: AbilityKind::Static,
                        trigger: None,
                        activation_condition: None,
                        cost: Cost::None,
                        targets: vec![],
                        effects: vec![Effect::SplitSecond],
                    },
                );
            }),
            edit(&commune, &|card| card.card_types = vec![CardType::Instant]),
            edit(&commune, &|card| {
                card.abilities[0].effects = vec![Effect::LookAtTopCardsPickToHandRestToBottom {
                    count: 6,
                    filter: dinosaur_or_land_filter(),
                }];
            }),
            edit(&commune, &|card| {
                card.abilities[0].effects = vec![Effect::LookAtTopCardsPickToHandRestToBottom {
                    count: 5,
                    filter: CardTypeOrSubtypeFilter {
                        card_types: vec![CardType::Land],
                        subtypes: vec![],
                    },
                }];
            }),
            edit(&commune, &|card| {
                card.abilities[0].targets = vec![any_permanent_target()]
            }),
            // Utility effects nested elsewhere.
            edit(&commune, &|card| {
                let effect = card.abilities[0].effects[0].clone();
                card.abilities[0].effects = vec![Effect::Modal {
                    modes: vec![AbilityMode {
                        targets: vec![],
                        effects: vec![effect],
                    }],
                }];
            }),
            edit(
                &crate::generated::beast_within::definition().clone(),
                &|card| {
                    card.abilities[0].effects.push(
                        Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                            keyword: Keyword::Hexproof,
                        },
                    );
                },
            ),
        ];
        for card in invalid {
            assert!(card.validate().is_err(), "{:?}", card.abilities);
        }
    }

    #[test]
    fn creature_type_keys_follow_xmage_constants_and_descriptions() {
        assert_eq!(
            creature_type_key(&Subtype::Named("GOBLIN".into())),
            Some("GOBLIN")
        );
        assert_eq!(
            creature_type_key(&Subtype::Named("Goblin".into())),
            Some("GOBLIN")
        );
        assert_eq!(creature_type_key(&Subtype::Rabbit), Some("RABBIT"));
        assert_eq!(creature_type_key(&Subtype::Warrior), Some("WARRIOR"));
        assert_eq!(
            creature_type_key(&Subtype::Named("ELDRAZI".into())),
            Some("ELDRAZI")
        );
        for subtype in [
            Subtype::Forest,
            Subtype::Mountain,
            Subtype::Equipment,
            Subtype::Aura,
            Subtype::Named("ISLAND".into()),
            Subtype::Named("VEHICLE".into()),
            Subtype::Named("goblin".into()),
            Subtype::Named("".into()),
        ] {
            assert_eq!(creature_type_key(&subtype), None, "{subtype:?}");
        }
        let types = CREATURE_TYPES
            .lines()
            .filter(|line| !line.starts_with('#'))
            .count();
        assert_eq!(types, 396);
    }

    fn named_card(card_types: Vec<CardType>, cost: Vec<ManaSymbol>) -> CardDefinition {
        CardDefinition {
            name: "Test".into(),
            mana_cost: cost,
            supertypes: vec![],
            card_types,
            subtypes: vec![Subtype::Named("GOBLIN".into()), Subtype::Warrior],
            power: 1,
            toughness: 1,
            abilities: vec![],
            other_face: None,
        }
    }

    #[test]
    fn chosen_type_filter_needs_a_creature_with_the_printed_type() {
        let creature = named_card(vec![CardType::Creature], vec![]);
        assert!(is_creature_card_of_type(&creature, "GOBLIN"));
        assert!(is_creature_card_of_type(&creature, "WARRIOR"));
        assert!(!is_creature_card_of_type(&creature, "ELF"));
        let artifact = named_card(vec![CardType::Artifact], vec![]);
        assert!(!is_creature_card_of_type(&artifact, "GOBLIN"));
        let artifact_creature = named_card(vec![CardType::Artifact, CardType::Creature], vec![]);
        assert!(is_creature_card_of_type(&artifact_creature, "GOBLIN"));
    }

    fn mana_ability(kind: AbilityKind, trigger: Option<TriggerEvent>) -> Ability {
        let mut ability = Ability {
            kind,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 1,
            }],
        };
        if let Some(event) = trigger {
            let mut base = crate::generated::forsaken_monument::definition()
                .abilities
                .iter()
                .find_map(|ability| ability.trigger.clone())
                .unwrap();
            base.event = event;
            ability.trigger = Some(base);
            ability.cost = Cost::None;
        }
        ability
    }

    #[test]
    fn mana_ability_classification_is_exact_or_undetermined() {
        let mut card = named_card(vec![CardType::Artifact], vec![ManaSymbol::Generic(2)]);
        card.subtypes.clear();
        assert_eq!(card_has_mana_ability(&card), Some(false));
        card.abilities = vec![mana_ability(AbilityKind::Mana, None)];
        assert_eq!(card_has_mana_ability(&card), Some(true));
        card.abilities = vec![mana_ability(
            AbilityKind::Triggered,
            Some(TriggerEvent::PermanentTappedForMana),
        )];
        assert_eq!(card_has_mana_ability(&card), Some(true));
        card.abilities = vec![mana_ability(
            AbilityKind::Triggered,
            Some(TriggerEvent::BeginningOfFirstMain),
        )];
        assert_eq!(card_has_mana_ability(&card), Some(false));
        card.abilities = vec![mana_ability(AbilityKind::Activated, None)];
        assert_eq!(card_has_mana_ability(&card), None);
        // A determined mana ability wins over an undetermined one.
        card.abilities = vec![
            mana_ability(AbilityKind::Activated, None),
            mana_ability(AbilityKind::Mana, None),
        ];
        assert_eq!(card_has_mana_ability(&card), Some(true));
        // Pinned generated cards.
        assert_eq!(
            card_has_mana_ability(crate::generated::mana_vault::definition()),
            Some(true)
        );
        assert_eq!(
            card_has_mana_ability(crate::generated::blinkmoth_urn::definition()),
            Some(false)
        );
        assert_eq!(
            card_has_mana_ability(crate::generated::moonsilver_key::definition()),
            Some(false)
        );
    }

    #[test]
    fn moonsilver_filter_takes_basic_lands_and_mana_artifacts_only() {
        let forest = crate::generated::forest::definition();
        assert_eq!(is_mana_artifact_or_basic_land(forest), Some(true));
        let bayou = crate::generated::bayou::definition();
        assert_eq!(is_mana_artifact_or_basic_land(bayou), Some(false));
        assert_eq!(
            is_mana_artifact_or_basic_land(crate::generated::mana_vault::definition()),
            Some(true)
        );
        assert_eq!(
            is_mana_artifact_or_basic_land(crate::generated::mystic_forge::definition()),
            Some(false)
        );
        let mut creature = named_card(vec![CardType::Creature], vec![]);
        creature.abilities = vec![mana_ability(AbilityKind::Activated, None)];
        assert_eq!(is_mana_artifact_or_basic_land(&creature), Some(false));
        let mut odd = named_card(vec![CardType::Artifact], vec![]);
        odd.abilities = vec![mana_ability(AbilityKind::Activated, None)];
        assert_eq!(is_mana_artifact_or_basic_land(&odd), None);
    }

    #[test]
    fn mystic_forge_filter_is_nonland_artifact_or_colorless() {
        use ManaSymbol::*;
        for (types, cost, castable) in [
            (vec![CardType::Artifact], vec![Generic(1), Red], true),
            (vec![CardType::Creature], vec![Generic(3)], true),
            (vec![CardType::Creature], vec![Generic(1), Green], false),
            (vec![CardType::Instant], vec![Generic(1)], true),
            (vec![CardType::Creature], vec![], false),
            (vec![CardType::Artifact], vec![], false),
            (vec![CardType::Artifact], vec![Generic(0)], true),
            (vec![CardType::Artifact], vec![X], true),
            (vec![CardType::Land], vec![], false),
            (vec![CardType::Artifact, CardType::Land], vec![], false),
            (vec![CardType::Enchantment], vec![Colorless], true),
        ] {
            let card = named_card(types.clone(), cost.clone());
            assert_eq!(
                is_mystic_forge_castable(&card),
                castable,
                "{types:?} {cost:?}"
            );
        }
    }

    #[test]
    fn portal_key_forge_parts_require_their_exact_cards() {
        for card in [
            crate::generated::belbes_portal::definition(),
            crate::generated::moonsilver_key::definition(),
            crate::generated::mystic_forge::definition(),
        ] {
            assert!(card.validate().is_ok(), "{}", card.name);
            assert!(is_portal_key_forge_card(card));
            let mut changed = card.clone();
            changed.mana_cost = vec![ManaSymbol::Generic(1)];
            assert!(changed.validate().is_err(), "{}", card.name);
            let mut legendary = card.clone();
            legendary.supertypes = vec![Supertype::Legendary];
            assert!(legendary.validate().is_err(), "{}", card.name);
        }
        let mut grafted = crate::generated::mana_vault::definition().clone();
        grafted
            .abilities
            .push(crate::generated::mystic_forge::definition().abilities[2].clone());
        assert!(grafted.validate().is_err());
    }
}
