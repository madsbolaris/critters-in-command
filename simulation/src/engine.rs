use std::collections::{BTreeMap, BTreeSet};

use crate::game::{self, CardInstanceId, LibrarySearchChoice};
use serde::{Deserialize, Serialize};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, CardFace, CardType, Color, Condition,
    ControllerPredicate, Cost, CounterType, Duration, Effect, Keyword, ManaSymbol, ObjectFilter,
    PermanentFilter, Subtype, TargetSpec, TriggerEvent, TurnCondition, Zone,
};

pub type PlayerId = usize;
pub type ObjectId = u32;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerState {
    pub library_cards: usize,
    pub hand_cards: usize,
    pub mana: BTreeMap<ColoredMana, u8>,
    /// Colorless mana that can't be spent to cast nonartifact spells (Powerstone mana,
    /// `Effect::AddRestrictedMana`). Activated abilities may spend it.
    #[serde(default)]
    pub restricted_mana: u8,
    /// Conditional mana (`Effect::AddConditionalManaAnyColor`), one unit per mana in the order
    /// it was produced: spent only on spells its condition allows (`plan_spell_payment`),
    /// never on activation costs; it empties at the end of the turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditional_mana: Vec<ConditionalMana>,
    pub commander_colors: Vec<ColoredMana>,
    pub attempted_empty_draw: bool,
    pub life: i32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            library_cards: 10,
            hand_cards: 0,
            mana: BTreeMap::new(),
            restricted_mana: 0,
            conditional_mana: Vec::new(),
            commander_colors: Vec::new(),
            attempted_empty_draw: false,
            life: 40,
        }
    }
}

/// One conditional mana in a player's pool (XMage `ConditionalMana`): its color, what it may
/// be spent on, and whether a spell it helped cast can't be countered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionalMana {
    pub color: ColoredMana,
    pub spend: ConditionalSpend,
    pub spell_cant_be_countered: bool,
}

/// What a `ConditionalMana` may be spent on, fixed when it is produced.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionalSpend {
    /// Only to cast a legendary spell (Delighted Halfling).
    LegendarySpell,
    /// Only to cast a creature spell of this creature type (an `ir::creature_type_key`), the
    /// type the source had chosen when the mana was produced (Cavern of Souls' builder reads it
    /// in `setMana`); `None` if it had none, which no spell satisfies.
    CreatureSpellOfType(Option<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ColoredMana {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}

impl TryFrom<ManaSymbol> for ColoredMana {
    type Error = EngineError;

    fn try_from(value: ManaSymbol) -> Result<Self, Self::Error> {
        match value {
            ManaSymbol::White => Ok(Self::White),
            ManaSymbol::Blue => Ok(Self::Blue),
            ManaSymbol::Black => Ok(Self::Black),
            ManaSymbol::Red => Ok(Self::Red),
            ManaSymbol::Green => Ok(Self::Green),
            ManaSymbol::Colorless => Ok(Self::Colorless),
            ManaSymbol::Generic(_)
            | ManaSymbol::X
            | ManaSymbol::PhyrexianGreen
            | ManaSymbol::HybridGreenWhite => Err(EngineError::InvalidManaChoice),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permanent {
    pub id: ObjectId,
    pub owner: PlayerId,
    pub controller: PlayerId,
    pub token: bool,
    pub tapped: bool,
    pub summoning_sick: bool,
    pub shroud: bool,
    pub hexproof: bool,
    pub plus_one_counters: u8,
    pub trample_until_turn: Option<u32>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub mana_value: u8,
    pub power: i32,
    pub toughness: i32,
}

impl Permanent {
    pub fn token(id: ObjectId, owner: PlayerId, controller: PlayerId) -> Self {
        Self {
            id,
            owner,
            controller,
            token: true,
            tapped: false,
            summoning_sick: false,
            shroud: false,
            hexproof: false,
            plus_one_counters: 0,
            trample_until_turn: None,
            card_types: vec![CardType::Creature],
            subtypes: Vec::new(),
            mana_value: 0,
            power: 1,
            toughness: 1,
        }
    }

    pub fn noncreature(
        id: ObjectId,
        owner: PlayerId,
        controller: PlayerId,
        card_type: CardType,
        mana_value: u8,
    ) -> Self {
        let mut permanent = Self::token(id, owner, controller);
        permanent.token = false;
        permanent.card_types = vec![card_type];
        permanent.mana_value = mana_value;
        permanent.power = 0;
        permanent.toughness = 0;
        permanent
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermanentCharacteristics {
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub power: i32,
    pub toughness: i32,
    pub indestructible: bool,
    pub haste: bool,
    pub first_strike: bool,
    /// Double strike (CR 702.4b): deals both first-strike and regular combat damage.
    #[serde(default, skip_serializing_if = "is_false")]
    pub double_strike: bool,
    pub flying: bool,
    pub reach: bool,
    pub trample: bool,
    pub combat_damage_draw: u8,
    #[serde(default)]
    pub vigilance: bool,
    /// Colors this permanent has protection from (sorted, unique).
    #[serde(default)]
    pub protection_from: Vec<Color>,
    /// Hexproof granted until end of turn (CR 702.11b): opponents can't target it.
    #[serde(default)]
    pub hexproof: bool,
    /// Menace (CR 702.111b): it can't be blocked except by two or more creatures.
    #[serde(default, skip_serializing_if = "is_false")]
    pub menace: bool,
    /// "Can't be blocked" (XMage `CantBeBlockedSourceAbility`): no creature can block it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cant_be_blocked: bool,
    /// Total toxic N (CR 702.164c: multiple instances are cumulative, XMage sums every
    /// `ToxicAbility`): poison counters a player gets when dealt combat damage by it.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub toxic: u8,
    /// Lifelink (CR 702.15b): damage it deals also makes its controller gain that much life.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lifelink: bool,
}

fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl PermanentCharacteristics {
    fn add_keyword(&mut self, keyword: Keyword) {
        match keyword {
            Keyword::Vigilance => self.vigilance = true,
            Keyword::ProtectionFrom(color) => {
                if let Err(position) = self.protection_from.binary_search(&color) {
                    self.protection_from.insert(position, color);
                }
            }
            Keyword::Flying => self.flying = true,
            Keyword::Reach => self.reach = true,
            Keyword::Haste => self.haste = true,
            Keyword::FirstStrike => self.first_strike = true,
            Keyword::DoubleStrike => self.double_strike = true,
            Keyword::Indestructible => self.indestructible = true,
            Keyword::Trample => self.trample = true,
            Keyword::Hexproof => self.hexproof = true,
            Keyword::Menace => self.menace = true,
            Keyword::CantBeBlocked => self.cant_be_blocked = true,
            Keyword::Toxic(amount) => self.toxic = self.toxic.saturating_add(amount),
            Keyword::Lifelink => self.lifelink = true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleModifiers {
    pub named_activated_abilities_prohibited: bool,
    pub source_abilities_removed: bool,
    #[serde(default)]
    pub abilities_removed_from: BTreeSet<ObjectId>,
    pub prevent_counters: bool,
    pub replace_draw: bool,
}

/// One creature tapped for convoke as a spell is cast (CR 702.51a, XMage `ConvokeAbility`):
/// it pays for one generic mana (`color: None`) or one mana of `color`, which must be one of
/// its colors (`GameState::pay_spell_cost`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConvokeTap {
    pub creature: ObjectId,
    pub color: Option<Color>,
}

/// The controller's order (CR 603.3b) for an attacker's simultaneous combat-damage triggers:
/// a granted draw (Bello) and the attacker's own (Mole Module).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatTriggerOrder {
    /// The granted draw resolves first (it is put on the stack last).
    GrantedDrawFirst,
    /// The attacker's own triggers resolve first.
    OwnTriggersFirst,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackObject {
    pub controller: PlayerId,
    pub source_id: ObjectId,
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub spell_card: Option<CardInstanceId>,
    /// Targets chosen and validated when the object was put on the stack, flattened in
    /// `TargetSpec` order. Empty for untargeted objects.
    #[serde(default)]
    pub targets: Vec<ObjectId>,
    /// The ability's `TargetSpec`s, captured with the targets so resolution can recheck
    /// target legality (CR 608.2b). Empty for untargeted objects.
    #[serde(default)]
    pub target_specs: Vec<TargetSpec>,
    /// A triggered ability's intervening-if clause (`Trigger::condition`), checked when the
    /// trigger event occurs and again on resolution (CR 603.4). `None` for everything else.
    #[serde(default)]
    pub intervening_if: Option<Condition>,
    /// The source's colors when the object was put on the stack (last known information),
    /// so a target that gained protection from one of them is illegal on resolution
    /// (CR 702.16b, 608.2b). Empty for colorless and unregistered sources.
    #[serde(default)]
    pub source_colors: Vec<Color>,
    /// The X announced when this spell was cast (CR 601.2b, 107.3a), read by X-dependent
    /// effects on resolution. `None` for every object without `{X}` in its cost.
    #[serde(default)]
    pub x_value: Option<u16>,
    /// The stack object a triggered ability refers to, captured when it triggered (Ward's
    /// targeting spell or ability, Rings of Brighthearth's activated ability). `None` for
    /// everything else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<Box<StackReference>>,
    /// The opponent player a player-targeting spell (Jeska's Will's first mode) targets, chosen
    /// and validated as it was cast and rechecked on resolution. `None` for every other object.
    #[serde(default)]
    pub target_player: Option<PlayerId>,
    /// This spell can't be countered because mana from a source saying so was spent to cast
    /// it (Delighted Halfling, Cavern of Souls; `cant_be_countered`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub cant_be_countered: bool,
}

/// What a triggered ability on the stack refers to (see `StackObject::reference`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StackReference {
    /// Ward's trigger: the spell or ability that targeted the ward permanent, at this stack
    /// index, as it was put on the stack. Stack objects never change while on the stack and
    /// are only removed from the top, so the object is still there exactly when this index
    /// holds an equal object.
    Targeting { index: usize, object: StackObject },
    /// Rings of Brighthearth's trigger: the activated ability as it was put on the stack
    /// (also its last known information once it left the stack, as XMage's
    /// `CopyStackObjectEffect` falls back to).
    Activated(StackObject),
    /// An eternalize ability (Fanatic of Rhonas): the card it was activated from, read on
    /// resolution wherever it is (XMage `game.getCard(source.getSourceId())`). A copy of the
    /// ability loses this reference and fails closed.
    SourceCard(CardInstanceId),
    /// A dies trigger (Vaultborn Tyrant): the died permanent's last known information.
    Died(DiedPermanent),
    /// The Great Henge's enters trigger: the permanent whose entering triggered it, as the
    /// object it was right after entering (CR 400.7: a later zone change makes it a different
    /// object).
    Entered {
        card: CardInstanceId,
        object: game::ObjectId,
    },
}

/// Last known information of a registered permanent with a dies trigger that left the
/// battlefield (`GameState::sync_zone_counts`), until its dies triggers are put on the stack
/// (`GameState::queue_dies_triggers`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiedPermanent {
    pub card: CardInstanceId,
    /// Its legacy object id on the battlefield.
    pub id: ObjectId,
    pub controller: PlayerId,
    /// It was a token (a token that left the battlefield ceased to exist, CR 111.7, so where
    /// it went is unknown; only `Condition::SourceIsNotToken` dies triggers are modeled for
    /// tokens, and they never trigger).
    pub token: bool,
    /// It went to a graveyard (it died, CR 700.4). `false` for any other destination and for
    /// tokens.
    pub died: bool,
    /// Its abilities had been removed (it has no dies trigger).
    pub abilities_removed: bool,
    /// Its definition (its copiable values: the printed card or token copy).
    pub definition: CardDefinition,
    /// Its last known card types included creature (`Condition::SourceWasCreature`). Only
    /// computed for a definition with that condition; `false` otherwise.
    #[serde(default)]
    pub was_creature: bool,
    /// The graveyard object it became (CR 400.7), if it went to a graveyard; a later zone
    /// change makes it a different object.
    #[serde(default)]
    pub graveyard_object: Option<game::ObjectId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// The controller declined an optional effect of this source's resolving ability (Aura
    /// Shards' "you may destroy").
    OptionalEffectDeclined(ObjectId),
    /// A targeted trigger of this source had no legal target and was removed (CR 603.3d).
    TriggerRemovedWithoutTargets(ObjectId),
    /// This permanent gained an ability for as long as it stays this object (Urza's Saga's
    /// chapter I and II).
    AbilityGained(ObjectId),
    /// This Saga was sacrificed by the Saga state-based action (CR 714.4).
    SagaSacrificed(ObjectId),
    /// A loyalty cost was paid for this planeswalker: loyalty counters put (+) or removed (-).
    LoyaltyPaid(ObjectId, i8),
    /// Damage was dealt to this planeswalker, removing that many loyalty counters (at most
    /// as many as it had, CR 120.3c).
    PlaneswalkerDamaged(ObjectId, u16),
    /// Etali's trigger: this player cast this exiled card without paying its mana cost.
    EtaliCastFree(PlayerId, CardInstanceId),
    /// This player gained protection from everything until their next turn (The One Ring).
    PlayerGainedProtectionFromEverything(PlayerId),
    /// This player's protection from everything ended as their turn began.
    PlayerProtectionEnded(PlayerId),
    /// This much damage that would have been dealt to this player was prevented by their
    /// protection from everything.
    DamageToPlayerPrevented(PlayerId, u16),
    /// This player lost this much life (not damage).
    LifeLost(PlayerId, u32),
    /// This player lost the game because another player won it (`Effect::WinGame`).
    PlayerLostGame(PlayerId),
    /// This player won the game (`Effect::WinGame`).
    PlayerWonGame(PlayerId),
    /// Discover: this player put the discovered card into their hand instead of casting it.
    DiscoveredCardPutIntoHand(PlayerId, CardInstanceId),
    PermanentTapped(ObjectId),
    ManaAdded(PlayerId, ColoredMana, u8),
    AbilityPutOnStack(usize),
    AbilityCountered,
    CardDrawn(PlayerId),
    DrawReplaced(PlayerId),
    EmptyLibraryDrawAttempted(PlayerId),
    CountersAdded(ObjectId, CounterType, u8),
    CountersPrevented(ObjectId, CounterType, u8),
    KeywordGranted(ObjectId, Keyword, Duration),
    KeywordExpired(ObjectId, Keyword),
    SpellPutOnStack(CardInstanceId, PlayerId),
    /// Command Beacon moved this commander from the command zone to its owner's hand.
    CommanderReturnedToHand(CardInstanceId, PlayerId),
    /// Bonehoard Dracosaur exiled these cards (top first); this player may play them this
    /// turn.
    ExiledWithPlayPermission(Vec<CardInstanceId>, PlayerId),
    /// A card was played (land) or cast (spell) from exile under a play permission.
    PlayedFromExile(CardInstanceId, PlayerId),
    /// A modal double-faced card was played as this face.
    FaceChosen(CardInstanceId, CardFace),
    /// This player cast this adventurer card as its adventure.
    AdventureCast(CardInstanceId, PlayerId),
    /// The resolved adventure was exiled; this player may cast the card from exile.
    ExiledOnAdventure(CardInstanceId, PlayerId),
    /// This player cast this adventurer card from exile after its adventure.
    CastFromAdventureExile(CardInstanceId, PlayerId),
    /// This player cast their commander from the command zone (CR 903.8).
    CastFromCommandZone(CardInstanceId, PlayerId),
    /// Zoological Study returned this milled creature card to its owner's hand.
    MilledCreatureReturned(CardInstanceId),
    /// Coercive Portal: this player voted (true: carnage, false: homage).
    Voted(PlayerId, bool),
    /// Coercive Portal's vote ended with these totals (carnage, homage).
    VoteResult {
        carnage: usize,
        homage: usize,
    },
    /// A source permanent was sacrificed by its own resolving ability (Coercive Portal).
    SourceSacrificed(ObjectId),
    LibrarySearchResolved {
        selected: Vec<CardInstanceId>,
        revealed: Vec<CardInstanceId>,
        shuffled: bool,
    },
    /// Every target was illegal on resolution, so the object did nothing (CR 608.2b).
    AbilityFizzled,
    /// The player scried 1 and put the card on the bottom (`true`) or left it on top.
    Scried(PlayerId, bool),
    /// Sylvan Library: the player paid 4 life to keep this card drawn this turn.
    LifePaidToKeepCard(PlayerId, CardInstanceId),
    /// Sylvan Library: the player put this card drawn this turn on top of their library.
    CardPutOnTopOfLibrary(PlayerId, CardInstanceId),
    PermanentUntapped(ObjectId),
    DamageDealt(ObjectId, u16),
    PermanentDestroyed(ObjectId),
    CardReturnedToHand(CardInstanceId),
    CardsPutOntoBattlefield(Vec<CardInstanceId>),
    /// A triggered ability's intervening-if condition was false on resolution.
    InterveningIfFailed(ObjectId),
    /// An optional cost was paid, declined, or could not be paid on resolution.
    OptionalCostPaid(ObjectId),
    OptionalCostDeclined(ObjectId),
    OptionalCostUnpayable(ObjectId),
    /// A token was created under this player's control (`Effect::CreateToken`).
    TokenCreated(CardInstanceId, PlayerId),
    /// Restricted colorless mana was added to this player's pool (`AddRestrictedMana`).
    RestrictedManaAdded(PlayerId, u8),
    /// Conditional mana of this color was added to this player's pool
    /// (`AddConditionalManaAnyColor`).
    ConditionalManaAdded(PlayerId, ColoredMana, u8),
    /// This spell was cast with mana whose source says it can't be countered
    /// (`AddConditionalManaAnyColor { spell_cant_be_countered: true }`).
    SpellMadeUncounterable(CardInstanceId),
    /// This player gained control of the permanent (`GainControlOfSource`).
    ControlChanged(ObjectId, PlayerId),
    /// The permanent got +power/+toughness until end of turn (`BoostTarget`).
    PermanentBoosted(ObjectId, i32, i32),
    /// The permanent was sacrificed to pay this spell's additional cost
    /// (`GameState::cast_spell_sacrificing`).
    SacrificedForSpell(CardInstanceId, ObjectId),
    /// The permanent was put into its owner's graveyard for having 0 or less toughness
    /// (CR 704.5f).
    PermanentPutIntoGraveyard(ObjectId),
    /// The modal triggered ability from this source was put on the stack with this mode
    /// (zero-based).
    ModeChosen(ObjectId, usize),
    /// A modal spell was cast with this mode (zero-based).
    SpellModeChosen(CardInstanceId, usize),
    /// The permanent was put into its owner's library, which was then shuffled
    /// (`ShuffleTargetIntoOwnersLibrary`).
    ShuffledIntoLibrary(ObjectId, PlayerId),
    /// A target permanent was exiled (Swords to Plowshares, Path to Exile).
    TargetExiled(ObjectId),
    /// This player revealed this card from the top of their library
    /// (`OwnerRevealsTopPermanentOntoBattlefield`).
    TopCardRevealed(PlayerId, CardInstanceId),
    /// A spell with `{X}` in its cost was cast with this X.
    XAnnounced(CardInstanceId, u16),
    /// This player searched their library for Finale of Devastation's search and shuffled it.
    LibrarySearchedAndShuffled(PlayerId),
    /// This player looked at these cards from the top of their library, top first
    /// (`LookAtTopCardsPickToHandRestToBottom`).
    TopCardsLookedAt(PlayerId, Vec<CardInstanceId>),
    /// This player revealed this looked-at card and put it into their hand.
    CardRevealedAndPutIntoHand(PlayerId, CardInstanceId),
    /// This player put these cards on the bottom of their library; the last is bottommost.
    CardsPutOnLibraryBottom(PlayerId, Vec<CardInstanceId>),
    /// An additional combat phase followed by an additional main phase was added to this turn
    /// (`AdditionalCombatAndMainPhase`).
    AdditionalCombatAndMainPhaseAdded,
    /// This player discarded this card to pay an activation cost (`Cost::DiscardSource`).
    CardDiscardedAsCost(PlayerId, CardInstanceId),
    /// This player declined the target controller's optional land search.
    TargetControllerSearchDeclined(PlayerId),
    /// The Aura entered the battlefield attached to this permanent (`AttachToTarget`).
    AuraAttached(CardInstanceId, ObjectId),
    /// This Vehicle became an artifact creature until end of turn (crew).
    BecameArtifactCreature(ObjectId),
    /// This player milled these cards, top first (`MillThenMayPutPermanentFromMilled`).
    CardsMilled(PlayerId, Vec<CardInstanceId>),
    /// This attacking permanent dealt this much combat damage to this player.
    CombatDamageDealtToPlayer(ObjectId, PlayerId, u16),
    /// Toxic: the player got this many poison counters from the creature's combat damage.
    PoisonCountersAdded(ObjectId, PlayerId, u8),
    /// A spell that can't be countered stayed on the stack when something tried to counter it.
    CounterPrevented(CardInstanceId),
    /// An Aura chose this color as it entered the battlefield.
    ColorChosen(CardInstanceId, Color),
    /// A creature dealt this much combat damage to a creature (attacker, blocker, amount).
    CombatDamageDealtToCreature(ObjectId, ObjectId, u16),
    /// The active player declared these attacking creatures (`attackers_declared`).
    AttackersDeclared(Vec<ObjectId>),
    /// The spell or ability at this stack index was countered by ward because its controller
    /// didn't pay (`CounterTargetingObjectUnlessItsControllerPays`).
    CounteredByWard(usize),
    /// This player paid the ward cost, so the targeting object was not countered.
    WardCostPaid(PlayerId),
    /// Ward's targeting object had already left the stack on resolution; nothing happened.
    WardTargetGone,
    /// This player copied the activated ability of this source (`CopyTriggeringAbility`),
    /// with these targets.
    AbilityCopied(PlayerId, ObjectId, Vec<ObjectId>),
    /// This player cast this card without paying its mana cost
    /// (`LookAtTopMayCastFreeByGreatestAttackingPower`), with this greatest attacking power.
    CastWithoutPayingManaCost(PlayerId, CardInstanceId, i32),
    /// This player declined to cast a spell from among the looked-at cards, with this greatest
    /// attacking power.
    FreeCastDeclined(PlayerId, i32),
    /// This player cast this spell for its alternative cost (`Effect::AlternativeCost`:
    /// Deflecting Swat without paying its mana cost, Force of Vigor by exiling a green card).
    CastWithAlternativeCost(CardInstanceId, PlayerId),
    /// This player exiled this card from their hand to pay an alternative cost (Force of
    /// Vigor's `AlternativeSpellCost::ExileCardFromHand`).
    CardExiledFromHandAsCost(PlayerId, CardInstanceId),
    /// The targets of this spell on the stack changed to these (flattened in `TargetSpec`
    /// order), by Deflecting Swat's "choose new targets" or Untimely Malfunction's "change the
    /// target".
    StackTargetsChanged(CardInstanceId, Vec<ObjectId>),
    /// This creature can't block this turn (Untimely Malfunction's third mode).
    CantBlockThisTurn(ObjectId),
    /// These permanents phased out (Clever Concealment, CR 702.26b).
    PermanentsPhasedOut(Vec<ObjectId>),
    /// These permanents phased in during the untap step (CR 502.1).
    PermanentsPhasedIn(Vec<ObjectId>),
    /// The explicit random number of Tibalt's Trickery ("choose 1, 2, or 3 at random").
    RandomNumberChosen(u8),
    /// This spell was countered by a resolving spell's effect (Tibalt's Trickery) and put into
    /// its owner's graveyard.
    TargetSpellCountered(CardInstanceId),
    /// This player exiled these cards from the top of their library (top first), stopping at
    /// the first nonland card with a different name (Tibalt's Trickery).
    CardsExiledFromLibraryTop(PlayerId, Vec<CardInstanceId>),
    /// This player cast this exiled card without paying its mana cost (Tibalt's Trickery).
    CastFromExileWithoutPayingManaCost(PlayerId, CardInstanceId),
    /// This player declined to cast this exiled card (Tibalt's Trickery).
    CastFromExileDeclined(PlayerId, CardInstanceId),
    /// This player discarded this card at random (Reckless Handling; the random pick is an
    /// explicit choice).
    CardDiscardedAtRandom(PlayerId, CardInstanceId),
    /// This player was dealt this much noncombat damage by a resolving spell (Reckless
    /// Handling).
    PlayerDealtDamage(PlayerId, u16),
    /// This spell targets this opponent player (Jeska's Will's first mode).
    SpellTargetedPlayer(CardInstanceId, PlayerId),
    /// This permanent chose this creature type (an `ir::creature_type_key`) as it entered
    /// (Belbe's Portal).
    CreatureTypeChosen(CardInstanceId, String),
    /// This player declined Belbe's Portal's "you may put a creature card of the chosen type".
    ChosenTypePutDeclined(PlayerId),
    /// This player cast this card from the top of their library (Mystic Forge).
    CastFromLibraryTop(CardInstanceId, PlayerId),
    /// This Equipment became attached to this creature (equip, Conqueror's Flail).
    EquipmentAttached(CardInstanceId, CardInstanceId),
    /// This Equipment became unattached (state-based action, CR 704.5n).
    EquipmentUnattached(CardInstanceId),
    /// This player exiled this card from their graveyard to pay a cost (eternalize).
    CardExiledFromGraveyardAsCost(PlayerId, CardInstanceId),
    /// This token was created as a copy of this card (eternalize, Vaultborn Tyrant).
    TokenCopyCreated(CardInstanceId, CardInstanceId),
    /// This creature was tapped for convoke while this spell was cast (CR 702.51a).
    ConvokeTapped(CardInstanceId, ObjectId),
    /// This player gained this much life from damage dealt by this lifelink source (CR 702.15b).
    LifelinkLifeGained(ObjectId, PlayerId, u16),
}

/// The modes chosen as Jeska's Will is cast (`GameState::cast_jeskas_will`): `opponent` is
/// the target of the first mode ("Add {R} for each card in target opponent's hand."; `None`
/// when that mode is not chosen) and `exile` whether the second mode ("Exile the top three
/// cards of your library. You may play them this turn.") is chosen. At least one mode is
/// chosen; both only when the caster controls a commander.
/// The controller's answers to Sylvan Library's draw-step effect
/// (`Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards`): whether they draw the two additional
/// cards, and, if they do, the chosen cards in their hand drawn this turn (exactly
/// `min(2, n)` distinct ones) each with whether 4 life is paid for it (`true`) or it is put
/// on top of the library (`false`). The put-back cards go on top one at a time in listed
/// order, so the last listed one ends on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SylvanLibraryChoice {
    pub draw: bool,
    pub chosen: Vec<(CardInstanceId, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JeskasWillChoice {
    pub opponent: Option<PlayerId>,
    pub exile: bool,
}

/// The controller's answers to Commune with Dinosaurs' "look at the top five cards" (see
/// `Effect::LookAtTopCardsPickToHandRestToBottom`): the looked-at card revealed and put into
/// hand (`None`: decline, which is the only legal answer if no looked-at card matches), and
/// the order the other looked-at cards go to the bottom of the library in (the last is
/// bottommost; it must list each other looked-at card exactly once).
/// The target controller's answer to Boseiju's "that player may search their library for a
/// land card with a basic land type, put it onto the battlefield, then shuffle" (see
/// `Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetControllerSearchChoice {
    pub search: bool,
    pub card: Option<CardInstanceId>,
}

/// Where a permanent spell is cast from (`GameState::permanent_cast_origin`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CastOrigin {
    Hand,
    Exile,
    LibraryTop,
    /// Exile, after the card's resolved adventure (CR 715.4).
    AdventureExile,
    /// The owner's command zone: a commander (CR 903.8), with commander tax in its cost.
    Command,
}

/// The answers to Tibalt's Trickery's resolution (`Effect::
/// CounterTargetSpellMillRandomExileUntilMayCastFree`), in XMage's order: the random number
/// (1, 2, or 3; supplied by the caller in place of `RandomUtil.nextInt(3) + 1`), whether the
/// countered spell's controller casts the exiled nonland card without paying its mana cost
/// (`None` exactly when no such card was exiled), and the random order in which the cards
/// still exiled go to the bottom of their library (each exactly once, the last bottommost;
/// empty when at most one card remains).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrickeryChoice {
    pub random: Option<u8>,
    pub cast: Option<bool>,
    pub bottom_order: Vec<CardInstanceId>,
}

/// The controller's answers to a resolving Discover (`Effect::Discover`, XMage
/// `DiscoverEffect`): whether they cast the discovered card without paying its mana cost
/// (`Some(true)`) or put it into their hand (`Some(false)`) — `None` exactly when no card was
/// discovered — and the random order in which the other exiled cards go to the bottom of their
/// library (the caller's stand-in for XMage's shuffle; each exactly once, the last
/// bottommost; empty when at most one card remains).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverChoice {
    pub cast: Option<bool>,
    pub bottom_order: Vec<CardInstanceId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookPickChoice {
    pub pick: Option<CardInstanceId>,
    pub bottom_order: Vec<CardInstanceId>,
}

/// The controller's answers to Finale of Devastation's "search your library and/or graveyard"
/// (`Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX`), in XMage's order: whether to
/// search the library (it is then shuffled), the library card found (`None`: fail to find),
/// and, only if no library card was found, the graveyard card chosen (`None`: none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryOrGraveyardChoice {
    pub search_library: bool,
    pub library_card: Option<CardInstanceId>,
    pub graveyard_card: Option<CardInstanceId>,
}

/// The mode (zero-based) and targets chosen for the next modal triggered ability put on the
/// stack (CR 700.2a, 603.3c). Choices are consumed in order; a modal trigger with no pending
/// choice cannot be put on the stack (`EngineError::MissingModeChoice`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeChoice {
    pub mode: usize,
    pub targets: Vec<ObjectId>,
}

/// One attacking creature after blockers were declared: what it attacks and whether it became
/// blocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredAttack {
    pub attacker: ObjectId,
    pub defender: AttackTarget,
    pub blocked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackTarget {
    Player(PlayerId),
    /// A planeswalker permanent (by its legacy id).
    Planeswalker(ObjectId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    pub turn: u32,
    pub active_player: PlayerId,
    pub players: Vec<PlayerState>,
    pub permanents: BTreeMap<ObjectId, Permanent>,
    pub stack: Vec<StackObject>,
    pub modifiers: RuleModifiers,
    pub events: Vec<Event>,
    pub game: game::GameState,
    pub definitions: BTreeMap<CardInstanceId, CardDefinition>,
    pub registered_permanents: BTreeMap<CardInstanceId, ObjectId>,
    /// The token definition (including colors, which card definitions do not carry) of
    /// every token on the battlefield.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub token_definitions: BTreeMap<CardInstanceId, crate::ir::TokenDefinition>,
    /// Pending mode choices for modal triggered abilities, consumed in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mode_choices: Vec<ModeChoice>,
    /// Queued target choices for targeted triggered abilities (Aura Shards), consumed in order
    /// as each trigger is put on the stack (CR 603.3d); an empty choice means "no target",
    /// legal only when no legal target exists (the trigger is then removed).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trigger_target_choices: Vec<Vec<ObjectId>>,
    /// A controller's standing target ranking for targeted triggers, used only when
    /// `trigger_target_choices` is empty (the goldfish planner, shortcut audit P48): the
    /// trigger takes the first legal permanent in this order, then the first legal permanent
    /// by object id. `None` keeps the queue-only behaviour (a missing choice fails closed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_target_ranking: Option<Vec<ObjectId>>,
    /// How many times each source object's counted ability (Harvestrite Host's) has started
    /// resolving this turn; cleared at end of turn. `u32`: a token-doubled board has more
    /// than 255 Rabbits enter in one turn (slice 42, Baylen seeds 4540/5381/7729 overflowed a `u8`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ability_resolutions_this_turn: BTreeMap<ObjectId, u32>,
    /// Queued answers for repeated searches (`Effect::RepeatPreviousSearchIf`) while one
    /// object resolves (`resolve_top_with_search_choices`); empty otherwise. Never serialized.
    #[serde(skip)]
    pub repeat_search_choices: Vec<LibrarySearchChoice>,
    /// The attacking creatures declared this turn (`attackers_declared`), until the turn ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attacking: Vec<ObjectId>,
    /// The blocking creatures recorded by `declare_blockers` this turn (CR 509.1). Read only
    /// during the combat phase (`ObjectFilter::combat`); cleared as the turn ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocking: Vec<ObjectId>,
    /// Pending answers to as-enters color choices (`Effect::ChooseColorAsEnters`), consumed in
    /// order as the permanents enter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub color_choices: Vec<Color>,
    /// Pending answers to as-enters creature-type choices (`Effect::ChooseCreatureTypeAsEnters`,
    /// Belbe's Portal), consumed in order as such permanents enter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creature_type_choices: Vec<Subtype>,
    /// The creature type (`ir::creature_type_key`) each card last chose as it entered, by card.
    /// Like XMage (`ChooseCreatureTypeEffect` stores `sourceId + "_type"`, the card's UUID,
    /// which survives zone changes), the latest choice wins: an ability already on the stack
    /// reads it even after its source left the battlefield, and a source that re-entered (and
    /// chose again) makes that ability read the new choice.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chosen_creature_types: BTreeMap<CardInstanceId, String>,
    /// The card each permanent object that chose a creature type is (legacy object id to card),
    /// so a stack ability can find its source card's choice after the source left.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    creature_type_choosers: BTreeMap<ObjectId, CardInstanceId>,
    /// The answer for the resolving Belbe's Portal put (`resolve_top_with_chosen_type_put`):
    /// `Some(None)` declines, `Some(Some(card))` puts that card. Only set while it resolves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chosen_type_put: Option<Option<CardInstanceId>>,
    /// Colors of tokens whose colors are not their definition's mana-cost colors (an
    /// eternalized token is black with no mana cost).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub color_overrides: BTreeMap<CardInstanceId, Vec<Color>>,
    /// Registered permanents with dies triggers that left the battlefield and whose triggers
    /// are not on the stack yet (`queue_dies_triggers`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_dies: Vec<DiedPermanent>,
    /// Skullclamp's equipped-creature-dies triggers (ability index, stack object) not on the
    /// stack yet (`queue_dies_triggers`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pending_equipped_dies: Vec<(usize, StackObject)>,
    /// Each registered battlefield Equipment with an equipped-creature-dies trigger and the
    /// object it was attached to as of the last sync (its last known attachment if it leaves).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    equipped_watch: BTreeMap<CardInstanceId, game::ObjectId>,
    /// Whether each registered battlefield permanent with a dies trigger had its abilities
    /// removed as of the last sync (its last known information when it leaves).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    dies_watch: BTreeMap<CardInstanceId, bool>,
    /// The full two-faced definition of each two-faced card whose `definitions` entry is
    /// currently one face (CR 712.8d-e, 715.3): a modal double-faced card played as either
    /// face, an adventurer card cast as its adventure, or either on the stack or battlefield
    /// as its front face. Restored as the card leaves the stack and battlefield
    /// (`sync_faces`), so in every other zone it has its full definition again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    face_restore: BTreeMap<CardInstanceId, CardDefinition>,
    /// The definition (without gained abilities) of each battlefield card that gained an
    /// ability for as long as it stays the same object (`Effect::SourceGainsAbility`), with
    /// that object. Restored as soon as the card is no longer that battlefield object.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    gained_restore: BTreeMap<CardInstanceId, (game::ObjectId, CardDefinition)>,
    /// Adventurer cards on the stack that were cast as their adventure (`cast_adventure`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    adventure_spells: BTreeSet<CardInstanceId>,
    /// Adventurer cards exiled by their resolving adventure (CR 715.4): the player who may
    /// cast the card (not the adventure) from exile and the exiled object, valid for as long as
    /// that object remains in exile.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    adventure_exile: BTreeMap<CardInstanceId, (PlayerId, game::ObjectId)>,
    /// The answer for the resolving Zoological Study (`resolve_top_with_milled_creature_choice`):
    /// the milled creature card to return. Only set while it resolves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    milled_creature_choice: Option<CardInstanceId>,
    /// The answer for a resolving scry 1 (`resolve_top_with_scry_choice`): put the top card on
    /// the bottom (`true`) or leave it (`false`). Never serialized.
    #[serde(skip)]
    scry_choice: Option<bool>,
    /// The answer for a resolving Sylvan Library effect
    /// (`resolve_top_with_sylvan_library_choice`). Never serialized.
    #[serde(skip)]
    sylvan_library_choice: Option<SylvanLibraryChoice>,
    /// Permanents that entered the battlefield as a resolving spell (CR 601, XMage
    /// `CastFromEverywhereSourceCondition`), with the battlefield object they became: "if you
    /// cast it" holds only while the card is still that object.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cast_permanents: BTreeMap<CardInstanceId, game::ObjectId>,
    /// The X announced for permanent spells cast with `{X}` in their cost
    /// (`cast_permanent_paying_mana_with_x`), with the battlefield object each became: its
    /// enters triggers that refer to X use this value while the card is still that object, and
    /// 0 otherwise (CR 107.3m; XMage `GetXValue` reads the source's cost tag).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cast_x_values: BTreeMap<CardInstanceId, (game::ObjectId, u16)>,
    /// Permanent spells cast with their offspring cost paid
    /// (`cast_permanent_paying_mana_with_offspring`), with the stack object each became.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    offspring_spells: BTreeMap<CardInstanceId, game::ObjectId>,
    /// Permanents that entered from a resolving spell whose offspring cost was paid, with the
    /// battlefield object each became: `Condition::OffspringPaid` holds only while the card is
    /// still that object (XMage `OffspringCondition` reads the source's cost tag).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    offspring_paid: BTreeMap<CardInstanceId, game::ObjectId>,
    /// Class levels above 1 (CR 716.3), with the battlefield object each applies to: a Class is
    /// level 1 unless a level-up ability resolved for that object (`Effect::GainClassLevel`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    class_levels: BTreeMap<CardInstanceId, (game::ObjectId, u8)>,
    /// Once-each-turn triggers (`TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn`)
    /// that already triggered this turn, per source object; cleared as the turn ends.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    once_per_turn_triggered: BTreeSet<(CardInstanceId, game::ObjectId)>,
    /// Players with protection from everything until their next turn begins (The One Ring,
    /// `Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub protected_players: BTreeSet<PlayerId>,
    /// Combat damage each commander has dealt to each player over the game (CR 903.10a):
    /// (player, commander card, total). A player dealt 21 or more by one commander loses at
    /// the next state-based action check (CR 704.5u, `check_player_losses`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commander_damage: Vec<(PlayerId, CardInstanceId, u32)>,
}

/// Combat damage from one commander that makes a player lose (CR 704.5u).
pub const COMMANDER_DAMAGE_LETHAL: u32 = 21;

impl GameState {
    pub fn new(players: usize) -> Self {
        Self {
            turn: 1,
            active_player: 0,
            players: vec![PlayerState::default(); players],
            permanents: BTreeMap::new(),
            stack: Vec::new(),
            modifiers: RuleModifiers::default(),
            events: Vec::new(),
            game: game::GameState::new(
                (0..players).map(|player| game::PlayerId::new(player as u32)),
                42,
            )
            .expect("legacy games require at least one player"),
            definitions: BTreeMap::new(),
            registered_permanents: BTreeMap::new(),
            token_definitions: BTreeMap::new(),
            mode_choices: Vec::new(),
            repeat_search_choices: Vec::new(),
            trigger_target_choices: Vec::new(),
            trigger_target_ranking: None,
            ability_resolutions_this_turn: BTreeMap::new(),
            attacking: Vec::new(),
            blocking: Vec::new(),
            color_choices: Vec::new(),
            creature_type_choices: Vec::new(),
            chosen_creature_types: BTreeMap::new(),
            creature_type_choosers: BTreeMap::new(),
            chosen_type_put: None,
            color_overrides: BTreeMap::new(),
            pending_dies: Vec::new(),
            pending_equipped_dies: Vec::new(),
            equipped_watch: BTreeMap::new(),
            dies_watch: BTreeMap::new(),
            face_restore: BTreeMap::new(),
            gained_restore: BTreeMap::new(),
            adventure_spells: BTreeSet::new(),
            adventure_exile: BTreeMap::new(),
            milled_creature_choice: None,
            scry_choice: None,
            sylvan_library_choice: None,
            cast_permanents: BTreeMap::new(),
            cast_x_values: BTreeMap::new(),
            offspring_spells: BTreeMap::new(),
            offspring_paid: BTreeMap::new(),
            class_levels: BTreeMap::new(),
            once_per_turn_triggered: BTreeSet::new(),
            protected_players: BTreeSet::new(),
            commander_damage: Vec::new(),
        }
    }

    /// Queue the answer to the next as-enters creature-type choice
    /// (`Effect::ChooseCreatureTypeAsEnters`); it is validated as the permanent enters.
    pub fn queue_creature_type_choice(&mut self, subtype: Subtype) {
        self.creature_type_choices.push(subtype);
    }

    /// Queue the answer to the next as-enters color choice (`Effect::ChooseColorAsEnters`).
    pub fn queue_color_choice(&mut self, color: Color) {
        self.color_choices.push(color);
    }

    pub fn register_card(
        &mut self,
        definition: CardDefinition,
        owner: PlayerId,
        zone: game::Zone,
    ) -> Result<CardInstanceId, EngineError> {
        self.register_card_with_commander(definition, owner, zone, false)
    }

    pub fn register_card_with_commander(
        &mut self,
        definition: CardDefinition,
        owner: PlayerId,
        zone: game::Zone,
        commander: bool,
    ) -> Result<CardInstanceId, EngineError> {
        let id = self
            .game
            .register_card(
                definition.name.clone(),
                game::PlayerId::new(owner as u32),
                zone,
                commander,
            )
            .map_err(EngineError::Game)?;
        self.definitions.insert(id, definition);
        self.sync_zone_counts()?;
        Ok(id)
    }

    /// Move a registered card onto the battlefield through the shared entry path (entry
    /// replacements apply), then put the entering permanent's own ETB triggers on the stack.
    pub fn enter_battlefield(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: game::EntryChoice,
        tapped: bool,
    ) -> Result<game::EntryResult, EngineError> {
        let before = self.registered_permanents.clone();
        let mut next = self.clone();
        let result = next.enter_battlefield_without_triggers(card, controller, choice, tapped)?;
        next.queue_entry_triggers(&before)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(result)
    }

    fn enter_battlefield_without_triggers(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: game::EntryChoice,
        tapped: bool,
    ) -> Result<game::EntryResult, EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        // A counter-prevention effect would also apply to counters placed as a permanent
        // enters (CR 122.6); that interaction is not modeled, so it fails closed.
        if self.modifiers.prevent_counters
            && self.definitions.get(&card).is_some_and(|definition| {
                definition.abilities.iter().any(|ability| {
                    ability.effects.iter().any(|effect| {
                        matches!(
                            effect,
                            Effect::SelfEntry {
                                replacement: crate::ir::EntryReplacement::WithCounters { .. }
                            } | Effect::EntersWithXPlusOneCounters
                        )
                    })
                })
            })
        {
            return Err(EngineError::StaticEffectCannotResolve);
        }
        let mut next = self.clone();
        // "As this enters, choose a creature type" (Belbe's Portal): the controller's answer
        // is required before the permanent enters and must be one of XMage's creature types.
        let chooses_type = self.definitions.get(&card).is_some_and(|definition| {
            definition
                .abilities
                .iter()
                .any(|ability| ability.effects == [Effect::ChooseCreatureTypeAsEnters])
        });
        let chosen_type = if chooses_type {
            if next.creature_type_choices.is_empty() {
                return Err(EngineError::MissingCreatureTypeChoice);
            }
            let answer = next.creature_type_choices.remove(0);
            Some(
                crate::ir::creature_type_key(&answer)
                    .ok_or(EngineError::InvalidCreatureTypeChoice)?,
            )
        } else {
            None
        };
        next.game.turn.number = u64::from(self.turn);
        next.game.turn.active_player = game::PlayerId::new(self.active_player as u32);
        next.game
            .player_mut(game::PlayerId::new(controller as u32))
            .map_err(EngineError::Game)?
            .life = next.players[controller].life;
        let result = next
            .game
            .enter_battlefield(
                card,
                game::PlayerId::new(controller as u32),
                &next.definitions,
                choice,
                tapped,
            )
            .map_err(EngineError::Game)?;
        next.players[controller].life = next
            .game
            .player(game::PlayerId::new(controller as u32))
            .map_err(EngineError::Game)?
            .life;
        next.sync_zone_counts()?;
        if let Some(chosen) = chosen_type
            && let Some(id) = next.registered_permanents.get(&card).copied()
            && next.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield
        {
            next.chosen_creature_types.insert(card, chosen.to_owned());
            next.creature_type_choosers.insert(id, card);
            next.events
                .push(Event::CreatureTypeChosen(card, chosen.to_owned()));
        }
        *self = next;
        Ok(result)
    }

    /// Play a land card as the land drop. A modal double-faced card needs its face chosen
    /// (`play_land_face`) and fails closed with `MissingFaceChoice`.
    pub fn play_land(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: game::EntryChoice,
    ) -> Result<game::EntryResult, EngineError> {
        if self.definitions.get(&card).is_some_and(|definition| {
            matches!(
                definition.other_face.as_deref(),
                Some(crate::ir::OtherFace::ModalBack(_))
            )
        }) {
            return Err(EngineError::MissingFaceChoice);
        }
        self.play_land_as_is(card, controller, choice)
    }

    /// Play a modal double-faced land card as `face` (CR 712.12): the card enters with only
    /// that face's characteristics (the other face does not exist on the battlefield) and gets
    /// its full definition back when it leaves (`sync_faces`). Any card that is not modal
    /// double-faced is `NotModalDoubleFaced`; everything else is exactly `play_land`'s (land
    /// drop, timing, zone, entry). Failure leaves the state unchanged.
    pub fn play_land_face(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        face: CardFace,
        choice: game::EntryChoice,
    ) -> Result<game::EntryResult, EngineError> {
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        let chosen = definition
            .modal_face(face)
            .ok_or(EngineError::NotModalDoubleFaced)?;
        let mut next = self.clone();
        next.face_restore.insert(card, definition.clone());
        next.definitions.insert(card, chosen);
        let result = next.play_land_as_is(card, controller, choice)?;
        next.events.push(Event::FaceChosen(card, face));
        *self = next;
        Ok(result)
    }

    fn play_land_as_is(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: game::EntryChoice,
    ) -> Result<game::EntryResult, EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        let mut next = self.clone();
        let player = game::PlayerId::new(controller as u32);
        let from_exile = self
            .game
            .may_play_from_exile(card, player)
            .map_err(EngineError::Game)?;
        next.game
            .player_mut(player)
            .map_err(EngineError::Game)?
            .life = next.players[controller].life;
        if from_exile {
            next.events.push(Event::PlayedFromExile(card, controller));
        }
        let result = next
            .game
            .play_land(
                card,
                player,
                &next.definitions,
                choice,
                next.stack.is_empty(),
            )
            .map_err(EngineError::Game)?;
        next.players[controller].life = next.game.player(player).map_err(EngineError::Game)?.life;
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        next.queue_land_played_triggers(card)?;
        *self = next;
        Ok(result)
    }

    /// After a land is played (the special action only; never for a land put onto the
    /// battlefield by an effect), put every "whenever an opponent plays a land" trigger
    /// (`TriggerEvent::OpponentPlaysLand`, Burgeoning) on the stack: XMage checks the played
    /// land's permanent and triggers for each source whose controller is an opponent of the
    /// land's controller. Sources with their abilities removed don't trigger. Triggers are put
    /// on the stack in APNAP order (CR 603.3b) after the land's own entry triggers: each
    /// player's in turn order starting from the active player, in battlefield order, so the
    /// last nonactive player's are on top.
    fn queue_land_played_triggers(&mut self, land: CardInstanceId) -> Result<(), EngineError> {
        if self.game.zone_of(land).map_err(EngineError::Game)? != game::Zone::Battlefield {
            return Ok(());
        }
        let land_controller = self
            .game
            .object(land)
            .map_err(EngineError::Game)?
            .controller
            .get() as usize;
        let players = self.players.len();
        let mut watchers = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            if !definition.abilities.iter().any(|ability| {
                ability
                    .trigger
                    .as_ref()
                    .is_some_and(|trigger| trigger.event == TriggerEvent::OpponentPlaysLand)
            }) {
                continue;
            }
            let object = self.game.object(*card).map_err(EngineError::Game)?;
            let controller = object.controller.get() as usize;
            if object.abilities_removed || controller == land_controller {
                continue;
            }
            let order = (controller + players - self.active_player) % players;
            watchers.push((order, *card, controller, definition.clone()));
        }
        // Stable: battlefield order within each player.
        watchers.sort_by_key(|(order, ..)| *order);
        for (_, card, controller, definition) in watchers {
            let source_id = self.legacy_object_id(card)?;
            self.queue_source_triggers(
                &definition,
                TriggerEvent::OpponentPlaysLand,
                controller,
                source_id,
            )?;
        }
        Ok(())
    }

    /// Ward triggers (`ir::is_ward_ability`, XMage `WardAbility`) for the stack object at
    /// `index`, which was just put on the stack: for each distinct target (in target order)
    /// that is a registered battlefield permanent with abilities controlled by an opponent of
    /// the object's controller, one trigger per ward ability it has, under the ward
    /// permanent's controller, referring to the targeting object. Returned with each
    /// trigger's ability index in its source's definition.
    fn ward_triggers(&self, index: usize) -> Result<Vec<(usize, StackObject)>, EngineError> {
        let object = self.stack.get(index).ok_or(EngineError::EmptyStack)?;
        let mut seen = BTreeSet::new();
        let mut triggers = Vec::new();
        for target in &object.targets {
            if !seen.insert(*target) {
                continue;
            }
            let Some(card) = self.registered_card_on_battlefield(*target) else {
                continue;
            };
            let Some(definition) = self.definitions.get(&card) else {
                continue;
            };
            let permanent = self.game.object(card).map_err(EngineError::Game)?;
            let controller = permanent.controller.get() as usize;
            if permanent.abilities_removed
                || self.modifiers.abilities_removed_from.contains(target)
                || controller == object.controller
            {
                continue;
            }
            for (ability_index, ability) in definition.abilities.iter().enumerate() {
                if crate::ir::is_ward_ability(ability) {
                    triggers.push((
                        ability_index,
                        StackObject {
                            controller,
                            source_id: *target,
                            effects: ability.effects.clone(),
                            spell_card: None,
                            targets: Vec::new(),
                            target_specs: Vec::new(),
                            intervening_if: None,
                            source_colors: Vec::new(),
                            x_value: None,
                            reference: Some(Box::new(StackReference::Targeting {
                                index,
                                object: object.clone(),
                            })),
                            target_player: None,
                            cant_be_countered: false,
                        },
                    ));
                }
            }
        }
        Ok(triggers)
    }

    /// Put the ward triggers of the stack object at `index` (just put on the stack) on the
    /// stack (`ward_triggers`). All of them are controlled by opponents of the object's
    /// controller; triggers of two different ward controllers at once (APNAP order) are not
    /// modeled and fail closed.
    fn queue_ward_triggers(&mut self, index: usize) -> Result<(), EngineError> {
        let triggers = self.ward_triggers(index)?;
        let controllers: BTreeSet<_> = triggers.iter().map(|(_, t)| t.controller).collect();
        if controllers.len() > 1 {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        for (ability_index, trigger) in triggers {
            self.stack.push(trigger);
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        Ok(())
    }

    /// The triggers of an activated non-mana ability just put on the stack at `index`: Rings
    /// of Brighthearth's "whenever you activate an ability, if it isn't a mana ability"
    /// (`ir::is_rings_of_brighthearth_trigger`), one per such ability of each registered
    /// battlefield permanent with abilities controlled by the activating player (battlefield
    /// order), each capturing the activated ability; then the ability's ward triggers
    /// (`ward_triggers`). Rings triggers and ward triggers belong to different players, and
    /// their simultaneous APNAP ordering is not modeled: both at once fail closed.
    /// "Whenever you cast a colorless spell" triggers (`TriggerEvent::YouCastColorlessSpell`,
    /// Forsaken Monument): every registered battlefield permanent with abilities controlled by
    /// the caster puts its trigger on the stack above the spell, in battlefield order, if the
    /// spell has no color (no colored mana symbol in its cost). A spell that also puts ward
    /// triggers on the stack fails closed (their order is not modeled).
    fn queue_spell_cast_triggers(
        &mut self,
        spell: CardInstanceId,
        caster: PlayerId,
    ) -> Result<(), EngineError> {
        let colorless = self
            .definitions
            .get(&spell)
            .is_some_and(|definition| definition_colors(definition).is_empty());
        if !colorless {
            return Ok(());
        }
        let mut triggers = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            let Some(source_id) = self.registered_permanents.get(card).copied() else {
                continue;
            };
            let permanent = self.game.object(*card).map_err(EngineError::Game)?;
            if permanent.abilities_removed
                || self.modifiers.abilities_removed_from.contains(&source_id)
                || self.modifiers.source_abilities_removed
                || permanent.controller.get() as usize != caster
            {
                continue;
            }
            for (ability_index, ability) in definition.abilities.iter().enumerate() {
                if ability.trigger.as_ref().map(|trigger| trigger.event)
                    == Some(TriggerEvent::YouCastColorlessSpell)
                {
                    triggers.push((
                        ability_index,
                        StackObject {
                            controller: caster,
                            source_id,
                            effects: ability.effects.clone(),
                            spell_card: None,
                            targets: Vec::new(),
                            target_specs: Vec::new(),
                            intervening_if: None,
                            source_colors: Vec::new(),
                            x_value: None,
                            reference: None,
                            target_player: None,
                            cant_be_countered: false,
                        },
                    ));
                }
            }
        }
        if triggers.is_empty() {
            return Ok(());
        }
        let spell_index = self
            .stack
            .iter()
            .rposition(|object| object.spell_card == Some(spell))
            .ok_or(EngineError::EmptyStack)?;
        if !self.ward_triggers(spell_index)?.is_empty() {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        for (ability_index, trigger) in triggers {
            self.stack.push(trigger);
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        Ok(())
    }

    /// "Whenever you tap a permanent for {C}" triggers (`TriggerEvent::YouTapPermanentForColorlessMana`,
    /// Forsaken Monument, a triggered mana ability: CR 605.1b): after `controller` activated a
    /// mana ability with a {T} cost that produced colorless mana, every registered battlefield
    /// permanent with abilities they control adds its mana immediately (once per activation).
    fn resolve_colorless_tap_triggers(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        let mut triggers = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            let Some(source_id) = self.registered_permanents.get(card).copied() else {
                continue;
            };
            let permanent = self.game.object(*card).map_err(EngineError::Game)?;
            if permanent.abilities_removed
                || self.modifiers.abilities_removed_from.contains(&source_id)
                || self.modifiers.source_abilities_removed
                || permanent.controller.get() as usize != controller
            {
                continue;
            }
            for ability in &definition.abilities {
                if ability.trigger.as_ref().map(|trigger| trigger.event)
                    == Some(TriggerEvent::YouTapPermanentForColorlessMana)
                {
                    triggers.push((source_id, ability.effects.clone()));
                }
            }
        }
        for (source_id, effects) in triggers {
            self.apply_effects(controller, source_id, &effects, None)?;
        }
        Ok(())
    }

    fn queue_activation_triggers(&mut self, index: usize) -> Result<(), EngineError> {
        let object = self
            .stack
            .get(index)
            .ok_or(EngineError::EmptyStack)?
            .clone();
        let mut rings = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            let Some(source_id) = self.registered_permanents.get(card).copied() else {
                continue;
            };
            let permanent = self.game.object(*card).map_err(EngineError::Game)?;
            if permanent.abilities_removed
                || self.modifiers.abilities_removed_from.contains(&source_id)
                || permanent.controller.get() as usize != object.controller
            {
                continue;
            }
            for (ability_index, ability) in definition.abilities.iter().enumerate() {
                if crate::ir::is_rings_of_brighthearth_trigger(ability) {
                    rings.push((
                        ability_index,
                        StackObject {
                            controller: object.controller,
                            source_id,
                            effects: ability.effects.clone(),
                            spell_card: None,
                            targets: Vec::new(),
                            target_specs: Vec::new(),
                            intervening_if: None,
                            source_colors: Vec::new(),
                            x_value: None,
                            reference: Some(Box::new(StackReference::Activated(object.clone()))),
                            target_player: None,
                            cant_be_countered: false,
                        },
                    ));
                }
            }
        }
        if !rings.is_empty() && !self.ward_triggers(index)?.is_empty() {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        for (ability_index, trigger) in rings {
            self.stack.push(trigger);
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        self.queue_ward_triggers(index)
    }

    /// The active player declares `attackers` (CR 508.1): each must be a distinct registered
    /// battlefield permanent that can attack now (`can_attack`: an untapped creature the
    /// active player controls, not summoning sick unless it has haste). Attackers without
    /// vigilance become tapped (CR 508.1f); an attacker with a "becomes tapped" trigger fails
    /// closed (not modeled). The attackers are recorded until the turn ends. If at least one
    /// creature attacks, every "whenever you attack" trigger (`TriggerEvent::YouAttack`, XMage
    /// `AttacksWithCreaturesTriggeredAbility(effect, 1)`) of a registered battlefield permanent
    /// with abilities controlled by the active player goes on the stack, in battlefield order.
    /// Failure leaves the state unchanged.
    pub fn attackers_declared(&mut self, attackers: &[ObjectId]) -> Result<(), EngineError> {
        let mut next = self.clone();
        let mut distinct = attackers.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() != attackers.len() {
            return Err(EngineError::DuplicateSelection);
        }
        let sources = next.registered_sources();
        let mut taps = Vec::new();
        for id in attackers {
            let card = next
                .registered_card_on_battlefield(*id)
                .ok_or(EngineError::InvalidAttack)?;
            if !next.can_attack(*id)? {
                return Err(EngineError::InvalidAttack);
            }
            let characteristics = next.characteristics_for(&sources, *id)?;
            if next.definitions.get(&card).is_some_and(|definition| {
                definition.abilities.iter().any(|ability| {
                    ability
                        .trigger
                        .as_ref()
                        .is_some_and(|trigger| trigger.event == TriggerEvent::PermanentTapped)
                })
            }) {
                return Err(EngineError::UnsupportedTarget);
            }
            if !characteristics.vigilance {
                taps.push((card, *id));
            }
        }
        drop(sources);
        for (card, id) in taps {
            next.game.tap(card).map_err(EngineError::Game)?;
            if let Some(permanent) = next.permanents.get_mut(&id) {
                permanent.tapped = true;
            }
            next.events.push(Event::PermanentTapped(id));
        }
        next.attacking = attackers.to_vec();
        next.events
            .push(Event::AttackersDeclared(attackers.to_vec()));
        // "Whenever this creature attacks" (`TriggerEvent::Attacks`, Jacked Rabbit), in
        // declaration order, before the "whenever you attack" triggers.
        for id in attackers {
            let Some(card) = next.registered_card_on_battlefield(*id) else {
                continue;
            };
            let Some(definition) = next.definitions.get(&card).cloned() else {
                continue;
            };
            if next
                .game
                .object(card)
                .map_err(EngineError::Game)?
                .abilities_removed
            {
                continue;
            }
            let active = next.active_player;
            next.queue_source_triggers(&definition, TriggerEvent::Attacks, active, *id)?;
        }
        if !attackers.is_empty() {
            let active = next.active_player;
            for card in next.game.cards_in(game::Zone::Battlefield).to_vec() {
                let Some(definition) = next.definitions.get(&card).cloned() else {
                    continue;
                };
                let Some(source_id) = next.registered_permanents.get(&card).copied() else {
                    continue;
                };
                let permanent = next.game.object(card).map_err(EngineError::Game)?;
                if permanent.abilities_removed || permanent.controller.get() as usize != active {
                    continue;
                }
                next.queue_source_triggers(
                    &definition,
                    TriggerEvent::YouAttack,
                    active,
                    source_id,
                )?;
            }
        }
        if !next.definitions.is_empty() {
            next.sync_zone_counts()?;
        }
        *self = next;
        Ok(())
    }

    /// The greatest power among the attacking creatures `controller` controls now (Cosmic
    /// Cube's `CosmicCubeEffect`: active creatures you control that are attacking), 0 if there
    /// are none. Attackers that left the battlefield or stopped being creatures don't count.
    fn greatest_attacking_power(&self, controller: PlayerId) -> Result<i32, EngineError> {
        let sources = self.registered_sources();
        let mut greatest: Option<i32> = None;
        for id in &self.attacking {
            if self.registered_card_on_battlefield(*id).is_none() {
                continue;
            }
            let Some(permanent) = self.permanents.get(id) else {
                continue;
            };
            let characteristics = self.characteristics_for(&sources, *id)?;
            if permanent.controller != controller
                || !characteristics.card_types.contains(&CardType::Creature)
            {
                continue;
            }
            greatest = Some(greatest.map_or(characteristics.power, |value| {
                value.max(characteristics.power)
            }));
        }
        Ok(greatest.unwrap_or(0))
    }

    /// Cosmic Cube's look-and-cast (`LookAtTopMayCastFreeByGreatestAttackingPower`), in XMage's
    /// order: read the greatest power among attacking creatures the controller controls; look
    /// at the top `count` cards (fewer if the library is shorter); the controller may cast one
    /// looked-at nonland card with mana value at most that power without paying its mana cost
    /// (`choice.pick`; `None` declines); it is put on the stack; then the other looked-at cards
    /// go to the bottom of the library in a random order (`choice.bottom_order`, supplied by
    /// the caller as the random permutation: each other looked-at card exactly once, the last
    /// bottommost). A pick that is not a looked-at card, a land, or a card with a greater mana
    /// value, or a bad order, is illegal (`IllegalSelection`) and changes nothing. A free cast
    /// this engine can't model exactly (an instant or sorcery, an Aura, `{X}`, no mana cost)
    /// or a looked-at commander fails closed.
    fn resolve_look_and_cast_free(
        &mut self,
        controller: PlayerId,
        count: u8,
        choice: &LookPickChoice,
    ) -> Result<(), EngineError> {
        let greatest = self.greatest_attacking_power(controller)?;
        let player = game::PlayerId::new(controller as u32);
        let looked: Vec<CardInstanceId> = self
            .game
            .cards_in(game::Zone::Library(player))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        for card in &looked {
            if self.game.card(*card).map_err(EngineError::Game)?.commander {
                return Err(EngineError::UnsupportedTarget);
            }
        }
        if let Some(card) = choice.pick {
            if !looked.contains(&card) {
                return Err(EngineError::IllegalSelection);
            }
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            if definition.card_types.contains(&CardType::Land)
                || i64::from(definition_mana_value(definition)?) > i64::from(greatest)
            {
                return Err(EngineError::IllegalSelection);
            }
            if definition
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
                || definition.subtypes.contains(&Subtype::Aura)
                || definition.mana_cost.is_empty()
                || definition.mana_cost.contains(&ManaSymbol::X)
            {
                return Err(EngineError::UnsupportedCopyOrFreeCast);
            }
        }
        let rest: Vec<CardInstanceId> = looked
            .iter()
            .filter(|card| Some(**card) != choice.pick)
            .copied()
            .collect();
        let mut ordered = choice.bottom_order.clone();
        ordered.sort();
        let mut expected = rest.clone();
        expected.sort();
        if ordered != expected {
            return Err(EngineError::IllegalSelection);
        }
        self.events
            .push(Event::TopCardsLookedAt(controller, looked.clone()));
        match choice.pick {
            Some(card) => {
                // Conqueror's Flail's prohibition fails closed here.
                self.require_cast_permitted(controller)?;
                self.game
                    .move_card(card, game::Zone::Stack)
                    .map_err(EngineError::Game)?;
                self.game
                    .object_mut(card)
                    .map_err(EngineError::Game)?
                    .controller = player;
                self.stack.push(StackObject {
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
                self.events.push(Event::SpellPutOnStack(card, controller));
                self.queue_spell_cast_triggers(card, controller)?;
                self.events
                    .push(Event::CastWithoutPayingManaCost(controller, card, greatest));
            }
            None => self
                .events
                .push(Event::FreeCastDeclined(controller, greatest)),
        }
        for card in &choice.bottom_order {
            self.game
                .move_within_library_to_bottom(player, *card)
                .map_err(EngineError::Game)?;
        }
        if !choice.bottom_order.is_empty() {
            self.events.push(Event::CardsPutOnLibraryBottom(
                controller,
                choice.bottom_order.clone(),
            ));
        }
        self.sync_zone_counts()
    }

    /// Ward's resolution (`CounterTargetingObjectUnlessItsControllerPays`, XMage
    /// `CounterUnlessPaysEffect`): if the targeting object is no longer on the stack, nothing
    /// happens. Otherwise its controller is asked to pay only if they can (`cost_choice`,
    /// required then); if they pay, nothing else happens; if they can't or decline, the object
    /// is countered (a spell goes to its owner's graveyard).
    fn resolve_ward(
        &mut self,
        object: &StackObject,
        cost: &Cost,
        cost_choice: Option<bool>,
    ) -> Result<(), EngineError> {
        let Some(StackReference::Targeting {
            index,
            object: targeting,
        }) = object.reference.as_deref()
        else {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        };
        if !matches!(cost, Cost::Mana(_)) {
            return Err(EngineError::UnsupportedCost);
        }
        if self.stack.get(*index) != Some(targeting) {
            self.events.push(Event::WardTargetGone);
            return Ok(());
        }
        let payer = targeting.controller;
        if self
            .validate_cost_payment(cost, payer, object.source_id)
            .is_ok()
        {
            let pay = cost_choice.ok_or(EngineError::MissingCostChoice)?;
            if pay {
                let resources_before = self.players.clone();
                self.pay_cost(cost, payer, object.source_id, &[])?;
                if !self.definitions.is_empty() {
                    self.sync_player_resources(&resources_before)?;
                }
                self.events.push(Event::WardCostPaid(payer));
                return Ok(());
            }
        }
        if self.cant_be_countered(&self.stack[*index]) {
            if let Some(spell) = self.stack[*index].spell_card {
                self.events.push(Event::CounterPrevented(spell));
            }
            return Ok(());
        }
        let countered = self.stack.remove(*index);
        self.finish_spell(countered.spell_card)?;
        self.events.push(Event::CounteredByWard(*index));
        Ok(())
    }

    /// Rings of Brighthearth's copy (`CopyTriggeringAbility`, XMage `CopyStackObjectEffect`):
    /// copy the captured activated ability (on the stack, or its last known information) onto
    /// the stack under the trigger's controller. Its costs are not paid; its effects, targets,
    /// target specifications, source, and source colors are copied. With `new_targets`, the
    /// copy gets those targets instead (they must be legal now, like when activating); a copy
    /// that would target a permanent with ward an opponent of its controller controls fails
    /// closed (whether a copy "becomes the target" for ward is not modeled).
    fn copy_triggering_ability(
        &mut self,
        trigger: &StackObject,
        new_targets: Option<Vec<ObjectId>>,
    ) -> Result<(), EngineError> {
        let Some(StackReference::Activated(original)) = trigger.reference.as_deref() else {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        };
        let mut copy = original.clone();
        copy.controller = trigger.controller;
        copy.reference = None;
        copy.spell_card = None;
        if let Some(targets) = new_targets {
            if copy.target_specs.is_empty() {
                return Err(EngineError::WrongSelectionCount);
            }
            self.validate_targets(&copy.target_specs, copy.controller, &targets)?;
            self.validate_target_protection(&copy.source_colors, &targets)?;
            copy.targets = targets;
        }
        let index = self.stack.len();
        self.stack.push(copy.clone());
        if !self.ward_triggers(index)?.is_empty() {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        self.events.push(Event::AbilityCopied(
            copy.controller,
            copy.source_id,
            copy.targets,
        ));
        Ok(())
    }

    /// Resolve the top object, a Rings of Brighthearth trigger, answering "you may pay" with
    /// `pay` and "you may choose new targets for the copy" with `new_targets` (`None` keeps
    /// the copied ability's targets). Any other top object fails closed.
    pub fn resolve_top_with_copy_choice(
        &mut self,
        pay: bool,
        new_targets: Option<Vec<ObjectId>>,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        if !matches!(
            object.effects.as_slice(),
            [Effect::DoIfCostPaid { effect, .. }] if **effect == Effect::CopyTriggeringAbility
        ) {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        let mut next = self.clone();
        next.stack.pop();
        next.resolve_do_if_cost_paid_with_copy_targets(&object, Some(pay), new_targets)?;
        if !next.definitions.is_empty() {
            next.sync_zone_counts()?;
        }
        *self = next;
        Ok(())
    }

    /// Put the entry triggers for every registered permanent that entered the battlefield
    /// since `before` (the `registered_permanents` snapshot taken before the zone change; a
    /// card whose battlefield object changed is a new object, CR 400.7) on the stack, under
    /// each trigger's controller, entering permanents in battlefield order. For each entering
    /// permanent, first its own "when this enters" triggers (`TriggerEvent::EntersBattlefield`),
    /// then the "whenever a creature with power N or greater you control enters" triggers
    /// (`TriggerEvent::ControlledCreatureEnters`) of every battlefield permanent with
    /// abilities controlled by the entering creature's controller, in battlefield order —
    /// including permanents that entered at the same time (CR 603.6a), and once per entering
    /// creature. The entering creature's power is read from its characteristics right after
    /// it entered (continuous effects and counters included). Intervening-if conditions are
    /// checked here and again on resolution; an unsupported condition fails closed. Callers
    /// must have synced zone counts.
    fn queue_entry_triggers(
        &mut self,
        before: &BTreeMap<CardInstanceId, ObjectId>,
    ) -> Result<(), EngineError> {
        let battlefield: Vec<_> = self
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .copied()
            .filter(|card| self.registered_permanents.contains_key(card))
            .collect();
        let entered: Vec<_> = battlefield
            .iter()
            .copied()
            .filter(|card| before.get(card) != self.registered_permanents.get(card))
            .collect();
        for card in entered.iter().copied() {
            let object = self.game.object(card).map_err(EngineError::Game)?;
            let controller = object.controller.get() as usize;
            let abilities_removed = object.abilities_removed;
            let entered_id = self.legacy_object_id(card)?;
            // "As this Saga enters, ... add a lore counter" (CR 714.3a): chapter I triggers
            // with the other enters triggers.
            if !abilities_removed
                && self
                    .definitions
                    .get(&card)
                    .and_then(Self::saga_final_chapter)
                    .is_some()
            {
                self.add_lore_counter(card)?;
            }
            // Panharmonicon: triggers caused by an artifact or creature entering trigger an
            // additional time per such effect of the triggers' controller (who controls the
            // entering permanent for every trigger queued here).
            let times = 1 + self.additional_entry_triggers(controller, entered_id)?;
            if !abilities_removed && let Some(definition) = self.definitions.get(&card).cloned() {
                let queued_from = self.stack.len();
                for _ in 0..times {
                    self.queue_source_triggers(
                        &definition,
                        TriggerEvent::EntersBattlefield,
                        controller,
                        entered_id,
                    )?;
                }
                // An enters trigger referring to X uses the X its spell was cast with, while
                // the card is still the object that spell became; 0 otherwise (CR 107.3m).
                let object_id = self.game.card(card).map_err(EngineError::Game)?.object_id;
                let x = match self.cast_x_values.get(&card) {
                    Some((cast_object, x)) if *cast_object == object_id => *x,
                    _ => 0,
                };
                for object in &mut self.stack[queued_from..] {
                    if object.effects.iter().any(crate::ir::is_x_spell_effect)
                        || matches!(object.intervening_if, Some(Condition::XAtLeast(_)))
                    {
                        object.x_value = Some(x);
                    }
                }
                // Harvestrite Host's "whenever this ... enters": the source itself.
                if has_trigger_event(
                    &definition,
                    TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                ) {
                    for _ in 0..times {
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                            controller,
                            entered_id,
                        )?;
                    }
                }
                // Vaultborn Tyrant's "whenever this ... enters": the source itself, whatever
                // its power.
                for minimum_power in this_or_another_enters_thresholds(&definition) {
                    for _ in 0..times {
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power },
                            controller,
                            entered_id,
                        )?;
                    }
                }
            }
            for watcher in &battlefield {
                let Some(definition) = self.definitions.get(watcher).cloned() else {
                    continue;
                };
                let object = self.game.object(*watcher).map_err(EngineError::Game)?;
                if object.abilities_removed || object.controller.get() as usize != controller {
                    continue;
                }
                let watcher_id = self.legacy_object_id(*watcher)?;
                for minimum_power in controlled_creature_enters_thresholds(&definition) {
                    if self.is_creature_with_power_at_least(entered_id, minimum_power)? {
                        for _ in 0..times {
                            self.queue_source_triggers(
                                &definition,
                                TriggerEvent::ControlledCreatureEnters { minimum_power },
                                controller,
                                watcher_id,
                            )?;
                        }
                    }
                }
                // "... or another creature with power N or greater you control enters".
                if *watcher != card {
                    for minimum_power in this_or_another_enters_thresholds(&definition) {
                        if self.is_creature_with_power_at_least(entered_id, minimum_power)? {
                            for _ in 0..times {
                                self.queue_source_triggers(
                                    &definition,
                                    TriggerEvent::ThisOrAnotherControlledCreatureEnters {
                                        minimum_power,
                                    },
                                    controller,
                                    watcher_id,
                                )?;
                            }
                        }
                    }
                }
                // Harvestrite Host's "... or another Rabbit you control enters": any permanent
                // whose subtypes right after it entered include Rabbit.
                if *watcher != card
                    && has_trigger_event(
                        &definition,
                        TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                    )
                    && self
                        .characteristics_for(&self.registered_sources(), entered_id)?
                        .subtypes
                        .iter()
                        .any(|subtype| crate::ir::creature_type_key(subtype) == Some("RABBIT"))
                {
                    for _ in 0..times {
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                            controller,
                            watcher_id,
                        )?;
                    }
                }
                // Impact Tremors: "whenever a creature you control enters", whatever its power.
                let tremors = definition.abilities.iter().any(|ability| {
                    ability.trigger.as_ref().map(|trigger| trigger.event)
                        == Some(TriggerEvent::CreatureEntersUnderYourControl)
                });
                if tremors && self.is_creature(entered_id)? {
                    for _ in 0..times {
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::CreatureEntersUnderYourControl,
                            controller,
                            watcher_id,
                        )?;
                    }
                }
                // The Great Henge: "whenever a nontoken creature you control enters"; the
                // trigger refers to that permanent.
                if has_trigger_event(
                    &definition,
                    TriggerEvent::NontokenCreatureEntersUnderYourControl,
                ) && !self.game.is_token(card)
                    && self.is_creature(entered_id)?
                {
                    let entered_object = self.game.card(card).map_err(EngineError::Game)?.object_id;
                    let queued_from = self.stack.len();
                    for _ in 0..times {
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::NontokenCreatureEntersUnderYourControl,
                            controller,
                            watcher_id,
                        )?;
                    }
                    for object in &mut self.stack[queued_from..] {
                        object.reference = Some(Box::new(StackReference::Entered {
                            card,
                            object: entered_object,
                        }));
                    }
                }
            }
        }
        // Valley Questcaller's "whenever one or more other Rabbits, Bats, Birds, and/or Mice
        // you control enter": once per batch (everything that entered since `before`), if any
        // other entered permanent its controller controls has one of those types right after
        // entering (permanents that entered together see each other, CR 603.6a). Panharmonicon
        // adds its additional triggers once for the batch.
        for watcher in &battlefield {
            let Some(definition) = self.definitions.get(watcher).cloned() else {
                continue;
            };
            if !has_trigger_event(
                &definition,
                TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter,
            ) {
                continue;
            }
            let object = self.game.object(*watcher).map_err(EngineError::Game)?;
            if object.abilities_removed {
                continue;
            }
            let controller = object.controller.get() as usize;
            let watcher_id = self.legacy_object_id(*watcher)?;
            let mut times = 0;
            for card in &entered {
                if card == watcher {
                    continue;
                }
                let entered_object = self.game.object(*card).map_err(EngineError::Game)?;
                if entered_object.controller.get() as usize != controller {
                    continue;
                }
                let entered_id = self.legacy_object_id(*card)?;
                if crate::ir::has_questcaller_type(
                    &self
                        .characteristics_for(&self.registered_sources(), entered_id)?
                        .subtypes,
                ) {
                    times = times.max(1 + self.additional_entry_triggers(controller, entered_id)?);
                }
            }
            for _ in 0..times {
                self.queue_source_triggers(
                    &definition,
                    TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter,
                    controller,
                    watcher_id,
                )?;
            }
        }
        // Caretaker's Talent's "whenever one or more tokens you control enter ... only once each
        // turn": once per batch, if any entered permanent is a token its controller controls,
        // and at most once each turn per source object. Panharmonicon's additional trigger
        // counts against the once-each-turn limit, so the ability still triggers once (XMage
        // `TriggeredAbilities.checkTrigger`: `numTriggers = min(remaining limit, number of
        // triggers)`; Caretaker's Talent with Panharmonicon, slice 34).
        for watcher in &battlefield {
            let Some(definition) = self.definitions.get(watcher).cloned() else {
                continue;
            };
            if !has_trigger_event(
                &definition,
                TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn,
            ) {
                continue;
            }
            let object = self.game.object(*watcher).map_err(EngineError::Game)?;
            if object.abilities_removed {
                continue;
            }
            let controller = object.controller.get() as usize;
            let watcher_object = self
                .game
                .card(*watcher)
                .map_err(EngineError::Game)?
                .object_id;
            let watcher_id = self.legacy_object_id(*watcher)?;
            let mut triggered = false;
            for card in &entered {
                if !self.game.is_token(*card) {
                    continue;
                }
                let entered_object = self.game.object(*card).map_err(EngineError::Game)?;
                if entered_object.controller.get() as usize != controller {
                    continue;
                }
                triggered = true;
            }
            if triggered
                && self
                    .once_per_turn_triggered
                    .insert((*watcher, watcher_object))
            {
                self.queue_source_triggers(
                    &definition,
                    TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn,
                    controller,
                    watcher_id,
                )?;
            }
        }
        Ok(())
    }

    /// Whether a battlefield permanent is currently a creature, from its characteristics under
    /// every registered continuous effect.
    fn is_creature(&self, permanent_id: ObjectId) -> Result<bool, EngineError> {
        let characteristics = self.characteristics_for(&self.registered_sources(), permanent_id)?;
        Ok(characteristics.card_types.contains(&CardType::Creature))
    }

    /// How many additional times a trigger controlled by `controller` and caused by
    /// `entered_id` entering triggers (Panharmonicon, `Effect::EntersTriggersTriggerAdditionalTime`):
    /// 0 unless the entered permanent is now an artifact or creature; otherwise one per
    /// registered battlefield permanent `controller` controls with that static ability and its
    /// abilities (including permanents that entered at the same time).
    fn additional_entry_triggers(
        &self,
        controller: PlayerId,
        entered_id: ObjectId,
    ) -> Result<usize, EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let mut additional = 0;
        for (source, id) in &self.registered_permanents {
            if self.game.zone_of(*source).map_err(EngineError::Game)? != game::Zone::Battlefield {
                continue;
            }
            let object = self.game.object(*source).map_err(EngineError::Game)?;
            if object.controller != player
                || object.abilities_removed
                || self.modifiers.source_abilities_removed
                || self.modifiers.abilities_removed_from.contains(id)
            {
                continue;
            }
            let Some(definition) = self.definitions.get(source) else {
                continue;
            };
            additional += definition
                .abilities
                .iter()
                .filter(|ability| {
                    ability.kind == AbilityKind::Static
                        && ability
                            .effects
                            .contains(&Effect::EntersTriggersTriggerAdditionalTime)
                })
                .count();
        }
        if additional == 0 {
            return Ok(0);
        }
        let characteristics = self.characteristics_for(&self.registered_sources(), entered_id)?;
        if characteristics.card_types.contains(&CardType::Artifact)
            || characteristics.card_types.contains(&CardType::Creature)
        {
            Ok(additional)
        } else {
            Ok(0)
        }
    }

    /// Whether a battlefield permanent is currently a creature with at least `power` power,
    /// from its characteristics under every registered continuous effect.
    fn is_creature_with_power_at_least(
        &self,
        permanent_id: ObjectId,
        power: u8,
    ) -> Result<bool, EngineError> {
        let characteristics = self.characteristics_for(&self.registered_sources(), permanent_id)?;
        Ok(characteristics.card_types.contains(&CardType::Creature)
            && characteristics.power >= i32::from(power))
    }

    pub fn perform_untap_step(&mut self) -> Result<Vec<CardInstanceId>, EngineError> {
        if !self.stack.is_empty() {
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "noncard stack is not empty at untap".into(),
            )));
        }
        let mut next = self.clone();
        let phased_out = next.game.cards_in(game::Zone::PhasedOut).to_vec();
        let untapped = next
            .game
            .perform_untap_step(&next.definitions)
            .map_err(EngineError::Game)?;
        let mut phased_in = Vec::new();
        for card in phased_out {
            if next.game.zone_of(card) == Ok(game::Zone::Battlefield) {
                phased_in.push(next.legacy_object_id(card)?);
            }
        }
        if !phased_in.is_empty() {
            next.events.push(Event::PermanentsPhasedIn(phased_in));
        }
        next.sync_zone_counts()?;
        *self = next;
        Ok(untapped)
    }

    pub fn cast_permanent(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        self.cast_permanent_with_cost_reduction(
            card,
            controller,
            &game::CostReductionChoice::Maximum,
        )
    }

    pub fn cast_permanent_with_cost_reduction(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: &game::CostReductionChoice,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        if definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Land | CardType::Instant | CardType::Sorcery))
        {
            return Err(EngineError::NotSpell);
        }
        // An Aura spell needs its target (`cast_spell_with_choice`).
        if definition.subtypes.contains(&crate::ir::Subtype::Aura) {
            return Err(EngineError::MissingTarget);
        }
        let origin = self.permanent_cast_origin(card, controller)?;
        // This test interpreter only casts free permanents, including reduced costs.
        let cost = self.spell_casting_cost(card, controller, choice, None)?;
        if cost.additional_generic != 0
            || cost
                .symbols
                .iter()
                .any(|symbol| *symbol != ManaSymbol::Generic(0))
        {
            return Err(EngineError::UnsupportedCost);
        }
        match origin {
            CastOrigin::Hand => {}
            CastOrigin::Exile => self.events.push(Event::PlayedFromExile(card, controller)),
            CastOrigin::LibraryTop => self
                .events
                .push(Event::CastFromLibraryTop(card, controller)),
            CastOrigin::AdventureExile => self
                .events
                .push(Event::CastFromAdventureExile(card, controller)),
            CastOrigin::Command => self
                .events
                .push(Event::CastFromCommandZone(card, controller)),
        }
        self.put_permanent_spell_on_stack(card, controller, None)
    }

    /// Cast a registered nontarget creature spell from its owner's hand, paying its whole mana
    /// cost (after reductions, plus any commander tax) from `controller`'s pool (the cost
    /// decided with `CostReductionChoice::Maximum`). `CannotPayMana` leaves the state
    /// unchanged. Lands, instants, sorceries, and Auras are not cast this way.
    pub fn cast_permanent_paying_mana(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        self.cast_permanent_paying_mana_inner(card, controller, false)
    }

    /// `cast_permanent_paying_mana`, also paying the card's offspring cost (XMage
    /// `OffspringAbility`'s optional additional cost, CR 702.175a, 601.2b/f): the offspring
    /// symbols are added to the total cost and paid with it, and the payment is recorded so the
    /// permanent the spell becomes satisfies `Condition::OffspringPaid`. A card without
    /// `Effect::OffspringCost` is `IllegalSelection`. Whether to pay is the caller's policy.
    /// Failure leaves the state unchanged.
    pub fn cast_permanent_paying_mana_with_offspring(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        self.cast_permanent_paying_mana_inner(card, controller, true)
    }

    fn cast_permanent_paying_mana_inner(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        offspring: bool,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        if definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Land | CardType::Instant | CardType::Sorcery))
        {
            return Err(EngineError::NotSpell);
        }
        if definition.subtypes.contains(&crate::ir::Subtype::Aura) {
            return Err(EngineError::MissingTarget);
        }
        let origin = self.permanent_cast_origin(card, controller)?;
        let cost =
            self.spell_casting_cost(card, controller, &game::CostReductionChoice::Maximum, None)?;
        let mut symbols = cost.symbols.clone();
        if cost.additional_generic > 0 {
            symbols.push(ManaSymbol::Generic(
                u8::try_from(cost.additional_generic)
                    .map_err(|_| EngineError::ArithmeticOverflow)?,
            ));
        }
        if offspring {
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            let mut costs = definition.abilities.iter().flat_map(|ability| {
                ability.effects.iter().filter_map(|effect| match effect {
                    Effect::OffspringCost { cost } if ability.kind == AbilityKind::Static => {
                        Some(cost)
                    }
                    _ => None,
                })
            });
            let (Some(cost), None) = (costs.next(), costs.next()) else {
                return Err(EngineError::IllegalSelection);
            };
            symbols.extend(cost.iter().copied());
        }
        symbols.retain(|symbol| *symbol != ManaSymbol::Generic(0));
        if symbols.contains(&ManaSymbol::X) {
            return Err(EngineError::UnsupportedCost);
        }
        let payment = self.plan_spell_payment(controller, card, &symbols)?;
        let mut next = self.clone();
        let uncounterable = next.spend_spell_payment(controller, payment)?;
        match origin {
            CastOrigin::Hand => {}
            CastOrigin::Exile => next.events.push(Event::PlayedFromExile(card, controller)),
            CastOrigin::LibraryTop => next
                .events
                .push(Event::CastFromLibraryTop(card, controller)),
            CastOrigin::AdventureExile => next
                .events
                .push(Event::CastFromAdventureExile(card, controller)),
            CastOrigin::Command => next
                .events
                .push(Event::CastFromCommandZone(card, controller)),
        }
        next.put_permanent_spell_on_stack(card, controller, None)?;
        if offspring {
            let stack_object = next.game.card(card).map_err(EngineError::Game)?.object_id;
            next.offspring_spells.insert(card, stack_object);
        }
        if uncounterable {
            next.mark_spell_uncounterable(card)?;
        }
        *self = next;
        Ok(())
    }

    /// Cast a registered permanent spell with `{X}` in its mana cost from its owner's hand (or
    /// another `permanent_cast_origin`), announcing `x` (CR 601.2b) and paying the whole cost
    /// (every `{X}` as `{x}` generic, after reductions, plus any commander tax; CR 601.2f-h)
    /// from `controller`'s pool, less what `convoke` taps pay (`pay_spell_cost`). X is kept
    /// on the stack object and, once the spell resolves, for the permanent's enters triggers
    /// that refer to X (`cast_x_values`). A card without `{X}` is `UnexpectedXChoice`; lands,
    /// instants, sorceries, and Auras are not cast this way. Choosing X (and the convoke taps)
    /// is the caller's policy, never an engine rule. Failure leaves the state unchanged.
    pub fn cast_permanent_paying_mana_with_x(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        x: u8,
        convoke: &[ConvokeTap],
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        if definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Land | CardType::Instant | CardType::Sorcery))
        {
            return Err(EngineError::NotSpell);
        }
        if definition.subtypes.contains(&crate::ir::Subtype::Aura) {
            return Err(EngineError::MissingTarget);
        }
        if !definition.mana_cost.contains(&ManaSymbol::X) {
            return Err(EngineError::UnexpectedXChoice);
        }
        let origin = self.permanent_cast_origin(card, controller)?;
        let cost = self.spell_casting_cost(
            card,
            controller,
            &game::CostReductionChoice::Maximum,
            Some(x),
        )?;
        let mut next = self.clone();
        let uncounterable = next.pay_spell_cost(card, controller, &cost, convoke)?;
        match origin {
            CastOrigin::Hand => {}
            CastOrigin::Exile => next.events.push(Event::PlayedFromExile(card, controller)),
            CastOrigin::LibraryTop => next
                .events
                .push(Event::CastFromLibraryTop(card, controller)),
            CastOrigin::AdventureExile => next
                .events
                .push(Event::CastFromAdventureExile(card, controller)),
            CastOrigin::Command => next
                .events
                .push(Event::CastFromCommandZone(card, controller)),
        }
        next.put_permanent_spell_on_stack(card, controller, Some(u16::from(x)))?;
        if uncounterable {
            next.mark_spell_uncounterable(card)?;
        }
        *self = next;
        Ok(())
    }

    /// Cast a registered instant or sorcery like `cast_spell_with_x` (mode, targets, and X
    /// announced on cast), but paying its whole cost (every `{X}` as `{x}` generic, after
    /// reductions; CR 601.2f-h) from `controller`'s pool, less what `convoke` taps pay
    /// (`pay_spell_cost`). Choosing X and the convoke taps is the caller's policy. Failure
    /// leaves the state unchanged.
    pub fn cast_spell_paying_mana(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
        x: Option<u8>,
        convoke: &[ConvokeTap],
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        let cost =
            self.spell_casting_cost(spell, controller, &game::CostReductionChoice::Maximum, x)?;
        let mut next = self.clone();
        let uncounterable = next.pay_spell_cost(spell, controller, &cost, convoke)?;
        next.cast_spell_with_x(spell, controller, choice, x.map(u16::from))?;
        if uncounterable {
            next.mark_spell_uncounterable(spell)?;
        }
        *self = next;
        Ok(())
    }

    /// Pay a spell's mana cost `cost` (`casting_cost_with_x`, X already announced) for `card`
    /// (CR 601.2g-h): convoke first (CR 702.51a, XMage `ConvokeAbility`; only for a card with
    /// `Effect::Convoke`): each tapped creature pays for one generic mana (`color: None`) or one
    /// colored symbol of one of its colors (`object_colors`); the selection must be distinct
    /// untapped creatures `controller` controls (summoning sickness doesn't matter), each
    /// paying for a symbol still unpaid (`IllegalSelection` otherwise). A creature with a
    /// "becomes tapped" trigger fails closed (not modeled). The rest is paid from the pool
    /// (`plan_mana_payment`, `CannotPayMana`). The creatures are tapped in the shared game.
    fn pay_spell_cost(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        cost: &game::CastingCost,
        convoke: &[ConvokeTap],
    ) -> Result<bool, EngineError> {
        let mut symbols = cost.symbols.clone();
        if cost.additional_generic > 0 {
            symbols.push(ManaSymbol::Generic(
                u8::try_from(cost.additional_generic)
                    .map_err(|_| EngineError::ArithmeticOverflow)?,
            ));
        }
        symbols.retain(|symbol| *symbol != ManaSymbol::Generic(0));
        if symbols.contains(&ManaSymbol::X) {
            return Err(EngineError::UnsupportedCost);
        }
        let mut tapped = Vec::new();
        if !convoke.is_empty() {
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            if !crate::ir::has_convoke(definition) {
                return Err(EngineError::UnsupportedCost);
            }
            let mut seen = BTreeSet::new();
            let sources = self.registered_sources();
            for tap in convoke {
                if !seen.insert(tap.creature) {
                    return Err(EngineError::DuplicateSelection);
                }
                let creature = self
                    .registered_card_on_battlefield(tap.creature)
                    .ok_or(EngineError::IllegalSelection)?;
                let permanent = self
                    .permanents
                    .get(&tap.creature)
                    .ok_or(EngineError::UnknownPermanent)?;
                let characteristics = self.characteristics_for(&sources, tap.creature)?;
                if permanent.controller != controller
                    || permanent.tapped
                    || !characteristics.card_types.contains(&CardType::Creature)
                {
                    return Err(EngineError::IllegalSelection);
                }
                if self.definitions.get(&creature).is_some_and(|definition| {
                    definition.abilities.iter().any(|ability| {
                        ability
                            .trigger
                            .as_ref()
                            .is_some_and(|trigger| trigger.event == TriggerEvent::PermanentTapped)
                    })
                }) {
                    return Err(EngineError::UnsupportedCost);
                }
                match tap.color {
                    Some(color) => {
                        if !self.object_colors(tap.creature).contains(&color) {
                            return Err(EngineError::IllegalSelection);
                        }
                        let symbol = color_symbol(color);
                        let index = symbols
                            .iter()
                            .position(|paid| *paid == symbol)
                            .ok_or(EngineError::IllegalSelection)?;
                        symbols.remove(index);
                    }
                    None => {
                        let index = symbols
                            .iter()
                            .position(
                                |paid| matches!(paid, ManaSymbol::Generic(amount) if *amount > 0),
                            )
                            .ok_or(EngineError::IllegalSelection)?;
                        if let ManaSymbol::Generic(amount) = &mut symbols[index] {
                            *amount -= 1;
                            if *amount == 0 {
                                symbols.remove(index);
                            }
                        }
                    }
                }
                tapped.push((creature, tap.creature));
            }
        }
        let payment = self.plan_spell_payment(controller, card, &symbols)?;
        let uncounterable = self.spend_spell_payment(controller, payment)?;
        for (creature, id) in tapped {
            self.game.tap(creature).map_err(EngineError::Game)?;
            if let Some(permanent) = self.permanents.get_mut(&id) {
                permanent.tapped = true;
            }
            self.events.push(Event::PermanentTapped(id));
            self.events.push(Event::ConvokeTapped(card, id));
        }
        Ok(uncounterable)
    }

    /// The total cost `controller` would pay to cast `card` now (after every reduction, with
    /// commander tax and additional generic costs), `x` for `{X}`; read only, for a caller's
    /// mana planning. Casting recomputes it.
    pub fn casting_cost_for(
        &self,
        card: CardInstanceId,
        controller: PlayerId,
        x: Option<u8>,
    ) -> Result<game::CastingCost, EngineError> {
        self.spell_casting_cost(card, controller, &game::CostReductionChoice::Maximum, x)
    }

    /// The cost to cast `card` (`game::casting_cost_with_x`), then any self cost reduction read
    /// from the engine's characteristics: The Great Henge's
    /// `Effect::ReduceSourceSpellCostByGreatestControlledPower` reduces the generic part (the
    /// printed generic symbols, then any additional generic such as commander tax) by the
    /// greatest current power among creatures `controller` controls (0 if none or negative).
    fn spell_casting_cost(
        &self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: &game::CostReductionChoice,
        x: Option<u8>,
    ) -> Result<game::CastingCost, EngineError> {
        let mut cost = self
            .game
            .casting_cost_with_x(
                card,
                game::PlayerId::new(controller as u32),
                &self.definitions,
                choice,
                x,
            )
            .map_err(EngineError::Game)?;
        let reduces = self.definitions.get(&card).is_some_and(|definition| {
            definition.abilities.iter().any(|ability| {
                ability
                    .effects
                    .contains(&Effect::ReduceSourceSpellCostByGreatestControlledPower)
            })
        });
        if !reduces {
            return Ok(cost);
        }
        let sources = self.registered_sources();
        let mut greatest: i32 = 0;
        for (permanent_id, permanent) in &self.permanents {
            if permanent.controller != controller
                || self
                    .registered_card_for(*permanent_id)
                    .is_some_and(|card| self.game.zone_of(card) != Ok(game::Zone::Battlefield))
            {
                continue;
            }
            let characteristics = self.characteristics_for(&sources, *permanent_id)?;
            if characteristics.card_types.contains(&CardType::Creature) {
                greatest = greatest.max(characteristics.power);
            }
        }
        let mut remaining = u32::try_from(greatest).map_err(|_| EngineError::ArithmeticOverflow)?;
        for symbol in &mut cost.symbols {
            if let ManaSymbol::Generic(amount) = symbol {
                let reduced = remaining.min(u32::from(*amount));
                *amount -= u8::try_from(reduced).map_err(|_| EngineError::ArithmeticOverflow)?;
                remaining -= reduced;
            }
        }
        let reduced = remaining.min(cost.additional_generic);
        cost.additional_generic -= reduced;
        Ok(cost)
    }

    fn put_permanent_spell_on_stack(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        x_value: Option<u16>,
    ) -> Result<(), EngineError> {
        self.require_cast_permitted(controller)?;
        let instance = self.game.card(card).map_err(EngineError::Game)?;
        if instance.commander
            && self.game.zone_of(card).map_err(EngineError::Game)?
                == game::Zone::Command(instance.owner)
        {
            // Counts the cast for the commander tax (CR 903.8).
            self.game
                .cast_commander(card, game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?;
        } else {
            self.game
                .move_card(card, game::Zone::Stack)
                .map_err(EngineError::Game)?;
        }
        self.game
            .object_mut(card)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        self.stack.push(StackObject {
            controller,
            source_id: 1,
            effects: vec![],
            spell_card: Some(card),
            targets: Vec::new(),
            target_specs: Vec::new(),
            intervening_if: None,
            source_colors: Vec::new(),
            x_value,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        self.events.push(Event::SpellPutOnStack(card, controller));
        self.queue_spell_cast_triggers(card, controller)?;
        if let Some(x) = x_value {
            self.events.push(Event::XAnnounced(card, x));
        }
        self.sync_zone_counts()
    }

    /// Put a registered spell on the stack; search choices are made only on resolution.
    pub fn cast_spell(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?;
        if !card
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
        {
            return Err(EngineError::NotSpell);
        }
        self.reject_spell_from_exile(spell, controller)?;
        if self.game.zone_of(spell).map_err(EngineError::Game)?
            != game::Zone::Hand(self.game.card(spell).map_err(EngineError::Game)?.owner)
        {
            return Err(EngineError::IllegalSelection);
        }
        let abilities: Vec<_> = card
            .abilities
            .iter()
            .filter(|ability| ability.kind == AbilityKind::Spell)
            .collect();
        if abilities.is_empty() {
            return Err(EngineError::UnknownAbility);
        }
        if abilities
            .iter()
            .any(|ability| matches!(ability.cost, Cost::SacrificeTarget { .. }))
        {
            return Err(EngineError::MissingSacrificeChoice);
        }
        if abilities.iter().any(|ability| !ability.targets.is_empty()) {
            return Err(EngineError::MissingTarget);
        }
        // X is announced as the spell is cast (`cast_spell_with_x`).
        if card.mana_cost.contains(&ManaSymbol::X) {
            return Err(EngineError::MissingXChoice);
        }
        // A modal spell's mode is chosen as it is cast (`cast_spell_with_choice`).
        if abilities.iter().any(|ability| {
            ability
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::Modal { .. }))
        }) {
            return Err(EngineError::MissingModeChoice);
        }
        let effects = abilities
            .iter()
            .flat_map(|ability| ability.effects.clone())
            .collect();
        self.game
            .move_card(spell, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        self.game
            .object_mut(spell)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        self.stack.push(StackObject {
            controller,
            source_id: 1,
            effects,
            spell_card: Some(spell),
            targets: Vec::new(),
            target_specs: Vec::new(),
            intervening_if: None,
            source_colors: Vec::new(),
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        self.events.push(Event::SpellPutOnStack(spell, controller));
        self.queue_spell_cast_triggers(spell, controller)?;
        self.sync_zone_counts()?;
        Ok(())
    }

    /// Cast a registered instant or sorcery from its owner's hand with its mode and targets
    /// chosen as it is put on the stack (CR 601.2b-c). The card must have exactly one spell
    /// ability. A modal spell (single `Effect::Modal`) needs a valid `choice.mode` and that
    /// mode's targets; any other spell needs mode 0 and its ability's targets. Targets are
    /// validated like activated abilities' (count, filter, zone, hexproof/shroud) plus
    /// protection from the spell's colors (from its mana cost). Only the chosen mode's
    /// effects, targets, and target specifications go on the stack; resolution rechecks the
    /// targets and the spell does nothing if they are all illegal (CR 608.2b). Mana costs are
    /// not paid here (this interpreter casts spells for free, like `cast_spell`). Failure
    /// leaves the state unchanged.
    pub fn cast_spell_with_choice(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
    ) -> Result<(), EngineError> {
        self.cast_spell_with_x(spell, controller, choice, None)
    }

    /// `cast_spell_with_choice` that also announces X (CR 601.2b). A spell with `{X}` in its
    /// mana cost needs `Some(x)` (`MissingXChoice` otherwise); any other spell needs `None`
    /// (`UnexpectedXChoice`). X is stored on the stack object for its effects to read; it is
    /// not paid (this interpreter casts spells for free).
    pub fn cast_spell_with_x(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
        x: Option<u16>,
    ) -> Result<(), EngineError> {
        self.cast_spell_with_x_and_sacrifice(spell, controller, choice, x, false)
    }

    /// `cast_spell_with_x`; `sacrifice_paid_by_caller` is set only by
    /// `cast_spell_sacrificing`, which pays the spell's additional sacrifice cost itself.
    fn cast_spell_with_x_and_sacrifice(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
        x: Option<u16>,
        sacrifice_paid_by_caller: bool,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        // Wild Growth's Aura spell targets the land it will enchant (CR 303.4a).
        if !card
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
            && !crate::ir::is_wild_growth_card(&card)
            && !crate::ir::is_utopia_sprawl_card(&card)
        {
            return Err(EngineError::NotSpell);
        }
        // Jeska's Will targets an opponent player and may choose both modes: `cast_jeskas_will`.
        if card
            .abilities
            .iter()
            .any(crate::ir::is_jeskas_will_family_part)
        {
            return Err(EngineError::UnsupportedTarget);
        }
        self.reject_spell_from_exile(spell, controller)?;
        if self.game.zone_of(spell).map_err(EngineError::Game)?
            != game::Zone::Hand(self.game.card(spell).map_err(EngineError::Game)?.owner)
        {
            return Err(EngineError::IllegalSelection);
        }
        let abilities: Vec<_> = card
            .abilities
            .iter()
            .filter(|ability| ability.kind == AbilityKind::Spell)
            .collect();
        // Vandalblast is cast normally with its first spell ability; its overload is cast
        // with `cast_spell_overloaded`.
        let ability = match abilities.as_slice() {
            [ability] => *ability,
            [ability, _] if crate::ir::is_vandalblast_card(&card) => *ability,
            _ => return Err(EngineError::UnknownAbility),
        };
        // An additional sacrifice cost (Crop Rotation) is paid only by `cast_spell_sacrificing`.
        if matches!(ability.cost, Cost::SacrificeTarget { .. }) && !sacrifice_paid_by_caller {
            return Err(EngineError::MissingSacrificeChoice);
        }
        match (card.mana_cost.contains(&ManaSymbol::X), x) {
            (true, None) => return Err(EngineError::MissingXChoice),
            (false, Some(_)) => return Err(EngineError::UnexpectedXChoice),
            _ => {}
        }
        let (effects, specs, mode) = match ability.effects.as_slice() {
            [Effect::Modal { modes }] => {
                let mode = modes
                    .get(choice.mode)
                    .ok_or(EngineError::IllegalSelection)?;
                (
                    mode.effects.clone(),
                    mode.targets.clone(),
                    Some(choice.mode),
                )
            }
            _ if choice.mode != 0 => return Err(EngineError::IllegalSelection),
            effects => (effects.to_vec(), ability.targets.clone(), None),
        };
        if specs.is_empty() {
            if !choice.targets.is_empty() {
                return Err(EngineError::WrongSelectionCount);
            }
        } else {
            // "Up to N" targets (minimum 0, Force of Vigor) may be cast with no target.
            if choice.targets.is_empty() && specs.iter().any(|spec| spec.minimum > 0) {
                return Err(EngineError::MissingTarget);
            }
            self.validate_targets(&specs, controller, &choice.targets)?;
            self.validate_stack_object_targets(&effects, &specs, &choice.targets)?;
        }
        let source_colors = definition_colors(&card);
        self.validate_target_protection(&source_colors, &choice.targets)?;
        let mut next = self.clone();
        next.game
            .move_card(spell, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        next.game
            .object_mut(spell)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        let source_id = next.legacy_object_id(spell)?;
        next.stack.push(StackObject {
            controller,
            source_id,
            effects,
            spell_card: Some(spell),
            targets: choice.targets,
            target_specs: specs,
            intervening_if: None,
            source_colors,
            x_value: x,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        next.events.push(Event::SpellPutOnStack(spell, controller));
        next.queue_ward_triggers(next.stack.len() - 1)?;
        next.queue_spell_cast_triggers(spell, controller)?;
        if let Some(mode) = mode {
            next.events.push(Event::SpellModeChosen(spell, mode));
        }
        if let Some(x) = x {
            next.events.push(Event::XAnnounced(spell, x));
        }
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Cast an instant or sorcery whose spell ability carries an additional "sacrifice a
    /// <filter>" cost (XMage `getSpellAbility().addCost(new SacrificeTargetCost(filter))`,
    /// Crop Rotation), choosing `sacrifice` as the cost is paid (CR 601.2h): it must be a
    /// permanent `controller` controls that matches the filter and may be sacrificed
    /// (`IllegalSelection` otherwise). The spell is put on the stack exactly as
    /// `cast_spell_with_x` would (mode, targets, cast triggers), then the permanent is
    /// sacrificed: it goes to its owner's graveyard and its dies triggers are queued (CR
    /// 700.4). A spell without that cost is `UnexpectedSacrificeChoice`. Mana costs are not paid
    /// here. Failure leaves the state unchanged.
    pub fn cast_spell_sacrificing(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
        sacrifice: ObjectId,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        let cost = match card
            .abilities
            .iter()
            .filter(|ability| ability.kind == AbilityKind::Spell)
            .collect::<Vec<_>>()
            .as_slice()
        {
            [ability] if matches!(ability.cost, Cost::SacrificeTarget { .. }) => {
                ability.cost.clone()
            }
            _ => return Err(EngineError::UnexpectedSacrificeChoice),
        };
        let Cost::SacrificeTarget { filter } = &cost else {
            unreachable!("matched above");
        };
        let permanent = self
            .permanents
            .get(&sacrifice)
            .ok_or(EngineError::UnknownPermanent)?;
        if permanent.controller != controller
            || !matches_filter(permanent, controller, filter)
            || self.sacrifice_prohibited(sacrifice)
        {
            return Err(EngineError::IllegalSelection);
        }
        let mut next = self.clone();
        next.cast_spell_with_x_and_sacrifice(spell, controller, choice, None, true)?;
        let source_id = next.legacy_object_id(spell)?;
        next.pay_non_mana_cost(&cost, controller, source_id, &[sacrifice])?;
        next.events
            .push(Event::SacrificedForSpell(spell, sacrifice));
        next.sync_zone_counts()?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    /// Cast Jeska's Will (`ir::is_jeskas_will_card`) from its owner's hand with its modes
    /// chosen as it is put on the stack (CR 601.2b, 700.2). Exactly one mode, or both when
    /// `controller` controls a commander as the spell is cast (XMage `setMoreCondition(2,
    /// ControlACommanderCondition.instance)`; `BothModesUnavailable` otherwise); no mode is
    /// `MissingModeChoice`. The first mode's target is an opponent player: `choice.opponent`
    /// must be another player still in the game (`IllegalSelection`; out of range
    /// `UnknownPlayer`). Only the chosen modes' effects go on the stack, in printed order.
    /// Mana costs are not paid here (this interpreter casts spells for free). Failure leaves
    /// the state unchanged.
    /// Cast Jeska's Will like `cast_jeskas_will`, paying its whole cost (after reductions)
    /// from `controller`'s pool first (`pay_spell_cost`, no convoke; CR 601.2f-h). Failure
    /// leaves the state unchanged.
    pub fn cast_jeskas_will_paying_mana(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: JeskasWillChoice,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        let cost =
            self.spell_casting_cost(spell, controller, &game::CostReductionChoice::Maximum, None)?;
        let mut next = self.clone();
        next.pay_spell_cost(spell, controller, &cost, &[])?;
        next.cast_jeskas_will(spell, controller, choice)?;
        *self = next;
        Ok(())
    }

    pub fn cast_jeskas_will(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: JeskasWillChoice,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        // The card's single spell ability is a two-mode `Modal` whose first mode targets an
        // opponent player (the effects themselves are read from the modes, so a mutated
        // definition behaves as defined; `CardDefinition::validate` admits only the exact card).
        if !matches!(
            card.abilities.as_slice(),
            [Ability { kind: AbilityKind::Spell, targets, effects, .. }]
                if targets.is_empty()
                    && matches!(
                        effects.as_slice(),
                        [Effect::Modal { modes }]
                            if modes.len() == 2
                                && modes[0].targets == [crate::ir::opponent_player_target()]
                                && modes[1].targets.is_empty()
                    )
        ) || !card.card_types.contains(&CardType::Sorcery)
        {
            return Err(EngineError::UnknownAbility);
        }
        self.reject_spell_from_exile(spell, controller)?;
        if self.game.zone_of(spell).map_err(EngineError::Game)?
            != game::Zone::Hand(self.game.card(spell).map_err(EngineError::Game)?.owner)
        {
            return Err(EngineError::IllegalSelection);
        }
        let [Effect::Modal { modes }] = card.abilities[0].effects.as_slice() else {
            return Err(EngineError::UnknownAbility);
        };
        if choice.opponent.is_none() && !choice.exile {
            return Err(EngineError::MissingModeChoice);
        }
        if choice.opponent.is_some()
            && choice.exile
            && !self
                .alternative_cost_condition_holds(&Condition::CommanderControlled, controller)?
        {
            return Err(EngineError::BothModesUnavailable);
        }
        if let Some(opponent) = choice.opponent {
            if opponent >= self.players.len() {
                return Err(EngineError::UnknownPlayer);
            }
            // A player with protection from everything can't be targeted (CR 702.16b).
            if opponent == controller
                || self.protected_players.contains(&opponent)
                || self
                    .game
                    .player(game::PlayerId::new(opponent as u32))
                    .map_err(EngineError::Game)?
                    .eliminated
            {
                return Err(EngineError::IllegalSelection);
            }
        }
        let mut effects = Vec::new();
        let mut chosen = Vec::new();
        for (index, selected) in [choice.opponent.is_some(), choice.exile]
            .into_iter()
            .enumerate()
        {
            if selected {
                effects.extend(modes[index].effects.clone());
                chosen.push(index);
            }
        }
        let mut next = self.clone();
        next.game
            .move_card(spell, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        next.game
            .object_mut(spell)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        let source_id = next.legacy_object_id(spell)?;
        next.stack.push(StackObject {
            controller,
            source_id,
            effects,
            spell_card: Some(spell),
            targets: Vec::new(),
            target_specs: Vec::new(),
            intervening_if: None,
            source_colors: definition_colors(&card),
            x_value: None,
            reference: None,
            target_player: choice.opponent,
            cant_be_countered: false,
        });
        next.events.push(Event::SpellPutOnStack(spell, controller));
        if let Some(opponent) = choice.opponent {
            next.events
                .push(Event::SpellTargetedPlayer(spell, opponent));
        }
        next.queue_spell_cast_triggers(spell, controller)?;
        for mode in chosen {
            next.events.push(Event::SpellModeChosen(spell, mode));
        }
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Resolve a Jeska's Will stack object in the chosen modes' printed order. The first
    /// mode's target opponent is rechecked (CR 608.2b): one that left the game is illegal; if
    /// that was the only mode the spell does nothing (`AbilityFizzled`), otherwise the other
    /// mode still resolves. A legal opponent with cards in hand gives the controller one {R}
    /// per card (an empty hand adds nothing, like XMage's `apply` returning false); the second
    /// mode exiles the top three cards with permission to play them this turn.
    fn resolve_jeskas_will(&mut self, object: &StackObject) -> Result<(), EngineError> {
        if !object.targets.is_empty() || !object.target_specs.is_empty() {
            return Err(EngineError::UnsupportedTarget);
        }
        let controller = object.controller;
        let mut legal_target = false;
        let mut resolved_any = false;
        for effect in &object.effects {
            match effect {
                Effect::AddManaForEachCardInTargetOpponentHand { mana } => {
                    let opponent = object.target_player.ok_or(EngineError::MissingTarget)?;
                    let still_legal = opponent < self.players.len()
                        && opponent != controller
                        && !self.protected_players.contains(&opponent)
                        && !self
                            .game
                            .player(game::PlayerId::new(opponent as u32))
                            .map_err(EngineError::Game)?
                            .eliminated;
                    if !still_legal {
                        continue;
                    }
                    legal_target = true;
                    resolved_any = true;
                    let count = self
                        .game
                        .cards_in(game::Zone::Hand(game::PlayerId::new(opponent as u32)))
                        .len();
                    if count == 0 {
                        continue;
                    }
                    let amount =
                        u8::try_from(count).map_err(|_| EngineError::ArithmeticOverflow)?;
                    let color = ColoredMana::try_from(*mana)?;
                    let before = self.players.clone();
                    let pool = self.players[controller].mana.entry(color).or_default();
                    *pool = pool
                        .checked_add(amount)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                    self.events
                        .push(Event::ManaAdded(controller, color, amount));
                    self.sync_player_resources(&before)?;
                }
                Effect::ExileTopMayPlayThisTurn { count } => {
                    resolved_any = true;
                    self.exile_top_cards_with_play_permission(controller, *count)?;
                }
                _ => return Err(EngineError::UnsupportedTarget),
            }
        }
        if !resolved_any && !legal_target {
            self.events.push(Event::AbilityFizzled);
        }
        Ok(())
    }

    /// Cast a registered spell from its owner's hand for its overload cost (CR 702.96a, XMage
    /// `OverloadAbility`, an alternative cost): the card must be exactly Vandalblast's shape
    /// (`ir::is_vandalblast_card`). Unlike every other spell this interpreter casts, the
    /// alternative mana cost is paid from the caster's pool (colored symbols first, then
    /// generic, never restricted Powerstone mana, which can't pay for a nonartifact spell);
    /// `CannotPayMana` leaves the state unchanged. The spell has no targets (CR 702.96b) and
    /// goes on the stack with the overload ability's effects (`Effect::DestroyEach`).
    pub fn cast_spell_overloaded(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        if !crate::ir::is_vandalblast_card(&card) {
            return Err(EngineError::UnknownAbility);
        }
        self.reject_spell_from_exile(spell, controller)?;
        if self.game.zone_of(spell).map_err(EngineError::Game)?
            != game::Zone::Hand(self.game.card(spell).map_err(EngineError::Game)?.owner)
        {
            return Err(EngineError::IllegalSelection);
        }
        let overload = &card.abilities[1];
        let Cost::Mana(symbols) = &overload.cost else {
            return Err(EngineError::UnsupportedCost);
        };
        let player = &self.players[controller];
        let plan = plan_mana_payment(&player.mana, symbols).ok_or(EngineError::CannotPayMana)?;
        let mut next = self.clone();
        let resources_before = next.players.clone();
        let pool = &mut next.players[controller].mana;
        for (color, amount) in plan {
            let available = pool.get_mut(&color).ok_or(EngineError::CannotPayMana)?;
            *available = available
                .checked_sub(amount)
                .ok_or(EngineError::CannotPayMana)?;
            if *available == 0 {
                pool.remove(&color);
            }
        }
        next.sync_player_resources(&resources_before)?;
        next.game
            .move_card(spell, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        next.game
            .object_mut(spell)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        let source_id = next.legacy_object_id(spell)?;
        next.stack.push(StackObject {
            controller,
            source_id,
            effects: overload.effects.clone(),
            spell_card: Some(spell),
            targets: Vec::new(),
            target_specs: Vec::new(),
            intervening_if: None,
            source_colors: definition_colors(&card),
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        next.events.push(Event::SpellPutOnStack(spell, controller));
        next.queue_spell_cast_triggers(spell, controller)?;
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Cast a registered instant from its owner's hand for its alternative cost (CR 118.9,
    /// XMage `AlternativeCostSourceAbility`): the card's single costless static
    /// `Effect::AlternativeCost` must have its condition hold for `controller` as the spell is
    /// cast (`CommanderControlled`: `controller` controls a commander on the battlefield, any
    /// player's, like XMage's `ControlACommanderCondition`; `YourTurn` and its negation: the
    /// active player), otherwise `AlternativeCostUnavailable`. The cost is then paid:
    ///
    /// - `WithoutPayingManaCost` (Deflecting Swat): nothing; `exiled` must be `None`;
    /// - `ExileCardFromHand { color }` (Force of Vigor): `exiled` must be another card (never
    ///   the spell itself, which is already on the stack, CR 601.2a) in `controller`'s hand,
    ///   owned by them (XMage `FilterOwnedCard`), whose colors (from its mana cost) include
    ///   `color`; it is exiled after the mode and targets are chosen (CR 601.2h).
    ///
    /// Any invalid payment is `InvalidAlternativeCostPayment`. Mode and targets are chosen and
    /// validated exactly as by `cast_spell_with_choice` (this interpreter never pays mana for
    /// instants, so the alternative cost's observable differences are its condition and the
    /// exiled card). Failure leaves the state unchanged.
    pub fn cast_spell_with_alternative_cost(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
        choice: ModeChoice,
        exiled: Option<CardInstanceId>,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_cast_permitted(controller)?;
        let card = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?;
        let alternatives: Vec<_> = card
            .abilities
            .iter()
            .filter_map(|ability| match ability.effects.as_slice() {
                [Effect::AlternativeCost { condition, cost }]
                    if ability.kind == AbilityKind::Static
                        && ability.cost == Cost::None
                        && ability.trigger.is_none()
                        && ability.activation_condition.is_none()
                        && ability.targets.is_empty() =>
                {
                    Some((condition.clone(), cost.clone()))
                }
                _ => None,
            })
            .collect();
        let [(condition, cost)] = alternatives.as_slice() else {
            return Err(EngineError::AlternativeCostUnavailable);
        };
        if !self.alternative_cost_condition_holds(condition, controller)? {
            return Err(EngineError::AlternativeCostUnavailable);
        }
        let exile = match (cost, exiled) {
            (crate::ir::AlternativeSpellCost::WithoutPayingManaCost, None) => None,
            (crate::ir::AlternativeSpellCost::ExileCardFromHand { color }, Some(exiled)) => {
                let player = game::PlayerId::new(controller as u32);
                let definition = self
                    .definitions
                    .get(&exiled)
                    .ok_or(EngineError::InvalidAlternativeCostPayment)?;
                if exiled == spell
                    || self.game.zone_of(exiled).map_err(EngineError::Game)?
                        != game::Zone::Hand(player)
                    || self.game.card(exiled).map_err(EngineError::Game)?.owner != player
                    || !definition_colors(definition).contains(color)
                {
                    return Err(EngineError::InvalidAlternativeCostPayment);
                }
                Some(exiled)
            }
            _ => return Err(EngineError::InvalidAlternativeCostPayment),
        };
        let mut next = self.clone();
        next.cast_spell_with_choice(spell, controller, choice)?;
        next.events
            .push(Event::CastWithAlternativeCost(spell, controller));
        if let Some(exiled) = exile {
            next.game
                .move_card(exiled, game::Zone::Exile)
                .map_err(EngineError::Game)?;
            next.events
                .push(Event::CardExiledFromHandAsCost(controller, exiled));
            next.sync_zone_counts()?;
        }
        *self = next;
        Ok(())
    }

    /// An alternative cost's condition for `controller` now. Only the conditions of the
    /// modeled alternative costs are supported; anything else fails closed.
    fn alternative_cost_condition_holds(
        &self,
        condition: &Condition,
        controller: PlayerId,
    ) -> Result<bool, EngineError> {
        match condition {
            Condition::CommanderControlled => {
                let player = game::PlayerId::new(controller as u32);
                for card in self.game.cards_in(game::Zone::Battlefield) {
                    if self.game.card(*card).map_err(EngineError::Game)?.commander
                        && self
                            .game
                            .object(*card)
                            .map_err(EngineError::Game)?
                            .controller
                            == player
                    {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Condition::YourTurn => Ok(self.active_player == controller),
            Condition::Not(inner) => Ok(!self.alternative_cost_condition_holds(inner, controller)?),
            _ => Err(EngineError::UnsupportedCondition),
        }
    }

    /// The stack index of the spell whose card's current object has legacy id `id` (spells
    /// are the only stack objects with an id; abilities on the stack can't be targeted here).
    fn stack_spell_index(&self, id: ObjectId) -> Option<usize> {
        self.stack.iter().position(|object| {
            object.spell_card.is_some_and(|card| {
                self.game.zone_of(card) == Ok(game::Zone::Stack)
                    && self.legacy_object_id(card) == Ok(id)
            })
        })
    }

    /// Extra checks for stack-object targets (`TargetSpec` with `Zone::Stack`): each must be a
    /// spell on the stack (abilities have no target id; targeting them fails closed), and the
    /// target of Untimely Malfunction's "change the target of target spell or ability with a
    /// single target" must have exactly one target (XMage `NumberOfTargetsPredicate(1)`, checked
    /// when cast and on resolution).
    fn validate_stack_object_targets(
        &self,
        effects: &[Effect],
        specs: &[TargetSpec],
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        if !specs.iter().any(|spec| spec.zones.contains(&Zone::Stack)) {
            return Ok(());
        }
        if specs.len() != 1 || specs[0].zones != [Zone::Stack] {
            return Err(EngineError::UnsupportedTarget);
        }
        for id in targets {
            let index = self
                .stack_spell_index(*id)
                .ok_or(EngineError::IllegalSelection)?;
            if effects == [Effect::ChangeTargetOfTargetSingleTargetStackObject]
                && self.stack[index].targets.len() != 1
            {
                return Err(EngineError::IllegalSelection);
            }
        }
        Ok(())
    }

    /// Resolve the top object, a Deflecting Swat ("You may choose new targets for target spell
    /// or ability", CR 115.7d) or Untimely Malfunction ("Change the target of target spell or
    /// ability with a single target", CR 115.7a), with `choice`: one answer per target of the
    /// targeted spell, in its flattened target order (`None` keeps that target, `Some(id)`
    /// changes it to `id`). If the targeted spell left the stack or no longer has exactly one
    /// target (Untimely Malfunction), the object does nothing (CR 608.2b) and `choice` is not
    /// asked for. Otherwise, with the targeted spell's controller's perspective for legality
    /// (hexproof, filters, protection from its colors), as XMage's `chooseNewTargets` does:
    ///
    /// - choose new targets: each new target must be a legal target for that spell that is
    ///   none of its original targets and no other final target (otherwise
    ///   `IllegalSelection`); any number may stay;
    /// - change the target: if another legal target exists the answer must be one of them
    ///   (the change is mandatory), otherwise the target stays and the answer must be `None`.
    ///
    /// The changed targets are stored on the stack object (`Event::StackTargetsChanged` when
    /// they differ); the retargeted spell later resolves against them. No "becomes the target"
    /// event happens (XMage changes targets without TARGETED events, so ward does not trigger).
    /// Unmodeled shapes fail closed with `UnsupportedRetarget`. Failure leaves the state
    /// unchanged.
    pub fn resolve_top_with_retarget_choice(
        &mut self,
        choice: Vec<Option<ObjectId>>,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        let forced = match object.effects.as_slice() {
            [Effect::ChooseNewTargetsForTargetStackObject] => false,
            [Effect::ChangeTargetOfTargetSingleTargetStackObject] => true,
            _ => return Err(EngineError::UnexpectedRetargetChoice),
        };
        let mut next = self.clone();
        next.stack.pop();
        next.resolve_retarget(&object, forced, &choice)?;
        next.finish_spell(object.spell_card)?;
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    fn resolve_retarget(
        &mut self,
        object: &StackObject,
        forced: bool,
        choice: &[Option<ObjectId>],
    ) -> Result<(), EngineError> {
        if object.spell_card.is_none()
            || object.targets.len() != 1
            || object.target_specs.len() != 1
            || object.target_specs[0].zones != [Zone::Stack]
        {
            return Err(EngineError::UnsupportedRetarget);
        }
        // Target legality on resolution (CR 608.2b): still a spell on the stack, matching the
        // spec, and (change the target) still with exactly one target.
        let legal = self
            .validate_targets(&object.target_specs, object.controller, &object.targets)
            .is_ok()
            && self
                .validate_stack_object_targets(
                    &object.effects,
                    &object.target_specs,
                    &object.targets,
                )
                .is_ok();
        let Some(index) = self.stack_spell_index(object.targets[0]).filter(|_| legal) else {
            self.events.push(Event::AbilityFizzled);
            return Ok(());
        };
        let targeted = self.stack[index].clone();
        if choice.len() != targeted.targets.len() {
            return Err(EngineError::WrongSelectionCount);
        }
        if targeted.targets.is_empty() {
            return Ok(());
        }
        let [spec] = targeted.target_specs.as_slice() else {
            return Err(EngineError::UnsupportedRetarget);
        };
        // A pending ward trigger refers to the targeting object as it was put on the stack;
        // changing its targets would orphan that reference.
        let warded = self.stack.iter().any(|other| {
            matches!(
                other.reference.as_deref(),
                Some(StackReference::Targeting { index: referenced, .. }) if *referenced == index
            )
        });
        if spec.zones != [Zone::Battlefield] || warded {
            return Err(EngineError::UnsupportedRetarget);
        }
        let legal_new = |state: &Self, id: ObjectId| {
            state.permanents.contains_key(&id)
                && state.validate_target(spec, targeted.controller, id).is_ok()
                && state
                    .validate_target_protection(&targeted.source_colors, &[id])
                    .is_ok()
        };
        let mut new_targets = targeted.targets.clone();
        if forced {
            let old = targeted.targets[0];
            if !legal_new(self, old) {
                return Err(EngineError::UnsupportedRetarget);
            }
            let candidates: Vec<ObjectId> = self
                .permanents
                .keys()
                .copied()
                .filter(|id| *id != old && legal_new(self, *id))
                .collect();
            match (candidates.is_empty(), choice) {
                (true, [None]) => {}
                (false, [Some(new)]) if candidates.contains(new) => new_targets[0] = *new,
                _ => return Err(EngineError::IllegalSelection),
            }
        } else {
            for (slot, answer) in choice.iter().enumerate() {
                let Some(new) = answer else {
                    continue;
                };
                if targeted.targets.contains(new) || !legal_new(self, *new) {
                    return Err(EngineError::IllegalSelection);
                }
                new_targets[slot] = *new;
            }
            let mut distinct = new_targets.clone();
            distinct.sort_unstable();
            distinct.dedup();
            if distinct.len() != new_targets.len() {
                return Err(EngineError::DuplicateSelection);
            }
        }
        if new_targets != targeted.targets {
            let spell = targeted
                .spell_card
                .ok_or(EngineError::UnsupportedRetarget)?;
            self.stack[index].targets = new_targets.clone();
            self.events
                .push(Event::StackTargetsChanged(spell, new_targets));
        }
        Ok(())
    }

    /// Whether a spell object resolves target by target: Force of Vigor's "destroy up to two
    /// target artifacts and/or enchantments" (a single `DestroyTarget` spec that allows zero or
    /// several targets) and Untimely Malfunction's "one or two target creatures can't block
    /// this turn".
    fn resolves_each_legal_target(object: &StackObject) -> bool {
        object.spell_card.is_some()
            && match (object.effects.as_slice(), object.target_specs.as_slice()) {
                ([Effect::CantBlockTargetThisTurn], [_]) => true,
                ([Effect::PhaseOutTarget], [_]) => true,
                ([Effect::DestroyTarget], [spec]) => spec.minimum == 0 || spec.maximum > 1,
                _ => false,
            }
    }

    /// Resolve a `resolves_each_legal_target` spell (CR 608.2b): with no target chosen ("up
    /// to"), it resolves and does nothing; otherwise each target is rechecked on its own
    /// (filter, zone, hexproof, protection from the spell's colors), the spell does nothing if
    /// all are illegal, and the effect applies to each still-legal target in target order:
    /// `DestroyTarget` through the shared destroy path (indestructible survives; a commander
    /// fails closed), `CantBlockTargetThisTurn` marking the creature's current object (ends in
    /// cleanup or when it leaves the battlefield).
    fn resolve_each_legal_target(&mut self, object: &StackObject) -> Result<(), EngineError> {
        let [spec] = object.target_specs.as_slice() else {
            return Err(EngineError::UnsupportedTarget);
        };
        if object.targets.is_empty() {
            if spec.minimum > 0 {
                return Err(EngineError::MissingTarget);
            }
            return Ok(());
        }
        let legal: Vec<ObjectId> = object
            .targets
            .iter()
            .copied()
            .filter(|id| {
                self.validate_target(spec, object.controller, *id).is_ok()
                    && self
                        .validate_target_protection(&object.source_colors, &[*id])
                        .is_ok()
            })
            .collect();
        if legal.is_empty() {
            self.events.push(Event::AbilityFizzled);
            return Ok(());
        }
        if object.effects == [Effect::PhaseOutTarget] {
            // "Any number of target nonland permanents you control phase out": every
            // still-legal target phases out at once (CR 702.26b).
            return self.phase_out_permanents(&legal);
        }
        for id in legal {
            match object.effects.as_slice() {
                [Effect::DestroyTarget] => self.apply_effects_inner(
                    object.controller,
                    object.source_id,
                    &[Effect::DestroyTarget],
                    &[id],
                    None,
                    LibrarySearchChoice::FirstLegal,
                    game::EntryChoice::FirstLegal,
                )?,
                [Effect::CantBlockTargetThisTurn] => {
                    let card = self
                        .registered_card_on_battlefield(id)
                        .ok_or(EngineError::UnsupportedTarget)?;
                    self.game
                        .object_mut(card)
                        .map_err(EngineError::Game)?
                        .cant_block_this_turn = true;
                    self.events.push(Event::CantBlockThisTurn(id));
                }
                _ => return Err(EngineError::UnsupportedTarget),
            }
        }
        Ok(())
    }

    /// Phase out the battlefield permanents `ids` at once (Clever Concealment, CR 702.26b-d,
    /// XMage `PhaseOutTargetEffect`): each is treated as though it does not exist until it
    /// phases in during its controller's next untap step (`GameState::phase_out`). Phasing out
    /// is not leaving the battlefield: nothing triggers, the object, its status, counters, and
    /// class level are kept. Fails closed (`UnsupportedPhasing`, nothing changes) on state not
    /// modeled across phasing: an attachment either way (indirect phasing, CR 702.26g), an
    /// attacking or blocking creature (removal from combat, CR 506.4), marked damage, or an
    /// until-end-of-turn / until-your-next-turn effect on it.
    fn phase_out_permanents(&mut self, ids: &[ObjectId]) -> Result<(), EngineError> {
        let mut cards = Vec::new();
        for id in ids {
            let card = self
                .registered_card_on_battlefield(*id)
                .ok_or(EngineError::UnsupportedTarget)?;
            let object = self.game.object(card).map_err(EngineError::Game)?;
            let game_object = self.game.card(card).map_err(EngineError::Game)?.object_id;
            let has_attachment = self
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .any(|other| {
                    self.game
                        .object(*other)
                        .is_ok_and(|other| other.attached_to == Some(game_object))
                });
            let legacy_duration = self
                .permanents
                .get(id)
                .is_some_and(|permanent| permanent.trample_until_turn.is_some());
            if object.attached_to.is_some()
                || has_attachment
                || self.attacking.contains(id)
                || self.blocking.contains(id)
                || object.marked_damage > 0
                || !object.granted_keywords.is_empty()
                || !object.keywords_until_next_turn_of.is_empty()
                || object.boost_until_end_of_turn.is_some()
                || object.crewed
                || object.cant_block_this_turn
                || legacy_duration
            {
                return Err(EngineError::UnsupportedPhasing);
            }
            cards.push(card);
        }
        if cards.is_empty() {
            return Ok(());
        }
        self.game.phase_out(&cards).map_err(EngineError::Game)?;
        self.events.push(Event::PermanentsPhasedOut(ids.to_vec()));
        self.sync_zone_counts()
    }

    /// Resolve the top object, a Tibalt's Trickery (`Effect::
    /// CounterTargetSpellMillRandomExileUntilMayCastFree`), with `choice`, in XMage's order
    /// (`TibaltsTrickeryEffect.apply`):
    ///
    /// 1. If the target spell is no longer a legal target (left the stack), the spell does
    ///    nothing (CR 608.2b): no counter, no mill, and `choice` is not consulted.
    /// 2. The target spell is countered (put into its owner's graveyard). A spell that can't
    ///    be countered stays on the stack (`Event::CounterPrevented`) and, as XMage ignores
    ///    `counter`'s result, everything else still happens.
    /// 3. `choice.random` (1, 2, or 3; `MissingRandomChoice` / `InvalidRandomChoice`
    ///    otherwise) cards are milled by the spell's controller (fewer if their library is
    ///    smaller).
    /// 4. They exile cards from the top of their library until they exile a nonland card whose
    ///    name differs from the countered spell's (or the library runs out).
    /// 5. If such a card was exiled, `choice.cast` must answer whether they cast it without
    ///    paying its mana cost (`MissingRandomChoice` if `None`; `IllegalSelection` if given
    ///    when there is no card). A cast puts it on the stack like Cosmic Cube's free cast;
    ///    shapes that cast can't model (an instant or sorcery, an Aura, `{X}`, no mana cost)
    ///    fail closed (`UnsupportedCopyOrFreeCast`).
    /// 6. The cards still exiled go to the bottom of that library in `choice.bottom_order`
    ///    (each exactly once, last bottommost; empty when at most one card remains), otherwise
    ///    `IllegalSelection`.
    ///
    /// A commander among the countered, milled, or exiled cards, or a pending ward trigger
    /// referring to a stack index above the countered spell, fails closed
    /// (`UnsupportedRandomSpellShape`). Failure leaves the state unchanged.
    pub fn resolve_top_with_trickery_choice(
        &mut self,
        choice: TrickeryChoice,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        if object.effects != [Effect::CounterTargetSpellMillRandomExileUntilMayCastFree] {
            return Err(EngineError::UnexpectedRandomChoice);
        }
        let mut next = self.clone();
        next.stack.pop();
        next.resolve_trickery(&object, &choice)?;
        next.finish_spell(object.spell_card)?;
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    fn resolve_trickery(
        &mut self,
        object: &StackObject,
        choice: &TrickeryChoice,
    ) -> Result<(), EngineError> {
        if object.spell_card.is_none()
            || object.targets.len() != 1
            || object.target_specs.len() != 1
            || object.target_specs[0].zones != [Zone::Stack]
        {
            return Err(EngineError::UnsupportedTarget);
        }
        let legal = self
            .validate_targets(&object.target_specs, object.controller, &object.targets)
            .is_ok()
            && self
                .validate_stack_object_targets(
                    &object.effects,
                    &object.target_specs,
                    &object.targets,
                )
                .is_ok();
        let Some(index) = self.stack_spell_index(object.targets[0]).filter(|_| legal) else {
            self.events.push(Event::AbilityFizzled);
            return Ok(());
        };
        let targeted = self.stack[index].clone();
        let spell = targeted.spell_card.ok_or(EngineError::UnsupportedTarget)?;
        let spell_name = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .name
            .clone();
        let caster = targeted.controller;
        let player = game::PlayerId::new(caster as u32);
        // Counter it (XMage ignores the result: an uncounterable spell stays).
        self.counter_stack_spell(index)?;
        let random = choice.random.ok_or(EngineError::MissingRandomChoice)?;
        if !(1..=3).contains(&random) {
            return Err(EngineError::InvalidRandomChoice);
        }
        self.events.push(Event::RandomNumberChosen(random));
        let library: Vec<CardInstanceId> = self
            .game
            .cards_in(game::Zone::Library(player))
            .iter()
            .rev()
            .copied()
            .collect();
        let milled: Vec<CardInstanceId> =
            library.iter().take(usize::from(random)).copied().collect();
        let mut exiled = Vec::new();
        let mut found = None;
        for card in library.iter().skip(milled.len()) {
            exiled.push(*card);
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            if !definition.card_types.contains(&CardType::Land) && definition.name != spell_name {
                found = Some(*card);
                break;
            }
        }
        for card in milled.iter().chain(&exiled) {
            if self.game.card(*card).map_err(EngineError::Game)?.commander {
                return Err(EngineError::UnsupportedRandomSpellShape);
            }
        }
        for card in &milled {
            let owner = self.game.card(*card).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(*card, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
        }
        if !milled.is_empty() {
            self.events.push(Event::CardsMilled(caster, milled));
        }
        for card in &exiled {
            self.game
                .move_card(*card, game::Zone::Exile)
                .map_err(EngineError::Game)?;
        }
        if !exiled.is_empty() {
            self.events
                .push(Event::CardsExiledFromLibraryTop(caster, exiled.clone()));
        }
        let mut cast = None;
        match (found, choice.cast) {
            (None, None) => {}
            (None, Some(_)) => return Err(EngineError::IllegalSelection),
            (Some(_), None) => return Err(EngineError::MissingRandomChoice),
            (Some(card), Some(false)) => {
                self.events.push(Event::CastFromExileDeclined(caster, card));
            }
            (Some(card), Some(true)) => {
                self.put_free_permanent_spell_on_stack(card, caster)?;
                self.events
                    .push(Event::CastFromExileWithoutPayingManaCost(caster, card));
                cast = Some(card);
            }
        }
        let rest: Vec<CardInstanceId> = exiled
            .iter()
            .filter(|card| Some(**card) != cast)
            .copied()
            .collect();
        let order: Vec<CardInstanceId> = if rest.len() <= 1 {
            if !choice.bottom_order.is_empty() {
                return Err(EngineError::IllegalSelection);
            }
            rest.clone()
        } else {
            let mut ordered = choice.bottom_order.clone();
            ordered.sort();
            let mut expected = rest.clone();
            expected.sort();
            if ordered != expected {
                return Err(EngineError::IllegalSelection);
            }
            choice.bottom_order.clone()
        };
        for card in &order {
            self.game
                .move_card_with(
                    *card,
                    game::Zone::Library(player),
                    game::MoveOptions {
                        position: game::ZonePosition::Bottom,
                        commander_replacement: false,
                    },
                )
                .map_err(EngineError::Game)?;
        }
        if !order.is_empty() {
            self.events
                .push(Event::CardsPutOnLibraryBottom(caster, order));
        }
        self.sync_zone_counts()
    }

    /// Resolve the top object, a Discover N trigger (`Effect::Discover`, Trumpeting
    /// Carnosaur), with the controller's answers, in XMage's `DiscoverEffect` order:
    ///
    /// 1. Cards are exiled from the top of the controller's library one at a time until a
    ///    nonland card with mana value N or less is exiled (or the library runs out).
    /// 2. If such a card was exiled, `choice.cast` must say whether it is cast without paying
    ///    its mana cost (`Some(true)`: like Tibalt's Trickery's free cast, shapes the cast
    ///    can't model fail closed with `UnsupportedCopyOrFreeCast`) or put into the hand
    ///    (`Some(false)`); `None` is `MissingRandomChoice`. With no such card `cast` must be
    ///    `None` (`InvalidDiscoverChoice`).
    /// 3. The other exiled cards go to the bottom of the library in `choice.bottom_order`
    ///    (each exactly once, last bottommost; empty when at most one remains), otherwise
    ///    `InvalidDiscoverChoice`.
    ///
    /// A commander among the exiled cards, or casting a two-faced hit, fails closed
    /// (`UnsupportedRandomSpellShape`: command-zone replacement and face choice are not
    /// modeled); a two-faced card's mana value is its front face's (CR 712.8a, 715.4). Any other top object is
    /// `UnexpectedRandomChoice`. Failure leaves the state unchanged.
    pub fn resolve_top_with_discover_choice(
        &mut self,
        choice: DiscoverChoice,
    ) -> Result<(), EngineError> {
        self.require_no_pending_dies()?;
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        let [Effect::Discover { amount }] = object.effects.as_slice() else {
            return Err(EngineError::UnexpectedRandomChoice);
        };
        if object.spell_card.is_some() || !object.targets.is_empty() {
            return Err(EngineError::UnexpectedRandomChoice);
        }
        let amount = *amount;
        let mut next = self.clone();
        next.stack.pop();
        let holds = match &object.intervening_if {
            Some(condition) => {
                next.intervening_if_holds(condition, object.controller, object.source_id)?
            }
            None => true,
        };
        if holds {
            next.resolve_discover(object.controller, amount, &choice)?;
        } else {
            next.events
                .push(Event::InterveningIfFailed(object.source_id));
        }
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    /// Resolve the top object, Etali, Primal Conqueror's ETB trigger
    /// (`Effect::EachPlayerExilesUntilNonlandYouMayCastFree`), with the controller's ordered
    /// cast list, in XMage's `EtaliPrimalConquerorEffect` order:
    ///
    /// 1. Starting with the controller and continuing in turn order, each player exiles cards
    ///    from the top of their library one at a time until they exile a nonland card (or the
    ///    library runs out).
    /// 2. The controller casts the cards in `cast`, in order (the last cast is on top), each
    ///    without paying its mana cost (like Discover's free cast: shapes the cast can't model
    ///    — instants, sorceries, Auras, X costs, no mana cost — fail closed with
    ///    `UnsupportedCopyOrFreeCast`). Each must be one of the nonland cards exiled this way,
    ///    at most once (`InvalidEtaliChoice`); an empty list casts nothing. Cards not cast stay
    ///    in exile.
    ///
    /// A commander among the exiled cards, or a two-faced card in `cast`, fails closed
    /// (`UnsupportedRandomSpellShape`). Any other top object is `UnexpectedRandomChoice`.
    /// Failure leaves the state unchanged.
    pub fn resolve_top_with_etali_choice(
        &mut self,
        cast: &[CardInstanceId],
    ) -> Result<(), EngineError> {
        self.require_no_pending_dies()?;
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        if object.effects != [Effect::EachPlayerExilesUntilNonlandYouMayCastFree]
            || object.spell_card.is_some()
            || !object.targets.is_empty()
        {
            return Err(EngineError::UnexpectedRandomChoice);
        }
        let mut next = self.clone();
        next.stack.pop();
        let controller = object.controller;
        if let Some(condition) = &object.intervening_if
            && !next.intervening_if_holds(condition, controller, object.source_id)?
        {
            next.events
                .push(Event::InterveningIfFailed(object.source_id));
            next.sync_zone_counts()?;
            *self = next;
            return Ok(());
        }
        let players = next.players.len();
        let mut nonland = Vec::new();
        for offset in 0..players {
            let owner = (controller + offset) % players;
            let player = game::PlayerId::new(owner as u32);
            if next
                .game
                .player(player)
                .map_err(EngineError::Game)?
                .eliminated
            {
                continue;
            }
            let library: Vec<CardInstanceId> = next
                .game
                .cards_in(game::Zone::Library(player))
                .iter()
                .rev()
                .copied()
                .collect();
            let mut exiled = Vec::new();
            for card in library {
                if next.game.card(card).map_err(EngineError::Game)?.commander {
                    return Err(EngineError::UnsupportedRandomSpellShape);
                }
                let definition = next
                    .definitions
                    .get(&card)
                    .ok_or(EngineError::MissingDefinition)?;
                // A two-faced card is a land or not by its front face outside the stack (CR
                // 712.8a, 715.4): the definition's own types.
                let land = definition.card_types.contains(&CardType::Land);
                next.game
                    .move_card(card, game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                exiled.push(card);
                if !land {
                    nonland.push(card);
                    break;
                }
            }
            if !exiled.is_empty() {
                next.events
                    .push(Event::CardsExiledFromLibraryTop(owner, exiled));
            }
        }
        next.sync_zone_counts()?;
        let mut seen = BTreeSet::new();
        for card in cast {
            if !nonland.contains(card) || !seen.insert(*card) {
                return Err(EngineError::InvalidEtaliChoice);
            }
            // Casting either face of a two-faced card is not modeled.
            if next
                .definitions
                .get(card)
                .is_some_and(|definition| definition.other_face.is_some())
            {
                return Err(EngineError::UnsupportedRandomSpellShape);
            }
        }
        for card in cast {
            next.put_free_permanent_spell_on_stack(*card, controller)?;
            next.events.push(Event::EtaliCastFree(controller, *card));
        }
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    fn resolve_discover(
        &mut self,
        controller: PlayerId,
        amount: u8,
        choice: &DiscoverChoice,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let library: Vec<CardInstanceId> = self
            .game
            .cards_in(game::Zone::Library(player))
            .iter()
            .rev()
            .copied()
            .collect();
        let mut exiled = Vec::new();
        let mut found = None;
        for card in library {
            exiled.push(card);
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            if self.game.card(card).map_err(EngineError::Game)?.commander {
                return Err(EngineError::UnsupportedRandomSpellShape);
            }
            if definition.card_types.contains(&CardType::Land) {
                continue;
            }
            // A two-faced card's mana value outside the stack is its front face's (CR
            // 712.8a; an adventurer card has only its normal characteristics there, CR 715.4;
            // XMage `getManaValue` of the main card): the definition's own. Casting a
            // two-faced hit is not modeled and fails closed; putting it into the hand is.
            if definition_mana_value(definition)? <= u32::from(amount) {
                if definition.other_face.is_some() && choice.cast == Some(true) {
                    return Err(EngineError::UnsupportedRandomSpellShape);
                }
                found = Some(card);
                break;
            }
        }
        for card in &exiled {
            self.game
                .move_card(*card, game::Zone::Exile)
                .map_err(EngineError::Game)?;
        }
        if !exiled.is_empty() {
            self.events
                .push(Event::CardsExiledFromLibraryTop(controller, exiled.clone()));
        }
        match (found, choice.cast) {
            (None, None) => {}
            (None, Some(_)) => return Err(EngineError::InvalidDiscoverChoice),
            (Some(_), None) => return Err(EngineError::MissingRandomChoice),
            (Some(card), Some(false)) => {
                self.game
                    .move_card(card, game::Zone::Hand(player))
                    .map_err(EngineError::Game)?;
                self.events
                    .push(Event::DiscoveredCardPutIntoHand(controller, card));
            }
            (Some(card), Some(true)) => {
                self.put_free_permanent_spell_on_stack(card, controller)?;
                self.events
                    .push(Event::CastFromExileWithoutPayingManaCost(controller, card));
            }
        }
        let rest: Vec<CardInstanceId> = exiled
            .iter()
            .filter(|card| Some(**card) != found)
            .copied()
            .collect();
        let order: Vec<CardInstanceId> = if rest.len() <= 1 {
            if !choice.bottom_order.is_empty() {
                return Err(EngineError::InvalidDiscoverChoice);
            }
            rest
        } else {
            let mut ordered = choice.bottom_order.clone();
            ordered.sort();
            let mut expected = rest;
            expected.sort();
            if ordered != expected {
                return Err(EngineError::InvalidDiscoverChoice);
            }
            choice.bottom_order.clone()
        };
        for card in &order {
            self.game
                .move_card_with(
                    *card,
                    game::Zone::Library(player),
                    game::MoveOptions {
                        position: game::ZonePosition::Bottom,
                        commander_replacement: false,
                    },
                )
                .map_err(EngineError::Game)?;
        }
        if !order.is_empty() {
            self.events
                .push(Event::CardsPutOnLibraryBottom(controller, order));
        }
        self.sync_zone_counts()
    }

    /// Cast `card` (in exile) without paying its mana cost for `controller` as Cosmic Cube's
    /// free cast does: only a permanent card with a nonempty mana cost without `{X}` that is
    /// not an Aura (no targets, no mode, no X to choose) — anything else fails closed with
    /// `UnsupportedCopyOrFreeCast`, before anything moves.
    fn put_free_permanent_spell_on_stack(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        // A free cast during resolution that Conqueror's Flail prohibits fails closed (XMage
        // would simply not cast it).
        self.require_cast_permitted(controller)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        if definition
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery | CardType::Land))
            || definition.subtypes.contains(&Subtype::Aura)
            || definition.mana_cost.is_empty()
            || definition.mana_cost.contains(&ManaSymbol::X)
        {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        self.game
            .move_card(card, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        self.game
            .object_mut(card)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        self.stack.push(StackObject {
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
        self.events.push(Event::SpellPutOnStack(card, controller));
        self.queue_spell_cast_triggers(card, controller)
    }

    /// Resolve the top object, a Reckless Handling (`SearchLibraryPutInHand` for an artifact,
    /// then `Effect::DiscardAtRandomIfArtifactDamageEachOpponent`; or Gamble's tutor for any
    /// card then `Effect::DiscardAtRandom`, which deals no damage), in XMage's order: search
    /// with `search` (fail to find is legal; the found card is revealed and put into the
    /// hand; the library is shuffled either way), then, if the controller's hand is not
    /// empty, discard `discard` — the caller's stand-in for the random pick, which must be a
    /// card in that hand at that point (the tutored card included; `MissingRandomChoice` if
    /// `None`, `IllegalSelection` otherwise) — and if it is an artifact card each opponent
    /// still in the game is dealt `amount` damage. With an empty hand nothing is discarded
    /// and `discard` must be `None` (`IllegalSelection`). A commander discarded this way
    /// fails closed (`UnsupportedRandomSpellShape`). Failure leaves the state unchanged.
    pub fn resolve_top_with_random_discard(
        &mut self,
        search: LibrarySearchChoice,
        discard: Option<CardInstanceId>,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        // Reckless Handling damages each opponent when the random discard is an artifact;
        // Gamble (`Effect::DiscardAtRandom`) has no damage.
        let (search_effect, amount) = match object.effects.as_slice() {
            [
                search @ Effect::SearchLibraryPutInHand { .. },
                Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount },
            ] if object.spell_card.is_some() && object.targets.is_empty() => {
                (search.clone(), Some(*amount))
            }
            [
                search @ Effect::SearchLibraryPutInHand { .. },
                Effect::DiscardAtRandom,
            ] if object.spell_card.is_some() && object.targets.is_empty() => (search.clone(), None),
            _ => return Err(EngineError::UnexpectedRandomChoice),
        };
        let mut next = self.clone();
        next.stack.pop();
        let controller = object.controller;
        let player = game::PlayerId::new(controller as u32);
        let result = next
            .game
            .search_library_put_in_hand(player, &search_effect, &next.definitions, search)
            .map_err(EngineError::Game)?;
        next.sync_zone_counts()?;
        next.events.push(Event::LibrarySearchResolved {
            selected: result.selected,
            revealed: result.revealed,
            shuffled: result.shuffled,
        });
        let hand = next.game.cards_in(game::Zone::Hand(player)).to_vec();
        match (hand.is_empty(), discard) {
            (true, None) => {}
            (true, Some(_)) => return Err(EngineError::IllegalSelection),
            (false, None) => return Err(EngineError::MissingRandomChoice),
            (false, Some(card)) => {
                if !hand.contains(&card) {
                    return Err(EngineError::IllegalSelection);
                }
                if next.game.card(card).map_err(EngineError::Game)?.commander {
                    return Err(EngineError::UnsupportedRandomSpellShape);
                }
                let artifact = next
                    .definitions
                    .get(&card)
                    .ok_or(EngineError::MissingDefinition)?
                    .card_types
                    .contains(&CardType::Artifact);
                let owner = next.game.card(card).map_err(EngineError::Game)?.owner;
                next.game
                    .move_card(card, game::Zone::Graveyard(owner))
                    .map_err(EngineError::Game)?;
                next.events
                    .push(Event::CardDiscardedAtRandom(controller, card));
                next.sync_zone_counts()?;
                if let (true, Some(amount)) = (artifact, amount) {
                    // Each opponent still in the game, in turn order (XMage
                    // `game.getOpponents`); life is mirrored into the shared game.
                    let resources_before = next.players.clone();
                    for opponent in 0..next.players.len() {
                        if opponent == controller
                            || next
                                .game
                                .player(game::PlayerId::new(opponent as u32))
                                .map_err(EngineError::Game)?
                                .eliminated
                        {
                            continue;
                        }
                        if next.protected_players.contains(&opponent) {
                            next.events
                                .push(Event::DamageToPlayerPrevented(opponent, amount));
                            continue;
                        }
                        next.players[opponent].life -= i32::from(amount);
                        next.events.push(Event::PlayerDealtDamage(opponent, amount));
                    }
                    next.sync_player_resources(&resources_before)?;
                }
            }
        }
        next.finish_spell(object.spell_card)?;
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    pub fn sync_zone_counts(&mut self) -> Result<(), EngineError> {
        self.record_departures_with_dies_triggers()?;
        // Tokens that left the battlefield ceased to exist (CR 111.7): forget them.
        let departed: Vec<_> = self
            .definitions
            .keys()
            .copied()
            .filter(|card| !self.game.contains_card(*card))
            .collect();
        for card in departed {
            self.face_restore.remove(&card);
            self.gained_restore.remove(&card);
            self.definitions.remove(&card);
            self.token_definitions.remove(&card);
            self.color_overrides.remove(&card);
            if let Some(old_id) = self.registered_permanents.remove(&card) {
                self.permanents.remove(&old_id);
            }
        }
        self.sync_gained_abilities()?;
        self.sync_faces()?;
        for (index, player) in self.players.iter_mut().enumerate() {
            let id = game::PlayerId::new(index as u32);
            player.library_cards = self.game.cards_in(game::Zone::Library(id)).len();
            player.hand_cards = self.game.cards_in(game::Zone::Hand(id)).len();
        }
        // Forget every card that left the battlefield first: a permanent's derived land types
        // (Yavimaya, Cradle of Growth) must not see a source that just left, whatever the
        // registration order.
        for id in self.definitions.keys() {
            if self.game.zone_of(*id) != Ok(game::Zone::Battlefield)
                && let Some(old_id) = self.registered_permanents.remove(id)
            {
                self.permanents.remove(&old_id);
            }
        }
        for (id, definition) in &self.definitions {
            if self.game.zone_of(*id) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let mut permanent = self.card_view(*id, definition)?;
            let legacy_id = permanent.id;
            if let Some(old_id) = self.registered_permanents.get(id)
                && *old_id != legacy_id
            {
                self.permanents.remove(old_id);
            }
            self.registered_permanents.insert(*id, legacy_id);
            if let Some(existing) = self.permanents.get(&legacy_id) {
                permanent.trample_until_turn = existing.trample_until_turn;
                permanent.shroud = existing.shroud;
                permanent.hexproof = existing.hexproof;
            }
            self.permanents.insert(legacy_id, permanent);
        }
        self.unattach_illegal_equipment()?;
        self.refresh_dies_watch();
        Ok(())
    }

    /// Whether a definition has a dies trigger (`TriggerEvent::Dies`).
    fn has_dies_trigger(definition: &CardDefinition) -> bool {
        definition.abilities.iter().any(|ability| {
            ability
                .trigger
                .as_ref()
                .is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
        })
    }

    /// Record the last known information (`DiedPermanent`) of every registered battlefield
    /// permanent with a dies trigger that has left the battlefield since the last sync,
    /// before the sync forgets it. Its dies triggers go on the stack at the next
    /// `queue_dies_triggers`.
    fn record_departures_with_dies_triggers(&mut self) -> Result<(), EngineError> {
        let mut departed = Vec::new();
        for (card, old_id) in &self.registered_permanents {
            let token = !self.game.contains_card(*card) || self.game.is_token(*card);
            let zone = if self.game.contains_card(*card) {
                Some(self.game.zone_of(*card).map_err(EngineError::Game)?)
            } else {
                None
            };
            if matches!(zone, Some(game::Zone::Battlefield | game::Zone::PhasedOut))
                && self.legacy_object_id(*card).ok() == Some(*old_id)
            {
                continue;
            }
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            if !Self::has_dies_trigger(definition) {
                continue;
            }
            let Some(permanent) = self.permanents.get(old_id) else {
                continue;
            };
            let abilities_removed = self.dies_watch.get(card).copied().unwrap_or(false)
                || self.modifiers.abilities_removed_from.contains(old_id);
            let died = !token && matches!(zone, Some(game::Zone::Graveyard(_)));
            // A nontoken that did not die, or a permanent without abilities, triggers nothing.
            // A token's "if it's not a token" dies triggers never trigger; any other dies
            // trigger of a token is recorded so it fails closed (where it went is unknown).
            let token_unsupported = token
                && definition.abilities.iter().any(|ability| {
                    ability.trigger.as_ref().is_some_and(|trigger| {
                        trigger.event == TriggerEvent::Dies
                            && trigger.condition != Some(Condition::SourceIsNotToken)
                    })
                });
            if abilities_removed || !(died || token_unsupported) {
                continue;
            }
            // "If it was a creature" (Enduring Glimmer) reads the permanent's last known
            // characteristics (every continuous effect applied as it last existed).
            let was_creature = if definition.abilities.iter().any(|ability| {
                ability.trigger.as_ref().is_some_and(|trigger| {
                    trigger.event == TriggerEvent::Dies
                        && trigger.condition == Some(Condition::SourceWasCreature)
                })
            }) {
                self.characteristics_for(&self.registered_sources(), *old_id)?
                    .card_types
                    .contains(&CardType::Creature)
            } else {
                false
            };
            let graveyard_object = if died {
                Some(self.game.card(*card).map_err(EngineError::Game)?.object_id)
            } else {
                None
            };
            departed.push(DiedPermanent {
                card: *card,
                id: *old_id,
                controller: permanent.controller,
                token,
                died,
                abilities_removed,
                definition: definition.clone(),
                was_creature,
                graveyard_object,
            });
        }
        self.pending_dies.extend(departed);
        self.record_equipped_creature_deaths()
    }

    /// Whether a definition has an equipped-creature-dies trigger (Skullclamp).
    fn has_equipped_dies_trigger(definition: &CardDefinition) -> bool {
        definition.abilities.iter().any(|ability| {
            ability
                .trigger
                .as_ref()
                .is_some_and(|trigger| trigger.event == TriggerEvent::EquippedCreatureDies)
        })
    }

    /// Skullclamp's "Whenever equipped creature dies" (XMage `DiesAttachedTriggeredAbility`):
    /// for every registered permanent that left the battlefield since the last sync and went
    /// to a graveyard (a token's destination is taken from `GameState::take_departed_tokens`),
    /// each registered Equipment still on the battlefield as the same object, with its
    /// abilities, attached to it triggers under the Equipment's controller. If the Equipment
    /// left the battlefield at the same time (its last attachment was the creature that died),
    /// the look-back case is not modeled and fails closed.
    fn record_equipped_creature_deaths(&mut self) -> Result<(), EngineError> {
        let departed_tokens = self.game.take_departed_tokens();
        let equipment: Vec<(CardInstanceId, ObjectId)> = self
            .registered_permanents
            .iter()
            .filter(|(card, _)| {
                self.definitions
                    .get(card)
                    .is_some_and(Self::has_equipped_dies_trigger)
            })
            .map(|(card, id)| (*card, *id))
            .collect();
        if equipment.is_empty() {
            return Ok(());
        }
        let stayed = |state: &Self, card: CardInstanceId, old_id: ObjectId| {
            state.game.contains_card(card)
                && state.game.zone_of(card) == Ok(game::Zone::Battlefield)
                && state.legacy_object_id(card).ok() == Some(old_id)
        };
        let mut triggered = Vec::new();
        for (card, old_id) in &self.registered_permanents {
            if stayed(self, *card, *old_id) {
                continue;
            }
            let died = if self.game.contains_card(*card) {
                matches!(self.game.zone_of(*card), Ok(game::Zone::Graveyard(_)))
            } else {
                departed_tokens
                    .iter()
                    .any(|(token, zone)| token == card && matches!(zone, game::Zone::Graveyard(_)))
            };
            if !died {
                continue;
            }
            let old_object = u64::from(*old_id)
                .checked_sub(100_000)
                .ok_or(EngineError::ArithmeticOverflow)?;
            for (equipment_card, equipment_id) in &equipment {
                if !stayed(self, *equipment_card, *equipment_id) {
                    if self
                        .equipped_watch
                        .get(equipment_card)
                        .is_some_and(|attached| attached.get() == old_object)
                    {
                        return Err(EngineError::UnsupportedDiesTrigger);
                    }
                    continue;
                }
                let attached = self
                    .game
                    .object(*equipment_card)
                    .map_err(EngineError::Game)?
                    .attached_to;
                if attached.is_none_or(|attached| attached.get() != old_object)
                    || self.registered_source_lost_abilities(*equipment_id)
                {
                    continue;
                }
                let Some(permanent) = self.permanents.get(equipment_id) else {
                    return Err(EngineError::UnsupportedDiesTrigger);
                };
                for (ability_index, ability) in self.definitions[equipment_card]
                    .abilities
                    .iter()
                    .enumerate()
                {
                    if ability
                        .trigger
                        .as_ref()
                        .is_none_or(|trigger| trigger.event != TriggerEvent::EquippedCreatureDies)
                    {
                        continue;
                    }
                    triggered.push((
                        ability_index,
                        StackObject {
                            controller: permanent.controller,
                            source_id: *equipment_id,
                            effects: ability.effects.clone(),
                            spell_card: None,
                            targets: Vec::new(),
                            target_specs: Vec::new(),
                            intervening_if: None,
                            source_colors: Vec::new(),
                            x_value: None,
                            reference: None,
                            target_player: None,
                            cant_be_countered: false,
                        },
                    ));
                }
            }
        }
        self.pending_equipped_dies.extend(triggered);
        Ok(())
    }

    /// Remember, for every registered battlefield permanent with a dies trigger, whether its
    /// abilities are removed now (its last known information if it leaves).
    fn refresh_dies_watch(&mut self) {
        self.dies_watch.clear();
        self.equipped_watch.clear();
        for card in self.registered_permanents.keys() {
            if let Some(definition) = self.definitions.get(card)
                && Self::has_equipped_dies_trigger(definition)
                && let Ok(object) = self.game.object(*card)
                && let Some(attached) = object.attached_to
            {
                self.equipped_watch.insert(*card, attached);
            }
        }
        for card in self.registered_permanents.keys() {
            if let Some(definition) = self.definitions.get(card)
                && Self::has_dies_trigger(definition)
                && let Ok(object) = self.game.object(*card)
            {
                self.dies_watch.insert(*card, object.abilities_removed);
            }
        }
    }

    /// Put the dies triggers of every pending departure (`pending_dies`) on the stack, in
    /// departure order, under the died permanent's last controller (CR 603.10a: leaves-the-
    /// battlefield abilities look back in time). A departure that was not a death (exile,
    /// hand, library), or whose abilities were removed, triggers nothing. The intervening-if
    /// "if it's not a token" (`Condition::SourceIsNotToken`) is checked now from last known
    /// information and again on resolution. A token's dies trigger with any other condition
    /// fails closed (where the token went is unknown), as does any other condition.
    fn queue_dies_triggers(&mut self) -> Result<(), EngineError> {
        for (ability_index, object) in std::mem::take(&mut self.pending_equipped_dies) {
            self.stack.push(object);
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        let pending = std::mem::take(&mut self.pending_dies);
        for died in pending {
            for (ability_index, ability) in died.definition.abilities.iter().enumerate() {
                let Some(trigger) = &ability.trigger else {
                    continue;
                };
                if trigger.event != TriggerEvent::Dies {
                    continue;
                }
                let condition_holds = match &trigger.condition {
                    Some(Condition::SourceIsNotToken) => !died.token,
                    // A token's "if it was a creature" trigger fails closed below.
                    Some(Condition::SourceWasCreature) if !died.token => died.was_creature,
                    None if !died.token => true,
                    _ => return Err(EngineError::UnsupportedDiesTrigger),
                };
                if !died.died || died.abilities_removed || !condition_holds {
                    continue;
                }
                self.stack.push(StackObject {
                    controller: died.controller,
                    source_id: died.id,
                    effects: ability.effects.clone(),
                    spell_card: None,
                    targets: Vec::new(),
                    target_specs: Vec::new(),
                    intervening_if: trigger.condition.clone(),
                    source_colors: Vec::new(),
                    x_value: None,
                    reference: Some(Box::new(StackReference::Died(died.clone()))),
                    target_player: None,
                    cant_be_countered: false,
                });
                self.events.push(Event::AbilityPutOnStack(ability_index));
            }
        }
        Ok(())
    }

    /// Fail closed if a death's triggers were never put on the stack (an engine path that
    /// moved a permanent with a dies trigger without flushing them).
    fn require_no_pending_dies(&self) -> Result<(), EngineError> {
        if self.pending_dies.is_empty() && self.pending_equipped_dies.is_empty() {
            Ok(())
        } else {
            Err(EngineError::UnsupportedDiesTrigger)
        }
    }

    /// The registered Equipment cards on the battlefield (subtype Equipment) that are attached
    /// to something, with that object.
    fn attached_equipment(&self) -> Vec<(CardInstanceId, game::ObjectId)> {
        self.registered_permanents
            .keys()
            .filter(|card| {
                self.definitions
                    .get(card)
                    .is_some_and(|definition| definition.subtypes.contains(&Subtype::Equipment))
            })
            .filter_map(|card| {
                let object = self.game.object(*card).ok()?;
                object.attached_to.map(|attached| (*card, attached))
            })
            .collect()
    }

    /// The registered battlefield card whose current object is `object`.
    fn battlefield_card_with_object(&self, object: game::ObjectId) -> Option<CardInstanceId> {
        self.registered_permanents.keys().copied().find(|card| {
            self.game.zone_of(*card) == Ok(game::Zone::Battlefield)
                && self
                    .game
                    .card(*card)
                    .is_ok_and(|instance| instance.object_id == object)
        })
    }

    /// The creature a battlefield Equipment is attached to now: the registered battlefield
    /// permanent it is attached to, if that permanent is currently a creature.
    fn equipped_creature(
        &self,
        equipment: CardInstanceId,
    ) -> Result<Option<CardInstanceId>, EngineError> {
        if self.game.zone_of(equipment).map_err(EngineError::Game)? != game::Zone::Battlefield {
            return Ok(None);
        }
        let Some(attached) = self
            .game
            .object(equipment)
            .map_err(EngineError::Game)?
            .attached_to
        else {
            return Ok(None);
        };
        let Some(card) = self.battlefield_card_with_object(attached) else {
            return Ok(None);
        };
        let id = self.legacy_object_id(card)?;
        let characteristics = self.characteristics_for(&self.registered_sources(), id)?;
        Ok(characteristics
            .card_types
            .contains(&CardType::Creature)
            .then_some(card))
    }

    /// State-based action (CR 704.5n): an Equipment attached to an object that is no longer
    /// on the battlefield, or to a permanent that is not a creature, becomes unattached (it
    /// stays on the battlefield).
    fn unattach_illegal_equipment(&mut self) -> Result<(), EngineError> {
        for (equipment, _) in self.attached_equipment() {
            if self.equipped_creature(equipment)?.is_none() {
                self.game
                    .object_mut(equipment)
                    .map_err(EngineError::Game)?
                    .attached_to = None;
                self.events.push(Event::EquipmentUnattached(equipment));
            }
        }
        Ok(())
    }

    /// The legacy `ObjectId` of a registered card's current object, in any zone. Battlefield
    /// permanents use the same id in `permanents`; cards in other zones (hand, graveyard,
    /// library) are addressed by the same scheme for discard selections and targets.
    pub fn legacy_object_id(&self, card: CardInstanceId) -> Result<ObjectId, EngineError> {
        u32::try_from(
            self.game
                .card(card)
                .map_err(EngineError::Game)?
                .object_id
                .get(),
        )
        .map_err(|_| EngineError::ArithmeticOverflow)?
        .checked_add(100_000)
        .ok_or(EngineError::ArithmeticOverflow)
    }

    /// The registered card whose current object has this legacy id, in any zone.
    fn registered_card_for(&self, id: ObjectId) -> Option<CardInstanceId> {
        // `legacy_object_id` is the game object id + 100_000 and game object ids are unique
        // across cards, so the card with that object (if registered) is the only match: the
        // same answer as scanning every registered card, without the scan.
        let object = id.checked_sub(100_000)?;
        self.game
            .card_for_object(game::ObjectId::new(u64::from(object)))
            .filter(|card| self.definitions.contains_key(card))
    }

    /// The registered card that is the battlefield permanent with this legacy id.
    fn registered_card_on_battlefield(&self, id: ObjectId) -> Option<CardInstanceId> {
        // Registered ids are legacy object ids and object ids are never reused, so at most one
        // registration has this id. Usually it is current (the card still has that object):
        // find that card through the game's object index and confirm the registration; else
        // (stale registration, unregistered id) scan as before. Same answer either way.
        let candidate = id
            .checked_sub(100_000)
            .and_then(|object| {
                self.game
                    .card_for_object(game::ObjectId::new(u64::from(object)))
            })
            .filter(|card| self.registered_permanents.get(card) == Some(&id));
        candidate
            .or_else(|| {
                self.registered_permanents
                    .iter()
                    .find_map(|(card, object)| (*object == id).then_some(*card))
            })
            .filter(|card| self.game.zone_of(*card) == Ok(game::Zone::Battlefield))
    }

    /// The number of `counter` counters on a registered card's current object.
    pub fn counters_on(
        &self,
        card: CardInstanceId,
        counter: CounterType,
    ) -> Result<u32, EngineError> {
        Ok(self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .counters
            .get(counter.game_counter_name())
            .copied()
            .unwrap_or_default())
    }

    /// Remove `amount` counters from a registered card's object (a cost; never partial).
    /// Whether a loyalty ability (`Cost::Loyalty`) of `source_id` may be activated by
    /// `controller` now (CR 606.3): the source is a registered planeswalker on the battlefield
    /// (a legacy-only source fails closed), it is `controller`'s main phase with an empty stack
    /// (sorcery timing), no loyalty ability of this object was activated this turn, no
    /// permanent forbids loyalty abilities (The Immortal Sun's
    /// `PlayersCantActivateLoyaltyAbilities`, while its abilities are intact), and a -N cost
    /// has at least N loyalty counters to remove (CR 606.4). Counters that can't be put on
    /// permanents (`prevent_counters`) are not modeled for loyalty costs and fail closed.
    fn validate_loyalty_activation(
        &self,
        amount: i8,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        let card = self
            .registered_card_on_battlefield(source_id)
            .ok_or(EngineError::UnsupportedCost)?;
        if !self
            .characteristics_for(&self.registered_sources(), source_id)?
            .card_types
            .contains(&CardType::Planeswalker)
        {
            return Err(EngineError::UnsupportedCost);
        }
        if self.modifiers.prevent_counters {
            return Err(EngineError::UnsupportedCost);
        }
        self.require_sorcery_timing(controller)?;
        if self.loyalty_abilities_forbidden()? {
            return Err(EngineError::ActivatedAbilityProhibited);
        }
        let object = self.game.object(card).map_err(EngineError::Game)?;
        if object.loyalty_activated_turn == Some(u64::from(self.turn)) {
            return Err(EngineError::LoyaltyAbilityAlreadyActivated);
        }
        if amount < 0
            && self.counters_on(card, CounterType::Loyalty)? < u32::from(amount.unsigned_abs())
        {
            return Err(EngineError::CannotPayLoyalty);
        }
        Ok(())
    }

    /// Whether a registered battlefield permanent with intact abilities says "Players can't
    /// activate planeswalkers' loyalty abilities" (The Immortal Sun).
    fn loyalty_abilities_forbidden(&self) -> Result<bool, EngineError> {
        for card in self.registered_permanents.keys() {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            if self
                .game
                .object(*card)
                .map_err(EngineError::Game)?
                .abilities_removed
            {
                continue;
            }
            if definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability.effects == [Effect::PlayersCantActivateLoyaltyAbilities]
            }) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Pay a loyalty cost (CR 606.4): put or remove the loyalty counters on the source's
    /// object and record this turn's loyalty activation for it (CR 606.3).
    fn pay_loyalty(&mut self, amount: i8, source_id: ObjectId) -> Result<(), EngineError> {
        let card = self
            .registered_card_on_battlefield(source_id)
            .ok_or(EngineError::UnsupportedCost)?;
        if amount < 0 {
            self.remove_game_counters(card, CounterType::Loyalty, amount.unsigned_abs())
                .map_err(|_| EngineError::CannotPayLoyalty)?;
        } else if amount > 0 {
            let object = self.game.object_mut(card).map_err(EngineError::Game)?;
            let current = object
                .counters
                .entry(CounterType::Loyalty.game_counter_name().to_owned())
                .or_default();
            *current = current
                .checked_add(u32::from(amount.unsigned_abs()))
                .ok_or(EngineError::ArithmeticOverflow)?;
        }
        self.game
            .object_mut(card)
            .map_err(EngineError::Game)?
            .loyalty_activated_turn = Some(u64::from(self.turn));
        self.events.push(Event::LoyaltyPaid(source_id, amount));
        Ok(())
    }

    /// The planeswalker state-based action (CR 704.5i): every registered battlefield
    /// planeswalker with no loyalty counters is put into its owner's graveyard. Planeswalker-
    /// ness is read from current characteristics: `characteristics_with_cda` starts from the
    /// permanent's own card types and only ever adds Creature (layer 4 animations), so a
    /// permanent is a planeswalker exactly when its own card types say so. Reading them
    /// directly gives the same answer without computing every permanent's characteristics
    /// after every transaction (quadratic in the battlefield: Baylen's Rabbit boards made
    /// single goldfish games run for hours).
    pub(crate) fn planeswalker_state_based_actions(&mut self) -> Result<(), EngineError> {
        let mut dead = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            if !self
                .permanents
                .get(id)
                .ok_or(EngineError::UnknownPermanent)?
                .card_types
                .contains(&CardType::Planeswalker)
            {
                continue;
            }
            if self.counters_on(*card, CounterType::Loyalty)? == 0 {
                dead.push((*card, *id));
            }
        }
        for (card, id) in dead {
            let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(card, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            self.events.push(Event::PermanentPutIntoGraveyard(id));
        }
        self.sync_zone_counts()
    }

    /// `planeswalker_state_based_actions` right after a `sync_zone_counts`: when no
    /// planeswalker dies and a second sync would change nothing, the sync is skipped.
    ///
    /// A sync of an already synced, unchanged state is a no-op: every registered card is on
    /// the battlefield as its registered object (registration only happens in the sync, for
    /// cards with definitions), so no departure, dies trigger or departed token is recorded;
    /// gained-ability and face bookkeeping, zone counts, the dies watch and illegal
    /// attachments were already settled; and each permanent is rebuilt from the same game
    /// objects. The exception is a land-type grant (Yavimaya, Cradle of Growth): lands
    /// rebuilt before a newly registered source missed its type in the first sync, so with
    /// any registered card that has that effect the sync always runs.
    pub(crate) fn planeswalker_state_based_actions_after_sync(
        &mut self,
    ) -> Result<(), EngineError> {
        let land_type_grant = self.definitions.values().any(|definition| {
            definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, Effect::AllLandsHaveBasicLandType { .. }))
            })
        });
        if land_type_grant || self.any_planeswalker_without_loyalty()? {
            return self.planeswalker_state_based_actions();
        }
        Ok(())
    }

    /// Whether `planeswalker_state_based_actions` would put any planeswalker into a graveyard.
    fn any_planeswalker_without_loyalty(&self) -> Result<bool, EngineError> {
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            if !self
                .permanents
                .get(id)
                .ok_or(EngineError::UnknownPermanent)?
                .card_types
                .contains(&CardType::Planeswalker)
            {
                continue;
            }
            if self.counters_on(*card, CounterType::Loyalty)? == 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Remove loyalty counters for `amount` damage dealt to a registered planeswalker (CR
    /// 120.3c): as many as it has, at most `amount`.
    fn damage_planeswalker(
        &mut self,
        card: CardInstanceId,
        amount: u16,
    ) -> Result<(), EngineError> {
        let loyalty = self.counters_on(card, CounterType::Loyalty)?;
        let removed = u32::from(amount).min(loyalty);
        if removed > 0 {
            self.remove_game_counters(
                card,
                CounterType::Loyalty,
                u8::try_from(removed).map_err(|_| EngineError::ArithmeticOverflow)?,
            )?;
        }
        Ok(())
    }

    fn remove_game_counters(
        &mut self,
        card: CardInstanceId,
        counter: CounterType,
        amount: u8,
    ) -> Result<(), EngineError> {
        let object = self.game.object_mut(card).map_err(EngineError::Game)?;
        let name = counter.game_counter_name();
        let remaining = object
            .counters
            .get(name)
            .copied()
            .unwrap_or_default()
            .checked_sub(u32::from(amount))
            .ok_or(EngineError::IllegalSelection)?;
        if remaining == 0 {
            object.counters.remove(name);
        } else {
            object.counters.insert(name.to_owned(), remaining);
        }
        Ok(())
    }

    /// Characteristics of a registered card's current object as a `Permanent`, so the
    /// battlefield filter helpers also apply to cards in hand, library, or graveyard.
    fn card_view(
        &self,
        card: CardInstanceId,
        definition: &CardDefinition,
    ) -> Result<Permanent, EngineError> {
        let instance = self.game.card(card).map_err(EngineError::Game)?;
        let object = self.game.object(card).map_err(EngineError::Game)?;
        let mana_value = definition.mana_cost.iter().try_fold(0u8, |sum, symbol| {
            sum.checked_add(match symbol {
                ManaSymbol::Generic(amount) => *amount,
                // X is 0 everywhere but on the stack (CR 202.3e).
                ManaSymbol::X => 0,
                _ => 1,
            })
            .ok_or(EngineError::ArithmeticOverflow)
        })?;
        let mut permanent = Permanent::noncreature(
            self.legacy_object_id(card)?,
            instance.owner.get() as usize,
            object.controller.get() as usize,
            *definition
                .card_types
                .first()
                .ok_or(EngineError::MissingDefinition)?,
            mana_value,
        );
        permanent.card_types = definition.card_types.clone();
        permanent.subtypes = definition.subtypes.clone();
        // A land on the battlefield also has every basic land type a registered Yavimaya
        // gives all lands (layer 4), so "target Forest" sees it.
        if permanent.card_types.contains(&CardType::Land)
            && self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield
        {
            for subtype in self.all_land_types() {
                if !permanent.subtypes.contains(&subtype) {
                    permanent.subtypes.push(subtype);
                }
            }
        }
        permanent.power = definition.power;
        permanent.toughness = definition.toughness;
        if self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield {
            // Enduring Glimmer (layer 4, applied as it entered): an enchantment only, with only
            // its enchantment subtypes.
            if object.returned_as_enchantment {
                permanent.card_types = vec![CardType::Enchantment];
                permanent.subtypes.retain(crate::ir::is_enchantment_subtype);
            }
            // Crew (layer 4): an artifact creature until end of turn.
            if object.crewed {
                for card_type in [CardType::Artifact, CardType::Creature] {
                    if !permanent.card_types.contains(&card_type) {
                        permanent.card_types.push(card_type);
                    }
                }
            }
            // Displaced Dinosaurs' entry animations: creature type and subtype (layer 4), base
            // power/toughness (layer 7b; the last one applied wins).
            for animation in &object.entry_animations {
                if !permanent.card_types.contains(&CardType::Creature) {
                    permanent.card_types.push(CardType::Creature);
                }
                if !permanent.subtypes.contains(&animation.subtype) {
                    permanent.subtypes.push(animation.subtype.clone());
                }
                permanent.power = animation.power;
                permanent.toughness = animation.toughness;
            }
        }
        permanent.token = self.game.is_token(card);
        permanent.tapped = object.tapped;
        permanent.summoning_sick = object.summoning_sick;
        permanent.plus_one_counters =
            u8::try_from(object.counters.get("+1/+1").copied().unwrap_or_default())
                .map_err(|_| EngineError::ArithmeticOverflow)?;
        Ok(permanent)
    }

    /// `matches_object_filter` for a registered card in any zone, plus the `basic`
    /// predicate, which needs the definition's supertypes.
    fn card_matches_object_filter(
        &self,
        card: CardInstanceId,
        activating_player: PlayerId,
        filter: &ObjectFilter,
    ) -> Result<bool, EngineError> {
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        let view = self.card_view(card, definition)?;
        let basic = definition.supertypes.contains(&crate::ir::Supertype::Basic);
        Ok(
            matches_object_filter_with_basic(&view, activating_player, filter, Some(basic))
                && filter.basic.is_none_or(|basic| {
                    definition.supertypes.contains(&crate::ir::Supertype::Basic) == basic
                }),
        )
    }

    /// Cards in `player`'s hand matching `filter`, as legacy object ids.
    fn matching_hand_cards(
        &self,
        player: PlayerId,
        filter: &ObjectFilter,
    ) -> Result<Vec<ObjectId>, EngineError> {
        let mut matching = Vec::new();
        for card in self
            .game
            .cards_in(game::Zone::Hand(game::PlayerId::new(player as u32)))
        {
            if self.definitions.contains_key(card)
                && self.card_matches_object_filter(*card, player, filter)?
            {
                matching.push(self.legacy_object_id(*card)?);
            }
        }
        Ok(matching)
    }

    fn sacrifice_prohibited(&self, id: ObjectId) -> bool {
        self.registered_permanents
            .iter()
            .any(|(card, object)| *object == id && self.game.prohibited_sacrifices.contains(card))
    }

    /// Validate chosen targets against the ability's `TargetSpec`s. `targets` is the flat
    /// concatenation of each spec's targets, in spec order.
    pub(crate) fn validate_targets(
        &self,
        specs: &[TargetSpec],
        controller: PlayerId,
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        let mut distinct = targets.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() != targets.len() {
            return Err(EngineError::DuplicateSelection);
        }
        // Partitioning a flat list is only unambiguous for one spec, or when every spec has
        // a fixed count. Every TargetSpec in the SimpleActivatedAbility family is 1..=1.
        let counts: Vec<usize> = match specs {
            [] => vec![],
            [_] => vec![targets.len()],
            _ if specs.iter().all(|spec| spec.minimum == spec.maximum) => {
                specs.iter().map(|spec| spec.minimum).collect()
            }
            _ => return Err(EngineError::MissingTarget),
        };
        if counts.iter().sum::<usize>() != targets.len() {
            return Err(EngineError::WrongSelectionCount);
        }
        let mut rest = targets;
        for (spec, count) in specs.iter().zip(counts) {
            if count < spec.minimum || count > spec.maximum {
                return Err(EngineError::WrongSelectionCount);
            }
            let (chosen, remaining) = rest.split_at(count);
            rest = remaining;
            for id in chosen {
                self.validate_target(spec, controller, *id)?;
            }
        }
        Ok(())
    }

    fn validate_target(
        &self,
        spec: &TargetSpec,
        controller: PlayerId,
        id: ObjectId,
    ) -> Result<(), EngineError> {
        if let Some(permanent) = self.permanents.get(&id) {
            if !spec.zones.contains(&Zone::Battlefield) {
                return Err(EngineError::IllegalSelection);
            }
            let registered = self
                .registered_permanents
                .iter()
                .find_map(|(card, object)| (*object == id).then_some(*card));
            // Hexproof granted until end of turn lives in the registered object's keywords.
            let granted_hexproof = registered.is_some()
                && self
                    .characteristics_for(&self.registered_sources(), id)?
                    .hexproof;
            if permanent.shroud
                || ((permanent.hexproof || granted_hexproof) && permanent.controller != controller)
            {
                return Err(EngineError::IllegalSelection);
            }
            let matches = match (registered, spec.filter.keyword) {
                // "Attacking or blocking creature" (Eiganjo): every other predicate on the
                // card, then the combat status now.
                (Some(card), None) if spec.filter.combat.is_some() => {
                    let mut filter = spec.filter.clone();
                    filter.combat = None;
                    self.card_matches_object_filter(card, controller, &filter)?
                        && self.in_combat(id)?
                }
                (None, None) if spec.filter.combat.is_some() => false,
                // "Creature with flying": every other predicate on the card, then the keyword
                // on its current characteristics (granted keywords included).
                (Some(card), Some(keyword)) => {
                    let mut filter = spec.filter.clone();
                    filter.keyword = None;
                    self.card_matches_object_filter(card, controller, &filter)?
                        && has_keyword(
                            &self.characteristics_for(&self.registered_sources(), id)?,
                            keyword,
                        )
                }
                (None, Some(_)) => false,
                (Some(card), None) => {
                    self.card_matches_object_filter(card, controller, &spec.filter)?
                }
                // Unregistered legacy permanents carry no supertypes: fail closed on `basic`.
                (None, None) => {
                    spec.filter.basic.is_none()
                        && matches_object_filter(permanent, controller, &spec.filter)
                }
            };
            if !matches {
                return Err(EngineError::IllegalSelection);
            }
            return Ok(());
        }
        let card = self
            .registered_card_for(id)
            .ok_or(EngineError::UnknownPermanent)?;
        let zone = match self.game.zone_of(card).map_err(EngineError::Game)? {
            game::Zone::Library(_) => Zone::Library,
            game::Zone::Hand(_) => Zone::Hand,
            game::Zone::Graveyard(_) => Zone::Graveyard,
            game::Zone::Exile => Zone::Exile,
            game::Zone::Stack => Zone::Stack,
            game::Zone::Command(_) => Zone::Command,
            // Treated as though it does not exist (CR 702.26b).
            game::Zone::PhasedOut => return Err(EngineError::IllegalSelection),
            // A battlefield card always has a `permanents` entry once synced.
            game::Zone::Battlefield => return Err(EngineError::UnknownPermanent),
        };
        if !spec.zones.contains(&zone)
            || !self.card_matches_object_filter(card, controller, &spec.filter)?
        {
            return Err(EngineError::IllegalSelection);
        }
        Ok(())
    }

    /// The colors of a battlefield permanent: a registered token's token-definition colors, a
    /// registered card's colors from its mana cost (no color indicators are modeled), and none
    /// for unregistered legacy permanents (colorless).
    pub fn object_colors(&self, id: ObjectId) -> Vec<Color> {
        let Some(card) = self.registered_card_on_battlefield(id) else {
            return Vec::new();
        };
        if let Some(colors) = self.color_overrides.get(&card) {
            return colors.clone();
        }
        if let Some(token) = self.token_definitions.get(&card) {
            return token.colors.clone();
        }
        self.definitions
            .get(&card)
            .map(definition_colors)
            .unwrap_or_default()
    }

    /// Every target that is a battlefield permanent must not have protection from any of the
    /// source's colors (CR 702.16b); otherwise `IllegalSelection`.
    fn validate_target_protection(
        &self,
        source_colors: &[Color],
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        if source_colors.is_empty() {
            return Ok(());
        }
        let sources = self.registered_sources();
        for id in targets {
            if !self.permanents.contains_key(id) {
                continue;
            }
            let characteristics = self.characteristics_for(&sources, *id)?;
            if characteristics
                .protection_from
                .iter()
                .any(|color| source_colors.contains(color))
            {
                return Err(EngineError::IllegalSelection);
            }
        }
        Ok(())
    }

    /// Abilities granted to a battlefield permanent by registered static effects: Bootleggers'
    /// Stash's `GrantAbilityToControlledLands` (layer 6) gives every land controlled by the
    /// source's controller its ability, and Yavimaya's `AllLandsHaveBasicLandType { Forest }`
    /// (layer 4) gives every land of any controller the Forest's "{T}: Add {G}." unless the
    /// land already has that exact ability (once, however many sources), while the source is
    /// on the battlefield and has its abilities. Granted abilities follow the permanent's own,
    /// in source registration order.
    pub fn granted_abilities(&self, permanent_id: ObjectId) -> Result<Vec<Ability>, EngineError> {
        let permanent = self
            .permanents
            .get(&permanent_id)
            .ok_or(EngineError::UnknownPermanent)?;
        let sources = self.registered_sources();
        let mut granted = Vec::new();
        let mut is_land = None;
        for (source_id, definition) in &sources {
            if definition.abilities.is_empty() {
                continue;
            }
            let Some(source) = self.permanents.get(source_id) else {
                continue;
            };
            if self.modifiers.source_abilities_removed
                || self.modifiers.abilities_removed_from.contains(source_id)
                || self
                    .registered_card_on_battlefield(*source_id)
                    .and_then(|card| self.game.object(card).ok())
                    .is_none_or(|object| object.abilities_removed)
            {
                continue;
            }
            for ability in &definition.abilities {
                if ability.kind != AbilityKind::Static {
                    continue;
                }
                for effect in &ability.effects {
                    if let Effect::AllLandsHaveBasicLandType {
                        subtype: Subtype::Forest,
                    } = effect
                    {
                        // Every land, any controller; XMage adds the intrinsic ability only
                        // if the land does not already have it (`containsRule`).
                        let land = match is_land {
                            Some(value) => value,
                            None => {
                                let value = self
                                    .characteristics_for(&sources, permanent_id)?
                                    .card_types
                                    .contains(&CardType::Land);
                                is_land = Some(value);
                                value
                            }
                        };
                        let forest = crate::ir::forest_mana_ability();
                        let own = self
                            .registered_card_for(permanent_id)
                            .and_then(|card| self.definitions.get(&card))
                            .is_some_and(|definition| definition.abilities.contains(&forest));
                        if land && !own && !granted.contains(&forest) {
                            granted.push(forest);
                        }
                        continue;
                    }
                    if *effect == Effect::ControlledCreatureTokensHaveAnyColorMana {
                        // Springleaf Parade: creature tokens its controller controls (layer 6,
                        // after type-changing effects).
                        if permanent.controller == source.controller
                            && self
                                .registered_card_for(permanent_id)
                                .is_some_and(|card| self.game.is_token(card))
                            && self
                                .characteristics_for(&sources, permanent_id)?
                                .card_types
                                .contains(&CardType::Creature)
                        {
                            granted.push(crate::ir::any_color_mana_ability());
                        }
                        continue;
                    }
                    if *effect == Effect::ControlledCreaturesHaveAnyColorMana {
                        // Enduring Vitality: creatures its controller controls (layer 6, after
                        // type-changing effects), itself included while it is a creature.
                        if permanent.controller == source.controller
                            && self
                                .characteristics_for(&sources, permanent_id)?
                                .card_types
                                .contains(&CardType::Creature)
                        {
                            granted.push(crate::ir::any_color_mana_ability());
                        }
                        continue;
                    }
                    let Effect::GrantAbilityToControlledLands { ability } = effect else {
                        continue;
                    };
                    if permanent.controller != source.controller {
                        continue;
                    }
                    let land = match is_land {
                        Some(value) => value,
                        None => {
                            let value = self
                                .characteristics_for(&sources, permanent_id)?
                                .card_types
                                .contains(&CardType::Land);
                            is_land = Some(value);
                            value
                        }
                    };
                    if land {
                        granted.push((**ability).clone());
                    }
                }
            }
        }
        Ok(granted)
    }

    /// The basic land types every land has from registered `AllLandsHaveBasicLandType` sources
    /// on the battlefield with their abilities (Yavimaya, Cradle of Growth), in source order.
    fn all_land_types(&self) -> Vec<Subtype> {
        let mut types = Vec::new();
        // `registered_sources` order without collecting it (this runs for every land at every
        // sync).
        for (card, source_id) in &self.registered_permanents {
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            let source_id = *source_id;
            // Only a source with the effect can add a type; the (pure) ability checks below
            // are asked only of those (they scanned the battlefield for every source).
            let grants = definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, Effect::AllLandsHaveBasicLandType { .. }))
            });
            if !grants
                || !self.permanents.contains_key(&source_id)
                || self.modifiers.source_abilities_removed
                || self.modifiers.abilities_removed_from.contains(&source_id)
                || self.registered_source_lost_abilities(source_id)
            {
                continue;
            }
            for ability in &definition.abilities {
                if ability.kind != AbilityKind::Static {
                    continue;
                }
                for effect in &ability.effects {
                    if let Effect::AllLandsHaveBasicLandType { subtype } = effect
                        && !types.contains(subtype)
                    {
                        types.push(subtype.clone());
                    }
                }
            }
        }
        types
    }

    /// Whether a registered battlefield source has lost all its abilities (its shared object's
    /// `abilities_removed`). Unregistered legacy sources never have.
    fn registered_source_lost_abilities(&self, source_id: ObjectId) -> bool {
        self.registered_card_on_battlefield(source_id)
            .and_then(|card| self.game.object(card).ok())
            .is_some_and(|object| object.abilities_removed)
    }

    /// A registered battlefield card's effective definition: its own abilities followed by
    /// every ability granted to it now (`granted_abilities`). Activate granted abilities by
    /// passing this definition and an index past the card's own abilities.
    pub fn effective_definition(
        &self,
        card: CardInstanceId,
    ) -> Result<CardDefinition, EngineError> {
        let mut definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        if self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield
            && let Some(id) = self.registered_permanents.get(&card)
        {
            definition.abilities.extend(self.granted_abilities(*id)?);
        }
        Ok(definition)
    }

    /// A spell with split second is on the stack (CR 702.61a): XMage's `SplitSecondAbility`
    /// (static, zone STACK) applies exactly while the spell is a stack object, so it ends as
    /// soon as the spell begins resolving, is countered, or otherwise leaves the stack.
    pub fn split_second_on_stack(&self) -> bool {
        self.stack.iter().any(|object| {
            object
                .spell_card
                .and_then(|card| self.definitions.get(&card))
                .is_some_and(|definition| {
                    definition
                        .abilities
                        .iter()
                        .any(crate::ir::is_split_second_ability)
                })
        })
    }

    /// Casting is illegal while a split second spell is on the stack (all players, CR 702.61a).
    fn require_no_split_second(&self) -> Result<(), EngineError> {
        if self.split_second_on_stack() {
            return Err(EngineError::SplitSecond);
        }
        Ok(())
    }

    pub fn can_activate(
        &self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
        selected: &[ObjectId],
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        self.can_activate_from(card, ability_index, controller, None, selected, targets)
    }

    /// `can_activate` for a known source permanent: activation conditions that read the
    /// source (a Class's `Condition::ClassLevelIs`) are evaluated against it; without a source
    /// they fail closed (`UnsupportedCondition`).
    pub fn can_activate_from(
        &self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
        source_id: Option<ObjectId>,
        selected: &[ObjectId],
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        if controller >= self.players.len()
            || self
                .game
                .player(game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?
                .eliminated
        {
            return Err(EngineError::UnknownPlayer);
        }
        let ability = card
            .abilities
            .get(ability_index)
            .ok_or(EngineError::UnknownAbility)?;
        if !matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated) {
            return Err(EngineError::StaticAbility);
        }
        // Mana abilities are exempt from split second (CR 702.61a, 605).
        if ability.kind != AbilityKind::Mana {
            self.require_no_split_second()?;
        }
        if self.modifiers.source_abilities_removed {
            return Err(EngineError::AbilitiesRemoved);
        }
        if self.modifiers.named_activated_abilities_prohibited && ability.kind != AbilityKind::Mana
        {
            return Err(EngineError::ActivatedAbilityProhibited);
        }
        // Only a Class's level condition reads the source here; every other activation
        // condition keeps its source-free evaluation.
        let condition_source = source_id.filter(|_| {
            ability
                .activation_condition
                .as_ref()
                .is_some_and(mentions_class_level)
        });
        if let Some(condition) = &ability.activation_condition
            && !self.activation_condition_matches(condition, controller, condition_source)?
        {
            return Err(EngineError::ActivationConditionNotMet);
        }
        self.validate_cost_selection(&ability.cost, controller, selected)?;
        self.validate_targets(&ability.targets, controller, targets)
    }

    fn validate_cost_selection(
        &self,
        cost: &Cost,
        controller: PlayerId,
        selected: &[ObjectId],
    ) -> Result<(), EngineError> {
        match cost {
            Cost::None => return Err(EngineError::StaticAbility),
            Cost::TapSource => {
                if !selected.is_empty() {
                    return Err(EngineError::WrongSelectionCount);
                }
            }
            Cost::TapPermanents { count, filter } => {
                if selected.len() != *count {
                    return Err(EngineError::WrongSelectionCount);
                }
                let mut distinct = selected.to_vec();
                distinct.sort_unstable();
                distinct.dedup();
                if distinct.len() != selected.len() {
                    return Err(EngineError::DuplicateSelection);
                }
                for id in selected {
                    let permanent = self
                        .permanents
                        .get(id)
                        .ok_or(EngineError::UnknownPermanent)?;
                    if !matches_filter(permanent, controller, filter) {
                        return Err(EngineError::IllegalSelection);
                    }
                }
            }
            Cost::Composite(costs) => {
                // The selection belongs to the (at most one) sub-cost that consumes a
                // selection; every other sub-cost must see an empty selection.
                let consumers = costs
                    .iter()
                    .filter(|cost| cost_uses_selection(cost))
                    .count();
                if consumers > 1 {
                    // e.g. TapPermanents + SacrificeTarget: one flat list cannot say which
                    // object pays which part. No card in the current families needs this.
                    return Err(EngineError::UnsupportedCost);
                }
                for cost in costs {
                    let part = if consumers == 0 || cost_uses_selection(cost) {
                        selected
                    } else {
                        &[]
                    };
                    self.validate_cost_selection(cost, controller, part)?;
                }
            }
            Cost::PayLife(_)
            | Cost::SacrificeSource
            | Cost::Mana(_)
            | Cost::Loyalty(_)
            | Cost::RemoveCounters { .. }
            | Cost::DiscardSource
            | Cost::ExileSourceFromGraveyard
            | Cost::ManaReducedPerLegendaryCreature(_) => {
                if !selected.is_empty() {
                    return Err(EngineError::WrongSelectionCount);
                }
            }
            Cost::Discard { count, filter } => {
                if selected.len() != *count {
                    return Err(EngineError::WrongSelectionCount);
                }
                let mut distinct = selected.to_vec();
                distinct.sort_unstable();
                distinct.dedup();
                if distinct.len() != selected.len() {
                    return Err(EngineError::DuplicateSelection);
                }
                let matching = self.matching_hand_cards(controller, filter)?;
                for id in selected {
                    if !matching.contains(id) {
                        return Err(EngineError::IllegalSelection);
                    }
                }
            }
            Cost::SacrificeTarget { filter } => {
                let [id] = selected else {
                    return Err(EngineError::WrongSelectionCount);
                };
                let permanent = self
                    .permanents
                    .get(id)
                    .ok_or(EngineError::UnknownPermanent)?;
                if permanent.controller != controller
                    || !matches_filter(permanent, controller, filter)
                    || self.sacrifice_prohibited(*id)
                {
                    return Err(EngineError::IllegalSelection);
                }
            }
            Cost::UntapTappedCreatures { count } => {
                if selected.len() != *count {
                    return Err(EngineError::WrongSelectionCount);
                }
                let mut distinct = selected.to_vec();
                distinct.sort_unstable();
                distinct.dedup();
                if distinct.len() != selected.len() {
                    return Err(EngineError::DuplicateSelection);
                }
                let sources = self.registered_sources();
                for id in selected {
                    let card = self
                        .registered_card_on_battlefield(*id)
                        .ok_or(EngineError::IllegalSelection)?;
                    let permanent = self
                        .permanents
                        .get(id)
                        .ok_or(EngineError::UnknownPermanent)?;
                    let object = self.game.object(card).map_err(EngineError::Game)?;
                    if permanent.controller != controller
                        || !object.tapped
                        || !self
                            .characteristics_for(&sources, *id)?
                            .card_types
                            .contains(&CardType::Creature)
                    {
                        return Err(EngineError::IllegalSelection);
                    }
                    // A stun counter replaces the untap and an untap restriction prevents it
                    // (XMage `UntapTargetCost` rules for both); neither is modeled, so fail
                    // closed instead of approximating.
                    if object.counters.get("stun").is_some_and(|count| *count > 0)
                        || !object.untap_restrictions.is_empty()
                    {
                        return Err(EngineError::UnsupportedCost);
                    }
                }
            }
            // The crew creatures are checked against the source in `validate_crew`.
            Cost::CrewPower(_) => {}
        }
        Ok(())
    }

    /// Crew N's cost (`Cost::CrewPower`, XMage `CrewCost`): the selection must be distinct
    /// registered battlefield permanents other than the source, each an untapped creature
    /// `controller` controls (summoning sickness doesn't matter), whose current power (every
    /// registered continuous effect included) totals at least N. A selected creature with
    /// negative power, or one with a "becomes tapped" trigger, fails closed (neither is
    /// modeled).
    fn validate_crew(
        &self,
        power: u8,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
    ) -> Result<Vec<CardInstanceId>, EngineError> {
        let mut distinct = selected.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() != selected.len() {
            return Err(EngineError::DuplicateSelection);
        }
        let sources = self.registered_sources();
        let mut total: i32 = 0;
        let mut cards = Vec::new();
        for id in selected {
            let card = self
                .registered_card_on_battlefield(*id)
                .ok_or(EngineError::IllegalSelection)?;
            let permanent = self
                .permanents
                .get(id)
                .ok_or(EngineError::UnknownPermanent)?;
            let characteristics = self.characteristics_for(&sources, *id)?;
            if *id == source_id
                || permanent.controller != controller
                || permanent.tapped
                || !characteristics.card_types.contains(&CardType::Creature)
            {
                return Err(EngineError::IllegalSelection);
            }
            if characteristics.power < 0
                || self.definitions.get(&card).is_some_and(|definition| {
                    definition.abilities.iter().any(|ability| {
                        ability
                            .trigger
                            .as_ref()
                            .is_some_and(|trigger| trigger.event == TriggerEvent::PermanentTapped)
                    })
                })
            {
                return Err(EngineError::UnsupportedCost);
            }
            total = total
                .checked_add(characteristics.power)
                .ok_or(EngineError::ArithmeticOverflow)?;
            cards.push(card);
        }
        if total < i32::from(power) {
            return Err(EngineError::IllegalSelection);
        }
        Ok(cards)
    }

    // Eight parameters: cost selection and targets are independent lists.
    #[allow(clippy::too_many_arguments)]
    pub fn activate(
        &mut self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
        targets: &[ObjectId],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        let mut next = self.clone();
        next.activate_inner(
            card,
            ability_index,
            controller,
            source_id,
            selected,
            targets,
            mana_choice,
        )?;
        *self = next;
        Ok(())
    }

    /// `activate` on a state the caller throws away if it fails (a planner probe on its own
    /// copy): the same result on success, but without `activate`'s transactional copy, so on
    /// an error this state is left partly changed and must not be used again.
    // Eight parameters: as `activate`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_on_scratch_copy(
        &mut self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
        targets: &[ObjectId],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        self.activate_inner(
            card,
            ability_index,
            controller,
            source_id,
            selected,
            targets,
            mana_choice,
        )
    }

    // Eight parameters: cost selection and targets are independent lists.
    #[allow(clippy::too_many_arguments)]
    fn activate_inner(
        &mut self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
        targets: &[ObjectId],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        self.require_no_pending_dies()?;
        self.can_activate_from(
            card,
            ability_index,
            controller,
            Some(source_id),
            selected,
            targets,
        )?;
        if self.modifiers.abilities_removed_from.contains(&source_id) {
            return Err(EngineError::AbilitiesRemoved);
        }
        let ability = card
            .abilities
            .get(ability_index)
            .ok_or(EngineError::UnknownAbility)?
            .clone();
        if ability.kind == AbilityKind::Mana && !ability.targets.is_empty() {
            // Mana abilities never target (CR 605.1a) and resolve immediately, so there is
            // no stack object to carry targets; reject a malformed definition.
            return Err(EngineError::MissingTarget);
        }
        if let Some(registered) = self
            .registered_permanents
            .iter()
            .find_map(|(registered, object)| (*object == source_id).then_some(*registered))
        {
            if self.game.zone_of(registered).map_err(EngineError::Game)? != game::Zone::Battlefield
            {
                return Err(EngineError::UnknownPermanent);
            }
            let object = self.game.object(registered).map_err(EngineError::Game)?;
            if object.abilities_removed {
                return Err(EngineError::AbilitiesRemoved);
            }
            // The activated definition must be the permanent's own one, or its effective one:
            // its own abilities followed by every ability granted to it now (Bootleggers'
            // Stash's lands). Own abilities are a prefix of the effective ones, so an own
            // ability has the same index in both.
            if object.controller != game::PlayerId::new(controller as u32)
                || (self.definitions.get(&registered) != Some(card)
                    && self.effective_definition(registered)? != *card)
            {
                return Err(EngineError::IllegalSelection);
            }
        }
        if self
            .permanents
            .get(&source_id)
            .ok_or(EngineError::UnknownPermanent)?
            .controller
            != controller
        {
            return Err(EngineError::IllegalSelection);
        }
        if cost_taps_source(&ability.cost) {
            self.check_tap_sickness(card, source_id)?;
        }
        // Protection (CR 702.16b): a permanent can't be the target of abilities from a source
        // of a color it has protection from. The colors are captured before costs are paid
        // (the source may be sacrificed) and rechecked on resolution.
        let source_colors = self.object_colors(source_id);
        self.validate_target_protection(&source_colors, targets)?;
        // A loyalty ability uses the stack and chooses its mana color as it resolves (XMage
        // `AddManaOfAnyColorEffect` asks on resolution), so no choice is checked now.
        if !matches!(ability.cost, Cost::Loyalty(_)) {
            self.validate_mana_choice(controller, &ability.effects, mana_choice)?;
        }
        self.validate_cost_payment(&ability.cost, controller, source_id)?;
        let crew = match &ability.cost {
            Cost::CrewPower(power) => {
                Some(self.validate_crew(*power, controller, source_id, selected)?)
            }
            cost if cost_mentions_crew(cost) => return Err(EngineError::UnsupportedCost),
            _ => None,
        };
        let resources_before = self.players.clone();
        if let Some(crew) = crew {
            // Tap the crew in the shared game, so the taps survive `sync_zone_counts`.
            for (card, id) in crew.into_iter().zip(selected) {
                self.game.tap(card).map_err(EngineError::Game)?;
                if let Some(permanent) = self.permanents.get_mut(id) {
                    permanent.tapped = true;
                }
                self.events.push(Event::PermanentTapped(*id));
            }
        } else {
            self.pay_cost(&ability.cost, controller, source_id, selected)?;
        }

        if ability.kind == AbilityKind::Mana {
            let events_before = self.events.len();
            self.apply_effects(controller, source_id, &ability.effects, mana_choice)?;
            // Like XMage (`TappedForManaRelatedTest`: a Gaea's Cradle that produced nothing
            // does not trigger Wild Growth), "tapped for mana" requires mana to be produced.
            let produced = self.events[events_before..].iter().any(|event| {
                matches!(
                    event,
                    Event::ManaAdded(_, _, amount)
                        | Event::RestrictedManaAdded(_, amount)
                        | Event::ConditionalManaAdded(_, _, amount)
                        if *amount > 0
                )
            });
            let produced_colorless = self.events[events_before..].iter().any(|event| {
                matches!(
                    event,
                    Event::ManaAdded(_, ColoredMana::Colorless, amount)
                        | Event::RestrictedManaAdded(_, amount)
                        if *amount > 0
                )
            });
            if cost_taps_source(&ability.cost) {
                if produced {
                    self.resolve_enchanted_tapped_for_mana(source_id)?;
                }
                if produced_colorless {
                    self.resolve_colorless_tap_triggers(controller)?;
                }
                self.queue_source_triggers(
                    card,
                    TriggerEvent::PermanentTappedForMana,
                    controller,
                    source_id,
                )?;
            }
        } else {
            self.stack.push(StackObject {
                controller,
                source_id,
                effects: ability.effects,
                spell_card: None,
                targets: targets.to_vec(),
                target_specs: ability.targets.clone(),
                intervening_if: None,
                source_colors,
                x_value: None,
                reference: None,
                target_player: None,
                cant_be_countered: false,
            });
            self.events.push(Event::AbilityPutOnStack(ability_index));
            self.queue_activation_triggers(self.stack.len() - 1)?;
        }
        if cost_taps_source(&ability.cost) {
            self.queue_source_triggers(card, TriggerEvent::PermanentTapped, controller, source_id)?;
        }
        self.sync_registered_activation(source_id, &resources_before)?;
        if !self.definitions.is_empty() {
            self.sync_zone_counts()?;
            // A planeswalker whose loyalty cost removed its last counter is put into its
            // owner's graveyard before anyone gets priority (CR 704.5i); its ability stays on
            // the stack.
            self.planeswalker_state_based_actions_after_sync()?;
            // A permanent sacrificed as a cost dies (CR 700.4).
            self.queue_dies_triggers()?;
        }
        Ok(())
    }

    fn sync_registered_activation(
        &mut self,
        source_id: ObjectId,
        resources_before: &[PlayerState],
    ) -> Result<(), EngineError> {
        let Some(card) = self
            .registered_permanents
            .iter()
            .find_map(|(card, object)| (*object == source_id).then_some(*card))
        else {
            return Ok(());
        };
        if let Some(permanent) = self.permanents.get(&source_id) {
            let object = self.game.object_mut(card).map_err(EngineError::Game)?;
            object.tapped = permanent.tapped;
            if permanent.plus_one_counters == 0 {
                object.counters.remove("+1/+1");
            } else {
                object
                    .counters
                    .insert("+1/+1".into(), u32::from(permanent.plus_one_counters));
            }
        } else {
            let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(card, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            self.registered_permanents.remove(&card);
        }
        self.sync_player_resources(resources_before)
    }

    /// Mirror legacy life and mana-pool changes since `resources_before` into the shared game.
    fn sync_player_resources(
        &mut self,
        resources_before: &[PlayerState],
    ) -> Result<(), EngineError> {
        for (index, player) in self.players.iter().enumerate() {
            let shared = self
                .game
                .player_mut(game::PlayerId::new(index as u32))
                .map_err(EngineError::Game)?;
            shared.life = shared
                .life
                .checked_add(
                    player
                        .life
                        .checked_sub(resources_before[index].life)
                        .ok_or(EngineError::ArithmeticOverflow)?,
                )
                .ok_or(EngineError::ArithmeticOverflow)?;
            for color in [
                ColoredMana::White,
                ColoredMana::Blue,
                ColoredMana::Black,
                ColoredMana::Red,
                ColoredMana::Green,
                ColoredMana::Colorless,
            ] {
                let mana = match color {
                    ColoredMana::White => game::Mana::White,
                    ColoredMana::Blue => game::Mana::Blue,
                    ColoredMana::Black => game::Mana::Black,
                    ColoredMana::Red => game::Mana::Red,
                    ColoredMana::Green => game::Mana::Green,
                    ColoredMana::Colorless => game::Mana::Colorless,
                };
                let before = resources_before[index]
                    .mana
                    .get(&color)
                    .copied()
                    .unwrap_or_default();
                let after = player.mana.get(&color).copied().unwrap_or_default();
                if after > before {
                    shared
                        .add_mana(mana, u32::from(after - before))
                        .map_err(EngineError::Game)?;
                } else if after < before {
                    shared
                        .spend_mana(mana, u32::from(before - after))
                        .map_err(EngineError::Game)?;
                }
            }
            let before = u32::from(resources_before[index].restricted_mana);
            let after = u32::from(player.restricted_mana);
            shared.restricted_colorless = (shared.restricted_colorless + after)
                .checked_sub(before)
                .ok_or(EngineError::ArithmeticOverflow)?;
        }
        self.game.validate_invariants().map_err(EngineError::Game)
    }

    pub fn tap_permanent(
        &mut self,
        card: &CardDefinition,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        let source = self
            .permanents
            .get_mut(&source_id)
            .ok_or(EngineError::UnknownPermanent)?;
        if source.tapped {
            return Ok(());
        }
        source.tapped = true;
        let controller = source.controller;
        self.events.push(Event::PermanentTapped(source_id));
        self.queue_source_triggers(card, TriggerEvent::PermanentTapped, controller, source_id)
    }

    pub(crate) fn check_tap_sickness(
        &self,
        card: &CardDefinition,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        let source = self
            .permanents
            .get(&source_id)
            .ok_or(EngineError::UnknownPermanent)?;
        if source.summoning_sick {
            // Registered sources see all continuous effects, including granted haste.
            let characteristics = if self.registered_card_on_battlefield(source_id).is_some() {
                self.characteristics_for(&self.registered_sources(), source_id)?
            } else {
                self.permanent_characteristics(card, source_id, source_id)?
            };
            if characteristics.card_types.contains(&CardType::Creature) && !characteristics.haste {
                return Err(EngineError::IllegalSelection);
            }
        }
        Ok(())
    }

    fn validate_cost_payment(
        &self,
        cost: &Cost,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        match cost {
            Cost::Loyalty(amount) => {
                self.validate_loyalty_activation(*amount, controller, source_id)?;
            }
            Cost::TapSource => {
                let source = self
                    .permanents
                    .get(&source_id)
                    .ok_or(EngineError::UnknownPermanent)?;
                if source.tapped {
                    return Err(EngineError::IllegalSelection);
                }
            }
            Cost::PayLife(amount) => {
                let player = self
                    .players
                    .get(controller)
                    .ok_or(EngineError::UnknownPlayer)?;
                if *amount > 0
                    && (player.life < i32::from(*amount)
                        || self
                            .game
                            .player(game::PlayerId::new(controller as u32))
                            .map_err(EngineError::Game)?
                            .life_payments_prohibited)
                {
                    return Err(EngineError::CannotPayLife);
                }
            }
            Cost::SacrificeSource => {
                if !self.permanents.contains_key(&source_id) {
                    return Err(EngineError::UnknownPermanent);
                }
                if self.sacrifice_prohibited(source_id) {
                    return Err(EngineError::IllegalSelection);
                }
            }
            Cost::Composite(costs) => {
                // A loyalty cost is always a loyalty ability's only cost (CR 606.4).
                if costs.iter().any(|cost| matches!(cost, Cost::Loyalty(_))) {
                    return Err(EngineError::UnsupportedCost);
                }
                let tap_count = costs.iter().filter(|cost| cost_taps_source(cost)).count();
                let sacrifice_count = costs
                    .iter()
                    .filter(|cost| cost_sacrifices_source(cost))
                    .count();
                if tap_count > 1 || sacrifice_count > 1 {
                    return Err(EngineError::UnsupportedCost);
                }
                let total_life = cost_life_payment(cost)?;
                if total_life > 0
                    && self
                        .players
                        .get(controller)
                        .ok_or(EngineError::UnknownPlayer)?
                        .life
                        < total_life
                {
                    return Err(EngineError::CannotPayLife);
                }
                // All mana parts are paid together (see `pay_cost`), so check them together.
                self.mana_payment_plan(controller, &cost_mana_symbols(cost))?;
                for cost in costs {
                    self.validate_cost_payment(cost, controller, source_id)?;
                }
            }
            // Checked with the selection by `validate_crew`.
            Cost::TapPermanents { .. } | Cost::CrewPower(_) => {}
            // Checked with the selection by `validate_cost_selection`.
            Cost::UntapTappedCreatures { .. } => {}
            Cost::None => return Err(EngineError::StaticAbility),
            Cost::Mana(symbols) => {
                self.mana_payment_plan(controller, symbols)?;
            }
            // Channel costs are only payable from the hand (`activate_from_hand`), and
            // graveyard-exile costs only from the graveyard (`activate_from_graveyard`); a
            // battlefield source can't pay either.
            Cost::DiscardSource
            | Cost::ExileSourceFromGraveyard
            | Cost::ManaReducedPerLegendaryCreature(_) => {
                return Err(EngineError::IllegalSelection);
            }
            Cost::Discard { count, filter } => {
                if self.matching_hand_cards(controller, filter)?.len() < *count {
                    return Err(EngineError::IllegalSelection);
                }
            }
            Cost::RemoveCounters { counter, amount } => {
                let source = self
                    .permanents
                    .get(&source_id)
                    .ok_or(EngineError::UnknownPermanent)?;
                match counter {
                    CounterType::PlusOnePlusOne => {
                        if source.plus_one_counters < *amount {
                            return Err(EngineError::IllegalSelection);
                        }
                    }
                    // Wish and burden counters live only in the shared game's counter map,
                    // so the source must be a registered card; a legacy-only source fails
                    // closed.
                    CounterType::Wish
                    | CounterType::Burden
                    | CounterType::Lore
                    | CounterType::Loyalty => {
                        let card = self
                            .registered_card_on_battlefield(source_id)
                            .ok_or(EngineError::UnsupportedCost)?;
                        if self.counters_on(card, *counter)? < u32::from(*amount) {
                            return Err(EngineError::IllegalSelection);
                        }
                    }
                }
            }
            Cost::SacrificeTarget { filter } => {
                if !self.permanents.values().any(|permanent| {
                    permanent.controller == controller
                        && matches_filter(permanent, controller, filter)
                        && !self.sacrifice_prohibited(permanent.id)
                }) {
                    return Err(EngineError::IllegalSelection);
                }
            }
        }
        Ok(())
    }

    /// Plan paying `symbols` (an activation cost, never a spell) from the controller's pool,
    /// or `CannotPayMana`. Restricted mana may pay activation costs, so it is spent first
    /// (`plan_mana_payment_with_restricted`); the plan's second part is how much of it.
    fn mana_payment_plan(
        &self,
        controller: PlayerId,
        symbols: &[ManaSymbol],
    ) -> Result<(Vec<(ColoredMana, u8)>, u8), EngineError> {
        let player = self
            .players
            .get(controller)
            .ok_or(EngineError::UnknownPlayer)?;
        // Phyrexian mana ({G} or 2 life, CR 107.4f) is not modeled: fail closed before
        // anything is paid.
        if symbols.contains(&ManaSymbol::PhyrexianGreen) {
            return Err(EngineError::UnsupportedPhyrexianMana);
        }
        plan_mana_payment_with_restricted(&player.mana, player.restricted_mana, symbols)
            .ok_or(EngineError::CannotPayMana)
    }

    /// Pay `cost`. Every mana part (including nested Composite parts) is paid first, in one
    /// `plan_mana_payment` over the aggregated symbols — the same plan validation checked —
    /// then the non-mana parts are paid in order.
    fn pay_cost(
        &mut self,
        cost: &Cost,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
    ) -> Result<(), EngineError> {
        self.spend_activation_mana(controller, &cost_mana_symbols(cost))?;
        self.pay_non_mana_cost(cost, controller, source_id, selected)
    }

    /// Spend `symbols` (an activation cost) from the controller's pool per
    /// `mana_payment_plan`, or `CannotPayMana` without spending anything.
    fn spend_activation_mana(
        &mut self,
        controller: PlayerId,
        symbols: &[ManaSymbol],
    ) -> Result<(), EngineError> {
        let (plan, restricted) = self.mana_payment_plan(controller, symbols)?;
        let player = &mut self.players[controller];
        player.restricted_mana = player
            .restricted_mana
            .checked_sub(restricted)
            .ok_or(EngineError::CannotPayMana)?;
        let pool = &mut player.mana;
        for (color, amount) in plan {
            let available = pool.get_mut(&color).ok_or(EngineError::CannotPayMana)?;
            *available = available
                .checked_sub(amount)
                .ok_or(EngineError::CannotPayMana)?;
            if *available == 0 {
                pool.remove(&color);
            }
        }
        Ok(())
    }

    fn pay_non_mana_cost(
        &mut self,
        cost: &Cost,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
    ) -> Result<(), EngineError> {
        match cost {
            Cost::Loyalty(amount) => self.pay_loyalty(*amount, source_id)?,
            Cost::TapSource => {
                self.permanents
                    .get_mut(&source_id)
                    .ok_or(EngineError::UnknownPermanent)?
                    .tapped = true;
                self.events.push(Event::PermanentTapped(source_id));
            }
            Cost::PayLife(amount) => self.players[controller].life -= i32::from(*amount),
            Cost::SacrificeSource => {
                self.permanents
                    .remove(&source_id)
                    .ok_or(EngineError::UnknownPermanent)?;
            }
            Cost::Composite(costs) => {
                for cost in costs {
                    self.pay_non_mana_cost(cost, controller, source_id, selected)?;
                }
            }
            Cost::TapPermanents { .. } => {
                for id in selected {
                    // The tapped permanent's game object is tapped too (CR 701.26a): the
                    // permanent view is rebuilt from it, so tapping only the view untapped
                    // it again at the next sync (Baylen's tap-tokens costs, slice 34).
                    if let Some(card) = self.registered_card_on_battlefield(*id)
                        && !self.game.tap(card).map_err(EngineError::Game)?
                    {
                        return Err(EngineError::UnsupportedCost);
                    }
                    self.permanents
                        .get_mut(id)
                        .ok_or(EngineError::UnknownPermanent)?
                        .tapped = true;
                    self.events.push(Event::PermanentTapped(*id));
                }
            }
            Cost::UntapTappedCreatures { .. } => {
                for id in selected {
                    let card = self
                        .registered_card_on_battlefield(*id)
                        .ok_or(EngineError::IllegalSelection)?;
                    if !self.game.untap(card).map_err(EngineError::Game)? {
                        return Err(EngineError::UnsupportedCost);
                    }
                    self.permanents
                        .get_mut(id)
                        .ok_or(EngineError::UnknownPermanent)?
                        .tapped = false;
                    self.events.push(Event::PermanentUntapped(*id));
                }
            }
            Cost::None => return Err(EngineError::StaticAbility),
            // Paid up front by `pay_cost`.
            Cost::Mana(_) => {}
            // Paid only by `activate_inner`'s crew path, never as a part.
            Cost::CrewPower(_) => return Err(EngineError::UnsupportedCost),
            // Only payable through `activate_from_hand` / `activate_from_graveyard`.
            Cost::DiscardSource
            | Cost::ExileSourceFromGraveyard
            | Cost::ManaReducedPerLegendaryCreature(_) => {
                return Err(EngineError::IllegalSelection);
            }
            Cost::Discard { .. } => {
                for id in selected {
                    let card = self
                        .registered_card_for(*id)
                        .ok_or(EngineError::UnknownPermanent)?;
                    let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
                    if self.game.zone_of(card).map_err(EngineError::Game)?
                        != game::Zone::Hand(game::PlayerId::new(controller as u32))
                    {
                        return Err(EngineError::IllegalSelection);
                    }
                    self.game
                        .move_card(card, game::Zone::Graveyard(owner))
                        .map_err(EngineError::Game)?;
                }
                // Hand counts are re-derived by the `sync_zone_counts` at the end of
                // `activate_inner`; syncing here would overwrite not-yet-synced source state
                // (e.g. a TapSource paid earlier in the same Composite).
            }
            Cost::RemoveCounters { counter, amount } => {
                let source = self
                    .permanents
                    .get_mut(&source_id)
                    .ok_or(EngineError::UnknownPermanent)?;
                match counter {
                    CounterType::PlusOnePlusOne => {
                        source.plus_one_counters = source
                            .plus_one_counters
                            .checked_sub(*amount)
                            .ok_or(EngineError::IllegalSelection)?;
                    }
                    CounterType::Wish
                    | CounterType::Burden
                    | CounterType::Lore
                    | CounterType::Loyalty => {
                        let card = self
                            .registered_card_on_battlefield(source_id)
                            .ok_or(EngineError::UnsupportedCost)?;
                        self.remove_game_counters(card, *counter, *amount)?;
                    }
                }
            }
            Cost::SacrificeTarget { .. } => {
                let [id] = selected else {
                    return Err(EngineError::WrongSelectionCount);
                };
                self.permanents
                    .remove(id)
                    .ok_or(EngineError::UnknownPermanent)?;
                // Sacrificing the source itself is moved in the shared game by
                // `sync_registered_activation`, exactly like `SacrificeSource`. Any other
                // registered permanent is moved here, or `sync_zone_counts` would re-add it.
                if *id != source_id
                    && let Some(card) = self
                        .registered_permanents
                        .iter()
                        .find_map(|(card, object)| (object == id).then_some(*card))
                {
                    let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
                    self.game
                        .move_card(card, game::Zone::Graveyard(owner))
                        .map_err(EngineError::Game)?;
                    self.registered_permanents.remove(&card);
                }
            }
        }
        Ok(())
    }

    fn queue_source_triggers(
        &mut self,
        card: &CardDefinition,
        event: TriggerEvent,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        self.queue_scoped_source_triggers(card, event, controller, source_id, controller)
    }

    /// Queue `card`'s triggers for `event`, which happened to `event_player` (the active
    /// player for a beginning-of-step event). A `Controller`-scoped trigger fires only for
    /// its controller's own event; an `EachPlayer`-scoped one fires for every player's.
    fn queue_scoped_source_triggers(
        &mut self,
        card: &CardDefinition,
        event: TriggerEvent,
        controller: PlayerId,
        source_id: ObjectId,
        event_player: PlayerId,
    ) -> Result<(), EngineError> {
        if self.modifiers.source_abilities_removed
            || self.modifiers.abilities_removed_from.contains(&source_id)
        {
            return Ok(());
        }
        for (ability_index, ability) in card.abilities.iter().enumerate() {
            let Some(trigger) = &ability.trigger else {
                continue;
            };
            if trigger.event != event {
                continue;
            }
            if trigger.scope == crate::ir::TriggerScope::Controller && event_player != controller {
                continue;
            }
            if let Some(condition) = &trigger.condition
                && !self.activation_condition_matches(condition, controller, Some(source_id))?
            {
                continue;
            }
            if let [Effect::Modal { modes }] = ability.effects.as_slice() {
                self.push_modal_trigger(modes, controller, source_id, trigger.condition.clone())?;
                self.events.push(Event::AbilityPutOnStack(ability_index));
                continue;
            }
            if !ability.targets.is_empty() {
                let caretaker_copy = ability.effects == [Effect::CreateTokenCopyOfTarget]
                    && ability.targets == [crate::ir::token_you_control_target()];
                if !crate::ir::is_aura_shards_trigger(ability)
                    && !crate::ir::is_harvestrite_host_trigger(ability)
                    && !caretaker_copy
                {
                    return Err(EngineError::UnsupportedTarget);
                }
                if self.push_targeted_trigger(ability, controller, source_id)? {
                    self.events.push(Event::AbilityPutOnStack(ability_index));
                }
                continue;
            }
            self.stack.push(StackObject {
                controller,
                source_id,
                effects: ability.effects.clone(),
                spell_card: None,
                targets: Vec::new(),
                target_specs: Vec::new(),
                intervening_if: trigger.condition.clone(),
                source_colors: Vec::new(),
                x_value: None,
                reference: None,
                target_player: None,
                cant_be_countered: false,
            });
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        Ok(())
    }

    /// Put a modal triggered ability on the stack with the next pending `ModeChoice` (CR
    /// 700.2a, 603.3c): the mode must exist and its targets must be legal now (count, filter,
    /// zone, hexproof/shroud, and protection from the source's colors), otherwise the choice
    /// is illegal. Only the chosen mode's effects, targets, and target specifications go on
    /// the stack.
    /// Put a targeted trigger (Aura Shards) on the stack with the next queued target choice
    /// (`trigger_target_choices`, CR 603.3d). An empty choice is legal only if no permanent is
    /// a legal target; the trigger is then removed from the stack (returns `false`). A missing
    /// choice, or no target while one is legal, fails closed with `MissingTarget`.
    fn push_targeted_trigger(
        &mut self,
        ability: &Ability,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<bool, EngineError> {
        let source_colors = self.object_colors(source_id);
        let targets = if !self.trigger_target_choices.is_empty() {
            self.trigger_target_choices.remove(0)
        } else if let Some(ranking) = &self.trigger_target_ranking {
            // The standing ranking (P48): its first legal permanent, then the first legal
            // permanent by object id; none legal is the empty choice (the trigger is removed).
            let [spec] = ability.targets.as_slice() else {
                return Err(EngineError::UnsupportedTarget);
            };
            let ordered: Vec<ObjectId> = ranking
                .iter()
                .copied()
                .chain(self.permanents.keys().copied())
                .collect();
            ordered
                .into_iter()
                .find(|candidate| {
                    self.permanents.contains_key(candidate)
                        && self.validate_target(spec, controller, *candidate).is_ok()
                        && self
                            .validate_target_protection(&source_colors, &[*candidate])
                            .is_ok()
                })
                .into_iter()
                .collect()
        } else {
            return Err(EngineError::MissingTarget);
        };
        if targets.is_empty() {
            let [spec] = ability.targets.as_slice() else {
                return Err(EngineError::UnsupportedTarget);
            };
            let candidates: Vec<ObjectId> = self.permanents.keys().copied().collect();
            for candidate in candidates {
                if self.validate_target(spec, controller, candidate).is_ok()
                    && self
                        .validate_target_protection(&source_colors, &[candidate])
                        .is_ok()
                {
                    return Err(EngineError::MissingTarget);
                }
            }
            self.events
                .push(Event::TriggerRemovedWithoutTargets(source_id));
            return Ok(false);
        }
        self.validate_targets(&ability.targets, controller, &targets)?;
        self.validate_target_protection(&source_colors, &targets)?;
        self.stack.push(StackObject {
            controller,
            source_id,
            effects: ability.effects.clone(),
            spell_card: None,
            targets,
            target_specs: ability.targets.clone(),
            intervening_if: None,
            source_colors,
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        self.queue_ward_triggers(self.stack.len() - 1)?;
        Ok(true)
    }

    fn push_modal_trigger(
        &mut self,
        modes: &[crate::ir::AbilityMode],
        controller: PlayerId,
        source_id: ObjectId,
        intervening_if: Option<Condition>,
    ) -> Result<(), EngineError> {
        if self.mode_choices.is_empty() {
            return Err(EngineError::MissingModeChoice);
        }
        let choice = self.mode_choices.remove(0);
        let mode = modes
            .get(choice.mode)
            .ok_or(EngineError::IllegalSelection)?;
        let source_colors = self.object_colors(source_id);
        if mode.targets.is_empty() {
            if !choice.targets.is_empty() {
                return Err(EngineError::WrongSelectionCount);
            }
        } else {
            self.validate_targets(&mode.targets, controller, &choice.targets)?;
            self.validate_target_protection(&source_colors, &choice.targets)?;
        }
        self.stack.push(StackObject {
            controller,
            source_id,
            effects: mode.effects.clone(),
            spell_card: None,
            targets: choice.targets,
            target_specs: mode.targets.clone(),
            intervening_if,
            source_colors,
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        self.events.push(Event::ModeChosen(source_id, choice.mode));
        self.queue_ward_triggers(self.stack.len() - 1)
    }

    /// Blockers have been declared (the declare-blockers step event): `attacks` lists every
    /// attacking creature, what it attacks, and whether it became blocked. Queues each
    /// registered battlefield permanent's "whenever one or more creatures an opponent controls
    /// attack you and aren't blocked" triggers (Coveted Jewel's
    /// `OpponentCreaturesAttackYouUnblocked`), once per ability no matter how many creatures
    /// qualify: some attacker must be controlled by a player other than the trigger's
    /// controller, attack that controller (not a planeswalker), and be unblocked. Triggers go
    /// on the stack in APNAP order, each player's in card-registration order. Invalid
    /// declarations (a non-attacking object, a creature the active player doesn't control, an
    /// eliminated or nonexistent defender, the attacker's own controller) fail closed.
    pub fn blockers_declared(&mut self, attacks: &[DeclaredAttack]) -> Result<(), EngineError> {
        let mut next = self.clone();
        let sources = next.registered_sources();
        let mut seen = BTreeSet::new();
        for attack in attacks {
            if !seen.insert(attack.attacker) {
                return Err(EngineError::InvalidAttack);
            }
            let permanent = next
                .permanents
                .get(&attack.attacker)
                .ok_or(EngineError::InvalidAttack)?;
            let characteristics = next.characteristics_for(&sources, attack.attacker)?;
            if permanent.controller != next.active_player
                || !characteristics.card_types.contains(&CardType::Creature)
            {
                return Err(EngineError::InvalidAttack);
            }
            match attack.defender {
                AttackTarget::Player(player) => {
                    if player >= next.players.len()
                        || player == next.active_player
                        || next
                            .game
                            .player(game::PlayerId::new(player as u32))
                            .map_err(EngineError::Game)?
                            .eliminated
                    {
                        return Err(EngineError::InvalidAttack);
                    }
                }
                AttackTarget::Planeswalker(id) => {
                    let walker = next.permanents.get(&id).ok_or(EngineError::InvalidAttack)?;
                    if walker.controller == next.active_player
                        || !next
                            .characteristics_for(&sources, id)?
                            .card_types
                            .contains(&CardType::Planeswalker)
                    {
                        return Err(EngineError::InvalidAttack);
                    }
                }
            }
        }
        drop(sources);
        let players = next.players.len();
        let active = next.active_player;
        let mut watchers = Vec::new();
        for (card, definition) in &next.definitions {
            if next.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let object = next.game.object(*card).map_err(EngineError::Game)?;
            if object.abilities_removed {
                continue;
            }
            let controller = object.controller.get() as usize;
            if next
                .game
                .player(object.controller)
                .map_err(EngineError::Game)?
                .eliminated
            {
                continue;
            }
            watchers.push((
                (controller + players - active) % players,
                controller,
                *card,
                definition.clone(),
            ));
        }
        watchers.sort_by_key(|(apnap, ..)| *apnap);
        for (_, controller, card, definition) in watchers {
            let qualifies = attacks.iter().any(|attack| {
                !attack.blocked
                    && attack.defender == AttackTarget::Player(controller)
                    && next
                        .permanents
                        .get(&attack.attacker)
                        .is_some_and(|permanent| permanent.controller != controller)
            });
            if !qualifies {
                continue;
            }
            let source_id = next.legacy_object_id(card)?;
            if next.modifiers.source_abilities_removed
                || next.modifiers.abilities_removed_from.contains(&source_id)
            {
                continue;
            }
            for (ability_index, ability) in definition.abilities.iter().enumerate() {
                if ability.trigger.as_ref().is_some_and(|trigger| {
                    trigger.event == TriggerEvent::OpponentCreaturesAttackYouUnblocked
                }) {
                    next.stack.push(StackObject {
                        controller,
                        source_id,
                        effects: ability.effects.clone(),
                        spell_card: None,
                        targets: Vec::new(),
                        target_specs: Vec::new(),
                        intervening_if: None,
                        source_colors: Vec::new(),
                        x_value: None,
                        reference: None,
                        target_player: None,
                        cant_be_countered: false,
                    });
                    next.events.push(Event::AbilityPutOnStack(ability_index));
                }
            }
        }
        *self = next;
        Ok(())
    }

    fn activation_condition_matches(
        &self,
        condition: &Condition,
        controller: PlayerId,
        source_id: Option<ObjectId>,
    ) -> Result<bool, EngineError> {
        match condition {
            Condition::ActiveOpponentsAtLeast(count) => Ok(self
                .game
                .active_opponents(game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?
                >= *count),
            Condition::YourTurn => Ok(self.active_player == controller),
            Condition::CommanderControlled => Err(EngineError::UnsupportedCondition),
            Condition::OpponentPresent => Ok(self
                .game
                .active_opponents(game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?
                > 0),
            Condition::Threshold {
                filter,
                count,
                zone: Zone::Battlefield,
            } => Ok(self
                .permanents
                .values()
                .filter(|permanent| matches_object_filter(permanent, controller, filter))
                .count()
                >= *count),
            // Read from current characteristics (animation, counters), as XMage's
            // `PowerPredicate` reads the permanent's current power.
            Condition::ControlsCreatureWithPowerAtLeast(power) => {
                for permanent in self.permanents.values() {
                    if permanent.controller == controller
                        && self.is_creature_with_power_at_least(permanent.id, *power)?
                    {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            // Metalcraft (XMage `MetalcraftCondition`, `containsControlled`): artifact
            // permanents the controller controls right now, read from current characteristics
            // (animation keeps the artifact type); the source counts only if it is one.
            // XMage `OpponentControlsMoreCondition(FILTER_LANDS)`: lands each player controls
            // now, from current characteristics; any opponent with more than the controller.
            Condition::OpponentControlsMoreLands => {
                let sources = self.registered_sources();
                let mut lands = vec![0usize; self.players.len()];
                for permanent in self.permanents.values() {
                    if self
                        .characteristics_for(&sources, permanent.id)?
                        .card_types
                        .contains(&CardType::Land)
                        && let Some(count) = lands.get_mut(permanent.controller)
                    {
                        *count += 1;
                    }
                }
                let own = lands.get(controller).copied().unwrap_or(0);
                Ok(lands
                    .iter()
                    .enumerate()
                    .any(|(player, count)| player != controller && *count > own))
            }
            Condition::ControlsArtifactsAtLeast(count) => {
                let sources = self.registered_sources();
                let mut artifacts = 0usize;
                for permanent in self.permanents.values() {
                    if permanent.controller == controller
                        && self
                            .characteristics_for(&sources, permanent.id)?
                            .card_types
                            .contains(&CardType::Artifact)
                    {
                        artifacts += 1;
                    }
                }
                Ok(artifacts >= usize::from(*count))
            }
            Condition::SourceTapped(tapped) => {
                let Some(source_id) = source_id else {
                    return Err(EngineError::UnsupportedCondition);
                };
                let Some(source) = self.permanents.get(&source_id) else {
                    return Err(EngineError::UnknownPermanent);
                };
                Ok(source.tapped == *tapped)
            }
            Condition::And(conditions) => {
                for condition in conditions {
                    if !self.activation_condition_matches(condition, controller, source_id)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Condition::Or(conditions) => {
                for condition in conditions {
                    if self.activation_condition_matches(condition, controller, source_id)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Condition::Not(condition) => {
                Ok(!self.activation_condition_matches(condition, controller, source_id)?)
            }
            // CR 602.5d / XMage `TimingRule.SORCERY`: the activating player's own main phase
            // with an empty stack.
            Condition::SorcerySpeed => Ok(self.active_player == controller
                && matches!(
                    self.game.turn.phase,
                    game::Phase::PrecombatMain | game::Phase::PostcombatMain
                )
                && self.game.turn.step == game::Step::Main
                && self.stack.is_empty()),
            // "If you cast it": the source is still the battlefield object a resolving spell
            // became. A source that left the battlefield (its last known information) is not
            // modeled and fails closed.
            Condition::SourceWasCast => {
                let Some(source_id) = source_id else {
                    return Err(EngineError::UnsupportedCondition);
                };
                let card = self
                    .registered_card_on_battlefield(source_id)
                    .ok_or(EngineError::UnsupportedSourceLastKnownInformation)?;
                let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
                Ok(self.cast_permanents.get(&card) == Some(&object))
            }
            // A Class's level (CR 716.3): level 1 unless a level-up resolved for this object.
            Condition::ClassLevelIs(level) => {
                let Some(source_id) = source_id else {
                    return Err(EngineError::UnsupportedCondition);
                };
                let card = self
                    .registered_card_on_battlefield(source_id)
                    .ok_or(EngineError::UnknownPermanent)?;
                Ok(self.class_level(card)? == *level)
            }
            // "If its offspring cost was paid": the source is still the battlefield object a
            // resolving spell cast with its offspring cost became.
            Condition::OffspringPaid => {
                let Some(source_id) = source_id else {
                    return Err(EngineError::UnsupportedCondition);
                };
                let card = self
                    .registered_card_on_battlefield(source_id)
                    .ok_or(EngineError::UnsupportedSourceLastKnownInformation)?;
                let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
                Ok(self.offspring_paid.get(&card) == Some(&object))
            }
            // Ravenous's "if X is 5 or more" as its enters trigger is queued: the X the source
            // permanent's spell was cast with, while it is still that object (0 otherwise). On
            // resolution it is read from the trigger's stack object (`resolve_ability_object`).
            Condition::XAtLeast(minimum) => {
                let Some(source_id) = source_id else {
                    return Err(EngineError::UnsupportedCondition);
                };
                let card = self
                    .registered_card_on_battlefield(source_id)
                    .ok_or(EngineError::UnsupportedSourceLastKnownInformation)?;
                let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
                let x = match self.cast_x_values.get(&card) {
                    Some((cast_object, x)) if *cast_object == object => *x,
                    _ => 0,
                };
                Ok(x >= u16::from(*minimum))
            }
            Condition::SourceOnBattlefield
            | Condition::Threshold { .. }
            | Condition::ManaValueAtLeast(_)
            // Only read from a died permanent's last known information (dies triggers).
            | Condition::SourceIsNotToken
            | Condition::SourceWasCreature => Err(EngineError::UnsupportedCondition),
        }
    }

    /// Overload's "destroy each <filter>" (`Effect::DestroyEach`) for the spell's `controller`:
    /// every registered battlefield permanent matching `filter` from its current
    /// characteristics is destroyed simultaneously unless it is indestructible. Nothing is
    /// targeted, so hexproof, shroud, and protection are ignored. Unregistered legacy
    /// permanents (no definitions) and a matching commander that would be destroyed (its
    /// command-zone replacement is not modeled) fail closed.
    fn destroy_each(
        &mut self,
        controller: PlayerId,
        filter: &ObjectFilter,
    ) -> Result<(), EngineError> {
        if self
            .permanents
            .keys()
            .any(|id| self.registered_card_for(*id).is_none())
        {
            return Err(EngineError::UnsupportedTarget);
        }
        let sources = self.registered_sources();
        let mut destroyed = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card).map_err(EngineError::Game)? != game::Zone::Battlefield {
                continue;
            }
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            let characteristics = self.characteristics_for(&sources, *id)?;
            let mut view = self.card_view(*card, definition)?;
            view.card_types = characteristics.card_types.clone();
            view.subtypes = characteristics.subtypes.clone();
            let basic = definition.supertypes.contains(&crate::ir::Supertype::Basic);
            if !matches_object_filter_with_basic(&view, controller, filter, Some(basic))
                || filter.basic.is_some_and(|wanted| wanted != basic)
                || characteristics.indestructible
            {
                continue;
            }
            if self.game.card(*card).map_err(EngineError::Game)?.commander {
                return Err(EngineError::UnsupportedTarget);
            }
            destroyed.push((*card, *id));
        }
        let cards: Vec<_> = destroyed.iter().map(|(card, _)| *card).collect();
        self.game
            .destroy_permanents(&cards)
            .map_err(EngineError::Game)?;
        for (_, id) in &destroyed {
            self.events.push(Event::PermanentDestroyed(*id));
        }
        self.sync_zone_counts()
    }

    /// "Untap all creatures you control" for `controller`: every registered battlefield
    /// permanent they control whose current characteristics include creature untaps through
    /// the shared untap (stun counters and can't-untap restrictions still apply), as does
    /// every unregistered legacy creature permanent they control.
    /// Raise the Past: every creature card with mana value `maximum` or less in `controller`'s
    /// graveyard (chosen now, in graveyard order) enters untapped under their control; the
    /// caller queues the enters triggers once the spell has resolved.
    fn return_creature_cards_from_graveyard(
        &mut self,
        controller: PlayerId,
        maximum: u8,
        entry_choice: &game::EntryChoice,
    ) -> Result<(), EngineError> {
        let graveyard = game::Zone::Graveyard(game::PlayerId::new(controller as u32));
        let mut returned = Vec::new();
        for card in self.game.cards_in(graveyard).to_vec() {
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            if definition.card_types.contains(&CardType::Creature)
                && definition_mana_value(definition)? <= u32::from(maximum)
            {
                returned.push(card);
            }
        }
        for card in &returned {
            self.enter_battlefield_without_triggers(
                *card,
                controller,
                entry_choice.clone(),
                false,
            )?;
        }
        self.events.push(Event::CardsPutOntoBattlefield(returned));
        self.sync_zone_counts()
    }

    fn untap_all_controlled_creatures(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        let sources = self.registered_sources();
        let mut registered = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .game
                    .object(*card)
                    .map_err(EngineError::Game)?
                    .controller
                    != game::PlayerId::new(controller as u32)
            {
                continue;
            }
            if self
                .characteristics_for(&sources, *id)?
                .card_types
                .contains(&CardType::Creature)
            {
                registered.push((*card, *id));
            }
        }
        let registered_ids: BTreeSet<ObjectId> =
            self.registered_permanents.values().copied().collect();
        for (card, id) in registered {
            if self.game.untap(card).map_err(EngineError::Game)? {
                if let Some(permanent) = self.permanents.get_mut(&id) {
                    permanent.tapped = false;
                }
                self.events.push(Event::PermanentUntapped(id));
            }
        }
        for permanent in self.permanents.values_mut() {
            if !registered_ids.contains(&permanent.id)
                && permanent.controller == controller
                && permanent.card_types.contains(&CardType::Creature)
                && permanent.tapped
            {
                permanent.tapped = false;
                self.events.push(Event::PermanentUntapped(permanent.id));
            }
        }
        self.sync_zone_counts()
    }

    /// The number of legendary creatures `controller` controls now (XMage
    /// `LegendaryCreatureCostAdjuster`: `FilterControlledCreaturePermanent` + legendary), read
    /// from current card types and the definition's supertypes. An unregistered legacy
    /// creature has no supertypes to read, so it fails closed.
    fn legendary_creatures_controlled(&self, controller: PlayerId) -> Result<usize, EngineError> {
        let sources = self.registered_sources();
        let registered_ids: BTreeSet<ObjectId> =
            self.registered_permanents.values().copied().collect();
        if self.permanents.values().any(|permanent| {
            !registered_ids.contains(&permanent.id)
                && permanent.controller == controller
                && permanent.card_types.contains(&CardType::Creature)
        }) {
            return Err(EngineError::UnsupportedCost);
        }
        let mut count = 0;
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .game
                    .object(*card)
                    .map_err(EngineError::Game)?
                    .controller
                    != game::PlayerId::new(controller as u32)
            {
                continue;
            }
            let legendary = self.definitions.get(card).is_some_and(|definition| {
                definition
                    .supertypes
                    .contains(&crate::ir::Supertype::Legendary)
            });
            if legendary
                && self
                    .characteristics_for(&sources, *id)?
                    .card_types
                    .contains(&CardType::Creature)
            {
                count += 1;
            }
        }
        Ok(count)
    }

    /// The mana symbols `controller` must pay for a hand-activated (channel) cost: plain
    /// `Mana` symbols as printed, and `ManaReducedPerLegendaryCreature` with its generic part
    /// reduced by one per legendary creature they control (never below zero; colored symbols
    /// unchanged). `None` if the cost has a part other than mana and `DiscardSource`.
    fn hand_activation_mana(
        &self,
        cost: &Cost,
        controller: PlayerId,
    ) -> Result<Option<Vec<ManaSymbol>>, EngineError> {
        let parts = match cost {
            Cost::Composite(costs) => costs.as_slice(),
            other => std::slice::from_ref(other),
        };
        let mut symbols = Vec::new();
        for part in parts {
            match part {
                Cost::DiscardSource => {}
                Cost::Mana(mana) => symbols.extend(mana.iter().copied()),
                Cost::ManaReducedPerLegendaryCreature(mana) => {
                    let mut reduction = self.legendary_creatures_controlled(controller)?;
                    for symbol in mana {
                        match symbol {
                            ManaSymbol::Generic(amount) => {
                                let taken = usize::from(*amount).min(reduction);
                                reduction -= taken;
                                let remaining = *amount - taken as u8;
                                if remaining > 0 {
                                    symbols.push(ManaSymbol::Generic(remaining));
                                }
                            }
                            other => symbols.push(*other),
                        }
                    }
                }
                _ => return Ok(None),
            }
        }
        Ok(Some(symbols))
    }

    /// Activate a registered card's ability from its controller's hand whose cost includes
    /// "discard this card" (Channel, XMage `ChannelAbility`: zone HAND, instant timing): the
    /// card must be in `controller`'s hand; targets are chosen and validated as for other
    /// activated abilities (including protection from the card's colors); the mana is paid
    /// (`hand_activation_mana`) and the card is discarded to its owner's graveyard as costs;
    /// then the ability goes on the stack. Split second and activated-ability prohibitions
    /// apply. Failure leaves the state unchanged.
    pub fn activate_from_hand(
        &mut self,
        card: CardInstanceId,
        ability_index: usize,
        controller: PlayerId,
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        if controller >= self.players.len()
            || self
                .game
                .player(game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?
                .eliminated
        {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        let ability = definition
            .abilities
            .get(ability_index)
            .ok_or(EngineError::UnknownAbility)?
            .clone();
        if ability.kind != AbilityKind::Activated || !cost_discards_source(&ability.cost) {
            return Err(EngineError::IllegalSelection);
        }
        if self.game.zone_of(card).map_err(EngineError::Game)?
            != game::Zone::Hand(game::PlayerId::new(controller as u32))
        {
            return Err(EngineError::IllegalSelection);
        }
        if self.modifiers.named_activated_abilities_prohibited {
            return Err(EngineError::ActivatedAbilityProhibited);
        }
        if let Some(condition) = &ability.activation_condition
            && !self.activation_condition_matches(condition, controller, None)?
        {
            return Err(EngineError::ActivationConditionNotMet);
        }
        if ability.targets.is_empty() {
            if !targets.is_empty() {
                return Err(EngineError::WrongSelectionCount);
            }
        } else if targets.is_empty() {
            // No target chosen: legal only if every target spec allows zero targets.
            if ability.targets.iter().any(|spec| spec.minimum > 0) {
                return Err(EngineError::MissingTarget);
            }
        } else {
            self.validate_targets(&ability.targets, controller, targets)?;
        }
        let source_colors = definition_colors(&definition);
        self.validate_target_protection(&source_colors, targets)?;
        let symbols = self
            .hand_activation_mana(&ability.cost, controller)?
            .ok_or(EngineError::UnsupportedCost)?;
        let mut next = self.clone();
        next.spend_activation_mana(controller, &symbols)?;
        let owner = next.game.card(card).map_err(EngineError::Game)?.owner;
        next.game
            .move_card(card, game::Zone::Graveyard(owner))
            .map_err(EngineError::Game)?;
        next.events
            .push(Event::CardDiscardedAsCost(controller, card));
        let source_id = next.legacy_object_id(card)?;
        next.stack.push(StackObject {
            controller,
            source_id,
            effects: ability.effects.clone(),
            spell_card: None,
            targets: targets.to_vec(),
            target_specs: ability.targets.clone(),
            intervening_if: None,
            source_colors,
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        next.events.push(Event::AbilityPutOnStack(ability_index));
        next.queue_activation_triggers(next.stack.len() - 1)?;
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Resolve the top object, answering the target controller's optional land search
    /// (`TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield`) with `choice`.
    pub fn resolve_top_with_target_controller_search(
        &mut self,
        choice: TargetControllerSearchChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_all_choices(
            None,
            LibrarySearchChoice::FirstLegal,
            game::EntryChoice::FirstLegal,
            None,
            None,
            None,
            Some(choice),
        )
    }

    /// The searching player's answer: `search` is whether they search at all (declining
    /// skips the shuffle); `card` is the land card with a basic land type they find in their
    /// library (`None`: they search and find nothing, CR 701.19b).
    fn resolve_target_controller_search(
        &mut self,
        searcher: PlayerId,
        choice: &TargetControllerSearchChoice,
        entry_choice: game::EntryChoice,
        filter: &crate::ir::SearchLibraryFilter,
        tapped: bool,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(searcher as u32);
        if self
            .game
            .player(player)
            .map_err(EngineError::Game)?
            .eliminated
        {
            return Ok(());
        }
        if !choice.search {
            if choice.card.is_some() {
                return Err(EngineError::IllegalSelection);
            }
            self.events
                .push(Event::TargetControllerSearchDeclined(searcher));
            return Ok(());
        }
        if let Some(card) = choice.card {
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            if self.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Library(player)
                || !filter.matches(definition)
            {
                return Err(EngineError::IllegalSelection);
            }
            self.enter_battlefield_without_triggers(card, searcher, entry_choice, tapped)?;
            self.events.push(Event::CardsPutOntoBattlefield(vec![card]));
        }
        self.game
            .shuffle_library(player)
            .map_err(EngineError::Game)?;
        self.events
            .push(Event::LibrarySearchedAndShuffled(searcher));
        self.sync_zone_counts()
    }

    /// The registered battlefield Auras attached to the registered permanent `card`'s
    /// current object.
    fn auras_attached_to(&self, card: CardInstanceId) -> Result<Vec<CardInstanceId>, EngineError> {
        let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
        let mut auras = Vec::new();
        for aura in self.game.cards_in(game::Zone::Battlefield) {
            if self
                .game
                .object(*aura)
                .map_err(EngineError::Game)?
                .attached_to
                == Some(object)
            {
                auras.push(*aura);
            }
        }
        Ok(auras)
    }

    /// Triggered mana abilities of Auras attached to a permanent that was just tapped for
    /// mana (`TriggerEvent::EnchantedPermanentTappedForMana`, CR 605.1b): each resolves
    /// immediately, adding its mana to the enchanted permanent's current controller.
    fn resolve_enchanted_tapped_for_mana(
        &mut self,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        let Some(card) = self.registered_card_on_battlefield(source_id) else {
            return Ok(());
        };
        let enchanted_controller = self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .controller
            .get() as usize;
        for aura in self.auras_attached_to(card)? {
            if self
                .game
                .object(aura)
                .map_err(EngineError::Game)?
                .abilities_removed
            {
                continue;
            }
            let Some(definition) = self.definitions.get(&aura) else {
                continue;
            };
            let mut added = Vec::new();
            for ability in &definition.abilities {
                if ability.trigger.as_ref().map(|trigger| trigger.event)
                    != Some(TriggerEvent::EnchantedPermanentTappedForMana)
                {
                    continue;
                }
                for effect in &ability.effects {
                    match effect {
                        Effect::AddManaToEnchantedPermanentController { mana, amount } => {
                            added.push((ColoredMana::try_from(*mana)?, *amount));
                        }
                        // Utopia Sprawl: the color this Aura chose as it entered (none chosen:
                        // XMage's `new Mana()`, nothing is added).
                        Effect::AddManaOfChosenColorToEnchantedPermanentController { amount } => {
                            if let Some(color) = self
                                .game
                                .object(aura)
                                .map_err(EngineError::Game)?
                                .chosen_color
                            {
                                added.push((colored_mana_of(color), *amount));
                            }
                        }
                        _ => return Err(EngineError::StaticEffectCannotResolve),
                    }
                }
            }
            for (color, amount) in added {
                let pool = self.players[enchanted_controller]
                    .mana
                    .entry(color)
                    .or_default();
                *pool = pool
                    .checked_add(amount)
                    .ok_or(EngineError::ArithmeticOverflow)?;
                self.events
                    .push(Event::ManaAdded(enchanted_controller, color, amount));
            }
        }
        Ok(())
    }

    /// State-based action for Auras (CR 704.5m): a registered battlefield Aura attached to
    /// nothing, to an object that is no longer on the battlefield, or to a permanent its
    /// enchant ability doesn't allow (only "Enchant land" is modeled: a land) is put into its
    /// owner's graveyard.
    pub(crate) fn aura_state_based_actions(&mut self) -> Result<(), EngineError> {
        let sources = self.registered_sources();
        let mut illegal = Vec::new();
        for aura in self.game.cards_in(game::Zone::Battlefield).to_vec() {
            let Some(definition) = self.definitions.get(&aura) else {
                continue;
            };
            if !definition.subtypes.contains(&crate::ir::Subtype::Aura) {
                continue;
            }
            let attached = self
                .game
                .object(aura)
                .map_err(EngineError::Game)?
                .attached_to
                .and_then(|object| self.game.card_for_object(object))
                .filter(|card| self.game.zone_of(*card) == Ok(game::Zone::Battlefield));
            // Legal objects come from the Aura's own enchant ability ("Enchant land"); an
            // Aura without one can't legally be attached to anything.
            let enchants_land = definition
                .abilities
                .iter()
                .any(crate::ir::is_enchant_land_ability);
            let enchants_forest = definition
                .abilities
                .iter()
                .any(|ability| ability.effects == [Effect::EnchantForest]);
            let legal = match attached {
                Some(card) if enchants_land || enchants_forest => {
                    match self.registered_permanents.get(&card) {
                        Some(id) => {
                            let characteristics = self.characteristics_for(&sources, *id)?;
                            if enchants_land {
                                characteristics.card_types.contains(&CardType::Land)
                            } else {
                                characteristics
                                    .subtypes
                                    .contains(&crate::ir::Subtype::Forest)
                            }
                        }
                        None => false,
                    }
                }
                _ => false,
            };
            if !legal {
                illegal.push(aura);
            }
        }
        for aura in illegal {
            let id = self.legacy_object_id(aura)?;
            let owner = self.game.card(aura).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(aura, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            self.events.push(Event::PermanentPutIntoGraveyard(id));
        }
        self.sync_zone_counts()
    }

    /// Counter the spell at stack `index` (CR 701.6a): it moves from the stack to its owner's
    /// graveyard (`Event::TargetSpellCountered`). A spell that can't be countered stays
    /// (`Event::CounterPrevented`). Fails closed for a commander spell (the command-zone
    /// replacement is not modeled) and when a ward trigger refers to a higher stack index
    /// (removing the spell would shift it).
    fn counter_stack_spell(&mut self, index: usize) -> Result<(), EngineError> {
        let targeted = self.stack[index].clone();
        let spell = targeted.spell_card.ok_or(EngineError::UnsupportedTarget)?;
        if self.cant_be_countered(&targeted) {
            self.events.push(Event::CounterPrevented(spell));
            return Ok(());
        }
        if self.game.card(spell).map_err(EngineError::Game)?.commander {
            return Err(EngineError::UnsupportedRandomSpellShape);
        }
        let shifted = self.stack.iter().any(|other| {
            matches!(
                other.reference.as_deref(),
                Some(StackReference::Targeting { index: referenced, .. }) if *referenced > index
            )
        });
        if shifted {
            return Err(EngineError::UnsupportedRandomSpellShape);
        }
        self.stack.remove(index);
        let owner = self.game.card(spell).map_err(EngineError::Game)?.owner;
        self.game
            .move_card(spell, game::Zone::Graveyard(owner))
            .map_err(EngineError::Game)?;
        self.events.push(Event::TargetSpellCountered(spell));
        Ok(())
    }

    /// Whether the stack object is a spell whose card has "This spell can't be countered."
    /// (`Effect::CantBeCounteredSource`; XMage `CantBeCounteredSourceEffect` stops any
    /// `COUNTER` event for that spell while it is on the stack).
    fn cant_be_countered(&self, object: &StackObject) -> bool {
        object.cant_be_countered
            || object.spell_card.is_some_and(|spell| {
                self.definitions.get(&spell).is_some_and(|definition| {
                    definition.abilities.iter().any(|ability| {
                        ability.kind == AbilityKind::Static
                            && ability.effects.contains(&Effect::CantBeCounteredSource)
                    })
                })
            })
    }

    /// Counter the top stack object. A spell that can't be countered stays on the stack
    /// (`Event::CounterPrevented`) and resolves normally later.
    pub fn counter_top(&mut self) -> Result<(), EngineError> {
        let top = self.stack.last().ok_or(EngineError::EmptyStack)?;
        if self.cant_be_countered(top) {
            let spell = top.spell_card.ok_or(EngineError::EmptyStack)?;
            self.events.push(Event::CounterPrevented(spell));
            return Ok(());
        }
        let object = self.stack.pop().ok_or(EngineError::EmptyStack)?;
        self.finish_spell(object.spell_card)?;
        self.events.push(Event::AbilityCountered);
        Ok(())
    }

    pub fn resolve_top(&mut self, mana_choice: Option<ColoredMana>) -> Result<(), EngineError> {
        self.resolve_top_with_search_choice(mana_choice, LibrarySearchChoice::FirstLegal)
    }

    /// Resolve the top object, Belbe's Portal's put (`Effect::
    /// PutCreatureCardOfChosenTypeFromHandOntoBattlefield`), with `choice`: `None` declines
    /// (also the only answer when no creature card of the chosen type is in hand), `Some(card)`
    /// puts that card. Any other top object is `UnexpectedChosenTypePutChoice`; every other
    /// resolution path fails closed with `MissingChosenTypePutChoice`. Failure leaves the
    /// state unchanged.
    pub fn resolve_top_with_chosen_type_put(
        &mut self,
        choice: Option<CardInstanceId>,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().ok_or(EngineError::EmptyStack)?;
        if object.spell_card.is_some()
            || object.effects != [Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield]
        {
            return Err(EngineError::UnexpectedChosenTypePutChoice);
        }
        let mut next = self.clone();
        next.chosen_type_put = Some(choice);
        next.resolve_top(None)?;
        next.chosen_type_put = None;
        *self = next;
        Ok(())
    }

    pub fn resolve_top_with_search_choice(
        &mut self,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(
            mana_choice,
            search_choice,
            game::EntryChoice::FirstLegal,
            None,
            None,
            None,
        )
    }

    /// Resolve the top object answering each of its library searches in order: the first
    /// choice answers its first `SearchLibraryPut`, the rest answer each repeated search
    /// (`Effect::RepeatPreviousSearchIf`, Claim Jumper). An empty list, or a choice left
    /// unused, is `WrongSelectionCount`. Failure leaves the state unchanged.
    pub fn resolve_top_with_search_choices(
        &mut self,
        mut choices: Vec<LibrarySearchChoice>,
    ) -> Result<(), EngineError> {
        if choices.is_empty() {
            return Err(EngineError::WrongSelectionCount);
        }
        let first = choices.remove(0);
        let mut next = self.clone();
        next.repeat_search_choices = choices;
        next.resolve_top_with_search_choice(None, first)?;
        if !next.repeat_search_choices.is_empty() {
            return Err(EngineError::WrongSelectionCount);
        }
        *self = next;
        Ok(())
    }

    /// Resolve the top object, answering Commune with Dinosaurs' look-and-pick with `choice`.
    /// Every other resolution path has no answer and fails closed with `MissingLookChoice`.
    pub fn resolve_top_with_look_pick_choice(
        &mut self,
        choice: LookPickChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(
            None,
            LibrarySearchChoice::FirstLegal,
            game::EntryChoice::FirstLegal,
            None,
            None,
            Some(choice),
        )
    }

    /// Resolve the top object, answering Finale of Devastation's library/graveyard search
    /// with `choice`. Every other resolution path has no answer and fails closed with
    /// `MissingSearchChoice` if it reaches that search.
    pub fn resolve_top_with_library_or_graveyard_choice(
        &mut self,
        choice: LibraryOrGraveyardChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(
            None,
            LibrarySearchChoice::FirstLegal,
            game::EntryChoice::FirstLegal,
            None,
            Some(choice),
            None,
        )
    }

    pub fn resolve_top_with_entry_choice(
        &mut self,
        choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(
            None,
            LibrarySearchChoice::FirstLegal,
            choice,
            None,
            None,
            None,
        )
    }

    /// Resolve the top object, answering an optional "you may pay" (`DoIfCostPaid`) prompt
    /// with `pay`. Every other resolution path has no answer and fails closed with
    /// `MissingCostChoice` if it reaches such a prompt.
    pub fn resolve_top_with_cost_choice(&mut self, pay: bool) -> Result<(), EngineError> {
        self.resolve_top_with_choices(
            None,
            LibrarySearchChoice::FirstLegal,
            game::EntryChoice::FirstLegal,
            Some(pay),
            None,
            None,
        )
    }

    fn resolve_top_with_choices(
        &mut self,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
        entry_choice: game::EntryChoice,
        cost_choice: Option<bool>,
        x_search: Option<LibraryOrGraveyardChoice>,
        look_pick: Option<LookPickChoice>,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_all_choices(
            mana_choice,
            search_choice,
            entry_choice,
            cost_choice,
            x_search,
            look_pick,
            None,
        )
    }

    // Eight parameters: each resolution prompt has its own independent answer.
    #[allow(clippy::too_many_arguments)]
    fn resolve_top_with_all_choices(
        &mut self,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
        entry_choice: game::EntryChoice,
        cost_choice: Option<bool>,
        x_search: Option<LibraryOrGraveyardChoice>,
        look_pick: Option<LookPickChoice>,
        controller_search: Option<TargetControllerSearchChoice>,
    ) -> Result<(), EngineError> {
        self.require_no_pending_dies()?;
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        let mut next = self.clone();
        next.stack.pop();
        let events_before = next.events.len();
        if let Some(spell) = object.spell_card
            && !next
                .definitions
                .get(&spell)
                .ok_or(EngineError::MissingDefinition)?
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
        {
            if next.game.zone_of(spell).map_err(EngineError::Game)? == game::Zone::Stack {
                if object.targets.is_empty() {
                    let stack_object = next.game.card(spell).map_err(EngineError::Game)?.object_id;
                    let offspring = next.offspring_spells.remove(&spell) == Some(stack_object);
                    next.enter_battlefield_without_triggers(
                        spell,
                        object.controller,
                        entry_choice,
                        false,
                    )?;
                    if next.game.zone_of(spell).map_err(EngineError::Game)?
                        == game::Zone::Battlefield
                    {
                        let entered = next.game.card(spell).map_err(EngineError::Game)?.object_id;
                        next.cast_permanents.insert(spell, entered);
                        if offspring {
                            next.offspring_paid.insert(spell, entered);
                        }
                        if let Some(x) = object.x_value {
                            next.cast_x_values.insert(spell, (entered, x));
                        }
                        next.enter_with_x_counters(spell, object.x_value.unwrap_or(0))?;
                    }
                } else {
                    next.resolve_aura_spell(spell, &object, entry_choice)?;
                }
            }
        } else {
            next.resolve_ability_object(
                &object,
                mana_choice,
                search_choice,
                entry_choice,
                cost_choice,
                x_search,
                look_pick,
                controller_search,
            )?;
        }
        // A targeted adventure whose every target became illegal does not resolve (CR 608.2b):
        // it goes to its owner's graveyard, not exile (CR 715.4).
        if let Some(spell) = object.spell_card
            && next.adventure_spells.contains(&spell)
            && next.events[events_before..].last() != Some(&Event::AbilityFizzled)
        {
            next.exile_resolved_adventure(spell, object.controller)?;
        }
        next.finish_spell(object.spell_card)?;
        // Permanents that entered while the object resolved (a resolving permanent spell,
        // or cards put onto the battlefield by its effects) trigger now; their triggers go
        // on the stack once the resolved object has left it.
        next.sync_zone_counts()?;
        next.equipped_toughness_state_based_actions()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        next.saga_state_based_actions()?;
        next.planeswalker_state_based_actions()?;
        *self = next;
        Ok(())
    }

    /// Keep two-faced cards' definitions in step with their zones (CR 712.8, 715.3-4): a card
    /// that left the stack and battlefield gets its full definition back; a two-faced card on
    /// the stack or battlefield with no face chosen (its front face, or an adventurer card cast
    /// as itself) keeps only its front face. Adventure bookkeeping is dropped for cards no
    /// longer on the stack (`adventure_spells`) or no longer in exile as the same object
    /// (`adventure_exile`).
    fn sync_faces(&mut self) -> Result<(), EngineError> {
        let on_stack_or_battlefield = |state: &Self, card: CardInstanceId| {
            matches!(
                state.game.zone_of(card),
                Ok(game::Zone::Stack | game::Zone::Battlefield | game::Zone::PhasedOut)
            )
        };
        let stashed: Vec<_> = self.face_restore.keys().copied().collect();
        for card in stashed {
            if !on_stack_or_battlefield(self, card)
                && let Some(full) = self.face_restore.remove(&card)
            {
                self.definitions.insert(card, full);
            }
        }
        let unchosen: Vec<_> = self
            .definitions
            .iter()
            .filter(|(card, definition)| {
                definition.other_face.is_some() && on_stack_or_battlefield(self, **card)
            })
            .map(|(card, _)| *card)
            .collect();
        for card in unchosen {
            let full = self
                .definitions
                .get(&card)
                .cloned()
                .ok_or(EngineError::MissingDefinition)?;
            self.definitions.insert(card, full.front_face());
            self.face_restore.insert(card, full);
        }
        let mut adventure_spells = std::mem::take(&mut self.adventure_spells);
        adventure_spells.retain(|card| self.game.zone_of(*card) == Ok(game::Zone::Stack));
        self.adventure_spells = adventure_spells;
        let mut adventure_exile = std::mem::take(&mut self.adventure_exile);
        adventure_exile.retain(|card, (_, object)| {
            self.game.zone_of(*card) == Ok(game::Zone::Exile)
                && self
                    .game
                    .card(*card)
                    .is_ok_and(|instance| instance.object_id == *object)
        });
        self.adventure_exile = adventure_exile;
        Ok(())
    }

    /// Whether `controller` may cast `card` from exile after its adventure (CR 715.4): the
    /// card was exiled by its own resolving adventure that `controller` controlled, and it is
    /// still that exiled object. Only the card (never the adventure again) is cast this way.
    fn may_cast_from_adventure_exile(
        &self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<bool, EngineError> {
        let Some((allowed, object)) = self.adventure_exile.get(&card) else {
            return Ok(false);
        };
        Ok(*allowed == controller
            && self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Exile
            && self.game.card(card).map_err(EngineError::Game)?.object_id == *object)
    }

    /// A resolved adventure is exiled instead of put into its owner's graveyard (CR 715.4);
    /// its controller may cast the card from exile for as long as it remains exiled.
    fn exile_resolved_adventure(
        &mut self,
        spell: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if self.game.zone_of(spell).map_err(EngineError::Game)? != game::Zone::Stack {
            return Ok(());
        }
        self.game
            .move_card(spell, game::Zone::Exile)
            .map_err(EngineError::Game)?;
        let object = self.game.card(spell).map_err(EngineError::Game)?.object_id;
        self.sync_zone_counts()?;
        self.adventure_exile.insert(spell, (controller, object));
        self.events
            .push(Event::ExiledOnAdventure(spell, controller));
        Ok(())
    }

    /// Cast an adventurer card from its owner's hand as its adventure (CR 715.3): the spell
    /// has only the adventure's characteristics (`OtherFace::Adventure`) and its spell ability's
    /// effects. Supported adventures are sorceries (`ir::is_zoological_study_card`, untargeted;
    /// `ir::is_hare_raising_card`, targeted via `cast_adventure_targeting`), so sorcery timing
    /// applies (CR 307.1). Never from exile (an exiled adventurer card may
    /// only be cast as the card, CR 715.4) or any zone other than the owner's hand. Like
    /// `cast_spell`, the mana cost is not paid. A card with no adventure is `NoAdventure`.
    /// Failure leaves the state unchanged.
    pub fn cast_adventure(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        self.cast_adventure_targeting(card, controller, Vec::new())
    }

    /// `cast_adventure` with the adventure's targets chosen as it is put on the stack (CR
    /// 601.2c; Hare Raising, `ir::is_hare_raising_card`): validated like
    /// `cast_spell_with_x`'s (count, filter, zone, hexproof/shroud, protection from the
    /// adventure's colors), and ward triggers are queued. An untargeted adventure takes no
    /// targets (`WrongSelectionCount`); a targeted one needs them (`MissingTarget`). Failure
    /// leaves the state unchanged.
    pub fn cast_adventure_targeting(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        targets: Vec<ObjectId>,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_split_second()?;
        self.require_cast_permitted(controller)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        let adventure = definition
            .adventure_face()
            .cloned()
            .ok_or(EngineError::NoAdventure)?;
        let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
        if owner != game::PlayerId::new(controller as u32)
            || self.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Hand(owner)
        {
            return Err(EngineError::IllegalSelection);
        }
        if adventure.card_types.contains(&CardType::Sorcery) {
            self.require_sorcery_timing(controller)?;
        }
        let [ability] = adventure.abilities.as_slice() else {
            return Err(EngineError::UnknownAbility);
        };
        if ability.kind != AbilityKind::Spell {
            return Err(EngineError::UnknownAbility);
        }
        let specs = ability.targets.clone();
        let effects = ability.effects.clone();
        let source_colors = if specs.is_empty() {
            if !targets.is_empty() {
                return Err(EngineError::WrongSelectionCount);
            }
            Vec::new()
        } else {
            if !crate::ir::is_hare_raising_card(&adventure) {
                return Err(EngineError::UnknownAbility);
            }
            if targets.is_empty() {
                return Err(EngineError::MissingTarget);
            }
            self.validate_targets(&specs, controller, &targets)?;
            self.validate_stack_object_targets(&effects, &specs, &targets)?;
            let colors = definition_colors(&adventure);
            self.validate_target_protection(&colors, &targets)?;
            colors
        };
        let targeted = !specs.is_empty();
        let mut next = self.clone();
        next.face_restore.insert(card, definition);
        next.definitions.insert(card, adventure);
        next.game
            .move_card(card, game::Zone::Stack)
            .map_err(EngineError::Game)?;
        next.game
            .object_mut(card)
            .map_err(EngineError::Game)?
            .controller = game::PlayerId::new(controller as u32);
        next.adventure_spells.insert(card);
        // Untargeted adventures keep the legacy placeholder source (unchanged behavior).
        let source_id = if targeted {
            next.legacy_object_id(card)?
        } else {
            1
        };
        next.stack.push(StackObject {
            controller,
            source_id,
            effects,
            spell_card: Some(card),
            targets,
            target_specs: specs,
            intervening_if: None,
            source_colors,
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        next.events.push(Event::AdventureCast(card, controller));
        next.events.push(Event::SpellPutOnStack(card, controller));
        if targeted {
            next.queue_ward_triggers(next.stack.len() - 1)?;
        }
        next.queue_spell_cast_triggers(card, controller)?;
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Resolve the top object, Zoological Study (`Effect::MillThenReturnCreatureMilledToHand`),
    /// returning milled creature card `choice`. The choice is required when two or more creature
    /// cards were milled (`resolve_top` then fails closed with `MissingMilledCreatureChoice`)
    /// and must be one of them; with exactly one, it may be given and must be that card; with
    /// none, no choice may be given. Any other top object is `UnexpectedMilledCreatureChoice`.
    /// Failure leaves the state unchanged.
    /// Resolve the top object, a scry 1 (`Effect::Scry`, Valley Questcaller), putting the
    /// looked-at card on the bottom of the library (`to_bottom`) or leaving it on top. Any
    /// other top object is `UnexpectedScryChoice`. Failure leaves the state unchanged.
    pub fn resolve_top_with_scry_choice(&mut self, to_bottom: bool) -> Result<(), EngineError> {
        let object = self.stack.last().ok_or(EngineError::EmptyStack)?;
        if !object
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::Scry { .. }))
        {
            return Err(EngineError::UnexpectedScryChoice);
        }
        let mut next = self.clone();
        next.scry_choice = Some(to_bottom);
        next.resolve_top(None)?;
        next.scry_choice = None;
        *self = next;
        Ok(())
    }

    /// Resolve the top object, Sylvan Library's draw-step trigger
    /// (`Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards`), with the controller's answers. Any
    /// other top object is `UnexpectedSylvanLibraryChoice`. Failure leaves the state unchanged.
    pub fn resolve_top_with_sylvan_library_choice(
        &mut self,
        choice: SylvanLibraryChoice,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().ok_or(EngineError::EmptyStack)?;
        if !object
            .effects
            .contains(&Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards)
        {
            return Err(EngineError::UnexpectedSylvanLibraryChoice);
        }
        let mut next = self.clone();
        next.sylvan_library_choice = Some(choice);
        next.resolve_top(None)?;
        next.sylvan_library_choice = None;
        *self = next;
        Ok(())
    }

    /// Second Harvest (XMage `SecondHarvestEffect`): for each token `controller` controls on
    /// resolution (battlefield order), create a token copy under their control. A token made
    /// from a `TokenDefinition` is copied by creating that token again (one creation per
    /// copied token, so token doublers apply to each); a token copy of a card (Vaultborn
    /// Tyrant, eternalize) is copied from its definition and color override, failing closed
    /// under a doubler (`create_token_copy`). A token whose definition is temporarily
    /// rewritten (a transformed face or gained abilities) fails closed.
    fn copy_each_controlled_token(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let mut tokens = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            if self.game.is_token(*card)
                && self
                    .game
                    .object(*card)
                    .map_err(EngineError::Game)?
                    .controller
                    == player
            {
                tokens.push(*card);
            }
        }
        for token in tokens {
            if self.face_restore.contains_key(&token) || self.gained_restore.contains_key(&token) {
                return Err(EngineError::UnsupportedTokenCopy);
            }
            if let Some(definition) = self.token_definitions.get(&token).cloned() {
                for created in self.create_tokens_returning(&definition, 1, controller)? {
                    self.events.push(Event::TokenCopyCreated(created, token));
                }
            } else {
                let definition = self
                    .definitions
                    .get(&token)
                    .ok_or(EngineError::MissingDefinition)?
                    .clone();
                let colors = self.color_overrides.get(&token).cloned();
                self.create_token_copy(token, definition, colors, controller)?;
            }
        }
        Ok(())
    }

    /// For the Common Good (`ir::is_for_the_common_good_card`), its single target already
    /// checked legal: create X token copies of the target in one creation (a token made from a
    /// `TokenDefinition` is created again, so a token doubler doubles the batch once; a token
    /// copy of a card is copied from its definition, failing closed under a doubler; a token
    /// with a temporarily rewritten definition fails closed), then each token the controller
    /// controls gains indestructible until the controller's next turn (the set fixed now, CR
    /// 611.2c), then the controller gains 1 life per token they control.
    fn resolve_for_the_common_good(&mut self, object: &StackObject) -> Result<(), EngineError> {
        if object.effects
            != [
                Effect::CreateXTokenCopiesOfTarget,
                Effect::ControlledTokensGainIndestructibleUntilYourNextTurn,
                Effect::GainLifePerControlledToken,
            ]
            || object.targets.len() != 1
        {
            return Err(EngineError::UnsupportedTarget);
        }
        let x = object.x_value.ok_or(EngineError::MissingXChoice)?;
        let controller = object.controller;
        let target = self
            .registered_card_on_battlefield(object.targets[0])
            .ok_or(EngineError::UnknownPermanent)?;
        self.create_token_copies_of(target, x, controller)?;
        let player = game::PlayerId::new(controller as u32);
        let mut tokens = Vec::new();
        for card in self.game.cards_in(game::Zone::Battlefield) {
            if self.game.is_token(*card)
                && self
                    .game
                    .object(*card)
                    .map_err(EngineError::Game)?
                    .controller
                    == player
            {
                tokens.push(*card);
            }
        }
        for token in &tokens {
            self.game
                .grant_keyword_until_next_turn_of(*token, Keyword::Indestructible, player)
                .map_err(EngineError::Game)?;
            let id = self.legacy_object_id(*token)?;
            self.events.push(Event::KeywordGranted(
                id,
                Keyword::Indestructible,
                crate::ir::Duration::UntilYourNextTurn,
            ));
        }
        let gained = i32::try_from(tokens.len()).map_err(|_| EngineError::ArithmeticOverflow)?;
        let resources_before = self.players.clone();
        self.players[controller].life = self.players[controller]
            .life
            .checked_add(gained)
            .ok_or(EngineError::ArithmeticOverflow)?;
        self.sync_player_resources(&resources_before)?;
        Ok(())
    }

    /// Sylvan Library's effect for `controller` (XMage `SylvanLibraryEffect`): with a `draw`
    /// answer, draw two, then the chosen `min(2, n)` cards among the `n` cards in their hand
    /// drawn this turn are each kept by paying 4 life (requires at least 4 life and allowed
    /// life payment, checked per card as XMage does) or put on top of the library in the
    /// answer's order. A replaced draw fails closed (no supported card replaces draws here).
    fn resolve_sylvan_library(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        let choice = self
            .sylvan_library_choice
            .take()
            .ok_or(EngineError::MissingSylvanLibraryChoice)?;
        if !choice.draw {
            if !choice.chosen.is_empty() {
                return Err(EngineError::IllegalSelection);
            }
            return Ok(());
        }
        if self.modifiers.replace_draw {
            return Err(EngineError::UnsupportedCondition);
        }
        self.draw_cards(controller, 2)?;
        self.sync_zone_counts()?;
        let player = game::PlayerId::new(controller as u32);
        let hand = self.game.cards_in(game::Zone::Hand(player)).to_vec();
        let drawn: Vec<CardInstanceId> = hand
            .iter()
            .copied()
            .filter(|card| self.game.drawn_this_turn().contains(card))
            .collect();
        let required = drawn.len().min(2);
        if choice.chosen.len() != required
            || choice.chosen.iter().any(|(card, _)| !drawn.contains(card))
            || (required == 2 && choice.chosen[0].0 == choice.chosen[1].0)
        {
            return Err(EngineError::IllegalSelection);
        }
        let mut put_back = Vec::new();
        for (card, pay) in &choice.chosen {
            if *pay {
                let prohibited = self
                    .game
                    .player(player)
                    .map_err(EngineError::Game)?
                    .life_payments_prohibited;
                if self.players[controller].life < 4 || prohibited {
                    return Err(EngineError::CannotPayLife);
                }
                self.players[controller].life -= 4;
                self.sync_controller_life_to_game(controller)?;
                self.events
                    .push(Event::LifePaidToKeepCard(controller, *card));
            } else {
                put_back.push(*card);
            }
        }
        for card in put_back {
            self.game
                .move_card(card, game::Zone::Library(player))
                .map_err(EngineError::Game)?;
            self.events
                .push(Event::CardPutOnTopOfLibrary(controller, card));
        }
        self.sync_zone_counts()
    }

    pub fn resolve_top_with_milled_creature_choice(
        &mut self,
        choice: CardInstanceId,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().ok_or(EngineError::EmptyStack)?;
        if !object
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::MillThenReturnCreatureMilledToHand { .. }))
        {
            return Err(EngineError::UnexpectedMilledCreatureChoice);
        }
        let mut next = self.clone();
        next.milled_creature_choice = Some(choice);
        next.resolve_top(None)?;
        next.milled_creature_choice = None;
        *self = next;
        Ok(())
    }

    /// Resolve Zoological Study's effect for `controller` (XMage `ZoologicalStudyEffect`): mill
    /// up to `count`, then return the single milled creature card, or the chosen one of two or
    /// more (`milled_creature_choice`), from the graveyard to its owner's hand.
    fn mill_then_return_creature(
        &mut self,
        controller: PlayerId,
        count: u8,
    ) -> Result<(), EngineError> {
        let answer = self.milled_creature_choice.take();
        let player = game::PlayerId::new(controller as u32);
        let milled = self
            .game
            .mill_up_to(player, usize::from(count))
            .map_err(EngineError::Game)?;
        self.sync_zone_counts()?;
        self.events
            .push(Event::CardsMilled(controller, milled.clone()));
        let mut creatures = Vec::new();
        for card in &milled {
            let owner = self.game.card(*card).map_err(EngineError::Game)?.owner;
            if self.game.zone_of(*card).map_err(EngineError::Game)? == game::Zone::Graveyard(owner)
                && self
                    .definitions
                    .get(card)
                    .ok_or(EngineError::MissingDefinition)?
                    .card_types
                    .contains(&CardType::Creature)
            {
                creatures.push(*card);
            }
        }
        let returned = match (creatures.as_slice(), answer) {
            ([], None) => None,
            ([], Some(_)) => return Err(EngineError::IllegalSelection),
            ([only], None) => Some(*only),
            ([only], Some(card)) if card == *only => Some(card),
            (_, None) => return Err(EngineError::MissingMilledCreatureChoice),
            (_, Some(card)) if creatures.contains(&card) => Some(card),
            (_, Some(_)) => return Err(EngineError::IllegalSelection),
        };
        if let Some(card) = returned {
            let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(card, game::Zone::Hand(owner))
                .map_err(EngineError::Game)?;
            self.sync_zone_counts()?;
            self.events.push(Event::MilledCreatureReturned(card));
        }
        Ok(())
    }

    fn finish_spell(&mut self, spell: Option<CardInstanceId>) -> Result<(), EngineError> {
        if let Some(spell) = spell
            && self.game.zone_of(spell).map_err(EngineError::Game)? == game::Zone::Stack
        {
            let owner = self.game.card(spell).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(spell, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            self.sync_zone_counts()?;
        }
        Ok(())
    }

    pub fn end_turn(&mut self) {
        if !self.definitions.is_empty() {
            self.game.turn.number = u64::from(self.turn);
            self.game.turn.active_player = game::PlayerId::new(self.active_player as u32);
            self.game
                .finish_turn()
                .expect("registered legacy game has valid turn state");
        }
        for permanent in self.permanents.values_mut() {
            if permanent.trample_until_turn == Some(self.turn) {
                permanent.trample_until_turn = None;
                self.events
                    .push(Event::KeywordExpired(permanent.id, Keyword::Trample));
            }
        }
        self.attacking.clear();
        self.blocking.clear();
        self.ability_resolutions_this_turn.clear();
        self.once_per_turn_triggered.clear();
        // Conditional mana empties with the pool (CR 500.4).
        for player in &mut self.players {
            player.conditional_mana.clear();
        }
        self.turn += 1;
        self.active_player = if self.definitions.is_empty() {
            (self.active_player + 1) % self.players.len()
        } else {
            self.game.turn.active_player.get() as usize
        };
        // "Until your next turn" ends as that player's next turn begins (CR 611.2b).
        if !self.definitions.is_empty() {
            self.game
                .end_keywords_until_next_turn_of(game::PlayerId::new(self.active_player as u32))
                .expect("registered legacy game has valid battlefield objects");
        }
        if self.protected_players.remove(&self.active_player) {
            self.events
                .push(Event::PlayerProtectionEnded(self.active_player));
        }
    }

    /// Empty every player's mana pool (CR 500.4: unused mana empties at the end of each step
    /// and phase): the pool, restricted and conditional mana, and the shared game's pool.
    /// Returns the amount of mana each player lost, by player.
    pub fn empty_mana_pools(&mut self) -> Result<Vec<u32>, EngineError> {
        let mut lost = Vec::with_capacity(self.players.len());
        for (index, player) in self.players.iter_mut().enumerate() {
            let amount = player
                .mana
                .values()
                .map(|amount| u32::from(*amount))
                .sum::<u32>()
                + u32::from(player.restricted_mana)
                + player.conditional_mana.len() as u32;
            lost.push(amount);
            player.mana.clear();
            player.restricted_mana = 0;
            player.conditional_mana.clear();
            if !self.definitions.is_empty() {
                let shared = self
                    .game
                    .player_mut(game::PlayerId::new(index as u32))
                    .map_err(EngineError::Game)?;
                shared.mana_pool.clear();
                shared.restricted_colorless = 0;
            }
        }
        Ok(lost)
    }

    /// The player-loss state-based actions (CR 704.5a-c): every player still in the game with
    /// 0 or less life, who attempted to draw from an empty library since the last check, or
    /// with 10 or more poison counters, or dealt 21 or more combat damage by one commander (CR
    /// 704.5u, `commander_damage`) loses the game. Returns the players who lost, in turn
    /// order. (A player who leaves a multiplayer game takes nothing with them here: CR
    /// 800.4a's removal of their objects is not modeled, so callers must not rely on it.)
    pub fn check_player_losses(&mut self) -> Result<Vec<PlayerId>, EngineError> {
        let mut lost = Vec::new();
        for index in 0..self.players.len() {
            let player_id = game::PlayerId::new(index as u32);
            let shared = self.game.player(player_id).map_err(EngineError::Game)?;
            if shared.eliminated {
                continue;
            }
            let legacy = &self.players[index];
            let commander_lethal = self
                .commander_damage
                .iter()
                .any(|(player, _, total)| *player == index && *total >= COMMANDER_DAMAGE_LETHAL);
            if legacy.life <= 0
                || legacy.attempted_empty_draw
                || shared.poison >= 10
                || commander_lethal
            {
                self.game
                    .player_mut(player_id)
                    .map_err(EngineError::Game)?
                    .eliminated = true;
                self.events.push(Event::PlayerLostGame(index));
                lost.push(index);
            }
        }
        Ok(lost)
    }

    pub fn permanent_characteristics(
        &self,
        card: &CardDefinition,
        source_id: ObjectId,
        permanent_id: ObjectId,
    ) -> Result<PermanentCharacteristics, EngineError> {
        self.characteristics_for(&[(source_id, card)], permanent_id)
    }

    /// Derive battlefield characteristics from all supplied source definitions.
    /// Departed sources do not contribute continuous effects.
    pub fn characteristics_for(
        &self,
        sources: &[(ObjectId, &CardDefinition)],
        permanent_id: ObjectId,
    ) -> Result<PermanentCharacteristics, EngineError> {
        self.characteristics_with_cda(sources, permanent_id, true)
    }

    /// The base power/toughness a characteristic-defining ability of `permanent_id` sets
    /// (layer 7a, `Effect::SetBasePowerToughnessSourcePerCount`), if it has one with its
    /// abilities: the count of permanents its controller controls that are creatures
    /// (Burrowguard Mentor) or not lands (Regal Bunnicorn) under every type-changing effect.
    /// The counted permanents' card types never depend on power/toughness, so they are read
    /// without applying characteristic-defining abilities (no recursion).
    fn cda_power_toughness(
        &self,
        sources: &[(ObjectId, &CardDefinition)],
        permanent_id: ObjectId,
        controller: PlayerId,
    ) -> Result<Option<i32>, EngineError> {
        if self.modifiers.source_abilities_removed
            || self
                .modifiers
                .abilities_removed_from
                .contains(&permanent_id)
            || self.registered_source_lost_abilities(permanent_id)
        {
            return Ok(None);
        }
        let Some(count) = sources
            .iter()
            .filter(|(source_id, _)| *source_id == permanent_id)
            .flat_map(|(_, card)| card.abilities.iter())
            .filter(|ability| ability.kind == AbilityKind::Static)
            .flat_map(|ability| ability.effects.iter())
            .find_map(|effect| match effect {
                Effect::SetBasePowerToughnessSourcePerCount { count } => Some(*count),
                _ => None,
            })
        else {
            return Ok(None);
        };
        let mut total = 0usize;
        for (id, other) in &self.permanents {
            if other.controller != controller {
                continue;
            }
            let types = self
                .characteristics_with_cda(sources, *id, false)?
                .card_types;
            let counted = match count {
                crate::ir::PowerToughnessCount::CreaturesYouControl => {
                    types.contains(&CardType::Creature)
                }
                crate::ir::PowerToughnessCount::NonlandPermanentsYouControl => {
                    !types.contains(&CardType::Land)
                }
            };
            if counted {
                total += 1;
            }
        }
        i32::try_from(total)
            .map(Some)
            .map_err(|_| EngineError::ArithmeticOverflow)
    }

    fn characteristics_with_cda(
        &self,
        sources: &[(ObjectId, &CardDefinition)],
        permanent_id: ObjectId,
        apply_cda: bool,
    ) -> Result<PermanentCharacteristics, EngineError> {
        let permanent = self
            .permanents
            .get(&permanent_id)
            .ok_or(EngineError::UnknownPermanent)?;
        let mut result = PermanentCharacteristics {
            card_types: permanent.card_types.clone(),
            subtypes: permanent.subtypes.clone(),
            power: permanent.power,
            toughness: permanent.toughness,
            indestructible: false,
            haste: false,
            first_strike: false,
            double_strike: false,
            flying: false,
            reach: false,
            trample: permanent.trample_until_turn == Some(self.turn),
            combat_damage_draw: 0,
            vigilance: false,
            protection_from: Vec::new(),
            hexproof: false,
            menace: false,
            cant_be_blocked: false,
            toxic: 0,
            lifelink: false,
        };
        // Layer 7a: a characteristic-defining power/toughness ability sets the base first.
        if apply_cda
            && let Some(value) =
                self.cda_power_toughness(sources, permanent_id, permanent.controller)?
        {
            result.power = value;
            result.toughness = value;
        }
        // Displaced Dinosaurs' entry animation on this object (already in `card_view`'s types
        // and power/toughness): a later-timestamped Bello animation overrides its base
        // power/toughness (layer 7b), an earlier one doesn't.
        let entry_animated = self
            .registered_card_on_battlefield(permanent_id)
            .and_then(|card| self.game.object(card).ok())
            .is_some_and(|object| !object.entry_animations.is_empty());
        // Keyword grants to creatures (layer 6) apply after every type-changing effect
        // (layer 4), so a permanent animated into a creature also gains them.
        let mut creature_grants = Vec::new();
        // Basic land types every land gains (layer 4, Yavimaya, Cradle of Growth).
        let mut land_types = Vec::new();
        // Colorless-creature anthems of this permanent's controller (layer 7c, Forsaken
        // Monument), applied after every type-changing effect.
        let mut colorless_boosts: Vec<(i32, i32)> = Vec::new();
        // Creature anthems of this permanent's controller (layer 7c, The Immortal Sun).
        let mut creature_boosts: Vec<(i32, i32)> = Vec::new();
        // Rabbit/Bat/Bird/Mouse anthems of this permanent's controller (Valley Questcaller).
        let mut tribal_boosts: Vec<(i32, i32)> = Vec::new();
        for (source_id, card) in sources {
            // Only static abilities contribute below; a source without one (most tokens) is
            // skipped before the battlefield lookup. Same result, much less work per call on
            // token-heavy boards.
            if !card
                .abilities
                .iter()
                .any(|ability| ability.kind == AbilityKind::Static)
            {
                continue;
            }
            let Some(source) = self.permanents.get(source_id) else {
                continue;
            };
            for ability in &card.abilities {
                if ability.kind != AbilityKind::Static
                    || self.modifiers.source_abilities_removed
                    || self.modifiers.abilities_removed_from.contains(source_id)
                {
                    continue;
                }
                for effect in &ability.effects {
                    if let Effect::AllLandsHaveBasicLandType { subtype } = effect {
                        // A registered source that lost all its abilities adds nothing.
                        if !self.registered_source_lost_abilities(*source_id) {
                            land_types.push(subtype.clone());
                        }
                        continue;
                    }
                    if let Effect::BoostColorlessCreaturesYouControl { power, toughness } = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                        {
                            colorless_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    // Conqueror's Flail (layer 7c): the permanent it is attached to gets +N/+N,
                    // N the colors among permanents the Flail's controller controls.
                    if let Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && let Some(equipment) = self.registered_card_on_battlefield(*source_id)
                            && let Some(equipped) =
                                self.registered_card_on_battlefield(permanent_id)
                            && self
                                .game
                                .object(equipment)
                                .map_err(EngineError::Game)?
                                .attached_to
                                == Some(
                                    self.game
                                        .card(equipped)
                                        .map_err(EngineError::Game)?
                                        .object_id,
                                )
                        {
                            let colors = i32::try_from(
                                self.colors_among_permanents_controlled(source.controller)?,
                            )
                            .map_err(|_| EngineError::ArithmeticOverflow)?;
                            creature_boosts.push((colors, colors));
                        }
                        continue;
                    }
                    // Skullclamp (layer 7c): the creature it is attached to gets the boost.
                    if let Effect::BoostEquippedCreature { power, toughness } = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && let Some(equipment) = self.registered_card_on_battlefield(*source_id)
                            && let Some(equipped) =
                                self.registered_card_on_battlefield(permanent_id)
                            && self
                                .game
                                .object(equipment)
                                .map_err(EngineError::Game)?
                                .attached_to
                                == Some(
                                    self.game
                                        .card(equipped)
                                        .map_err(EngineError::Game)?
                                        .object_id,
                                )
                        {
                            creature_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    // The Construct token (layer 7c): +1/+1 for each artifact its controller
                    // controls, itself included.
                    if let Effect::BoostSourcePerArtifactYouControl = effect {
                        if *source_id == permanent_id
                            && !self.registered_source_lost_abilities(*source_id)
                        {
                            let artifacts = i32::try_from(
                                self.permanents
                                    .values()
                                    .filter(|other| {
                                        other.controller == source.controller
                                            && other.card_types.contains(&CardType::Artifact)
                                    })
                                    .count(),
                            )
                            .map_err(|_| EngineError::ArithmeticOverflow)?;
                            creature_boosts.push((artifacts, artifacts));
                        }
                        continue;
                    }
                    // Jetmir (layers 6 and 7c): every creature its controller controls, by
                    // how many creatures that player controls (after type-changing effects).
                    if let Effect::TieredControlledCreatureAnthem { step } = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                            && *step > 0
                        {
                            let creatures = self
                                .permanents
                                .values()
                                .filter(|other| {
                                    other.controller == source.controller
                                        && other.card_types.contains(&CardType::Creature)
                                })
                                .count();
                            let level = (creatures / usize::from(*step)).min(3);
                            if level > 0 {
                                creature_boosts.push((
                                    i32::try_from(level)
                                        .map_err(|_| EngineError::ArithmeticOverflow)?,
                                    0,
                                ));
                                creature_grants.push(Keyword::Vigilance);
                            }
                            if level > 1 {
                                creature_grants.push(Keyword::Trample);
                            }
                            if level > 2 {
                                creature_grants.push(Keyword::DoubleStrike);
                            }
                        }
                        continue;
                    }
                    if let Effect::BoostCreaturesYouControl { power, toughness } = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                        {
                            creature_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    // Valley Questcaller (layer 7c): other Rabbits, Bats, Birds, and Mice its
                    // controller controls, checked after type-changing effects.
                    if let Effect::BoostOtherControlledRabbitsBatsBirdsMice { power, toughness } =
                        effect
                    {
                        if !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                            && *source_id != permanent_id
                        {
                            tribal_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    // Caretaker's Talent level 3 (layer 7c): creature tokens its controller
                    // controls, while the Class is at least that level.
                    if let Effect::BoostCreatureTokensYouControlAtClassLevel {
                        level,
                        power,
                        toughness,
                    } = effect
                    {
                        let leveled = match self.registered_card_on_battlefield(*source_id) {
                            Some(card) => self.class_level(card)? >= *level,
                            None => false,
                        };
                        if leveled
                            && !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                            && permanent.token
                        {
                            creature_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    // Pollen-Shield Hare (layer 7c): creature tokens its controller controls.
                    if let Effect::BoostCreatureTokensYouControl { power, toughness } = effect {
                        if !self.registered_source_lost_abilities(*source_id)
                            && permanent.controller == source.controller
                            && permanent.token
                        {
                            creature_boosts.push((*power, *toughness));
                        }
                        continue;
                    }
                    if let Effect::StaticSourceKeyword { keyword } = effect {
                        if *source_id == permanent_id {
                            result.add_keyword(*keyword);
                        }
                        continue;
                    }
                    if let Effect::GrantKeywordToCreatures {
                        keyword,
                        controller,
                    } = effect
                    {
                        // A registered source that lost all its abilities grants nothing.
                        let removed = self
                            .registered_card_on_battlefield(*source_id)
                            .and_then(|card| self.game.object(card).ok())
                            .is_some_and(|object| object.abilities_removed);
                        let controller_matches = match controller {
                            ControllerPredicate::You => permanent.controller == source.controller,
                            ControllerPredicate::Opponent => {
                                permanent.controller != source.controller
                            }
                            ControllerPredicate::Any => true,
                        };
                        if !removed && controller_matches {
                            creature_grants.push(*keyword);
                        }
                        continue;
                    }
                    let Effect::AnimatePermanents {
                        condition,
                        filter,
                        power,
                        toughness,
                        subtype,
                        keywords,
                        combat_damage_draw,
                    } = effect
                    else {
                        continue;
                    };
                    if !turn_condition_matches(*condition, source.controller, self.active_player)
                        || !matches_filter(permanent, source.controller, filter)
                    {
                        continue;
                    }
                    if !result.card_types.contains(&CardType::Creature) {
                        result.card_types.push(CardType::Creature);
                    }
                    if !result.subtypes.contains(subtype) {
                        result.subtypes.push(subtype.clone());
                    }
                    // Both set base power/toughness in layer 7b, in timestamp order (CR 613.7):
                    // the animated object's entry animation is timestamped as it entered, the
                    // static animation as its source entered. Legacy ids follow entry order.
                    if !entry_animated || *source_id > permanent_id {
                        result.power = *power;
                        result.toughness = *toughness;
                    }
                    for keyword in keywords {
                        result.add_keyword(*keyword);
                    }
                    result.combat_damage_draw = *combat_damage_draw;
                }
            }
        }
        if result.card_types.contains(&CardType::Land) {
            for subtype in land_types {
                if !result.subtypes.contains(&subtype) {
                    result.subtypes.push(subtype);
                }
            }
        }
        if result.card_types.contains(&CardType::Creature) {
            for keyword in creature_grants {
                result.add_keyword(keyword);
            }
        }
        if result.card_types.contains(&CardType::Creature)
            && crate::ir::has_questcaller_type(&result.subtypes)
        {
            creature_boosts.extend(tribal_boosts);
        }
        if result.card_types.contains(&CardType::Creature) {
            for (power, toughness) in creature_boosts {
                result.power = result
                    .power
                    .checked_add(power)
                    .ok_or(EngineError::ArithmeticOverflow)?;
                result.toughness = result
                    .toughness
                    .checked_add(toughness)
                    .ok_or(EngineError::ArithmeticOverflow)?;
            }
        }
        if !colorless_boosts.is_empty() && result.card_types.contains(&CardType::Creature) {
            // An unregistered legacy permanent has no known colors: fail closed.
            if self.registered_card_on_battlefield(permanent_id).is_none() {
                return Err(EngineError::UnsupportedTarget);
            }
            if self.object_colors(permanent_id).is_empty() {
                for (power, toughness) in colorless_boosts {
                    result.power = result
                        .power
                        .checked_add(power)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                    result.toughness = result
                        .toughness
                        .checked_add(toughness)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                }
            }
        }
        // Keywords granted until end of turn live on the registered card's current object.
        if let Some(card) = self.registered_card_for(permanent_id)
            && let Ok(object) = self.game.object(card)
        {
            for keyword in object
                .granted_keywords
                .iter()
                .chain(object.keywords_until_next_turn_of.keys())
            {
                result.add_keyword(*keyword);
            }
            // "Gets +X/+Y until end of turn" (layer 7c) after every setting effect.
            if let Some((power, toughness)) = object.boost_until_end_of_turn {
                result.power = result
                    .power
                    .checked_add(power)
                    .ok_or(EngineError::ArithmeticOverflow)?;
                result.toughness = result
                    .toughness
                    .checked_add(toughness)
                    .ok_or(EngineError::ArithmeticOverflow)?;
            }
        }
        result.power = result
            .power
            .checked_add(i32::from(permanent.plus_one_counters))
            .ok_or(EngineError::ArithmeticOverflow)?;
        result.toughness = result
            .toughness
            .checked_add(i32::from(permanent.plus_one_counters))
            .ok_or(EngineError::ArithmeticOverflow)?;
        Ok(result)
    }

    /// Whether a battlefield permanent could be declared as an attacker now (CR 508.1a): it is
    /// an untapped creature controlled by the active player that has been under that player's
    /// control continuously since their most recent turn began, or has haste (CR 302.6).
    /// Characteristics include every registered continuous effect.
    pub fn can_attack(&self, permanent_id: ObjectId) -> Result<bool, EngineError> {
        let permanent = self
            .permanents
            .get(&permanent_id)
            .ok_or(EngineError::UnknownPermanent)?;
        let characteristics = self.characteristics_for(&self.registered_sources(), permanent_id)?;
        Ok(self.can_attack_with(permanent, &characteristics))
    }

    pub(crate) fn can_attack_with(
        &self,
        permanent: &Permanent,
        characteristics: &PermanentCharacteristics,
    ) -> bool {
        permanent.controller == self.active_player
            && !permanent.tapped
            && characteristics.card_types.contains(&CardType::Creature)
            && (!permanent.summoning_sick || characteristics.haste)
    }

    /// Check a proposed creature block, not attack declaration or combat assignment.
    pub fn can_block(
        &self,
        sources: &[(ObjectId, &CardDefinition)],
        attacker_id: ObjectId,
        blocker_id: ObjectId,
    ) -> Result<bool, EngineError> {
        let attacker = self
            .permanents
            .get(&attacker_id)
            .ok_or(EngineError::UnknownPermanent)?;
        let blocker = self
            .permanents
            .get(&blocker_id)
            .ok_or(EngineError::UnknownPermanent)?;
        let attacking = self.characteristics_for(sources, attacker_id)?;
        let blocking = self.characteristics_for(sources, blocker_id)?;
        // Protection (CR 702.16e): an attacker can't be blocked by creatures of a color it has
        // protection from. A protected creature can still block (that is not restricted).
        let blocker_colors = self.object_colors(blocker_id);
        // "Can't block this turn" (Untimely Malfunction) lives on the registered object.
        let cant_block = self
            .registered_card_on_battlefield(blocker_id)
            .map(|card| {
                self.game
                    .object(card)
                    .map(|object| object.cant_block_this_turn)
            })
            .transpose()
            .map_err(EngineError::Game)?
            .unwrap_or(false);
        Ok(attacker.controller != blocker.controller
            && !cant_block
            && !blocker.tapped
            && attacking.card_types.contains(&CardType::Creature)
            && blocking.card_types.contains(&CardType::Creature)
            && !attacking.cant_be_blocked
            && (!attacking.flying || blocking.flying || blocking.reach)
            && !attacking
                .protection_from
                .iter()
                .any(|color| blocker_colors.contains(color)))
    }

    /// Declare blockers (CR 509.1): the whole declaration must be legal (`validate_blocks`);
    /// the blocking creatures are recorded (each once) so "blocking creature" target
    /// predicates (`ObjectFilter::combat`) see them during the combat phase. Failure leaves the
    /// state unchanged.
    pub fn declare_blockers(&mut self, blocks: &[(ObjectId, ObjectId)]) -> Result<(), EngineError> {
        self.validate_blocks(blocks)?;
        for (attacker, _) in blocks {
            if !self.attacking.contains(attacker) {
                return Err(EngineError::InvalidAttack);
            }
        }
        for (_, blocker) in blocks {
            if !self.blocking.contains(blocker) {
                self.blocking.push(*blocker);
            }
        }
        Ok(())
    }

    /// Whether a permanent is attacking or recorded as blocking now: only during the combat
    /// phase (attacking and blocking statuses end with it) and only while it is a creature (a
    /// permanent that stops being a creature is removed from combat, CR 506.4).
    fn in_combat(&self, id: ObjectId) -> Result<bool, EngineError> {
        if self.game.turn.phase != game::Phase::Combat
            || !(self.attacking.contains(&id) || self.blocking.contains(&id))
        {
            return Ok(false);
        }
        Ok(self
            .characteristics_for(&self.registered_sources(), id)?
            .card_types
            .contains(&CardType::Creature))
    }

    /// Check a whole block declaration (CR 509.1): every (attacker, blocker) pair must be a
    /// legal block (`can_block`), no creature blocks twice, and an attacker with menace (CR
    /// 702.111b) is blocked by no creatures or by two or more.
    pub fn validate_blocks(&self, blocks: &[(ObjectId, ObjectId)]) -> Result<(), EngineError> {
        let sources = self.registered_sources();
        let mut blockers: Vec<_> = blocks.iter().map(|(_, blocker)| *blocker).collect();
        blockers.sort_unstable();
        blockers.dedup();
        if blockers.len() != blocks.len() {
            return Err(EngineError::DuplicateSelection);
        }
        for (attacker, blocker) in blocks {
            if !self.can_block(&sources, *attacker, *blocker)? {
                return Err(EngineError::IllegalSelection);
            }
        }
        let mut attackers: Vec<_> = blocks.iter().map(|(attacker, _)| *attacker).collect();
        attackers.sort_unstable();
        attackers.dedup();
        for attacker in attackers {
            let count = blocks
                .iter()
                .filter(|(blocked, _)| *blocked == attacker)
                .count();
            if count == 1 && self.characteristics_for(&sources, attacker)?.menace {
                return Err(EngineError::IllegalSelection);
            }
        }
        Ok(())
    }

    /// An unblocked attacking registered permanent deals its combat damage to `defender` (CR
    /// 510.1): damage equal to its current power, if positive (nothing is dealt otherwise, and
    /// nothing triggers). Then its own "whenever this deals combat damage to a player" triggers
    /// (`TriggerEvent::DealsCombatDamageToPlayer`) go on the stack under its controller, unless
    /// it has lost its abilities. The attacker must be a creature controlled by the active
    /// player, attacking another player.
    pub fn deal_unblocked_combat_damage(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
    ) -> Result<(), EngineError> {
        // A double striker deals damage in both combat damage steps
        // (`deal_unblocked_combat_damage_in_step`).
        if self
            .characteristics_for(&self.registered_sources(), attacker)?
            .double_strike
        {
            return Err(EngineError::UnsupportedCombat);
        }
        self.deal_unblocked_damage_once(attacker, defender, None)
    }

    /// One combat damage step (CR 510.4) for an unblocked attacking registered creature: in the
    /// first-strike step (`first_strike_step`) only a creature with first strike or double
    /// strike deals damage; in the regular step every creature without first strike, and any
    /// with double strike, deals damage (CR 702.4b, 702.7b). Each step reads current power and
    /// queues its own "deals combat damage" triggers, so the caller resolves the stack between
    /// the steps. A creature that deals no damage in this step is `Ok` with nothing done.
    pub fn deal_unblocked_combat_damage_in_step(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        first_strike_step: bool,
    ) -> Result<(), EngineError> {
        self.deal_unblocked_combat_damage_in_step_ordered(
            attacker,
            defender,
            first_strike_step,
            None,
        )
    }

    /// `deal_unblocked_combat_damage_in_step` with the controller's order (CR 603.3b) for an
    /// attacker that has both a granted combat-damage draw (Bello) and its own
    /// combat-damage-to-a-player triggers (Mole Module). `None` with both fails closed
    /// (`StaticEffectCannotResolve`); the order is ignored when only one kind triggers.
    pub fn deal_unblocked_combat_damage_in_step_ordered(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        first_strike_step: bool,
        order: Option<CombatTriggerOrder>,
    ) -> Result<(), EngineError> {
        let characteristics = self.characteristics_for(&self.registered_sources(), attacker)?;
        let deals = if first_strike_step {
            characteristics.first_strike || characteristics.double_strike
        } else {
            !characteristics.first_strike || characteristics.double_strike
        };
        if !deals {
            return Ok(());
        }
        self.deal_unblocked_damage_once(attacker, defender, order)
    }

    fn deal_unblocked_damage_once(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        order: Option<CombatTriggerOrder>,
    ) -> Result<(), EngineError> {
        let card = self
            .registered_card_on_battlefield(attacker)
            .ok_or(EngineError::UnknownPermanent)?;
        let characteristics = self.characteristics_for(&self.registered_sources(), attacker)?;
        let controller = self
            .permanents
            .get(&attacker)
            .ok_or(EngineError::UnknownPermanent)?
            .controller;
        if defender >= self.players.len()
            || defender == controller
            || controller != self.active_player
            || !characteristics.card_types.contains(&CardType::Creature)
        {
            return Err(EngineError::IllegalSelection);
        }
        if characteristics.power <= 0 {
            return Ok(());
        }
        // A defender with protection from everything (The One Ring): all damage to them is
        // prevented (CR 702.16b, 615.1). Prevented damage is not dealt, so nothing triggers,
        // no lifelink, toxic or commander damage results (CR 615.6). The attack itself is legal.
        if self.protected_players.contains(&defender) {
            let amount_prevented = u16::try_from(characteristics.power)
                .map_err(|_| EngineError::ArithmeticOverflow)?;
            self.events
                .push(Event::DamageToPlayerPrevented(defender, amount_prevented));
            return Ok(());
        }
        let definition = self
            .definitions
            .get(&card)
            .cloned()
            .ok_or(EngineError::MissingDefinition)?;
        let abilities_removed = self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .abilities_removed;
        // A granted "whenever this creature deals combat damage to a player, draw a card"
        // (Bello) triggers together with the attacker's own combat-damage triggers; their
        // order is the controller's choice (CR 603.3b, `order`). Without one, an attacker with
        // both fails closed.
        let both = characteristics.combat_damage_draw > 0
            && !abilities_removed
            && definition.abilities.iter().any(|ability| {
                ability
                    .trigger
                    .as_ref()
                    .is_some_and(|trigger| trigger.event == TriggerEvent::DealsCombatDamageToPlayer)
            });
        if both && order.is_none() {
            return Err(EngineError::StaticEffectCannotResolve);
        }
        // The object put on the stack last resolves first.
        let draw_first = both && order == Some(CombatTriggerOrder::GrantedDrawFirst);
        let amount =
            u16::try_from(characteristics.power).map_err(|_| EngineError::ArithmeticOverflow)?;
        let mut next = self.clone();
        next.damage_player_in_combat(attacker, defender, amount, characteristics.toxic)?;
        if characteristics.lifelink {
            next.gain_life_from_lifelink(attacker, controller, amount)?;
        }
        if !abilities_removed && draw_first {
            next.queue_source_triggers(
                &definition,
                TriggerEvent::DealsCombatDamageToPlayer,
                controller,
                attacker,
            )?;
        }
        // The granted draw trigger (CR 603.2): the computed characteristics already apply
        // the layers (a granted ability survives an earlier ability loss by timestamp).
        if characteristics.combat_damage_draw > 0 {
            next.stack.push(StackObject {
                controller,
                source_id: attacker,
                effects: vec![Effect::DrawCards {
                    amount: characteristics.combat_damage_draw,
                }],
                spell_card: None,
                targets: Vec::new(),
                target_specs: Vec::new(),
                intervening_if: None,
                source_colors: Vec::new(),
                x_value: None,
                reference: None,
                target_player: None,
                cant_be_countered: false,
            });
        }
        if !abilities_removed && !draw_first {
            next.queue_source_triggers(
                &definition,
                TriggerEvent::DealsCombatDamageToPlayer,
                controller,
                attacker,
            )?;
        }
        *self = next;
        Ok(())
    }

    /// An unblocked attacking registered creature deals its combat damage to the planeswalker
    /// it attacks (CR 510.1b): damage equal to its current power, if positive, removes that
    /// many loyalty counters (CR 120.3c; at most as many as the planeswalker has), then the
    /// planeswalker state-based action applies (CR 704.5i). Damage to a planeswalker is not
    /// damage to a player, so "deals combat damage to a player" triggers and toxic do not
    /// apply. The attacker must be a creature controlled by the active player; the walker a
    /// registered noncreature planeswalker on the battlefield controlled by another player.
    pub fn deal_unblocked_combat_damage_to_planeswalker(
        &mut self,
        attacker: ObjectId,
        walker: ObjectId,
    ) -> Result<(), EngineError> {
        self.registered_card_on_battlefield(attacker)
            .ok_or(EngineError::UnknownPermanent)?;
        let walker_card = self
            .registered_card_on_battlefield(walker)
            .ok_or(EngineError::UnknownPermanent)?;
        let sources = self.registered_sources();
        let characteristics = self.characteristics_for(&sources, attacker)?;
        let walker_characteristics = self.characteristics_for(&sources, walker)?;
        drop(sources);
        let controller = self
            .permanents
            .get(&attacker)
            .ok_or(EngineError::UnknownPermanent)?
            .controller;
        let walker_controller = self
            .game
            .object(walker_card)
            .map_err(EngineError::Game)?
            .controller
            .get() as usize;
        if controller != self.active_player
            || walker_controller == controller
            || !characteristics.card_types.contains(&CardType::Creature)
            || !walker_characteristics
                .card_types
                .contains(&CardType::Planeswalker)
        {
            return Err(EngineError::IllegalSelection);
        }
        if walker_characteristics
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Creature | CardType::Battle))
        {
            return Err(EngineError::UnsupportedTarget);
        }
        // Double strike against a planeswalker (two damage steps) is not modeled.
        if characteristics.double_strike {
            return Err(EngineError::UnsupportedCombat);
        }
        if characteristics.power <= 0 {
            return Ok(());
        }
        let amount =
            u16::try_from(characteristics.power).map_err(|_| EngineError::ArithmeticOverflow)?;
        let mut next = self.clone();
        next.damage_planeswalker(walker_card, amount)?;
        next.events.push(Event::PlaneswalkerDamaged(walker, amount));
        if characteristics.lifelink {
            next.gain_life_from_lifelink(attacker, controller, amount)?;
        }
        next.planeswalker_state_based_actions()?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    /// `amount` (at least 1) combat damage from `attacker` to `defender`: life loss, then toxic
    /// (CR 702.164: the player also gets `toxic` poison counters, independent of the amount;
    /// XMage `PlayerImpl.damage` adds them only for combat damage of at least 1). A player with
    /// ten or more poison counters loses at the next state-based action check (CR 704.5c,
    /// `check_player_losses`).
    fn damage_player_in_combat(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        amount: u16,
        toxic: u8,
    ) -> Result<(), EngineError> {
        // Unblocked damage to a protected player is prevented before this point
        // (`deal_unblocked_damage_once`). The remaining caller is a blocked trampler's excess
        // (CR 702.19c), whose prevention with the blockers' damage is not modeled: fail closed.
        if self.protected_players.contains(&defender) {
            return Err(EngineError::UnsupportedCombat);
        }
        let resources_before = self.players.clone();
        self.players[defender].life -= i32::from(amount);
        self.sync_player_resources(&resources_before)?;
        self.events
            .push(Event::CombatDamageDealtToPlayer(attacker, defender, amount));
        // Commander damage (CR 903.10a): combat damage a commander deals to a player.
        if let Some(card) = self.registered_card_on_battlefield(attacker)
            && self.game.card(card).map_err(EngineError::Game)?.commander
        {
            match self
                .commander_damage
                .iter_mut()
                .find(|(player, commander, _)| *player == defender && *commander == card)
            {
                Some((_, _, total)) => *total = total.saturating_add(u32::from(amount)),
                None => self
                    .commander_damage
                    .push((defender, card, u32::from(amount))),
            }
        }
        if toxic > 0 {
            let player = self
                .game
                .player_mut(game::PlayerId::new(defender as u32))
                .map_err(EngineError::Game)?;
            player.poison = player
                .poison
                .checked_add(u32::from(toxic))
                .ok_or(EngineError::ArithmeticOverflow)?;
            self.events
                .push(Event::PoisonCountersAdded(attacker, defender, toxic));
        }
        Ok(())
    }

    /// Lifelink (CR 702.15b): `amount` damage dealt by `source` (controlled by `controller`)
    /// also makes that player gain that much life.
    fn gain_life_from_lifelink(
        &mut self,
        source: ObjectId,
        controller: PlayerId,
        amount: u16,
    ) -> Result<(), EngineError> {
        let resources_before = self.players.clone();
        self.players[controller].life += i32::from(amount);
        self.sync_player_resources(&resources_before)?;
        self.events
            .push(Event::LifelinkLifeGained(source, controller, amount));
        Ok(())
    }

    /// A blocked attacking registered creature deals its combat damage (CR 510.1) in one
    /// damage step: `blockers` are the registered creatures `defender` controls that block it,
    /// in the attacker's damage assignment order, and each deals its power to the attacker.
    /// The attacker assigns lethal damage (toughness minus damage already marked, CR 510.1c)
    /// to each blocker in order, and with trample the rest to `defender` (the maximizing
    /// choice; without trample all of it goes to the blockers, the remainder on the last).
    /// Marked damage then triggers creature state-based actions, and combat damage to a player
    /// of at least 1 gives toxic poison and triggers the attacker's "deals combat damage to a
    /// player" abilities. First strike on either side, protection on a blocker, and a granted
    /// draw trigger on a trampler fail closed (not modeled).
    pub fn deal_blocked_combat_damage(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        blockers: &[ObjectId],
    ) -> Result<(), EngineError> {
        self.deal_blocked_combat_damage_with(attacker, defender, blockers, true)
    }

    /// `deal_blocked_combat_damage` for one attacker of several in the same combat damage
    /// step: the damage is marked, but the creature state-based actions and dies triggers wait
    /// for `combat_damage_state_based_actions` after every attacker has dealt its damage
    /// (CR 510.2: all combat damage in a step is dealt simultaneously). Otherwise a creature
    /// that dies to an earlier attacker's damage (Bello, whose static ability makes the
    /// animated artifacts and enchantments creatures) would change the later attackers before
    /// their damage. The attacker's own "deals combat damage to a player" trigger is queued
    /// as soon as its damage is dealt, as it would have been had it survived.
    pub fn deal_blocked_combat_damage_deferring_sba(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        blockers: &[ObjectId],
    ) -> Result<(), EngineError> {
        self.deal_blocked_combat_damage_with(attacker, defender, blockers, false)
    }

    /// The creature state-based actions (lethal damage, zero toughness) and dies triggers
    /// after a combat damage step dealt with `deal_blocked_combat_damage_deferring_sba`.
    pub fn combat_damage_state_based_actions(&mut self) -> Result<(), EngineError> {
        let mut next = self.clone();
        next.creature_toughness_and_damage_sba()?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    fn deal_blocked_combat_damage_with(
        &mut self,
        attacker: ObjectId,
        defender: PlayerId,
        blockers: &[ObjectId],
        state_based_actions: bool,
    ) -> Result<(), EngineError> {
        let card = self
            .registered_card_on_battlefield(attacker)
            .ok_or(EngineError::UnknownPermanent)?;
        let sources = self.registered_sources();
        let characteristics = self.characteristics_for(&sources, attacker)?;
        let controller = self
            .permanents
            .get(&attacker)
            .ok_or(EngineError::UnknownPermanent)?
            .controller;
        if blockers.is_empty()
            || defender >= self.players.len()
            || defender == controller
            || controller != self.active_player
            || !characteristics.card_types.contains(&CardType::Creature)
        {
            return Err(EngineError::IllegalSelection);
        }
        // A granted combat-damage draw (Bello) triggers only on damage to a player: a blocked
        // attacker without trample deals none, so it cannot trigger. With trample it could,
        // in an order with the attacker's own triggers that is not modeled (fails closed).
        if characteristics.first_strike
            || characteristics.double_strike
            || (characteristics.combat_damage_draw > 0 && characteristics.trample)
        {
            return Err(EngineError::UnsupportedCombat);
        }
        let mut seen = BTreeSet::new();
        let mut blocker_state = Vec::new();
        for id in blockers {
            if !seen.insert(*id) {
                return Err(EngineError::DuplicateSelection);
            }
            let blocker_card = self
                .registered_card_on_battlefield(*id)
                .ok_or(EngineError::UnknownPermanent)?;
            let blocker = self.characteristics_for(&sources, *id)?;
            if self
                .permanents
                .get(id)
                .ok_or(EngineError::UnknownPermanent)?
                .controller
                != defender
                || !blocker.card_types.contains(&CardType::Creature)
            {
                return Err(EngineError::IllegalSelection);
            }
            if blocker.first_strike || blocker.double_strike || !blocker.protection_from.is_empty()
            {
                return Err(EngineError::UnsupportedCombat);
            }
            let marked = self
                .game
                .object(blocker_card)
                .map_err(EngineError::Game)?
                .marked_damage;
            blocker_state.push((
                blocker_card,
                *id,
                blocker.toughness,
                marked,
                blocker.power,
                blocker.lifelink,
            ));
        }
        drop(sources);
        let mut power = u16::try_from(characteristics.power.max(0))
            .map_err(|_| EngineError::ArithmeticOverflow)?;
        let mut next = self.clone();
        let mut assignments = Vec::new();
        for (index, (blocker_card, id, toughness, marked, _, _)) in blocker_state.iter().enumerate()
        {
            let lethal = u16::try_from((i64::from(*toughness) - i64::from(*marked)).max(0))
                .map_err(|_| EngineError::ArithmeticOverflow)?;
            let last = index + 1 == blocker_state.len();
            let assigned = if last && !characteristics.trample {
                power
            } else {
                lethal.min(power)
            };
            power -= assigned;
            if assigned > 0 {
                next.game
                    .mark_damage(*blocker_card, u32::from(assigned))
                    .map_err(EngineError::Game)?;
                assignments.push((*id, assigned));
            }
        }
        let attacker_dealt_to_blockers: u16 =
            assignments.iter().map(|(_, assigned)| *assigned).sum();
        for (id, assigned) in assignments {
            next.events
                .push(Event::CombatDamageDealtToCreature(attacker, id, assigned));
        }
        // The blockers deal their damage to the attacker simultaneously.
        let mut blocker_lifelink = Vec::new();
        for (_, id, _, _, blocker_power, lifelink) in &blocker_state {
            let dealt = u16::try_from((*blocker_power).max(0))
                .map_err(|_| EngineError::ArithmeticOverflow)?;
            if dealt > 0 {
                next.game
                    .mark_damage(card, u32::from(dealt))
                    .map_err(EngineError::Game)?;
                next.events
                    .push(Event::CombatDamageDealtToCreature(*id, attacker, dealt));
                if *lifelink {
                    blocker_lifelink.push((*id, dealt));
                }
            }
        }
        let to_player = if characteristics.trample { power } else { 0 };
        if to_player > 0 {
            next.damage_player_in_combat(attacker, defender, to_player, characteristics.toxic)?;
        }
        // Lifelink (CR 702.15b): each source's controller gains life equal to all the combat
        // damage it dealt in this step, at the same time as the damage, before state-based
        // actions.
        let attacker_total = attacker_dealt_to_blockers
            .checked_add(to_player)
            .ok_or(EngineError::ArithmeticOverflow)?;
        if characteristics.lifelink && attacker_total > 0 {
            next.gain_life_from_lifelink(attacker, controller, attacker_total)?;
        }
        for (id, dealt) in blocker_lifelink {
            next.gain_life_from_lifelink(id, defender, dealt)?;
        }
        if state_based_actions {
            next.creature_toughness_and_damage_sba()?;
            next.queue_dies_triggers()?;
        }
        // The attacker's own "deals combat damage to a player" triggers, if it survived.
        if to_player > 0
            && next.game.zone_of(card) == Ok(game::Zone::Battlefield)
            && !next
                .game
                .object(card)
                .map_err(EngineError::Game)?
                .abilities_removed
        {
            let definition = next
                .definitions
                .get(&card)
                .cloned()
                .ok_or(EngineError::MissingDefinition)?;
            next.queue_source_triggers(
                &definition,
                TriggerEvent::DealsCombatDamageToPlayer,
                controller,
                attacker,
            )?;
        }
        *self = next;
        Ok(())
    }

    pub fn deal_combat_damage_to_player(
        &mut self,
        card: &CardDefinition,
        source_id: ObjectId,
        permanent_id: ObjectId,
    ) -> Result<(), EngineError> {
        let controller = self
            .permanents
            .get(&permanent_id)
            .ok_or(EngineError::UnknownPermanent)?
            .controller;
        let amount = self
            .permanent_characteristics(card, source_id, permanent_id)?
            .combat_damage_draw;
        self.apply_effects(
            controller,
            permanent_id,
            &[Effect::DrawCards { amount }],
            None,
        )
    }

    fn apply_effects(
        &mut self,
        controller: PlayerId,
        source_id: ObjectId,
        effects: &[Effect],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        self.apply_effects_with_search_choice(
            controller,
            source_id,
            effects,
            mana_choice,
            LibrarySearchChoice::FirstLegal,
        )
    }

    /// Resolve a non-spell stack object. Targets captured at activation are rechecked first:
    /// if every target is now illegal (gone, changed zones, or no longer matching), the object
    /// does nothing (CR 608.2b); targeted effects then apply only to the captured objects.
    #[allow(clippy::too_many_arguments)]
    // Nine parameters: each resolution prompt has its own independent answer.
    #[allow(clippy::too_many_arguments)]
    fn resolve_ability_object(
        &mut self,
        object: &StackObject,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
        entry_choice: game::EntryChoice,
        cost_choice: Option<bool>,
        x_search: Option<LibraryOrGraveyardChoice>,
        look_pick: Option<LookPickChoice>,
        controller_search: Option<TargetControllerSearchChoice>,
    ) -> Result<(), EngineError> {
        // Intervening-if recheck on resolution (CR 603.4): if the condition no longer holds,
        // the ability does nothing. "If it's not a token" reads the died permanent's last
        // known information, which cannot change.
        let holds = match (&object.intervening_if, object.reference.as_deref()) {
            (None, _) => true,
            (Some(Condition::SourceIsNotToken), Some(StackReference::Died(died))) => !died.token,
            (Some(Condition::SourceIsNotToken), _) => {
                return Err(EngineError::UnsupportedDiesTrigger);
            }
            // "If it was a creature": last known information, which cannot change.
            (Some(Condition::SourceWasCreature), Some(StackReference::Died(died))) => {
                died.was_creature
            }
            (Some(Condition::SourceWasCreature), _) => {
                return Err(EngineError::UnsupportedDiesTrigger);
            }
            // Offspring: the trigger was queued only if the cost was paid, a past event that
            // cannot change (XMage's cost tag outlives the source).
            (Some(Condition::OffspringPaid), _) => true,
            // Ravenous: X was captured on the trigger as it was queued and cannot change.
            (Some(Condition::XAtLeast(minimum)), _) => {
                object.x_value.unwrap_or(0) >= u16::from(*minimum)
            }
            (Some(condition), _) => {
                self.intervening_if_holds(condition, object.controller, object.source_id)?
            }
        };
        if !holds {
            self.events
                .push(Event::InterveningIfFailed(object.source_id));
            return Ok(());
        }
        if object.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::AddManaForEachCardInTargetOpponentHand { .. }
                    | Effect::ExileTopMayPlayThisTurn { .. }
            )
        }) {
            return self.resolve_jeskas_will(object);
        }
        if let [Effect::CounterTargetingObjectUnlessItsControllerPays { cost }] =
            object.effects.as_slice()
        {
            return self.resolve_ward(object, cost, cost_choice);
        }
        if let [Effect::EternalizeSourceCard] = object.effects.as_slice() {
            return self.resolve_eternalize(object);
        }
        if let [Effect::CreateArtifactTokenCopyOfSource] = object.effects.as_slice() {
            return self.resolve_artifact_token_copy(object);
        }
        if let [Effect::ReturnDiedSourceAsEnchantment] = object.effects.as_slice() {
            return self.resolve_enduring_glimmer(object, entry_choice);
        }
        if let [
            Effect::PutPlusOneCounterOnEnteredPermanent,
            Effect::DrawCards { amount },
        ] = object.effects.as_slice()
        {
            return self.resolve_great_henge_trigger(object, *amount);
        }
        if let [Effect::LookAtTopMayCastFreeByGreatestAttackingPower { count }] =
            object.effects.as_slice()
        {
            if !object.targets.is_empty() {
                return Err(EngineError::UnsupportedTarget);
            }
            let choice = look_pick.ok_or(EngineError::MissingLookChoice)?;
            return self.resolve_look_and_cast_free(object.controller, *count, &choice);
        }
        if object
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::DoIfCostPaid { .. }))
        {
            return self.resolve_do_if_cost_paid(object, cost_choice);
        }
        if object.effects.iter().any(crate::ir::is_x_spell_effect) {
            return self.resolve_x_spell(object, x_search, entry_choice);
        }
        if let Some(Effect::LookAtTopCardsPickToHandRestToBottom { count, filter }) = object
            .effects
            .iter()
            .find(|effect| matches!(effect, Effect::LookAtTopCardsPickToHandRestToBottom { .. }))
        {
            if object.effects.len() != 1 || !object.targets.is_empty() {
                return Err(EngineError::UnsupportedTarget);
            }
            let choice = look_pick.ok_or(EngineError::MissingLookChoice)?;
            return self.resolve_look_and_pick(object.controller, *count, filter, &choice);
        }
        if Self::resolves_each_legal_target(object) {
            return self.resolve_each_legal_target(object);
        }
        let targeted = object.effects.iter().any(effect_uses_target);
        if targeted && object.targets.is_empty() {
            return Err(EngineError::MissingTarget);
        }
        if !object.targets.is_empty() {
            if object.target_specs.is_empty() {
                return Err(EngineError::MissingTarget);
            }
            match self
                .validate_targets(&object.target_specs, object.controller, &object.targets)
                .and_then(|()| {
                    self.validate_target_protection(&object.source_colors, &object.targets)
                }) {
                Ok(()) => {}
                Err(EngineError::IllegalSelection | EngineError::UnknownPermanent)
                    if object.targets.len() == 1 =>
                {
                    self.events.push(Event::AbilityFizzled);
                    return Ok(());
                }
                // Partially illegal multi-target objects are not modeled (every targeted
                // effect in the IR has exactly one target).
                Err(EngineError::IllegalSelection | EngineError::UnknownPermanent) => {
                    return Err(EngineError::UnsupportedTarget);
                }
                Err(error) => return Err(error),
            }
        }
        // For the Common Good: its target is legal (checked above).
        if object.effects.contains(&Effect::CreateXTokenCopiesOfTarget) {
            return self.resolve_for_the_common_good(object);
        }
        // Caretaker's Talent's level 2 trigger: its target is legal (checked above).
        if object.effects == [Effect::CreateTokenCopyOfTarget] {
            let [target] = object.targets.as_slice() else {
                return Err(EngineError::UnsupportedTarget);
            };
            let target = self
                .registered_card_on_battlefield(*target)
                .ok_or(EngineError::UnknownPermanent)?;
            return self.create_token_copies_of(target, 1, object.controller);
        }
        // Harvestrite Host's ability has started resolving (its target is legal): count it
        // (XMage `AbilityResolvedWatcher`, per source object, reset at end of turn).
        if object.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::DrawCardsIfAbilityResolvedTimesThisTurn { .. }
            )
        }) {
            let count = self
                .ability_resolutions_this_turn
                .entry(object.source_id)
                .or_default();
            *count = count
                .checked_add(1)
                .ok_or(EngineError::ArithmeticOverflow)?;
        }
        // Aura Shards' "you may destroy target artifact or enchantment": the target is legal
        // (checked above); the controller now chooses whether to destroy it.
        if let [Effect::MayDestroyTarget] = object.effects.as_slice() {
            if !cost_choice.ok_or(EngineError::MissingCostChoice)? {
                self.events
                    .push(Event::OptionalEffectDeclined(object.source_id));
                return Ok(());
            }
            return self.apply_effects_inner(
                object.controller,
                object.source_id,
                &[Effect::DestroyTarget],
                &object.targets,
                None,
                LibrarySearchChoice::FirstLegal,
                game::EntryChoice::FirstLegal,
            );
        }
        if let Some(index) = object.effects.iter().position(|effect| {
            matches!(
                effect,
                Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield
                    | Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped
            )
        }) {
            let (filter, tapped) = match object.effects[index] {
                Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped => {
                    (crate::ir::basic_land_card_filter(), true)
                }
                _ => (crate::ir::land_with_basic_land_type_filter(), false),
            };
            // "That player": the target's controller, read before the earlier effects (the
            // destroy) move it; a permanent still on the battlefield keeps that controller.
            if index + 1 != object.effects.len() {
                return Err(EngineError::UnsupportedTarget);
            }
            let choice = controller_search.ok_or(EngineError::MissingSearchChoice)?;
            let (card, _) = self.registered_target(&object.targets)?;
            let searcher = self
                .game
                .object(card)
                .map_err(EngineError::Game)?
                .controller
                .get() as usize;
            self.apply_effects_inner(
                object.controller,
                object.source_id,
                &object.effects[..index],
                &object.targets,
                mana_choice,
                search_choice,
                entry_choice.clone(),
            )?;
            return self.resolve_target_controller_search(
                searcher,
                &choice,
                entry_choice,
                &filter,
                tapped,
            );
        }
        self.apply_effects_inner(
            object.controller,
            object.source_id,
            &object.effects,
            &object.targets,
            mana_choice,
            search_choice,
            entry_choice,
        )
    }

    /// Equip's effect (`Effect::AttachSourceEquipmentToTarget`; the target was revalidated by
    /// `resolve_ability_object`): if the source Equipment is still the same object on the
    /// battlefield, it becomes attached to the target creature (XMage `AttachEffect`);
    /// otherwise nothing happens. Re-equipping the creature it is attached to changes nothing.
    fn attach_source_equipment(
        &mut self,
        source_id: ObjectId,
        targets: &[ObjectId],
    ) -> Result<(), EngineError> {
        let Some(equipment) = self.registered_card_on_battlefield(source_id) else {
            return Ok(());
        };
        let (creature, _) = self.registered_target(targets)?;
        if creature == equipment {
            return Err(EngineError::UnsupportedTarget);
        }
        let object = self
            .game
            .card(creature)
            .map_err(EngineError::Game)?
            .object_id;
        if self
            .game
            .object(equipment)
            .map_err(EngineError::Game)?
            .attached_to
            == Some(object)
        {
            return Ok(());
        }
        self.game
            .attach(equipment, creature)
            .map_err(EngineError::Game)?;
        self.events
            .push(Event::EquipmentAttached(equipment, creature));
        Ok(())
    }

    /// The class level of a battlefield Class (CR 716.3): 1 unless a level-up ability resolved
    /// for its current object.
    fn class_level(&self, card: CardInstanceId) -> Result<u8, EngineError> {
        let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
        Ok(match self.class_levels.get(&card) {
            Some((recorded, level)) if *recorded == object => *level,
            _ => 1,
        })
    }

    /// Create `count` token copies of the battlefield permanent `target` in one creation (a
    /// token made from a `TokenDefinition` is created again, so a token doubler doubles the
    /// batch once; a token copy of a card is copied from its definition, failing closed under a
    /// doubler; a permanent with a temporarily rewritten definition fails closed).
    fn create_token_copies_of(
        &mut self,
        target: CardInstanceId,
        count: u16,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if count == 0 {
            return Ok(());
        }
        if self.face_restore.contains_key(&target) || self.gained_restore.contains_key(&target) {
            return Err(EngineError::UnsupportedTokenCopy);
        }
        if let Some(definition) = self.token_definitions.get(&target).cloned() {
            for created in self.create_tokens_returning(&definition, count, controller)? {
                self.events.push(Event::TokenCopyCreated(created, target));
            }
        } else {
            let definition = self
                .definitions
                .get(&target)
                .ok_or(EngineError::MissingDefinition)?
                .clone();
            let colors = self.color_overrides.get(&target).cloned();
            for _ in 0..count {
                self.create_token_copy(target, definition.clone(), colors.clone(), controller)?;
            }
        }
        Ok(())
    }

    /// Create a token copy of `definition` (its copiable values) under `controller`'s control
    /// (it enters through the shared token path; its entry triggers apply once the resolving
    /// object left the stack), with `colors` recorded if they differ from its mana cost's.
    fn create_token_copy(
        &mut self,
        source: CardInstanceId,
        definition: CardDefinition,
        colors: Option<Vec<Color>>,
        controller: PlayerId,
    ) -> Result<CardInstanceId, EngineError> {
        if self.definitions.is_empty() {
            return Err(EngineError::MissingDefinition);
        }
        // A doubled token copy (several copies from one creation) is not modeled.
        if self.token_multiplier(controller, &definition.card_types)? != 1 {
            return Err(EngineError::UnsupportedTokenCopy);
        }
        self.game.turn.number = u64::from(self.turn);
        let token = self
            .game
            .create_token(
                definition.name.clone(),
                game::PlayerId::new(controller as u32),
            )
            .map_err(EngineError::Game)?;
        self.game
            .apply_token_entry_animations(token, &definition, &self.definitions)
            .map_err(EngineError::Game)?;
        self.definitions.insert(token, definition);
        if let Some(colors) = colors {
            self.color_overrides.insert(token, colors);
        }
        self.events.push(Event::TokenCreated(token, controller));
        self.events.push(Event::TokenCopyCreated(token, source));
        self.sync_zone_counts()?;
        Ok(token)
    }

    /// Resolve eternalize (`Effect::EternalizeSourceCard`, XMage `EternalizeEffect`): the card
    /// the ability was activated from (`StackReference::SourceCard`, wherever it is now)
    /// becomes a token copy under its owner's control, except it's a 4/4 black Zombie (added
    /// to its subtypes) with no mana cost. A token or a card without a definition, or an
    /// ability without its card reference (a copy), fails closed.
    fn resolve_eternalize(&mut self, object: &StackObject) -> Result<(), EngineError> {
        let Some(StackReference::SourceCard(card)) = object.reference.as_deref() else {
            return Err(EngineError::UnsupportedTokenCopy);
        };
        if self.game.is_token(*card) {
            return Err(EngineError::UnsupportedTokenCopy);
        }
        let mut definition = self
            .definitions
            .get(card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        definition.mana_cost.clear();
        definition.power = 4;
        definition.toughness = 4;
        let zombie = Subtype::Named("ZOMBIE".into());
        if !definition.subtypes.contains(&zombie) {
            definition.subtypes.push(zombie);
        }
        let owner = self
            .game
            .card(*card)
            .map_err(EngineError::Game)?
            .owner
            .get() as usize;
        self.create_token_copy(*card, definition, Some(vec![Color::Black]), owner)?;
        Ok(())
    }

    /// Resolve Enduring Vitality's dies trigger (`Effect::ReturnDiedSourceAsEnchantment`, XMage
    /// `EnduringGlimmerReturnEffect`): if the died card is still the graveyard object it became
    /// as it died (CR 400.7), it is put onto the battlefield under its owner's control as an
    /// enchantment only (`ObjectState::returned_as_enchantment`, XMage `EnduringGlimmerTypeEffect`,
    /// layer 4), so "whenever a creature enters" abilities don't see a creature. Otherwise it
    /// does nothing. A trigger without the died permanent's information fails closed.
    fn resolve_enduring_glimmer(
        &mut self,
        object: &StackObject,
        entry_choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        let Some(StackReference::Died(died)) = object.reference.as_deref() else {
            return Err(EngineError::UnsupportedDiesTrigger);
        };
        let card = died.card;
        if died.token || !self.game.contains_card(card) {
            return Err(EngineError::UnsupportedDiesTrigger);
        }
        let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
        let still_there = self.game.zone_of(card).map_err(EngineError::Game)?
            == game::Zone::Graveyard(owner)
            && died.graveyard_object
                == Some(self.game.card(card).map_err(EngineError::Game)?.object_id);
        if !still_there {
            return Ok(());
        }
        self.enter_battlefield_without_triggers(card, owner.get() as usize, entry_choice, false)?;
        if self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield {
            self.game
                .object_mut(card)
                .map_err(EngineError::Game)?
                .returned_as_enchantment = true;
            self.events.push(Event::CardsPutOntoBattlefield(vec![card]));
        }
        self.sync_zone_counts()
    }

    /// Resolve The Great Henge's enters trigger (`is_the_great_henge_trigger`): one +1/+1 counter
    /// on the entered permanent if it is still on the battlefield as the object that entered
    /// (XMage's target pointer to the permanent with its zone change counter; otherwise
    /// `AddCountersTargetEffect` does nothing), then its controller draws `amount` cards either
    /// way. A trigger without the entered permanent's reference fails closed.
    fn resolve_great_henge_trigger(
        &mut self,
        object: &StackObject,
        amount: u8,
    ) -> Result<(), EngineError> {
        let Some(StackReference::Entered {
            card,
            object: entered,
        }) = object.reference.as_deref()
        else {
            return Err(EngineError::UnsupportedTarget);
        };
        if self.game.contains_card(*card)
            && self.game.zone_of(*card).map_err(EngineError::Game)? == game::Zone::Battlefield
            && self.game.card(*card).map_err(EngineError::Game)?.object_id == *entered
        {
            if self.modifiers.prevent_counters {
                let id = self.legacy_object_id(*card)?;
                self.events
                    .push(Event::CountersPrevented(id, CounterType::PlusOnePlusOne, 1));
            } else {
                self.game
                    .add_counter(*card, CounterType::PlusOnePlusOne.game_counter_name(), 1)
                    .map_err(EngineError::Game)?;
                self.sync_zone_counts()?;
            }
        }
        self.draw_cards(object.controller, amount)?;
        self.sync_zone_counts()
    }

    /// Resolve Vaultborn Tyrant's dies trigger (`Effect::CreateArtifactTokenCopyOfSource`):
    /// the trigger's controller creates a token copy of the died permanent's copiable values
    /// (its last known definition: the printed card), with the artifact card type added.
    /// Counters, damage, attachments, and non-copy effects are not copied. Without the died
    /// permanent's last known information it fails closed.
    fn resolve_artifact_token_copy(&mut self, object: &StackObject) -> Result<(), EngineError> {
        let Some(StackReference::Died(died)) = object.reference.as_deref() else {
            return Err(EngineError::UnsupportedTokenCopy);
        };
        let mut definition = died.definition.clone();
        if !definition.card_types.contains(&CardType::Artifact) {
            definition.card_types.insert(0, CardType::Artifact);
        }
        self.create_token_copy(died.card, definition, None, object.controller)?;
        Ok(())
    }

    /// Activate a registered card's ability from its owner's graveyard whose cost includes
    /// "exile this card from your graveyard" (eternalize, XMage `EternalizeAbility`: zone
    /// GRAVEYARD, `ExileSourceFromGraveCost`, sorcery timing): the card must be in
    /// `controller`'s graveyard; its activation condition (sorcery timing) must hold; the
    /// mana is paid and the card is exiled as costs; then the ability goes on the stack
    /// referring to the card (`StackReference::SourceCard`). Split second and activated-
    /// ability prohibitions apply. Failure leaves the state unchanged.
    pub fn activate_from_graveyard(
        &mut self,
        card: CardInstanceId,
        ability_index: usize,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if controller >= self.players.len()
            || self
                .game
                .player(game::PlayerId::new(controller as u32))
                .map_err(EngineError::Game)?
                .eliminated
        {
            return Err(EngineError::UnknownPlayer);
        }
        self.require_no_pending_dies()?;
        self.require_no_split_second()?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .clone();
        let ability = definition
            .abilities
            .get(ability_index)
            .ok_or(EngineError::UnknownAbility)?
            .clone();
        let parts = match &ability.cost {
            Cost::Composite(costs) => costs.as_slice(),
            other => std::slice::from_ref(other),
        };
        if ability.kind != AbilityKind::Activated
            || !parts.contains(&Cost::ExileSourceFromGraveyard)
        {
            return Err(EngineError::IllegalSelection);
        }
        let mut symbols = Vec::new();
        for part in parts {
            match part {
                Cost::ExileSourceFromGraveyard => {}
                Cost::Mana(mana) => symbols.extend(mana.iter().copied()),
                _ => return Err(EngineError::UnsupportedCost),
            }
        }
        if !ability.targets.is_empty() {
            return Err(EngineError::UnsupportedTarget);
        }
        if self.game.zone_of(card).map_err(EngineError::Game)?
            != game::Zone::Graveyard(game::PlayerId::new(controller as u32))
        {
            return Err(EngineError::IllegalSelection);
        }
        if self.modifiers.named_activated_abilities_prohibited {
            return Err(EngineError::ActivatedAbilityProhibited);
        }
        if let Some(condition) = &ability.activation_condition
            && !self.activation_condition_matches(condition, controller, None)?
        {
            return Err(EngineError::ActivationConditionNotMet);
        }
        let mut next = self.clone();
        next.spend_activation_mana(controller, &symbols)?;
        next.game
            .move_card(card, game::Zone::Exile)
            .map_err(EngineError::Game)?;
        next.events
            .push(Event::CardExiledFromGraveyardAsCost(controller, card));
        let source_id = next.legacy_object_id(card)?;
        next.stack.push(StackObject {
            controller,
            source_id,
            effects: ability.effects.clone(),
            spell_card: None,
            targets: Vec::new(),
            target_specs: Vec::new(),
            intervening_if: None,
            source_colors: definition_colors(&definition),
            x_value: None,
            reference: Some(Box::new(StackReference::SourceCard(card))),
            target_player: None,
            cant_be_countered: false,
        });
        next.events.push(Event::AbilityPutOnStack(ability_index));
        next.queue_activation_triggers(next.stack.len() - 1)?;
        next.sync_zone_counts()?;
        *self = next;
        Ok(())
    }

    /// Resolve an Aura spell (CR 608.3): if its target is still legal (CR 608.2b, including
    /// protection from the Aura's colors), the Aura enters the battlefield under its
    /// controller's control attached to that permanent (CR 303.4f); otherwise it doesn't
    /// resolve and goes to its owner's graveyard (`finish_spell`).
    fn resolve_aura_spell(
        &mut self,
        spell: CardInstanceId,
        object: &StackObject,
        entry_choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        let definition = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?;
        if !definition
            .abilities
            .iter()
            .any(|ability| ability.effects.contains(&Effect::AttachToTarget))
        {
            return Err(EngineError::UnsupportedTarget);
        }
        match self
            .validate_targets(&object.target_specs, object.controller, &object.targets)
            .and_then(|()| self.validate_target_protection(&object.source_colors, &object.targets))
        {
            Ok(()) => {}
            Err(EngineError::IllegalSelection | EngineError::UnknownPermanent) => {
                self.events.push(Event::AbilityFizzled);
                return Ok(());
            }
            Err(error) => return Err(error),
        }
        let (target, target_id) = self.registered_target(&object.targets)?;
        // "As this enters, choose a color" (Utopia Sprawl): the controller's answer is
        // required before the Aura enters; the color belongs to this new object only.
        let chooses_color = self
            .definitions
            .get(&spell)
            .ok_or(EngineError::MissingDefinition)?
            .abilities
            .iter()
            .any(|ability| ability.effects == [Effect::ChooseColorAsEnters]);
        let chosen = if chooses_color {
            if self.color_choices.is_empty() {
                return Err(EngineError::MissingColorChoice);
            }
            Some(self.color_choices.remove(0))
        } else {
            None
        };
        self.enter_battlefield_without_triggers(spell, object.controller, entry_choice, false)?;
        if let Some(color) = chosen {
            self.game
                .object_mut(spell)
                .map_err(EngineError::Game)?
                .chosen_color = Some(color);
            self.events.push(Event::ColorChosen(spell, color));
        }
        self.game.attach(spell, target).map_err(EngineError::Game)?;
        self.events.push(Event::AuraAttached(spell, target_id));
        Ok(())
    }

    /// An intervening-if condition on resolution. Like XMage's `SourceTappedCondition`, a
    /// source that is no longer on the battlefield is neither tapped nor untapped.
    fn intervening_if_holds(
        &self,
        condition: &Condition,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<bool, EngineError> {
        if matches!(condition, Condition::SourceTapped(_))
            && !self.permanents.contains_key(&source_id)
        {
            return Ok(false);
        }
        self.activation_condition_matches(condition, controller, Some(source_id))
    }

    /// Resolve an optional `DoIfCostPaid` (XMage's three-argument "you may pay" form): if the
    /// controller chooses to pay and can pay the mana cost from their pool, pay it, then
    /// perform the inner effect; if they decline or cannot pay, nothing happens. Only a single
    /// untargeted `DoIfCostPaid` with a mana cost is modeled; other shapes fail closed.
    fn resolve_do_if_cost_paid(
        &mut self,
        object: &StackObject,
        cost_choice: Option<bool>,
    ) -> Result<(), EngineError> {
        self.resolve_do_if_cost_paid_with_copy_targets(object, cost_choice, None)
    }

    /// `resolve_do_if_cost_paid`; a paid `CopyTriggeringAbility` copies the captured ability
    /// (`copy_triggering_ability`) with `new_targets`.
    fn resolve_do_if_cost_paid_with_copy_targets(
        &mut self,
        object: &StackObject,
        cost_choice: Option<bool>,
        new_targets: Option<Vec<ObjectId>>,
    ) -> Result<(), EngineError> {
        let [Effect::DoIfCostPaid { cost, effect }] = object.effects.as_slice() else {
            return Err(EngineError::UnsupportedCost);
        };
        if !object.targets.is_empty() || !matches!(cost, Cost::Mana(_)) {
            return Err(EngineError::UnsupportedCost);
        }
        let pay = cost_choice.ok_or(EngineError::MissingCostChoice)?;
        if !pay {
            self.events
                .push(Event::OptionalCostDeclined(object.source_id));
            return Ok(());
        }
        if self
            .validate_cost_payment(cost, object.controller, object.source_id)
            .is_err()
        {
            self.events
                .push(Event::OptionalCostUnpayable(object.source_id));
            return Ok(());
        }
        let resources_before = self.players.clone();
        self.pay_cost(cost, object.controller, object.source_id, &[])?;
        if !self.definitions.is_empty() {
            self.sync_player_resources(&resources_before)?;
        }
        self.events.push(Event::OptionalCostPaid(object.source_id));
        if **effect == Effect::CopyTriggeringAbility {
            return self.copy_triggering_ability(object, new_targets);
        }
        if new_targets.is_some() {
            return Err(EngineError::UnsupportedCopyOrFreeCast);
        }
        self.apply_effects_inner(
            object.controller,
            object.source_id,
            std::slice::from_ref(effect),
            &[],
            None,
            LibrarySearchChoice::FirstLegal,
            game::EntryChoice::FirstLegal,
        )
    }

    /// Commune with Dinosaurs (`LookAtTopCardsPickToHandRestToBottom`), in XMage's order: look
    /// at the top `count` cards (fewer if the library is shorter); if any matches `filter`, the
    /// controller may reveal exactly one such card and put it into their hand; the other
    /// looked-at cards go to the bottom of the library in the chosen order (the last chosen is
    /// bottommost). A pick that is not a matching looked-at card, a pick when nothing matches,
    /// or an order that is not each other looked-at card exactly once is illegal
    /// (`IllegalSelection`) and changes nothing.
    fn resolve_look_and_pick(
        &mut self,
        controller: PlayerId,
        count: u8,
        filter: &crate::ir::CardTypeOrSubtypeFilter,
        choice: &LookPickChoice,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        // The library's top is its last card.
        let looked: Vec<CardInstanceId> = self
            .game
            .cards_in(game::Zone::Library(player))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        let mut matching = Vec::new();
        for card in &looked {
            if self.game.card(*card).map_err(EngineError::Game)?.commander {
                // The commander's library-to-command-zone replacement is not modeled.
                return Err(EngineError::UnsupportedTarget);
            }
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            if filter.matches(definition) {
                matching.push(*card);
            }
        }
        if choice.pick.is_some_and(|card| !matching.contains(&card)) {
            return Err(EngineError::IllegalSelection);
        }
        let rest: Vec<CardInstanceId> = looked
            .iter()
            .filter(|card| Some(**card) != choice.pick)
            .copied()
            .collect();
        let mut ordered = choice.bottom_order.clone();
        ordered.sort();
        let mut expected = rest.clone();
        expected.sort();
        if ordered != expected {
            return Err(EngineError::IllegalSelection);
        }
        self.events
            .push(Event::TopCardsLookedAt(controller, looked.clone()));
        if let Some(card) = choice.pick {
            self.game
                .move_card(card, game::Zone::Hand(player))
                .map_err(EngineError::Game)?;
            self.events
                .push(Event::CardRevealedAndPutIntoHand(controller, card));
        }
        for card in &choice.bottom_order {
            // The card is already in the library: this only reorders it to the bottom.
            self.game
                .move_within_library_to_bottom(player, *card)
                .map_err(EngineError::Game)?;
        }
        if !choice.bottom_order.is_empty() {
            self.events.push(Event::CardsPutOnLibraryBottom(
                controller,
                choice.bottom_order.clone(),
            ));
        }
        self.sync_zone_counts()
    }

    /// Resolve an X spell (`ir::is_x_spell`): its effects in order with the X announced on
    /// cast, then state-based actions for creatures (lethal damage, 0 or less toughness;
    /// CR 704.5f-g), since Subterranean Tremors' damage is only checked after the whole spell
    /// resolved. Targeted X spells and a missing X fail closed.
    fn resolve_x_spell(
        &mut self,
        object: &StackObject,
        mut x_search: Option<LibraryOrGraveyardChoice>,
        entry_choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        let x = object.x_value.ok_or(EngineError::MissingXChoice)?;
        if !object.targets.is_empty() || !object.target_specs.is_empty() {
            return Err(EngineError::UnsupportedTarget);
        }
        self.apply_x_effects(object, x, &object.effects, &mut x_search, &entry_choice)?;
        self.creature_state_based_actions()
    }

    fn apply_x_effects(
        &mut self,
        object: &StackObject,
        x: u16,
        effects: &[Effect],
        x_search: &mut Option<LibraryOrGraveyardChoice>,
        entry_choice: &game::EntryChoice,
    ) -> Result<(), EngineError> {
        let controller = object.controller;
        for effect in effects {
            match effect {
                Effect::IfXAtLeast { threshold, effects } => {
                    if x >= *threshold {
                        self.apply_x_effects(object, x, effects, x_search, entry_choice)?;
                    }
                }
                Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { card_types } => {
                    let choice = x_search.take().ok_or(EngineError::MissingSearchChoice)?;
                    self.resolve_library_or_graveyard_search(
                        controller,
                        x,
                        card_types,
                        &choice,
                        entry_choice,
                    )?;
                }
                Effect::SearchLibraryPutWithManaValueAtMostX { card_types } => {
                    // The library is always searched (and then shuffled); the graveyard never.
                    let choice = x_search.take().ok_or(EngineError::MissingSearchChoice)?;
                    if !choice.search_library || choice.graveyard_card.is_some() {
                        return Err(EngineError::IllegalSelection);
                    }
                    self.resolve_library_or_graveyard_search(
                        controller,
                        x,
                        card_types,
                        &choice,
                        entry_choice,
                    )?;
                }
                Effect::BoostControlledCreaturesByXUntilEndOfTurn => {
                    let amount = i32::from(x);
                    for (card, id) in self.controlled_creatures(controller)? {
                        self.game
                            .boost_until_end_of_turn(card, amount, amount)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::PermanentBoosted(id, amount, amount));
                    }
                }
                Effect::GainKeywordControlledCreaturesUntilEndOfTurn { keyword } => {
                    for (card, id) in self.controlled_creatures(controller)? {
                        self.game
                            .grant_keyword_until_end_of_turn(card, *keyword)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::KeywordGranted(id, *keyword, Duration::EndOfTurn));
                    }
                }
                Effect::DamageEachCreatureX { except_keyword } => {
                    self.fail_closed_on_unregistered_permanents()?;
                    let sources = self.registered_sources();
                    let mut damaged = Vec::new();
                    for (card, id) in &self.registered_permanents {
                        let characteristics = self.characteristics_for(&sources, *id)?;
                        if !characteristics.card_types.contains(&CardType::Creature)
                            || except_keyword
                                .is_some_and(|keyword| has_keyword(&characteristics, keyword))
                        {
                            continue;
                        }
                        // Loyalty and defense damage are not modeled.
                        if characteristics
                            .card_types
                            .iter()
                            .any(|kind| matches!(kind, CardType::Planeswalker | CardType::Battle))
                        {
                            return Err(EngineError::UnsupportedTarget);
                        }
                        // Protection prevents damage from a source of that color (CR 702.16e).
                        let prevented = object
                            .source_colors
                            .iter()
                            .any(|color| characteristics.protection_from.contains(color));
                        if x > 0 && !prevented {
                            damaged.push((*card, *id));
                        }
                    }
                    for (card, id) in damaged {
                        self.game
                            .mark_damage(card, u32::from(x))
                            .map_err(EngineError::Game)?;
                        self.events.push(Event::DamageDealt(id, x));
                    }
                }
                Effect::CreateTokensByX { token } => {
                    self.create_tokens(token, x, controller)?;
                }
                Effect::DestroyAll { .. } | Effect::CreateToken { .. } => self
                    .apply_effects_inner(
                        controller,
                        object.source_id,
                        std::slice::from_ref(effect),
                        &[],
                        None,
                        LibrarySearchChoice::FirstLegal,
                        entry_choice.clone(),
                    )?,
                _ => return Err(EngineError::StaticEffectCannotResolve),
            }
        }
        Ok(())
    }

    /// Finale of Devastation's search (`SearchLibraryOrGraveyardPutWithManaValueAtMostX`), in
    /// XMage's order: an optional library search (the library is shuffled whenever it was
    /// searched), then, only if it found nothing, an optional graveyard choice. A chosen card
    /// must be the controller's, in that zone, have one of `card_types`, and have mana value
    /// at most X (`{X}` counts 0 there); it is revealed and put onto the battlefield under
    /// the controller's control. The found card moves before the shuffle (CR 701.24: the
    /// put-onto-battlefield instruction precedes "then shuffle"); XMage shuffles first, which
    /// leaves an equally random library. Illegal answers fail closed (`IllegalSelection`).
    fn resolve_library_or_graveyard_search(
        &mut self,
        controller: PlayerId,
        x: u16,
        card_types: &[CardType],
        choice: &LibraryOrGraveyardChoice,
        entry_choice: &game::EntryChoice,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        if (choice.library_card.is_some() && !choice.search_library)
            || (choice.library_card.is_some() && choice.graveyard_card.is_some())
        {
            return Err(EngineError::IllegalSelection);
        }
        let eligible = |state: &Self, card: CardInstanceId, zone: game::Zone| {
            if !state.game.contains_card(card) || state.game.zone_of(card) != Ok(zone) {
                return Ok(false);
            }
            let definition = state
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            Ok::<_, EngineError>(
                definition
                    .card_types
                    .iter()
                    .any(|kind| card_types.contains(kind))
                    && definition_mana_value(definition)? <= u32::from(x),
            )
        };
        let found = match (choice.library_card, choice.graveyard_card) {
            (Some(card), None) => {
                if !eligible(self, card, game::Zone::Library(player))? {
                    return Err(EngineError::IllegalSelection);
                }
                Some(card)
            }
            (None, Some(card)) => {
                if !eligible(self, card, game::Zone::Graveyard(player))? {
                    return Err(EngineError::IllegalSelection);
                }
                Some(card)
            }
            _ => None,
        };
        if let Some(card) = found {
            self.enter_battlefield_without_triggers(card, controller, entry_choice.clone(), false)?;
            self.events.push(Event::CardsPutOntoBattlefield(vec![card]));
        }
        if choice.search_library {
            self.game
                .shuffle_library(player)
                .map_err(EngineError::Game)?;
            self.events
                .push(Event::LibrarySearchedAndShuffled(controller));
        }
        self.sync_zone_counts()
    }

    /// Registered battlefield permanents of any type `controller` controls now. Unregistered
    /// legacy permanents fail closed.
    fn controlled_permanents(
        &self,
        controller: PlayerId,
    ) -> Result<Vec<(CardInstanceId, ObjectId)>, EngineError> {
        self.fail_closed_on_unregistered_permanents()?;
        let mut permanents = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self
                .game
                .object(*card)
                .map_err(EngineError::Game)?
                .controller
                .get() as usize
                == controller
            {
                permanents.push((*card, *id));
            }
        }
        Ok(permanents)
    }

    /// Registered battlefield creatures `controller` controls now (CR 611.2c: an effect from a
    /// resolving spell fixes its affected set here). Unregistered legacy permanents fail
    /// closed.
    fn controlled_creatures(
        &self,
        controller: PlayerId,
    ) -> Result<Vec<(CardInstanceId, ObjectId)>, EngineError> {
        self.fail_closed_on_unregistered_permanents()?;
        let sources = self.registered_sources();
        let mut creatures = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self
                .game
                .object(*card)
                .map_err(EngineError::Game)?
                .controller
                .get() as usize
                == controller
                && self
                    .characteristics_for(&sources, *id)?
                    .card_types
                    .contains(&CardType::Creature)
            {
                creatures.push((*card, *id));
            }
        }
        Ok(creatures)
    }

    /// The number of colors among the battlefield permanents `controller` controls (XMage
    /// `ColorsAmongControlledPermanentsCount.ALL_PERMANENTS`: the union of their colors; a
    /// colorless permanent adds none, a multicolored one each of its colors once). Unregistered
    /// legacy permanents have no known colors: fail closed.
    fn colors_among_permanents_controlled(
        &self,
        controller: PlayerId,
    ) -> Result<usize, EngineError> {
        self.fail_closed_on_unregistered_permanents()?;
        let mut colors = BTreeSet::new();
        for id in self.registered_permanents.values() {
            if self
                .permanents
                .get(id)
                .is_some_and(|permanent| permanent.controller == controller)
            {
                colors.extend(self.object_colors(*id));
            }
        }
        Ok(colors.len())
    }

    /// Unregistered legacy permanents carry no definition, so "each creature" effects cannot
    /// see their characteristics and fail closed.
    fn fail_closed_on_unregistered_permanents(&self) -> Result<(), EngineError> {
        if self
            .permanents
            .keys()
            .any(|id| self.registered_card_for(*id).is_none())
        {
            return Err(EngineError::UnsupportedTarget);
        }
        Ok(())
    }

    /// State-based actions for every registered creature (CR 704.5f-g), performed
    /// simultaneously: 0 or less toughness puts it into its owner's graveyard even if
    /// indestructible; lethal marked damage destroys it unless it is indestructible.
    pub(crate) fn creature_state_based_actions(&mut self) -> Result<(), EngineError> {
        self.creature_toughness_and_damage_sba()?;
        self.planeswalker_state_based_actions()?;
        self.aura_state_based_actions()
    }

    /// While a registered battlefield permanent has a fixed equipped-creature boost
    /// (Skullclamp's +1/-1), the creature state-based actions (CR 704.5f-g) run after each
    /// resolution, so an equipped creature with 0 or less toughness dies before the next
    /// player receives priority. Without one, nothing is checked here.
    fn equipped_toughness_state_based_actions(&mut self) -> Result<(), EngineError> {
        let boosted = self.registered_permanents.keys().any(|card| {
            self.definitions.get(card).is_some_and(|definition| {
                definition.abilities.iter().any(|ability| {
                    ability
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, Effect::BoostEquippedCreature { .. }))
                })
            })
        });
        if boosted {
            self.creature_toughness_and_damage_sba()?;
        }
        Ok(())
    }

    /// Put pending dies triggers on the stack (scenario harness: after a scripted zone move).
    pub(crate) fn queue_pending_dies_triggers(&mut self) -> Result<(), EngineError> {
        self.queue_dies_triggers()
    }

    fn creature_toughness_and_damage_sba(&mut self) -> Result<(), EngineError> {
        let sources = self.registered_sources();
        let mut zero_toughness = Vec::new();
        let mut lethal = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let characteristics = self.characteristics_for(&sources, *id)?;
            if !characteristics.card_types.contains(&CardType::Creature) {
                continue;
            }
            let damage = self
                .game
                .object(*card)
                .map_err(EngineError::Game)?
                .marked_damage;
            if characteristics.toughness <= 0 {
                zero_toughness.push((*card, *id));
            } else if i64::from(damage) >= i64::from(characteristics.toughness)
                && !characteristics.indestructible
            {
                lethal.push((*card, *id));
            }
        }
        if zero_toughness.is_empty() && lethal.is_empty() {
            return Ok(());
        }
        let cards: Vec<_> = zero_toughness
            .iter()
            .chain(&lethal)
            .map(|(card, _)| *card)
            .collect();
        self.game
            .destroy_permanents(&cards)
            .map_err(EngineError::Game)?;
        for (_, id) in zero_toughness {
            self.events.push(Event::PermanentPutIntoGraveyard(id));
        }
        for (_, id) in lethal {
            self.events.push(Event::PermanentDestroyed(id));
        }
        self.sync_zone_counts()
    }

    /// Queue the "at the beginning of your upkeep/draw step / [each player's] first main
    /// phase" triggers of every registered battlefield permanent. `Controller`-scoped triggers
    /// fire only on their controller's turn; `EachPlayer`-scoped ones fire on every player's.
    /// Triggers go on the stack in APNAP order (CR 603.3b: the active player's first, so the
    /// others resolve first), each player's in card-registration order. Each trigger's
    /// intervening-if condition is checked now and again on resolution.
    /// The draw step's turn-based action and triggers: the active player draws a card (CR
    /// 504.1; an empty library is an attempted draw), then the "at the beginning of your draw
    /// step" triggers go on the stack (CR 504.2, `begin_step`).
    pub fn begin_draw_step(&mut self) -> Result<(), EngineError> {
        let active = self.active_player;
        self.draw_cards(active, 1)?;
        self.sync_zone_counts()?;
        self.begin_step(TriggerEvent::Draw)
    }

    pub fn begin_step(&mut self, event: TriggerEvent) -> Result<(), EngineError> {
        if !matches!(
            event,
            TriggerEvent::Upkeep | TriggerEvent::Draw | TriggerEvent::BeginningOfFirstMain
        ) {
            return Err(EngineError::UnsupportedCondition);
        }
        let players = self.players.len();
        let active = self.active_player;
        // CR 714.3b: as the active player's precombat main phase begins, they put a lore
        // counter on each Saga they control (a turn-based action, before the step's other
        // triggers are put on the stack).
        if event == TriggerEvent::BeginningOfFirstMain {
            let sagas: Vec<CardInstanceId> = self
                .game
                .cards_in(game::Zone::Battlefield)
                .iter()
                .copied()
                .filter(|card| {
                    self.registered_permanents.contains_key(card)
                        && self
                            .definitions
                            .get(card)
                            .and_then(Self::saga_final_chapter)
                            .is_some()
                        && self.game.object(*card).is_ok_and(|object| {
                            object.controller.get() as usize == active && !object.abilities_removed
                        })
                })
                .collect();
            for card in sagas {
                self.add_lore_counter(card)?;
            }
        }
        let mut sources = Vec::new();
        for (card, definition) in &self.definitions {
            if !self.game.contains_card(*card)
                || self.game.zone_of(*card).map_err(EngineError::Game)? != game::Zone::Battlefield
            {
                continue;
            }
            let object = self.game.object(*card).map_err(EngineError::Game)?;
            if object.abilities_removed {
                continue;
            }
            let controller = object.controller.get() as usize;
            sources.push((
                (controller + players - active) % players,
                controller,
                *card,
                definition.clone(),
            ));
        }
        // Stable: card-registration order within each player.
        sources.sort_by_key(|(apnap, ..)| *apnap);
        for (_, controller, card, definition) in sources {
            let source_id = self.legacy_object_id(card)?;
            self.queue_scoped_source_triggers(&definition, event, controller, source_id, active)?;
        }
        Ok(())
    }

    fn apply_effects_with_search_choice(
        &mut self,
        controller: PlayerId,
        source_id: ObjectId,
        effects: &[Effect],
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        if effects.iter().any(effect_uses_target) {
            return Err(EngineError::MissingTarget);
        }
        self.apply_effects_inner(
            controller,
            source_id,
            effects,
            &[],
            mana_choice,
            search_choice,
            game::EntryChoice::FirstLegal,
        )
    }

    /// The registered card a captured target refers to. Unregistered legacy permanents carry
    /// no card instance or definition, so targeted effects fail closed on them.
    fn registered_target(
        &self,
        targets: &[ObjectId],
    ) -> Result<(CardInstanceId, ObjectId), EngineError> {
        let [id] = targets else {
            return Err(EngineError::MissingTarget);
        };
        let card = self
            .registered_card_for(*id)
            .ok_or(EngineError::UnsupportedTarget)?;
        Ok((card, *id))
    }

    /// Ravenous (`Effect::EntersWithXPlusOneCounters`): the permanent that just entered from its
    /// resolving spell gets X +1/+1 counters as part of entering (CR 614.1c), before any
    /// trigger or state-based action looks at it. Nothing for X = 0 or another card.
    fn enter_with_x_counters(&mut self, card: CardInstanceId, x: u16) -> Result<(), EngineError> {
        let ravenous = self.definitions.get(&card).is_some_and(|definition| {
            definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Replacement
                    && ability.effects == [Effect::EntersWithXPlusOneCounters]
            })
        });
        if !ravenous || x == 0 {
            return Ok(());
        }
        self.game
            .add_counter(
                card,
                CounterType::PlusOnePlusOne.game_counter_name(),
                u32::from(x),
            )
            .map_err(EngineError::Game)?;
        self.sync_zone_counts()
    }

    /// Give the single registered target +`power`/+`toughness` until end of turn (layer 7c),
    /// then check its state-based actions: 0 or less toughness puts it into its owner's
    /// graveyard even if indestructible (CR 704.5f); marked damage at least its toughness
    /// destroys it (CR 704.5g).
    fn boost_target_until_end_of_turn(
        &mut self,
        targets: &[ObjectId],
        power: i32,
        toughness: i32,
    ) -> Result<(), EngineError> {
        let (card, id) = self.registered_target(targets)?;
        self.game
            .boost_until_end_of_turn(card, power, toughness)
            .map_err(EngineError::Game)?;
        self.events
            .push(Event::PermanentBoosted(id, power, toughness));
        let characteristics = self.characteristics_for(&self.registered_sources(), id)?;
        let damage = self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .marked_damage;
        let toughness = characteristics.toughness;
        if toughness <= 0 {
            self.game
                .destroy_permanents(&[card])
                .map_err(EngineError::Game)?;
            self.events.push(Event::PermanentPutIntoGraveyard(id));
            self.sync_zone_counts()?;
        } else if i64::from(damage) >= i64::from(toughness) && !characteristics.indestructible {
            self.game
                .destroy_permanents(&[card])
                .map_err(EngineError::Game)?;
            self.events.push(Event::PermanentDestroyed(id));
            self.sync_zone_counts()?;
        }
        Ok(())
    }

    /// Every registered battlefield permanent as a characteristics source.
    pub(crate) fn registered_sources(&self) -> Vec<(ObjectId, &CardDefinition)> {
        self.registered_permanents
            .iter()
            .filter_map(|(card, id)| {
                self.definitions
                    .get(card)
                    .map(|definition| (*id, definition))
            })
            .collect()
    }

    fn sync_controller_life_to_game(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        self.game.turn.active_player = game::PlayerId::new(self.active_player as u32);
        self.game.turn.number = u64::from(self.turn);
        self.game
            .player_mut(game::PlayerId::new(controller as u32))
            .map_err(EngineError::Game)?
            .life = self.players[controller].life;
        Ok(())
    }

    fn sync_controller_life_from_game(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        self.players[controller].life = self
            .game
            .player(game::PlayerId::new(controller as u32))
            .map_err(EngineError::Game)?
            .life;
        Ok(())
    }

    /// Deal `amount` damage from a resolving spell or ability to its single registered
    /// target (`DealDamageToTarget`): a noncreature planeswalker loses that many loyalty
    /// counters; a creature has the damage marked and its lethal-damage state-based action
    /// is checked; anything else fails closed.
    fn deal_damage_to_target(
        &mut self,
        targets: &[ObjectId],
        amount: u16,
    ) -> Result<(), EngineError> {
        let (card, id) = self.registered_target(targets)?;
        let characteristics = self.characteristics_for(&self.registered_sources(), id)?;
        // Damage to a noncreature planeswalker removes that many loyalty counters
        // (CR 120.3c), then the planeswalker state-based action applies (CR
        // 704.5i).
        if characteristics.card_types.contains(&CardType::Planeswalker)
            && !characteristics
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Creature | CardType::Battle))
        {
            if amount > 0 {
                self.damage_planeswalker(card, amount)?;
                self.events.push(Event::PlaneswalkerDamaged(id, amount));
                self.planeswalker_state_based_actions()?;
            }
            return Ok(());
        }
        // Defense counters, and a planeswalker that is also a creature, are not
        // modeled, so damage to them fails closed instead of being approximated.
        if !characteristics.card_types.contains(&CardType::Creature)
            || characteristics
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Planeswalker | CardType::Battle))
        {
            return Err(EngineError::UnsupportedTarget);
        }
        if amount > 0 {
            self.game
                .mark_damage(card, u32::from(amount))
                .map_err(EngineError::Game)?;
            self.events.push(Event::DamageDealt(id, amount));
        }
        // State-based actions for the damaged creature (CR 704.5f, 704.5g).
        let damage = self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .marked_damage;
        let toughness = characteristics.toughness;
        let lethal = toughness > 0
            && i64::from(damage) >= i64::from(toughness)
            && !characteristics.indestructible;
        if toughness <= 0 || lethal {
            self.game
                .destroy_permanents(&[card])
                .map_err(EngineError::Game)?;
            if lethal {
                self.events.push(Event::PermanentDestroyed(id));
            }
            self.sync_zone_counts()?;
        }
        Ok(())
    }

    /// Resolve one `SearchLibraryPut` for `controller` answered by `choice` (the shared game
    /// performs the search, entry, and shuffle; life and zone counts are synced back).
    fn resolve_search_library_put(
        &mut self,
        controller: PlayerId,
        effect: &Effect,
        choice: LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        if self.definitions.is_empty() && self.players.iter().any(|player| player.library_cards > 0)
        {
            return Err(EngineError::MissingDefinition);
        }
        self.game.turn.active_player = game::PlayerId::new(self.active_player as u32);
        self.game.turn.number = u64::from(self.turn);
        let player_id = game::PlayerId::new(controller as u32);
        self.game
            .player_mut(player_id)
            .map_err(EngineError::Game)?
            .life = self.players[controller].life;
        let result = self
            .game
            .resolve_library_search(player_id, effect, &self.definitions, choice)
            .map_err(EngineError::Game)?;
        self.players[controller].life =
            self.game.player(player_id).map_err(EngineError::Game)?.life;
        self.sync_zone_counts()?;
        self.events.push(Event::LibrarySearchResolved {
            selected: result.selected,
            revealed: result.revealed,
            shuffled: result.shuffled,
        });
        Ok(())
    }

    // Seven parameters: targets and each resolution choice are independent.
    #[allow(clippy::too_many_arguments)]
    fn apply_effects_inner(
        &mut self,
        controller: PlayerId,
        source_id: ObjectId,
        effects: &[Effect],
        targets: &[ObjectId],
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
        entry_choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        // Last known information of a single registered battlefield target, captured before
        // any effect moves it: (card, owner, controller).
        let target_lki = match targets {
            [id] => match self.registered_card_on_battlefield(*id) {
                Some(card) => Some((
                    card,
                    self.game.card(card).map_err(EngineError::Game)?.owner.get() as usize,
                    self.game
                        .object(card)
                        .map_err(EngineError::Game)?
                        .controller
                        .get() as usize,
                )),
                None => None,
            },
            _ => None,
        };
        // The latest `SearchLibraryPut` of this resolution and whether it was declined
        // (`Effect::RepeatPreviousSearchIf`).
        let mut previous_search: Option<(&Effect, bool)> = None;
        for effect in effects {
            match effect {
                Effect::WinGame => self.win_game(controller)?,
                Effect::RepeatPreviousSearchIf { condition } => {
                    let Some((search, declined)) = previous_search else {
                        return Err(EngineError::RepeatWithoutSearch);
                    };
                    if declined
                        || !self.activation_condition_matches(
                            condition,
                            controller,
                            Some(source_id),
                        )?
                    {
                        continue;
                    }
                    let choice = if !self.repeat_search_choices.is_empty() {
                        self.repeat_search_choices.remove(0)
                    } else if search_choice == LibrarySearchChoice::FirstLegal {
                        LibrarySearchChoice::FirstLegal
                    } else {
                        return Err(EngineError::MissingSearchChoice);
                    };
                    previous_search = Some((search, choice == LibrarySearchChoice::Decline));
                    self.resolve_search_library_put(controller, search, choice)?;
                }
                Effect::UntapAllControlledCreatures => {
                    self.untap_all_controlled_creatures(controller)?
                }
                Effect::ReturnCreatureCardsFromGraveyardToBattlefield { maximum_mana_value } => {
                    self.return_creature_cards_from_graveyard(
                        controller,
                        *maximum_mana_value,
                        &entry_choice,
                    )?
                }
                Effect::AdditionalCombatAndMainPhase => {
                    // XMage: "If it's somehow not a main phase when [it] resolves, all it does
                    // is [the other effects]. No new phases are created."
                    if matches!(
                        self.game.turn.phase,
                        game::Phase::PrecombatMain | game::Phase::PostcombatMain
                    ) {
                        self.game
                            .turn
                            .add_combat_and_main()
                            .map_err(EngineError::Game)?;
                        self.events.push(Event::AdditionalCombatAndMainPhaseAdded);
                    }
                }
                // Resolved by `resolve_ability_object` with the searching player's answer.
                Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield
                | Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped => {
                    return Err(EngineError::MissingSearchChoice);
                }
                Effect::ExileTarget | Effect::ExileTargetControllerGainsLifeEqualPower => {
                    let (card, id) = self.registered_target(targets)?;
                    if self.game.card(card).map_err(EngineError::Game)?.commander {
                        // The commander's exile-to-command-zone replacement is not modeled.
                        return Err(EngineError::UnsupportedTarget);
                    }
                    // Power and controller before the exile (XMage reads the permanent).
                    let power = self
                        .characteristics_for(&self.registered_sources(), id)?
                        .power;
                    let target_controller = self
                        .game
                        .object(card)
                        .map_err(EngineError::Game)?
                        .controller
                        .get() as usize;
                    self.game
                        .move_card(card, game::Zone::Exile)
                        .map_err(EngineError::Game)?;
                    self.sync_zone_counts()?;
                    self.events.push(Event::TargetExiled(id));
                    if matches!(effect, Effect::ExileTargetControllerGainsLifeEqualPower)
                        && power > 0
                    {
                        self.players[target_controller].life += power;
                    }
                }
                Effect::AttachSourceEquipmentToTarget => {
                    self.attach_source_equipment(source_id, targets)?;
                }
                // Resolved only as the single effect of their own stack objects
                // (`resolve_eternalize`, `resolve_artifact_token_copy`).
                Effect::EternalizeSourceCard | Effect::CreateArtifactTokenCopyOfSource => {
                    return Err(EngineError::UnsupportedTokenCopy);
                }
                // Resolved only as the single effect of its own stack object
                // (`resolve_enduring_glimmer`).
                Effect::ReturnDiedSourceAsEnchantment => {
                    return Err(EngineError::UnsupportedDiesTrigger);
                }
                // Resolved only with its draw as The Great Henge's trigger
                // (`resolve_great_henge_trigger`), which carries the entered permanent.
                Effect::PutPlusOneCounterOnEnteredPermanent => {
                    return Err(EngineError::UnsupportedTarget);
                }
                // Static, attachment, and mana-trigger parts never resolve from the stack.
                Effect::EnchantLand
                | Effect::EnchantForest
                | Effect::ChooseColorAsEnters
                | Effect::ChooseCreatureTypeAsEnters
                | Effect::LookAtTopCardOfLibraryAnyTime
                | Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary
                | Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl
                | Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature
                | Effect::CantBeCounteredSource
                | Effect::AttachToTarget
                | Effect::AddManaToEnchantedPermanentController { .. }
                | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
                | Effect::AllLandsHaveBasicLandType { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                Effect::CreateTokensWithHasteUntilEndOfTurn { token, amount } => {
                    let created =
                        self.create_tokens_returning(token, u16::from(*amount), controller)?;
                    // `GainAbilityTargetEffect(HasteAbility)` fixed to exactly these tokens,
                    // until end of turn.
                    for card in created {
                        self.game
                            .grant_keyword_until_end_of_turn(card, Keyword::Haste)
                            .map_err(EngineError::Game)?;
                        let id = self.legacy_object_id(card)?;
                        self.events.push(Event::KeywordGranted(
                            id,
                            Keyword::Haste,
                            Duration::EndOfTurn,
                        ));
                    }
                }
                Effect::DestroyEach { filter } => self.destroy_each(controller, filter)?,
                Effect::CounterTargetSpell => {
                    // The general path already checked the target spec (spell, filter); the
                    // spell must still be on the stack (CR 608.2b), otherwise nothing happens.
                    let index = match targets {
                        [id] => self.stack_spell_index(*id),
                        _ => return Err(EngineError::UnsupportedTarget),
                    };
                    match index {
                        Some(index) => self.counter_stack_spell(index)?,
                        None => self.events.push(Event::AbilityFizzled),
                    }
                }
                // Only `resolve_ability_object` answers the "you may" (Aura Shards).
                Effect::MayDestroyTarget => return Err(EngineError::MissingCostChoice),
                // Harvestrite Host: the resolution count was recorded as the ability started
                // resolving (`resolve_ability_object`).
                Effect::DrawCardsIfAbilityResolvedTimesThisTurn { times, amount } => {
                    let count = self
                        .ability_resolutions_this_turn
                        .get(&source_id)
                        .copied()
                        .unwrap_or(0);
                    if count == u32::from(*times) {
                        self.draw_cards(controller, *amount)?;
                    }
                }
                Effect::DestroyTarget => {
                    let (card, id) = self.registered_target(targets)?;
                    if self.game.card(card).map_err(EngineError::Game)?.commander {
                        // The commander's graveyard-to-command-zone replacement is not
                        // modeled.
                        return Err(EngineError::UnsupportedTarget);
                    }
                    let characteristics =
                        self.characteristics_for(&self.registered_sources(), id)?;
                    if !characteristics.indestructible {
                        self.game
                            .destroy_permanents(&[card])
                            .map_err(EngineError::Game)?;
                        self.events.push(Event::PermanentDestroyed(id));
                        self.sync_zone_counts()?;
                    }
                }
                Effect::CreateTokenForTargetController { token, amount } => {
                    let (card, _, lki_controller) =
                        target_lki.ok_or(EngineError::UnsupportedTarget)?;
                    // `getControllerOfFirstTargetOrLKI`: the permanent's current controller if
                    // it is still the same object on the battlefield, else its last known one.
                    let receiver = if self
                        .registered_permanents
                        .get(&card)
                        .is_some_and(|id| targets.first() == Some(id))
                        && self.game.zone_of(card) == Ok(game::Zone::Battlefield)
                    {
                        self.game
                            .object(card)
                            .map_err(EngineError::Game)?
                            .controller
                            .get() as usize
                    } else {
                        lki_controller
                    };
                    self.create_tokens(token, u16::from(*amount), receiver)?;
                }
                Effect::ShuffleTargetIntoOwnersLibrary => {
                    let (card, id) = self.registered_target(targets)?;
                    let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
                    if self.game.card(card).map_err(EngineError::Game)?.commander {
                        // The commander's library-to-command-zone replacement is not modeled.
                        return Err(EngineError::UnsupportedTarget);
                    }
                    // Onto the top (XMage `toTop`), then the whole library is shuffled.
                    self.game
                        .move_card(card, game::Zone::Library(owner))
                        .map_err(EngineError::Game)?;
                    self.game
                        .shuffle_library(owner)
                        .map_err(EngineError::Game)?;
                    self.sync_zone_counts()?;
                    self.events
                        .push(Event::ShuffledIntoLibrary(id, owner.get() as usize));
                }
                Effect::OwnerRevealsTopPermanentOntoBattlefield => {
                    let (_, owner, _) = target_lki.ok_or(EngineError::UnsupportedTarget)?;
                    let library = game::Zone::Library(game::PlayerId::new(owner as u32));
                    let Some(top) = self.game.cards_in(library).last().copied() else {
                        continue;
                    };
                    let definition = self
                        .definitions
                        .get(&top)
                        .ok_or(EngineError::MissingDefinition)?;
                    // Putting an Aura onto the battlefield needs an attachment choice
                    // (CR 303.4f), which is not modeled.
                    if definition.subtypes.contains(&crate::ir::Subtype::Aura) {
                        return Err(EngineError::UnsupportedTarget);
                    }
                    self.events.push(Event::TopCardRevealed(owner, top));
                    if game::is_permanent_card(definition) {
                        self.enter_battlefield_without_triggers(
                            top,
                            owner,
                            entry_choice.clone(),
                            false,
                        )?;
                        self.events.push(Event::CardsPutOntoBattlefield(vec![top]));
                    }
                }
                Effect::SearchLibraryPut { .. } => {
                    previous_search = Some((effect, search_choice == LibrarySearchChoice::Decline));
                    self.resolve_search_library_put(controller, effect, search_choice.clone())?;
                }
                Effect::AddManaAnyColor { amount } => {
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    if color == ColoredMana::Colorless {
                        return Err(EngineError::InvalidManaChoice);
                    }
                    *self.players[controller].mana.entry(color).or_default() += amount;
                    self.events
                        .push(Event::ManaAdded(controller, color, *amount));
                }
                Effect::AddMana { mana, amount } => {
                    let color = ColoredMana::try_from(*mana)?;
                    *self.players[controller].mana.entry(color).or_default() += amount;
                    self.events
                        .push(Event::ManaAdded(controller, color, *amount));
                }
                Effect::AddManaChoice { choices, amount } => {
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    let symbol = match color {
                        ColoredMana::White => ManaSymbol::White,
                        ColoredMana::Blue => ManaSymbol::Blue,
                        ColoredMana::Black => ManaSymbol::Black,
                        ColoredMana::Red => ManaSymbol::Red,
                        ColoredMana::Green => ManaSymbol::Green,
                        ColoredMana::Colorless => ManaSymbol::Colorless,
                    };
                    if !choices.contains(&symbol) {
                        return Err(EngineError::InvalidManaChoice);
                    }
                    *self.players[controller].mana.entry(color).or_default() += amount;
                    self.events
                        .push(Event::ManaAdded(controller, color, *amount));
                }
                Effect::AddManaCommanderIdentity { amount } => {
                    if self.players[controller].commander_colors.is_empty() && mana_choice.is_none()
                    {
                        continue;
                    }
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    if color == ColoredMana::Colorless
                        || !self.players[controller].commander_colors.contains(&color)
                    {
                        return Err(EngineError::InvalidCommanderColor);
                    }
                    *self.players[controller].mana.entry(color).or_default() += amount;
                    self.events
                        .push(Event::ManaAdded(controller, color, *amount));
                }
                Effect::AddManaForEachControlledPermanent {
                    mana,
                    player,
                    card_types,
                } => {
                    let receiver = match player {
                        crate::ir::AffectedPlayer::Controller => controller,
                        crate::ir::AffectedPlayer::ActivePlayer => self.active_player,
                        _ => return Err(EngineError::StaticEffectCannotResolve),
                    };
                    let color = ColoredMana::try_from(*mana)?;
                    // Counted on resolution from current characteristics (type-changing
                    // statics included). Unregistered legacy permanents have no definitions,
                    // so their presence fails closed.
                    if self
                        .permanents
                        .keys()
                        .any(|id| self.registered_card_for(*id).is_none())
                    {
                        return Err(EngineError::UnsupportedTarget);
                    }
                    let sources = self.registered_sources();
                    let mut count = 0u8;
                    for id in self.registered_permanents.values() {
                        let permanent = self
                            .permanents
                            .get(id)
                            .ok_or(EngineError::UnknownPermanent)?;
                        if permanent.controller != receiver {
                            continue;
                        }
                        let characteristics = self.characteristics_for(&sources, *id)?;
                        if characteristics
                            .card_types
                            .iter()
                            .any(|kind| card_types.contains(kind))
                        {
                            count = count
                                .checked_add(1)
                                .ok_or(EngineError::ArithmeticOverflow)?;
                        }
                    }
                    if count == 0 {
                        continue;
                    }
                    let resources_before = self.players.clone();
                    let pool = self.players[receiver].mana.entry(color).or_default();
                    *pool = pool
                        .checked_add(count)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                    if !self.definitions.is_empty() {
                        self.sync_player_resources(&resources_before)?;
                    }
                    self.events.push(Event::ManaAdded(receiver, color, count));
                }
                Effect::ChangeLife { player, amount } => {
                    self.for_each_affected_player(controller, *player, |state| {
                        state.life += i32::from(*amount);
                    })?;
                }
                Effect::DealDamage { player, amount } => {
                    // Damage to a player with protection from everything is prevented.
                    for receiver in self.affected_players(controller, *player)? {
                        if self.protected_players.contains(&receiver) {
                            if *amount > 0 {
                                self.events
                                    .push(Event::DamageToPlayerPrevented(receiver, *amount));
                            }
                        } else {
                            self.players[receiver].life -= i32::from(*amount);
                        }
                    }
                }
                Effect::MeldSourceWith { partner, .. } => {
                    // CR 701.42c / XMage `MeldEffect`: only if the controller both owns and
                    // controls the source and a permanent named `partner` does anything happen;
                    // otherwise nothing happens (no last known information is needed).
                    let owns_and_controls =
                        |state: &Self, card: CardInstanceId| -> Result<bool, EngineError> {
                            Ok(state
                                .game
                                .card(card)
                                .map_err(EngineError::Game)?
                                .owner
                                .get() as usize
                                == controller
                                && state
                                    .game
                                    .object(card)
                                    .map_err(EngineError::Game)?
                                    .controller
                                    .get() as usize
                                    == controller)
                        };
                    if let Some(source) = self.registered_card_on_battlefield(source_id)
                        && owns_and_controls(self, source)?
                    {
                        for card in self.game.cards_in(game::Zone::Battlefield).to_vec() {
                            if card != source
                                && self
                                    .definitions
                                    .get(&card)
                                    .is_some_and(|definition| definition.name == *partner)
                                && owns_and_controls(self, card)?
                            {
                                return Err(EngineError::UnsupportedMeld);
                            }
                        }
                    }
                }
                Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn => {
                    self.protected_players.insert(controller);
                    self.events
                        .push(Event::PlayerGainedProtectionFromEverything(controller));
                }
                Effect::ControllerLosesLifePerSourceCounter { counter } => {
                    let count = self.source_counters_on_resolution(source_id, *counter)?;
                    if count > 0 {
                        let resources_before = self.players.clone();
                        let loss =
                            i32::try_from(count).map_err(|_| EngineError::ArithmeticOverflow)?;
                        self.players[controller].life = self.players[controller]
                            .life
                            .checked_sub(loss)
                            .ok_or(EngineError::ArithmeticOverflow)?;
                        if !self.definitions.is_empty() {
                            self.sync_player_resources(&resources_before)?;
                        }
                        self.events.push(Event::LifeLost(controller, count));
                    }
                }
                Effect::DrawCardsPerSourceCounter { counter } => {
                    let count = self.source_counters_on_resolution(source_id, *counter)?;
                    let count = u8::try_from(count).map_err(|_| EngineError::ArithmeticOverflow)?;
                    if count > 0 {
                        self.draw_cards(controller, count)?;
                    }
                }
                // Resolved only with explicit answers (`resolve_top_with_discover_choice`).
                Effect::Discover { .. } => return Err(EngineError::MissingRandomChoice),
                Effect::DrawCards { amount } => self.draw_cards(controller, *amount)?,
                Effect::PutCommanderFromCommandZoneIntoHand => {
                    self.put_commander_into_hand(controller)?
                }
                Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {
                    let color =
                        self.land_producible_mana_choice(controller, source_id, mana_choice)?;
                    *self.players[controller].mana.entry(color).or_default() += 1;
                    self.events.push(Event::ManaAdded(controller, color, 1));
                }
                // Resolved only through `resolve_top_with_etali_choice` (the ordered cast list).
                Effect::EachPlayerExilesUntilNonlandYouMayCastFree => {
                    return Err(EngineError::MissingRandomChoice);
                }
                Effect::TransformSource => return Err(EngineError::UnsupportedTransform),
                Effect::DamagedPlayerGetsPoisonCountersEqualToDamage => {
                    return Err(EngineError::UnsupportedPoison);
                }
                Effect::SourceGainsAbility { ability } => {
                    self.source_gains_ability(source_id, ability)?;
                }
                Effect::SearchLibraryPutArtifactWithManaCost { costs } => {
                    self.search_artifact_with_mana_cost(
                        controller,
                        costs,
                        &search_choice,
                        &entry_choice,
                    )?;
                }
                // Static; never resolves from the stack.
                Effect::SagaLoreCounters { .. }
                | Effect::BoostSourcePerArtifactYouControl
                | Effect::SetBasePowerToughnessSourcePerCount { .. }
                | Effect::CreateTwiceThatManyTokens { .. }
                | Effect::EntersTriggersTriggerAdditionalTime
                | Effect::BoostColorlessCreaturesYouControl { .. }
                | Effect::BoostCreaturesYouControl { .. }
                | Effect::BoostCreatureTokensYouControl { .. }
                | Effect::EntersWithXPlusOneCounters
                | Effect::OffspringCost { .. }
                | Effect::BoostCreatureTokensYouControlAtClassLevel { .. }
                | Effect::BoostOtherControlledRabbitsBatsBirdsMice { .. }
                | Effect::BoostEquippedCreature { .. }
                | Effect::PlayersCantActivateLoyaltyAbilities
                | Effect::AlternativeCost { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                // Resolved only through `resolve_top_with_retarget_choice` (the controller's
                // retarget answers); any other path fails closed.
                Effect::ChooseNewTargetsForTargetStackObject
                | Effect::ChangeTargetOfTargetSingleTargetStackObject => {
                    return Err(EngineError::MissingRetargetChoice);
                }
                // Resolved target by target (`resolve_each_legal_target`); any other path fails
                // closed.
                Effect::CantBlockTargetThisTurn | Effect::PhaseOutTarget => {
                    return Err(EngineError::UnsupportedTarget);
                }
                // Resolved only with explicit random answers (`resolve_top_with_trickery_choice`,
                // `resolve_top_with_random_discard`); any other path fails closed.
                Effect::CounterTargetSpellMillRandomExileUntilMayCastFree
                | Effect::DiscardAtRandomIfArtifactDamageEachOpponent { .. }
                | Effect::DiscardAtRandom => {
                    return Err(EngineError::MissingRandomChoice);
                }
                Effect::ExileTopMayPlayThisTurnCreateTokensByKind {
                    count,
                    land_token,
                    nonland_token,
                } => self.exile_top_may_play(controller, *count, land_token, nonland_token)?,
                // Resolved with the players' votes by `resolve_top_with_votes`.
                Effect::VoteCarnageOrHomage => return Err(EngineError::MissingVoteChoice),
                Effect::PlayerDrawsCards { player, amount } => {
                    let drawer = match player {
                        crate::ir::AffectedPlayer::Controller => controller,
                        crate::ir::AffectedPlayer::ActivePlayer => self.active_player,
                        _ => return Err(EngineError::StaticEffectCannotResolve),
                    };
                    // A player who has left the game draws nothing.
                    if !self.player_eliminated(drawer)? {
                        self.draw_cards(drawer, *amount)?;
                    }
                }
                Effect::GainControlOfSource { player } => {
                    let gainer = match player {
                        crate::ir::AffectedPlayer::Controller => controller,
                        crate::ir::AffectedPlayer::ActivePlayer => self.active_player,
                        _ => return Err(EngineError::StaticEffectCannotResolve),
                    };
                    // `getSourcePermanentIfItStillExists`: only the same object, still on the
                    // battlefield; a player who left the game gains nothing.
                    let Some(card) = self.registered_card_on_battlefield(source_id) else {
                        if self.registered_card_for(source_id).is_none()
                            && self.permanents.contains_key(&source_id)
                        {
                            // An unregistered legacy source cannot change controllers.
                            return Err(EngineError::UnsupportedTarget);
                        }
                        continue;
                    };
                    if self.player_eliminated(gainer)? {
                        continue;
                    }
                    if self
                        .game
                        .gain_control(card, game::PlayerId::new(gainer as u32))
                        .map_err(EngineError::Game)?
                    {
                        self.sync_zone_counts()?;
                        self.events.push(Event::ControlChanged(source_id, gainer));
                    }
                }
                Effect::BoostTarget {
                    power,
                    toughness,
                    duration: Duration::EndOfTurn,
                } => {
                    self.boost_target_until_end_of_turn(targets, *power, *toughness)?;
                }
                // No "until your next turn" boost is modeled.
                Effect::BoostTarget {
                    duration: Duration::UntilYourNextTurn,
                    ..
                } => return Err(EngineError::StaticEffectCannotResolve),
                // Scry 1 (CR 701.22): the controller's answer puts the top card on the bottom or
                // leaves it; an empty library needs (and takes) no answer.
                Effect::Scry { amount: 1 } => {
                    let answer = self.scry_choice.take();
                    let player = game::PlayerId::new(controller as u32);
                    let top = self
                        .game
                        .cards_in(game::Zone::Library(player))
                        .last()
                        .copied();
                    match (top, answer) {
                        (None, None) => {}
                        (None, Some(_)) => return Err(EngineError::UnexpectedScryChoice),
                        (Some(_), None) => return Err(EngineError::MissingScryChoice),
                        (Some(_), Some(false)) => {}
                        (Some(card), Some(true)) => {
                            self.game
                                .move_within_library_to_bottom(player, card)
                                .map_err(EngineError::Game)?;
                        }
                    }
                    self.events
                        .push(Event::Scried(controller, answer == Some(true)));
                }
                Effect::Scry { .. } => return Err(EngineError::UnsupportedTarget),
                Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards => {
                    self.resolve_sylvan_library(controller)?;
                }
                // For the Common Good's effects resolve only together, with its X and target
                // (`resolve_for_the_common_good`); anywhere else they fail closed.
                Effect::CreateXTokenCopiesOfTarget
                | Effect::CreateTokenCopyOfTarget
                | Effect::ControlledTokensGainIndestructibleUntilYourNextTurn
                | Effect::GainLifePerControlledToken
                // A static grant (`granted_abilities`), never resolved.
                | Effect::ControlledCreatureTokensHaveAnyColorMana
                | Effect::ControlledCreaturesHaveAnyColorMana
                // A spell-cost modification read while casting (`spell_casting_cost`).
                | Effect::ReduceSourceSpellCostByGreatestControlledPower
                | Effect::TieredControlledCreatureAnthem { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                Effect::CreateTokenCopyOfEachControlledToken => {
                    self.copy_each_controlled_token(controller)?;
                }
                // A Class's level-up (CR 716.2a): a Class that left the battlefield (or became a
                // new object) gains nothing; otherwise it becomes that level and its "when this
                // Class becomes level N" triggers.
                Effect::GainClassLevel { level } => {
                    let Some(card) = self.registered_card_on_battlefield(source_id) else {
                        continue;
                    };
                    let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
                    self.class_levels.insert(card, (object, *level));
                    let definition = self
                        .definitions
                        .get(&card)
                        .ok_or(EngineError::MissingDefinition)?
                        .clone();
                    let permanent = self.game.object(card).map_err(EngineError::Game)?;
                    if !permanent.abilities_removed {
                        let owner = permanent.controller.get() as usize;
                        self.queue_source_triggers(
                            &definition,
                            TriggerEvent::SourceBecomesClassLevel(*level),
                            owner,
                            source_id,
                        )?;
                    }
                }
                // Offspring: a 1/1 token copy of the source permanent's copiable values. A source
                // that left the battlefield (its last known information) fails closed.
                Effect::CreateOneOneTokenCopyOfSource => {
                    let card = self
                        .registered_card_on_battlefield(source_id)
                        .ok_or(EngineError::UnsupportedSourceLastKnownInformation)?;
                    if self.face_restore.contains_key(&card)
                        || self.gained_restore.contains_key(&card)
                        || self.game.is_token(card)
                    {
                        return Err(EngineError::UnsupportedTokenCopy);
                    }
                    let mut definition = self
                        .definitions
                        .get(&card)
                        .ok_or(EngineError::MissingDefinition)?
                        .clone();
                    definition.power = 1;
                    definition.toughness = 1;
                    let colors = self.color_overrides.get(&card).cloned();
                    self.create_token_copy(card, definition, colors, controller)?;
                }
                // Warren Warleader: the tokens enter tapped and attacking (CR 508.4); they
                // were never declared as attackers.
                Effect::CreateTokensTappedAndAttacking { token, amount } => {
                    for created in self.create_tokens_returning(token, *amount, controller)? {
                        self.game.tap(created).map_err(EngineError::Game)?;
                        let id = *self
                            .registered_permanents
                            .get(&created)
                            .ok_or(EngineError::UnknownPermanent)?;
                        if let Some(permanent) = self.permanents.get_mut(&id) {
                            permanent.tapped = true;
                        }
                        self.attacking.push(id);
                    }
                    self.sync_zone_counts()?;
                }
                // The affected set (attacking creatures the controller controls) is fixed now
                // (CR 611.2c).
                Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn { power, toughness } => {
                    for (card, id) in self.controlled_creatures(controller)? {
                        if !self.attacking.contains(&id) {
                            continue;
                        }
                        self.game
                            .boost_until_end_of_turn(card, *power, *toughness)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::PermanentBoosted(id, *power, *toughness));
                    }
                }
                // Jacked Rabbit: the source's power now (negative as 0); a source that left
                // the battlefield (its last known information) fails closed.
                Effect::CreateTokensEqualToSourcePower { token } => {
                    if self.registered_card_on_battlefield(source_id).is_none() {
                        return Err(EngineError::UnsupportedSourceLastKnownInformation);
                    }
                    let power = self
                        .characteristics_for(&self.registered_sources(), source_id)?
                        .power;
                    let amount =
                        u16::try_from(power.max(0)).map_err(|_| EngineError::ArithmeticOverflow)?;
                    self.create_tokens(token, amount, controller)?;
                }
                // Hare Raising: X is the number of creatures the controller controls now, on
                // resolution (CR 608.2h).
                Effect::BoostTargetPerControlledCreatureUntilEndOfTurn => {
                    let count = i32::try_from(self.controlled_creatures(controller)?.len())
                        .map_err(|_| EngineError::ArithmeticOverflow)?;
                    self.boost_target_until_end_of_turn(targets, count, count)?;
                }
                Effect::AddRestrictedMana {
                    mana: ManaSymbol::Colorless,
                    amount,
                    restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
                } => {
                    let resources_before = self.players.clone();
                    let pool = &mut self.players[controller].restricted_mana;
                    *pool = pool
                        .checked_add(*amount)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                    if !self.definitions.is_empty() {
                        self.sync_player_resources(&resources_before)?;
                    }
                    self.events
                        .push(Event::RestrictedManaAdded(controller, *amount));
                }
                Effect::AddRestrictedMana { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                Effect::AddConditionalManaAnyColor {
                    amount,
                    condition,
                    spell_cant_be_countered,
                } => {
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    if color == ColoredMana::Colorless {
                        return Err(EngineError::InvalidManaChoice);
                    }
                    let spend = match condition {
                        crate::ir::SpellManaCondition::LegendarySpell => {
                            ConditionalSpend::LegendarySpell
                        }
                        crate::ir::SpellManaCondition::CreatureSpellOfChosenType => {
                            ConditionalSpend::CreatureSpellOfType(
                                self.source_chosen_creature_type(source_id),
                            )
                        }
                    };
                    let unit = ConditionalMana {
                        color,
                        spend,
                        spell_cant_be_countered: *spell_cant_be_countered,
                    };
                    let pool = &mut self.players[controller].conditional_mana;
                    for _ in 0..*amount {
                        pool.push(unit.clone());
                    }
                    self.events
                        .push(Event::ConditionalManaAdded(controller, color, *amount));
                }
                Effect::AddChosenColorManaPerCount { count } => {
                    let amount =
                        self.chosen_color_mana_count(controller, source_id, *count, mana_choice)?;
                    if amount > 0 {
                        let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                        if color == ColoredMana::Colorless {
                            return Err(EngineError::InvalidManaChoice);
                        }
                        let pool = self.players[controller].mana.entry(color).or_default();
                        *pool = pool
                            .checked_add(amount)
                            .ok_or(EngineError::ArithmeticOverflow)?;
                        self.events
                            .push(Event::ManaAdded(controller, color, amount));
                    }
                }
                // A modal ability resolves only its chosen mode (`push_modal_trigger`).
                Effect::Modal { .. } => return Err(EngineError::MissingModeChoice),
                // Resolved only through `resolve_jeskas_will` (its player target is not an
                // object id); any other path fails closed.
                Effect::AddManaForEachCardInTargetOpponentHand { .. }
                | Effect::ExileTopMayPlayThisTurn { .. } => {
                    return Err(EngineError::UnsupportedTarget);
                }
                Effect::AddCountersToSource { counter, amount } => {
                    // A source that left the battlefield gets no counters (CR 608.2b: the
                    // ability still resolves, it just can't affect an object that is gone).
                    if !self.permanents.contains_key(&source_id) {
                        continue;
                    }
                    if self.modifiers.prevent_counters {
                        self.events
                            .push(Event::CountersPrevented(source_id, *counter, *amount));
                    } else {
                        match counter {
                            CounterType::PlusOnePlusOne => {
                                let source = self
                                    .permanents
                                    .get_mut(&source_id)
                                    .ok_or(EngineError::UnknownPermanent)?;
                                source.plus_one_counters = source
                                    .plus_one_counters
                                    .checked_add(*amount)
                                    .ok_or(EngineError::ArithmeticOverflow)?;
                                // A registered source keeps its counters on the shared game's
                                // object: `sync_zone_counts` rebuilds the permanent from it,
                                // so a legacy-only increment was lost at the next sync
                                // (Baylen's pump never grew Baylen; Jan 1, 2027).
                                if let Some(card) = self.registered_card_on_battlefield(source_id) {
                                    self.game
                                        .add_counter(card, counter.game_counter_name(), u32::from(*amount))
                                        .map_err(EngineError::Game)?;
                                }
                            }
                            // Wish and burden counters are stored only on registered game
                            // objects; an unregistered legacy source fails closed.
                            CounterType::Wish
                            | CounterType::Burden
                            | CounterType::Lore
                            | CounterType::Loyalty => {
                                let card = self
                                    .registered_card_on_battlefield(source_id)
                                    .ok_or(EngineError::StaticEffectCannotResolve)?;
                                let object =
                                    self.game.object_mut(card).map_err(EngineError::Game)?;
                                let current = object
                                    .counters
                                    .entry(counter.game_counter_name().to_owned())
                                    .or_default();
                                *current = current
                                    .checked_add(u32::from(*amount))
                                    .ok_or(EngineError::ArithmeticOverflow)?;
                            }
                        }
                        self.events
                            .push(Event::CountersAdded(source_id, *counter, *amount));
                    }
                }
                Effect::GrantKeywordToSource { keyword, duration } => {
                    let Some(source) = self.permanents.get_mut(&source_id) else {
                        continue;
                    };
                    match (keyword, duration) {
                        (Keyword::Trample, Duration::EndOfTurn) => {
                            source.trample_until_turn = Some(self.turn);
                        }
                        _ => return Err(EngineError::UnsupportedKeywordDuration),
                    }
                    self.events
                        .push(Event::KeywordGranted(source_id, *keyword, *duration));
                }
                Effect::UntapSource => {
                    if let Some(card) = self.registered_card_for(source_id) {
                        // Shared untap: a source that left the battlefield is not untapped,
                        // and stun counters and can't-untap restrictions still apply.
                        if self.game.zone_of(card).map_err(EngineError::Game)?
                            == game::Zone::Battlefield
                            && self.game.untap(card).map_err(EngineError::Game)?
                        {
                            if let Some(permanent) = self.permanents.get_mut(&source_id) {
                                permanent.tapped = false;
                            }
                            self.events.push(Event::PermanentUntapped(source_id));
                        }
                    } else if let Some(source) = self.permanents.get_mut(&source_id) {
                        source.tapped = false;
                    }
                }
                Effect::SelfEntry { .. }
                | Effect::StaticSourceKeyword { .. }
                | Effect::AdditionalLandPlays { .. }
                | Effect::ReduceSpellGenericCost { .. }
                | Effect::UntapDuringUntapStep { .. }
                | Effect::DoesNotUntapDuringControllersUntapStep
                | Effect::GrantKeywordToCreatures { .. }
                | Effect::GrantAbilityToControlledLands { .. }
                | Effect::AnimatePermanents { .. }
                | Effect::HistoricEntersAsCreature { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                Effect::BecomesArtifactCreatureUntilEndOfTurn => {
                    // XMage `AddCardTypeSourceEffect`: only the same source object, if it is
                    // still on the battlefield (a new object is unaffected, CR 400.7).
                    if let Some(card) = self.registered_card_on_battlefield(source_id) {
                        self.game
                            .object_mut(card)
                            .map_err(EngineError::Game)?
                            .crewed = true;
                        self.events.push(Event::BecameArtifactCreature(source_id));
                        self.sync_zone_counts()?;
                    } else if self.definitions.is_empty() {
                        return Err(EngineError::MissingDefinition);
                    }
                }
                Effect::MillThenReturnCreatureMilledToHand { count } => {
                    self.mill_then_return_creature(controller, *count)?;
                }
                Effect::MillThenMayPutPermanentFromMilled { count } => {
                    if self.definitions.is_empty() {
                        return Err(EngineError::MissingDefinition);
                    }
                    let player = game::PlayerId::new(controller as u32);
                    let milled = self
                        .game
                        .mill_up_to(player, usize::from(*count))
                        .map_err(EngineError::Game)?;
                    self.sync_zone_counts()?;
                    self.events
                        .push(Event::CardsMilled(controller, milled.clone()));
                    // "A permanent card from among them": milled cards that are permanent
                    // cards and still in their owner's graveyard.
                    let mut candidates = Vec::new();
                    for card in &milled {
                        let owner = self.game.card(*card).map_err(EngineError::Game)?.owner;
                        if self.game.zone_of(*card).map_err(EngineError::Game)?
                            == game::Zone::Graveyard(owner)
                            && self
                                .definitions
                                .get(card)
                                .is_some_and(game::is_permanent_card)
                        {
                            candidates.push(*card);
                        }
                    }
                    let chosen = match &search_choice {
                        LibrarySearchChoice::FirstLegal => candidates.first().copied(),
                        LibrarySearchChoice::Decline => None,
                        LibrarySearchChoice::Select(cards) => match cards.as_slice() {
                            [] => None,
                            [card] if candidates.contains(card) => Some(*card),
                            _ => return Err(EngineError::IllegalSelection),
                        },
                    };
                    if let Some(card) = chosen {
                        self.sync_controller_life_to_game(controller)?;
                        self.game
                            .enter_battlefield(
                                card,
                                player,
                                &self.definitions,
                                entry_choice.clone(),
                                false,
                            )
                            .map_err(EngineError::Game)?;
                        self.sync_controller_life_from_game(controller)?;
                        self.sync_zone_counts()?;
                        self.events.push(Event::CardsPutOntoBattlefield(vec![card]));
                    }
                }
                Effect::UntapTarget => {
                    let (card, id) = self.registered_target(targets)?;
                    // Shared untap: stun counters and can't-untap restrictions still apply.
                    if self.game.untap(card).map_err(EngineError::Game)? {
                        if let Some(permanent) = self.permanents.get_mut(&id) {
                            permanent.tapped = false;
                        }
                        self.events.push(Event::PermanentUntapped(id));
                    }
                    self.sync_zone_counts()?;
                }
                Effect::GainAbilityTarget { keyword, duration } => {
                    let (card, id) = self.registered_target(targets)?;
                    match duration {
                        Duration::EndOfTurn => self
                            .game
                            .grant_keyword_until_end_of_turn(card, *keyword)
                            .map_err(EngineError::Game)?,
                        // No targeted "until your next turn" grant is modeled.
                        Duration::UntilYourNextTurn => {
                            return Err(EngineError::StaticEffectCannotResolve);
                        }
                    }
                    self.events
                        .push(Event::KeywordGranted(id, *keyword, *duration));
                }
                Effect::DealDamageToTarget { amount } => {
                    self.deal_damage_to_target(targets, *amount)?;
                }
                Effect::DealDamageToTargetPerControlledCreature => {
                    // The count is read now, on resolution (CR 608.2h).
                    let amount = u16::try_from(self.controlled_creatures(controller)?.len())
                        .map_err(|_| EngineError::ArithmeticOverflow)?;
                    self.deal_damage_to_target(targets, amount)?;
                }
                Effect::BoostControlledCreaturesUntilEndOfTurn { power, toughness } => {
                    // The affected set is fixed now (CR 611.2c).
                    for (card, id) in self.controlled_creatures(controller)? {
                        self.game
                            .boost_until_end_of_turn(card, *power, *toughness)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::PermanentBoosted(id, *power, *toughness));
                    }
                }
                Effect::ReturnFromGraveyardToHandTarget => {
                    let (card, _) = self.registered_target(targets)?;
                    self.game
                        .return_graveyard_card_to_owner_hand(card)
                        .map_err(EngineError::Game)?;
                    self.events.push(Event::CardReturnedToHand(card));
                    self.sync_zone_counts()?;
                }
                Effect::DestroyAll {
                    filter,
                    no_regen: _,
                } => {
                    // Regeneration shields are not represented, so `no_regen` cannot change
                    // the outcome. Unregistered legacy permanents have no definitions (their
                    // abilities could grant indestructible), so their presence fails closed.
                    if self
                        .permanents
                        .keys()
                        .any(|id| self.registered_card_for(*id).is_none())
                    {
                        return Err(EngineError::UnsupportedTarget);
                    }
                    let sources = self.registered_sources();
                    let mut destroyed = Vec::new();
                    for (card, id) in &self.registered_permanents {
                        let characteristics = self.characteristics_for(&sources, *id)?;
                        let mut view = self
                            .permanents
                            .get(id)
                            .ok_or(EngineError::UnknownPermanent)?
                            .clone();
                        view.card_types = characteristics.card_types.clone();
                        view.subtypes = characteristics.subtypes.clone();
                        if matches_filter(&view, controller, filter)
                            && !characteristics.indestructible
                        {
                            destroyed.push((*card, *id));
                        }
                    }
                    let cards: Vec<_> = destroyed.iter().map(|(card, _)| *card).collect();
                    self.game
                        .destroy_permanents(&cards)
                        .map_err(EngineError::Game)?;
                    for (_, id) in &destroyed {
                        self.events.push(Event::PermanentDestroyed(*id));
                    }
                    self.sync_zone_counts()?;
                }
                Effect::PutFromHandOntoBattlefield { .. } => {
                    if self.definitions.is_empty()
                        && self.players.iter().any(|player| player.hand_cards > 0)
                    {
                        return Err(EngineError::MissingDefinition);
                    }
                    self.sync_controller_life_to_game(controller)?;
                    let selected = self
                        .game
                        .put_from_hand_onto_battlefield(
                            game::PlayerId::new(controller as u32),
                            effect,
                            &self.definitions,
                            search_choice.clone(),
                            entry_choice.clone(),
                        )
                        .map_err(EngineError::Game)?;
                    self.sync_controller_life_from_game(controller)?;
                    self.sync_zone_counts()?;
                    self.events.push(Event::CardsPutOntoBattlefield(selected));
                }
                Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield => {
                    self.put_creature_card_of_chosen_type(controller, source_id, &entry_choice)?;
                }
                Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { reveal } => {
                    self.search_mana_artifact_or_basic_land(controller, *reveal, &search_choice)?;
                }
                Effect::ExileTopCardsOfLibrary { count } => {
                    self.exile_top_cards_of_library(controller, *count)?;
                }
                Effect::SearchLibraryPutInHand { .. } => {
                    if self.definitions.is_empty()
                        && self.players.iter().any(|player| player.library_cards > 0)
                    {
                        return Err(EngineError::MissingDefinition);
                    }
                    let result = self
                        .game
                        .search_library_put_in_hand(
                            game::PlayerId::new(controller as u32),
                            effect,
                            &self.definitions,
                            search_choice.clone(),
                        )
                        .map_err(EngineError::Game)?;
                    self.sync_zone_counts()?;
                    self.events.push(Event::LibrarySearchResolved {
                        selected: result.selected,
                        revealed: result.revealed,
                        shuffled: result.shuffled,
                    });
                }
                Effect::CreateToken { token, amount } => {
                    self.create_tokens(token, u16::from(*amount), controller)?;
                }
                Effect::CreateTokensPerOtherControlledCreatureNamed { token, name } => {
                    // Counted once on resolution; the source permanent (if it is still on
                    // the battlefield as the same object) is excluded (`AnotherPredicate`).
                    let mut count: u16 = 0;
                    for (card, id) in self.controlled_creatures(controller)? {
                        if id == source_id {
                            continue;
                        }
                        let named = self
                            .definitions
                            .get(&card)
                            .is_some_and(|definition| definition.name == *name);
                        if named {
                            count += 1;
                        }
                    }
                    self.create_tokens(token, count, controller)?;
                }
                Effect::GainKeywordControlledCreaturesUntilEndOfTurn { keyword } => {
                    // The affected set is fixed now (CR 611.2c).
                    for (card, id) in self.controlled_creatures(controller)? {
                        self.game
                            .grant_keyword_until_end_of_turn(card, *keyword)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::KeywordGranted(id, *keyword, Duration::EndOfTurn));
                    }
                }
                Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn => {
                    // X and the affected set are both fixed now (CR 608.2h, 611.2c).
                    let creatures = self.controlled_creatures(controller)?;
                    let amount = i32::try_from(creatures.len())
                        .map_err(|_| EngineError::StaticEffectCannotResolve)?;
                    for (card, id) in creatures {
                        self.game
                            .boost_until_end_of_turn(card, amount, amount)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::PermanentBoosted(id, amount, amount));
                    }
                }
                // Resolved with an explicit pay/decline choice by `resolve_do_if_cost_paid`;
                // reaching it here (e.g. as a mana-ability effect) fails closed.
                Effect::DoIfCostPaid { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn { keyword } => {
                    // The affected set is fixed now (CR 611.2c, layer 6 from a resolving
                    // spell); unregistered legacy permanents cannot be granted, so fail closed.
                    for (card, id) in self.controlled_permanents(controller)? {
                        self.game
                            .grant_keyword_until_end_of_turn(card, *keyword)
                            .map_err(EngineError::Game)?;
                        self.events
                            .push(Event::KeywordGranted(id, *keyword, Duration::EndOfTurn));
                    }
                }
                // Static on the stack (`split_second_on_stack`); never a one-shot effect.
                Effect::SplitSecond | Effect::Convoke => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                // Resolved with the controller's `LookPickChoice` by `resolve_look_and_pick`.
                Effect::LookAtTopCardsPickToHandRestToBottom { .. }
                | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. } => {
                    return Err(EngineError::MissingLookChoice);
                }
                // Resolved by `resolve_ward` and `copy_triggering_ability` with the trigger's
                // captured reference; reaching them anywhere else fails closed.
                Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
                | Effect::CopyTriggeringAbility => {
                    return Err(EngineError::UnsupportedCopyOrFreeCast);
                }
                // Resolved with the spell's announced X by `resolve_x_spell`; reaching them
                // anywhere else (no X) fails closed.
                Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { .. }
                | Effect::SearchLibraryPutWithManaValueAtMostX { .. }
                | Effect::IfXAtLeast { .. }
                | Effect::BoostControlledCreaturesByXUntilEndOfTurn
                | Effect::DamageEachCreatureX { .. }
                | Effect::CreateTokensByX { .. } => {
                    return Err(EngineError::MissingXChoice);
                }
            }
        }
        Ok(())
    }

    /// `receiver` creates `amount` copies of `token` on the battlefield (they own and control
    /// them, CR 111.2).
    fn create_tokens(
        &mut self,
        token: &crate::ir::TokenDefinition,
        amount: u16,
        receiver: PlayerId,
    ) -> Result<(), EngineError> {
        self.create_tokens_returning(token, amount, receiver)
            .map(|_| ())
    }

    fn create_tokens_returning(
        &mut self,
        token: &crate::ir::TokenDefinition,
        amount: u16,
        receiver: PlayerId,
    ) -> Result<Vec<CardInstanceId>, EngineError> {
        // Tokens need the shared game; a legacy-only world cannot host them.
        if self.definitions.is_empty() {
            return Err(EngineError::MissingDefinition);
        }
        token
            .validate()
            .map_err(|_| EngineError::StaticEffectCannotResolve)?;
        let definition = token.card_definition();
        self.game.turn.number = u64::from(self.turn);
        // Token doublers controlled by the receiver replace the creation (CR 614.1a, 616.1).
        let amount = amount
            .checked_mul(self.token_multiplier(receiver, &token.card_types)?)
            .ok_or(EngineError::StaticEffectCannotResolve)?;
        let mut tokens = Vec::new();
        for _ in 0..amount {
            let created = self
                .game
                .create_token(token.name.clone(), game::PlayerId::new(receiver as u32))
                .map_err(EngineError::Game)?;
            self.definitions.insert(created, definition.clone());
            self.token_definitions.insert(created, token.clone());
            // A token enters the battlefield (CR 111.1): Displaced Dinosaurs applies.
            self.game
                .apply_token_entry_animations(created, &definition, &self.definitions)
                .map_err(EngineError::Game)?;
            self.events.push(Event::TokenCreated(created, receiver));
            tokens.push(created);
        }
        self.sync_zone_counts()?;
        Ok(tokens)
    }

    /// How many times a token creation under `receiver`'s control is multiplied by token
    /// doublers (`Effect::CreateTwiceThatManyTokens`, XMage `CreateTwiceThatManyTokensEffect`):
    /// 2 for each registered battlefield permanent `receiver` controls with that static ability
    /// and its abilities (a creature-tokens-only doubler applies only if `card_types` has
    /// Creature). Each replacement applies once to the event (CR 616.1), so they multiply.
    fn token_multiplier(
        &self,
        receiver: PlayerId,
        card_types: &[CardType],
    ) -> Result<u16, EngineError> {
        let player = game::PlayerId::new(receiver as u32);
        let mut multiplier: u16 = 1;
        for (source, id) in &self.registered_permanents {
            if self.game.zone_of(*source).map_err(EngineError::Game)? != game::Zone::Battlefield {
                continue;
            }
            let object = self.game.object(*source).map_err(EngineError::Game)?;
            if object.controller != player
                || object.abilities_removed
                || self.modifiers.source_abilities_removed
                || self.modifiers.abilities_removed_from.contains(id)
            {
                continue;
            }
            let Some(definition) = self.definitions.get(source) else {
                continue;
            };
            for ability in &definition.abilities {
                if ability.kind != AbilityKind::Static {
                    continue;
                }
                for effect in &ability.effects {
                    if let Effect::CreateTwiceThatManyTokens {
                        creature_tokens_only,
                    } = effect
                        && (!creature_tokens_only || card_types.contains(&CardType::Creature))
                    {
                        multiplier = multiplier
                            .checked_mul(2)
                            .ok_or(EngineError::StaticEffectCannotResolve)?;
                    }
                }
            }
        }
        Ok(multiplier)
    }

    /// A permanent spell is cast from its caster's hand (`false`), or from exile under a play
    /// permission granted to the caster this turn (`true`, Bonehoard Dracosaur); any other
    /// zone is an illegal selection.
    /// Where a permanent spell is cast from: its owner's hand, exile under a play-from-exile
    /// permission, or the top of the caster's library under Mystic Forge's permission
    /// (`may_cast_from_library_top`, which also requires sorcery timing). Anything else is an
    /// illegal selection.
    fn permanent_cast_origin(
        &self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<CastOrigin, EngineError> {
        let player = game::PlayerId::new(controller as u32);
        if self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Hand(player) {
            return Ok(CastOrigin::Hand);
        }
        // A commander in its owner's command zone (CR 903.8); `game::casting_cost` adds the
        // commander tax and `put_permanent_spell_on_stack` counts the cast.
        let instance = self.game.card(card).map_err(EngineError::Game)?;
        if instance.commander
            && instance.owner == player
            && self.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Command(player)
        {
            return Ok(CastOrigin::Command);
        }
        if self
            .game
            .may_play_from_exile(card, player)
            .map_err(EngineError::Game)?
        {
            return Ok(CastOrigin::Exile);
        }
        if self.may_cast_from_adventure_exile(card, controller)? {
            return Ok(CastOrigin::AdventureExile);
        }
        if self.may_cast_from_library_top(card, controller)? {
            self.require_sorcery_timing(controller)?;
            return Ok(CastOrigin::LibraryTop);
        }
        Err(EngineError::IllegalSelection)
    }

    /// Whether `controller` may cast `card` from the top of their library now (Mystic Forge,
    /// `Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary`): `card` is the top card of
    /// their own library, it passes `ir::is_mystic_forge_castable` (nonland; artifact or
    /// colorless), and they control a registered battlefield permanent with that static
    /// ability whose abilities were not removed. The permission ends as soon as that permanent
    /// leaves; only the current top card is ever castable.
    fn may_cast_from_library_top(
        &self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<bool, EngineError> {
        let player = game::PlayerId::new(controller as u32);
        if self.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Library(player)
            || self.game.cards_in(game::Zone::Library(player)).last() != Some(&card)
        {
            return Ok(false);
        }
        let mut granted = false;
        for (source, id) in &self.registered_permanents {
            if self.game.zone_of(*source).map_err(EngineError::Game)? != game::Zone::Battlefield {
                continue;
            }
            let object = self.game.object(*source).map_err(EngineError::Game)?;
            if object.controller != player
                || object.abilities_removed
                || self.modifiers.abilities_removed_from.contains(id)
            {
                continue;
            }
            let grants = self.definitions.get(source).is_some_and(|definition| {
                definition.abilities.iter().any(|ability| {
                    ability.kind == AbilityKind::Static
                        && ability.effects
                            == [Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary]
                })
            });
            if grants {
                granted = true;
                break;
            }
        }
        if !granted {
            return Ok(false);
        }
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        Ok(crate::ir::is_mystic_forge_castable(definition))
    }

    /// Conqueror's Flail's "As long as this is attached to a creature, your opponents can't
    /// cast spells during your turn." (`Effect::OpponentsCantCastSpellsDuringYourTurnWhile
    /// AttachedToCreature`, XMage `ConquerorsFlailEffect`): `caster` can't cast a spell if a
    /// registered battlefield permanent with that static ability (abilities not removed) is
    /// controlled by the active player, `caster` is another player (every other player is an
    /// opponent), and it is attached to a permanent that is currently a creature
    /// (`equipped_creature`). Also refuses to cast while a death's triggers are pending.
    fn require_cast_permitted(&self, caster: PlayerId) -> Result<(), EngineError> {
        self.require_no_pending_dies()?;
        for (equipment, _) in self.attached_equipment() {
            let prohibits = self.definitions.get(&equipment).is_some_and(|definition| {
                definition.abilities.iter().any(|ability| {
                    ability.kind == AbilityKind::Static
                        && ability.effects
                            == [Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature]
                })
            });
            if !prohibits || self.modifiers.source_abilities_removed {
                continue;
            }
            let object = self.game.object(equipment).map_err(EngineError::Game)?;
            let id = self.legacy_object_id(equipment)?;
            if object.abilities_removed || self.modifiers.abilities_removed_from.contains(&id) {
                continue;
            }
            let controller = object.controller.get() as usize;
            if self.active_player == controller
                && caster != controller
                && self.equipped_creature(equipment)?.is_some()
            {
                return Err(EngineError::SpellCastProhibited);
            }
        }
        Ok(())
    }

    /// Sorcery timing (CR 307.1): `controller` is the active player, it is a main phase, and
    /// the stack is empty.
    fn require_sorcery_timing(&self, controller: PlayerId) -> Result<(), EngineError> {
        if self.active_player != controller
            || !matches!(
                self.game.turn.phase,
                game::Phase::PrecombatMain | game::Phase::PostcombatMain
            )
            || !self.stack.is_empty()
            || !self.game.cards_in(game::Zone::Stack).is_empty()
        {
            return Err(EngineError::SorceryTimingRequired);
        }
        Ok(())
    }

    /// Resolve Belbe's Portal's put (`Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield`)
    /// with the answer set by `resolve_top_with_chosen_type_put`, in XMage's order
    /// (`PutCardFromHandOntoBattlefieldEffect.apply`): the may-answer, then one creature card
    /// in `controller`'s hand whose printed subtypes include the type the source card last chose
    /// (`chosen_creature_types`, `ir::is_creature_card_of_type`; anything else is `IllegalSelection`). It enters under
    /// `controller`'s control through the shared entry path.
    fn put_creature_card_of_chosen_type(
        &mut self,
        controller: PlayerId,
        source_id: ObjectId,
        entry_choice: &game::EntryChoice,
    ) -> Result<(), EngineError> {
        let answer = self
            .chosen_type_put
            .take()
            .ok_or(EngineError::MissingChosenTypePutChoice)?;
        let Some(card) = answer else {
            self.events.push(Event::ChosenTypePutDeclined(controller));
            return Ok(());
        };
        let chosen = self
            .creature_type_choosers
            .get(&source_id)
            .and_then(|card| self.chosen_creature_types.get(card))
            .cloned()
            .ok_or(EngineError::MissingCreatureTypeChoice)?;
        let player = game::PlayerId::new(controller as u32);
        if self.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Hand(player) {
            return Err(EngineError::IllegalSelection);
        }
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        if !crate::ir::is_creature_card_of_type(definition, &chosen) {
            return Err(EngineError::IllegalSelection);
        }
        self.enter_battlefield_without_triggers(card, controller, entry_choice.clone(), false)?;
        self.events.push(Event::CardsPutOntoBattlefield(vec![card]));
        Ok(())
    }

    /// `Effect::SourceGainsAbility`: if the source is still on the battlefield as the same
    /// object, it gains `ability` (appended to its definition) until it is no longer that
    /// object (`sync_gained_abilities`); a source that left gains nothing.
    fn source_gains_ability(
        &mut self,
        source_id: ObjectId,
        ability: &Ability,
    ) -> Result<(), EngineError> {
        let Some(card) = self.registered_card_on_battlefield(source_id) else {
            return Ok(());
        };
        let object = self.game.card(card).map_err(EngineError::Game)?.object_id;
        let definition = self
            .definitions
            .get(&card)
            .cloned()
            .ok_or(EngineError::MissingDefinition)?;
        self.gained_restore
            .entry(card)
            .or_insert_with(|| (object, definition.clone()));
        let mut gained = definition;
        gained.abilities.push(ability.clone());
        self.definitions.insert(card, gained);
        self.events.push(Event::AbilityGained(source_id));
        Ok(())
    }

    /// Drop gained abilities (`Effect::SourceGainsAbility`) from every card that is no longer
    /// the battlefield object that gained them.
    fn sync_gained_abilities(&mut self) -> Result<(), EngineError> {
        let stashed: Vec<_> = self.gained_restore.keys().copied().collect();
        for card in stashed {
            let still = matches!(
                self.game.zone_of(card),
                Ok(game::Zone::Battlefield | game::Zone::PhasedOut)
            ) && self.game.card(card).map(|data| data.object_id).ok()
                == self.gained_restore.get(&card).map(|(object, _)| *object);
            if !still && let Some((_, original)) = self.gained_restore.remove(&card) {
                self.definitions.insert(card, original);
            }
        }
        Ok(())
    }

    /// Urza's Saga's chapter III (`Effect::SearchLibraryPutArtifactWithManaCost`): at most one
    /// artifact card in `controller`'s library whose mana cost is exactly one of `costs` (a
    /// card with no mana cost never matches) is put onto the battlefield under their control,
    /// then the library is shuffled. Failing to find is always legal (`Decline`); `FirstLegal`
    /// puts the first such card in library order. Any other selection is `IllegalSelection`.
    fn search_artifact_with_mana_cost(
        &mut self,
        controller: PlayerId,
        costs: &[Vec<ManaSymbol>],
        choice: &LibrarySearchChoice,
        entry_choice: &game::EntryChoice,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let library = self.game.cards_in(game::Zone::Library(player)).to_vec();
        let mut legal = Vec::new();
        for card in &library {
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            if definition.card_types.contains(&CardType::Artifact)
                && costs.contains(&definition.mana_cost)
            {
                legal.push(*card);
            }
        }
        let selected: Vec<CardInstanceId> = match choice {
            LibrarySearchChoice::FirstLegal => legal.first().copied().into_iter().collect(),
            LibrarySearchChoice::Decline => Vec::new(),
            LibrarySearchChoice::Select(selected) => selected.clone(),
        };
        if selected.len() > 1 || selected.iter().any(|card| !legal.contains(card)) {
            return Err(EngineError::IllegalSelection);
        }
        for card in &selected {
            self.enter_battlefield_without_triggers(
                *card,
                controller,
                entry_choice.clone(),
                false,
            )?;
        }
        if !selected.is_empty() {
            self.events
                .push(Event::CardsPutOntoBattlefield(selected.clone()));
        }
        self.game
            .shuffle_library(player)
            .map_err(EngineError::Game)?;
        self.sync_zone_counts()?;
        self.events.push(Event::LibrarySearchResolved {
            revealed: vec![],
            selected,
            shuffled: true,
        });
        Ok(())
    }

    /// The final chapter of a Saga definition (`Effect::SagaLoreCounters`), if it is one.
    fn saga_final_chapter(definition: &CardDefinition) -> Option<u8> {
        definition.abilities.iter().find_map(|ability| {
            match (ability.kind, ability.effects.as_slice()) {
                (AbilityKind::Static, [Effect::SagaLoreCounters { final_chapter }]) => {
                    Some(*final_chapter)
                }
                _ => None,
            }
        })
    }

    /// Put a lore counter on the Saga `card` (CR 714.3a-b) and queue every chapter ability
    /// whose number the lore count reached from below (CR 714.2b). Prevented counters
    /// (`prevent_counters`) trigger nothing.
    fn add_lore_counter(&mut self, card: CardInstanceId) -> Result<(), EngineError> {
        let definition = self
            .definitions
            .get(&card)
            .cloned()
            .ok_or(EngineError::MissingDefinition)?;
        let source_id = self.legacy_object_id(card)?;
        let controller = self
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .controller
            .get() as usize;
        if self.modifiers.prevent_counters {
            self.events
                .push(Event::CountersPrevented(source_id, CounterType::Lore, 1));
            return Ok(());
        }
        let before = self.counters_on(card, CounterType::Lore)?;
        let object = self.game.object_mut(card).map_err(EngineError::Game)?;
        let current = object
            .counters
            .entry(CounterType::Lore.game_counter_name().to_owned())
            .or_default();
        *current = current
            .checked_add(1)
            .ok_or(EngineError::ArithmeticOverflow)?;
        let after = *current;
        self.events
            .push(Event::CountersAdded(source_id, CounterType::Lore, 1));
        for chapter in before.saturating_add(1)..=after {
            let Ok(chapter) = u8::try_from(chapter) else {
                break;
            };
            self.queue_source_triggers(
                &definition,
                TriggerEvent::SagaChapter { chapter },
                controller,
                source_id,
            )?;
        }
        Ok(())
    }

    /// The Saga state-based action (CR 714.4): every registered battlefield Saga with chapter
    /// abilities (abilities not removed) whose lore count is at least its final chapter, and
    /// that is not the source of a chapter ability still on the stack, is sacrificed by its
    /// controller (put into its owner's graveyard).
    fn saga_state_based_actions(&mut self) -> Result<(), EngineError> {
        let mut sacrificed = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(definition) = self.definitions.get(card) else {
                continue;
            };
            let Some(final_chapter) = Self::saga_final_chapter(definition) else {
                continue;
            };
            let object = self.game.object(*card).map_err(EngineError::Game)?;
            if object.abilities_removed {
                continue;
            }
            let lore = object
                .counters
                .get(CounterType::Lore.game_counter_name())
                .copied()
                .unwrap_or_default();
            let chapter_pending = self.stack.iter().any(|item| {
                item.source_id == *id
                    && item.spell_card.is_none()
                    && definition.abilities.iter().any(|ability| {
                        matches!(
                            ability.trigger,
                            Some(crate::ir::Trigger {
                                event: TriggerEvent::SagaChapter { .. },
                                ..
                            })
                        ) && ability.effects == item.effects
                    })
            });
            if lore >= u32::from(final_chapter) && !chapter_pending {
                sacrificed.push((*card, *id));
            }
        }
        for (card, id) in sacrificed {
            let owner = self.game.card(card).map_err(EngineError::Game)?.owner;
            self.game
                .move_card(card, game::Zone::Graveyard(owner))
                .map_err(EngineError::Game)?;
            self.events.push(Event::SagaSacrificed(id));
        }
        self.sync_zone_counts()
    }

    /// Resolve Moonsilver Key's search (`Effect::SearchLibraryPutInHandManaArtifactOrBasicLand`):
    /// at most one card of `controller`'s library that is a basic land card or an artifact card
    /// with a mana ability (`ir::is_mana_artifact_or_basic_land`) goes to their hand (revealed
    /// if `reveal`), then the library is shuffled. Fail to find is always legal. Selecting a
    /// card whose legality cannot be determined, or asking for the first legal card while such
    /// a card is in the library, fails closed (`UndeterminedManaAbility`).
    fn search_mana_artifact_or_basic_land(
        &mut self,
        controller: PlayerId,
        reveal: bool,
        choice: &LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let library = self.game.cards_in(game::Zone::Library(player)).to_vec();
        let mut legal = Vec::new();
        let mut undetermined = Vec::new();
        for card in &library {
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            match crate::ir::is_mana_artifact_or_basic_land(definition) {
                Some(true) => legal.push(*card),
                Some(false) => {}
                None => undetermined.push(*card),
            }
        }
        let selected: Vec<CardInstanceId> = match choice {
            LibrarySearchChoice::FirstLegal => {
                if !undetermined.is_empty() {
                    return Err(EngineError::UndeterminedManaAbility);
                }
                legal.first().copied().into_iter().collect()
            }
            LibrarySearchChoice::Decline => Vec::new(),
            LibrarySearchChoice::Select(selected) => selected.clone(),
        };
        if selected.len() > 1 {
            return Err(EngineError::IllegalSelection);
        }
        for card in &selected {
            if undetermined.contains(card) {
                return Err(EngineError::UndeterminedManaAbility);
            }
            if !legal.contains(card) {
                return Err(EngineError::IllegalSelection);
            }
        }
        for card in &selected {
            self.game
                .move_card(*card, game::Zone::Hand(player))
                .map_err(EngineError::Game)?;
        }
        self.game
            .shuffle_library(player)
            .map_err(EngineError::Game)?;
        self.sync_zone_counts()?;
        self.events.push(Event::LibrarySearchResolved {
            revealed: if reveal { selected.clone() } else { vec![] },
            selected,
            shuffled: true,
        });
        Ok(())
    }

    /// Resolve Mystic Forge's `Effect::ExileTopCardsOfLibrary`: the top `count` cards of
    /// `controller`'s library (as many as it holds) are exiled, top first. A commander among
    /// them fails closed (`UnsupportedCommanderExile`).
    fn exile_top_cards_of_library(
        &mut self,
        controller: PlayerId,
        count: u8,
    ) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let exiled: Vec<CardInstanceId> = self
            .game
            .cards_in(game::Zone::Library(player))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        for card in &exiled {
            if self.game.card(*card).map_err(EngineError::Game)?.commander {
                return Err(EngineError::UnsupportedCommanderExile);
            }
        }
        for card in &exiled {
            self.game
                .move_card(*card, game::Zone::Exile)
                .map_err(EngineError::Game)?;
        }
        self.sync_zone_counts()?;
        if !exiled.is_empty() {
            self.events
                .push(Event::CardsExiledFromLibraryTop(controller, exiled));
        }
        Ok(())
    }

    /// Instant and sorcery spells are cast only from hand here: one in exile that the caster
    /// may play this turn fails closed instead of being reported as an illegal selection.
    fn reject_spell_from_exile(
        &self,
        spell: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), EngineError> {
        if self
            .game
            .may_play_from_exile(spell, game::PlayerId::new(controller as u32))
            .map_err(EngineError::Game)?
        {
            return Err(EngineError::UnsupportedPlayFromExile);
        }
        // Likewise an artifact or colorless instant or sorcery on top of the library under
        // Mystic Forge's permission.
        if self.may_cast_from_library_top(spell, controller)? {
            return Err(EngineError::UnsupportedPlayFromLibraryTop);
        }
        Ok(())
    }

    /// Bonehoard Dracosaur (XMage `BoneahoardDracosaurEffect`): `controller` exiles the top
    /// `count` cards of their library (as many as it holds; none: nothing else happens), may
    /// play the exiled cards this turn (only they, from exile; the permission ends in cleanup
    /// and the cards stay exiled), then creates `land_token` if any exiled card is a land and
    /// `nonland_token` if any is not (each once, the land token first).
    fn exile_top_may_play(
        &mut self,
        controller: PlayerId,
        count: u8,
        land_token: &crate::ir::TokenDefinition,
        nonland_token: &crate::ir::TokenDefinition,
    ) -> Result<(), EngineError> {
        let exiled = self.exile_top_cards_with_play_permission(controller, count)?;
        let mut land = false;
        let mut nonland = false;
        for card in &exiled {
            let definition = self
                .definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
            if definition.card_types.contains(&CardType::Land) {
                land = true;
            } else {
                nonland = true;
            }
        }
        if land {
            self.create_tokens(land_token, 1, controller)?;
        }
        if nonland {
            self.create_tokens(nonland_token, 1, controller)?;
        }
        Ok(())
    }

    /// `controller` exiles the top `count` cards of their library (as many as it holds) and
    /// may play exactly those cards this turn, from exile (XMage `ExileTopXMayPlayUntilEffect`
    /// with `Duration.EndOfTurn`; the permission ends in cleanup and the cards stay exiled).
    /// Returns the cards that reached exile, top first.
    fn exile_top_cards_with_play_permission(
        &mut self,
        controller: PlayerId,
        count: u8,
    ) -> Result<Vec<CardInstanceId>, EngineError> {
        // Library order needs the shared game; a legacy-only world cannot exile from it.
        if self.definitions.is_empty() {
            return Err(EngineError::MissingDefinition);
        }
        let player = game::PlayerId::new(controller as u32);
        let library = self.game.cards_in(game::Zone::Library(player)).to_vec();
        // The top of the library is the end of the zone (`draw_card`).
        let exiled: Vec<CardInstanceId> = library
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        if exiled.is_empty() {
            return Ok(exiled);
        }
        for card in &exiled {
            self.definitions
                .get(card)
                .ok_or(EngineError::MissingDefinition)?;
        }
        for card in &exiled {
            self.game
                .move_card(*card, game::Zone::Exile)
                .map_err(EngineError::Game)?;
            self.game
                .grant_play_from_exile(*card, player)
                .map_err(EngineError::Game)?;
        }
        self.events
            .push(Event::ExiledWithPlayPermission(exiled.clone(), controller));
        self.sync_zone_counts()?;
        Ok(exiled)
    }

    /// Resolve the top stack object, Coercive Portal's will-of-the-council vote, with the
    /// players' `votes` (true: carnage, false: homage): exactly one vote per player in range,
    /// in turn order starting with the ability's controller (XMage `VoteHandler.doVotes` over
    /// `getPlayersInRange`; players who left the game don't vote). Carnage wins only with
    /// strictly more votes: the source is sacrificed if it is still the same permanent under
    /// the ability's controller, then every nonland permanent is destroyed (indestructible
    /// ones survive; a commander or an unregistered legacy permanent fails closed). Otherwise
    /// (homage or a tie) the controller draws a card.
    pub fn resolve_top_with_votes(&mut self, votes: &[bool]) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        if object.spell_card.is_some() || object.effects != [Effect::VoteCarnageOrHomage] {
            return Err(EngineError::InvalidVoteChoice);
        }
        if !object.targets.is_empty() || object.intervening_if.is_some() {
            return Err(EngineError::UnsupportedTarget);
        }
        let mut next = self.clone();
        next.stack.pop();
        next.resolve_carnage_or_homage(&object, votes)?;
        next.sync_zone_counts()?;
        next.queue_entry_triggers(&self.registered_permanents)?;
        next.queue_dies_triggers()?;
        *self = next;
        Ok(())
    }

    fn resolve_carnage_or_homage(
        &mut self,
        object: &StackObject,
        votes: &[bool],
    ) -> Result<(), EngineError> {
        let controller = object.controller;
        let players = self.players.len();
        let mut voters = Vec::new();
        for offset in 0..players {
            let player = (controller + offset) % players;
            if !self.player_eliminated(player)? {
                voters.push(player);
            }
        }
        if votes.len() != voters.len() {
            return Err(EngineError::InvalidVoteChoice);
        }
        for (player, vote) in voters.iter().zip(votes) {
            self.events.push(Event::Voted(*player, *vote));
        }
        let carnage = votes.iter().filter(|vote| **vote).count();
        let homage = votes.len() - carnage;
        self.events.push(Event::VoteResult { carnage, homage });
        if carnage <= homage {
            return self.draw_cards(controller, 1);
        }
        if let Some(card) = self.registered_card_on_battlefield(object.source_id) {
            let permanent = self.game.object(card).map_err(EngineError::Game)?;
            if permanent.controller.get() as usize == controller {
                let data = self.game.card(card).map_err(EngineError::Game)?;
                // The commander's command-zone replacement is not modeled.
                if data.commander {
                    return Err(EngineError::UnsupportedTarget);
                }
                // A source that can't be sacrificed stays (XMage's `sacrifice` does nothing)
                // and is destroyed with the other nonland permanents below.
                if !self.sacrifice_prohibited(object.source_id) {
                    let owner = data.owner;
                    self.game
                        .move_card(card, game::Zone::Graveyard(owner))
                        .map_err(EngineError::Game)?;
                    self.events.push(Event::SourceSacrificed(object.source_id));
                    self.sync_zone_counts()?;
                }
            }
        }
        let nonland = crate::ir::ObjectFilter {
            controller: None,
            owner: None,
            card_types: vec![],
            subtypes: vec![],
            excluded_card_types: vec![CardType::Land],
            excluded_subtypes: vec![],
            token: None,
            basic: None,
            minimum_mana_value: None,
            maximum_mana_value: None,
            land_alternative_nonbasic: false,
            keyword: None,
            combat: None,
        };
        self.destroy_each(controller, &nonland)
    }

    /// `player` draws `amount` cards one at a time (replacement, empty-library attempts).
    /// Command Beacon: put the controller's commander from the command zone into their hand
    /// (XMage `getCommanderCardsFromCommandZone(controller, COMMANDER_OR_OATHBREAKER)`). No
    /// such commander: nothing happens. Two (partner): XMage asks which, so fail closed.
    fn put_commander_into_hand(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        let player = game::PlayerId::new(controller as u32);
        let mut commanders = Vec::new();
        for card in self.game.cards_in(game::Zone::Command(player)) {
            let data = self.game.card(*card).map_err(EngineError::Game)?;
            if data.commander && data.owner == player {
                commanders.push(*card);
            }
        }
        match commanders.as_slice() {
            [] => Ok(()),
            [card] => {
                self.game
                    .move_card(*card, game::Zone::Hand(player))
                    .map_err(EngineError::Game)?;
                self.events
                    .push(Event::CommanderReturnedToHand(*card, controller));
                self.sync_zone_counts()
            }
            _ => Err(EngineError::AmbiguousCommander),
        }
    }

    /// The mana types the lands `controller` controls other than `source` could produce
    /// (XMage `AnyColorLandsProduceManaAbility.getManaTypesFromPermanent` over each such
    /// land's activated mana abilities: tapped or not, costs ignored). Fails closed on a mana
    /// effect whose types cannot be enumerated exactly.
    fn lands_could_produce(
        &self,
        controller: PlayerId,
        source: Option<CardInstanceId>,
    ) -> Result<BTreeSet<ColoredMana>, EngineError> {
        let sources = self.registered_sources();
        let mut types = BTreeSet::new();
        for (card, id) in &self.registered_permanents {
            if Some(*card) == source
                || self.game.zone_of(*card).map_err(EngineError::Game)? != game::Zone::Battlefield
            {
                continue;
            }
            let object = self.game.object(*card).map_err(EngineError::Game)?;
            if object.controller.get() as usize != controller {
                continue;
            }
            let characteristics = self.characteristics_for(&sources, *id)?;
            if !characteristics.card_types.contains(&CardType::Land)
                || object.abilities_removed
                || self.modifiers.abilities_removed_from.contains(id)
                || self.modifiers.source_abilities_removed
            {
                continue;
            }
            // A Forest (printed or granted, Yavimaya) has "{T}: Add {G}".
            if characteristics.subtypes.contains(&Subtype::Forest) {
                types.insert(ColoredMana::Green);
            }
            for ability in &self.effective_definition(*card)?.abilities {
                if ability.kind != AbilityKind::Mana {
                    continue;
                }
                if ability.activation_condition.is_some() {
                    return Err(EngineError::UnmodeledLandManaTypes);
                }
                for effect in &ability.effects {
                    match effect {
                        Effect::AddMana { mana, .. } | Effect::AddRestrictedMana { mana, .. } => {
                            types.insert(ColoredMana::try_from(*mana)?);
                        }
                        Effect::AddManaChoice { choices, .. } => {
                            for mana in choices {
                                types.insert(ColoredMana::try_from(*mana)?);
                            }
                        }
                        Effect::AddManaAnyColor { .. } => types.extend([
                            ColoredMana::White,
                            ColoredMana::Blue,
                            ColoredMana::Black,
                            ColoredMana::Red,
                            ColoredMana::Green,
                        ]),
                        Effect::AddManaCommanderIdentity { .. } => {
                            types.extend(self.players[controller].commander_colors.iter().copied())
                        }
                        _ => return Err(EngineError::UnmodeledLandManaTypes),
                    }
                }
            }
        }
        Ok(types)
    }

    /// Horizon of Progress: the one type `mana_choice` selects among the types other lands
    /// could produce; with exactly one type the choice is automatic (an explicit choice must
    /// match it). No producible type fails closed.
    fn land_producible_mana_choice(
        &self,
        controller: PlayerId,
        source_id: ObjectId,
        mana_choice: Option<ColoredMana>,
    ) -> Result<ColoredMana, EngineError> {
        let source = self.registered_card_for(source_id);
        let types = self.lands_could_produce(controller, source)?;
        match (types.len(), mana_choice) {
            (0, _) => Err(EngineError::UnmodeledLandManaTypes),
            (1, None) => Ok(*types.iter().next().expect("one type")),
            (_, None) => Err(EngineError::MissingManaChoice),
            (_, Some(color)) if types.contains(&color) => Ok(color),
            (_, Some(_)) => Err(EngineError::InvalidManaChoice),
        }
    }

    fn draw_cards(&mut self, drawer: PlayerId, amount: u8) -> Result<(), EngineError> {
        for _ in 0..amount {
            let player = &mut self.players[drawer];
            if self.modifiers.replace_draw {
                self.events.push(Event::DrawReplaced(drawer));
            } else if player.library_cards == 0 {
                player.attempted_empty_draw = true;
                self.events.push(Event::EmptyLibraryDrawAttempted(drawer));
            } else {
                if !self.definitions.is_empty() {
                    self.game
                        .draw_card(game::PlayerId::new(drawer as u32))
                        .map_err(EngineError::Game)?;
                }
                player.library_cards -= 1;
                player.hand_cards += 1;
                self.events.push(Event::CardDrawn(drawer));
            }
        }
        Ok(())
    }

    /// `controller` wins the game (XMage `Player.won`): unless they have already lost, every
    /// other player still in the game loses it (CR 104.2b, 800.4), even a player who can't
    /// lose (`lostForced`). Winning events are not replaceable here: no supported card
    /// replaces them.
    fn win_game(&mut self, controller: PlayerId) -> Result<(), EngineError> {
        if self.player_eliminated(controller)? {
            return Ok(());
        }
        for player in 0..self.players.len() {
            if player == controller || self.player_eliminated(player)? {
                continue;
            }
            self.game
                .player_mut(game::PlayerId::new(player as u32))
                .map_err(EngineError::Game)?
                .eliminated = true;
            self.events.push(Event::PlayerLostGame(player));
        }
        self.events.push(Event::PlayerWonGame(controller));
        Ok(())
    }

    fn player_eliminated(&self, player: PlayerId) -> Result<bool, EngineError> {
        if player >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        Ok(self
            .game
            .player(game::PlayerId::new(player as u32))
            .map_err(EngineError::Game)?
            .eliminated)
    }

    /// The players an `AffectedPlayer` names, in turn order (`for_each_affected_player`).
    fn affected_players(
        &self,
        controller: PlayerId,
        affected: crate::ir::AffectedPlayer,
    ) -> Result<Vec<PlayerId>, EngineError> {
        use crate::ir::AffectedPlayer;
        Ok(match affected {
            AffectedPlayer::Controller => vec![controller],
            AffectedPlayer::EachOpponent => {
                let mut opponents = Vec::new();
                for player in 0..self.players.len() {
                    if player != controller
                        && !self
                            .game
                            .player(game::PlayerId::new(player as u32))
                            .map_err(EngineError::Game)?
                            .eliminated
                    {
                        opponents.push(player);
                    }
                }
                opponents
            }
            AffectedPlayer::ActivePlayer => vec![self.active_player],
            AffectedPlayer::TargetPlayer => return Err(EngineError::MissingTarget),
        })
    }

    /// The number of `counter` counters on a resolving ability's source permanent (XMage
    /// `CountersSourceCount`). A source that left the battlefield would be read from its last
    /// known information, which is not modeled: that fails closed.
    fn source_counters_on_resolution(
        &self,
        source_id: ObjectId,
        counter: CounterType,
    ) -> Result<u32, EngineError> {
        let card = self
            .registered_card_on_battlefield(source_id)
            .ok_or(EngineError::UnsupportedSourceLastKnownInformation)?;
        self.counters_on(card, counter)
    }

    fn for_each_affected_player(
        &mut self,
        controller: PlayerId,
        affected: crate::ir::AffectedPlayer,
        mut apply: impl FnMut(&mut PlayerState),
    ) -> Result<(), EngineError> {
        use crate::ir::AffectedPlayer;
        match affected {
            AffectedPlayer::Controller => apply(&mut self.players[controller]),
            AffectedPlayer::EachOpponent => {
                for (player, state) in self.players.iter_mut().enumerate() {
                    if player != controller
                        && !self
                            .game
                            .player(game::PlayerId::new(player as u32))
                            .map_err(EngineError::Game)?
                            .eliminated
                    {
                        apply(state);
                    }
                }
            }
            AffectedPlayer::ActivePlayer => apply(&mut self.players[self.active_player]),
            AffectedPlayer::TargetPlayer => return Err(EngineError::MissingTarget),
        }
        Ok(())
    }
    /// The creature type (`ir::creature_type_key`) the registered card of battlefield object
    /// `source_id` last chose as it entered (`chosen_creature_types`), if any.
    fn source_chosen_creature_type(&self, source_id: ObjectId) -> Option<String> {
        self.registered_permanents
            .iter()
            .find_map(|(card, id)| (*id == source_id).then_some(card))
            .and_then(|card| self.chosen_creature_types.get(card))
            .cloned()
    }

    /// The registered battlefield permanents `controller` controls, or `UnmodeledManaCount` if
    /// they control an unregistered (legacy) permanent, whose characteristics are unknown.
    fn controlled_registered_permanents(
        &self,
        controller: PlayerId,
    ) -> Result<Vec<(CardInstanceId, ObjectId)>, EngineError> {
        let registered: BTreeSet<ObjectId> = self.registered_permanents.values().copied().collect();
        if self
            .permanents
            .iter()
            .any(|(id, permanent)| permanent.controller == controller && !registered.contains(id))
        {
            return Err(EngineError::UnmodeledManaCount);
        }
        let mut controlled = Vec::new();
        for (card, id) in &self.registered_permanents {
            if self.game.zone_of(*card).map_err(EngineError::Game)? == game::Zone::Battlefield
                && self
                    .permanents
                    .get(id)
                    .is_some_and(|permanent| permanent.controller == controller)
            {
                controlled.push((*card, *id));
            }
        }
        Ok(controlled)
    }

    /// `controller`'s devotion to `color` (CR 700.5, XMage `DevotionCount`): the mana symbols
    /// of that color among the mana costs of permanents they control (the face that is up;
    /// tokens have none). Phyrexian green counts as green; hybrid {G/W} counts as both.
    fn devotion(&self, controller: PlayerId, color: ColoredMana) -> Result<u8, EngineError> {
        let mut total: u8 = 0;
        for (card, _) in self.controlled_registered_permanents(controller)? {
            if self.token_definitions.contains_key(&card) {
                continue;
            }
            let definition = self
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            for symbol in &definition.mana_cost {
                let counts = match symbol {
                    ManaSymbol::White => color == ColoredMana::White,
                    ManaSymbol::Blue => color == ColoredMana::Blue,
                    ManaSymbol::Black => color == ColoredMana::Black,
                    ManaSymbol::Red => color == ColoredMana::Red,
                    ManaSymbol::Green | ManaSymbol::PhyrexianGreen => color == ColoredMana::Green,
                    // A hybrid symbol counts toward devotion to each of its colors (CR 700.5).
                    ManaSymbol::HybridGreenWhite => {
                        matches!(color, ColoredMana::Green | ColoredMana::White)
                    }
                    _ => false,
                };
                if counts {
                    total = total
                        .checked_add(1)
                        .ok_or(EngineError::ArithmeticOverflow)?;
                }
            }
        }
        Ok(total)
    }

    /// The creatures `controller` controls whose current subtypes include `chosen` (an
    /// `ir::creature_type_key`); `None` (no type chosen) counts none.
    fn creatures_of_chosen_type(
        &self,
        controller: PlayerId,
        chosen: Option<&str>,
    ) -> Result<u8, EngineError> {
        let Some(chosen) = chosen else {
            return Ok(0);
        };
        let sources = self.registered_sources();
        let mut total: u8 = 0;
        for (_, id) in self.controlled_registered_permanents(controller)? {
            let characteristics = self.characteristics_for(&sources, id)?;
            if characteristics.card_types.contains(&CardType::Creature)
                && characteristics
                    .subtypes
                    .iter()
                    .any(|subtype| crate::ir::creature_type_key(subtype) == Some(chosen))
            {
                total = total
                    .checked_add(1)
                    .ok_or(EngineError::ArithmeticOverflow)?;
            }
        }
        Ok(total)
    }

    /// The amount `Effect::AddChosenColorManaPerCount` adds for source `source_id`: the
    /// controller's devotion to the chosen color, or the creatures they control of the
    /// source's chosen creature type (counted as the ability resolves).
    fn chosen_color_mana_count(
        &self,
        controller: PlayerId,
        source_id: ObjectId,
        count: crate::ir::ChosenColorManaCount,
        mana_choice: Option<ColoredMana>,
    ) -> Result<u8, EngineError> {
        match count {
            crate::ir::ChosenColorManaCount::DevotionToChosenColor => {
                let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                self.devotion(controller, color)
            }
            crate::ir::ChosenColorManaCount::CreaturesYouControlOfChosenType => {
                let chosen = self.source_chosen_creature_type(source_id);
                self.creatures_of_chosen_type(controller, chosen.as_deref())
            }
        }
    }

    /// Plan paying a spell's mana `symbols` for `card` (CR 601.2g-h). Conditional mana the
    /// spell may spend (`ConditionalSpend`: a legendary spell; a creature spell with the
    /// chosen creature type in its printed subtypes) is the least flexible, so it is spent
    /// first, in pool order: on colored symbols of its color, then on generic mana; the rest
    /// is planned from the pool (`plan_mana_payment`). Restricted Powerstone mana is never
    /// spent on spells. Returns the pool plan, the conditional units spent (pool indices,
    /// ascending), and whether any of them makes the spell uncounterable.
    fn plan_spell_payment(
        &self,
        controller: PlayerId,
        card: CardInstanceId,
        symbols: &[ManaSymbol],
    ) -> Result<SpellPayment, EngineError> {
        let player = self
            .players
            .get(controller)
            .ok_or(EngineError::UnknownPlayer)?;
        let definition = self
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?;
        let qualifies = |spend: &ConditionalSpend| match spend {
            ConditionalSpend::LegendarySpell => definition
                .supertypes
                .contains(&crate::ir::Supertype::Legendary),
            ConditionalSpend::CreatureSpellOfType(Some(chosen)) => {
                crate::ir::is_creature_card_of_type(definition, chosen)
            }
            ConditionalSpend::CreatureSpellOfType(None) => false,
        };
        let mut available: Vec<usize> = player
            .conditional_mana
            .iter()
            .enumerate()
            .filter(|(_, unit)| qualifies(&unit.spend))
            .map(|(index, _)| index)
            .collect();
        let mut spent = Vec::new();
        let mut rest = Vec::new();
        let mut generic: u32 = 0;
        for symbol in symbols {
            match symbol {
                ManaSymbol::Generic(amount) => {
                    generic = generic
                        .checked_add(u32::from(*amount))
                        .ok_or(EngineError::ArithmeticOverflow)?;
                }
                colored => {
                    let color = ColoredMana::try_from(*colored).ok();
                    let unit = available.iter().position(|index| {
                        let unit_color = player.conditional_mana[*index].color;
                        if *colored == ManaSymbol::HybridGreenWhite {
                            // Hybrid {G/W} takes a conditional green or white unit.
                            return matches!(unit_color, ColoredMana::Green | ColoredMana::White);
                        }
                        Some(unit_color) == color && color != Some(ColoredMana::Colorless)
                    });
                    match unit {
                        Some(position) => spent.push(available.remove(position)),
                        None => rest.push(*colored),
                    }
                }
            }
        }
        while generic > 0 && !available.is_empty() {
            spent.push(available.remove(0));
            generic -= 1;
        }
        if generic > 0 {
            rest.push(ManaSymbol::Generic(
                u8::try_from(generic).map_err(|_| EngineError::ArithmeticOverflow)?,
            ));
        }
        if rest.contains(&ManaSymbol::PhyrexianGreen) {
            return Err(EngineError::UnsupportedPhyrexianMana);
        }
        let pool = plan_mana_payment(&player.mana, &rest).ok_or(EngineError::CannotPayMana)?;
        spent.sort_unstable();
        let cant_be_countered = spent
            .iter()
            .any(|index| player.conditional_mana[*index].spell_cant_be_countered);
        Ok(SpellPayment {
            pool,
            conditional: spent,
            cant_be_countered,
        })
    }

    /// Spend a `plan_spell_payment` plan from `controller`'s pool (the shared game's pool
    /// follows through `sync_player_resources`). Returns whether the spell can't be countered.
    fn spend_spell_payment(
        &mut self,
        controller: PlayerId,
        payment: SpellPayment,
    ) -> Result<bool, EngineError> {
        let resources_before = self.players.clone();
        let player = &mut self.players[controller];
        for index in payment.conditional.iter().rev() {
            if *index >= player.conditional_mana.len() {
                return Err(EngineError::CannotPayMana);
            }
            player.conditional_mana.remove(*index);
        }
        let pool = &mut player.mana;
        for (color, amount) in payment.pool {
            let available = pool.get_mut(&color).ok_or(EngineError::CannotPayMana)?;
            *available = available
                .checked_sub(amount)
                .ok_or(EngineError::CannotPayMana)?;
            if *available == 0 {
                pool.remove(&color);
            }
        }
        self.sync_player_resources(&resources_before)?;
        Ok(payment.cant_be_countered)
    }

    /// The spell `card` just put on the stack can't be countered (`SpellPayment`).
    fn mark_spell_uncounterable(&mut self, card: CardInstanceId) -> Result<(), EngineError> {
        let object = self
            .stack
            .iter_mut()
            .rev()
            .find(|object| object.spell_card == Some(card))
            .ok_or(EngineError::EmptyStack)?;
        object.cant_be_countered = true;
        self.events.push(Event::SpellMadeUncounterable(card));
        Ok(())
    }

    fn validate_mana_choice(
        &self,
        controller: PlayerId,
        effects: &[Effect],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        for effect in effects {
            match effect {
                Effect::AddManaAnyColor { .. } | Effect::AddConditionalManaAnyColor { .. } => {
                    match mana_choice {
                        None => return Err(EngineError::MissingManaChoice),
                        Some(ColoredMana::Colorless) => {
                            return Err(EngineError::InvalidManaChoice);
                        }
                        Some(_) => {}
                    }
                }
                // Nykthos always asks for the color (`NykthosDynamicManaEffect.produceMana`).
                // Three Tree City asks only if it would add mana (it returns before choosing
                // when no creature of the chosen type is controlled), so a missing choice is
                // rejected as it resolves, only if the count is positive.
                Effect::AddChosenColorManaPerCount { count } => match mana_choice {
                    Some(ColoredMana::Colorless) => return Err(EngineError::InvalidManaChoice),
                    Some(_) => {}
                    None if *count
                        == crate::ir::ChosenColorManaCount::CreaturesYouControlOfChosenType => {}
                    None => return Err(EngineError::MissingManaChoice),
                },
                Effect::AddManaChoice { choices, .. } => {
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    let symbol = match color {
                        ColoredMana::White => ManaSymbol::White,
                        ColoredMana::Blue => ManaSymbol::Blue,
                        ColoredMana::Black => ManaSymbol::Black,
                        ColoredMana::Red => ManaSymbol::Red,
                        ColoredMana::Green => ManaSymbol::Green,
                        ColoredMana::Colorless => ManaSymbol::Colorless,
                    };
                    if !choices.contains(&symbol) {
                        return Err(EngineError::InvalidManaChoice);
                    }
                }
                Effect::AddManaCommanderIdentity { .. } => {
                    let colors = &self
                        .players
                        .get(controller)
                        .ok_or(EngineError::UnknownPlayer)?
                        .commander_colors;
                    if colors.is_empty() && mana_choice.is_none() {
                        continue;
                    }
                    let color = mana_choice.ok_or(EngineError::MissingManaChoice)?;
                    if color == ColoredMana::Colorless || !colors.contains(&color) {
                        return Err(EngineError::InvalidCommanderColor);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// The distinct power thresholds of `card`'s "whenever this or another creature with power N
/// or greater you control enters" triggers (Vaultborn Tyrant).
/// Whether any of the card's abilities triggers on `event`.
fn has_trigger_event(card: &CardDefinition, event: TriggerEvent) -> bool {
    card.abilities
        .iter()
        .any(|ability| ability.trigger.as_ref().map(|trigger| trigger.event) == Some(event))
}

fn this_or_another_enters_thresholds(card: &CardDefinition) -> Vec<u8> {
    let mut thresholds = Vec::new();
    for ability in &card.abilities {
        if let Some(crate::ir::Trigger {
            event: TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power },
            ..
        }) = &ability.trigger
            && !thresholds.contains(minimum_power)
        {
            thresholds.push(*minimum_power);
        }
    }
    thresholds
}

/// The distinct power thresholds of a card's controlled-creature-enters triggers, in ability
/// order; `queue_source_triggers` then queues every ability with that exact event.
fn controlled_creature_enters_thresholds(card: &CardDefinition) -> Vec<u8> {
    let mut thresholds = Vec::new();
    for ability in &card.abilities {
        if let Some(crate::ir::Trigger {
            event: TriggerEvent::ControlledCreatureEnters { minimum_power },
            ..
        }) = ability.trigger
            && !thresholds.contains(&minimum_power)
        {
            thresholds.push(minimum_power);
        }
    }
    thresholds
}

/// A card's mana value off the stack: `{X}` counts 0 (CR 202.3e).
fn definition_mana_value(definition: &CardDefinition) -> Result<u32, EngineError> {
    definition.mana_cost.iter().try_fold(0u32, |sum, symbol| {
        sum.checked_add(match symbol {
            ManaSymbol::Generic(amount) => u32::from(*amount),
            ManaSymbol::X => 0,
            _ => 1,
        })
        .ok_or(EngineError::ArithmeticOverflow)
    })
}

/// The colored mana of a color.
fn colored_mana_of(color: Color) -> ColoredMana {
    match color {
        Color::White => ColoredMana::White,
        Color::Blue => ColoredMana::Blue,
        Color::Black => ColoredMana::Black,
        Color::Red => ColoredMana::Red,
        Color::Green => ColoredMana::Green,
    }
}

/// The permanent has `keyword` (printed or granted).
fn has_keyword(characteristics: &PermanentCharacteristics, keyword: Keyword) -> bool {
    match keyword {
        Keyword::Flying => characteristics.flying,
        Keyword::Reach => characteristics.reach,
        Keyword::Trample => characteristics.trample,
        Keyword::Indestructible => characteristics.indestructible,
        Keyword::Haste => characteristics.haste,
        Keyword::FirstStrike => characteristics.first_strike,
        Keyword::DoubleStrike => characteristics.double_strike,
        Keyword::Vigilance => characteristics.vigilance,
        Keyword::ProtectionFrom(color) => characteristics.protection_from.contains(&color),
        Keyword::Hexproof => characteristics.hexproof,
        Keyword::Menace => characteristics.menace,
        Keyword::Lifelink => characteristics.lifelink,
        Keyword::CantBeBlocked => characteristics.cant_be_blocked,
        Keyword::Toxic(amount) => amount > 0 && characteristics.toxic == amount,
    }
}

/// The colored mana symbol of `color`.
fn color_symbol(color: Color) -> ManaSymbol {
    match color {
        Color::White => ManaSymbol::White,
        Color::Blue => ManaSymbol::Blue,
        Color::Black => ManaSymbol::Black,
        Color::Red => ManaSymbol::Red,
        Color::Green => ManaSymbol::Green,
    }
}

/// A card's colors from its mana cost (no color indicators are modeled), sorted.
fn definition_colors(definition: &CardDefinition) -> Vec<Color> {
    let mut colors = Vec::new();
    for symbol in &definition.mana_cost {
        let color = match symbol {
            ManaSymbol::White => Color::White,
            ManaSymbol::Blue => Color::Blue,
            ManaSymbol::Black => Color::Black,
            ManaSymbol::Red => Color::Red,
            ManaSymbol::Green => Color::Green,
            // Etali's {G/P} is only ever in an activation cost, never a card's mana cost.
            ManaSymbol::PhyrexianGreen => Color::Green,
            // Hybrid {G/W}: the card is both green and white (CR 202.2d).
            ManaSymbol::HybridGreenWhite => {
                for color in [Color::Green, Color::White] {
                    if !colors.contains(&color) {
                        colors.push(color);
                    }
                }
                continue;
            }
            ManaSymbol::Colorless | ManaSymbol::Generic(_) | ManaSymbol::X => continue,
        };
        if !colors.contains(&color) {
            colors.push(color);
        }
    }
    colors.sort_unstable();
    colors
}

/// Whether an activation condition reads a Class's level (`Condition::ClassLevelIs`).
fn mentions_class_level(condition: &Condition) -> bool {
    match condition {
        Condition::ClassLevelIs(_) => true,
        Condition::And(conditions) | Condition::Or(conditions) => {
            conditions.iter().any(mentions_class_level)
        }
        Condition::Not(condition) => mentions_class_level(condition),
        _ => false,
    }
}

/// Effects that act on the stack object's captured target.
fn effect_uses_target(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::UntapTarget
            | Effect::PhaseOutTarget
            | Effect::CreateXTokenCopiesOfTarget
            | Effect::CreateTokenCopyOfTarget
            | Effect::GainAbilityTarget { .. }
            | Effect::DealDamageToTarget { .. }
            | Effect::ReturnFromGraveyardToHandTarget
            | Effect::BoostTarget { .. }
            | Effect::BoostTargetPerControlledCreatureUntilEndOfTurn
            | Effect::DestroyTarget
            | Effect::MayDestroyTarget
            | Effect::CreateTokenForTargetController { .. }
            | Effect::ShuffleTargetIntoOwnersLibrary
            | Effect::OwnerRevealsTopPermanentOntoBattlefield
            | Effect::CounterTargetSpell
            | Effect::ExileTarget
            | Effect::ExileTargetControllerGainsLifeEqualPower
    )
}

fn cost_discards_source(cost: &Cost) -> bool {
    matches!(cost, Cost::DiscardSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_discards_source))
}

fn cost_taps_source(cost: &Cost) -> bool {
    matches!(cost, Cost::TapSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_taps_source))
}

fn cost_sacrifices_source(cost: &Cost) -> bool {
    matches!(cost, Cost::SacrificeSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_sacrifices_source))
}

fn cost_mentions_crew(cost: &Cost) -> bool {
    match cost {
        Cost::CrewPower(_) => true,
        Cost::Composite(costs) => costs.iter().any(cost_mentions_crew),
        _ => false,
    }
}

/// Costs whose payment consumes the `selected` list.
fn cost_uses_selection(cost: &Cost) -> bool {
    match cost {
        Cost::TapPermanents { .. }
        | Cost::UntapTappedCreatures { .. }
        | Cost::Discard { .. }
        | Cost::SacrificeTarget { .. }
        | Cost::CrewPower(_) => true,
        Cost::Composite(costs) => costs.iter().any(cost_uses_selection),
        _ => false,
    }
}

/// Every mana symbol in `cost`, including nested Composite parts, in order.
fn cost_mana_symbols(cost: &Cost) -> Vec<ManaSymbol> {
    match cost {
        Cost::Mana(symbols) => symbols.clone(),
        Cost::Composite(costs) => costs.iter().flat_map(cost_mana_symbols).collect(),
        _ => Vec::new(),
    }
}

/// A spell's planned mana payment (`GameState::plan_spell_payment`).
struct SpellPayment {
    pool: Vec<(ColoredMana, u8)>,
    conditional: Vec<usize>,
    cant_be_countered: bool,
}

/// Deterministic mana payment shared by validation and payment: colored (and `{C}`) symbols
/// are paid with exactly that mana first, then generic symbols with whatever remains in the
/// fixed order White, Blue, Black, Red, Green, Colorless. Hybrid `{G/W}` symbols (CR
/// 107.4e) are paid after the single-color symbols and before generic ones, each with
/// whichever of green or white has more left (green on a tie): generic mana can be paid with
/// either, so this finds a payment whenever one exists. Returns the amount spent per color
/// (in that order, zero amounts omitted), or `None` if the pool cannot pay.
fn plan_mana_payment(
    pool: &BTreeMap<ColoredMana, u8>,
    symbols: &[ManaSymbol],
) -> Option<Vec<(ColoredMana, u8)>> {
    const ORDER: [ColoredMana; 6] = [
        ColoredMana::White,
        ColoredMana::Blue,
        ColoredMana::Black,
        ColoredMana::Red,
        ColoredMana::Green,
        ColoredMana::Colorless,
    ];
    let mut remaining = pool.clone();
    let mut spent: BTreeMap<ColoredMana, u8> = BTreeMap::new();
    let mut generic: u32 = 0;
    let mut hybrid: u32 = 0;
    for symbol in symbols {
        match symbol {
            ManaSymbol::Generic(amount) => generic = generic.checked_add(u32::from(*amount))?,
            ManaSymbol::HybridGreenWhite => hybrid = hybrid.checked_add(1)?,
            colored => {
                let color = ColoredMana::try_from(*colored).ok()?;
                let available = remaining.get_mut(&color)?;
                *available = available.checked_sub(1)?;
                let paid = spent.entry(color).or_default();
                *paid = paid.checked_add(1)?;
            }
        }
    }
    for _ in 0..hybrid {
        let green = remaining.get(&ColoredMana::Green).copied().unwrap_or(0);
        let white = remaining.get(&ColoredMana::White).copied().unwrap_or(0);
        let color = if green >= white {
            ColoredMana::Green
        } else {
            ColoredMana::White
        };
        let available = remaining.get_mut(&color)?;
        *available = available.checked_sub(1)?;
        let paid = spent.entry(color).or_default();
        *paid = paid.checked_add(1)?;
    }
    for color in ORDER {
        if generic == 0 {
            break;
        }
        let available = remaining.entry(color).or_default();
        let take = u8::try_from(generic.min(u32::from(*available))).ok()?;
        *available -= take;
        generic -= u32::from(take);
        if take > 0 {
            let paid = spent.entry(color).or_default();
            *paid = paid.checked_add(take)?;
        }
    }
    if generic > 0 {
        return None;
    }
    Some(
        ORDER
            .iter()
            .filter_map(|color| spent.get(color).map(|amount| (*color, *amount)))
            .collect(),
    )
}

/// `plan_mana_payment` with `restricted` extra colorless mana that may pay this (non-spell)
/// cost. Restricted mana is the least flexible, so it is spent first: on `{C}` symbols the
/// unrestricted colorless mana can't cover, then on generic mana; the rest is planned from the
/// pool as usual. Returns the pool plan and the restricted amount spent.
fn plan_mana_payment_with_restricted(
    pool: &BTreeMap<ColoredMana, u8>,
    restricted: u8,
    symbols: &[ManaSymbol],
) -> Option<(Vec<(ColoredMana, u8)>, u8)> {
    let colorless_symbols = symbols
        .iter()
        .filter(|symbol| **symbol == ManaSymbol::Colorless)
        .count();
    let colorless_pool = usize::from(pool.get(&ColoredMana::Colorless).copied().unwrap_or(0));
    let mut remaining = usize::from(restricted);
    let for_colorless = remaining.min(colorless_symbols.saturating_sub(colorless_pool));
    remaining -= for_colorless;
    let mut generic: usize = 0;
    for symbol in symbols {
        if let ManaSymbol::Generic(amount) = symbol {
            generic = generic.checked_add(usize::from(*amount))?;
        }
    }
    let for_generic = remaining.min(generic);
    let mut reduced = Vec::new();
    let mut colorless_skipped = 0;
    for symbol in symbols {
        match symbol {
            ManaSymbol::Colorless if colorless_skipped < for_colorless => colorless_skipped += 1,
            ManaSymbol::Generic(_) => {}
            other => reduced.push(*other),
        }
    }
    let rest = generic - for_generic;
    if rest > 0 {
        reduced.push(ManaSymbol::Generic(u8::try_from(rest).ok()?));
    }
    let plan = plan_mana_payment(pool, &reduced)?;
    Some((plan, u8::try_from(for_colorless + for_generic).ok()?))
}

fn cost_life_payment(cost: &Cost) -> Result<i32, EngineError> {
    match cost {
        Cost::PayLife(amount) => Ok(i32::from(*amount)),
        Cost::Composite(costs) => costs.iter().try_fold(0_i32, |total, cost| {
            total
                .checked_add(cost_life_payment(cost)?)
                .ok_or(EngineError::UnsupportedCost)
        }),
        _ => Ok(0),
    }
}

fn matches_filter(
    permanent: &Permanent,
    activating_player: PlayerId,
    filter: &PermanentFilter,
) -> bool {
    let controller_matches = match filter.controller {
        ControllerPredicate::You => permanent.controller == activating_player,
        ControllerPredicate::Opponent => permanent.controller != activating_player,
        ControllerPredicate::Any => true,
    };
    controller_matches
        && (!filter.token || permanent.token)
        && (!filter.untapped || !permanent.tapped)
        && (filter.card_types.is_empty()
            || filter
                .card_types
                .iter()
                .any(|card_type| permanent.card_types.contains(card_type)))
        && !filter
            .excluded_subtypes
            .iter()
            .any(|subtype| permanent.subtypes.contains(subtype))
        && filter
            .minimum_mana_value
            .is_none_or(|minimum| permanent.mana_value >= minimum)
}

fn matches_object_filter(
    permanent: &Permanent,
    activating_player: PlayerId,
    filter: &ObjectFilter,
) -> bool {
    matches_object_filter_with_basic(permanent, activating_player, filter, None)
}

/// `matches_object_filter` given whether the object is basic (`None`: unknown, as for an
/// unregistered legacy permanent, which then fails a `land_alternative_nonbasic` filter
/// closed). With `land_alternative_nonbasic`, the `Land` alternative of `card_types` admits
/// only a nonbasic land; the other listed types admit any object of that type.
fn matches_object_filter_with_basic(
    permanent: &Permanent,
    activating_player: PlayerId,
    filter: &ObjectFilter,
    basic: Option<bool>,
) -> bool {
    // A keyword predicate needs current characteristics: only `validate_target` reads them
    // (for a registered battlefield permanent); every other use fails closed.
    if filter.keyword.is_some() || filter.combat.is_some() {
        return false;
    }
    if filter.land_alternative_nonbasic {
        let Some(basic) = basic else {
            return false;
        };
        let alternative = filter.card_types.iter().any(|card_type| {
            permanent.card_types.contains(card_type) && !(*card_type == CardType::Land && basic)
        });
        if !alternative {
            return false;
        }
    }
    let predicate_matches = |predicate: ControllerPredicate, player: PlayerId| match predicate {
        ControllerPredicate::You => player == activating_player,
        ControllerPredicate::Opponent => player != activating_player,
        ControllerPredicate::Any => true,
    };
    filter
        .controller
        .is_none_or(|predicate| predicate_matches(predicate, permanent.controller))
        && filter
            .owner
            .is_none_or(|predicate| predicate_matches(predicate, permanent.owner))
        && (filter.card_types.is_empty()
            || filter
                .card_types
                .iter()
                .any(|card_type| permanent.card_types.contains(card_type)))
        && filter
            .subtypes
            .iter()
            .all(|subtype| permanent.subtypes.contains(subtype))
        && !filter
            .excluded_card_types
            .iter()
            .any(|card_type| permanent.card_types.contains(card_type))
        && !filter
            .excluded_subtypes
            .iter()
            .any(|subtype| permanent.subtypes.contains(subtype))
        && filter.token.is_none_or(|token| permanent.token == token)
        && filter
            .minimum_mana_value
            .is_none_or(|minimum| permanent.mana_value >= minimum)
        && filter
            .maximum_mana_value
            .is_none_or(|maximum| permanent.mana_value <= maximum)
}

fn turn_condition_matches(
    condition: TurnCondition,
    controller: PlayerId,
    active_player: PlayerId,
) -> bool {
    match condition {
        TurnCondition::YourTurn => controller == active_player,
        TurnCondition::OtherPlayersTurn => controller != active_player,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError {
    /// `Effect::RepeatPreviousSearchIf` with no earlier search in the same resolution.
    RepeatWithoutSearch,
    /// A spell with an additional sacrifice cost was cast without choosing what to sacrifice
    /// (`cast_spell_sacrificing`).
    MissingSacrificeChoice,
    /// A sacrifice was chosen for a spell without an additional sacrifice cost.
    UnexpectedSacrificeChoice,
    /// A loyalty ability of this permanent was already activated this turn (CR 606.3).
    LoyaltyAbilityAlreadyActivated,
    /// A -N loyalty cost with fewer than N loyalty counters on the planeswalker (CR 606.4).
    CannotPayLoyalty,
    /// A modal double-faced card was played without choosing a face (`play_land_face`).
    MissingFaceChoice,
    /// A face was chosen for a card that is not modal double-faced.
    NotModalDoubleFaced,
    /// The card has no adventure (`cast_adventure`).
    NoAdventure,
    /// Zoological Study milled two or more creature cards and no choice was given
    /// (`resolve_top_with_milled_creature_choice`).
    MissingMilledCreatureChoice,
    /// A milled-creature choice was given for a top object that is not Zoological Study.
    UnexpectedMilledCreatureChoice,
    UnknownAbility,
    UnknownPermanent,
    WrongSelectionCount,
    DuplicateSelection,
    IllegalSelection,
    InvalidManaChoice,
    InvalidCommanderColor,
    StaticAbility,
    StaticEffectCannotResolve,
    UnsupportedKeywordDuration,
    MissingManaChoice,
    ActivatedAbilityProhibited,
    AbilitiesRemoved,
    EmptyStack,
    UnsupportedCost,
    UnsupportedCondition,
    ActivationConditionNotMet,
    UnknownPlayer,
    CannotPayLife,
    CannotPayMana,
    MissingTarget,
    ArithmeticOverflow,
    Game(game::GameError),
    MissingDefinition,
    NotSpell,
    /// A target or affected object the engine cannot model faithfully (an unregistered legacy
    /// permanent, or damage to a planeswalker or battle); resolution fails closed.
    UnsupportedTarget,
    /// Resolution reached an optional cost but no pay/decline answer was supplied.
    MissingCostChoice,
    /// A resolving scry looked at a card but no top-or-bottom answer was given
    /// (`resolve_top_with_scry_choice`).
    MissingScryChoice,
    /// A scry answer was given for a top object that does not scry.
    UnexpectedScryChoice,
    /// Sylvan Library's effect resolved without the controller's answers
    /// (`resolve_top_with_sylvan_library_choice`).
    MissingSylvanLibraryChoice,
    /// Sylvan Library answers were given for a top object that is not its effect.
    UnexpectedSylvanLibraryChoice,
    /// A modal triggered ability was put on the stack with no pending `ModeChoice`.
    MissingModeChoice,
    /// A declared attack names something that is not an attacking creature of the active
    /// player, or a defender that cannot be attacked.
    InvalidAttack,
    /// A spell with `{X}` in its cost was cast without announcing X, or an X-dependent effect
    /// resolved without one.
    MissingXChoice,
    /// X was announced for a spell without `{X}` in its cost.
    UnexpectedXChoice,
    /// Resolution reached Finale of Devastation's library/graveyard search with no
    /// `LibraryOrGraveyardChoice`.
    MissingSearchChoice,
    /// Resolution reached Commune with Dinosaurs' look-and-pick with no `LookPickChoice`.
    MissingLookChoice,
    /// A spell with split second is on the stack, so no player can cast spells or activate
    /// abilities that aren't mana abilities (CR 702.61a).
    SplitSecond,
    /// A copy or free cast this engine cannot model exactly (a copy targeting a permanent
    /// with ward an opponent controls, a free cast of a nonpermanent, Aura, `{X}`, or
    /// manaless card, or a trigger with no captured reference); fails closed.
    UnsupportedCopyOrFreeCast,
    /// Resolution reached an as-enters color choice with no answer queued
    /// (`GameState::queue_color_choice`).
    MissingColorChoice,
    /// A combat-damage situation this engine cannot model exactly (first strike on either
    /// side, protection on a blocker, a granted draw trigger, poison that would end the game).
    UnsupportedCombat,
    /// A mana type "a land you control could produce" cannot be determined exactly (a land
    /// mana ability this engine cannot enumerate) or no land can produce anything; fails
    /// closed.
    UnmodeledLandManaTypes,
    /// A devotion or creatures-of-the-chosen-type count with an unregistered permanent on the
    /// battlefield, whose characteristics are unknown.
    UnmodeledManaCount,
    /// Command Beacon found two of the controller's commanders in the command zone (partner):
    /// XMage asks which to return, a choice this engine does not model; fails closed.
    AmbiguousCommander,
    /// Coercive Portal's vote resolved without the players' votes (`resolve_top_with_votes`).
    MissingVoteChoice,
    /// The votes do not match the voters (one vote per player in range, in turn order from
    /// the ability's controller), or votes were given for an object that holds no vote.
    InvalidVoteChoice,
    /// An instant or sorcery card in exile with a play permission (Bonehoard Dracosaur): the
    /// engine casts such spells only from hand, so casting it from exile fails closed.
    UnsupportedPlayFromExile,
    /// A "choose new targets" or "change the target" effect (Deflecting Swat, Untimely
    /// Malfunction) resolved without the controller's retarget answers
    /// (`resolve_top_with_retarget_choice`).
    MissingRetargetChoice,
    /// Retarget answers were given for a top stack object that holds no retarget effect.
    UnexpectedRetargetChoice,
    /// A retarget shape the engine does not model (the retargeted object has several target
    /// specifications or non-battlefield targets, a pending ward trigger refers to it, or a
    /// forced change whose original target is already illegal).
    UnsupportedRetarget,
    /// The spell has no alternative cost, or its condition does not hold as it is cast.
    AlternativeCostUnavailable,
    /// The alternative cost's payment is missing or invalid (Force of Vigor: no other card of
    /// the required color from the caster's own hand; Deflecting Swat: a card offered for a
    /// cost that exiles nothing).
    InvalidAlternativeCostPayment,
    /// A random choice (Tibalt's Trickery's number, its may-cast answer, or Reckless
    /// Handling's discarded card) was not supplied: such spells resolve only through
    /// `resolve_top_with_trickery_choice` / `resolve_top_with_random_discard`.
    MissingRandomChoice,
    /// Random-spell answers were given for a top stack object that is not Tibalt's Trickery
    /// or Reckless Handling.
    UnexpectedRandomChoice,
    /// Tibalt's Trickery's random number is not 1, 2, or 3.
    InvalidRandomChoice,
    /// A Tibalt's Trickery shape the engine does not model: a commander among the countered,
    /// milled, or exiled cards (command-zone replacement), or a pending ward trigger above the
    /// countered spell that refers to the stack by index.
    UnsupportedRandomSpellShape,
    /// Jeska's Will's second mode was chosen together with the first without controlling a
    /// commander as the spell is cast ("choose one" unless you control a commander).
    BothModesUnavailable,
    /// A permanent with "as this enters, choose a creature type" entered without a queued
    /// answer (`queue_creature_type_choice`), or a chosen-type ability resolved for a source
    /// that never chose one.
    MissingCreatureTypeChoice,
    /// The queued creature-type answer is not one of XMage's creature types.
    InvalidCreatureTypeChoice,
    /// Belbe's Portal's put resolved without an answer: it resolves only through
    /// `resolve_top_with_chosen_type_put`.
    MissingChosenTypePutChoice,
    /// A chosen-type put answer was given for a top stack object that is not Belbe's Portal's
    /// ability.
    UnexpectedChosenTypePutChoice,
    /// Moonsilver Key's search met an artifact card whose mana abilities cannot be classified
    /// exactly (`ir::card_has_mana_ability` is `None`) where its legality matters.
    UndeterminedManaAbility,
    /// An instant or sorcery on top of the library that Mystic Forge would let its controller
    /// cast: casting those from the library is not modeled.
    UnsupportedPlayFromLibraryTop,
    /// A spell cast from the top of the library (Mystic Forge) needs sorcery timing: its
    /// controller's main phase with an empty stack (no flash is modeled).
    SorceryTimingRequired,
    /// Mystic Forge would exile a commander from the library (command-zone replacement is not
    /// modeled here).
    UnsupportedCommanderExile,
    /// Conqueror's Flail: this player can't cast spells now (an opponent's Flail is attached
    /// to a creature during that opponent's turn).
    SpellCastProhibited,
    /// A dies trigger in a shape the engine does not model, or a death whose triggers were
    /// never put on the stack (an engine path that does not flush dies triggers).
    UnsupportedDiesTrigger,
    /// A token copy in a shape the engine does not model (a copied eternalize ability).
    UnsupportedTokenCopy,
    /// A once-each-turn trigger would trigger an additional time (Panharmonicon); how the
    /// limit counts the additional instance is not modeled.
    UnsupportedTriggerLimit,
    /// A permanent would phase out with state phasing does not model here (Clever
    /// Concealment, `Effect::PhaseOutTarget`): an attachment either way (indirect phasing, CR
    /// 702.26g), combat status, marked damage, or a duration effect on it.
    UnsupportedPhasing,
    /// An effect or intervening-if reads its source permanent (its counters, or whether it was
    /// cast), but the source left the battlefield: its last known information is not modeled.
    UnsupportedSourceLastKnownInformation,
    /// A Discover resolved with answers the effect can't use: `cast` given when nothing was
    /// discovered, or the bottom order not exactly the other exiled cards.
    /// (`MissingRandomChoice` covers a missing answer.)
    InvalidDiscoverChoice,
    /// A meld ability resolved while its controller owns and controls both meld halves: the
    /// meld itself (exile both, return them as one melded permanent) is not modeled.
    UnsupportedMeld,
    /// A cost containing Phyrexian mana (Etali's `{9}{G/P}`) would be paid: choosing between
    /// {G} and 2 life is not modeled.
    UnsupportedPhyrexianMana,
    /// A permanent would transform (`Effect::TransformSource`): transforming is not modeled.
    UnsupportedTransform,
    /// Etali, Primal Sickness's poison trigger resolved (never reachable: transforming fails
    /// closed), or a player would get poison counters outside toxic.
    UnsupportedPoison,
    /// Etali's exile-and-cast trigger resolved with answers it can't use: a card that isn't one
    /// of the nonland cards it exiled, or the same card twice.
    InvalidEtaliChoice,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::{baylen_the_haymaker, bello_bard_of_the_brambles, birds_of_paradise};
    use crate::scenario::{test_search_effect, test_search_spell};

    fn fetch_fixture() -> (
        GameState,
        CardDefinition,
        CardInstanceId,
        ObjectId,
        CardInstanceId,
    ) {
        let card = crate::scenario::test_fetchlands().remove(0);
        let mut state = GameState::new(2);
        let source = state
            .register_card(card.clone(), 1, game::Zone::Hand(game::PlayerId::new(1)))
            .unwrap();
        state
            .enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false)
            .unwrap();
        let source_id = state.registered_permanents[&source];
        let mut legal = card.clone();
        legal.name = "Typed Mountain fixture".into();
        legal.abilities.clear();
        legal.subtypes = vec![Subtype::Mountain];
        let found = state
            .register_card(legal, 0, game::Zone::Library(game::PlayerId::new(0)))
            .unwrap();
        (state, card, source, source_id, found)
    }

    #[test]
    fn fetch_activation_pays_all_costs_before_stack_and_counter_keeps_costs_paid() {
        let (mut state, card, source, source_id, found) = fetch_fixture();
        let old_identity = state.game.card(source).unwrap().object_id;
        let rng = state.game.rng.clone();
        state
            .activate(&card, 0, 0, source_id, &[], &[], None)
            .unwrap();
        assert_eq!(state.players[0].life, 39);
        assert_eq!(state.game.player(game::PlayerId::new(0)).unwrap().life, 39);
        assert_eq!(
            state.game.zone_of(source).unwrap(),
            game::Zone::Graveyard(game::PlayerId::new(1))
        );
        assert_ne!(state.game.card(source).unwrap().object_id, old_identity);
        assert!(!state.permanents.contains_key(&source_id));
        assert_eq!(state.stack.len(), 1);
        assert_eq!(state.stack[0].controller, 0);
        assert_eq!(state.stack[0].source_id, source_id);
        assert_eq!(state.stack[0].spell_card, None);
        assert_eq!(
            state.events,
            vec![
                Event::PermanentTapped(source_id),
                Event::AbilityPutOnStack(0)
            ]
        );
        assert_eq!(
            state.game.zone_of(found).unwrap(),
            game::Zone::Library(game::PlayerId::new(0))
        );
        let paid = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[], &[], None),
            Err(EngineError::UnknownPermanent)
        );
        assert_eq!(state, paid);
        state.counter_top().unwrap();
        assert_eq!(state.game.rng, rng);
        assert_eq!(state.players[0].life, 39);
        assert_eq!(
            state.game.zone_of(found).unwrap(),
            game::Zone::Library(game::PlayerId::new(0))
        );
        state.game.validate_invariants().unwrap();
    }

    #[test]
    fn fetch_cost_failures_leave_every_zone_resource_event_and_identity_unchanged() {
        for failure in 0..7 {
            let (mut state, card, source, source_id, _) = fetch_fixture();
            match failure {
                0 => {
                    state.players[0].life = 0;
                    state.game.player_mut(game::PlayerId::new(0)).unwrap().life = 0;
                }
                1 => state.permanents.get_mut(&source_id).unwrap().tapped = true,
                2 => state.modifiers.named_activated_abilities_prohibited = true,
                3 => {
                    state.game.move_card(source, game::Zone::Exile).unwrap();
                }
                4 => state.game.object_mut(source).unwrap().abilities_removed = true,
                5 => state.game.object_mut(source).unwrap().controller = game::PlayerId::new(1),
                6 => {
                    state
                        .game
                        .player_mut(game::PlayerId::new(0))
                        .unwrap()
                        .eliminated = true
                }
                _ => unreachable!(),
            }
            let before = state.clone();
            assert!(
                state
                    .activate(&card, 0, 0, source_id, &[], &[], None)
                    .is_err(),
                "{failure}"
            );
            assert_eq!(state, before, "{failure}");
        }
        let (mut state, card, _, source_id, _) = fetch_fixture();
        state.players[0].life = 1;
        state.game.player_mut(game::PlayerId::new(0)).unwrap().life = 1;
        state
            .activate(&card, 0, 0, source_id, &[], &[], None)
            .unwrap();
        assert_eq!(state.players[0].life, 0);
        assert_eq!(state.game.player(game::PlayerId::new(0)).unwrap().life, 0);
    }

    #[test]
    fn fetch_resolution_captures_controller_across_source_reentry_with_new_identity() {
        let (mut state, card, source, source_id, found) = fetch_fixture();
        state
            .activate(&card, 0, 0, source_id, &[], &[], None)
            .unwrap();
        state
            .enter_battlefield(source, 1, game::EntryChoice::FirstLegal, false)
            .unwrap();
        let reentered_id = state.registered_permanents[&source];
        assert_ne!(reentered_id, source_id);
        state
            .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![found]))
            .unwrap();
        assert_eq!(state.game.zone_of(found).unwrap(), game::Zone::Battlefield);
        assert_eq!(
            state.game.object(found).unwrap().controller,
            game::PlayerId::new(0)
        );
        assert_eq!(state.permanents[&reentered_id].controller, 1);
        assert_eq!(state.players[0].life, 39);
        assert_eq!(state.players[1].life, 40);
        assert_eq!(
            state
                .game
                .player(game::PlayerId::new(0))
                .unwrap()
                .land_plays_used,
            0
        );
        assert!(!state.game.object(found).unwrap().tapped);
        assert!(state.events.iter().any(|event| matches!(event, Event::LibrarySearchResolved { revealed, shuffled: true, .. } if revealed.is_empty())));
        state.game.validate_invariants().unwrap();
    }

    #[test]
    fn fetch_search_uses_real_entry_replacements_and_preserves_selected_identity() {
        for reject_entry in [false, true] {
            let (mut state, card, source, source_id, found) = fetch_fixture();
            let identity = state.game.card(found).unwrap().object_id;
            let replacement = if reject_entry {
                crate::ir::EntryReplacement::OptionalDiscard {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Land],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    otherwise: crate::ir::EntryFailureDestination::OwnerGraveyard,
                }
            } else {
                crate::ir::EntryReplacement::TappedUnless {
                    condition: Condition::ActiveOpponentsAtLeast(2),
                }
            };
            state
                .definitions
                .get_mut(&found)
                .unwrap()
                .abilities
                .push(crate::ir::Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry { replacement }],
                });
            state
                .activate(&card, 0, 0, source_id, &[], &[], None)
                .unwrap();
            state.resolve_top(None).unwrap();
            assert_ne!(state.game.card(found).unwrap().object_id, identity);
            assert_eq!(
                state.game.card(found).unwrap().owner,
                game::PlayerId::new(0)
            );
            assert_eq!(
                state.game.zone_of(source).unwrap(),
                game::Zone::Graveyard(game::PlayerId::new(1))
            );
            assert_eq!(
                state.game.zone_of(found).unwrap(),
                if reject_entry {
                    game::Zone::Graveyard(game::PlayerId::new(0))
                } else {
                    game::Zone::Battlefield
                }
            );
            if !reject_entry {
                assert!(state.game.object(found).unwrap().tapped);
                assert!(state.permanents[&state.registered_permanents[&found]].tapped);
            }
            assert!(state.events.iter().any(
                |event| matches!(event, Event::LibrarySearchResolved {
                selected, revealed, shuffled: true
            } if selected == &vec![found] && revealed.is_empty())
            ));
            state.game.validate_invariants().unwrap();
        }
    }

    fn library_land(basic: bool, subtype: Subtype) -> CardDefinition {
        CardDefinition {
            name: "Library land".into(),
            mana_cost: vec![],
            supertypes: if basic {
                vec![crate::ir::Supertype::Basic]
            } else {
                vec![]
            },
            card_types: vec![CardType::Land],
            subtypes: vec![subtype],
            power: 0,
            toughness: 0,
            abilities: vec![],
            other_face: None,
        }
    }

    fn search_state(controller: usize) -> (GameState, CardInstanceId, CardInstanceId) {
        let mut state = GameState::new(2);
        let land = state
            .register_card(
                library_land(false, Subtype::Forest),
                controller,
                game::Zone::Library(game::PlayerId::new(controller as u32)),
            )
            .unwrap();
        let spell = state
            .register_card(
                test_search_spell(test_search_effect()),
                0,
                game::Zone::Hand(game::PlayerId::new(0)),
            )
            .unwrap();
        (state, spell, land)
    }

    #[test]
    fn search_spell_moves_real_cards_preserving_owner_controller_and_land_allowance() {
        let (mut state, spell, land) = search_state(1);
        let controller = game::PlayerId::new(1);
        state
            .game
            .player_mut(controller)
            .unwrap()
            .play_land()
            .unwrap();
        state.cast_spell(spell, 1).unwrap();
        assert_eq!(state.game.zone_of(spell), Ok(game::Zone::Stack));
        assert_eq!(
            state.game.zone_of(land),
            Ok(game::Zone::Library(controller))
        );
        state.resolve_top(None).unwrap();
        assert_eq!(
            state.game.zone_of(spell),
            Ok(game::Zone::Graveyard(game::PlayerId::new(0)))
        );
        assert_eq!(state.game.zone_of(land), Ok(game::Zone::Battlefield));
        assert_eq!(state.game.card(land).unwrap().owner, controller);
        assert_eq!(state.game.object(land).unwrap().controller, controller);
        assert!(state.game.object(land).unwrap().tapped);
        assert_eq!(state.game.player(controller).unwrap().land_plays_used, 1);
        assert_eq!(
            state
                .game
                .player(controller)
                .unwrap()
                .available_land_plays(),
            0
        );
        assert_eq!(state.players[1].library_cards, 0);
        assert!(state.events.iter().any(|event| matches!(event,
            Event::LibrarySearchResolved { selected, revealed, shuffled }
                if selected == &vec![land] && revealed == &vec![land] && *shuffled
        )));
        state.game.validate_invariants().unwrap();
    }

    #[test]
    fn countered_search_spell_never_searches_reveals_or_shuffles() {
        let (mut state, spell, land) = search_state(0);
        state.cast_spell(spell, 0).unwrap();
        let rng = state.game.rng.clone();
        state.counter_top().unwrap();
        assert_eq!(
            state.game.zone_of(land),
            Ok(game::Zone::Library(game::PlayerId::new(0)))
        );
        assert_eq!(
            state.game.zone_of(spell),
            Ok(game::Zone::Graveyard(game::PlayerId::new(0)))
        );
        assert_eq!(state.game.rng, rng);
        assert!(
            !state
                .events
                .iter()
                .any(|event| matches!(event, Event::LibrarySearchResolved { .. }))
        );
    }

    #[test]
    fn search_resolution_uses_captured_controller_after_source_changes_or_leaves() {
        for departed in [false, true] {
            let (mut state, spell, land) = search_state(1);
            state.cast_spell(spell, 1).unwrap();
            if departed {
                state.game.move_card(spell, game::Zone::Exile).unwrap();
            } else {
                state.game.object_mut(spell).unwrap().controller = game::PlayerId::new(0);
            }
            state.resolve_top(None).unwrap();
            assert_eq!(state.game.zone_of(land), Ok(game::Zone::Battlefield));
            assert_eq!(
                state.game.object(land).unwrap().controller,
                game::PlayerId::new(1)
            );
            assert_eq!(
                state.game.zone_of(spell),
                Ok(if departed {
                    game::Zone::Exile
                } else {
                    game::Zone::Graveyard(game::PlayerId::new(0))
                })
            );
        }
    }

    #[test]
    fn invalid_search_selections_are_atomic_and_never_mutate_the_library() {
        let (mut state, spell, land) = search_state(0);
        let foreign = state
            .register_card(
                library_land(true, Subtype::Forest),
                1,
                game::Zone::Library(game::PlayerId::new(1)),
            )
            .unwrap();
        let in_hand = state
            .register_card(
                library_land(true, Subtype::Forest),
                0,
                game::Zone::Hand(game::PlayerId::new(0)),
            )
            .unwrap();
        let false_match = state
            .register_card(
                library_land(true, Subtype::Mountain),
                0,
                game::Zone::Library(game::PlayerId::new(0)),
            )
            .unwrap();
        state.cast_spell(spell, 0).unwrap();
        for selection in [
            vec![land, land],
            vec![land, false_match],
            vec![foreign],
            vec![in_hand],
            vec![false_match],
        ] {
            let before = state.clone();
            assert!(
                state
                    .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(selection))
                    .is_err()
            );
            assert_eq!(state, before);
        }
    }

    #[test]
    fn search_spell_is_non_targeting_and_uses_the_stack() {
        let (mut state, spell, land) = search_state(0);
        state.modifiers.named_activated_abilities_prohibited = true;
        let mut shielded = Permanent::token(1, 0, 0);
        shielded.shroud = true;
        shielded.hexproof = true;
        state.permanents.insert(1, shielded);
        state.cast_spell(spell, 0).unwrap();
        assert_eq!(state.stack.len(), 1);
        assert_eq!(
            state.game.zone_of(land),
            Ok(game::Zone::Library(game::PlayerId::new(0)))
        );
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.zone_of(land), Ok(game::Zone::Battlefield));
    }

    #[test]
    fn search_requires_rich_definitions_instead_of_silently_skipping_cards() {
        let (mut state, spell, land) = search_state(0);
        state.definitions.remove(&land);
        state.cast_spell(spell, 0).unwrap();
        let before = state.clone();
        assert!(state.resolve_top(None).is_err());
        assert_eq!(state, before);
    }

    #[test]
    fn rich_library_draws_use_shared_zone_movement() {
        let (mut state, _, land) = search_state(0);
        state
            .apply_effects(0, 1, &[Effect::DrawCards { amount: 1 }], None)
            .unwrap();
        assert_eq!(
            state.game.zone_of(land),
            Ok(game::Zone::Hand(game::PlayerId::new(0)))
        );
        assert_eq!(state.players[0].library_cards, 0);
        assert_eq!(state.players[0].hand_cards, 2);
    }

    fn keyword_card(keyword: Keyword) -> CardDefinition {
        let mut card = birds_of_paradise::definition().clone();
        card.abilities.truncate(1);
        card.abilities[0].effects = vec![Effect::StaticSourceKeyword { keyword }];
        card
    }

    fn birds_state() -> GameState {
        let mut state = GameState::new(2);
        let mut bird = Permanent::token(1, 0, 0);
        bird.token = false;
        bird.power = 0;
        bird.toughness = 1;
        state.permanents.insert(1, bird);
        state.permanents.insert(10, Permanent::token(10, 1, 1));
        state
    }

    #[test]
    fn birds_flying_is_derived_and_controls_blocking_in_both_directions() {
        let bird = birds_of_paradise::definition();
        let flying = keyword_card(Keyword::Flying);
        let reach = keyword_card(Keyword::Reach);
        let mut state = birds_state();
        assert!(state.permanent_characteristics(bird, 1, 1).unwrap().flying);
        assert!(!state.permanent_characteristics(bird, 1, 10).unwrap().flying);
        assert!(!state.can_block(&[(1, bird)], 1, 10).unwrap());
        assert!(state.can_block(&[(1, bird), (10, &flying)], 1, 10).unwrap());
        assert!(state.can_block(&[(1, bird), (10, &reach)], 1, 10).unwrap());
        // Reach permits blocking flyers; it does not give the attacker flying.
        assert!(state.can_block(&[(1, &reach)], 1, 10).unwrap());
        assert!(state.can_block(&[(1, bird)], 10, 1).unwrap());
        state.permanents.get_mut(&1).unwrap().summoning_sick = true;
        assert!(state.can_block(&[(1, bird), (10, &flying)], 10, 1).unwrap());
        state.permanents.get_mut(&1).unwrap().tapped = true;
        assert!(!state.can_block(&[(1, bird), (10, &flying)], 10, 1).unwrap());
        state.permanents.get_mut(&1).unwrap().tapped = false;
        state.permanents.get_mut(&10).unwrap().controller = 0;
        assert!(!state.can_block(&[(1, bird)], 10, 1).unwrap());
        state.permanents.get_mut(&10).unwrap().controller = 1;
        state.permanents.get_mut(&10).unwrap().card_types = vec![CardType::Artifact];
        assert!(!state.can_block(&[(1, bird), (10, &reach)], 1, 10).unwrap());
        assert!(!state.can_block(&[(1, bird)], 10, 1).unwrap());
        assert_eq!(
            state.can_block(&[(1, bird)], 1, 99),
            Err(EngineError::UnknownPermanent)
        );
    }

    #[test]
    fn birds_ability_removal_and_zone_departure_do_not_leave_flying_behind() {
        let bird = birds_of_paradise::definition();
        let reach = keyword_card(Keyword::Reach);
        let mut state = birds_state();
        state.active_player = 1;
        state.permanents.get_mut(&1).unwrap().plus_one_counters = 2;
        let derived = state.permanent_characteristics(bird, 1, 1).unwrap();
        assert!(derived.flying);
        assert_eq!((derived.power, derived.toughness), (2, 3));
        let sources = [(1, bird), (10, &reach)];
        assert!(state.can_block(&sources, 1, 10).unwrap());
        state.modifiers.abilities_removed_from.insert(10);
        assert!(!state.can_block(&sources, 1, 10).unwrap());
        assert!(state.characteristics_for(&sources, 1).unwrap().flying);
        state.modifiers.abilities_removed_from.insert(1);
        assert!(state.can_block(&sources, 1, 10).unwrap());
        assert!(!state.characteristics_for(&sources, 1).unwrap().flying);
        let before = state.clone();
        assert_eq!(
            state.activate(bird, 1, 0, 1, &[], &[], Some(ColoredMana::Green)),
            Err(EngineError::AbilitiesRemoved)
        );
        assert_eq!(state, before);
        state.modifiers.abilities_removed_from.clear();
        state.permanents.remove(&1);
        assert_eq!(
            state.characteristics_for(&sources, 1),
            Err(EngineError::UnknownPermanent)
        );
        assert_eq!(
            state.can_block(&sources, 1, 10),
            Err(EngineError::UnknownPermanent)
        );
        state.permanents.insert(2, Permanent::token(2, 0, 0));
        assert!(!state.characteristics_for(&sources, 2).unwrap().flying);
        assert!(state.characteristics_for(&[(2, bird)], 2).unwrap().flying);
    }

    #[test]
    fn birds_mana_obeys_tap_symbol_sickness_haste_and_all_five_colors() {
        let bird = birds_of_paradise::definition();
        for color in [
            ColoredMana::White,
            ColoredMana::Blue,
            ColoredMana::Black,
            ColoredMana::Red,
            ColoredMana::Green,
        ] {
            let mut state = birds_state();
            state.permanents.get_mut(&1).unwrap().summoning_sick = true;
            let before = state.clone();
            assert_eq!(
                state.activate(bird, 1, 0, 1, &[], &[], Some(color)),
                Err(EngineError::IllegalSelection)
            );
            assert_eq!(state, before);
            let mut haste = bird.clone();
            haste
                .abilities
                .push(keyword_card(Keyword::Haste).abilities.remove(0));
            state.modifiers.named_activated_abilities_prohibited = true;
            state
                .activate(&haste, 1, 0, 1, &[], &[], Some(color))
                .unwrap();
            assert_eq!(state.players[0].mana, BTreeMap::from([(color, 1)]));
            assert!(state.stack.is_empty());
            assert!(state.permanents[&1].tapped);
            assert!(
                state
                    .permanent_characteristics(&haste, 1, 1)
                    .unwrap()
                    .flying
            );
            assert!(!state.can_block(&[(1, &haste)], 10, 1).unwrap());
            let paid = state.clone();
            assert_eq!(
                state.activate(&haste, 1, 0, 1, &[], &[], Some(color)),
                Err(EngineError::IllegalSelection)
            );
            assert_eq!(state, paid);
            state.permanents.remove(&1);
            assert_eq!(state.players[0].mana, BTreeMap::from([(color, 1)]));
        }
        for choice in [None, Some(ColoredMana::Colorless)] {
            let mut state = birds_state();
            let before = state.clone();
            let expected = if choice.is_none() {
                EngineError::MissingManaChoice
            } else {
                EngineError::InvalidManaChoice
            };
            assert_eq!(
                state.activate(bird, 1, 0, 1, &[], &[], choice),
                Err(expected)
            );
            assert_eq!(state, before);
        }
        let mut state = birds_state();
        state.modifiers.source_abilities_removed = true;
        let before = state.clone();
        assert_eq!(
            state.activate(bird, 1, 0, 1, &[], &[], Some(ColoredMana::Green)),
            Err(EngineError::AbilitiesRemoved)
        );
        assert_eq!(state, before);
        assert!(!state.permanent_characteristics(bird, 1, 1).unwrap().flying);
    }

    #[test]
    fn source_keyword_and_animation_layers_combine_before_counters() {
        let bird = birds_of_paradise::definition();
        let animation = bello();
        let mut state = birds_state();
        state.permanents.insert(20, Permanent::token(20, 0, 0));
        let permanent = state.permanents.get_mut(&1).unwrap();
        permanent.card_types.push(CardType::Artifact);
        permanent.mana_value = 4;
        permanent.plus_one_counters = 2;
        for sources in [[(1, bird), (20, &animation)], [(20, &animation), (1, bird)]] {
            let result = state.characteristics_for(&sources, 1).unwrap();
            assert_eq!((result.power, result.toughness), (6, 6));
            assert!(result.flying && result.haste && result.indestructible);
        }
        state.modifiers.abilities_removed_from.insert(1);
        let result = state
            .characteristics_for(&[(1, bird), (20, &animation)], 1)
            .unwrap();
        assert!(!result.flying);
        assert!(result.haste && result.indestructible);
        state.permanents.remove(&20);
        let result = state
            .characteristics_for(&[(1, bird), (20, &animation)], 1)
            .unwrap();
        assert_eq!((result.power, result.toughness), (2, 3));
        assert!(!result.flying && !result.haste && !result.indestructible);
    }

    #[test]
    fn intrinsic_keywords_are_never_resolved_as_one_shot_effects() {
        let mut state = birds_state();
        let before = state.clone();
        assert_eq!(
            state.apply_effects(
                0,
                1,
                &[Effect::StaticSourceKeyword {
                    keyword: Keyword::Flying
                }],
                None
            ),
            Err(EngineError::StaticEffectCannotResolve)
        );
        assert_eq!(state, before);
        assert_eq!(
            state.activate(birds_of_paradise::definition(), 0, 0, 1, &[], &[], None),
            Err(EngineError::StaticAbility)
        );
        assert_eq!(state, before);
    }

    fn baylen() -> CardDefinition {
        baylen_the_haymaker::definition().clone()
    }

    fn bello() -> CardDefinition {
        bello_bard_of_the_brambles::definition().clone()
    }

    fn state_with_tokens(count: usize) -> GameState {
        let mut state = GameState::new(4);
        state.permanents.insert(1, Permanent::token(1, 0, 0));
        for id in 10..10 + count as u32 {
            state.permanents.insert(id, Permanent::token(id, 0, 0));
        }
        state
    }

    #[test]
    fn mana_ability_does_not_use_stack() {
        let mut state = state_with_tokens(2);
        state
            .activate(&baylen(), 0, 0, 1, &[10, 11], &[], Some(ColoredMana::Green))
            .unwrap();
        assert!(state.stack.is_empty());
        assert_eq!(state.players[0].mana[&ColoredMana::Green], 1);
    }

    #[test]
    fn ordinary_abilities_use_stack_and_keep_paid_costs_when_countered() {
        let mut state = state_with_tokens(3);
        state
            .activate(&baylen(), 1, 0, 1, &[10, 11, 12], &[], None)
            .unwrap();
        assert_eq!(state.stack.len(), 1);
        state.counter_top().unwrap();
        assert!(state.permanents.values().filter(|p| p.tapped).count() == 3);
        assert_eq!(state.players[0].hand_cards, 0);
    }

    #[test]
    fn source_that_changes_zones_is_not_affected() {
        let mut state = state_with_tokens(4);
        state
            .activate(&baylen(), 2, 0, 1, &[10, 11, 12, 13], &[], None)
            .unwrap();
        state.permanents.remove(&1);
        state.permanents.insert(2, Permanent::token(2, 0, 0));
        state.resolve_top(None).unwrap();
        assert_eq!(state.permanents[&2].plus_one_counters, 0);
        assert_eq!(state.permanents[&2].trample_until_turn, None);
    }

    #[test]
    fn counter_prevention_does_not_prevent_later_effect() {
        let mut state = state_with_tokens(4);
        state.modifiers.prevent_counters = true;
        state
            .activate(&baylen(), 2, 0, 1, &[10, 11, 12, 13], &[], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        assert_eq!(state.permanents[&1].plus_one_counters, 0);
        assert_eq!(state.permanents[&1].trample_until_turn, Some(1));
    }

    #[test]
    fn bello_animates_only_qualifying_permanents_during_its_controllers_turn() {
        let mut state = GameState::new(4);
        state.permanents.insert(1, Permanent::token(1, 0, 0));
        state
            .permanents
            .insert(10, Permanent::noncreature(10, 0, 0, CardType::Artifact, 4));
        let mut equipment = Permanent::noncreature(11, 0, 0, CardType::Artifact, 4);
        equipment.subtypes.push(Subtype::Equipment);
        state.permanents.insert(11, equipment);
        state.permanents.insert(
            12,
            Permanent::noncreature(12, 0, 0, CardType::Enchantment, 3),
        );
        state.permanents.insert(
            13,
            Permanent::noncreature(13, 1, 1, CardType::Enchantment, 5),
        );

        let animated = state.permanent_characteristics(&bello(), 1, 10).unwrap();
        assert_eq!(animated.power, 4);
        assert_eq!(animated.toughness, 4);
        assert!(animated.card_types.contains(&CardType::Artifact));
        assert!(animated.card_types.contains(&CardType::Creature));
        assert!(animated.subtypes.contains(&Subtype::Elemental));
        assert!(animated.indestructible);
        assert!(animated.haste);
        assert_eq!(animated.combat_damage_draw, 1);

        for id in [11, 12, 13] {
            let unchanged = state.permanent_characteristics(&bello(), 1, id).unwrap();
            assert!(!unchanged.card_types.contains(&CardType::Creature));
            assert_eq!(unchanged.combat_damage_draw, 0);
        }

        state.active_player = 1;
        let off_turn = state.permanent_characteristics(&bello(), 1, 10).unwrap();
        assert!(!off_turn.card_types.contains(&CardType::Creature));
    }

    #[test]
    fn bello_granted_trigger_draws_after_combat_damage() {
        let mut state = GameState::new(4);
        state.permanents.insert(1, Permanent::token(1, 0, 0));
        state.permanents.insert(
            10,
            Permanent::noncreature(10, 0, 0, CardType::Enchantment, 4),
        );
        state.deal_combat_damage_to_player(&bello(), 1, 10).unwrap();
        assert_eq!(state.players[0].hand_cards, 1);
        assert_eq!(state.players[0].library_cards, 9);
    }

    #[test]
    fn restricted_mana_choice_and_life_riders_are_applied_atomically() {
        let mut state = state_with_tokens(0);
        let ability = CardDefinition {
            name: "Pain Land".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![crate::ir::Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![
                    Effect::AddManaChoice {
                        choices: vec![ManaSymbol::Red, ManaSymbol::Green],
                        amount: 1,
                    },
                    Effect::DealDamage {
                        player: crate::ir::AffectedPlayer::Controller,
                        amount: 1,
                    },
                ],
            }],
            other_face: None,
        };

        state
            .activate(&ability, 0, 0, 1, &[], &[], Some(ColoredMana::Green))
            .unwrap();
        assert_eq!(state.players[0].mana[&ColoredMana::Green], 1);
        assert_eq!(state.players[0].life, 39);

        let mut invalid = state_with_tokens(0);
        assert_eq!(
            invalid.activate(&ability, 0, 0, 1, &[], &[], Some(ColoredMana::Blue)),
            Err(EngineError::InvalidManaChoice)
        );
        assert_eq!(invalid.players[0].life, 40);
        assert!(!invalid.permanents[&1].tapped);
    }

    #[test]
    fn opponent_life_effect_applies_to_every_opponent_only() {
        let mut state = GameState::new(4);
        state
            .apply_effects(
                0,
                0,
                &[Effect::ChangeLife {
                    player: crate::ir::AffectedPlayer::EachOpponent,
                    amount: 1,
                }],
                None,
            )
            .unwrap();
        assert_eq!(state.players[0].life, 40);
        assert!(state.players[1..].iter().all(|player| player.life == 41));
    }

    #[test]
    fn opponent_life_effect_excludes_eliminated_players_for_every_controller() {
        for controller in 0..4 {
            for eliminated in 0..4 {
                if eliminated == controller {
                    continue;
                }
                let mut state = GameState::new(4);
                state
                    .game
                    .player_mut(game::PlayerId::new(eliminated as u32))
                    .unwrap()
                    .eliminated = true;
                state
                    .apply_effects(
                        controller,
                        0,
                        &[Effect::ChangeLife {
                            player: crate::ir::AffectedPlayer::EachOpponent,
                            amount: 1,
                        }],
                        None,
                    )
                    .unwrap();
                for (player, state) in state.players.iter().enumerate() {
                    assert_eq!(
                        state.life,
                        if player == controller || player == eliminated {
                            40
                        } else {
                            41
                        }
                    );
                }
            }
        }
    }

    fn mana_card(abilities: Vec<crate::ir::Ability>) -> CardDefinition {
        CardDefinition {
            name: "Test Mana Permanent".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities,
            other_face: None,
        }
    }

    fn mana_ability(
        cost: Cost,
        activation_condition: Option<Condition>,
        effects: Vec<Effect>,
    ) -> crate::ir::Ability {
        crate::ir::Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition,
            cost,
            targets: vec![],
            effects,
        }
    }

    #[test]
    fn commander_identity_rejects_colors_outside_explicit_player_identity() {
        let card = mana_card(vec![mana_ability(
            Cost::TapSource,
            None,
            vec![Effect::AddManaCommanderIdentity { amount: 1 }],
        )]);
        let mut invalid = state_with_tokens(0);
        invalid.players[0].commander_colors = vec![ColoredMana::Red, ColoredMana::Green];
        assert_eq!(
            invalid.activate(&card, 0, 0, 1, &[], &[], Some(ColoredMana::Blue)),
            Err(EngineError::InvalidCommanderColor)
        );
        assert!(!invalid.permanents[&1].tapped);

        let mut valid = state_with_tokens(0);
        valid.players[0].commander_colors = vec![ColoredMana::Red, ColoredMana::Green];
        valid
            .activate(&card, 0, 0, 1, &[], &[], Some(ColoredMana::Green))
            .unwrap();
        assert_eq!(valid.players[0].mana[&ColoredMana::Green], 1);
    }

    #[test]
    fn composite_costs_are_validated_atomically_and_paid_once() {
        let card = mana_card(vec![mana_ability(
            Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]),
            None,
            vec![Effect::AddManaAnyColor { amount: 1 }],
        )]);
        let mut state = state_with_tokens(0);
        state
            .activate(&card, 0, 0, 1, &[], &[], Some(ColoredMana::Green))
            .unwrap();
        assert!(state.permanents[&1].tapped);
        assert_eq!(state.players[0].life, 39);
        assert_eq!(state.players[0].mana[&ColoredMana::Green], 1);

        let mut cannot_pay = state_with_tokens(0);
        cannot_pay.players[0].life = 0;
        assert_eq!(
            cannot_pay.activate(&card, 0, 0, 1, &[], &[], Some(ColoredMana::Green)),
            Err(EngineError::CannotPayLife)
        );
        assert!(!cannot_pay.permanents[&1].tapped);
    }

    #[test]
    fn opponent_presence_activation_condition_handles_true_and_false() {
        let card = mana_card(vec![mana_ability(
            Cost::TapSource,
            Some(Condition::OpponentPresent),
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        )]);
        let mut multiplayer = state_with_tokens(0);
        multiplayer
            .activate(&card, 0, 0, 1, &[], &[], None)
            .unwrap();

        let mut solo = GameState::new(1);
        solo.permanents.insert(1, Permanent::token(1, 0, 0));
        assert_eq!(
            solo.can_activate(&card, 0, 0, &[], &[]),
            Err(EngineError::ActivationConditionNotMet)
        );
    }

    #[test]
    fn city_trigger_uses_the_stack_after_mana_resolves() {
        let card = mana_card(vec![
            crate::ir::Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(crate::ir::Trigger {
                    event: TriggerEvent::PermanentTapped,
                    condition: None,
                    scope: crate::ir::TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::DealDamage {
                    player: crate::ir::AffectedPlayer::Controller,
                    amount: 1,
                }],
            },
            mana_ability(
                Cost::TapSource,
                None,
                vec![Effect::AddManaAnyColor { amount: 1 }],
            ),
        ]);
        let mut state = state_with_tokens(0);
        state
            .activate(&card, 1, 0, 1, &[], &[], Some(ColoredMana::Red))
            .unwrap();
        assert_eq!(state.players[0].mana[&ColoredMana::Red], 1);
        assert_eq!(state.players[0].life, 40);
        assert_eq!(state.stack.len(), 1);
        state.resolve_top(None).unwrap();
        assert_eq!(state.players[0].life, 39);
    }

    // Step 3 (793ace1) cost-payment and target-plumbing tests. The /tmp/saa-step3.md
    // spec was lost in the Dec 11 runtime restart, so coverage here is derived from the
    // commit description and the engine code itself: mana planning order, discard,
    // remove-counters (including the Wish fail-closed case), sacrifice-target, target
    // validation, stack-target storage, and the CR 605.1a mana-ability rejection.

    fn activated_card(cost: Cost, targets: Vec<TargetSpec>) -> CardDefinition {
        CardDefinition {
            name: "Test Activated Permanent".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power: 1,
            toughness: 1,
            abilities: vec![crate::ir::Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost,
                targets,
                effects: vec![Effect::DrawCards { amount: 1 }],
            }],
            other_face: None,
        }
    }

    fn creature_object_filter() -> ObjectFilter {
        ObjectFilter {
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
        }
    }

    fn creature_target_spec() -> TargetSpec {
        TargetSpec {
            zones: vec![Zone::Battlefield],
            filter: creature_object_filter(),
            minimum: 1,
            maximum: 1,
        }
    }

    fn controlled_creature_filter() -> PermanentFilter {
        PermanentFilter {
            controller: ControllerPredicate::You,
            token: false,
            untapped: false,
            card_types: vec![CardType::Creature],
            excluded_subtypes: vec![],
            minimum_mana_value: None,
        }
    }

    fn give_mana(state: &mut GameState, player: PlayerId, mana: &[(ColoredMana, u8)]) {
        for (color, amount) in mana {
            state.players[player].mana.insert(*color, *amount);
        }
    }

    /// A registered source permanent on the battlefield plus its legacy id.
    fn registered_source(
        state: &mut GameState,
        card: CardDefinition,
    ) -> (CardInstanceId, ObjectId) {
        let source = state
            .register_card(card, 0, game::Zone::Hand(game::PlayerId::new(0)))
            .unwrap();
        state
            .enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false)
            .unwrap();
        let source_id = state.registered_permanents[&source];
        (source, source_id)
    }

    fn hand_card(state: &mut GameState, name: &str, card_types: Vec<CardType>) -> CardInstanceId {
        let definition = CardDefinition {
            name: name.into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types,
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![],
            other_face: None,
        };
        state
            .register_card(definition, 0, game::Zone::Hand(game::PlayerId::new(0)))
            .unwrap()
    }

    #[test]
    fn mana_payment_plan_pays_colored_first_then_generic_in_fixed_order() {
        let pool = [
            (ColoredMana::Red, 1),
            (ColoredMana::White, 1),
            (ColoredMana::Blue, 1),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            plan_mana_payment(&pool, &[ManaSymbol::Red, ManaSymbol::Generic(2)]),
            Some(vec![
                (ColoredMana::White, 1),
                (ColoredMana::Blue, 1),
                (ColoredMana::Red, 1),
            ])
        );
        // Generic alone spends in fixed WUBRGC order, so White is spent before Green.
        let pool = [(ColoredMana::Green, 1), (ColoredMana::White, 1)]
            .into_iter()
            .collect();
        assert_eq!(
            plan_mana_payment(&pool, &[ManaSymbol::Generic(1)]),
            Some(vec![(ColoredMana::White, 1)])
        );
        // Colorless is last for generic.
        let pool = [(ColoredMana::Colorless, 2), (ColoredMana::White, 1)]
            .into_iter()
            .collect();
        assert_eq!(
            plan_mana_payment(&pool, &[ManaSymbol::Generic(2)]),
            Some(vec![(ColoredMana::White, 1), (ColoredMana::Colorless, 1)])
        );
        assert_eq!(plan_mana_payment(&BTreeMap::new(), &[]), Some(vec![]));
    }

    #[test]
    fn mana_payment_plan_fails_when_pool_is_short_or_color_mismatched() {
        let pool = [(ColoredMana::Blue, 1)].into_iter().collect();
        assert_eq!(
            plan_mana_payment(&pool, &[ManaSymbol::Blue, ManaSymbol::Generic(1)]),
            None
        );
        // Colorless cannot pay a colored symbol.
        let pool = [(ColoredMana::Colorless, 2)].into_iter().collect();
        assert_eq!(plan_mana_payment(&pool, &[ManaSymbol::Red]), None);
        assert_eq!(
            plan_mana_payment(&BTreeMap::new(), &[ManaSymbol::Generic(1)]),
            None
        );
    }

    #[test]
    fn hybrid_green_white_is_paid_with_green_or_white_before_generic() {
        let hybrid = ManaSymbol::HybridGreenWhite;
        let cost = [ManaSymbol::Generic(3), hybrid, hybrid];
        // Head of the Homestead with five Plains, five Forests, or a G/W split.
        let plains = [(ColoredMana::White, 5)].into_iter().collect();
        assert_eq!(
            plan_mana_payment(&plains, &cost),
            Some(vec![(ColoredMana::White, 5)])
        );
        let forests = [(ColoredMana::Green, 5)].into_iter().collect();
        assert_eq!(
            plan_mana_payment(&forests, &cost),
            Some(vec![(ColoredMana::Green, 5)])
        );
        let split = [
            (ColoredMana::Blue, 3),
            (ColoredMana::Green, 1),
            (ColoredMana::White, 1),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            plan_mana_payment(&split, &cost),
            Some(vec![
                (ColoredMana::White, 1),
                (ColoredMana::Blue, 3),
                (ColoredMana::Green, 1)
            ])
        );
        // Each hybrid needs green or white: one Plains and four Islands cannot pay it.
        let short = [(ColoredMana::Blue, 4), (ColoredMana::White, 1)]
            .into_iter()
            .collect();
        assert_eq!(plan_mana_payment(&short, &cost), None);
        // Hybrid is paid before generic, so generic never strands it.
        let pool = [(ColoredMana::Green, 1), (ColoredMana::Red, 1)]
            .into_iter()
            .collect();
        assert_eq!(
            plan_mana_payment(&pool, &[ManaSymbol::Generic(1), hybrid]),
            Some(vec![(ColoredMana::Red, 1), (ColoredMana::Green, 1)])
        );
        assert_eq!(
            ColoredMana::try_from(hybrid),
            Err(EngineError::InvalidManaChoice)
        );
    }

    #[test]
    fn hybrid_card_is_green_and_white_with_mana_value_one_per_symbol() {
        let card = CardDefinition {
            name: "Hybrid Bear".into(),
            mana_cost: vec![
                ManaSymbol::Generic(3),
                ManaSymbol::HybridGreenWhite,
                ManaSymbol::HybridGreenWhite,
            ],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power: 3,
            toughness: 2,
            abilities: vec![],
            other_face: None,
        };
        assert_eq!(definition_colors(&card), vec![Color::White, Color::Green]);
        assert_eq!(definition_mana_value(&card), Ok(5));
    }

    #[test]
    fn restricted_mana_is_spent_first_on_colorless_shortfall_then_generic() {
        let empty = BTreeMap::new();
        // Restricted mana alone pays generic and {C}.
        assert_eq!(
            plan_mana_payment_with_restricted(&empty, 2, &[ManaSymbol::Generic(2)]),
            Some((vec![], 2))
        );
        assert_eq!(
            plan_mana_payment_with_restricted(
                &empty,
                2,
                &[ManaSymbol::Colorless, ManaSymbol::Generic(1)]
            ),
            Some((vec![], 2))
        );
        // It never pays colored symbols.
        assert_eq!(
            plan_mana_payment_with_restricted(&empty, 2, &[ManaSymbol::Green]),
            None
        );
        // Spent before the pool on generic; the pool's colorless covers {C} first.
        let pool = [(ColoredMana::Green, 1), (ColoredMana::Colorless, 1)]
            .into_iter()
            .collect();
        assert_eq!(
            plan_mana_payment_with_restricted(
                &pool,
                1,
                &[ManaSymbol::Colorless, ManaSymbol::Generic(2)]
            ),
            Some((
                vec![(ColoredMana::Green, 1), (ColoredMana::Colorless, 1)],
                1
            ))
        );
        // Unused restricted mana stays: a cost with no generic or {C} spends none.
        assert_eq!(
            plan_mana_payment_with_restricted(&pool, 3, &[ManaSymbol::Green]),
            Some((vec![(ColoredMana::Green, 1)], 0))
        );
    }

    #[test]
    fn invalid_attack_declarations_fail_closed_without_changes() {
        let mut state = GameState::new(2);
        let bear = state
            .register_card(
                CardDefinition {
                    name: "Bear".into(),
                    mana_cost: vec![],
                    supertypes: vec![],
                    card_types: vec![CardType::Creature],
                    subtypes: vec![],
                    power: 2,
                    toughness: 2,
                    abilities: vec![],
                    other_face: None,
                },
                1,
                game::Zone::Battlefield,
            )
            .unwrap();
        let bear_id = state.legacy_object_id(bear).unwrap();
        let attack = |defender| DeclaredAttack {
            attacker: bear_id,
            defender,
            blocked: false,
        };
        // Player 0 is active: player 1's creature is not attacking.
        let before = state.clone();
        assert_eq!(
            state.blockers_declared(&[attack(AttackTarget::Player(0))]),
            Err(EngineError::InvalidAttack)
        );
        assert_eq!(state, before);
        state.active_player = 1;
        state.game.turn.active_player = game::PlayerId::new(1);
        for attacks in [
            vec![attack(AttackTarget::Player(1))],
            vec![attack(AttackTarget::Player(5))],
            vec![attack(AttackTarget::Planeswalker(bear_id))],
            vec![
                attack(AttackTarget::Player(0)),
                attack(AttackTarget::Player(0)),
            ],
        ] {
            assert_eq!(
                state.blockers_declared(&attacks),
                Err(EngineError::InvalidAttack),
                "{attacks:?}"
            );
        }
        state
            .blockers_declared(&[attack(AttackTarget::Player(0))])
            .unwrap();
        assert!(state.stack.is_empty());
    }

    #[test]
    fn cost_mana_symbols_aggregates_nested_composite_parts() {
        let cost = Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(1), ManaSymbol::Red]),
            Cost::TapSource,
            Cost::Composite(vec![Cost::Mana(vec![ManaSymbol::Blue])]),
        ]);
        assert_eq!(
            cost_mana_symbols(&cost),
            vec![ManaSymbol::Generic(1), ManaSymbol::Red, ManaSymbol::Blue]
        );
        assert!(!cost_uses_selection(&cost));
        assert!(cost_uses_selection(&Cost::Composite(vec![
            Cost::TapSource,
            Cost::SacrificeTarget {
                filter: controlled_creature_filter(),
            },
        ])));
        assert!(cost_uses_selection(&Cost::Discard {
            count: 1,
            filter: creature_object_filter(),
        }));
    }

    #[test]
    fn mana_cost_activation_drains_pool_in_fixed_order() {
        let card = activated_card(
            Cost::Mana(vec![ManaSymbol::Red, ManaSymbol::Generic(2)]),
            vec![],
        );
        let mut state = state_with_tokens(0);
        give_mana(
            &mut state,
            0,
            &[
                (ColoredMana::Red, 1),
                (ColoredMana::White, 1),
                (ColoredMana::Blue, 1),
            ],
        );
        state.activate(&card, 0, 0, 1, &[], &[], None).unwrap();
        assert!(state.players[0].mana.is_empty());
        assert_eq!(state.stack.len(), 1);
        assert_eq!(state.stack[0].source_id, 1);
    }

    #[test]
    fn mana_cost_activation_fails_closed_without_enough_mana() {
        let card = activated_card(
            Cost::Mana(vec![ManaSymbol::Blue, ManaSymbol::Generic(1)]),
            vec![],
        );
        let mut state = state_with_tokens(0);
        give_mana(&mut state, 0, &[(ColoredMana::Blue, 1)]);
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[], None),
            Err(EngineError::CannotPayMana)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn composite_mana_and_tap_cost_pays_both_parts() {
        let card = activated_card(
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
            ]),
            vec![],
        );
        let mut state = state_with_tokens(0);
        give_mana(&mut state, 0, &[(ColoredMana::White, 1)]);
        state.activate(&card, 0, 0, 1, &[], &[], None).unwrap();
        assert!(state.players[0].mana.is_empty());
        assert!(state.permanents[&1].tapped);
        assert_eq!(state.stack.len(), 1);
    }

    #[test]
    fn discard_cost_moves_matching_hand_card_to_graveyard() {
        let card = activated_card(
            Cost::Discard {
                count: 1,
                filter: creature_object_filter(),
            },
            vec![],
        );
        let mut state = GameState::new(2);
        let (_, source_id) = registered_source(&mut state, card.clone());
        let creature = hand_card(&mut state, "Hand Creature", vec![CardType::Creature]);
        let land = hand_card(&mut state, "Hand Land", vec![CardType::Land]);
        let creature_id = state.legacy_object_id(creature).unwrap();
        state
            .activate(&card, 0, 0, source_id, &[creature_id], &[], None)
            .unwrap();
        assert_eq!(
            state.game.zone_of(creature).unwrap(),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        assert_eq!(
            state.game.zone_of(land).unwrap(),
            game::Zone::Hand(game::PlayerId::new(0))
        );
        assert_eq!(state.players[0].hand_cards, 1);
        assert_eq!(state.stack.len(), 1);
    }

    #[test]
    fn discard_cost_rejects_selection_that_does_not_match_the_filter() {
        let card = activated_card(
            Cost::Discard {
                count: 1,
                filter: creature_object_filter(),
            },
            vec![],
        );
        let mut state = GameState::new(2);
        let (_, source_id) = registered_source(&mut state, card.clone());
        let land = hand_card(&mut state, "Hand Land", vec![CardType::Land]);
        let land_id = state.legacy_object_id(land).unwrap();
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[land_id], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn discard_cost_rejects_selection_outside_hand() {
        let card = activated_card(
            Cost::Discard {
                count: 1,
                filter: creature_object_filter(),
            },
            vec![],
        );
        let mut state = GameState::new(2);
        let (_, source_id) = registered_source(&mut state, card.clone());
        let _creature = hand_card(&mut state, "Hand Creature", vec![CardType::Creature]);
        // The source itself is on the battlefield, not in hand.
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[source_id], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn discard_payment_validation_rejects_empty_matching_hand() {
        let mut state = GameState::new(2);
        let card = activated_card(
            Cost::Discard {
                count: 1,
                filter: creature_object_filter(),
            },
            vec![],
        );
        let (_, source_id) = registered_source(&mut state, card);
        // No creature in hand: the payment-validation arm (defensive in the activate
        // flow, where selection validation runs first) fails closed on its own.
        assert_eq!(
            state.validate_cost_payment(
                &Cost::Discard {
                    count: 1,
                    filter: creature_object_filter(),
                },
                0,
                source_id,
            ),
            Err(EngineError::IllegalSelection)
        );
    }

    #[test]
    fn remove_counters_cost_decrements_plus_one_counters() {
        let card = activated_card(
            Cost::RemoveCounters {
                counter: CounterType::PlusOnePlusOne,
                amount: 1,
            },
            vec![],
        );
        let mut state = state_with_tokens(0);
        state.permanents.get_mut(&1).unwrap().plus_one_counters = 2;
        state.activate(&card, 0, 0, 1, &[], &[], None).unwrap();
        assert_eq!(state.permanents[&1].plus_one_counters, 1);
        assert_eq!(state.stack.len(), 1);
    }

    /// Baylen oracle audit critic fix (Jan 1, 2027): +1/+1 counters put on a registered source
    /// live on the shared game's object, so they survive the next `sync_zone_counts` (before,
    /// only the legacy permanent was incremented and the sync rebuilt it without them).
    #[test]
    fn plus_one_counters_on_a_registered_source_survive_the_sync() {
        let mut card = activated_card(Cost::PayLife(1), vec![]);
        card.abilities[0].effects = vec![Effect::AddCountersToSource {
            counter: CounterType::PlusOnePlusOne,
            amount: 3,
        }];
        let mut state = GameState::new(2);
        let (source, source_id) = registered_source(&mut state, card.clone());
        state
            .activate(&card, 0, 0, source_id, &[], &[], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        state.sync_zone_counts().unwrap();
        assert_eq!(state.permanents[&source_id].plus_one_counters, 3);
        assert_eq!(state.game.object(source).unwrap().counters["+1/+1"], 3);
        let sources = state.registered_sources();
        assert_eq!(
            state
                .characteristics_for(&sources, source_id)
                .unwrap()
                .power,
            4
        );
        // The +1/+1 remove-counters cost on a registered source also lands on the object.
        let mut remover = activated_card(
            Cost::RemoveCounters {
                counter: CounterType::PlusOnePlusOne,
                amount: 1,
            },
            vec![],
        );
        remover.name = "Test Counter Remover".into();
        let mut state = GameState::new(2);
        let (source, source_id) = registered_source(&mut state, remover.clone());
        state.game.add_counter(source, "+1/+1", 2).unwrap();
        state.sync_zone_counts().unwrap();
        state
            .activate(&remover, 0, 0, source_id, &[], &[], None)
            .unwrap();
        state.sync_zone_counts().unwrap();
        assert_eq!(state.permanents[&source_id].plus_one_counters, 1);
        assert_eq!(state.game.object(source).unwrap().counters["+1/+1"], 1);
    }

    #[test]
    fn remove_counters_cost_rejects_when_insufficient() {
        let card = activated_card(
            Cost::RemoveCounters {
                counter: CounterType::PlusOnePlusOne,
                amount: 2,
            },
            vec![],
        );
        let mut state = state_with_tokens(0);
        state.permanents.get_mut(&1).unwrap().plus_one_counters = 1;
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    fn wish_ring(entry_counters: u8) -> CardDefinition {
        CardDefinition {
            name: "Test Wish Ring".into(),
            mana_cost: vec![ManaSymbol::Generic(5)],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![
                crate::ir::Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry {
                        replacement: crate::ir::EntryReplacement::WithCounters {
                            counter: CounterType::Wish,
                            amount: entry_counters,
                        },
                    }],
                },
                crate::ir::Ability {
                    kind: AbilityKind::Activated,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::Composite(vec![
                        Cost::TapSource,
                        Cost::RemoveCounters {
                            counter: CounterType::Wish,
                            amount: 1,
                        },
                    ]),
                    targets: vec![],
                    effects: vec![Effect::AddCountersToSource {
                        counter: CounterType::Wish,
                        amount: 2,
                    }],
                },
            ],
            other_face: None,
        }
    }

    #[test]
    fn enters_with_wish_counters_and_pays_wish_removal_cost() {
        let card = wish_ring(3);
        let mut state = GameState::new(2);
        let (source, source_id) = registered_source(&mut state, card.clone());
        assert_eq!(state.counters_on(source, CounterType::Wish), Ok(3));
        // The cost removes exactly one wish counter before the ability is on the stack.
        state
            .activate(&card, 1, 0, source_id, &[], &[], None)
            .unwrap();
        assert_eq!(state.counters_on(source, CounterType::Wish), Ok(2));
        assert_eq!(state.stack.len(), 1);
        // Resolution adds wish counters to the registered source.
        state.resolve_top(None).unwrap();
        assert_eq!(state.counters_on(source, CounterType::Wish), Ok(4));
        assert!(
            state
                .events
                .contains(&Event::CountersAdded(source_id, CounterType::Wish, 2))
        );
        // A fresh object (CR 400.7) enters with exactly the printed counters again.
        state.game.move_card(source, game::Zone::Exile).unwrap();
        state.sync_zone_counts().unwrap();
        state
            .enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false)
            .unwrap();
        assert_eq!(state.counters_on(source, CounterType::Wish), Ok(3));
        assert!(!state.game.object(source).unwrap().tapped);
    }

    #[test]
    fn wish_removal_cost_is_illegal_without_enough_counters() {
        let card = wish_ring(1);
        let mut state = GameState::new(2);
        let (source, source_id) = registered_source(&mut state, card.clone());
        state
            .activate(&card, 1, 0, source_id, &[], &[], None)
            .unwrap();
        state.counter_top().unwrap();
        assert_eq!(state.counters_on(source, CounterType::Wish), Ok(0));
        assert!(
            !state
                .game
                .object(source)
                .unwrap()
                .counters
                .contains_key("wish")
        );
        state.game.object_mut(source).unwrap().tapped = false;
        state.sync_zone_counts().unwrap();
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 1, 0, source_id, &[], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn counter_prevention_on_entry_with_counters_fails_closed() {
        let mut state = GameState::new(2);
        state.modifiers.prevent_counters = true;
        let source = state
            .register_card(wish_ring(3), 0, game::Zone::Hand(game::PlayerId::new(0)))
            .unwrap();
        let before = state.clone();
        assert_eq!(
            state.enter_battlefield(source, 0, game::EntryChoice::FirstLegal, false),
            Err(EngineError::StaticEffectCannotResolve)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn wish_counter_removal_fails_closed_on_unregistered_source() {
        let card = activated_card(
            Cost::RemoveCounters {
                counter: CounterType::Wish,
                amount: 1,
            },
            vec![],
        );
        let mut state = state_with_tokens(0);
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[], None),
            Err(EngineError::UnsupportedCost)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn sacrifice_target_cost_removes_controlled_permanent() {
        let card = activated_card(
            Cost::SacrificeTarget {
                filter: controlled_creature_filter(),
            },
            vec![],
        );
        let mut state = state_with_tokens(2);
        state.activate(&card, 0, 0, 1, &[10], &[], None).unwrap();
        assert!(!state.permanents.contains_key(&10));
        assert!(state.permanents.contains_key(&1));
        assert!(state.permanents.contains_key(&11));
        assert_eq!(state.stack.len(), 1);
    }

    #[test]
    fn sacrifice_target_cost_rejects_opponents_permanent() {
        let card = activated_card(
            Cost::SacrificeTarget {
                filter: controlled_creature_filter(),
            },
            vec![],
        );
        let mut state = state_with_tokens(1);
        state.permanents.insert(11, Permanent::token(11, 1, 1));
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[11], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn sacrifice_target_cost_rejects_prohibited_sacrifice() {
        let card = activated_card(
            Cost::SacrificeTarget {
                filter: controlled_creature_filter(),
            },
            vec![],
        );
        let mut state = GameState::new(2);
        let (_, source_id) = registered_source(&mut state, card.clone());
        let victim = CardDefinition {
            name: "Victim".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power: 1,
            toughness: 1,
            abilities: vec![],
            other_face: None,
        };
        let (victim_card, victim_id) = registered_source(&mut state, victim);
        state.game.prohibited_sacrifices.insert(victim_card);
        let before = state.clone();
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[victim_id], &[], None),
            Err(EngineError::IllegalSelection)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn sacrifice_target_cost_can_sacrifice_the_source_itself() {
        let card = activated_card(
            Cost::SacrificeTarget {
                filter: controlled_creature_filter(),
            },
            vec![],
        );
        let mut state = GameState::new(2);
        let (source, source_id) = registered_source(&mut state, card.clone());
        state
            .activate(&card, 0, 0, source_id, &[source_id], &[], None)
            .unwrap();
        assert!(!state.permanents.contains_key(&source_id));
        assert_eq!(
            state.game.zone_of(source).unwrap(),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        assert_eq!(state.stack.len(), 1);
    }

    #[test]
    fn target_validation_rejects_wrong_count_and_duplicates() {
        let card = activated_card(Cost::TapSource, vec![creature_target_spec()]);
        let mut state = state_with_tokens(1);
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[], None),
            Err(EngineError::WrongSelectionCount)
        );
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[10, 10], None),
            Err(EngineError::DuplicateSelection)
        );
        let other = Permanent::token(11, 0, 0);
        state.permanents.insert(11, other);
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[10, 11], None),
            Err(EngineError::WrongSelectionCount)
        );
        assert!(state.stack.is_empty());
    }

    #[test]
    fn target_validation_rejects_shroud_hexproof_and_wrong_filter() {
        let card = activated_card(Cost::TapSource, vec![creature_target_spec()]);
        let mut shrouded = state_with_tokens(1);
        shrouded.permanents.get_mut(&10).unwrap().shroud = true;
        assert_eq!(
            shrouded.activate(&card, 0, 0, 1, &[], &[10], None),
            Err(EngineError::IllegalSelection)
        );
        let mut hexproof_foe = state_with_tokens(1);
        hexproof_foe.permanents.get_mut(&10).unwrap().hexproof = true;
        hexproof_foe.permanents.get_mut(&10).unwrap().controller = 1;
        assert_eq!(
            hexproof_foe.activate(&card, 0, 0, 1, &[], &[10], None),
            Err(EngineError::IllegalSelection)
        );
        // Hexproof controlled by the activator is a legal target.
        let mut hexproof_own = state_with_tokens(1);
        hexproof_own.permanents.get_mut(&10).unwrap().hexproof = true;
        hexproof_own
            .activate(&card, 0, 0, 1, &[], &[10], None)
            .unwrap();
        // An artifact is not a creature target.
        let mut artifact = state_with_tokens(1);
        artifact.permanents.get_mut(&10).unwrap().card_types = vec![CardType::Artifact];
        assert_eq!(
            artifact.activate(&card, 0, 0, 1, &[], &[10], None),
            Err(EngineError::IllegalSelection)
        );
    }

    #[test]
    fn target_validation_rejects_wrong_zone() {
        let card = activated_card(Cost::TapSource, vec![creature_target_spec()]);
        let mut state = GameState::new(2);
        let (_, source_id) = registered_source(&mut state, card.clone());
        let hand_creature = hand_card(&mut state, "Hand Creature", vec![CardType::Creature]);
        let hand_id = state.legacy_object_id(hand_creature).unwrap();
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[], &[hand_id], None),
            Err(EngineError::IllegalSelection)
        );
        // An unknown id is not a target at all.
        assert_eq!(
            state.activate(&card, 0, 0, source_id, &[], &[999_999], None),
            Err(EngineError::UnknownPermanent)
        );
    }

    #[test]
    fn targets_are_stored_on_the_stack_object() {
        let card = activated_card(Cost::TapSource, vec![creature_target_spec()]);
        let mut state = state_with_tokens(1);
        state.activate(&card, 0, 0, 1, &[], &[10], None).unwrap();
        assert_eq!(state.stack.len(), 1);
        assert_eq!(state.stack[0].targets, vec![10]);
        assert_eq!(state.stack[0].source_id, 1);
        assert_eq!(state.stack[0].controller, 0);
    }

    #[test]
    fn mana_ability_with_targets_is_rejected() {
        let card = CardDefinition {
            name: "Test Mana Permanent".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![crate::ir::Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![creature_target_spec()],
                effects: vec![Effect::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }],
            }],
            other_face: None,
        };
        let mut state = state_with_tokens(1);
        assert_eq!(
            state.activate(&card, 0, 0, 1, &[], &[10], None),
            Err(EngineError::MissingTarget)
        );
        assert!(!state.permanents[&1].tapped);
        assert!(state.stack.is_empty());
    }

    #[test]
    fn can_activate_validates_targets_without_paying_costs() {
        let card = activated_card(Cost::TapSource, vec![creature_target_spec()]);
        let state = state_with_tokens(1);
        assert_eq!(
            state.can_activate(&card, 0, 0, &[], &[]),
            Err(EngineError::WrongSelectionCount)
        );
        assert_eq!(state.can_activate(&card, 0, 0, &[], &[10]), Ok(()));
        assert!(!state.permanents[&1].tapped);
        assert!(state.stack.is_empty());
    }
}

/// Resolution of the activated-family effects on real registered card instances.
#[cfg(test)]
mod activated_resolution_tests {
    use super::*;
    use crate::ir::{Ability, EntryReplacement, SearchLibraryFilter};

    fn gp(player: PlayerId) -> game::PlayerId {
        game::PlayerId::new(player as u32)
    }

    fn definition(
        name: &str,
        card_types: Vec<CardType>,
        toughness: i32,
        abilities: Vec<Ability>,
    ) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: vec![ManaSymbol::Generic(3)],
            supertypes: vec![],
            card_types,
            subtypes: vec![],
            power: toughness,
            toughness,
            abilities,
            other_face: None,
        }
    }

    fn activated(cost: Cost, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost,
            targets,
            effects: vec![effect],
        }
    }

    fn static_keyword(keyword: Keyword) -> Ability {
        Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword { keyword }],
        }
    }

    fn target(zone: Zone, card_types: Vec<CardType>) -> TargetSpec {
        TargetSpec {
            zones: vec![zone],
            filter: ObjectFilter {
                controller: None,
                owner: None,
                card_types,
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

    fn search_filter(card_types: Vec<CardType>) -> SearchLibraryFilter {
        SearchLibraryFilter {
            card_types,
            subtypes_any: vec![],
            basic: None,
        }
    }

    fn voltaic_key() -> CardDefinition {
        definition(
            "Voltaic Key",
            vec![CardType::Artifact],
            0,
            vec![activated(
                Cost::Composite(vec![
                    Cost::TapSource,
                    Cost::Mana(vec![ManaSymbol::Generic(1)]),
                ]),
                vec![target(Zone::Battlefield, vec![CardType::Artifact])],
                Effect::UntapTarget,
            )],
        )
    }

    fn tap_source_card(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
        definition(
            name,
            vec![CardType::Artifact],
            0,
            vec![activated(Cost::TapSource, targets, effect)],
        )
    }

    fn onto_battlefield(
        state: &mut GameState,
        card: CardDefinition,
        owner: PlayerId,
    ) -> (CardInstanceId, ObjectId) {
        let card = state
            .register_card(card, owner, game::Zone::Hand(gp(owner)))
            .unwrap();
        state
            .enter_battlefield(card, owner, game::EntryChoice::FirstLegal, false)
            .unwrap();
        (card, state.registered_permanents[&card])
    }

    fn set_tapped(state: &mut GameState, card: CardInstanceId, tapped: bool) {
        state.game.set_tapped(card, tapped).unwrap();
        state.sync_zone_counts().unwrap();
    }

    fn give_colorless(state: &mut GameState, player: PlayerId, amount: u8) {
        state.players[player]
            .mana
            .insert(ColoredMana::Colorless, amount);
        state
            .game
            .player_mut(gp(player))
            .unwrap()
            .add_mana(game::Mana::Colorless, u32::from(amount))
            .unwrap();
    }

    fn id_of(state: &GameState, card: CardInstanceId) -> ObjectId {
        state.legacy_object_id(card).unwrap()
    }

    #[test]
    fn untap_target_pays_costs_first_and_untaps_only_the_captured_artifact() {
        let mut state = GameState::new(2);
        let key = voltaic_key();
        let (key_card, key_id) = onto_battlefield(&mut state, key.clone(), 0);
        let rock = definition("Rock", vec![CardType::Artifact], 0, vec![]);
        let (a, a_id) = onto_battlefield(&mut state, rock.clone(), 0);
        let (b, _) = onto_battlefield(&mut state, rock, 0);
        set_tapped(&mut state, a, true);
        set_tapped(&mut state, b, true);
        give_colorless(&mut state, 0, 1);
        state
            .activate(&key, 0, 0, key_id, &[], &[a_id], None)
            .unwrap();
        assert!(state.game.object(key_card).unwrap().tapped);
        assert!(state.players[0].mana.is_empty());
        assert_eq!(state.stack[0].target_specs, key.abilities[0].targets);
        state.resolve_top(None).unwrap();
        assert!(!state.game.object(a).unwrap().tapped);
        assert!(!state.permanents[&a_id].tapped);
        assert!(state.game.object(b).unwrap().tapped);
        assert!(state.events.contains(&Event::PermanentUntapped(a_id)));
        state.game.validate_invariants().unwrap();
    }

    #[test]
    fn untap_target_fizzles_when_the_target_changed_zones_even_if_it_returned() {
        let mut state = GameState::new(2);
        let key = voltaic_key();
        let (key_card, key_id) = onto_battlefield(&mut state, key.clone(), 0);
        let (a, a_id) = onto_battlefield(
            &mut state,
            definition("Rock", vec![CardType::Artifact], 0, vec![]),
            0,
        );
        set_tapped(&mut state, a, true);
        give_colorless(&mut state, 0, 1);
        state
            .activate(&key, 0, 0, key_id, &[], &[a_id], None)
            .unwrap();
        // The rock leaves and re-enters tapped: it is a new object (CR 400.7).
        state
            .game
            .move_card(a, game::Zone::Graveyard(gp(0)))
            .unwrap();
        state
            .enter_battlefield(a, 0, game::EntryChoice::FirstLegal, true)
            .unwrap();
        let new_id = id_of(&state, a);
        assert_ne!(new_id, a_id);
        state.resolve_top(None).unwrap();
        assert_eq!(state.events.last(), Some(&Event::AbilityFizzled));
        assert!(state.game.object(a).unwrap().tapped);
        // Costs stay paid.
        assert!(state.game.object(key_card).unwrap().tapped);
        assert!(state.players[0].mana.is_empty());
    }

    #[test]
    fn untap_target_obeys_stun_and_fails_closed_on_unregistered_permanents() {
        let mut state = GameState::new(2);
        let key = tap_source_card(
            "Untapper",
            vec![target(Zone::Battlefield, vec![CardType::Artifact])],
            Effect::UntapTarget,
        );
        let (_, key_id) = onto_battlefield(&mut state, key.clone(), 0);
        let (a, a_id) = onto_battlefield(
            &mut state,
            definition("Rock", vec![CardType::Artifact], 0, vec![]),
            0,
        );
        set_tapped(&mut state, a, true);
        state.game.add_counter(a, "stun", 1).unwrap();
        state
            .activate(&key, 0, 0, key_id, &[], &[a_id], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        // The untap is replaced by removing a stun counter (CR 122.1d).
        assert!(state.game.object(a).unwrap().tapped);
        assert!(!state.game.object(a).unwrap().counters.contains_key("stun"));
        assert!(!state.events.contains(&Event::PermanentUntapped(a_id)));

        let mut legacy = GameState::new(2);
        let (_, key_id) = onto_battlefield(&mut legacy, key.clone(), 0);
        let mut unregistered = Permanent::noncreature(77, 0, 0, CardType::Artifact, 1);
        unregistered.tapped = true;
        legacy.permanents.insert(77, unregistered);
        legacy
            .activate(&key, 0, 0, key_id, &[], &[77], None)
            .unwrap();
        let before = legacy.clone();
        assert_eq!(
            legacy.resolve_top(None),
            Err(EngineError::UnsupportedTarget)
        );
        assert_eq!(legacy, before);
    }

    #[test]
    fn gained_keyword_applies_to_the_target_until_cleanup_or_ability_loss() {
        let granter = tap_source_card(
            "Granter",
            vec![target(Zone::Battlefield, vec![CardType::Creature])],
            Effect::GainAbilityTarget {
                keyword: Keyword::Flying,
                duration: Duration::EndOfTurn,
            },
        );
        let bear = definition("Bear", vec![CardType::Creature], 2, vec![]);
        let flying = |state: &GameState, id| {
            state
                .characteristics_for(&state.registered_sources(), id)
                .unwrap()
                .flying
        };
        let mut state = GameState::new(2);
        let (_, granter_id) = onto_battlefield(&mut state, granter.clone(), 0);
        let (bear_card, bear_id) = onto_battlefield(&mut state, bear.clone(), 0);
        let (_, other_id) = onto_battlefield(&mut state, bear.clone(), 0);
        state
            .activate(&granter, 0, 0, granter_id, &[], &[bear_id], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        assert!(flying(&state, bear_id));
        assert!(!flying(&state, other_id));
        assert!(!flying(&state, granter_id));
        let mut removed = state.clone();
        removed.game.set_abilities_removed(bear_card, true).unwrap();
        assert!(!flying(&removed, bear_id));
        state.end_turn();
        assert!(!flying(&state, bear_id));

        // A target that left the battlefield is illegal: nothing is granted.
        let mut gone = GameState::new(2);
        let (_, granter_id) = onto_battlefield(&mut gone, granter.clone(), 0);
        let (bear_card, bear_id) = onto_battlefield(&mut gone, bear, 0);
        gone.activate(&granter, 0, 0, granter_id, &[], &[bear_id], None)
            .unwrap();
        gone.game
            .move_card(bear_card, game::Zone::Hand(gp(0)))
            .unwrap();
        gone.sync_zone_counts().unwrap();
        gone.resolve_top(None).unwrap();
        assert_eq!(gone.events.last(), Some(&Event::AbilityFizzled));
        assert!(
            gone.game
                .object(bear_card)
                .unwrap()
                .granted_keywords
                .is_empty()
        );
    }

    /// Bootleggers' Stash appends "{T}: Create a Treasure token" to each land its controller
    /// controls; the land's own abilities keep their indexes and still activate with the
    /// land's own definition.
    #[test]
    fn granted_land_ability_follows_own_abilities() {
        let stash = crate::generated::bootleggers_stash::definition().clone();
        let forest = crate::generated::forest::definition().clone();
        let mut state = GameState::new(2);
        let (forest_card, forest_id) = onto_battlefield(&mut state, forest.clone(), 0);
        let (other_forest, _) = onto_battlefield(&mut state, forest.clone(), 1);
        assert_eq!(state.effective_definition(forest_card).unwrap(), forest);
        onto_battlefield(&mut state, stash, 0);
        let effective = state.effective_definition(forest_card).unwrap();
        assert_eq!(effective.abilities.len(), forest.abilities.len() + 1);
        assert_eq!(
            effective.abilities[..forest.abilities.len()],
            forest.abilities[..]
        );
        assert!(crate::ir::is_land_treasure_ability(
            effective.abilities.last().unwrap()
        ));
        // The opponent's Forest gains nothing.
        assert_eq!(state.effective_definition(other_forest).unwrap(), forest);
        // Own mana ability: own definition and effective definition both activate it.
        state
            .clone()
            .activate(&forest, 0, 0, forest_id, &[], &[], None)
            .unwrap();
        state
            .clone()
            .activate(&effective, 0, 0, forest_id, &[], &[], None)
            .unwrap();
        // The granted ability needs the effective definition and uses the stack.
        assert!(
            state
                .clone()
                .activate(
                    &forest,
                    forest.abilities.len(),
                    0,
                    forest_id,
                    &[],
                    &[],
                    None
                )
                .is_err()
        );
        state
            .activate(
                &effective,
                forest.abilities.len(),
                0,
                forest_id,
                &[],
                &[],
                None,
            )
            .unwrap();
        assert_eq!(state.stack.len(), 1);
        state.resolve_top(None).unwrap();
        assert!(
            state
                .token_definitions
                .values()
                .any(|token| *token == crate::ir::TokenDefinition::treasure())
        );
    }

    /// Akroma's Memorial's protection from black and from red (CR 702.16): black or red
    /// sources can't target the protected creature (checked on activation and again on
    /// resolution), black or red creatures can't block it, and other colors are unaffected.
    #[test]
    fn granted_protection_stops_targeting_and_blocking_by_those_colors() {
        let memorial = crate::generated::akromas_memorial::definition().clone();
        let shooter = |name: &str, color: ManaSymbol| {
            let mut card = tap_source_card(
                name,
                vec![target(Zone::Battlefield, vec![CardType::Creature])],
                Effect::DealDamageToTarget { amount: 1 },
            );
            card.mana_cost = vec![color];
            card
        };
        let creature = |name: &str, color: ManaSymbol| {
            let mut card = definition(name, vec![CardType::Creature], 3, vec![]);
            card.mana_cost = vec![color];
            card
        };
        // Blockers have reach, so the granted flying is not why a block is illegal.
        let reach = |name: &str, color: ManaSymbol| {
            let mut card = definition(
                name,
                vec![CardType::Creature],
                3,
                vec![static_keyword(Keyword::Reach)],
            );
            card.mana_cost = vec![color];
            card
        };
        let mut state = GameState::new(2);
        let (bear, bear_id) = onto_battlefield(&mut state, creature("Bear", ManaSymbol::Green), 0);
        let (_, opposing_bear_id) =
            onto_battlefield(&mut state, creature("Opposing Bear", ManaSymbol::Green), 1);
        let black = shooter("Black Shooter", ManaSymbol::Black);
        let red = shooter("Red Shooter", ManaSymbol::Red);
        let blue = shooter("Blue Shooter", ManaSymbol::Blue);
        let (_, black_id) = onto_battlefield(&mut state, black.clone(), 1);
        let (_, red_id) = onto_battlefield(&mut state, red.clone(), 1);
        let (_, blue_id) = onto_battlefield(&mut state, blue.clone(), 1);
        let (_, zombie_id) = onto_battlefield(&mut state, reach("Zombie", ManaSymbol::Black), 1);
        let (_, goblin_id) = onto_battlefield(&mut state, reach("Goblin", ManaSymbol::Red), 1);
        let (_, elf_id) = onto_battlefield(&mut state, reach("Elf", ManaSymbol::Green), 1);
        let before = state.clone();
        let (memorial_card, _) = onto_battlefield(&mut state, memorial, 0);
        let sources = state.registered_sources();
        let protection = state.characteristics_for(&sources, bear_id).unwrap();
        assert_eq!(protection.protection_from, [Color::Black, Color::Red]);
        assert!(
            state
                .characteristics_for(&sources, opposing_bear_id)
                .unwrap()
                .protection_from
                .is_empty()
        );
        // Targeting: black and red sources can't target the protected Bear; blue can, and the
        // opponent's own unprotected creature stays targetable by every color.
        for (card, id) in [(&black, black_id), (&red, red_id)] {
            assert_eq!(
                state
                    .clone()
                    .activate(card, 0, 1, id, &[], &[bear_id], None),
                Err(EngineError::IllegalSelection),
                "{}",
                card.name
            );
            state
                .clone()
                .activate(card, 0, 1, id, &[], &[opposing_bear_id], None)
                .unwrap();
        }
        state
            .clone()
            .activate(&blue, 0, 1, blue_id, &[], &[bear_id], None)
            .unwrap();
        // Without the Memorial every color can target the Bear.
        before
            .clone()
            .activate(&black, 0, 1, black_id, &[], &[bear_id], None)
            .unwrap();
        // Rechecked on resolution: protection gained after targeting makes the target
        // illegal, so the ability does nothing.
        let mut late = before.clone();
        late.activate(&red, 0, 1, red_id, &[], &[bear_id], None)
            .unwrap();
        let (_, _) = onto_battlefield(
            &mut late,
            crate::generated::akromas_memorial::definition().clone(),
            0,
        );
        late.resolve_top(None).unwrap();
        assert_eq!(late.events.last(), Some(&Event::AbilityFizzled));
        assert_eq!(late.game.object(bear).unwrap().marked_damage, 0);
        // Blocking: black and red creatures can't block the protected Bear; green can, and
        // the protected Bear can still block a black attacker.
        assert!(!state.can_block(&sources, bear_id, zombie_id).unwrap());
        assert!(!state.can_block(&sources, bear_id, goblin_id).unwrap());
        assert!(state.can_block(&sources, bear_id, elf_id).unwrap());
        assert!(state.can_block(&sources, zombie_id, bear_id).unwrap());
        let before_sources = before.registered_sources();
        assert!(
            before
                .can_block(&before_sources, bear_id, zombie_id)
                .unwrap()
        );
        // The Memorial leaving ends the protection.
        state
            .game
            .move_card(memorial_card, game::Zone::Exile)
            .unwrap();
        state.sync_zone_counts().unwrap();
        let sources = state.registered_sources();
        assert!(state.can_block(&sources, bear_id, zombie_id).unwrap());
    }

    #[test]
    fn targeted_damage_marks_damage_and_applies_lethal_state_based_actions() {
        let shooter = tap_source_card(
            "Shooter",
            vec![target(
                Zone::Battlefield,
                vec![CardType::Creature, CardType::Planeswalker],
            )],
            Effect::DealDamageToTarget { amount: 2 },
        );
        let mut state = GameState::new(2);
        let (shooter_card, shooter_id) = onto_battlefield(&mut state, shooter.clone(), 0);
        let (ox, ox_id) = onto_battlefield(
            &mut state,
            definition("Ox", vec![CardType::Creature], 3, vec![]),
            1,
        );
        let (wall, wall_id) = onto_battlefield(
            &mut state,
            definition(
                "Wall",
                vec![CardType::Creature],
                1,
                vec![static_keyword(Keyword::Indestructible)],
            ),
            0,
        );
        state
            .activate(&shooter, 0, 0, shooter_id, &[], &[ox_id], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.object(ox).unwrap().marked_damage, 2);
        assert_eq!(state.game.zone_of(ox).unwrap(), game::Zone::Battlefield);
        assert!(state.events.contains(&Event::DamageDealt(ox_id, 2)));
        set_tapped(&mut state, shooter_card, false);
        state
            .activate(&shooter, 0, 0, shooter_id, &[], &[ox_id], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        // Lethal damage destroys it into its owner's graveyard; identity is preserved.
        assert_eq!(
            state.game.zone_of(ox).unwrap(),
            game::Zone::Graveyard(gp(1))
        );
        assert!(state.events.contains(&Event::PermanentDestroyed(ox_id)));
        assert!(!state.permanents.contains_key(&ox_id));
        // Indestructible survives lethal damage.
        set_tapped(&mut state, shooter_card, false);
        state
            .activate(&shooter, 0, 0, shooter_id, &[], &[wall_id], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.zone_of(wall).unwrap(), game::Zone::Battlefield);
        assert_eq!(state.game.object(wall).unwrap().marked_damage, 2);

        // Damage to a (noncreature) planeswalker removes loyalty instead of marking damage
        // (CR 120.3c); at 0 loyalty it is put into its owner's graveyard (CR 704.5i).
        let mut walker_state = GameState::new(2);
        let (shooter_card, shooter_id) = onto_battlefield(&mut walker_state, shooter.clone(), 0);
        let (walker, walker_id) = onto_battlefield(
            &mut walker_state,
            definition("Walker", vec![CardType::Planeswalker], 0, vec![]),
            1,
        );
        walker_state
            .game
            .object_mut(walker)
            .unwrap()
            .counters
            .insert("loyalty".to_owned(), 3);
        walker_state
            .activate(&shooter, 0, 0, shooter_id, &[], &[walker_id], None)
            .unwrap();
        walker_state.resolve_top(None).unwrap();
        let object = walker_state.game.object(walker).unwrap();
        assert_eq!(object.marked_damage, 0);
        assert_eq!(object.counters.get("loyalty"), Some(&1));
        assert!(
            walker_state
                .events
                .contains(&Event::PlaneswalkerDamaged(walker_id, 2))
        );
        set_tapped(&mut walker_state, shooter_card, false);
        walker_state
            .activate(&shooter, 0, 0, shooter_id, &[], &[walker_id], None)
            .unwrap();
        walker_state.resolve_top(None).unwrap();
        assert_eq!(
            walker_state.game.zone_of(walker).unwrap(),
            game::Zone::Graveyard(gp(1))
        );
    }

    #[test]
    fn graveyard_return_moves_the_same_card_to_its_owners_hand_or_fizzles() {
        let raiser = tap_source_card(
            "Raiser",
            vec![target(Zone::Graveyard, vec![CardType::Creature])],
            Effect::ReturnFromGraveyardToHandTarget,
        );
        let corpse = definition("Corpse", vec![CardType::Creature], 1, vec![]);
        for owner in [0, 1] {
            let mut state = GameState::new(2);
            let (_, raiser_id) = onto_battlefield(&mut state, raiser.clone(), 0);
            let card = state
                .register_card(corpse.clone(), owner, game::Zone::Graveyard(gp(owner)))
                .unwrap();
            let card_id = id_of(&state, card);
            state
                .activate(&raiser, 0, 0, raiser_id, &[], &[card_id], None)
                .unwrap();
            state.resolve_top(None).unwrap();
            assert_eq!(
                state.game.zone_of(card).unwrap(),
                game::Zone::Hand(gp(owner))
            );
            assert_eq!(state.game.card(card).unwrap().owner, gp(owner));
            assert_ne!(id_of(&state, card), card_id);
            assert!(state.events.contains(&Event::CardReturnedToHand(card)));
            assert_eq!(state.players[owner].hand_cards, 1);
        }
        let mut state = GameState::new(2);
        let (_, raiser_id) = onto_battlefield(&mut state, raiser.clone(), 0);
        let card = state
            .register_card(corpse, 0, game::Zone::Graveyard(gp(0)))
            .unwrap();
        let card_id = id_of(&state, card);
        state
            .activate(&raiser, 0, 0, raiser_id, &[], &[card_id], None)
            .unwrap();
        state.game.move_card(card, game::Zone::Exile).unwrap();
        state.resolve_top(None).unwrap();
        assert_eq!(state.events.last(), Some(&Event::AbilityFizzled));
        assert_eq!(state.game.zone_of(card).unwrap(), game::Zone::Exile);
    }

    fn nevinyrrals_disk() -> CardDefinition {
        definition(
            "Nevinyrral's Disk",
            vec![CardType::Artifact],
            0,
            vec![
                Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry {
                        replacement: EntryReplacement::AlwaysTapped,
                    }],
                },
                activated(
                    Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(1)]),
                        Cost::TapSource,
                    ]),
                    vec![],
                    Effect::DestroyAll {
                        filter: PermanentFilter {
                            controller: ControllerPredicate::Any,
                            token: false,
                            untapped: false,
                            card_types: vec![
                                CardType::Artifact,
                                CardType::Creature,
                                CardType::Enchantment,
                            ],
                            excluded_subtypes: vec![],
                            minimum_mana_value: None,
                        },
                        no_regen: false,
                    },
                ),
            ],
        )
    }

    #[test]
    fn destroy_all_is_simultaneous_filtered_and_respects_indestructible() {
        for source_leaves_first in [false, true] {
            let mut state = GameState::new(2);
            let disk = nevinyrrals_disk();
            let (disk_card, disk_id) = onto_battlefield(&mut state, disk.clone(), 0);
            // "Enters tapped" applies to the real entry.
            assert!(state.game.object(disk_card).unwrap().tapped);
            set_tapped(&mut state, disk_card, false);
            let (bear, _) = onto_battlefield(
                &mut state,
                definition("Bear", vec![CardType::Creature], 2, vec![]),
                0,
            );
            let (relic, _) = onto_battlefield(
                &mut state,
                definition("Relic", vec![CardType::Artifact], 0, vec![]),
                1,
            );
            let (aura, _) = onto_battlefield(
                &mut state,
                definition("Aura", vec![CardType::Enchantment], 0, vec![]),
                1,
            );
            let (land, _) = onto_battlefield(
                &mut state,
                definition("Land", vec![CardType::Land], 0, vec![]),
                0,
            );
            let (titan, _) = onto_battlefield(
                &mut state,
                definition(
                    "Titan",
                    vec![CardType::Creature],
                    5,
                    vec![static_keyword(Keyword::Indestructible)],
                ),
                0,
            );
            give_colorless(&mut state, 0, 1);
            state
                .activate(&disk, 1, 0, disk_id, &[], &[], None)
                .unwrap();
            if source_leaves_first {
                state.game.move_card(disk_card, game::Zone::Exile).unwrap();
                state.sync_zone_counts().unwrap();
            }
            state.resolve_top(None).unwrap();
            for (card, zone) in [
                (bear, game::Zone::Graveyard(gp(0))),
                (relic, game::Zone::Graveyard(gp(1))),
                (aura, game::Zone::Graveyard(gp(1))),
                (land, game::Zone::Battlefield),
                (titan, game::Zone::Battlefield),
            ] {
                assert_eq!(state.game.zone_of(card).unwrap(), zone);
            }
            let expected_disk = if source_leaves_first {
                game::Zone::Exile
            } else {
                game::Zone::Graveyard(gp(0))
            };
            assert_eq!(state.game.zone_of(disk_card).unwrap(), expected_disk);
            let destroyed = state
                .events
                .iter()
                .filter(|event| matches!(event, Event::PermanentDestroyed(_)))
                .count();
            assert_eq!(destroyed, if source_leaves_first { 3 } else { 4 });
            assert_eq!(state.permanents.len(), 2);
            state.game.validate_invariants().unwrap();
        }
        // An unregistered legacy permanent could carry unknown abilities: fail closed.
        let mut state = GameState::new(2);
        let disk = nevinyrrals_disk();
        let (disk_card, disk_id) = onto_battlefield(&mut state, disk.clone(), 0);
        set_tapped(&mut state, disk_card, false);
        give_colorless(&mut state, 0, 1);
        state
            .activate(&disk, 1, 0, disk_id, &[], &[], None)
            .unwrap();
        state.permanents.insert(77, Permanent::token(77, 1, 1));
        let before = state.clone();
        assert_eq!(state.resolve_top(None), Err(EngineError::UnsupportedTarget));
        assert_eq!(state, before);
    }

    fn amulet(optional: bool, tapped: bool, card_types: Vec<CardType>) -> CardDefinition {
        tap_source_card(
            "Amulet",
            vec![],
            Effect::PutFromHandOntoBattlefield {
                filter: search_filter(card_types),
                optional,
                tapped,
                maximum: Some(1),
            },
        )
    }

    fn hand(state: &mut GameState, name: &str, card_types: Vec<CardType>) -> CardInstanceId {
        state
            .register_card(
                definition(name, card_types, 4, vec![]),
                0,
                game::Zone::Hand(gp(0)),
            )
            .unwrap()
    }

    #[test]
    fn put_from_hand_moves_the_chosen_card_and_rejects_invalid_choices_atomically() {
        for tapped in [false, true] {
            let mut state = GameState::new(2);
            let source = amulet(true, tapped, vec![CardType::Creature]);
            let (_, source_id) = onto_battlefield(&mut state, source.clone(), 0);
            let first = hand(&mut state, "First", vec![CardType::Creature]);
            let chosen = hand(&mut state, "Chosen", vec![CardType::Creature]);
            let land = hand(&mut state, "Land", vec![CardType::Land]);
            state
                .activate(&source, 0, 0, source_id, &[], &[], None)
                .unwrap();
            for invalid in [vec![land], vec![first, chosen], vec![chosen, chosen]] {
                let before = state.clone();
                assert!(matches!(
                    state
                        .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(invalid)),
                    Err(EngineError::Game(game::GameError::InvalidEffectChoice(_)))
                ));
                assert_eq!(state, before);
            }
            state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![chosen]))
                .unwrap();
            assert_eq!(state.game.zone_of(chosen).unwrap(), game::Zone::Battlefield);
            assert_eq!(state.game.object(chosen).unwrap().controller, gp(0));
            assert_eq!(state.game.object(chosen).unwrap().tapped, tapped);
            assert!(state.game.object(chosen).unwrap().summoning_sick);
            assert_eq!(state.game.zone_of(first).unwrap(), game::Zone::Hand(gp(0)));
            assert!(
                state
                    .events
                    .contains(&Event::CardsPutOntoBattlefield(vec![chosen]))
            );
            assert!(state.registered_permanents.contains_key(&chosen));
            assert_eq!(state.players[0].hand_cards, 2);
        }
        // "You may": declining is legal; FirstLegal uses hand order.
        let mut state = GameState::new(2);
        let source = amulet(true, false, vec![CardType::Creature]);
        let (source_card, source_id) = onto_battlefield(&mut state, source.clone(), 0);
        let first = hand(&mut state, "First", vec![CardType::Creature]);
        state
            .activate(&source, 0, 0, source_id, &[], &[], None)
            .unwrap();
        state
            .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
            .unwrap();
        assert_eq!(state.game.zone_of(first).unwrap(), game::Zone::Hand(gp(0)));
        set_tapped(&mut state, source_card, false);
        state
            .activate(&source, 0, 0, source_id, &[], &[], None)
            .unwrap();
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.zone_of(first).unwrap(), game::Zone::Battlefield);

        // A mandatory put cannot be declined while a legal card exists, and instants or
        // sorceries are never eligible even under an unrestricted filter.
        let mut state = GameState::new(2);
        let source = amulet(false, false, vec![]);
        let (_, source_id) = onto_battlefield(&mut state, source.clone(), 0);
        let sorcery = hand(&mut state, "Sorcery", vec![CardType::Sorcery]);
        let relic = hand(&mut state, "Relic", vec![CardType::Artifact]);
        state
            .activate(&source, 0, 0, source_id, &[], &[], None)
            .unwrap();
        for invalid in [
            LibrarySearchChoice::Decline,
            LibrarySearchChoice::Select(vec![sorcery]),
        ] {
            let before = state.clone();
            assert!(state.resolve_top_with_search_choice(None, invalid).is_err());
            assert_eq!(state, before);
        }
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.zone_of(relic).unwrap(), game::Zone::Battlefield);
        assert_eq!(
            state.game.zone_of(sorcery).unwrap(),
            game::Zone::Hand(gp(0))
        );
    }

    #[test]
    fn search_to_hand_reveals_moves_identity_and_always_shuffles() {
        let tutor = |card_types| {
            tap_source_card(
                "Tutor",
                vec![],
                Effect::SearchLibraryPutInHand {
                    filter: search_filter(card_types),
                    reveal: true,
                },
            )
        };
        let setup = |source: &CardDefinition| {
            let mut state = GameState::new(2);
            let (_, source_id) = onto_battlefield(&mut state, source.clone(), 0);
            let mut library = Vec::new();
            for (name, kind) in [
                ("Creature", CardType::Creature),
                ("Land", CardType::Land),
                ("Relic", CardType::Artifact),
            ] {
                library.push(
                    state
                        .register_card(
                            definition(name, vec![kind], 1, vec![]),
                            0,
                            game::Zone::Library(gp(0)),
                        )
                        .unwrap(),
                );
            }
            state
                .activate(source, 0, 0, source_id, &[], &[], None)
                .unwrap();
            (state, library)
        };
        let creature_tutor = tutor(vec![CardType::Creature]);
        let (mut state, library) = setup(&creature_tutor);
        for invalid in [vec![library[1]], vec![library[0], library[2]]] {
            let before = state.clone();
            assert!(
                state
                    .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(invalid))
                    .is_err()
            );
            assert_eq!(state, before);
        }
        state
            .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![library[0]]))
            .unwrap();
        assert_eq!(
            state.game.zone_of(library[0]).unwrap(),
            game::Zone::Hand(gp(0))
        );
        assert_eq!(state.players[0].library_cards, 2);
        assert_eq!(
            state.events.last(),
            Some(&Event::LibrarySearchResolved {
                selected: vec![library[0]],
                revealed: vec![library[0]],
                shuffled: true,
            })
        );
        // A qualified search may fail to find, and still shuffles.
        let (mut state, library) = setup(&creature_tutor);
        state
            .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
            .unwrap();
        assert_eq!(
            state.game.zone_of(library[0]).unwrap(),
            game::Zone::Library(gp(0))
        );
        assert_eq!(
            state.events.last(),
            Some(&Event::LibrarySearchResolved {
                selected: vec![],
                revealed: vec![],
                shuffled: true,
            })
        );
        // An unqualified search of a nonempty library must find a card.
        let (mut state, _) = setup(&tutor(vec![]));
        let before = state.clone();
        assert!(
            state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
                .is_err()
        );
        assert_eq!(state, before);
    }

    #[test]
    fn targeted_effects_cannot_resolve_without_captured_targets() {
        let mut state = GameState::new(2);
        state.stack.push(StackObject {
            controller: 0,
            source_id: 1,
            effects: vec![Effect::UntapTarget],
            spell_card: None,
            targets: vec![],
            target_specs: vec![],
            intervening_if: None,
            source_colors: Vec::new(),
            x_value: None,
            reference: None,
            target_player: None,
            cant_be_countered: false,
        });
        assert_eq!(state.resolve_top(None), Err(EngineError::MissingTarget));
        state.stack[0].targets = vec![5];
        assert_eq!(state.resolve_top(None), Err(EngineError::MissingTarget));
        assert_eq!(state.stack.len(), 1);
    }

    /// Ghalta with a free mana cost, so the test interpreter can cast it.
    fn free_ghalta() -> CardDefinition {
        let mut card = crate::generated::ghalta_stampede_tyrant::definition().clone();
        card.mana_cost = vec![];
        card
    }

    #[test]
    fn etb_trigger_fires_on_spell_resolution_and_on_cards_it_puts() {
        let mut state = GameState::new(2);
        let ghalta = state
            .register_card(free_ghalta(), 0, game::Zone::Hand(gp(0)))
            .unwrap();
        // A nonlegendary creature with the same trigger restricted to artifacts.
        let mut herald = free_ghalta();
        herald.name = "Artifact Herald".into();
        herald.supertypes.clear();
        let Effect::PutFromHandOntoBattlefield { filter, .. } = &mut herald.abilities[1].effects[0]
        else {
            unreachable!()
        };
        filter.card_types = vec![CardType::Artifact];
        let herald = state
            .register_card(herald, 0, game::Zone::Hand(gp(0)))
            .unwrap();
        let relic = hand(&mut state, "Relic", vec![CardType::Artifact]);
        let land = hand(&mut state, "Land", vec![CardType::Land]);
        state.cast_permanent(ghalta, 0).unwrap();
        // The spell resolves; Ghalta's trigger goes on the stack.
        state.resolve_top(None).unwrap();
        assert_eq!(state.game.zone_of(ghalta).unwrap(), game::Zone::Battlefield);
        assert_eq!(state.stack.len(), 1);
        // An illegal choice changes nothing.
        let before = state.clone();
        assert!(matches!(
            state.resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![relic])),
            Err(EngineError::Game(game::GameError::InvalidEffectChoice(_)))
        ));
        assert_eq!(state, before);
        // Ghalta puts the Herald; the Herald's own trigger then puts the Relic.
        state
            .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![herald]))
            .unwrap();
        assert_eq!(state.game.zone_of(herald).unwrap(), game::Zone::Battlefield);
        assert_eq!(state.stack.len(), 1);
        state.resolve_top(None).unwrap();
        assert!(state.stack.is_empty());
        assert_eq!(state.game.zone_of(relic).unwrap(), game::Zone::Battlefield);
        assert_eq!(state.game.zone_of(land).unwrap(), game::Zone::Hand(gp(0)));
        for card in [ghalta, herald, relic] {
            assert!(!state.game.object(card).unwrap().tapped);
        }
        // A card registered directly on the battlefield did not enter: no trigger.
        let mut state = GameState::new(2);
        state
            .register_card(free_ghalta(), 0, game::Zone::Battlefield)
            .unwrap();
        state.begin_step(TriggerEvent::Upkeep).unwrap();
        state
            .begin_step(TriggerEvent::BeginningOfFirstMain)
            .unwrap();
        assert!(state.stack.is_empty());
    }

    /// CR 903.10a / 704.5u: combat damage from one commander accumulates per player; 21 or
    /// more makes that player lose at the next check, even above 0 life. A non-commander's
    /// combat damage does not count.
    #[test]
    fn twenty_one_commander_damage_loses_the_game() {
        let mut state = GameState::new(2);
        let commander = state
            .register_card_with_commander(free_ghalta(), 0, game::Zone::Battlefield, true)
            .unwrap();
        let mut other = free_ghalta();
        other.name = "Other Ghalta".into();
        let other = state
            .register_card(other, 0, game::Zone::Battlefield)
            .unwrap();
        let commander_id = state.legacy_object_id(commander).unwrap();
        let other_id = state.legacy_object_id(other).unwrap();
        state.deal_unblocked_combat_damage(other_id, 1).unwrap();
        state.deal_unblocked_combat_damage(commander_id, 1).unwrap();
        assert_eq!(state.commander_damage, vec![(1, commander, 12)]);
        assert_eq!(state.players[1].life, 40 - 24);
        assert!(state.check_player_losses().unwrap().is_empty());
        state.deal_unblocked_combat_damage(commander_id, 1).unwrap();
        assert_eq!(state.commander_damage, vec![(1, commander, 24)]);
        assert_eq!(state.players[1].life, 40 - 36);
        assert_eq!(state.check_player_losses().unwrap(), vec![1]);
        assert!(state.events.contains(&Event::PlayerLostGame(1)));
    }
}
