use std::collections::{BTreeMap, BTreeSet};

use crate::game::{self, CardInstanceId, LibrarySearchChoice};
use serde::{Deserialize, Serialize};

use crate::ir::{
    AbilityKind, CardDefinition, CardType, Condition, ControllerPredicate, Cost, CounterType,
    Duration, Effect, Keyword, ManaSymbol, ObjectFilter, PermanentFilter, Subtype, TargetSpec,
    TriggerEvent, TurnCondition, Zone,
};

pub type PlayerId = usize;
pub type ObjectId = u32;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerState {
    pub library_cards: usize,
    pub hand_cards: usize,
    pub mana: BTreeMap<ColoredMana, u8>,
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
            commander_colors: Vec::new(),
            attempted_empty_draw: false,
            life: 40,
        }
    }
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
            ManaSymbol::Generic(_) => Err(EngineError::InvalidManaChoice),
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
    pub flying: bool,
    pub reach: bool,
    pub trample: bool,
    pub combat_damage_draw: u8,
}

impl PermanentCharacteristics {
    fn add_keyword(&mut self, keyword: Keyword) {
        match keyword {
            Keyword::Flying => self.flying = true,
            Keyword::Reach => self.reach = true,
            Keyword::Haste => self.haste = true,
            Keyword::FirstStrike => self.first_strike = true,
            Keyword::Indestructible => self.indestructible = true,
            Keyword::Trample => self.trample = true,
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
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
    LibrarySearchResolved {
        selected: Vec<CardInstanceId>,
        revealed: Vec<CardInstanceId>,
        shuffled: bool,
    },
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
}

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
        }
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

    pub fn enter_battlefield(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        choice: game::EntryChoice,
        tapped: bool,
    ) -> Result<game::EntryResult, EngineError> {
        if controller >= self.players.len() {
            return Err(EngineError::UnknownPlayer);
        }
        let mut next = self.clone();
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
        *self = next;
        Ok(result)
    }

    pub fn play_land(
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
        next.game
            .player_mut(player)
            .map_err(EngineError::Game)?
            .life = next.players[controller].life;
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
        *self = next;
        Ok(result)
    }

    pub fn perform_untap_step(&mut self) -> Result<Vec<CardInstanceId>, EngineError> {
        if !self.stack.is_empty() {
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "noncard stack is not empty at untap".into(),
            )));
        }
        let mut next = self.clone();
        let untapped = next
            .game
            .perform_untap_step(&next.definitions)
            .map_err(EngineError::Game)?;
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
        if self.game.zone_of(card).map_err(EngineError::Game)?
            != game::Zone::Hand(game::PlayerId::new(controller as u32))
        {
            return Err(EngineError::IllegalSelection);
        }
        // This test interpreter only casts free permanents, including reduced costs.
        let cost = self
            .game
            .casting_cost(
                card,
                game::PlayerId::new(controller as u32),
                &self.definitions,
                choice,
            )
            .map_err(EngineError::Game)?;
        if cost.additional_generic != 0
            || cost
                .symbols
                .iter()
                .any(|symbol| *symbol != ManaSymbol::Generic(0))
        {
            return Err(EngineError::UnsupportedCost);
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
        });
        self.events.push(Event::SpellPutOnStack(card, controller));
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
        if abilities.iter().any(|ability| !ability.targets.is_empty()) {
            return Err(EngineError::MissingTarget);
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
        });
        self.events.push(Event::SpellPutOnStack(spell, controller));
        self.sync_zone_counts()?;
        Ok(())
    }

    fn sync_zone_counts(&mut self) -> Result<(), EngineError> {
        for (index, player) in self.players.iter_mut().enumerate() {
            let id = game::PlayerId::new(index as u32);
            player.library_cards = self.game.cards_in(game::Zone::Library(id)).len();
            player.hand_cards = self.game.cards_in(game::Zone::Hand(id)).len();
        }
        for (id, definition) in &self.definitions {
            if self.game.zone_of(*id) != Ok(game::Zone::Battlefield) {
                if let Some(old_id) = self.registered_permanents.remove(id) {
                    self.permanents.remove(&old_id);
                }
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
        Ok(())
    }

    /// The legacy `ObjectId` of a registered card's current object, in any zone. Battlefield
    /// permanents use the same id in `permanents`; cards in other zones (hand, graveyard,
    /// library) are addressed by the same scheme for discard selections and targets.
    fn legacy_object_id(&self, card: CardInstanceId) -> Result<ObjectId, EngineError> {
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
        self.definitions
            .keys()
            .copied()
            .find(|card| self.legacy_object_id(*card) == Ok(id))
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
        permanent.power = definition.power;
        permanent.toughness = definition.toughness;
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
        Ok(matches_object_filter(&view, activating_player, filter)
            && filter.basic.is_none_or(|basic| {
                definition.supertypes.contains(&crate::ir::Supertype::Basic) == basic
            }))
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
    fn validate_targets(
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
            if permanent.shroud || (permanent.hexproof && permanent.controller != controller) {
                return Err(EngineError::IllegalSelection);
            }
            let registered = self
                .registered_permanents
                .iter()
                .find_map(|(card, object)| (*object == id).then_some(*card));
            let matches = match registered {
                Some(card) => self.card_matches_object_filter(card, controller, &spec.filter)?,
                // Unregistered legacy permanents carry no supertypes: fail closed on `basic`.
                None => {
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

    pub fn can_activate(
        &self,
        card: &CardDefinition,
        ability_index: usize,
        controller: PlayerId,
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
        if self.modifiers.source_abilities_removed {
            return Err(EngineError::AbilitiesRemoved);
        }
        if self.modifiers.named_activated_abilities_prohibited && ability.kind != AbilityKind::Mana
        {
            return Err(EngineError::ActivatedAbilityProhibited);
        }
        if let Some(condition) = &ability.activation_condition
            && !self.activation_condition_matches(condition, controller, None)?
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
            | Cost::RemoveCounters { .. } => {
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
        }
        Ok(())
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
        self.can_activate(card, ability_index, controller, selected, targets)?;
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
            if object.controller != game::PlayerId::new(controller as u32)
                || self.definitions.get(&registered) != Some(card)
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
        let source = &self.permanents[&source_id];
        if cost_taps_source(&ability.cost)
            && source.summoning_sick
            && self
                .permanent_characteristics(card, source_id, source_id)?
                .card_types
                .contains(&CardType::Creature)
            && !self
                .permanent_characteristics(card, source_id, source_id)?
                .haste
        {
            return Err(EngineError::IllegalSelection);
        }
        self.validate_mana_choice(controller, &ability.effects, mana_choice)?;
        self.validate_cost_payment(&ability.cost, controller, source_id)?;
        let resources_before = self.players.clone();
        self.pay_cost(&ability.cost, controller, source_id, selected)?;

        if ability.kind == AbilityKind::Mana {
            self.apply_effects(controller, source_id, &ability.effects, mana_choice)?;
            if cost_taps_source(&ability.cost) {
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
            });
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
        if cost_taps_source(&ability.cost) {
            self.queue_source_triggers(card, TriggerEvent::PermanentTapped, controller, source_id)?;
        }
        self.sync_registered_activation(source_id, &resources_before)?;
        if !self.definitions.is_empty() {
            self.sync_zone_counts()?;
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

    fn validate_cost_payment(
        &self,
        cost: &Cost,
        controller: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), EngineError> {
        match cost {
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
            Cost::TapPermanents { .. } => {}
            Cost::None => return Err(EngineError::StaticAbility),
            Cost::Mana(symbols) => {
                self.mana_payment_plan(controller, symbols)?;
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
                    // The engine has no Wish counter storage yet (`AddCountersToSource` with
                    // Wish cannot resolve either), so a Wish removal cost fails closed.
                    CounterType::Wish => return Err(EngineError::UnsupportedCost),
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

    /// Plan paying `symbols` from the controller's pool, or `CannotPayMana`.
    fn mana_payment_plan(
        &self,
        controller: PlayerId,
        symbols: &[ManaSymbol],
    ) -> Result<Vec<(ColoredMana, u8)>, EngineError> {
        let pool = &self
            .players
            .get(controller)
            .ok_or(EngineError::UnknownPlayer)?
            .mana;
        plan_mana_payment(pool, symbols).ok_or(EngineError::CannotPayMana)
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
        let plan = self.mana_payment_plan(controller, &cost_mana_symbols(cost))?;
        let pool = &mut self.players[controller].mana;
        for (color, amount) in plan {
            let available = pool.get_mut(&color).ok_or(EngineError::CannotPayMana)?;
            *available = available
                .checked_sub(amount)
                .ok_or(EngineError::CannotPayMana)?;
            if *available == 0 {
                pool.remove(&color);
            }
        }
        self.pay_non_mana_cost(cost, controller, source_id, selected)
    }

    fn pay_non_mana_cost(
        &mut self,
        cost: &Cost,
        controller: PlayerId,
        source_id: ObjectId,
        selected: &[ObjectId],
    ) -> Result<(), EngineError> {
        match cost {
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
                    self.permanents
                        .get_mut(id)
                        .ok_or(EngineError::UnknownPermanent)?
                        .tapped = true;
                    self.events.push(Event::PermanentTapped(*id));
                }
            }
            Cost::None => return Err(EngineError::StaticAbility),
            // Paid up front by `pay_cost`.
            Cost::Mana(_) => {}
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
                    CounterType::Wish => return Err(EngineError::UnsupportedCost),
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
            if let Some(condition) = &trigger.condition
                && !self.activation_condition_matches(condition, controller, Some(source_id))?
            {
                continue;
            }
            self.stack.push(StackObject {
                controller,
                source_id,
                effects: ability.effects.clone(),
                spell_card: None,
                targets: Vec::new(),
            });
            self.events.push(Event::AbilityPutOnStack(ability_index));
        }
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
            Condition::ControlsCreatureWithPowerAtLeast(power) => {
                Ok(self.permanents.values().any(|permanent| {
                    permanent.controller == controller
                        && permanent.card_types.contains(&CardType::Creature)
                        && permanent.power >= i32::from(*power)
                }))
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
            Condition::SourceOnBattlefield
            | Condition::Threshold { .. }
            | Condition::ManaValueAtLeast(_)
            | Condition::XAtLeast(_) => Err(EngineError::UnsupportedCondition),
        }
    }

    pub fn counter_top(&mut self) -> Result<(), EngineError> {
        let object = self.stack.pop().ok_or(EngineError::EmptyStack)?;
        self.finish_spell(object.spell_card)?;
        self.events.push(Event::AbilityCountered);
        Ok(())
    }

    pub fn resolve_top(&mut self, mana_choice: Option<ColoredMana>) -> Result<(), EngineError> {
        self.resolve_top_with_search_choice(mana_choice, LibrarySearchChoice::FirstLegal)
    }

    pub fn resolve_top_with_search_choice(
        &mut self,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(mana_choice, search_choice, game::EntryChoice::FirstLegal)
    }

    pub fn resolve_top_with_entry_choice(
        &mut self,
        choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        self.resolve_top_with_choices(None, LibrarySearchChoice::FirstLegal, choice)
    }

    fn resolve_top_with_choices(
        &mut self,
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
        entry_choice: game::EntryChoice,
    ) -> Result<(), EngineError> {
        let object = self.stack.last().cloned().ok_or(EngineError::EmptyStack)?;
        let mut next = self.clone();
        next.stack.pop();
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
                next.enter_battlefield(spell, object.controller, entry_choice, false)?;
            }
        } else {
            next.apply_effects_with_search_choice(
                object.controller,
                object.source_id,
                &object.effects,
                mana_choice,
                search_choice,
            )?;
        }
        next.finish_spell(object.spell_card)?;
        *self = next;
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
        self.turn += 1;
        self.active_player = if self.definitions.is_empty() {
            (self.active_player + 1) % self.players.len()
        } else {
            self.game.turn.active_player.get() as usize
        };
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
            flying: false,
            reach: false,
            trample: permanent.trample_until_turn == Some(self.turn),
            combat_damage_draw: 0,
        };
        for (source_id, card) in sources {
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
                    if let Effect::StaticSourceKeyword { keyword } = effect {
                        if *source_id == permanent_id {
                            result.add_keyword(*keyword);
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
                    result.power = *power;
                    result.toughness = *toughness;
                    for keyword in keywords {
                        result.add_keyword(*keyword);
                    }
                    result.combat_damage_draw = *combat_damage_draw;
                }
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
        Ok(attacker.controller != blocker.controller
            && !blocker.tapped
            && attacking.card_types.contains(&CardType::Creature)
            && blocking.card_types.contains(&CardType::Creature)
            && (!attacking.flying || blocking.flying || blocking.reach))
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

    fn apply_effects_with_search_choice(
        &mut self,
        controller: PlayerId,
        source_id: ObjectId,
        effects: &[Effect],
        mana_choice: Option<ColoredMana>,
        search_choice: LibrarySearchChoice,
    ) -> Result<(), EngineError> {
        for effect in effects {
            match effect {
                Effect::SearchLibraryPut { .. } => {
                    if self.definitions.is_empty()
                        && self.players.iter().any(|player| player.library_cards > 0)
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
                        .resolve_library_search(
                            game::PlayerId::new(controller as u32),
                            effect,
                            &self.definitions,
                            search_choice.clone(),
                        )
                        .map_err(EngineError::Game)?;
                    self.players[controller].life =
                        self.game.player(player_id).map_err(EngineError::Game)?.life;
                    self.sync_zone_counts()?;
                    self.events.push(Event::LibrarySearchResolved {
                        selected: result.selected,
                        revealed: result.revealed,
                        shuffled: result.shuffled,
                    });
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
                Effect::ChangeLife { player, amount } => {
                    self.for_each_affected_player(controller, *player, |state| {
                        state.life += i32::from(*amount);
                    })?;
                }
                Effect::DealDamage { player, amount } => {
                    self.for_each_affected_player(controller, *player, |state| {
                        state.life -= i32::from(*amount);
                    })?;
                }
                Effect::DrawCards { amount } => {
                    for _ in 0..*amount {
                        let player = &mut self.players[controller];
                        if self.modifiers.replace_draw {
                            self.events.push(Event::DrawReplaced(controller));
                        } else if player.library_cards == 0 {
                            player.attempted_empty_draw = true;
                            self.events
                                .push(Event::EmptyLibraryDrawAttempted(controller));
                        } else {
                            if !self.definitions.is_empty() {
                                self.game
                                    .draw_card(game::PlayerId::new(controller as u32))
                                    .map_err(EngineError::Game)?;
                            }
                            player.library_cards -= 1;
                            player.hand_cards += 1;
                            self.events.push(Event::CardDrawn(controller));
                        }
                    }
                }
                Effect::AddCountersToSource { counter, amount } => {
                    let Some(source) = self.permanents.get_mut(&source_id) else {
                        continue;
                    };
                    if self.modifiers.prevent_counters {
                        self.events
                            .push(Event::CountersPrevented(source_id, *counter, *amount));
                    } else {
                        match counter {
                            CounterType::PlusOnePlusOne => {
                                source.plus_one_counters += amount;
                            }
                            // TODO(step 3): CounterType::Wish counters on permanents.
                            CounterType::Wish => {
                                return Err(EngineError::StaticEffectCannotResolve);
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
                    if let Some(source) = self.permanents.get_mut(&source_id) {
                        source.tapped = false;
                    }
                }
                Effect::SelfEntry { .. }
                | Effect::StaticSourceKeyword { .. }
                | Effect::AdditionalLandPlays { .. }
                | Effect::ReduceSpellGenericCost { .. }
                | Effect::UntapDuringUntapStep { .. }
                | Effect::DoesNotUntapDuringControllersUntapStep
                | Effect::AnimatePermanents { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
                // TODO(step 3): resolve the SimpleActivatedAbility-family effects.
                Effect::UntapTarget
                | Effect::DestroyAll { .. }
                | Effect::PutFromHandOntoBattlefield { .. }
                | Effect::SearchLibraryPutInHand { .. }
                | Effect::GainAbilityTarget { .. }
                | Effect::ReturnFromGraveyardToHandTarget
                | Effect::DealDamageToTarget { .. }
                // TODO(triggered family): resolve DoIfCostPaid once the pay/decline
                // choice is threaded through resolution.
                | Effect::DoIfCostPaid { .. } => {
                    return Err(EngineError::StaticEffectCannotResolve);
                }
            }
        }
        Ok(())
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
    fn validate_mana_choice(
        &self,
        controller: PlayerId,
        effects: &[Effect],
        mana_choice: Option<ColoredMana>,
    ) -> Result<(), EngineError> {
        for effect in effects {
            match effect {
                Effect::AddManaAnyColor { .. } => match mana_choice {
                    None => return Err(EngineError::MissingManaChoice),
                    Some(ColoredMana::Colorless) => return Err(EngineError::InvalidManaChoice),
                    Some(_) => {}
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

fn cost_taps_source(cost: &Cost) -> bool {
    matches!(cost, Cost::TapSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_taps_source))
}

fn cost_sacrifices_source(cost: &Cost) -> bool {
    matches!(cost, Cost::SacrificeSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_sacrifices_source))
}

/// Costs whose payment consumes the `selected` list.
fn cost_uses_selection(cost: &Cost) -> bool {
    match cost {
        Cost::TapPermanents { .. } | Cost::Discard { .. } | Cost::SacrificeTarget { .. } => true,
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

/// Deterministic mana payment shared by validation and payment: colored (and `{C}`) symbols
/// are paid with exactly that mana first, then generic symbols with whatever remains in the
/// fixed order White, Blue, Black, Red, Green, Colorless. Returns the amount spent per
/// color (in that order, zero amounts omitted), or `None` if the pool cannot pay.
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
    for symbol in symbols {
        match symbol {
            ManaSymbol::Generic(amount) => generic = generic.checked_add(u32::from(*amount))?,
            colored => {
                let color = ColoredMana::try_from(*colored).ok()?;
                let available = remaining.get_mut(&color)?;
                *available = available.checked_sub(1)?;
                let paid = spent.entry(color).or_default();
                *paid = paid.checked_add(1)?;
            }
        }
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

    #[test]
    fn wish_counter_removal_fails_closed() {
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
