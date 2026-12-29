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

use crate::ir::{AffectedPlayer, Effect, EntryReplacement};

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
        | Effect::ReturnFromGraveyardToHandTarget
        | Effect::BoostControlledCreaturesUntilEndOfTurn { .. }
        | Effect::BoostControlledCreaturesByXUntilEndOfTurn
        | Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. }
        | Effect::UntapAllControlledCreatures
        | Effect::PutPlusOneCounterOnEnteredPermanent
        // Aura mana (Wild Growth, Utopia Sprawl): the engine adds it inside the enchanted
        // land's mana activation (`resolve_enchanted_tapped_for_mana`), so the mana probe
        // (`mana::options`) already sees it; it never waits on the stack.
        | Effect::AddManaToEnchantedPermanentController { .. }
        // An Aura spell attaching to the target chosen on cast (`Planner::aura_land_target`);
        // coverage admits only the two Aura ramp cards (`coverage::is_aura_ramp`).
        | Effect::AttachToTarget
        | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
        | Effect::WinGame => ChoiceKind::None,
        // Damage to a fixed player (controller, each opponent, the active player); a target
        // player would need a choice.
        Effect::DealDamage { player, .. } if *player != AffectedPlayer::TargetPlayer => {
            ChoiceKind::None
        }
        Effect::LookAtTopCardsPickToHandRestToBottom { .. } => ChoiceKind::LookPick,
        Effect::Discover { .. } => ChoiceKind::Discover,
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
        | Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { .. } => ChoiceKind::Search,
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
