//! What the planner must answer when an effect resolves (`ChoiceKind`), per IR effect.
//!
//! The verified engine resolves every effect; some resolutions need the controller's answers
//! (a library search's card, an optional cost). `resolve_top` silently answers "first legal",
//! which would be a hidden policy, so the planner classifies every effect it may resolve:
//! effects with no choice resolve with `resolve_top`, effects with a choice the planner
//! answers resolve with the matching `resolve_top_with_*` call, and every other effect is
//! `Unsupported` and fails closed (the benchmark refuses the deck, or the game errors).
//! The match is exhaustive over a reviewed list; any new IR effect is unsupported until it is
//! reviewed here.

use crate::ir::{AffectedPlayer, Cost, Effect, EntryReplacement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ChoiceKind {
    /// Resolves without any answer from its controller.
    None,
    /// A library search (`SearchLibraryPut`, `SearchLibraryPutInHand`): the planner selects
    /// the cards (`super::search_choice`).
    Search,
    /// Commune with Dinosaurs' look-and-pick (`LookAtTopCardsPickToHandRestToBottom`): the
    /// planner picks among the looked-at cards (`super::look_pick_choice`).
    LookPick,
    /// A random discard after a tutor (Gamble, Reckless Handling): the planner gives its
    /// pick and a keyed random discard (`super::random`); only that exact spell shape.
    RandomDiscard,
    /// Finale of Devastation's library-and/or-graveyard search
    /// (`SearchLibraryOrGraveyardPutWithManaValueAtMostX`): the planner picks the creature at
    /// the announced X (`super::finale`); only the exact Finale shape.
    LibraryOrGraveyard,
    /// Discover N (`Effect::Discover`): cast the hit free or put it into the hand, and the
    /// bottom order of the rest (`super::discover`).
    Discover,
    /// Scry 1 (`Effect::Scry`): keep the top card or put it on the bottom
    /// (`super::choices`).
    Scry,
    /// Sylvan Library's draw-two-then-pay-or-put-back (`super::choices`).
    SylvanLibrary,
    /// Cosmic Cube's look-and-cast-free (`LookAtTopMayCastFreeByGreatestAttackingPower`):
    /// the planner's pick and a keyed random bottom order (`super::cube`).
    CubeLook,
    /// Rings of Brighthearth's "you may pay {2}; if you do, copy that ability": pay or not
    /// (`super::rings`).
    RingsCopy,
    /// Tibalt's Trickery's counter-mill-exile-cast (`super::trickery`); only the flip of the
    /// planner's own fodder spell.
    Trickery,
    /// Etali, Primal Conqueror's exile-and-cast (`super::Planner::etali_cast`).
    Etali,
    /// Needs an answer the planner does not give yet; fails closed.
    Unsupported,
}

/// The choice an effect needs as it resolves (spell, activated or triggered ability).
pub(super) fn resolution_choice(effect: &Effect) -> ChoiceKind {
    match effect {
        Effect::AddMana { .. }
        | Effect::AddManaCommanderIdentity { .. }
        | Effect::AddRestrictedMana { .. }
        | Effect::AddManaForEachControlledPermanent { .. }
        | Effect::AddCountersToSource { .. }
        // A keyword for the source itself (Baylen's pump: trample), no answer (P44).
        | Effect::GrantKeywordToSource { .. }
        | Effect::AdditionalLandPlays { .. }
        | Effect::ChangeLife { .. }
        | Effect::DrawCards { .. }
        | Effect::PlayerDrawsCards { .. }
        | Effect::CreateToken { .. }
        // X is the announced X the engine keeps on the stack object (`cast_x_values` for an
        // enters trigger); X token makers are cast by `super::xtokens` only.
        | Effect::CreateTokensByX { .. }
        | Effect::CreateTokensEqualToSourcePower { .. }
        | Effect::UntapSource
        // Targeted effects whose target is chosen on activation (Voltaic Key, Trading Post);
        // every other targeted ability is refused by coverage before it gets here.
        | Effect::UntapTarget
        // Hanweir Battlements' haste, target chosen on activation (P33).
        | Effect::GainAbilityTarget { .. }
        // Equip, target chosen on activation (P35).
        | Effect::AttachSourceEquipmentToTarget
        | Effect::ReturnFromGraveyardToHandTarget
        | Effect::BoostControlledCreaturesUntilEndOfTurn { .. }
        | Effect::BoostControlledCreaturesByXUntilEndOfTurn
        | Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. }
        | Effect::UntapAllControlledCreatures
        // Recorded on the turn; `Planner::own_turn` plays the pair (P32).
        | Effect::AdditionalCombatAndMainPhase
        // A Saga chapter's gained ability (Urza's Saga, P34).
        | Effect::SourceGainsAbility { .. }
        | Effect::PutPlusOneCounterOnEnteredPermanent
        // Aura mana (Wild Growth, Utopia Sprawl): the engine adds it inside the enchanted
        // land's mana activation (`resolve_enchanted_tapped_for_mana`), so the mana probe
        // (`mana::options`) already sees it; it never waits on the stack.
        | Effect::AddManaToEnchantedPermanentController { .. }
        // An Aura spell attaching to the target chosen on cast (`Planner::aura_land_target`);
        // coverage admits only the two Aura ramp cards (`coverage::is_aura_ramp`).
        | Effect::AttachToTarget
        | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
        // Slice 15 (shortcut audit P27): reviewed against the engine, no controller answer.
        // Second Harvest copies every controlled token; Craterhoof's X and the affected set
        // are fixed on resolution; Hare Apparent counts the other same-named creatures;
        // offspring copies the source; Raise the Past returns every qualifying creature
        // card (an entering creature that needs an entry choice fails closed in the engine);
        // Vaultborn Tyrant's and Enduring Vitality's dies triggers return or copy the card
        // itself; The One Ring's protection and burden upkeep loss.
        // Bonehoard Dracosaur's upkeep exile (P29): the exiled cards and the tokens follow
        // from the library; playing them is the cast and land policies' choice.
        | Effect::ExileTopMayPlayThisTurnCreateTokensByKind { .. }
        // Jeska's Will's exile mode (P29): playing the cards is the cast and land policies'.
        | Effect::ExileTopMayPlayThisTurn { .. }
        | Effect::CreateTokenCopyOfEachControlledToken
        | Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn
        | Effect::CreateTokensPerOtherControlledCreatureNamed { .. }
        | Effect::CreateOneOneTokenCopyOfSource
        | Effect::ReturnCreatureCardsFromGraveyardToBattlefield { .. }
        | Effect::CreateArtifactTokenCopyOfSource
        | Effect::ReturnDiedSourceAsEnchantment
        | Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn
        | Effect::ControllerLosesLifePerSourceCounter { .. }
        | Effect::DrawCardsPerSourceCounter { .. }
        // Mystic Forge's exile of the top card (P31).
        | Effect::ExileTopCardsOfLibrary { .. }
        | Effect::WinGame
        // Slice 34 (Baylen), reviewed against the engine: the trigger's target is chosen as
        // it goes on the stack (the standing ranking, P48); Harvestrite Host's draw counts
        // its own resolutions; a Class level-up and its level trigger; Warren Warleader's
        // modes (tokens enter tapped and attacking, the boosted set is fixed on resolution);
        // For the Common Good's effects, resolved together with its X and the target chosen
        // on cast (P53).
        | Effect::BoostTarget { .. }
        | Effect::DrawCardsIfAbilityResolvedTimesThisTurn { .. }
        | Effect::CreateTokenCopyOfTarget
        | Effect::GainClassLevel { .. }
        | Effect::CreateTokensTappedAndAttacking { .. }
        | Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn { .. }
        | Effect::CreateXTokenCopiesOfTarget
        | Effect::ControlledTokensGainIndestructibleUntilYourNextTurn
        | Effect::GainLifePerControlledToken => ChoiceKind::None,
        // Damage to a fixed player (controller, each opponent, the active player); a target
        // player would need a choice.
        Effect::DealDamage { player, .. } if *player != AffectedPlayer::TargetPlayer => {
            ChoiceKind::None
        }
        Effect::LookAtTopCardsPickToHandRestToBottom { .. } => ChoiceKind::LookPick,
        Effect::Discover { .. } => ChoiceKind::Discover,
        Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. } => ChoiceKind::CubeLook,
        Effect::CounterTargetSpellMillRandomExileUntilMayCastFree => ChoiceKind::Trickery,
        Effect::EachPlayerExilesUntilNonlandYouMayCastFree => ChoiceKind::Etali,
        Effect::DoIfCostPaid { cost: Cost::Mana(_), effect }
            if **effect == Effect::CopyTriggeringAbility =>
        {
            ChoiceKind::RingsCopy
        }
        Effect::Scry { amount: 1 } => ChoiceKind::Scry,
        Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards => ChoiceKind::SylvanLibrary,
        Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { .. }
        | Effect::SearchLibraryPutWithManaValueAtMostX { .. } => ChoiceKind::LibraryOrGraveyard,
        // "If X is N or more" around effects that need no answer (Finale's pump).
        Effect::IfXAtLeast { effects, .. }
            if effects
                .iter()
                .all(|inner| resolution_choice(inner) == ChoiceKind::None) =>
        {
            ChoiceKind::None
        }
        Effect::DiscardAtRandom | Effect::DiscardAtRandomIfArtifactDamageEachOpponent { .. } => {
            ChoiceKind::RandomDiscard
        }
        Effect::SearchLibraryPut { .. }
        | Effect::SearchLibraryPutInHand { .. }
        | Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { .. }
        | Effect::SearchLibraryPutArtifactWithManaCost { .. }
        // Mole Module's mill-then-put (P40): the planner picks among the milled cards.
        | Effect::MillThenMayPutPermanentFromMilled { .. } => ChoiceKind::Search,
        // "You may put any number of <filter> cards from your hand onto the battlefield"
        // (Ghalta, Stampede Tyrant; P28): the planner puts every eligible card
        // (`Planner::search_choice`). A bounded put (Quicksilver Amulet) is answered only by
        // its policy activation (`forced_search`).
        Effect::PutFromHandOntoBattlefield {
            optional: true,
            maximum: None,
            ..
        } => ChoiceKind::Search,
        // Claim Jumper's "then if <condition>, repeat this process once" (slice 41): its
        // answer is a second pick for the search before it, given only when the engine asks
        // (`Planner::resolve_repeated_search`). Anywhere else the engine refuses it.
        Effect::RepeatPreviousSearchIf { .. } => ChoiceKind::None,
        _ => ChoiceKind::Unsupported,
    }
}

/// Whether a self-entry replacement's choice is one the planner answers (`EntryChoice`):
/// "enters tapped unless you pay N life" (pay or not), "enters tapped unless <condition>"
/// (no choice), "enters tapped" and "enters with counters" (no choice). An optional discard
/// fails closed.
pub(super) fn entry_replacement_supported(replacement: &EntryReplacement) -> bool {
    matches!(
        replacement,
        EntryReplacement::TappedUnlessPaysLife { .. }
            | EntryReplacement::TappedUnless { .. }
            | EntryReplacement::AlwaysTapped
            | EntryReplacement::WithCounters { .. }
    )
}
