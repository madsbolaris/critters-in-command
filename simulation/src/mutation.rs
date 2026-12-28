use crate::ir::TurnCondition;
use crate::ir::{
    AbilityKind, CardDefinition, CardType, Cost, CounterType, Duration, Effect, Keyword,
    ManaSymbol, Subtype, Supertype, TriggerEvent,
};

#[derive(Clone, Debug)]
pub struct SemanticMutation {
    pub description: &'static str,
    pub requires_behavioral_kill: bool,
    pub card: CardDefinition,
}

pub fn baylen_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    structural(&mut mutations, card, "remove legendary", |card| {
        card.supertypes.retain(|item| *item != Supertype::Legendary);
    });
    structural(&mut mutations, card, "remove Rabbit subtype", |card| {
        card.subtypes.retain(|item| *item != Subtype::Rabbit);
    });
    structural(&mut mutations, card, "remove Warrior subtype", |card| {
        card.subtypes.retain(|item| *item != Subtype::Warrior);
    });
    structural(&mut mutations, card, "change power", |card| card.power += 1);
    structural(&mut mutations, card, "change toughness", |card| {
        card.toughness += 1
    });
    structural(&mut mutations, card, "change mana cost", |card| {
        card.mana_cost.push(ManaSymbol::Generic(1));
    });
    for (index, description) in [
        (0, "change mana token count"),
        (1, "change draw token count"),
        (2, "change pump token count"),
    ] {
        behavioral(&mut mutations, card, description, move |card| {
            let crate::ir::Cost::TapPermanents { count, .. } = &mut card.abilities[index].cost
            else {
                unreachable!("Baylen abilities have tap costs");
            };
            *count += 1;
        });
    }
    extend_baylen_mutations(&mut mutations, card);
    mutations
}

pub fn bello_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    structural(&mut mutations, card, "remove legendary", |card| {
        card.supertypes.retain(|item| *item != Supertype::Legendary);
    });
    structural(&mut mutations, card, "remove Raccoon subtype", |card| {
        card.subtypes.retain(|item| *item != Subtype::Raccoon);
    });
    structural(&mut mutations, card, "remove Bard subtype", |card| {
        card.subtypes.retain(|item| *item != Subtype::Bard);
    });
    structural(&mut mutations, card, "change printed power", |card| {
        card.power += 1
    });
    structural(&mut mutations, card, "change printed toughness", |card| {
        card.toughness += 1
    });
    structural(&mut mutations, card, "change mana cost", |card| {
        card.mana_cost.push(ManaSymbol::Generic(1));
    });
    behavioral(&mut mutations, card, "raise mana value threshold", |card| {
        animation_mut(card).minimum_mana_value = Some(5);
    });
    behavioral(&mut mutations, card, "exclude artifacts", |card| {
        animation_mut(card)
            .card_types
            .retain(|item| *item != CardType::Artifact);
    });
    behavioral(&mut mutations, card, "allow Equipment", |card| {
        animation_mut(card)
            .excluded_subtypes
            .retain(|item| *item != Subtype::Equipment);
    });
    behavioral(&mut mutations, card, "allow Auras", |card| {
        animation_mut(card)
            .excluded_subtypes
            .retain(|item| *item != Subtype::Aura);
    });
    behavioral(&mut mutations, card, "change animated power", |card| {
        *animation_effect_mut(card).2 = 5;
    });
    behavioral(&mut mutations, card, "change animated toughness", |card| {
        *animation_effect_mut(card).3 = 5;
    });
    behavioral(&mut mutations, card, "remove indestructible", |card| {
        animation_effect_mut(card)
            .5
            .retain(|item| *item != Keyword::Indestructible);
    });
    behavioral(&mut mutations, card, "remove haste", |card| {
        animation_effect_mut(card)
            .5
            .retain(|item| *item != Keyword::Haste);
    });
    behavioral(&mut mutations, card, "change combat draw amount", |card| {
        *animation_effect_mut(card).6 = 2;
    });
    mutations
}

pub fn mana_permanent_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    structural(&mut mutations, card, "change mana cost", |card| {
        card.mana_cost.push(ManaSymbol::Generic(1));
    });
    for ability_index in 0..card.abilities.len() {
        if card.abilities[ability_index].kind == AbilityKind::Mana {
            behavioral(
                &mut mutations,
                card,
                "mana ability incorrectly uses the stack",
                move |card| card.abilities[ability_index].kind = AbilityKind::Activated,
            );
        }
    }
    for ability_index in 0..card.abilities.len() {
        if card.abilities[ability_index].cost == Cost::TapSource {
            behavioral(
                &mut mutations,
                card,
                "replace tap-symbol cost with life payment",
                move |card| {
                    card.abilities[ability_index].cost = Cost::PayLife(1);
                },
            );
        }
        if card.abilities[ability_index].activation_condition.is_some() {
            behavioral(
                &mut mutations,
                card,
                "remove activation condition",
                move |card| card.abilities[ability_index].activation_condition = None,
            );
        }
        if let Cost::Composite(costs) = &card.abilities[ability_index].cost {
            for cost_index in 0..costs.len() {
                behavioral(
                    &mut mutations,
                    card,
                    "remove composite cost component",
                    move |card| {
                        let Cost::Composite(costs) = &mut card.abilities[ability_index].cost else {
                            unreachable!("mutation source has a composite cost");
                        };
                        costs.remove(cost_index);
                    },
                );
            }
        }
        if card.abilities[ability_index].trigger.is_some() {
            behavioral(
                &mut mutations,
                card,
                "change triggered event",
                move |card| {
                    card.abilities[ability_index]
                        .trigger
                        .as_mut()
                        .expect("mutation source has a trigger")
                        .event = TriggerEvent::AbilityActivated;
                },
            );
        }
        for effect_index in 0..card.abilities[ability_index].effects.len() {
            match card.abilities[ability_index].effects[effect_index] {
                Effect::StaticSourceKeyword { keyword } => {
                    behavioral(
                        &mut mutations,
                        card,
                        "remove intrinsic source keyword",
                        move |card| {
                            card.abilities[ability_index].effects.remove(effect_index);
                        },
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "change intrinsic source keyword",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::StaticSourceKeyword {
                                    keyword: if keyword == Keyword::Flying {
                                        Keyword::Reach
                                    } else {
                                        Keyword::Flying
                                    },
                                };
                        },
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "make intrinsic keyword activated",
                        move |card| {
                            card.abilities[ability_index].kind = AbilityKind::Activated;
                        },
                    );
                }
                Effect::AddManaAnyColor { .. } => behavioral(
                    &mut mutations,
                    card,
                    "change any-color mana amount",
                    move |card| {
                        card.abilities[ability_index].effects[effect_index] =
                            Effect::AddManaAnyColor { amount: 2 };
                    },
                ),
                Effect::AddMana { mana, amount } => {
                    behavioral(
                        &mut mutations,
                        card,
                        "change fixed mana amount",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] = Effect::AddMana {
                                mana,
                                amount: if amount == u8::MAX {
                                    amount - 1
                                } else {
                                    amount + 1
                                },
                            };
                        },
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "change fixed mana color",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] = Effect::AddMana {
                                mana: if mana == crate::ir::ManaSymbol::Green {
                                    crate::ir::ManaSymbol::Red
                                } else {
                                    crate::ir::ManaSymbol::Green
                                },
                                amount,
                            };
                        },
                    );
                }
                Effect::AddManaChoice {
                    ref choices,
                    amount,
                } if choices.len() > 1 => {
                    let mut choices = choices.clone();
                    choices.pop();
                    behavioral(
                        &mut mutations,
                        card,
                        "remove restricted mana choice",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::AddManaChoice { choices, amount };
                        },
                    );
                }
                Effect::AddManaCommanderIdentity { .. } => behavioral(
                    &mut mutations,
                    card,
                    "replace commander identity with unrestricted mana",
                    move |card| {
                        card.abilities[ability_index].effects[effect_index] =
                            Effect::AddManaAnyColor { amount: 1 };
                    },
                ),
                Effect::ChangeLife { player, amount } => behavioral(
                    &mut mutations,
                    card,
                    "change life rider amount",
                    move |card| {
                        card.abilities[ability_index].effects[effect_index] = Effect::ChangeLife {
                            player,
                            amount: amount + 1,
                        };
                    },
                ),
                Effect::DealDamage { player, amount } => behavioral(
                    &mut mutations,
                    card,
                    "change damage rider amount",
                    move |card| {
                        card.abilities[ability_index].effects[effect_index] = Effect::DealDamage {
                            player,
                            amount: amount + 1,
                        };
                    },
                ),
                _ => {}
            }
        }
    }
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            if matches!(effect, Effect::UntapDuringUntapStep { .. }) {
                behavioral(
                    &mut mutations,
                    card,
                    "untap only during your own turn",
                    move |card| {
                        if let Effect::UntapDuringUntapStep { condition, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *condition = crate::ir::TurnCondition::YourTurn;
                        }
                    },
                );
                // Seedborn Muse untaps every permanent type (no filter); Unwinding Clock only
                // artifacts.
                let unfiltered = matches!(
                    effect,
                    Effect::UntapDuringUntapStep { card_types, .. } if card_types.is_empty()
                );
                let edits = if unfiltered {
                    [
                        (vec![CardType::Artifact], "untap only artifacts"),
                        (vec![CardType::Creature], "untap only creatures"),
                    ]
                } else {
                    [
                        (
                            vec![CardType::Creature],
                            "untap creatures instead of artifacts",
                        ),
                        (vec![], "untap all permanent types"),
                    ]
                };
                for (types, description) in edits {
                    behavioral(&mut mutations, card, description, move |card| {
                        if let Effect::UntapDuringUntapStep { card_types, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *card_types = types;
                        }
                    });
                }
                for (predicate, description) in [
                    (
                        crate::ir::ControllerPredicate::Opponent,
                        "untap opponent controlled artifacts",
                    ),
                    (
                        crate::ir::ControllerPredicate::Any,
                        "untap every controllers artifacts",
                    ),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        if let Effect::UntapDuringUntapStep { controller, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *controller = predicate;
                        }
                    });
                }
                behavioral(
                    &mut mutations,
                    card,
                    "remove other untap permission",
                    move |card| {
                        card.abilities.remove(ability_index);
                    },
                );
                behavioral(
                    &mut mutations,
                    card,
                    "make untap permission an activation",
                    move |card| {
                        card.abilities[ability_index].kind = AbilityKind::Activated;
                        card.abilities[ability_index].cost = Cost::TapSource;
                    },
                );
            }
            if let Effect::ReduceSpellGenericCost {
                amount,
                card_types,
                optional,
            } = effect
            {
                let changed_amount = if *amount < u8::MAX {
                    amount + 1
                } else {
                    amount - 1
                };
                for (value, description) in [
                    (0, "remove generic cost reduction"),
                    (changed_amount, "change generic spell cost reduction"),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        if let Effect::ReduceSpellGenericCost { amount, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *amount = value;
                        }
                    });
                }
                let changed_types = if card_types.is_empty() {
                    vec![CardType::Artifact]
                } else {
                    vec![]
                };
                behavioral(
                    &mut mutations,
                    card,
                    "change cost reduction spell filter",
                    move |card| {
                        if let Effect::ReduceSpellGenericCost { card_types, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *card_types = changed_types;
                        }
                    },
                );
                let changed_optional = !optional;
                behavioral(
                    &mut mutations,
                    card,
                    "change optional cost reduction semantics",
                    move |card| {
                        if let Effect::ReduceSpellGenericCost { optional, .. } =
                            &mut card.abilities[ability_index].effects[effect_index]
                        {
                            *optional = changed_optional;
                        }
                    },
                );
                behavioral(
                    &mut mutations,
                    card,
                    "make cost reduction an activation",
                    move |card| {
                        card.abilities[ability_index].kind = AbilityKind::Activated;
                        card.abilities[ability_index].cost = Cost::TapSource;
                    },
                );
            }
            if matches!(effect, Effect::AdditionalLandPlays { .. }) {
                for (amount, description) in [
                    (0, "deny additional land allowance"),
                    (2, "overgrant additional land allowance"),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        card.abilities[ability_index].effects[effect_index] =
                            Effect::AdditionalLandPlays { amount };
                    });
                }
                behavioral(
                    &mut mutations,
                    card,
                    "remove additional land source",
                    move |card| {
                        card.abilities.remove(ability_index);
                    },
                );
                behavioral(
                    &mut mutations,
                    card,
                    "make land permission an activation",
                    move |card| {
                        card.abilities[ability_index].kind = AbilityKind::Activated;
                        card.abilities[ability_index].cost = Cost::TapSource;
                    },
                );
            }
        }
    }
    mutations.extend(library_search_mutations(card));
    mutations.extend(self_entry_mutations(card));
    mutations.extend(activated_effect_mutations(card));
    mutations.extend(triggered_step_mutations(card));
    mutations.extend(uprising_mutations(card));
    mutations.extend(land_grant_mutations(card));
    mutations.extend(metalcraft_mutations(card));
    mutations.extend(costed_mutations(card));
    mutations.extend(etb_draw_mutations(card));
    mutations.extend(spell_mutations(card));
    mutations.extend(x_spell_mutations(card));
    mutations.extend(token_spell_mutations(card));
    mutations.extend(utility_spell_mutations(card));
    mutations.extend(phase_channel_aura_mutations(card));
    mutations.extend(land_trigger_overload_mutations(card));
    mutations.extend(vehicle_historic_mutations(card));
    mutations.extend(cube_rings_mutations(card));
    mutations.extend(lands_family_mutations(card));
    mutations.extend(upkeep_draw_mutations(card));
    mutations.extend(alt_cost_modal_mutations(card));
    mutations.extend(random_spells_mutations(card));
    mutations.extend(portal_key_forge_mutations(card));
    mutations.extend(halo_fountain_mutations(card));
    mutations.extend(flail_fanatic_vaultborn_mutations(card));
    mutations.extend(two_faced_mutations(card));
    mutations.extend(ring_carnosaur_mutations(card));
    mutations.extend(hanweir_mutations(card));
    mutations.extend(etali_saga_mutations(card));
    mutations.extend(planeswalker_mutations(card));
    mutations.extend(xcost_mutations(card));
    mutations.extend(entry_statics_mutations(card));
    mutations.extend(cda_power_toughness_mutations(card));
    mutations.extend(cabaretti_charm_mutations(card));
    mutations.extend(pawpatch_formation_mutations(card));
    mutations.extend(crop_rotation_mutations(card));
    mutations.extend(claim_jumper_mutations(card));
    mutations.extend(aura_shards_mutations(card));
    mutations.extend(harvestrite_host_mutations(card));
    mutations.extend(pollen_shield_hare_mutations(card));
    mutations.extend(jacked_rabbit_mutations(card));
    mutations.extend(valley_questcaller_mutations(card));
    mutations.extend(second_harvest_mutations(card));
    mutations.extend(enduring_vitality_mutations(card));
    mutations.extend(the_great_henge_mutations(card));
    mutations.extend(jetmir_mutations(card));
    mutations.extend(warren_warleader_mutations(card));
    mutations.extend(caretakers_talent_mutations(card));
    mutations.extend(clever_concealment_mutations(card));
    mutations.extend(for_the_common_good_mutations(card));
    mutations.extend(skullclamp_mutations(card));
    mutations.extend(sylvan_library_mutations(card));
    mutations.extend(etb_creature_tokens_mutations(card));
    mutations.extend(conditional_mana_mutations(card));
    mutations
}

/// Mutations of a creature whose only ability is a plain ETB creature-token trigger
/// (`ir::is_etb_tokens_creature_card`, Head of the Homestead), each behavioral one killed by
/// the `etb_draw` family's `etb-tokens` cases: the token count, its power, toughness, color,
/// or subtype changed, the trigger moved to dying, or the effect dropped. A hybrid `{G/W}`
/// read as a single color is structural (mana costs are exercised by the payment tests and
/// the live suite).
pub fn etb_creature_tokens_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_etb_tokens_creature_card(card) {
        return mutations;
    }
    fn token(card: &mut CardDefinition) -> (&mut crate::ir::TokenDefinition, &mut u8) {
        match &mut card.abilities[0].effects[0] {
            Effect::CreateToken { token, amount } => (token, amount),
            _ => unreachable!("validated ETB token trigger"),
        }
    }
    behavioral(&mut mutations, card, "one more token", |card| {
        *token(card).1 += 1
    });
    behavioral(&mut mutations, card, "one fewer token", |card| {
        *token(card).1 -= 1
    });
    behavioral(&mut mutations, card, "token power changed", |card| {
        token(card).0.power += 1;
    });
    behavioral(&mut mutations, card, "token toughness changed", |card| {
        token(card).0.toughness += 1;
    });
    behavioral(&mut mutations, card, "token color changed", |card| {
        token(card).0.colors = vec![crate::ir::Color::Green];
    });
    behavioral(&mut mutations, card, "token subtype dropped", |card| {
        token(card).0.subtypes.clear();
    });
    behavioral(&mut mutations, card, "triggers on dying instead", |card| {
        if let Some(trigger) = &mut card.abilities[0].trigger {
            trigger.event = crate::ir::TriggerEvent::Dies;
        }
    });
    behavioral(&mut mutations, card, "no tokens", |card| {
        card.abilities[0].effects.clear();
    });
    if card.mana_cost.contains(&ManaSymbol::HybridGreenWhite) {
        structural(&mut mutations, card, "hybrid read as green", |card| {
            for symbol in &mut card.mana_cost {
                if *symbol == ManaSymbol::HybridGreenWhite {
                    *symbol = ManaSymbol::Green;
                }
            }
        });
    }
    mutations
}

/// Behavioral mutations of Crop Rotation (`ir::is_crop_rotation_card`), each killed by the
/// `spells` family's Crop Rotation cases: the sacrifice cost dropped or its filter changed,
/// and the search's card type, tapped state, destination, or shuffle changed.
pub fn crop_rotation_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_crop_rotation_card(card) {
        return mutations;
    }
    fn search(card: &mut CardDefinition) -> &mut Effect {
        &mut card.abilities[0].effects[0]
    }
    behavioral(&mut mutations, card, "no additional cost", |card| {
        card.abilities[0].cost = Cost::None;
    });
    behavioral(
        &mut mutations,
        card,
        "sacrifice a creature instead",
        |card| {
            card.abilities[0].cost = Cost::SacrificeTarget {
                filter: crate::ir::PermanentFilter {
                    card_types: vec![CardType::Creature],
                    ..crate::ir::sacrifice_a_land_filter()
                },
            };
        },
    );
    behavioral(&mut mutations, card, "sacrifice any permanent", |card| {
        card.abilities[0].cost = Cost::SacrificeTarget {
            filter: crate::ir::PermanentFilter {
                card_types: vec![],
                ..crate::ir::sacrifice_a_land_filter()
            },
        };
    });
    // No "sacrifice anyone's land" mutation: a player can only sacrifice permanents they
    // control (CR 701.21a), so widening the filter's controller is unobservable.
    behavioral(&mut mutations, card, "fetched land enters tapped", |card| {
        if let Effect::SearchLibraryPut { tapped, .. } = search(card) {
            *tapped = true;
        }
    });
    behavioral(&mut mutations, card, "fetched land goes to hand", |card| {
        if let Effect::SearchLibraryPut { destination, .. } = search(card) {
            *destination = crate::ir::Zone::Hand;
        }
    });
    behavioral(&mut mutations, card, "searches for a creature", |card| {
        if let Effect::SearchLibraryPut { filter, .. } = search(card) {
            filter.card_types = vec![CardType::Creature];
        }
    });
    behavioral(&mut mutations, card, "no shuffle", |card| {
        if let Effect::SearchLibraryPut { shuffle, .. } = search(card) {
            *shuffle = false;
        }
    });
    behavioral(&mut mutations, card, "no search", |card| {
        card.abilities[0].effects.clear();
    });
    mutations
}

/// Behavioral mutations of Sylvan Library (`ir::is_sylvan_library_card`), each killed by the
/// `upkeep_draw` family's `sylvan-library-*` cases: the trigger's step and scope, and the
/// effect replaced by plain draws or nothing.
pub fn sylvan_library_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{TriggerEvent, TriggerScope};
    let mut mutations = Vec::new();
    if !crate::ir::is_sylvan_library_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "trigger fires in upkeep", |card| {
        if let Some(trigger) = &mut card.abilities[0].trigger {
            trigger.event = TriggerEvent::Upkeep;
        }
    });
    behavioral(
        &mut mutations,
        card,
        "trigger fires in each player's draw step",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.scope = TriggerScope::EachPlayer;
            }
        },
    );
    behavioral(&mut mutations, card, "draws two without choices", |card| {
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 2 }];
    });
    behavioral(&mut mutations, card, "draws one without choices", |card| {
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    behavioral(&mut mutations, card, "does nothing", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "no trigger", |card| {
        card.abilities.clear();
    });
    mutations
}

/// Behavioral mutations of Skullclamp (`ir::is_skullclamp_card`), each killed by the
/// `flail_fanatic_vaultborn` family's `skullclamp-*` cases: the boost's size and sign, the
/// dies trigger's event and draw count, and the equip cost.
pub fn skullclamp_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{ManaSymbol, TriggerEvent};
    let mut mutations = Vec::new();
    if !crate::ir::is_skullclamp_card(card) {
        return mutations;
    }
    let boost = |power, toughness| {
        move |card: &mut CardDefinition| {
            card.abilities[0].effects = vec![Effect::BoostEquippedCreature { power, toughness }];
        }
    };
    behavioral(&mut mutations, card, "boost is +1/+1", boost(1, 1));
    behavioral(&mut mutations, card, "boost is +0/-1", boost(0, -1));
    behavioral(&mut mutations, card, "boost is +1/+0", boost(1, 0));
    behavioral(&mut mutations, card, "boost is +2/-1", boost(2, -1));
    behavioral(&mut mutations, card, "no boost", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "dies draws one", |card| {
        card.abilities[1].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    behavioral(&mut mutations, card, "dies draws three", |card| {
        card.abilities[1].effects = vec![Effect::DrawCards { amount: 3 }];
    });
    behavioral(&mut mutations, card, "dies draws nothing", |card| {
        card.abilities[1].effects.clear();
    });
    behavioral(
        &mut mutations,
        card,
        "trigger is the source dying",
        |card| {
            if let Some(trigger) = &mut card.abilities[1].trigger {
                trigger.event = TriggerEvent::Dies;
            }
        },
    );
    behavioral(&mut mutations, card, "no dies trigger", |card| {
        card.abilities.remove(1);
    });
    behavioral(&mut mutations, card, "equip costs {2}", |card| {
        card.abilities[2].cost = Cost::Mana(vec![ManaSymbol::Generic(2)]);
    });
    behavioral(&mut mutations, card, "equip costs nothing", |card| {
        card.abilities[2].cost = Cost::Mana(vec![]);
    });
    behavioral(&mut mutations, card, "equip at instant speed", |card| {
        card.abilities[2].activation_condition = None;
    });
    behavioral(&mut mutations, card, "equip targets any creature", |card| {
        card.abilities[2].targets = vec![crate::ir::creature_permanent_target()];
    });
    mutations
}

/// Behavioral mutations of Valley Questcaller (`ir::is_valley_questcaller_card`), each killed
/// by the `statics` family's `valley-questcaller-*` cases: the trigger's event and the scry,
/// and the anthem's size and filter.
pub fn valley_questcaller_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::TriggerEvent;
    let mut mutations = Vec::new();
    if !crate::ir::is_valley_questcaller_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "scry is a draw", |card| {
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    behavioral(&mut mutations, card, "no scry", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(
        &mut mutations,
        card,
        "triggers per Rabbit (Harvestrite-style)",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.event = TriggerEvent::ThisOrAnotherControlledRabbitEnters;
            }
        },
    );
    behavioral(
        &mut mutations,
        card,
        "triggers on any creature you control",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.event = TriggerEvent::CreatureEntersUnderYourControl;
            }
        },
    );
    behavioral(&mut mutations, card, "anthem is +2/+2", |card| {
        card.abilities[1].effects = vec![Effect::BoostOtherControlledRabbitsBatsBirdsMice {
            power: 2,
            toughness: 2,
        }];
    });
    behavioral(&mut mutations, card, "anthem is +1/+0", |card| {
        card.abilities[1].effects = vec![Effect::BoostOtherControlledRabbitsBatsBirdsMice {
            power: 1,
            toughness: 0,
        }];
    });
    behavioral(
        &mut mutations,
        card,
        "anthem boosts every creature you control",
        |card| {
            card.abilities[1].effects = vec![Effect::BoostCreaturesYouControl {
                power: 1,
                toughness: 1,
            }];
        },
    );
    behavioral(&mut mutations, card, "anthem boosts only tokens", |card| {
        card.abilities[1].effects = vec![Effect::BoostCreatureTokensYouControl {
            power: 1,
            toughness: 1,
        }];
    });
    behavioral(&mut mutations, card, "no anthem", |card| {
        card.abilities.truncate(1);
    });
    mutations
}

/// Behavioral mutations of Clever Concealment (`ir::is_clever_concealment_card`), each killed by
/// the `statics` family's `clever-concealment-*` cases: the cost, convoke, the target count,
/// filter, and controller, and the phase-out effect.
pub fn clever_concealment_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_clever_concealment_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "costs {1}{W}{W}", |card| {
        card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::White, ManaSymbol::White];
    });
    behavioral(&mut mutations, card, "costs {3}{W}", |card| {
        card.mana_cost = vec![ManaSymbol::Generic(3), ManaSymbol::White];
    });
    behavioral(&mut mutations, card, "no convoke", |card| {
        card.abilities.remove(0);
    });
    behavioral(&mut mutations, card, "at most one target", |card| {
        card.abilities[1].targets[0].maximum = 1;
    });
    behavioral(&mut mutations, card, "at least one target", |card| {
        card.abilities[1].targets[0].minimum = 1;
    });
    behavioral(&mut mutations, card, "lands are legal targets", |card| {
        card.abilities[1].targets[0]
            .filter
            .excluded_card_types
            .clear();
    });
    behavioral(
        &mut mutations,
        card,
        "any controller's permanents",
        |card| {
            card.abilities[1].targets[0].filter.controller =
                Some(crate::ir::ControllerPredicate::Any);
        },
    );
    behavioral(&mut mutations, card, "no phase out", |card| {
        card.abilities[1].effects.clear();
    });
    behavioral(&mut mutations, card, "destroys instead", |card| {
        card.abilities[1].effects = vec![Effect::DestroyTarget];
    });
    mutations
}

/// Behavioral mutations of Caretaker's Talent (`ir::is_caretakers_talent_card`), each killed
/// by the `statics` family's `caretakers-talent-*` cases: the token-entry draw, the level-up
/// costs, conditions, and levels, the level-2 copy, and the level-3 token anthem.
pub fn caretakers_talent_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::Condition;
    let mut mutations = Vec::new();
    if !crate::ir::is_caretakers_talent_card(card) {
        return mutations;
    }
    let anthem = |level, power, toughness| Effect::BoostCreatureTokensYouControlAtClassLevel {
        level,
        power,
        toughness,
    };
    behavioral(&mut mutations, card, "token entry draws two", |card| {
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 2 }];
    });
    behavioral(&mut mutations, card, "no token entry draw", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "level 2 costs {1}", |card| {
        card.abilities[1].cost = Cost::Mana(vec![ManaSymbol::Generic(1)]);
    });
    behavioral(&mut mutations, card, "level 2 at instant speed", |card| {
        card.abilities[1].activation_condition = Some(Condition::ClassLevelIs(1));
    });
    behavioral(&mut mutations, card, "level 2 repeatable", |card| {
        card.abilities[1].activation_condition = Some(Condition::SorcerySpeed);
    });
    behavioral(&mut mutations, card, "level 2 skips to level 3", |card| {
        card.abilities[1].effects = vec![Effect::GainClassLevel { level: 3 }];
    });
    behavioral(&mut mutations, card, "no level 2 copy", |card| {
        card.abilities[2].effects.clear();
    });
    behavioral(&mut mutations, card, "copy at level 3", |card| {
        if let Some(trigger) = card.abilities[2].trigger.as_mut() {
            trigger.event = TriggerEvent::SourceBecomesClassLevel(3);
        }
    });
    behavioral(&mut mutations, card, "level 3 costs {2}{W}", |card| {
        card.abilities[3].cost = Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::White]);
    });
    behavioral(&mut mutations, card, "level 3 from level 1", |card| {
        card.abilities[3].activation_condition = Some(Condition::And(vec![
            Condition::SorcerySpeed,
            Condition::ClassLevelIs(1),
        ]));
    });
    behavioral(&mut mutations, card, "anthem at level 2", |card| {
        card.abilities[4].effects = vec![anthem(2, 2, 2)];
    });
    behavioral(&mut mutations, card, "anthem +1/+1", |card| {
        card.abilities[4].effects = vec![anthem(3, 1, 1)];
    });
    behavioral(&mut mutations, card, "anthem without a level", |card| {
        card.abilities[4].effects = vec![Effect::BoostCreatureTokensYouControl {
            power: 2,
            toughness: 2,
        }];
    });
    mutations
}

/// Behavioral mutations of Warren Warleader (`ir::is_warren_warleader_card`), each killed by the
/// `statics` family's `warren-warleader-*` cases: the offspring cost and condition, the token
/// copy, and the attack modes.
pub fn warren_warleader_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_warren_warleader_card(card) {
        return mutations;
    }
    let modes = |card: &mut CardDefinition| -> Vec<crate::ir::AbilityMode> {
        match &card.abilities[2].effects[0] {
            Effect::Modal { modes } => modes.clone(),
            _ => unreachable!(),
        }
    };
    behavioral(&mut mutations, card, "offspring {1}", |card| {
        card.abilities[0].effects = vec![Effect::OffspringCost {
            cost: vec![ManaSymbol::Generic(1)],
        }];
    });
    behavioral(&mut mutations, card, "offspring {3}", |card| {
        card.abilities[0].effects = vec![Effect::OffspringCost {
            cost: vec![ManaSymbol::Generic(3)],
        }];
    });
    behavioral(
        &mut mutations,
        card,
        "copy without offspring paid",
        |card| {
            if let Some(trigger) = card.abilities[1].trigger.as_mut() {
                trigger.condition = None;
            }
        },
    );
    behavioral(&mut mutations, card, "no offspring copy", |card| {
        card.abilities[1].effects.clear();
    });
    behavioral(&mut mutations, card, "offspring makes a Rabbit", |card| {
        card.abilities[1].effects = vec![Effect::CreateToken {
            token: crate::ir::TokenDefinition::rabbit(),
            amount: 1,
        }];
    });
    behavioral(&mut mutations, card, "modes swapped", |card| {
        let mut swapped = modes(card);
        swapped.reverse();
        card.abilities[2].effects = vec![Effect::Modal { modes: swapped }];
    });
    behavioral(&mut mutations, card, "rabbit not attacking", |card| {
        let mut changed = modes(card);
        changed[0].effects = vec![Effect::CreateToken {
            token: crate::ir::TokenDefinition::rabbit(),
            amount: 1,
        }];
        card.abilities[2].effects = vec![Effect::Modal { modes: changed }];
    });
    behavioral(&mut mutations, card, "two attacking rabbits", |card| {
        let mut changed = modes(card);
        changed[0].effects = vec![Effect::CreateTokensTappedAndAttacking {
            token: crate::ir::TokenDefinition::rabbit(),
            amount: 2,
        }];
        card.abilities[2].effects = vec![Effect::Modal { modes: changed }];
    });
    behavioral(&mut mutations, card, "boost +2/+2", |card| {
        let mut changed = modes(card);
        changed[1].effects = vec![Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn {
            power: 2,
            toughness: 2,
        }];
        card.abilities[2].effects = vec![Effect::Modal { modes: changed }];
    });
    behavioral(&mut mutations, card, "boost every creature", |card| {
        let mut changed = modes(card);
        changed[1].effects = vec![Effect::BoostControlledCreaturesUntilEndOfTurn {
            power: 1,
            toughness: 1,
        }];
        card.abilities[2].effects = vec![Effect::Modal { modes: changed }];
    });
    behavioral(&mut mutations, card, "no attack trigger", |card| {
        card.abilities.truncate(2);
    });
    mutations
}

/// Behavioral mutations of Jetmir, Nexus of Revels (`ir::is_jetmir_card`), each killed by the
/// `statics` family's `jetmir-*` cases: the tier size, the anthem removed, or replaced by a flat
/// +1/+0.
pub fn jetmir_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_jetmir_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "tiers of two creatures", |card| {
        card.abilities[0].effects = vec![Effect::TieredControlledCreatureAnthem { step: 2 }];
    });
    behavioral(&mut mutations, card, "tiers of four creatures", |card| {
        card.abilities[0].effects = vec![Effect::TieredControlledCreatureAnthem { step: 4 }];
    });
    behavioral(&mut mutations, card, "no anthem", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "flat +1/+0 anthem", |card| {
        card.abilities[0].effects = vec![Effect::BoostCreaturesYouControl {
            power: 1,
            toughness: 0,
        }];
    });
    mutations
}

/// Behavioral mutations of The Great Henge (`ir::is_the_great_henge_card`), each killed by the
/// `statics` family's `the-great-henge-*` cases: the cost reduction, the mana ability's mana and
/// life, and the enters trigger's filter and effects.
pub fn the_great_henge_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, ManaSymbol, TriggerEvent};
    let mut mutations = Vec::new();
    if !crate::ir::is_the_great_henge_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "no cost reduction", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(
        &mut mutations,
        card,
        "mana ability adds one green",
        |card| {
            card.abilities[1].effects[0] = Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            };
        },
    );
    behavioral(
        &mut mutations,
        card,
        "mana ability adds colorless",
        |card| {
            card.abilities[1].effects[0] = Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 2,
            };
        },
    );
    behavioral(&mut mutations, card, "mana ability gains no life", |card| {
        card.abilities[1].effects.truncate(1);
    });
    behavioral(
        &mut mutations,
        card,
        "mana ability gains one life",
        |card| {
            card.abilities[1].effects[1] = Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount: 1,
            };
        },
    );
    behavioral(&mut mutations, card, "trigger draws nothing", |card| {
        card.abilities[2].effects.truncate(1);
    });
    behavioral(&mut mutations, card, "trigger puts no counter", |card| {
        card.abilities[2].effects.remove(0);
    });
    behavioral(&mut mutations, card, "trigger draws two", |card| {
        card.abilities[2].effects[1] = Effect::DrawCards { amount: 2 };
    });
    behavioral(&mut mutations, card, "any creature triggers", |card| {
        if let Some(trigger) = card.abilities[2].trigger.as_mut() {
            trigger.event = TriggerEvent::CreatureEntersUnderYourControl;
        }
    });
    mutations
}

/// Behavioral mutations of Enduring Vitality (`ir::is_enduring_vitality_card`), each killed by
/// the `statics` family's `enduring-vitality-*` cases: vigilance, the creature mana grant's
/// filter, and the Enduring Glimmer trigger's condition and effect.
pub fn enduring_vitality_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Condition, Keyword};
    let mut mutations = Vec::new();
    if !crate::ir::is_enduring_vitality_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "no vigilance", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(
        &mut mutations,
        card,
        "trample instead of vigilance",
        |card| {
            card.abilities[0].effects = vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Trample,
            }];
        },
    );
    behavioral(&mut mutations, card, "no mana grant", |card| {
        card.abilities[1].effects.clear();
    });
    behavioral(
        &mut mutations,
        card,
        "grant to creature tokens only",
        |card| {
            card.abilities[1].effects = vec![Effect::ControlledCreatureTokensHaveAnyColorMana];
        },
    );
    behavioral(
        &mut mutations,
        card,
        "returns even if not a creature",
        |card| {
            if let Some(trigger) = card.abilities[2].trigger.as_mut() {
                trigger.condition = None;
            }
        },
    );
    behavioral(&mut mutations, card, "condition is not-a-token", |card| {
        if let Some(trigger) = card.abilities[2].trigger.as_mut() {
            trigger.condition = Some(Condition::SourceIsNotToken);
        }
    });
    behavioral(&mut mutations, card, "dies trigger does nothing", |card| {
        card.abilities[2].effects.clear();
    });
    behavioral(&mut mutations, card, "dies draws a card instead", |card| {
        card.abilities[2].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    mutations
}

/// Behavioral mutations of Second Harvest (`ir::is_second_harvest_card`), each killed by the
/// `statics` family's `second-harvest-*` cases: the copy effect replaced or removed.
pub fn second_harvest_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_second_harvest_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "no copy effect", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "draws instead of copying", |card| {
        card.abilities[0].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    behavioral(&mut mutations, card, "copies each token twice", |card| {
        card.abilities[0].effects = vec![
            Effect::CreateTokenCopyOfEachControlledToken,
            Effect::CreateTokenCopyOfEachControlledToken,
        ];
    });
    mutations
}

/// Behavioral mutations of For the Common Good (`ir::is_for_the_common_good_card`), each killed
/// by the `statics` family's `for-the-common-good-*` cases: the copies, the indestructible
/// grant and its duration, the life gain, and the target filter.
pub fn for_the_common_good_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::Keyword;
    let mut mutations = Vec::new();
    if !crate::ir::is_for_the_common_good_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "no copies", |card| {
        card.abilities[0].effects.remove(0);
    });
    behavioral(&mut mutations, card, "no indestructible", |card| {
        card.abilities[0].effects.remove(1);
    });
    behavioral(
        &mut mutations,
        card,
        "indestructible for creatures until end of turn",
        |card| {
            card.abilities[0].effects[1] = Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                keyword: Keyword::Indestructible,
            };
        },
    );
    behavioral(&mut mutations, card, "no life gain", |card| {
        card.abilities[0].effects.truncate(2);
    });
    behavioral(&mut mutations, card, "targets any token", |card| {
        card.abilities[0].targets[0].filter.controller = None;
    });
    behavioral(&mut mutations, card, "targets any creature", |card| {
        card.abilities[0].targets = vec![crate::ir::creature_permanent_target()];
    });
    mutations
}

/// Behavioral mutations of Jacked Rabbit (`ir::is_jacked_rabbit_card`), each killed by the
/// `xcost` family's `jacked-rabbit-*` cases: Ravenous's counters and draw threshold, and the
/// attack trigger's event and token count.
pub fn jacked_rabbit_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Condition, ManaSymbol, TokenDefinition, TriggerEvent};
    let mut mutations = Vec::new();
    if !crate::ir::is_jacked_rabbit_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "no Ravenous counters", |card| {
        card.abilities.remove(0);
    });
    behavioral(&mut mutations, card, "draws at X 4 or more", |card| {
        if let Some(trigger) = &mut card.abilities[1].trigger {
            trigger.condition = Some(Condition::XAtLeast(4));
        }
    });
    behavioral(&mut mutations, card, "draws at X 6 or more", |card| {
        if let Some(trigger) = &mut card.abilities[1].trigger {
            trigger.condition = Some(Condition::XAtLeast(6));
        }
    });
    behavioral(&mut mutations, card, "always draws", |card| {
        if let Some(trigger) = &mut card.abilities[1].trigger {
            trigger.condition = None;
        }
    });
    behavioral(&mut mutations, card, "draws two", |card| {
        card.abilities[1].effects = vec![Effect::DrawCards { amount: 2 }];
    });
    behavioral(&mut mutations, card, "no Ravenous draw", |card| {
        card.abilities.remove(1);
    });
    behavioral(&mut mutations, card, "attack creates one Rabbit", |card| {
        card.abilities[2].effects = vec![Effect::CreateToken {
            token: crate::ir::TokenDefinition::rabbit(),
            amount: 1,
        }];
    });
    behavioral(&mut mutations, card, "attack creates Warriors", |card| {
        card.abilities[2].effects = vec![Effect::CreateTokensEqualToSourcePower {
            token: TokenDefinition::warrior(),
        }];
    });
    behavioral(
        &mut mutations,
        card,
        "triggers whenever you attack",
        |card| {
            if let Some(trigger) = &mut card.abilities[2].trigger {
                trigger.event = TriggerEvent::YouAttack;
            }
        },
    );
    behavioral(&mut mutations, card, "no attack trigger", |card| {
        card.abilities.truncate(2);
    });
    behavioral(&mut mutations, card, "costs {X}{W}", |card| {
        card.mana_cost = vec![ManaSymbol::X, ManaSymbol::White];
    });
    mutations
}

/// Behavioral mutations of Pollen-Shield Hare // Hare Raising (`ir::is_pollen_shield_hare_card`),
/// each killed by the `two_faced` family's `pollen-shield-hare-*` cases: the anthem's size or
/// filter, and Hare Raising's keyword, boost, target, or cost.
pub fn pollen_shield_hare_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Duration, Keyword, ManaSymbol, OtherFace};
    let mut mutations = Vec::new();
    if !crate::ir::is_pollen_shield_hare_card(card) || card.other_face.is_none() {
        return mutations;
    }
    fn adventure(card: &mut CardDefinition) -> &mut CardDefinition {
        match card.other_face.as_deref_mut() {
            Some(OtherFace::Adventure(adventure)) => adventure,
            _ => unreachable!("checked: Pollen-Shield Hare has its adventure"),
        }
    }
    fn raising(card: &mut CardDefinition) -> &mut Vec<Effect> {
        &mut adventure(card).abilities[0].effects
    }
    behavioral(&mut mutations, card, "anthem is +2/+2", |card| {
        card.abilities[0].effects = vec![Effect::BoostCreatureTokensYouControl {
            power: 2,
            toughness: 2,
        }];
    });
    behavioral(&mut mutations, card, "anthem is +1/+0", |card| {
        card.abilities[0].effects = vec![Effect::BoostCreatureTokensYouControl {
            power: 1,
            toughness: 0,
        }];
    });
    behavioral(
        &mut mutations,
        card,
        "anthem boosts every creature you control",
        |card| {
            card.abilities[0].effects = vec![Effect::BoostCreaturesYouControl {
                power: 1,
                toughness: 1,
            }];
        },
    );
    behavioral(&mut mutations, card, "raising grants haste", |card| {
        raising(card)[0] = Effect::GainAbilityTarget {
            keyword: Keyword::Haste,
            duration: Duration::EndOfTurn,
        };
    });
    behavioral(&mut mutations, card, "raising grants nothing", |card| {
        raising(card).remove(0);
    });
    behavioral(&mut mutations, card, "raising boosts +2/+2 flat", |card| {
        raising(card)[1] = Effect::BoostTarget {
            power: 2,
            toughness: 2,
            duration: Duration::EndOfTurn,
        };
    });
    behavioral(&mut mutations, card, "raising boosts nothing", |card| {
        raising(card).truncate(1);
    });
    behavioral(
        &mut mutations,
        card,
        "raising targets any creature",
        |card| {
            adventure(card).abilities[0].targets[0].filter.controller = None;
        },
    );
    behavioral(
        &mut mutations,
        card,
        "raising targets any permanent you control",
        |card| {
            adventure(card).abilities[0].targets[0]
                .filter
                .card_types
                .clear();
        },
    );
    behavioral(&mut mutations, card, "raising is an instant", |card| {
        adventure(card).card_types = vec![CardType::Instant];
    });
    behavioral(&mut mutations, card, "hare costs {W}", |card| {
        card.mana_cost = vec![ManaSymbol::White];
    });
    mutations
}

/// Behavioral mutations of Harvestrite Host (`ir::is_harvestrite_host_card`), each killed by
/// the `statics` family's `harvestrite-host-*` cases: the boost's size or duration, the target's
/// controller or type, the trigger's event, and the draw's count or resolution number.
pub fn harvestrite_host_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Duration, TriggerEvent};
    let mut mutations = Vec::new();
    if !crate::ir::is_harvestrite_host_card(card) {
        return mutations;
    }
    fn effects(card: &mut CardDefinition) -> &mut Vec<Effect> {
        &mut card.abilities[0].effects
    }
    behavioral(&mut mutations, card, "boost is +2/+0", |card| {
        effects(card)[0] = Effect::BoostTarget {
            power: 2,
            toughness: 0,
            duration: Duration::EndOfTurn,
        };
    });
    behavioral(&mut mutations, card, "boost is +1/+1", |card| {
        effects(card)[0] = Effect::BoostTarget {
            power: 1,
            toughness: 1,
            duration: Duration::EndOfTurn,
        };
    });
    behavioral(&mut mutations, card, "no boost", |card| {
        effects(card).remove(0);
    });
    behavioral(&mut mutations, card, "no draw", |card| {
        effects(card).truncate(1);
    });
    behavioral(
        &mut mutations,
        card,
        "draws on the first resolution",
        |card| {
            effects(card)[1] = Effect::DrawCardsIfAbilityResolvedTimesThisTurn {
                times: 1,
                amount: 1,
            };
        },
    );
    behavioral(
        &mut mutations,
        card,
        "draws on the third resolution",
        |card| {
            effects(card)[1] = Effect::DrawCardsIfAbilityResolvedTimesThisTurn {
                times: 3,
                amount: 1,
            };
        },
    );
    behavioral(&mut mutations, card, "draws two", |card| {
        effects(card)[1] = Effect::DrawCardsIfAbilityResolvedTimesThisTurn {
            times: 2,
            amount: 2,
        };
    });
    behavioral(&mut mutations, card, "draws every resolution", |card| {
        effects(card)[1] = Effect::DrawCards { amount: 1 };
    });
    behavioral(&mut mutations, card, "targets any creature", |card| {
        card.abilities[0].targets[0].filter.controller = None;
    });
    behavioral(
        &mut mutations,
        card,
        "targets any permanent you control",
        |card| {
            card.abilities[0].targets[0].filter.card_types.clear();
        },
    );
    behavioral(
        &mut mutations,
        card,
        "triggers on its own entry only",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.event = TriggerEvent::EntersBattlefield;
            }
        },
    );
    behavioral(
        &mut mutations,
        card,
        "triggers on any creature you control",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.event = TriggerEvent::CreatureEntersUnderYourControl;
            }
        },
    );
    mutations
}

/// Behavioral mutations of Aura Shards (`ir::is_aura_shards_card`), each killed by the
/// `statics` family's `aura-shards-*` cases: the trigger's event, controller scope, or creature
/// filter changed, the target widened, narrowed, or dropped, and the "you may" made mandatory.
pub fn aura_shards_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{TargetSpec, TriggerEvent, TriggerScope};
    let mut mutations = Vec::new();
    if !crate::ir::is_aura_shards_card(card) {
        return mutations;
    }
    fn target(card: &mut CardDefinition) -> &mut TargetSpec {
        &mut card.abilities[0].targets[0]
    }
    behavioral(&mut mutations, card, "destroy is mandatory", |card| {
        card.abilities[0].effects = vec![Effect::DestroyTarget];
    });
    behavioral(&mut mutations, card, "no effect", |card| {
        card.abilities[0].effects.clear();
    });
    behavioral(&mut mutations, card, "targets artifacts only", |card| {
        target(card).filter.card_types = vec![CardType::Artifact];
    });
    behavioral(&mut mutations, card, "targets enchantments only", |card| {
        target(card).filter.card_types = vec![CardType::Enchantment];
    });
    behavioral(&mut mutations, card, "targets any permanent", |card| {
        target(card).filter.card_types.clear();
    });
    behavioral(&mut mutations, card, "targets two permanents", |card| {
        target(card).maximum = 2;
    });
    behavioral(
        &mut mutations,
        card,
        "targets only opponents' permanents",
        |card| {
            target(card).filter.controller = Some(crate::ir::ControllerPredicate::Opponent);
        },
    );
    behavioral(&mut mutations, card, "untargeted", |card| {
        card.abilities[0].targets.clear();
    });
    behavioral(&mut mutations, card, "triggers on its own entry", |card| {
        if let Some(trigger) = &mut card.abilities[0].trigger {
            trigger.event = TriggerEvent::EntersBattlefield;
        }
    });
    behavioral(&mut mutations, card, "triggers for each player", |card| {
        if let Some(trigger) = &mut card.abilities[0].trigger {
            trigger.scope = TriggerScope::EachPlayer;
        }
    });
    behavioral(
        &mut mutations,
        card,
        "triggers on power 3 or more only",
        |card| {
            if let Some(trigger) = &mut card.abilities[0].trigger {
                trigger.event = TriggerEvent::ControlledCreatureEnters { minimum_power: 3 };
            }
        },
    );
    mutations
}

/// Behavioral mutations of Claim Jumper (`ir::is_claim_jumper_card`), each killed by the
/// `entered` family's `jumper-*` cases: the intervening-if or the repeat's condition dropped or
/// swapped, the repeat dropped or doubled, the first search no longer optional, and the
/// search's subtype, tapped state, destination, or maximum changed.
pub fn claim_jumper_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    let mut mutations = Vec::new();
    if !crate::ir::is_claim_jumper_card(card) {
        return mutations;
    }
    fn search(card: &mut CardDefinition) -> &mut Effect {
        &mut card.abilities[1].effects[0]
    }
    let repeat = |condition: crate::ir::Condition| Effect::RepeatPreviousSearchIf { condition };
    behavioral(&mut mutations, card, "no intervening-if", |card| {
        if let Some(trigger) = &mut card.abilities[1].trigger {
            trigger.condition = None;
        }
    });
    behavioral(
        &mut mutations,
        card,
        "intervening-if is your turn instead",
        |card| {
            if let Some(trigger) = &mut card.abilities[1].trigger {
                trigger.condition = Some(crate::ir::Condition::YourTurn);
            }
        },
    );
    behavioral(&mut mutations, card, "no repeat", |card| {
        card.abilities[1].effects.truncate(1);
    });
    behavioral(&mut mutations, card, "unconditional repeat", |card| {
        card.abilities[1].effects[1] = repeat(crate::ir::Condition::YourTurn);
    });
    behavioral(&mut mutations, card, "repeats twice", |card| {
        card.abilities[1]
            .effects
            .push(repeat(crate::ir::Condition::OpponentControlsMoreLands));
    });
    behavioral(
        &mut mutations,
        card,
        "second search is a plain copy",
        |card| {
            let first = search(card).clone();
            card.abilities[1].effects[1] = first;
        },
    );
    behavioral(&mut mutations, card, "no search", |card| {
        card.abilities[1].effects.clear();
    });
    behavioral(&mut mutations, card, "search not optional", |card| {
        if let Effect::SearchLibraryPut { optional, .. } = search(card) {
            *optional = false;
        }
    });
    behavioral(
        &mut mutations,
        card,
        "fetched Plains enters untapped",
        |card| {
            if let Effect::SearchLibraryPut { tapped, .. } = search(card) {
                *tapped = false;
            }
        },
    );
    behavioral(
        &mut mutations,
        card,
        "fetched Plains goes to hand",
        |card| {
            if let Effect::SearchLibraryPut { destination, .. } = search(card) {
                *destination = crate::ir::Zone::Hand;
            }
        },
    );
    behavioral(&mut mutations, card, "searches for a Forest", |card| {
        if let Effect::SearchLibraryPut { filter, .. } = search(card) {
            filter.subtypes_any = vec![crate::ir::Subtype::Forest];
        }
    });
    behavioral(&mut mutations, card, "searches for any land", |card| {
        if let Effect::SearchLibraryPut { filter, .. } = search(card) {
            filter.subtypes_any.clear();
            filter.card_types = vec![CardType::Land];
        }
    });
    behavioral(
        &mut mutations,
        card,
        "searches for a basic Plains",
        |card| {
            if let Effect::SearchLibraryPut { filter, .. } = search(card) {
                filter.basic = Some(true);
            }
        },
    );
    behavioral(
        &mut mutations,
        card,
        "fetches two Plains each time",
        |card| {
            if let Effect::SearchLibraryPut { maximum, .. } = search(card) {
                *maximum = 2;
            }
        },
    );
    behavioral(&mut mutations, card, "triggers on dying instead", |card| {
        if let Some(trigger) = &mut card.abilities[1].trigger {
            trigger.event = crate::ir::TriggerEvent::Dies;
        }
    });
    mutations
}

/// Behavioral mutations of Pawpatch Formation (`ir::is_pawpatch_formation_card`), each killed
/// by the `spells` family's Pawpatch cases: the flier target losing its flying or creature
/// predicate or becoming reach, the enchantment target widened or swapped, the draw or Food
/// changed or dropped, and modes removed or reordered.
pub fn pawpatch_formation_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AbilityMode, Keyword, TokenDefinition};
    let mut mutations = Vec::new();
    if !crate::ir::is_pawpatch_formation_card(card) {
        return mutations;
    }
    fn modes(card: &mut CardDefinition) -> &mut Vec<AbilityMode> {
        match &mut card.abilities[0].effects[0] {
            Effect::Modal { modes } => modes,
            _ => unreachable!("Pawpatch Formation is modal"),
        }
    }
    behavioral(
        &mut mutations,
        card,
        "any creature, flying or not",
        |card| {
            modes(card)[0].targets = vec![crate::ir::creature_permanent_target()];
        },
    );
    behavioral(&mut mutations, card, "any permanent with flying", |card| {
        let mut target = crate::ir::any_permanent_target();
        target.filter.keyword = Some(Keyword::Flying);
        modes(card)[0].targets = vec![target];
    });
    behavioral(
        &mut mutations,
        card,
        "creature with reach instead",
        |card| {
            modes(card)[0].targets[0].filter.keyword = Some(Keyword::Reach);
        },
    );
    behavioral(
        &mut mutations,
        card,
        "flier mode destroys nothing",
        |card| {
            modes(card)[0].effects.clear();
        },
    );
    behavioral(&mut mutations, card, "artifact or enchantment", |card| {
        modes(card)[1].targets = vec![crate::ir::artifact_or_enchantment_target()];
    });
    behavioral(
        &mut mutations,
        card,
        "artifact instead of enchantment",
        |card| {
            modes(card)[1].targets = vec![crate::ir::artifact_permanent_target()];
        },
    );
    behavioral(&mut mutations, card, "draws two", |card| {
        modes(card)[2].effects[0] = Effect::DrawCards { amount: 2 };
    });
    behavioral(&mut mutations, card, "no draw", |card| {
        modes(card)[2].effects.remove(0);
    });
    behavioral(&mut mutations, card, "no Food", |card| {
        modes(card)[2].effects.remove(1);
    });
    behavioral(&mut mutations, card, "Treasure instead of Food", |card| {
        modes(card)[2].effects[1] = Effect::CreateToken {
            token: TokenDefinition::treasure(),
            amount: 1,
        };
    });
    behavioral(&mut mutations, card, "food mode removed", |card| {
        modes(card).pop();
    });
    behavioral(&mut mutations, card, "modes reordered", |card| {
        modes(card).swap(0, 1);
    });
    mutations
}

/// Behavioral mutations of Cabaretti Charm (`ir::is_cabaretti_charm_card`), each killed by
/// the `spells` family's Cabaretti cases: the damage fixed or counted from the wrong set, the
/// target widened or narrowed, the boost and trample changed or dropped, the token count or
/// token changed, and a mode removed or reordered.
pub fn cabaretti_charm_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AbilityMode, Keyword, TokenDefinition};
    let mut mutations = Vec::new();
    if !crate::ir::is_cabaretti_charm_card(card) {
        return mutations;
    }
    fn modes(card: &mut CardDefinition) -> &mut Vec<AbilityMode> {
        match &mut card.abilities[0].effects[0] {
            Effect::Modal { modes } => modes,
            _ => unreachable!("Cabaretti Charm is modal"),
        }
    }
    behavioral(&mut mutations, card, "damage is a fixed 2", |card| {
        modes(card)[0].effects = vec![Effect::DealDamageToTarget { amount: 2 }];
    });
    behavioral(&mut mutations, card, "damage is a fixed 3", |card| {
        modes(card)[0].effects = vec![Effect::DealDamageToTarget { amount: 3 }];
    });
    behavioral(
        &mut mutations,
        card,
        "damage mode destroys instead",
        |card| {
            modes(card)[0].effects = vec![Effect::DestroyTarget];
        },
    );
    behavioral(
        &mut mutations,
        card,
        "damage targets any permanent",
        |card| {
            modes(card)[0].targets = vec![crate::ir::any_permanent_target()];
        },
    );
    behavioral(
        &mut mutations,
        card,
        "damage targets creatures only",
        |card| {
            modes(card)[0].targets = vec![crate::ir::creature_permanent_target()];
        },
    );
    behavioral(&mut mutations, card, "boost is +2/+2", |card| {
        modes(card)[1].effects[0] = Effect::BoostControlledCreaturesUntilEndOfTurn {
            power: 2,
            toughness: 2,
        };
    });
    behavioral(&mut mutations, card, "boost is +1/+0", |card| {
        modes(card)[1].effects[0] = Effect::BoostControlledCreaturesUntilEndOfTurn {
            power: 1,
            toughness: 0,
        };
    });
    behavioral(&mut mutations, card, "no boost", |card| {
        modes(card)[1].effects.remove(0);
    });
    behavioral(&mut mutations, card, "no trample", |card| {
        modes(card)[1].effects.remove(1);
    });
    behavioral(&mut mutations, card, "haste instead of trample", |card| {
        modes(card)[1].effects[1] = Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
            keyword: Keyword::Haste,
        };
    });
    behavioral(&mut mutations, card, "one Citizen", |card| {
        modes(card)[2].effects = vec![Effect::CreateToken {
            token: TokenDefinition::citizen_green_white(),
            amount: 1,
        }];
    });
    behavioral(&mut mutations, card, "three Citizens", |card| {
        modes(card)[2].effects = vec![Effect::CreateToken {
            token: TokenDefinition::citizen_green_white(),
            amount: 3,
        }];
    });
    behavioral(
        &mut mutations,
        card,
        "Soldiers instead of Citizens",
        |card| {
            modes(card)[2].effects = vec![Effect::CreateToken {
                token: TokenDefinition::soldier_lifelink(),
                amount: 2,
            }];
        },
    );
    behavioral(&mut mutations, card, "token mode removed", |card| {
        modes(card).pop();
    });
    behavioral(&mut mutations, card, "modes reordered", |card| {
        modes(card).swap(1, 2);
    });
    mutations
}

/// Behavioral mutations of Delighted Halfling, Cavern of Souls, Nykthos, and Three Tree City
/// (`ir::is_conditional_mana_card`), each killed by the `conditional_mana` scenario family:
/// the conditional mana unrestricted, its condition swapped, the can't-be-countered rider
/// dropped, two mana instead of one; the chosen-color count swapped or replaced by one mana
/// of any color, the `{2}` cost changed; the as-enters creature-type choice removed.
pub fn conditional_mana_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{ChosenColorManaCount, SpellManaCondition};
    let mut mutations = Vec::new();
    if !crate::ir::is_conditional_mana_card(card) {
        return mutations;
    }
    let Some(index) = card
        .abilities
        .iter()
        .position(crate::ir::is_conditional_mana_part)
    else {
        return mutations;
    };
    let effect = card.abilities[index].effects[0].clone();
    let mut edit = |description: &'static str, replacement: Effect| {
        behavioral(&mut mutations, card, description, move |card| {
            card.abilities[index].effects = vec![replacement.clone()];
        });
    };
    match effect {
        Effect::AddConditionalManaAnyColor {
            amount,
            condition,
            spell_cant_be_countered,
        } => {
            edit(
                "conditional mana is unrestricted",
                Effect::AddManaAnyColor { amount },
            );
            edit(
                "conditional mana condition swapped",
                Effect::AddConditionalManaAnyColor {
                    amount,
                    condition: match condition {
                        SpellManaCondition::LegendarySpell => {
                            SpellManaCondition::CreatureSpellOfChosenType
                        }
                        SpellManaCondition::CreatureSpellOfChosenType => {
                            SpellManaCondition::LegendarySpell
                        }
                    },
                    spell_cant_be_countered,
                },
            );
            edit(
                "spells cast with it can be countered",
                Effect::AddConditionalManaAnyColor {
                    amount,
                    condition,
                    spell_cant_be_countered: !spell_cant_be_countered,
                },
            );
            edit(
                "two conditional mana",
                Effect::AddConditionalManaAnyColor {
                    amount: amount + 1,
                    condition,
                    spell_cant_be_countered,
                },
            );
        }
        Effect::AddChosenColorManaPerCount { count } => {
            edit(
                "chosen-color count swapped",
                Effect::AddChosenColorManaPerCount {
                    count: match count {
                        ChosenColorManaCount::DevotionToChosenColor => {
                            ChosenColorManaCount::CreaturesYouControlOfChosenType
                        }
                        ChosenColorManaCount::CreaturesYouControlOfChosenType => {
                            ChosenColorManaCount::DevotionToChosenColor
                        }
                    },
                },
            );
            edit(
                "one mana of any color instead of the count",
                Effect::AddManaAnyColor { amount: 1 },
            );
            behavioral(
                &mut mutations,
                card,
                "the count ability costs {1}",
                move |card| {
                    card.abilities[index].cost = Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(1)]),
                        Cost::TapSource,
                    ]);
                },
            );
            behavioral(
                &mut mutations,
                card,
                "the count ability costs {3}",
                move |card| {
                    card.abilities[index].cost = Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(3)]),
                        Cost::TapSource,
                    ]);
                },
            );
        }
        _ => {}
    }
    if card
        .abilities
        .first()
        .is_some_and(|ability| ability.effects == [Effect::ChooseCreatureTypeAsEnters])
    {
        behavioral(&mut mutations, card, "no creature type is chosen", |card| {
            card.abilities.remove(0);
        });
    }
    behavioral(
        &mut mutations,
        card,
        "the colorless ability is gone",
        |card| {
            card.abilities
                .retain(|ability| !crate::ir::is_tap_for_colorless_ability(ability));
        },
    );
    mutations
}

/// Mutations for the X-cost and convoke shapes (the `xcost` scenarios): Farmer Cotton's tokens
/// (either removed, a fixed count instead of X, the order swapped, the Halfling's power, color,
/// and subtype) and its Food's ability (life amount and receiver, mana, tap, and sacrifice);
/// convoke removed from March of the Multitudes and Chord of Calling; the Soldier's lifelink
/// removed or replaced; Chord's searched card types, its spell becoming activated, and `{X}`
/// dropped. Every one is behavioral: the scenarios cast, pay, resolve, activate, and fight in a
/// real world. (March's token-spell mutations come from `token_spell_mutations`.)
/// Behavioral mutations of Burrowguard Mentor and Regal Bunnicorn
/// (`ir::is_cda_power_toughness_card`), each killed by the `cda` scenario family: the
/// characteristic-defining ability removed, its count swapped, made non-static, a fixed base,
/// and (Mentor) its trample dropped.
pub fn cda_power_toughness_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::PowerToughnessCount;
    let mut mutations = Vec::new();
    if !crate::ir::is_cda_power_toughness_card(card) {
        return mutations;
    }
    fn cda_index(card: &CardDefinition) -> usize {
        card.abilities
            .iter()
            .position(crate::ir::is_cda_power_toughness_part)
            .expect("CDA ability")
    }
    behavioral(
        &mut mutations,
        card,
        "remove the defining ability",
        |card| {
            let index = cda_index(card);
            card.abilities.remove(index);
        },
    );
    behavioral(
        &mut mutations,
        card,
        "swap the counted permanents",
        |card| {
            let index = cda_index(card);
            if let Effect::SetBasePowerToughnessSourcePerCount { count } =
                &mut card.abilities[index].effects[0]
            {
                *count = match count {
                    PowerToughnessCount::CreaturesYouControl => {
                        PowerToughnessCount::NonlandPermanentsYouControl
                    }
                    PowerToughnessCount::NonlandPermanentsYouControl => {
                        PowerToughnessCount::CreaturesYouControl
                    }
                };
            }
        },
    );
    behavioral(
        &mut mutations,
        card,
        "defining ability made activated",
        |card| {
            let index = cda_index(card);
            card.abilities[index].kind = AbilityKind::Activated;
        },
    );
    behavioral(
        &mut mutations,
        card,
        "printed 1/1 instead of the count",
        |card| {
            let index = cda_index(card);
            card.abilities.remove(index);
            card.power = 1;
            card.toughness = 1;
        },
    );
    behavioral(
        &mut mutations,
        card,
        "printed 2/2 instead of the count",
        |card| {
            let index = cda_index(card);
            card.abilities.remove(index);
            card.power = 2;
            card.toughness = 2;
        },
    );
    if crate::ir::is_burrowguard_mentor_card(card) {
        behavioral(&mut mutations, card, "no trample", |card| {
            card.abilities.remove(0);
        });
    }
    mutations
}

/// Behavioral mutations of the token doublers, Impact Tremors, and Panharmonicon
/// (`ir::is_entry_statics_card`), each killed by the `statics` scenario family.
pub fn entry_statics_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, TriggerEvent};
    let mut mutations = Vec::new();
    if !crate::ir::is_entry_statics_card(card) {
        return mutations;
    }
    behavioral(&mut mutations, card, "remove the ability", |card| {
        card.abilities.clear();
    });
    if crate::ir::is_token_doubler_card(card) {
        behavioral(
            &mut mutations,
            card,
            "flip which token types are doubled",
            |card| {
                if let Effect::CreateTwiceThatManyTokens {
                    creature_tokens_only,
                } = &mut card.abilities[0].effects[0]
                {
                    *creature_tokens_only = !*creature_tokens_only;
                }
            },
        );
        behavioral(
            &mut mutations,
            card,
            "doubling as an activated ability",
            |card| card.abilities[0].kind = AbilityKind::Activated,
        );
    }
    if crate::ir::is_panharmonicon_card(card) {
        behavioral(
            &mut mutations,
            card,
            "additional triggers as an activated ability",
            |card| card.abilities[0].kind = AbilityKind::Activated,
        );
    }
    if crate::ir::is_impact_tremors_card(card) {
        behavioral(&mut mutations, card, "2 damage", |card| {
            card.abilities[0].effects[0] = Effect::DealDamage {
                player: AffectedPlayer::EachOpponent,
                amount: 2,
            };
        });
        behavioral(&mut mutations, card, "damage its controller", |card| {
            card.abilities[0].effects[0] = Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount: 1,
            };
        });
        behavioral(&mut mutations, card, "opponents gain life", |card| {
            card.abilities[0].effects[0] = Effect::ChangeLife {
                player: AffectedPlayer::EachOpponent,
                amount: 1,
            };
        });
        for (event, description) in [
            (
                TriggerEvent::EntersBattlefield,
                "trigger only on itself entering",
            ),
            (
                TriggerEvent::ControlledCreatureEnters { minimum_power: 3 },
                "trigger only on power 3 or greater",
            ),
        ] {
            behavioral(&mut mutations, card, description, move |card| {
                if let Some(trigger) = &mut card.abilities[0].trigger {
                    trigger.event = event;
                }
            });
        }
    }
    mutations
}

pub fn xcost_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Color, Keyword, TokenDefinition};
    type Edit = fn(&mut CardDefinition);
    fn token(card: &mut CardDefinition, effect: usize) -> &mut TokenDefinition {
        match &mut card.abilities[0].effects[effect] {
            Effect::CreateTokensByX { token } => token,
            _ => unreachable!("mutation source creates X tokens"),
        }
    }
    fn food(card: &mut CardDefinition) -> &mut crate::ir::Ability {
        &mut token(card, 1).abilities[0]
    }
    fn food_costs(card: &mut CardDefinition) -> &mut Vec<Cost> {
        match &mut food(card).cost {
            Cost::Composite(costs) => costs,
            _ => unreachable!("Food has a composite cost"),
        }
    }
    let mut edits: Vec<(&'static str, Edit)> = Vec::new();
    if crate::ir::is_x_cost_etb_tokens_card(card)
        && matches!(
            card.abilities[0].effects.as_slice(),
            [_, Effect::CreateTokensByX { token }] if *token == TokenDefinition::food()
        )
    {
        edits.extend([
            (
                "no Halflings",
                (|card| {
                    card.abilities[0].effects.remove(0);
                }) as Edit,
            ),
            ("no Food", |card| {
                card.abilities[0].effects.remove(1);
            }),
            ("one Halfling regardless of X", |card| {
                let created = token(card, 0).clone();
                card.abilities[0].effects[0] = Effect::CreateToken {
                    token: created,
                    amount: 1,
                };
            }),
            ("one Food regardless of X", |card| {
                let created = token(card, 1).clone();
                card.abilities[0].effects[1] = Effect::CreateToken {
                    token: created,
                    amount: 1,
                };
            }),
            ("Food before Halflings", |card| {
                card.abilities[0].effects.swap(0, 1)
            }),
            ("Halfling power", |card| token(card, 0).power += 1),
            ("Halfling toughness", |card| token(card, 0).toughness += 1),
            ("Halfling color", |card| {
                token(card, 0).colors = vec![Color::Green];
            }),
            ("Halfling subtype", |card| {
                token(card, 0).subtypes = vec![crate::ir::Subtype::Named("Peasant".into())];
            }),
            ("Food gains 2 life", |card| {
                food(card).effects = vec![Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 2,
                }];
            }),
            ("Food gains opponents life", |card| {
                food(card).effects = vec![Effect::ChangeLife {
                    player: AffectedPlayer::EachOpponent,
                    amount: 3,
                }];
            }),
            ("Food costs {1}", |card| {
                food_costs(card)[0] = Cost::Mana(vec![ManaSymbol::Generic(1)]);
            }),
            ("Food costs {3}", |card| {
                food_costs(card)[0] = Cost::Mana(vec![ManaSymbol::Generic(3)]);
            }),
            ("Food without tap", |card| {
                food_costs(card).remove(1);
            }),
            ("Food without sacrifice", |card| {
                food_costs(card).remove(2);
            }),
            ("Food ability is a mana ability", |card| {
                food(card).kind = AbilityKind::Mana;
            }),
        ]);
    }
    if crate::ir::is_convoke_x_spell_card(card) {
        edits.extend([
            (
                "convoke removed",
                (|card| {
                    card.abilities.remove(0);
                }) as Edit,
            ),
            ("{X} removed from the cost", |card| {
                card.mana_cost.retain(|symbol| *symbol != ManaSymbol::X);
            }),
            ("spell ability becomes activated", |card| {
                card.abilities[1].kind = AbilityKind::Activated;
                card.abilities[1].cost = Cost::TapSource;
            }),
        ]);
        if crate::ir::is_chord_of_calling_spell(&card.abilities[1]) {
            edits.extend([
                (
                    "searches for artifacts",
                    (|card| {
                        card.abilities[1].effects =
                            vec![Effect::SearchLibraryPutWithManaValueAtMostX {
                                card_types: vec![CardType::Artifact],
                            }];
                    }) as Edit,
                ),
                ("searches for creatures or artifacts", |card| {
                    card.abilities[1].effects =
                        vec![Effect::SearchLibraryPutWithManaValueAtMostX {
                            card_types: vec![CardType::Creature, CardType::Artifact],
                        }];
                }),
                ("also searches the graveyard", |card| {
                    card.abilities[1].effects =
                        vec![Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                            card_types: vec![CardType::Creature],
                        }];
                }),
            ]);
        } else {
            fn soldier(card: &mut CardDefinition) -> &mut TokenDefinition {
                match &mut card.abilities[1].effects[0] {
                    Effect::CreateTokensByX { token } => token,
                    _ => unreachable!("mutation source creates X tokens"),
                }
            }
            edits.extend([
                (
                    "token loses lifelink",
                    (|card| {
                        soldier(card).keywords.clear();
                    }) as Edit,
                ),
                ("token has vigilance instead of lifelink", |card| {
                    soldier(card).keywords = vec![Keyword::Vigilance];
                }),
            ]);
        }
    }
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for the supported planeswalkers (Sarkhan Unbroken): starting loyalty, every
/// loyalty cost, and every effect of its loyalty abilities. The registered worlds cast and put
/// it, activate every ability at and off sorcery speed, resolve them, pay costs down to zero,
/// and attack it, so every edit is behavioral.
pub fn planeswalker_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Cost, Effect as E, TokenDefinition};
    type Edit = fn(&mut CardDefinition);
    if !crate::ir::is_sarkhan_unbroken_card(card) {
        return vec![];
    }
    fn search(card: &mut CardDefinition) -> &mut E {
        &mut card.abilities[3].effects[0]
    }
    fn dragon(card: &mut CardDefinition) -> &mut TokenDefinition {
        match &mut card.abilities[2].effects[0] {
            E::CreateToken { token, .. } => token,
            _ => unreachable!("Sarkhan's -2 creates a token"),
        }
    }
    let edits: Vec<(&'static str, Edit)> = vec![
        ("starting loyalty 3", |card| {
            card.abilities[0] = crate::ir::starting_loyalty_ability(3);
        }),
        ("no starting loyalty", |card| {
            card.abilities.remove(0);
        }),
        ("the +1 is +2", |card| {
            card.abilities[1].cost = Cost::Loyalty(2)
        }),
        ("the +1 is +0", |card| {
            card.abilities[1].cost = Cost::Loyalty(0)
        }),
        ("the +1 costs {1} instead", |card| {
            card.abilities[1].cost = Cost::Mana(vec![ManaSymbol::Generic(1)]);
        }),
        ("the +1 does not draw", |card| {
            card.abilities[1].effects.remove(0);
        }),
        ("the +1 draws two", |card| {
            card.abilities[1].effects[0] = E::DrawCards { amount: 2 };
        }),
        ("the +1 adds no mana", |card| {
            card.abilities[1].effects.pop();
        }),
        ("the +1 adds {R}", |card| {
            card.abilities[1].effects[1] = E::AddMana {
                mana: ManaSymbol::Red,
                amount: 1,
            };
        }),
        ("the +1 adds two mana", |card| {
            card.abilities[1].effects[1] = E::AddManaAnyColor { amount: 2 };
        }),
        ("the -2 is -1", |card| {
            card.abilities[2].cost = Cost::Loyalty(-1)
        }),
        ("the -2 is -3", |card| {
            card.abilities[2].cost = Cost::Loyalty(-3)
        }),
        ("the -2 makes two Dragons", |card| {
            if let E::CreateToken { amount, .. } = &mut card.abilities[2].effects[0] {
                *amount = 2;
            }
        }),
        ("the Dragon is 3/3", |card| {
            let token = dragon(card);
            token.power = 3;
            token.toughness = 3;
        }),
        ("the Dragon does not fly", |card| {
            dragon(card).keywords.clear()
        }),
        ("the Dragon is a Spirit", |card| {
            dragon(card).subtypes = vec![crate::ir::Subtype::Named("Spirit".into())];
        }),
        ("the -2 does nothing", |card| {
            card.abilities[2].effects.clear()
        }),
        ("the -8 is -7", |card| {
            card.abilities[3].cost = Cost::Loyalty(-7)
        }),
        ("the -8 is -9", |card| {
            card.abilities[3].cost = Cost::Loyalty(-9)
        }),
        ("the -8 finds one Dragon", |card| {
            if let E::SearchLibraryPut { maximum, .. } = search(card) {
                *maximum = 1;
            }
        }),
        ("the -8 finds Goblins", |card| {
            if let E::SearchLibraryPut { filter, .. } = search(card) {
                filter.subtypes_any = vec![crate::ir::Subtype::Named("GOBLIN".into())];
            }
        }),
        ("the -8 finds any creature", |card| {
            if let E::SearchLibraryPut { filter, .. } = search(card) {
                filter.subtypes_any.clear();
                filter.card_types = vec![crate::ir::CardType::Creature];
            }
        }),
        ("the -8 puts them tapped", |card| {
            if let E::SearchLibraryPut { tapped, .. } = search(card) {
                *tapped = true;
            }
        }),
        ("the -8 does not shuffle", |card| {
            if let E::SearchLibraryPut { shuffle, .. } = search(card) {
                *shuffle = false;
            }
        }),
        ("the -8 must find a Dragon", |card| {
            if let E::SearchLibraryPut {
                minimum,
                fail_to_find,
                ..
            } = search(card)
            {
                *minimum = 1;
                *fail_to_find = false;
            }
        }),
        ("the -8 does nothing", |card| {
            card.abilities[3].effects.clear()
        }),
        ("the -8 is gone", |card| {
            card.abilities.pop();
        }),
    ];
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Etali, Primal Conqueror and Urza's Saga. Etali's back face is never on the
/// battlefield (transforming fails closed) and its `{G/P}` payment fails closed, so edits only
/// visible there are structural; everything else is behavioral (the registered worlds cast
/// Etali, resolve its trigger with cast lists, try the transform at and off sorcery speed,
/// play and advance the Saga through every chapter, build Constructs, and search).
pub fn etali_saga_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{
        Cost, Effect as E, Keyword, ManaSymbol, OtherFace, TokenDefinition, TriggerEvent,
    };
    type Edit = fn(&mut CardDefinition);
    fn back(card: &mut CardDefinition) -> &mut CardDefinition {
        match card.other_face.as_deref_mut() {
            Some(OtherFace::TransformBack { face, .. }) => face,
            _ => unreachable!("Etali has a transforming back face"),
        }
    }
    fn gained(card: &mut CardDefinition, index: usize) -> &mut crate::ir::Ability {
        match &mut card.abilities[index].effects[0] {
            E::SourceGainsAbility { ability } => ability,
            _ => unreachable!("Urza's Saga chapter grants an ability"),
        }
    }
    fn set_chapter(card: &mut CardDefinition, index: usize, chapter: u8) {
        if let Some(trigger) = card.abilities[index].trigger.as_mut() {
            trigger.event = TriggerEvent::SagaChapter { chapter };
        }
    }
    type Edits = Vec<(&'static str, Edit)>;
    let (behavioral_edits, structural_edits): (Edits, Edits) = if crate::ir::is_etali_card(card) {
        (
            vec![
                ("Etali costs {4}{R}{R}", |card| {
                    card.mana_cost = vec![ManaSymbol::Generic(4), ManaSymbol::Red, ManaSymbol::Red];
                }),
                ("Etali costs {5}{R}", |card| {
                    card.mana_cost = vec![ManaSymbol::Generic(5), ManaSymbol::Red];
                }),
                ("the enters trigger does nothing", |card| {
                    card.abilities[1].effects.clear();
                }),
                ("the enters trigger draws instead", |card| {
                    card.abilities[1].effects = vec![E::DrawCards { amount: 1 }];
                }),
                ("the transform is not sorcery-speed", |card| {
                    card.abilities[2].activation_condition = None;
                }),
                ("the transform costs {9}{G}", |card| {
                    card.abilities[2].cost =
                        Cost::Mana(vec![ManaSymbol::Generic(9), ManaSymbol::Green]);
                }),
            ],
            vec![
                ("Etali loses trample", |card| {
                    card.abilities.remove(0);
                }),
                ("Etali is 6/7", |card| card.power = 6),
                ("the transform costs {8}{G/P}", |card| {
                    card.abilities[2].cost =
                        Cost::Mana(vec![ManaSymbol::Generic(8), ManaSymbol::PhyrexianGreen]);
                }),
                ("the transform does nothing", |card| {
                    card.abilities[2].effects.clear();
                }),
                ("the back face is 10/11", |card| back(card).power = 10),
                ("the back face loses indestructible", |card| {
                    back(card).abilities.remove(1);
                }),
                ("the back face's trigger draws instead", |card| {
                    back(card).abilities[2].effects = vec![E::DrawCards { amount: 1 }];
                }),
                ("the back face is renamed", |card| {
                    back(card).name = "Etali, Primal Storm".into();
                }),
                ("the back face is only red", |card| {
                    if let Some(OtherFace::TransformBack {
                        color_indicator, ..
                    }) = card.other_face.as_deref_mut()
                    {
                        *color_indicator = vec![crate::ir::Color::Red];
                    }
                }),
                ("the back face gains haste", |card| {
                    back(card).abilities[0].effects = vec![E::StaticSourceKeyword {
                        keyword: Keyword::Haste,
                    }];
                }),
                ("the back face is gone", |card| card.other_face = None),
            ],
        )
    } else if crate::ir::is_urzas_saga_card(card) {
        (
            vec![
                ("the Saga has two chapters", |card| {
                    card.abilities[0].effects = vec![E::SagaLoreCounters { final_chapter: 2 }];
                }),
                ("the Saga has four chapters", |card| {
                    card.abilities[0].effects = vec![E::SagaLoreCounters { final_chapter: 4 }];
                }),
                ("the Saga rules are gone", |card| {
                    card.abilities[0].effects.clear();
                }),
                ("chapter I does nothing", |card| {
                    card.abilities[1].effects.clear()
                }),
                ("chapter I is chapter II", |card| set_chapter(card, 1, 2)),
                ("chapter I grants {T}: Add {R}", |card| {
                    gained(card, 1).effects = vec![E::AddMana {
                        mana: ManaSymbol::Red,
                        amount: 1,
                    }];
                }),
                ("chapter II does nothing", |card| {
                    card.abilities[2].effects.clear()
                }),
                ("chapter II is chapter III", |card| set_chapter(card, 2, 3)),
                ("the Construct ability costs {1}", |card| {
                    gained(card, 2).cost = Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(1)]),
                        Cost::TapSource,
                    ]);
                }),
                ("the Construct ability does not tap", |card| {
                    gained(card, 2).cost = Cost::Mana(vec![ManaSymbol::Generic(2)]);
                }),
                ("the Construct does not grow", |card| {
                    if let E::CreateToken { token, .. } = &mut gained(card, 2).effects[0] {
                        token.abilities.clear();
                    }
                }),
                ("the Construct is a 1/1 Spirit", |card| {
                    gained(card, 2).effects = vec![E::CreateToken {
                        token: TokenDefinition::spirit(),
                        amount: 1,
                    }];
                }),
                ("the Construct ability makes two", |card| {
                    if let E::CreateToken { amount, .. } = &mut gained(card, 2).effects[0] {
                        *amount = 2;
                    }
                }),
                ("chapter III does nothing", |card| {
                    card.abilities[3].effects.clear()
                }),
                ("chapter III finds only {0}", |card| {
                    card.abilities[3].effects = vec![E::SearchLibraryPutArtifactWithManaCost {
                        costs: vec![vec![ManaSymbol::Generic(0)]],
                    }];
                }),
                ("chapter III also finds {2}", |card| {
                    card.abilities[3].effects = vec![E::SearchLibraryPutArtifactWithManaCost {
                        costs: vec![
                            vec![ManaSymbol::Generic(0)],
                            vec![ManaSymbol::Generic(1)],
                            vec![ManaSymbol::Generic(2)],
                        ],
                    }];
                }),
                ("chapter III also finds no-cost artifacts", |card| {
                    card.abilities[3].effects = vec![E::SearchLibraryPutArtifactWithManaCost {
                        costs: vec![
                            vec![],
                            vec![ManaSymbol::Generic(0)],
                            vec![ManaSymbol::Generic(1)],
                        ],
                    }];
                }),
            ],
            vec![("the Saga is not an Urza's", |card| {
                card.subtypes.remove(0);
            })],
        )
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in behavioral_edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Hanweir Battlements' meld ability (its partner name, its effect, its mana
/// and tap costs, a spurious target). The registered worlds activate and resolve the meld, so
/// every one is behavioral.
pub fn hanweir_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Cost, Effect as E, ManaSymbol};
    type Edit = fn(&mut CardDefinition);
    if !crate::ir::is_hanweir_battlements_card(card) {
        return vec![];
    }
    let edits: Vec<(&'static str, Edit)> = vec![
        ("the meld partner is another name", |card| {
            card.abilities[2].effects = vec![E::MeldSourceWith {
                partner: "Hanweir Township".into(),
                melded: crate::ir::HANWEIR_MELDED.into(),
            }];
        }),
        ("the meld ability does nothing", |card| {
            card.abilities[2].effects.clear();
        }),
        ("the meld ability does not tap", |card| {
            card.abilities[2].cost = Cost::Mana(vec![
                ManaSymbol::Generic(3),
                ManaSymbol::Red,
                ManaSymbol::Red,
            ]);
        }),
        ("the meld ability costs {2}{R}{R}", |card| {
            card.abilities[2].cost = Cost::Composite(vec![
                Cost::Mana(vec![
                    ManaSymbol::Generic(2),
                    ManaSymbol::Red,
                    ManaSymbol::Red,
                ]),
                Cost::TapSource,
            ]);
        }),
        ("the meld ability costs {3}{R}", |card| {
            card.abilities[2].cost = Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(3), ManaSymbol::Red]),
                Cost::TapSource,
            ]);
        }),
        ("the meld ability targets a creature", |card| {
            card.abilities[2].targets = vec![crate::ir::creature_permanent_target()];
        }),
    ];
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for The One Ring (the protection trigger's cast condition and effect, the upkeep
/// trigger's effect, counter kind, and scope, the tap ability's counter, order, and draw
/// count, indestructible, the mana cost) and Trumpeting Carnosaur (discover's number or
/// absence, the hand ability's damage, mana cost, discard cost, and target, trample, its
/// power/toughness, the mana cost). The registered worlds cast both cards, so every one is
/// behavioral.
pub fn ring_carnosaur_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{CounterType, Effect as E, ManaSymbol, TriggerScope};
    type Edit = fn(&mut CardDefinition);
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_the_one_ring_card(card) {
        vec![
            ("the protection does not need the Ring cast", |card| {
                if let Some(trigger) = card.abilities[1].trigger.as_mut() {
                    trigger.condition = None;
                }
            }),
            ("the protection trigger does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("the protection trigger draws instead", |card| {
                card.abilities[1].effects = vec![E::DrawCards { amount: 1 }];
            }),
            ("the upkeep draws instead of losing life", |card| {
                card.abilities[2].effects = vec![E::DrawCardsPerSourceCounter {
                    counter: CounterType::Burden,
                }];
            }),
            ("the upkeep counts wish counters", |card| {
                card.abilities[2].effects = vec![E::ControllerLosesLifePerSourceCounter {
                    counter: CounterType::Wish,
                }];
            }),
            ("the upkeep triggers on every player's upkeep", |card| {
                if let Some(trigger) = card.abilities[2].trigger.as_mut() {
                    trigger.scope = TriggerScope::EachPlayer;
                }
            }),
            ("the tap ability adds no burden counter", |card| {
                card.abilities[3].effects.remove(0);
            }),
            ("the tap ability adds two burden counters", |card| {
                card.abilities[3].effects[0] = E::AddCountersToSource {
                    counter: CounterType::Burden,
                    amount: 2,
                };
            }),
            ("the tap ability draws before adding the counter", |card| {
                card.abilities[3].effects.swap(0, 1);
            }),
            ("the tap ability draws one card", |card| {
                card.abilities[3].effects[1] = E::DrawCards { amount: 1 };
            }),
            ("the tap ability counts +1/+1 counters", |card| {
                card.abilities[3].effects[1] = E::DrawCardsPerSourceCounter {
                    counter: CounterType::PlusOnePlusOne,
                };
            }),
            ("the Ring is not indestructible", |card| {
                card.abilities.remove(0);
            }),
            ("the Ring costs {3}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(3)];
            }),
        ]
    } else if crate::ir::is_trumpeting_carnosaur_card(card) {
        vec![
            ("discover 4", |card| {
                card.abilities[1].effects = vec![E::Discover { amount: 4 }];
            }),
            ("discover 6", |card| {
                card.abilities[1].effects = vec![E::Discover { amount: 6 }];
            }),
            ("no discover", |card| {
                card.abilities[1].effects.clear();
            }),
            ("discover only if it was cast", |card| {
                if let Some(trigger) = card.abilities[1].trigger.as_mut() {
                    trigger.condition = Some(crate::ir::Condition::SourceWasCast);
                }
            }),
            ("the hand ability deals 2", |card| {
                card.abilities[2].effects = vec![E::DealDamageToTarget { amount: 2 }];
            }),
            ("the hand ability deals 4", |card| {
                card.abilities[2].effects = vec![E::DealDamageToTarget { amount: 4 }];
            }),
            ("the hand ability costs {1}{R}", |card| {
                card.abilities[2].cost = crate::ir::Cost::Composite(vec![
                    crate::ir::Cost::Mana(vec![ManaSymbol::Generic(1), ManaSymbol::Red]),
                    crate::ir::Cost::DiscardSource,
                ]);
            }),
            ("the hand ability costs {2}{G}", |card| {
                card.abilities[2].cost = crate::ir::Cost::Composite(vec![
                    crate::ir::Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Green]),
                    crate::ir::Cost::DiscardSource,
                ]);
            }),
            ("the hand ability does not discard", |card| {
                card.abilities[2].cost =
                    crate::ir::Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Red]);
            }),
            ("the hand ability targets any permanent", |card| {
                card.abilities[2].targets = vec![crate::ir::any_permanent_target()];
            }),
            ("no trample", |card| {
                card.abilities.remove(0);
            }),
            ("it is a 6/6", |card| {
                card.power = 6;
            }),
            ("it costs {5}{R}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(5), ManaSymbol::Red];
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for two-faced cards. A modal double-faced land: the back face gone, swapped with
/// the front, tapping for another color or amount, its mana ability on the stack, entering
/// tapped, or costing life to tap. Monster Manual: the adventure gone, milling another number,
/// doing nothing, an instant, or targeted; the put-from-hand ability mandatory, for lands, into
/// play tapped, at sorcery speed, or costing {2}{G}. Every one is behavioral except names and
/// the adventure's printed mana cost, which the registered worlds never read.
pub fn two_faced_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{
        Condition, Cost as C, Effect as E, EntryReplacement, ManaSymbol, OtherFace,
        SearchLibraryFilter,
    };
    type Edit = fn(&mut CardDefinition);
    fn back(card: &mut CardDefinition) -> &mut CardDefinition {
        match card.other_face.as_deref_mut() {
            Some(
                OtherFace::ModalBack(face)
                | OtherFace::Adventure(face)
                | OtherFace::TransformBack { face, .. },
            ) => face,
            None => unreachable!("mutation source has another face"),
        }
    }
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = match card.other_face.as_deref() {
        Some(OtherFace::ModalBack(_)) => {
            structural_edits = vec![("the back face is renamed", |card| {
                back(card).name = "Other Pathway".into();
            })];
            vec![
                ("the back face taps for {R}", |card| {
                    back(card).abilities[0].effects = vec![E::AddMana {
                        mana: ManaSymbol::Red,
                        amount: 1,
                    }];
                }),
                ("the back face taps for {G}{G}", |card| {
                    back(card).abilities[0].effects = vec![E::AddMana {
                        mana: ManaSymbol::Green,
                        amount: 2,
                    }];
                }),
                ("the back face is gone", |card| card.other_face = None),
                ("the faces are swapped", |card| {
                    let front = card.front_face();
                    let mut swapped = back(card).clone();
                    swapped.other_face = Some(Box::new(OtherFace::ModalBack(front)));
                    *card = swapped;
                }),
                ("the back face's mana ability uses the stack", |card| {
                    back(card).abilities[0].kind = AbilityKind::Activated;
                }),
                ("the back face costs life to tap", |card| {
                    back(card).abilities[0].cost = C::PayLife(1);
                }),
                ("the back face enters tapped", |card| {
                    back(card).abilities.push(crate::ir::Ability {
                        kind: AbilityKind::Replacement,
                        trigger: None,
                        activation_condition: None,
                        cost: C::None,
                        targets: vec![],
                        effects: vec![E::SelfEntry {
                            replacement: EntryReplacement::AlwaysTapped,
                        }],
                    });
                }),
            ]
        }
        // Pollen-Shield Hare's own behavior edits are `pollen_shield_hare_mutations`.
        Some(OtherFace::Adventure(_)) if crate::ir::is_pollen_shield_hare_card(card) => {
            structural_edits = vec![
                ("the adventure costs {1}{G}", |card| {
                    back(card).mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Green];
                }),
                ("the adventure is renamed", |card| {
                    back(card).name = "Other Raising".into();
                }),
            ];
            vec![
                ("the adventure is gone", |card| card.other_face = None),
                ("the adventure does nothing", |card| {
                    back(card).abilities[0].effects.clear();
                }),
            ]
        }
        Some(OtherFace::Adventure(_)) => {
            structural_edits = vec![
                ("the adventure costs {1}{G}", |card| {
                    back(card).mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Green];
                }),
                ("the adventure is renamed", |card| {
                    back(card).name = "Other Study".into();
                }),
            ];
            vec![
                ("the adventure is gone", |card| card.other_face = None),
                ("the adventure mills four", |card| {
                    back(card).abilities[0].effects =
                        vec![E::MillThenReturnCreatureMilledToHand { count: 4 }];
                }),
                ("the adventure mills six", |card| {
                    back(card).abilities[0].effects =
                        vec![E::MillThenReturnCreatureMilledToHand { count: 6 }];
                }),
                ("the adventure does nothing", |card| {
                    back(card).abilities[0].effects.clear();
                }),
                (
                    "the adventure puts a milled permanent onto the battlefield",
                    |card| {
                        back(card).abilities[0].effects =
                            vec![E::MillThenMayPutPermanentFromMilled { count: 5 }];
                    },
                ),
                ("the adventure is an instant", |card| {
                    back(card).card_types = vec![CardType::Instant];
                }),
                ("the adventure targets a creature", |card| {
                    back(card).abilities[0].targets = vec![crate::ir::creature_permanent_target()];
                }),
                ("the put is mandatory", |card| {
                    if let E::PutFromHandOntoBattlefield { optional, .. } =
                        &mut card.abilities[0].effects[0]
                    {
                        *optional = false;
                    }
                }),
                ("the put is of a land card", |card| {
                    if let E::PutFromHandOntoBattlefield { filter, .. } =
                        &mut card.abilities[0].effects[0]
                    {
                        *filter = SearchLibraryFilter {
                            card_types: vec![CardType::Land],
                            subtypes_any: vec![],
                            basic: None,
                        };
                    }
                }),
                ("the put enters tapped", |card| {
                    if let E::PutFromHandOntoBattlefield { tapped, .. } =
                        &mut card.abilities[0].effects[0]
                    {
                        *tapped = true;
                    }
                }),
                ("the put is sorcery speed", |card| {
                    card.abilities[0].activation_condition = Some(Condition::SorcerySpeed);
                }),
                ("the put costs {2}{G}", |card| {
                    card.abilities[0].cost = C::Composite(vec![
                        C::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Green]),
                        C::TapSource,
                    ]);
                }),
            ]
        }
        // Etali's transforming back face: `etali_mutations`.
        None | Some(OtherFace::TransformBack { .. }) => return vec![],
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Conqueror's Flail (the boost or prohibition gone or replaced, the equip cost,
/// timing, target, and effect, not an Equipment), Fanatic of Rhonas (the mana color and
/// amounts, the Ferocious restriction gone or at another power, eternalize's cost, timing,
/// exile cost, and effect, its power), and Vaultborn Tyrant (trample, the enters trigger's
/// life, draw, power threshold, and event, the dies trigger gone, unconditional, or on
/// entering). Every one is behavioral except the printed mana costs, which the registered
/// worlds never read for these cards' own behavior.
pub fn flail_fanatic_vaultborn_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{
        AffectedPlayer, Condition as K, Cost as C, Effect as E, ManaSymbol, TriggerEvent,
    };
    type Edit = fn(&mut CardDefinition);
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_conquerors_flail_card(card) {
        structural_edits = vec![("Flail costs {3}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(3)];
        })];
        vec![
            ("the equipped creature is not boosted", |card| {
                card.abilities[0].effects.clear();
            }),
            ("it boosts every creature you control by +1/+1", |card| {
                card.abilities[0].effects = vec![E::BoostCreaturesYouControl {
                    power: 1,
                    toughness: 1,
                }];
            }),
            ("opponents may cast spells", |card| {
                card.abilities[1].effects.clear();
            }),
            ("equip costs {1}", |card| {
                card.abilities[2].cost = C::Mana(vec![ManaSymbol::Generic(1)]);
            }),
            ("equip costs {3}", |card| {
                card.abilities[2].cost = C::Mana(vec![ManaSymbol::Generic(3)]);
            }),
            ("equip at instant speed", |card| {
                card.abilities[2].activation_condition = None;
            }),
            ("equip targets any creature", |card| {
                card.abilities[2].targets = vec![crate::ir::creature_permanent_target()];
            }),
            ("equip does nothing", |card| {
                card.abilities[2].effects.clear();
            }),
            ("Flail is not an Equipment", |card| {
                card.subtypes.clear();
            }),
        ]
    } else if crate::ir::is_fanatic_of_rhonas_card(card) {
        structural_edits = vec![("Fanatic costs {G}{G}", |card| {
            card.mana_cost = vec![ManaSymbol::Green, ManaSymbol::Green];
        })];
        vec![
            ("it taps for red", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                }];
            }),
            ("Ferocious adds three", |card| {
                card.abilities[1].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 3,
                }];
            }),
            ("Ferocious is unconditional", |card| {
                card.abilities[1].activation_condition = None;
            }),
            ("Ferocious needs power 5", |card| {
                card.abilities[1].activation_condition =
                    Some(K::ControlsCreatureWithPowerAtLeast(5));
            }),
            ("Ferocious needs power 3", |card| {
                card.abilities[1].activation_condition =
                    Some(K::ControlsCreatureWithPowerAtLeast(3));
            }),
            ("eternalize costs {1}{G}{G}", |card| {
                card.abilities[2].cost = C::Composite(vec![
                    C::Mana(vec![
                        ManaSymbol::Generic(1),
                        ManaSymbol::Green,
                        ManaSymbol::Green,
                    ]),
                    C::ExileSourceFromGraveyard,
                ]);
            }),
            ("eternalize costs {3}{G}", |card| {
                card.abilities[2].cost = C::Composite(vec![
                    C::Mana(vec![
                        ManaSymbol::Generic(2),
                        ManaSymbol::Green,
                        ManaSymbol::Generic(1),
                    ]),
                    C::ExileSourceFromGraveyard,
                ]);
            }),
            ("eternalize at instant speed", |card| {
                card.abilities[2].activation_condition = None;
            }),
            ("eternalize does not exile the card", |card| {
                card.abilities[2].cost = C::Mana(vec![
                    ManaSymbol::Generic(2),
                    ManaSymbol::Green,
                    ManaSymbol::Green,
                ]);
            }),
            ("eternalize does nothing", |card| {
                card.abilities[2].effects.clear();
            }),
            ("Fanatic is 2/4", |card| {
                card.power = 2;
            }),
        ]
    } else if crate::ir::is_vaultborn_tyrant_card(card) {
        structural_edits = vec![("Tyrant costs {6}{G}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(6), ManaSymbol::Green];
        })];
        vec![
            ("no trample", |card| {
                card.abilities[0].effects.clear();
            }),
            ("enters gains 2 life", |card| {
                card.abilities[1].effects[0] = E::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 2,
                };
            }),
            ("enters draws nothing", |card| {
                card.abilities[1].effects.truncate(1);
            }),
            ("enters gains no life", |card| {
                card.abilities[1].effects.remove(0);
            }),
            ("another creature needs power 5", |card| {
                if let Some(trigger) = &mut card.abilities[1].trigger {
                    trigger.event =
                        TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power: 5 };
                }
            }),
            ("another creature needs power 3", |card| {
                if let Some(trigger) = &mut card.abilities[1].trigger {
                    trigger.event =
                        TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power: 3 };
                }
            }),
            ("it triggers only on itself", |card| {
                if let Some(trigger) = &mut card.abilities[1].trigger {
                    trigger.event = TriggerEvent::EntersBattlefield;
                }
            }),
            ("no dies copy", |card| {
                card.abilities[2].effects.clear();
            }),
            ("tokens copy themselves too", |card| {
                if let Some(trigger) = &mut card.abilities[2].trigger {
                    trigger.condition = None;
                }
            }),
            ("the copy is made on entering", |card| {
                if let Some(trigger) = &mut card.abilities[2].trigger {
                    trigger.event = TriggerEvent::EntersBattlefield;
                }
            }),
            ("Tyrant is 6/5", |card| {
                card.toughness = 5;
            }),
        ]
    } else if crate::ir::is_jeskas_will_card(card) {
        structural_edits = vec![
            ("Jeska's Will costs {1}{R}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Red];
            }),
            ("Jeska's Will is an instant", |card| {
                card.card_types = vec![CardType::Instant];
            }),
        ];
        vec![
            ("mode one adds green mana", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[0].effects = vec![E::AddManaForEachCardInTargetOpponentHand {
                    mana: ManaSymbol::Green,
                }];
            }),
            ("mode one adds a flat red mana", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                }];
            }),
            ("mode two exiles two cards", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[1].effects = vec![E::ExileTopMayPlayThisTurn { count: 2 }];
            }),
            ("mode two exiles four cards", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[1].effects = vec![E::ExileTopMayPlayThisTurn { count: 4 }];
            }),
            ("mode two only exiles", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[1].effects = vec![E::ExileTopCardsOfLibrary { count: 3 }];
            }),
            ("mode two does nothing", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[1].effects.clear();
            }),
            ("mode one does nothing", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[0].effects.clear();
            }),
            ("the modes are swapped", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes.swap(0, 1);
            }),
            ("it has only the mana mode", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes.truncate(1);
            }),
            ("mode one needs no target", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[0].targets.clear();
            }),
            ("mode one targets a creature", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    return;
                };
                modes[0].targets = vec![crate::ir::creature_permanent_target()];
            }),
        ]
    } else if crate::ir::is_gamble_card(card) {
        structural_edits = vec![("Gamble costs {1}{R}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Red];
        })];
        vec![
            ("it tutors an artifact", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::artifact_card_search_filter(),
                    reveal: false,
                };
            }),
            ("it tutors a creature", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: false,
                };
            }),
            ("the tutored card is revealed", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::any_card_search_filter(),
                    reveal: true,
                };
            }),
            ("it deals 2 damage when an artifact is discarded", |card| {
                card.abilities[0].effects[1] =
                    E::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 2 };
            }),
            ("it never discards", |card| {
                card.abilities[0].effects.truncate(1);
            }),
            ("it never tutors", |card| {
                card.abilities[0].effects.remove(0);
            }),
            ("it discards before tutoring", |card| {
                card.abilities[0].effects.swap(0, 1);
            }),
            ("it targets a spell", |card| {
                card.abilities[0].targets = vec![crate::ir::stack_object_target()];
            }),
        ]
    } else if crate::ir::is_counter_target_spell_card(card) {
        structural_edits = vec![("the counter costs {2}{U}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(2), ManaSymbol::Blue];
        })];
        vec![
            ("the spell-type filter is swapped", |card| {
                let target = &mut card.abilities[0].targets[0];
                *target = if *target == crate::ir::stack_object_target() {
                    crate::ir::noncreature_spell_target()
                } else {
                    crate::ir::stack_object_target()
                };
            }),
            ("it targets a permanent", |card| {
                card.abilities[0].targets = vec![crate::ir::any_permanent_target()];
            }),
            ("it counters nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("it destroys its target instead", |card| {
                card.abilities[0].effects = vec![E::DestroyTarget];
            }),
            ("it has no target", |card| {
                card.abilities[0].targets.clear();
            }),
        ]
    } else if crate::ir::is_eladamris_call_card(card) {
        // The scenario engine casts from a scripted hand without timing checks, so the
        // instant type is covered by the live suite (`castInCombat`).
        structural_edits = vec![
            ("Eladamri's Call costs {1}{G}{W}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Green, ManaSymbol::White];
            }),
            ("it is a sorcery", |card| {
                card.card_types = vec![CardType::Sorcery];
            }),
        ];
        vec![
            ("it tutors an artifact", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::artifact_card_search_filter(),
                    reveal: true,
                };
            }),
            ("it tutors any card", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::any_card_search_filter(),
                    reveal: true,
                };
            }),
            ("it tutors a land", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Land],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                };
            }),
            ("the tutored card is not revealed", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::creature_card_search_filter(),
                    reveal: false,
                };
            }),
            ("it also discards at random", |card| {
                card.abilities[0].effects.push(E::DiscardAtRandom);
            }),
            ("it never tutors", |card| {
                card.abilities[0].effects.clear();
            }),
            ("it targets a spell", |card| {
                card.abilities[0].targets = vec![crate::ir::stack_object_target()];
            }),
        ]
    } else if crate::ir::is_demonic_tutor_card(card) {
        structural_edits = vec![("Demonic Tutor costs {B}", |card| {
            card.mana_cost = vec![ManaSymbol::Black];
        })];
        vec![
            ("it tutors an artifact", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::artifact_card_search_filter(),
                    reveal: false,
                };
            }),
            ("it tutors a creature", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: false,
                };
            }),
            ("the tutored card is revealed", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::any_card_search_filter(),
                    reveal: true,
                };
            }),
            ("it also discards at random", |card| {
                card.abilities[0].effects.push(E::DiscardAtRandom);
            }),
            ("it never tutors", |card| {
                card.abilities[0].effects.clear();
            }),
            ("it targets a spell", |card| {
                card.abilities[0].targets = vec![crate::ir::stack_object_target()];
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Belbe's Portal (the as-enters choice gone or swapped, the activation's mana,
/// tap, and effect), Moonsilver Key (the activation's mana, tap, and sacrifice costs, the
/// reveal, the tutor's filter), and Mystic Forge (the cast-from-top static gone, the exile
/// count, the life and tap costs). Every one is behavioral except the printed mana costs and
/// the Forge's information-only look-at-top static, which the snapshots don't expose.
pub fn portal_key_forge_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Cost as C, Effect as E, ManaSymbol};
    type Edit = fn(&mut CardDefinition);
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_belbes_portal_card(card) {
        structural_edits = vec![("Portal costs {4}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(4)];
        })];
        vec![
            ("it chooses a color instead", |card| {
                card.abilities[0].effects = vec![E::ChooseColorAsEnters];
            }),
            ("it never chooses", |card| {
                card.abilities[0].effects.clear();
            }),
            ("activation costs {2}", |card| {
                card.abilities[1].cost =
                    C::Composite(vec![C::Mana(vec![ManaSymbol::Generic(2)]), C::TapSource]);
            }),
            ("activation does not tap", |card| {
                card.abilities[1].cost = C::Mana(vec![ManaSymbol::Generic(3)]);
            }),
            ("activation does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("activation tutors instead", |card| {
                card.abilities[1].effects =
                    vec![E::SearchLibraryPutInHandManaArtifactOrBasicLand { reveal: true }];
            }),
        ]
    } else if crate::ir::is_moonsilver_key_card(card) {
        structural_edits = vec![("Key costs {3}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(3)];
        })];
        vec![
            ("activation costs {2}", |card| {
                card.abilities[0].cost = C::Composite(vec![
                    C::Mana(vec![ManaSymbol::Generic(2)]),
                    C::TapSource,
                    C::SacrificeSource,
                ]);
            }),
            ("activation does not tap", |card| {
                card.abilities[0].cost = C::Composite(vec![
                    C::Mana(vec![ManaSymbol::Generic(1)]),
                    C::SacrificeSource,
                ]);
            }),
            ("Key is not sacrificed", |card| {
                card.abilities[0].cost =
                    C::Composite(vec![C::Mana(vec![ManaSymbol::Generic(1)]), C::TapSource]);
            }),
            ("the found card is not revealed", |card| {
                card.abilities[0].effects =
                    vec![E::SearchLibraryPutInHandManaArtifactOrBasicLand { reveal: false }];
            }),
            ("it tutors only basic lands", |card| {
                card.abilities[0].effects = vec![E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Land],
                        subtypes_any: vec![],
                        basic: Some(true),
                    },
                    reveal: true,
                }];
            }),
            ("it tutors any artifact", |card| {
                card.abilities[0].effects = vec![E::SearchLibraryPutInHand {
                    filter: crate::ir::artifact_card_search_filter(),
                    reveal: true,
                }];
            }),
            ("it does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
        ]
    } else if crate::ir::is_mystic_forge_card(card) {
        structural_edits = vec![
            ("Forge costs {3}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(3)];
            }),
            ("Forge cannot look at the top", |card| {
                card.abilities[0].effects.clear();
            }),
        ];
        vec![
            ("it cannot cast from the top", |card| {
                card.abilities[1].effects.clear();
            }),
            ("it exiles two", |card| {
                card.abilities[2].effects = vec![E::ExileTopCardsOfLibrary { count: 2 }];
            }),
            ("exile costs 2 life", |card| {
                card.abilities[2].cost = C::Composite(vec![C::TapSource, C::PayLife(2)]);
            }),
            ("exile costs no life", |card| {
                card.abilities[2].cost = C::TapSource;
            }),
            ("exile does not tap", |card| {
                card.abilities[2].cost = C::PayLife(1);
            }),
            ("exile does nothing", |card| {
                card.abilities[2].effects.clear();
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Tibalt's Trickery (the target zone, the effect gone or swapped, the card
/// type and cost) and Reckless Handling (the tutor's filter and reveal, the damage amount,
/// each effect gone, the effect order, an added target). Every one is behavioral except the
/// printed mana costs and Tibalt's Trickery's card type, which the snapshots don't expose.
pub fn random_spells_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Effect as E, ManaSymbol, Zone};
    type Edit = fn(&mut CardDefinition);
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_tibalts_trickery_card(card) {
        structural_edits = vec![
            ("Trickery costs {2}{R}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(2), ManaSymbol::Red];
            }),
            ("Trickery is a sorcery", |card| {
                card.card_types = vec![CardType::Sorcery];
            }),
        ];
        vec![
            ("it targets a permanent", |card| {
                card.abilities[0].targets[0].zones = vec![Zone::Battlefield];
            }),
            ("it may target nothing", |card| {
                card.abilities[0].targets[0].minimum = 0;
            }),
            ("it does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("it only chooses new targets", |card| {
                card.abilities[0].effects = vec![E::ChooseNewTargetsForTargetStackObject];
            }),
            ("it discards at random instead", |card| {
                card.abilities[0].effects =
                    vec![E::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 2 }];
            }),
        ]
    } else if crate::ir::is_reckless_handling_card(card) {
        structural_edits = vec![("Reckless Handling costs {2}{R}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(2), ManaSymbol::Red];
        })];
        vec![
            ("it tutors a creature", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                };
            }),
            ("it tutors any card", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                };
            }),
            ("the tutored card is not revealed", |card| {
                card.abilities[0].effects[0] = E::SearchLibraryPutInHand {
                    filter: crate::ir::artifact_card_search_filter(),
                    reveal: false,
                };
            }),
            ("it deals 3 damage", |card| {
                card.abilities[0].effects[1] =
                    E::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 3 };
            }),
            ("it deals 1 damage", |card| {
                card.abilities[0].effects[1] =
                    E::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 1 };
            }),
            ("it never discards", |card| {
                card.abilities[0].effects.truncate(1);
            }),
            ("it never tutors", |card| {
                card.abilities[0].effects.remove(0);
            }),
            ("it discards before tutoring", |card| {
                card.abilities[0].effects.swap(0, 1);
            }),
            ("it targets a spell", |card| {
                card.abilities[0].targets = vec![crate::ir::stack_object_target()];
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Deflecting Swat (the alternative cost's condition and cost, the effect forced
/// or gone, the target zone), Force of Vigor (the alternative cost's condition, color, and
/// kind, the target count and filter, the effect), and Untimely Malfunction (each mode's
/// target and effect, the mode order, an added free alternative cost). Every one is behavioral
/// except the printed mana costs, which the snapshots don't expose.
pub fn alt_cost_modal_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AlternativeSpellCost as Alt, Color, Condition, Effect as E, ManaSymbol, Zone};
    type Edit = fn(&mut CardDefinition);
    fn alternative(card: &mut CardDefinition, condition: Condition, cost: Alt) {
        card.abilities[0].effects = vec![E::AlternativeCost { condition, cost }];
    }
    fn not_your_turn() -> Condition {
        Condition::Not(Box::new(Condition::YourTurn))
    }
    fn exile(color: Color) -> Alt {
        Alt::ExileCardFromHand { color }
    }
    fn mode(card: &mut CardDefinition, index: usize) -> &mut crate::ir::AbilityMode {
        let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
            unreachable!("Untimely Malfunction is modal");
        };
        &mut modes[index]
    }
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_deflecting_swat_card(card) {
        structural_edits = vec![("Swat costs {1}{R}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Red];
        })];
        vec![
            ("the free cast needs your turn instead", |card| {
                alternative(card, Condition::YourTurn, Alt::WithoutPayingManaCost)
            }),
            ("the free cast needs no commander", |card| {
                alternative(
                    card,
                    Condition::Not(Box::new(Condition::CommanderControlled)),
                    Alt::WithoutPayingManaCost,
                )
            }),
            ("the free cast also needs your turn", |card| {
                alternative(
                    card,
                    Condition::And(vec![Condition::CommanderControlled, Condition::YourTurn]),
                    Alt::WithoutPayingManaCost,
                )
            }),
            ("the alternative cost exiles a red card", |card| {
                alternative(card, Condition::CommanderControlled, exile(Color::Red))
            }),
            ("the alternative cost is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the targets must change", |card| {
                card.abilities[1].effects = vec![E::ChangeTargetOfTargetSingleTargetStackObject];
            }),
            ("it targets a permanent", |card| {
                card.abilities[1].targets[0].zones = vec![Zone::Battlefield];
            }),
            ("it does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
        ]
    } else if crate::ir::is_flawless_maneuver_card(card) {
        structural_edits = vec![("Maneuver costs {1}{W}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::White];
        })];
        fn grant(card: &mut CardDefinition, keyword: crate::ir::Keyword) {
            card.abilities[1].effects =
                vec![E::GainKeywordControlledCreaturesUntilEndOfTurn { keyword }];
        }
        vec![
            ("the free cast needs your turn instead", |card| {
                alternative(card, Condition::YourTurn, Alt::WithoutPayingManaCost)
            }),
            ("the free cast needs no commander", |card| {
                alternative(
                    card,
                    Condition::Not(Box::new(Condition::CommanderControlled)),
                    Alt::WithoutPayingManaCost,
                )
            }),
            ("the free cast also needs your turn", |card| {
                alternative(
                    card,
                    Condition::And(vec![Condition::CommanderControlled, Condition::YourTurn]),
                    Alt::WithoutPayingManaCost,
                )
            }),
            ("the alternative cost exiles a white card", |card| {
                alternative(card, Condition::CommanderControlled, exile(Color::White))
            }),
            ("the alternative cost is gone", |card| {
                card.abilities.remove(0);
            }),
            ("it grants hexproof instead", |card| {
                grant(card, crate::ir::Keyword::Hexproof)
            }),
            ("it grants trample instead", |card| {
                grant(card, crate::ir::Keyword::Trample)
            }),
            ("it does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            (
                "it grants every permanent you control indestructible",
                |card| {
                    card.abilities[1].effects =
                        vec![E::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                            keyword: crate::ir::Keyword::Indestructible,
                        }];
                },
            ),
            ("it targets a creature", |card| {
                card.abilities[1].targets = vec![crate::ir::creature_permanent_target()];
            }),
        ]
    } else if crate::ir::is_force_of_vigor_card(card) {
        structural_edits = vec![("Vigor costs {3}{G}{G}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(3), ManaSymbol::Green, ManaSymbol::Green];
        })];
        vec![
            ("the exile cast needs your turn", |card| {
                alternative(card, Condition::YourTurn, exile(Color::Green))
            }),
            ("the exile cast needs a commander", |card| {
                alternative(card, Condition::CommanderControlled, exile(Color::Green))
            }),
            ("the alternative cost exiles a red card", |card| {
                alternative(card, not_your_turn(), exile(Color::Red))
            }),
            ("the alternative cost exiles a white card", |card| {
                alternative(card, not_your_turn(), exile(Color::White))
            }),
            ("the alternative cost is free", |card| {
                alternative(card, not_your_turn(), Alt::WithoutPayingManaCost)
            }),
            ("the alternative cost is gone", |card| {
                card.abilities.remove(0);
            }),
            ("it destroys up to one", |card| {
                card.abilities[1].targets[0].maximum = 1;
            }),
            ("it destroys up to three", |card| {
                card.abilities[1].targets[0].maximum = 3;
            }),
            ("it needs at least one target", |card| {
                card.abilities[1].targets[0].minimum = 1;
            }),
            ("it targets only artifacts", |card| {
                card.abilities[1].targets[0].filter.card_types = vec![CardType::Artifact];
            }),
            ("it targets only enchantments", |card| {
                card.abilities[1].targets[0].filter.card_types = vec![CardType::Enchantment];
            }),
            ("it also targets creatures", |card| {
                card.abilities[1].targets[0].filter.card_types = vec![
                    CardType::Artifact,
                    CardType::Enchantment,
                    CardType::Creature,
                ];
            }),
            ("it does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
        ]
    } else if crate::ir::is_untimely_malfunction_card(card) {
        structural_edits = vec![("Malfunction costs {R}", |card| {
            card.mana_cost = vec![ManaSymbol::Red];
        })];
        vec![
            ("mode one destroys an enchantment", |card| {
                mode(card, 0).targets[0].filter.card_types = vec![CardType::Enchantment];
            }),
            ("mode one destroys a creature", |card| {
                mode(card, 0).targets[0].filter.card_types = vec![CardType::Creature];
            }),
            ("mode one does nothing", |card| {
                mode(card, 0).effects.clear();
            }),
            ("mode two only may choose new targets", |card| {
                mode(card, 1).effects = vec![E::ChooseNewTargetsForTargetStackObject];
            }),
            ("mode two targets a permanent", |card| {
                mode(card, 1).targets[0].zones = vec![Zone::Battlefield];
            }),
            ("mode three targets one creature", |card| {
                mode(card, 2).targets[0].maximum = 1;
            }),
            ("mode three targets up to three", |card| {
                mode(card, 2).targets[0].maximum = 3;
            }),
            ("mode three may target none", |card| {
                mode(card, 2).targets[0].minimum = 0;
            }),
            ("mode three destroys", |card| {
                mode(card, 2).effects = vec![E::DestroyTarget];
            }),
            ("modes one and three are swapped", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    unreachable!("Untimely Malfunction is modal");
                };
                modes.swap(0, 2);
            }),
            ("mode two is gone", |card| {
                let E::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    unreachable!("Untimely Malfunction is modal");
                };
                modes.remove(1);
            }),
            ("it may be cast free with a commander", |card| {
                card.abilities.insert(
                    0,
                    crate::ir::Ability {
                        kind: crate::ir::AbilityKind::Static,
                        trigger: None,
                        activation_condition: None,
                        cost: crate::ir::Cost::None,
                        targets: vec![],
                        effects: vec![E::AlternativeCost {
                            condition: Condition::CommanderControlled,
                            cost: Alt::WithoutPayingManaCost,
                        }],
                    },
                );
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Bonehoard Dracosaur (the exile count, the token kinds and the Dinosaur's
/// size and color, the trigger's step and scope, the keywords, its size), Coercive Portal (the
/// vote replaced by a draw, the trigger's step and scope, its cost), and The Immortal Sun (the
/// lock, the extra draw's size, step, and scope, the reduction's size, filter, and
/// optionality, the anthem's size and filter). Every one is behavioral except the printed
/// characteristics and the token color, which the snapshots don't expose.
pub fn upkeep_draw_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Effect as E, ManaSymbol, TokenDefinition, TriggerEvent, TriggerScope};
    type Edit = fn(&mut CardDefinition);
    fn exile(
        card: &mut CardDefinition,
        count: u8,
        land: TokenDefinition,
        nonland: TokenDefinition,
    ) {
        card.abilities[2].effects = vec![E::ExileTopMayPlayThisTurnCreateTokensByKind {
            count,
            land_token: land,
            nonland_token: nonland,
        }];
    }
    fn trigger_event(card: &mut CardDefinition, index: usize, event: TriggerEvent) {
        if let Some(trigger) = &mut card.abilities[index].trigger {
            trigger.event = event;
        }
    }
    fn trigger_scope(card: &mut CardDefinition, index: usize) {
        if let Some(trigger) = &mut card.abilities[index].trigger {
            trigger.scope = TriggerScope::EachPlayer;
        }
    }
    fn reduction(card: &mut CardDefinition, amount: u8, card_types: Vec<CardType>, optional: bool) {
        card.abilities[2].effects = vec![E::ReduceSpellGenericCost {
            amount,
            card_types,
            optional,
        }];
    }
    fn anthem(card: &mut CardDefinition, power: i32, toughness: i32) {
        card.abilities[3].effects = vec![E::BoostCreaturesYouControl { power, toughness }];
    }
    let structural_edits: Vec<(&'static str, Edit)>;
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_bonehoard_dracosaur_card(card) {
        structural_edits = vec![
            ("the Dinosaur token is green", |card| {
                let mut green = TokenDefinition::dinosaur_3_1();
                green.colors = vec![crate::ir::Color::Green];
                exile(card, 2, green, TokenDefinition::treasure());
            }),
            ("the Dracosaur costs {4}{R}", |card| {
                card.mana_cost = vec![ManaSymbol::Generic(4), ManaSymbol::Red];
            }),
        ];
        vec![
            ("exiles the top three", |card| {
                exile(
                    card,
                    3,
                    TokenDefinition::dinosaur_3_1(),
                    TokenDefinition::treasure(),
                )
            }),
            ("exiles only the top card", |card| {
                exile(
                    card,
                    1,
                    TokenDefinition::dinosaur_3_1(),
                    TokenDefinition::treasure(),
                )
            }),
            ("the token kinds are swapped", |card| {
                exile(
                    card,
                    2,
                    TokenDefinition::treasure(),
                    TokenDefinition::dinosaur_3_1(),
                )
            }),
            ("both kinds make a Treasure", |card| {
                exile(
                    card,
                    2,
                    TokenDefinition::treasure(),
                    TokenDefinition::treasure(),
                )
            }),
            ("both kinds make a Dinosaur", |card| {
                exile(
                    card,
                    2,
                    TokenDefinition::dinosaur_3_1(),
                    TokenDefinition::dinosaur_3_1(),
                )
            }),
            ("the Dinosaur is a 3/3", |card| {
                let mut big = TokenDefinition::dinosaur_3_1();
                big.toughness = 3;
                exile(card, 2, big, TokenDefinition::treasure());
            }),
            ("the Dinosaur is a 2/1", |card| {
                let mut small = TokenDefinition::dinosaur_3_1();
                small.power = 2;
                exile(card, 2, small, TokenDefinition::treasure());
            }),
            ("the trigger draws two instead", |card| {
                card.abilities[2].effects = vec![E::DrawCards { amount: 2 }];
            }),
            ("the trigger fires in the draw step", |card| {
                trigger_event(card, 2, TriggerEvent::Draw)
            }),
            ("the trigger fires in each player's upkeep", |card| {
                trigger_scope(card, 2)
            }),
            ("the trigger is gone", |card| {
                card.abilities.pop();
            }),
            ("flying is gone", |card| {
                card.abilities.remove(0);
            }),
            ("first strike is gone", |card| {
                card.abilities.remove(1);
            }),
            ("the Dracosaur is a 4/4", |card| {
                card.power = 4;
                card.toughness = 4;
            }),
        ]
    } else if crate::ir::is_coercive_portal_card(card) {
        structural_edits = vec![("the Portal costs {3}", |card| {
            card.mana_cost = vec![ManaSymbol::Generic(3)];
        })];
        vec![
            ("the vote is replaced by a draw", |card| {
                card.abilities[0].effects = vec![E::DrawCards { amount: 1 }];
            }),
            ("the trigger fires in the draw step", |card| {
                trigger_event(card, 0, TriggerEvent::Draw)
            }),
            ("the trigger fires in each player's upkeep", |card| {
                trigger_scope(card, 0)
            }),
            ("the trigger is gone", |card| {
                card.abilities.clear();
            }),
            ("the trigger does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
        ]
    } else if crate::ir::is_immortal_sun_card(card) {
        structural_edits = vec![("the legendary supertype is gone", |card| {
            card.supertypes.clear();
        })];
        vec![
            ("the loyalty lock is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the extra draw draws two", |card| {
                card.abilities[1].effects = vec![E::DrawCards { amount: 2 }];
            }),
            ("the extra draw fires at upkeep", |card| {
                trigger_event(card, 1, TriggerEvent::Upkeep)
            }),
            ("the extra draw fires in each player's draw step", |card| {
                trigger_scope(card, 1)
            }),
            ("the extra draw is gone", |card| {
                card.abilities.remove(1);
            }),
            ("spells cost {2} less", |card| {
                reduction(card, 2, vec![], false)
            }),
            ("only artifact spells cost less", |card| {
                reduction(card, 1, vec![CardType::Artifact], false)
            }),
            ("only creature spells cost less", |card| {
                reduction(card, 1, vec![CardType::Creature], false)
            }),
            ("the reduction is optional", |card| {
                reduction(card, 1, vec![], true)
            }),
            ("the reduction is gone", |card| {
                card.abilities.remove(2);
            }),
            ("the anthem is +2/+2", |card| anthem(card, 2, 2)),
            ("the anthem is +1/+0", |card| anthem(card, 1, 0)),
            ("the anthem only boosts colorless creatures", |card| {
                card.abilities[3].effects = vec![E::BoostColorlessCreaturesYouControl {
                    power: 1,
                    toughness: 1,
                }];
            }),
            ("the anthem is gone", |card| {
                card.abilities.pop();
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    for (description, edit) in structural_edits {
        structural(&mut mutations, card, description, edit);
    }
    mutations
}

type DrawEdit = (&'static str, fn(&mut CardDefinition));

fn draw_edits() -> Vec<DrawEdit> {
    use crate::ir::{Effect as E, ManaSymbol};
    vec![
        ("the draw costs nothing", |card| {
            card.abilities[2].cost = Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource]);
        }),
        ("the draw costs {2}", |card| {
            card.abilities[2].cost = Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2)]),
                Cost::TapSource,
                Cost::SacrificeSource,
            ]);
        }),
        ("the draw doesn't sacrifice", |card| {
            card.abilities[2].cost = Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
            ]);
        }),
        ("the draw doesn't tap", |card| {
            card.abilities[2].cost = Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::SacrificeSource,
            ]);
        }),
        ("the draw draws two", |card| {
            card.abilities[2].effects = vec![E::DrawCards { amount: 2 }];
        }),
        ("the draw is gone", |card| {
            card.abilities.pop();
        }),
    ]
}

/// Mutations for Command Beacon (the sacrifice or tap cost gone, a different effect, colorless
/// mana changed, the activation a mana ability), Horizon of Progress (the life payment, the
/// mana effect, the put's cost, tapping, optionality, count, and filter, the draw's cost,
/// sacrifice, and count), and Forsaken Monument (the anthem's size and filter, the mana trigger
/// event and amount, the spell trigger event and life). Every one is behavioral: the scenarios
/// activate, resolve, tap, cast, and probe characteristics in a real world.
pub fn lands_family_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Effect as E, ManaSymbol, TriggerEvent};
    type Edit = fn(&mut CardDefinition);
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_command_beacon_card(card) {
        vec![
            ("the beacon's mana ability is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the beacon makes green mana", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("the beacon makes two mana", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 2,
                }];
            }),
            ("the beacon's mana ability doesn't tap", |card| {
                card.abilities[0].cost = Cost::None;
            }),
            ("the activation is gone", |card| {
                card.abilities.pop();
            }),
            ("the activation doesn't sacrifice", |card| {
                card.abilities[1].cost = Cost::TapSource;
            }),
            ("the activation doesn't tap", |card| {
                card.abilities[1].cost = Cost::SacrificeSource;
            }),
            ("the activation does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("the activation draws a card instead", |card| {
                card.abilities[1].effects = vec![E::DrawCards { amount: 1 }];
            }),
            ("the activation is a mana ability", |card| {
                card.abilities[1].kind = AbilityKind::Mana;
            }),
        ]
    } else if crate::ir::is_horizon_of_progress_card(card) {
        let mut edits: Vec<(&'static str, Edit)> = vec![
            ("no life payment", |card| {
                card.abilities[0].cost = Cost::TapSource;
            }),
            ("two life payment", |card| {
                card.abilities[0].cost = Cost::Composite(vec![Cost::TapSource, Cost::PayLife(2)]);
            }),
            ("the mana ability doesn't tap", |card| {
                card.abilities[0].cost = Cost::PayLife(1);
            }),
            ("the mana is any color", |card| {
                card.abilities[0].effects = vec![E::AddManaAnyColor { amount: 1 }];
            }),
            ("the mana is only colorless", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }];
            }),
            ("the mana ability is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the mana ability uses the stack", |card| {
                card.abilities[0].kind = AbilityKind::Activated;
            }),
            ("the put costs {2}", |card| {
                card.abilities[1].cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(2)]),
                    Cost::TapSource,
                ]);
            }),
            ("the put costs {4}", |card| {
                card.abilities[1].cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(4)]),
                    Cost::TapSource,
                ]);
            }),
            ("the put doesn't tap", |card| {
                card.abilities[1].cost = Cost::Mana(vec![ManaSymbol::Generic(3)]);
            }),
            ("the land enters untapped", |card| {
                if let E::PutFromHandOntoBattlefield { tapped, .. } =
                    &mut card.abilities[1].effects[0]
                {
                    *tapped = false;
                }
            }),
            ("the put is mandatory", |card| {
                if let E::PutFromHandOntoBattlefield { optional, .. } =
                    &mut card.abilities[1].effects[0]
                {
                    *optional = false;
                }
            }),
            ("the put takes two lands", |card| {
                if let E::PutFromHandOntoBattlefield { maximum, .. } =
                    &mut card.abilities[1].effects[0]
                {
                    *maximum = Some(2);
                }
            }),
            ("the put takes any permanent", |card| {
                if let E::PutFromHandOntoBattlefield { filter, .. } =
                    &mut card.abilities[1].effects[0]
                {
                    filter.card_types = vec![];
                }
            }),
            ("the put is gone", |card| {
                card.abilities.remove(1);
            }),
        ];
        edits.extend(draw_edits());
        edits
    } else if crate::ir::is_horizon_canopy_card(card) {
        draw_edits()
    } else if crate::ir::is_wooded_bastion_card(card) {
        fn filter_cost(card: &mut CardDefinition, index: usize, mana: Vec<ManaSymbol>) {
            card.abilities[index].cost = Cost::Composite(vec![Cost::Mana(mana), Cost::TapSource]);
        }
        vec![
            ("the colorless ability is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the colorless ability makes green", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("the green-green filter costs {G}", |card| {
                filter_cost(card, 1, vec![ManaSymbol::Green])
            }),
            ("the green-white filter costs {W}", |card| {
                filter_cost(card, 2, vec![ManaSymbol::White])
            }),
            ("the white-white filter costs {1}", |card| {
                filter_cost(card, 3, vec![ManaSymbol::Generic(1)])
            }),
            ("the green-green filter costs nothing but {T}", |card| {
                card.abilities[1].cost = Cost::TapSource;
            }),
            ("the green-white filter doesn't tap", |card| {
                card.abilities[2].cost = Cost::Mana(vec![ManaSymbol::HybridGreenWhite]);
            }),
            ("the green-green filter makes three", |card| {
                card.abilities[1].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 3,
                }];
            }),
            ("the green-white filter makes green-green", |card| {
                card.abilities[2].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 2,
                }];
            }),
            ("the white-white filter makes one white", |card| {
                card.abilities[3].effects = vec![E::AddMana {
                    mana: ManaSymbol::White,
                    amount: 1,
                }];
            }),
            ("the white-white filter is gone", |card| {
                card.abilities.remove(3);
            }),
            ("the filters are reordered", |card| {
                card.abilities.swap(1, 3);
            }),
        ]
    } else if crate::ir::is_sungrass_prairie_card(card) {
        vec![
            ("the mana ability costs {2}", |card| {
                card.abilities[0].cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(2)]),
                    Cost::TapSource,
                ]);
            }),
            ("the mana ability costs nothing but {T}", |card| {
                card.abilities[0].cost = Cost::TapSource;
            }),
            ("the mana ability costs {G}", |card| {
                card.abilities[0].cost =
                    Cost::Composite(vec![Cost::Mana(vec![ManaSymbol::Green]), Cost::TapSource]);
            }),
            ("the mana ability doesn't tap", |card| {
                card.abilities[0].cost = Cost::Mana(vec![ManaSymbol::Generic(1)]);
            }),
            ("the mana ability also pays one life", |card| {
                card.abilities[0].cost = Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(1)]),
                    Cost::TapSource,
                    Cost::PayLife(1),
                ]);
            }),
            ("the mana is only green", |card| {
                card.abilities[0].effects.pop();
            }),
            ("the mana is only white", |card| {
                card.abilities[0].effects.remove(0);
            }),
            ("the mana is green and red", |card| {
                card.abilities[0].effects[1] = E::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                };
            }),
            ("the mana is two green", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 2,
                }];
            }),
            ("the mana ability uses the stack", |card| {
                card.abilities[0].kind = AbilityKind::Activated;
            }),
            ("the mana ability is gone", |card| {
                card.abilities.clear();
            }),
        ]
    } else if crate::ir::is_reflecting_pool_card(card) {
        vec![
            ("the mana ability pays one life", |card| {
                card.abilities[0].cost = Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]);
            }),
            ("the mana ability doesn't tap", |card| {
                card.abilities[0].cost = Cost::None;
            }),
            ("the mana is any color", |card| {
                card.abilities[0].effects = vec![E::AddManaAnyColor { amount: 1 }];
            }),
            ("the mana is only colorless", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }];
            }),
            ("the mana is only green", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("the mana ability is gone", |card| {
                card.abilities.clear();
            }),
            ("the mana ability uses the stack", |card| {
                card.abilities[0].kind = AbilityKind::Activated;
            }),
            ("the mana ability adds two", |card| {
                card.abilities[0].effects = vec![
                    E::AddManaOfAnyTypeYourOtherLandsCouldProduce,
                    E::AddManaOfAnyTypeYourOtherLandsCouldProduce,
                ];
            }),
        ]
    } else if crate::ir::is_forsaken_monument_card(card) {
        vec![
            ("the anthem is +1/+1", |card| {
                card.abilities[0].effects = vec![E::BoostColorlessCreaturesYouControl {
                    power: 1,
                    toughness: 1,
                }];
            }),
            ("the anthem is +3/+3", |card| {
                card.abilities[0].effects = vec![E::BoostColorlessCreaturesYouControl {
                    power: 3,
                    toughness: 3,
                }];
            }),
            ("the anthem is +2/+0", |card| {
                card.abilities[0].effects = vec![E::BoostColorlessCreaturesYouControl {
                    power: 2,
                    toughness: 0,
                }];
            }),
            ("the anthem is gone", |card| {
                card.abilities.remove(0);
            }),
            ("the mana trigger is gone", |card| {
                card.abilities.remove(1);
            }),
            ("the mana trigger adds two", |card| {
                card.abilities[1].effects = vec![E::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 2,
                }];
            }),
            ("the mana trigger adds green", |card| {
                card.abilities[1].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("the mana trigger does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            (
                "the mana trigger is a tapped-for-mana self trigger",
                |card| {
                    if let Some(trigger) = &mut card.abilities[1].trigger {
                        trigger.event = TriggerEvent::PermanentTappedForMana;
                    }
                },
            ),
            ("the life trigger is gone", |card| {
                card.abilities.pop();
            }),
            ("the life trigger gains three", |card| {
                card.abilities[2].effects = vec![E::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 3,
                }];
            }),
            ("the life trigger gains one", |card| {
                card.abilities[2].effects = vec![E::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 1,
                }];
            }),
            ("the life trigger drains the opponent", |card| {
                card.abilities[2].effects = vec![E::ChangeLife {
                    player: AffectedPlayer::EachOpponent,
                    amount: -2,
                }];
            }),
            ("the life trigger is a creature-enters trigger", |card| {
                if let Some(trigger) = &mut card.abilities[2].trigger {
                    trigger.event = TriggerEvent::SpellCast;
                }
            }),
            ("the legendary supertype is gone", |card| {
                card.supertypes.clear();
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        if description == "the legendary supertype is gone" {
            structural(&mut mutations, card, description, edit);
        } else {
            behavioral(&mut mutations, card, description, edit);
        }
    }
    mutations
}

/// Mutations for Cosmic Cube (ward {1}, {3}, or {0}, no ward, the attack trigger gone, doing
/// nothing, on a single creature's attack instead, or looking at five or seven cards) and Rings
/// of Brighthearth (a {1} or {3} copy cost, a mandatory free copy, the trigger gone, on spells
/// cast instead, drawing a card or untapping instead of copying). Every one is behavioral: the
/// `cube_rings` scenarios attack, cast, target, activate, pay, and copy in a real world.
pub fn cube_rings_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Effect as E, ManaSymbol, TriggerEvent};
    type Edit = fn(&mut CardDefinition);
    fn ward_cost(card: &mut CardDefinition, amount: u8) {
        card.abilities[0].effects = vec![E::CounterTargetingObjectUnlessItsControllerPays {
            cost: Cost::Mana(vec![ManaSymbol::Generic(amount)]),
        }];
    }
    fn copy_cost(card: &mut CardDefinition, amount: u8) {
        card.abilities[0].effects = vec![E::DoIfCostPaid {
            cost: Cost::Mana(vec![ManaSymbol::Generic(amount)]),
            effect: Box::new(E::CopyTriggeringAbility),
        }];
    }
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_cosmic_cube_card(card) {
        vec![
            ("ward {1}", |card| ward_cost(card, 1)),
            ("ward {3}", |card| ward_cost(card, 3)),
            ("ward {0}", |card| ward_cost(card, 0)),
            ("no ward", |card| {
                card.abilities.remove(0);
            }),
            ("the attack trigger is gone", |card| {
                card.abilities.pop();
            }),
            ("the attack trigger does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("the trigger is a this-attacks trigger", |card| {
                if let Some(trigger) = &mut card.abilities[1].trigger {
                    trigger.event = TriggerEvent::Attacks;
                }
            }),
            ("look at five", |card| {
                card.abilities[1].effects =
                    vec![E::LookAtTopMayCastFreeByGreatestAttackingPower { count: 5 }];
            }),
            ("look at seven", |card| {
                card.abilities[1].effects =
                    vec![E::LookAtTopMayCastFreeByGreatestAttackingPower { count: 7 }];
            }),
            ("the attack trigger draws instead", |card| {
                card.abilities[1].effects = vec![E::DrawCards { amount: 1 }];
            }),
        ]
    } else if crate::ir::is_tyrranax_rex_card(card) {
        use crate::ir::Keyword;
        fn rex_ward(card: &mut CardDefinition, amount: u8) {
            card.abilities[2].effects = vec![E::CounterTargetingObjectUnlessItsControllerPays {
                cost: Cost::Mana(vec![ManaSymbol::Generic(amount)]),
            }];
        }
        fn rex_keyword(card: &mut CardDefinition, index: usize, keyword: Keyword) {
            card.abilities[index].effects = vec![E::StaticSourceKeyword { keyword }];
        }
        vec![
            ("Rex can be countered", |card| {
                card.abilities.remove(0);
            }),
            ("Rex has no trample", |card| {
                card.abilities.remove(1);
            }),
            ("Rex has flying instead of trample", |card| {
                rex_keyword(card, 1, Keyword::Flying)
            }),
            ("Rex has no haste", |card| {
                card.abilities.remove(3);
            }),
            ("Rex has first strike instead of haste", |card| {
                rex_keyword(card, 3, Keyword::FirstStrike)
            }),
            ("Rex has no toxic", |card| {
                card.abilities.pop();
            }),
            ("Rex has toxic 3", |card| {
                rex_keyword(card, 4, Keyword::Toxic(3))
            }),
            ("Rex has toxic 5", |card| {
                rex_keyword(card, 4, Keyword::Toxic(5))
            }),
            ("Rex has no ward", |card| {
                card.abilities.remove(2);
            }),
            ("Rex has ward {3}", |card| rex_ward(card, 3)),
            ("Rex has ward {5}", |card| rex_ward(card, 5)),
            ("Rex's ward does nothing", |card| {
                card.abilities[2].effects.clear();
            }),
            ("Rex is a 7/8", |card| card.power = 7),
            ("Rex is an 8/7", |card| card.toughness = 7),
            ("Rex costs one less generic", |card| {
                card.mana_cost[0] = ManaSymbol::Generic(3);
            }),
            ("Rex costs one more green", |card| {
                card.mana_cost.push(ManaSymbol::Green);
            }),
            ("Rex costs blue instead of green", |card| {
                *card.mana_cost.last_mut().expect("green symbol") = ManaSymbol::Blue;
            }),
        ]
    } else if crate::ir::is_rings_of_brighthearth_card(card) {
        vec![
            ("copy costs {1}", |card| copy_cost(card, 1)),
            ("copy costs {3}", |card| copy_cost(card, 3)),
            ("the copy is mandatory and free", |card| {
                card.abilities[0].effects = vec![E::CopyTriggeringAbility];
            }),
            ("the trigger is gone", |card| {
                card.abilities.clear();
            }),
            ("the trigger is on spells cast", |card| {
                if let Some(trigger) = &mut card.abilities[0].trigger {
                    trigger.event = TriggerEvent::SpellCast;
                }
            }),
            ("paying draws a card instead of copying", |card| {
                card.abilities[0].effects = vec![E::DoIfCostPaid {
                    cost: Cost::Mana(vec![ManaSymbol::Generic(2)]),
                    effect: Box::new(E::DrawCards { amount: 1 }),
                }];
            }),
            ("paying untaps instead of copying", |card| {
                card.abilities[0].effects = vec![E::DoIfCostPaid {
                    cost: Cost::Mana(vec![ManaSymbol::Generic(2)]),
                    effect: Box::new(E::UntapSource),
                }];
            }),
            ("the trigger does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Mole Module (menace gone or flying instead, crew 1 or 3, crew doing nothing
/// or untapping instead, the trigger on attacks or doing nothing, mill three or five, drawing
/// four instead, a 5/5 Vehicle) and Displaced Dinosaurs (6/7, 7/6, Elemental instead of
/// Dinosaur, the effect gone, a 6/6 Displaced, the effect made an activated ability). Every one is behavioral: the `vehicle_historic` scenarios crew,
/// block, deal damage, resolve, and put permanents onto the battlefield in a real world.
pub fn vehicle_historic_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Effect as E, Keyword, TriggerEvent};
    type Edit = fn(&mut CardDefinition);
    fn animation(card: &mut CardDefinition) -> &mut E {
        &mut card.abilities[0].effects[0]
    }
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_mole_module_card(card) {
        vec![
            ("Mole Module has no menace", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Mole Module has flying instead of menace", |card| {
                card.abilities[0].effects = vec![E::StaticSourceKeyword {
                    keyword: Keyword::Flying,
                }];
            }),
            ("crew 1", |card| {
                card.abilities[2].cost = Cost::CrewPower(1);
            }),
            ("crew 3", |card| {
                card.abilities[2].cost = Cost::CrewPower(3);
            }),
            ("crew does nothing", |card| {
                card.abilities[2].effects.clear();
            }),
            ("crew untaps the Vehicle instead", |card| {
                card.abilities[2].effects = vec![E::UntapSource];
            }),
            ("the mill trigger is an attack trigger", |card| {
                if let Some(trigger) = &mut card.abilities[1].trigger {
                    trigger.event = TriggerEvent::Attacks;
                }
            }),
            ("the mill trigger does nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("mill three", |card| {
                card.abilities[1].effects = vec![E::MillThenMayPutPermanentFromMilled { count: 3 }];
            }),
            ("mill five", |card| {
                card.abilities[1].effects = vec![E::MillThenMayPutPermanentFromMilled { count: 5 }];
            }),
            ("draw four instead of milling", |card| {
                card.abilities[1].effects = vec![E::DrawCards { amount: 4 }];
            }),
            ("Mole Module is 5/5", |card| {
                card.power = 5;
                card.toughness = 5;
            }),
        ]
    } else if crate::ir::is_displaced_dinosaurs_card(card) {
        vec![
            ("historic permanents enter as 6/7", |card| {
                if let E::HistoricEntersAsCreature { power, .. } = animation(card) {
                    *power = 6;
                }
            }),
            ("historic permanents enter as 7/6", |card| {
                if let E::HistoricEntersAsCreature { toughness, .. } = animation(card) {
                    *toughness = 6;
                }
            }),
            ("historic permanents become Elementals", |card| {
                if let E::HistoricEntersAsCreature { subtype, .. } = animation(card) {
                    *subtype = crate::ir::Subtype::Elemental;
                }
            }),
            ("Displaced Dinosaurs does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Displaced Dinosaurs is 6/6", |card| {
                card.power = 6;
                card.toughness = 6;
            }),
            ("the animation is an activated ability", |card| {
                card.abilities[0].kind = AbilityKind::Activated;
                card.abilities[0].cost = Cost::TapSource;
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for Yavimaya, Cradle of Growth (lands become Mountains instead, the effect gone,
/// the ability made non-static), Burgeoning (the put tapped, mandatory, unbounded, of any
/// permanent card or of creature cards, the trigger on any land entering or on your own land
/// plays, the effect gone), and Vandalblast (the target widened to any controller, narrowed to
/// your artifacts, or to creatures; the overload's cost changed both ways and recolored; the
/// overload destroying your artifacts too, creatures, or nothing; the overload targeting; the
/// normal spell destroying nothing). Every one is behavioral: the `land_trigger_overload`
/// scenarios tap, play, put, cast, and resolve in a real world.
pub fn land_trigger_overload_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{ControllerPredicate, Effect as E, TriggerEvent};
    type Edit = fn(&mut CardDefinition);
    fn put(card: &mut CardDefinition) -> &mut E {
        &mut card.abilities[0].effects[0]
    }
    fn overload_mana(card: &mut CardDefinition) -> &mut Vec<ManaSymbol> {
        match &mut card.abilities[1].cost {
            Cost::Mana(symbols) => symbols,
            _ => unreachable!("mutation source has an overload mana cost"),
        }
    }
    fn each_filter(card: &mut CardDefinition) -> &mut crate::ir::ObjectFilter {
        match &mut card.abilities[1].effects[0] {
            E::DestroyEach { filter } => filter,
            _ => unreachable!("mutation source destroys each"),
        }
    }
    let edits: Vec<(&'static str, Edit)> = if crate::ir::is_yavimaya_card(card) {
        vec![
            ("Yavimaya makes lands Mountains", |card| {
                card.abilities[0].effects[0] = E::AllLandsHaveBasicLandType {
                    subtype: crate::ir::Subtype::Mountain,
                };
            }),
            ("Yavimaya does nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Yavimaya's ability is activated", |card| {
                card.abilities[0].kind = AbilityKind::Activated;
                card.abilities[0].cost = Cost::TapSource;
            }),
            ("Yavimaya taps for green itself only", |card| {
                card.abilities[0] = crate::ir::forest_mana_ability();
            }),
        ]
    } else if crate::ir::is_burgeoning_card(card) {
        vec![
            ("Burgeoning puts the land tapped", |card| {
                if let E::PutFromHandOntoBattlefield { tapped, .. } = put(card) {
                    *tapped = true;
                }
            }),
            ("Burgeoning's put is mandatory", |card| {
                if let E::PutFromHandOntoBattlefield { optional, .. } = put(card) {
                    *optional = false;
                }
            }),
            ("Burgeoning puts every land", |card| {
                if let E::PutFromHandOntoBattlefield { maximum, .. } = put(card) {
                    *maximum = None;
                }
            }),
            ("Burgeoning puts two lands", |card| {
                if let E::PutFromHandOntoBattlefield { maximum, .. } = put(card) {
                    *maximum = Some(2);
                }
            }),
            ("Burgeoning puts any permanent card", |card| {
                if let E::PutFromHandOntoBattlefield { filter, .. } = put(card) {
                    filter.card_types.clear();
                }
            }),
            ("Burgeoning puts creature cards", |card| {
                if let E::PutFromHandOntoBattlefield { filter, .. } = put(card) {
                    filter.card_types = vec![CardType::Creature];
                }
            }),
            ("Burgeoning puts nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Burgeoning triggers on any permanent entering", |card| {
                if let Some(trigger) = &mut card.abilities[0].trigger {
                    trigger.event = TriggerEvent::EntersBattlefield;
                }
            }),
            ("Burgeoning triggers on land plays generally", |card| {
                if let Some(trigger) = &mut card.abilities[0].trigger {
                    trigger.event = TriggerEvent::LandPlayed;
                }
            }),
        ]
    } else if crate::ir::is_vandalblast_card(card) {
        vec![
            ("Vandalblast targets any artifact", |card| {
                card.abilities[0].targets[0].filter.controller = None;
            }),
            ("Vandalblast targets only your artifacts", |card| {
                card.abilities[0].targets[0].filter.controller = Some(ControllerPredicate::You);
            }),
            (
                "Vandalblast targets any permanent you don't control",
                |card| {
                    card.abilities[0].targets[0].filter.card_types.clear();
                },
            ),
            ("Vandalblast targets creatures", |card| {
                card.abilities[0].targets[0].filter.card_types = vec![CardType::Creature];
            }),
            ("Vandalblast destroys nothing", |card| {
                card.abilities[0].effects.clear();
            }),
            ("overload costs one generic less", |card| {
                overload_mana(card)[0] = ManaSymbol::Generic(3);
            }),
            ("overload costs one generic more", |card| {
                overload_mana(card)[0] = ManaSymbol::Generic(5);
            }),
            ("overload costs green", |card| {
                overload_mana(card)[1] = ManaSymbol::Green;
            }),
            ("overload costs no red", |card| {
                overload_mana(card).pop();
            }),
            ("overload destroys your artifacts too", |card| {
                each_filter(card).controller = None;
            }),
            ("overload destroys only your artifacts", |card| {
                each_filter(card).controller = Some(ControllerPredicate::You);
            }),
            (
                "overload destroys every permanent you don't control",
                |card| {
                    each_filter(card).card_types.clear();
                },
            ),
            ("overload destroys nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("overload targets like the normal spell", |card| {
                card.abilities[1].targets = card.abilities[0].targets.clone();
                card.abilities[1].effects = vec![E::DestroyTarget];
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for the local-ability-variable shapes: Aggravated Assault (each effect removed,
/// the phases doubled, the mana cost changed both ways and recolored, the activation made
/// unrestricted or targeted), Boseiju, Who Endures' channel (the legendary reduction dropped,
/// the reduced cost changed, each effect removed or reordered, the target filter widened to
/// basic lands, creatures, or any controller, the search swapped for the activator's own),
/// and Wild Growth (the bonus mana's color, amount, and recipient, the Aura's target widened,
/// its attachment or "Enchant land" removed). Ability-kind, composite-cost, condition, and
/// trigger-event swaps come from the generic families. Every one is behavioral: the
/// `phase_channel_aura` scenarios activate, channel, cast, attach, and tap in a real world.
pub fn phase_channel_aura_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{ControllerPredicate, Effect as E};
    type Edit = fn(&mut CardDefinition);
    fn channel_mana(card: &mut CardDefinition) -> &mut Vec<ManaSymbol> {
        match &mut card.abilities[1].cost {
            Cost::Composite(costs) => match &mut costs[0] {
                Cost::ManaReducedPerLegendaryCreature(symbols) => symbols,
                _ => unreachable!("mutation source has a reduced channel cost"),
            },
            _ => unreachable!("mutation source has a composite channel cost"),
        }
    }
    fn assault_mana(card: &mut CardDefinition) -> &mut Vec<ManaSymbol> {
        match &mut card.abilities[0].cost {
            Cost::Mana(symbols) => symbols,
            _ => unreachable!("mutation source has a mana cost"),
        }
    }
    fn bonus(card: &mut CardDefinition) -> (&mut ManaSymbol, &mut u8) {
        match &mut card.abilities[2].effects[0] {
            E::AddManaToEnchantedPermanentController { mana, amount } => (mana, amount),
            _ => unreachable!("mutation source adds mana to the enchanted controller"),
        }
    }
    let edits: Vec<(&'static str, Edit)> = if matches!(
        card.abilities.as_slice(),
        [ability] if crate::ir::is_aggravated_assault_ability(ability)
    ) {
        vec![
            ("Aggravated Assault untaps nothing", |card| {
                card.abilities[0].effects.remove(0);
            }),
            ("Aggravated Assault adds no phases", |card| {
                card.abilities[0].effects.remove(1);
            }),
            ("Aggravated Assault adds two phase pairs", |card| {
                card.abilities[0]
                    .effects
                    .push(E::AdditionalCombatAndMainPhase);
            }),
            ("Aggravated Assault costs one generic less", |card| {
                assault_mana(card)[0] = ManaSymbol::Generic(2);
            }),
            ("Aggravated Assault costs one generic more", |card| {
                assault_mana(card)[0] = ManaSymbol::Generic(4);
            }),
            ("Aggravated Assault costs one red less", |card| {
                assault_mana(card).pop();
            }),
            ("Aggravated Assault costs green", |card| {
                *assault_mana(card).last_mut().expect("red symbol") = ManaSymbol::Green;
            }),
            ("Aggravated Assault becomes a mana ability", |card| {
                card.abilities[0].kind = AbilityKind::Mana;
            }),
        ]
    } else if matches!(
        card.abilities.as_slice(),
        [_, channel] if crate::ir::is_boseiju_channel_ability(channel)
    ) {
        vec![
            ("channel cost is not reduced", |card| {
                let symbols = channel_mana(card).clone();
                if let Cost::Composite(costs) = &mut card.abilities[1].cost {
                    costs[0] = Cost::Mana(symbols);
                }
            }),
            ("channel costs one generic more", |card| {
                channel_mana(card)[0] = ManaSymbol::Generic(2);
            }),
            ("channel costs no generic", |card| {
                channel_mana(card).remove(0);
            }),
            ("channel costs black", |card| {
                channel_mana(card)[1] = ManaSymbol::Black;
            }),
            ("channel destroys nothing", |card| {
                card.abilities[1].effects.remove(0);
            }),
            ("channel offers no search", |card| {
                card.abilities[1].effects.remove(1);
            }),
            ("channel searches before destroying", |card| {
                card.abilities[1].effects.swap(0, 1);
            }),
            ("channel shuffles the target away instead", |card| {
                card.abilities[1].effects[0] = E::ShuffleTargetIntoOwnersLibrary;
            }),
            ("channel targets basic lands too", |card| {
                card.abilities[1].targets[0]
                    .filter
                    .land_alternative_nonbasic = false;
            }),
            ("channel targets creatures too", |card| {
                card.abilities[1].targets[0]
                    .filter
                    .card_types
                    .push(CardType::Creature);
            }),
            ("channel targets any controller", |card| {
                card.abilities[1].targets[0].filter.controller = None;
            }),
            ("channel targets only your permanents", |card| {
                card.abilities[1].targets[0].filter.controller = Some(ControllerPredicate::You);
            }),
            ("channel discards nothing", |card| {
                let symbols = channel_mana(card).clone();
                card.abilities[1].cost = Cost::ManaReducedPerLegendaryCreature(symbols);
            }),
        ]
    } else if crate::ir::is_sokenzan_card(card) {
        fn spirits(card: &mut CardDefinition) -> (&mut crate::ir::TokenDefinition, &mut u8) {
            match &mut card.abilities[1].effects[0] {
                E::CreateTokensWithHasteUntilEndOfTurn { token, amount } => (token, amount),
                _ => unreachable!("mutation source creates hasty tokens"),
            }
        }
        vec![
            ("Sokenzan's channel cost is not reduced", |card| {
                let symbols = channel_mana(card).clone();
                if let Cost::Composite(costs) = &mut card.abilities[1].cost {
                    costs[0] = Cost::Mana(symbols);
                }
            }),
            ("Sokenzan's channel costs one generic more", |card| {
                channel_mana(card)[0] = ManaSymbol::Generic(4);
            }),
            ("Sokenzan's channel costs one generic less", |card| {
                channel_mana(card)[0] = ManaSymbol::Generic(2);
            }),
            ("Sokenzan's channel costs no red", |card| {
                channel_mana(card).pop();
            }),
            ("Sokenzan's channel costs green", |card| {
                *channel_mana(card).last_mut().expect("red symbol") = ManaSymbol::Green;
            }),
            ("Sokenzan's channel discards nothing", |card| {
                let symbols = channel_mana(card).clone();
                card.abilities[1].cost = Cost::ManaReducedPerLegendaryCreature(symbols);
            }),
            ("Sokenzan's channel creates nothing", |card| {
                card.abilities[1].effects.clear();
            }),
            ("Sokenzan's channel creates one Spirit", |card| {
                *spirits(card).1 = 1
            }),
            ("Sokenzan's channel creates three Spirits", |card| {
                *spirits(card).1 = 3
            }),
            ("Sokenzan's Spirits have no haste", |card| {
                let (token, amount) = (spirits(card).0.clone(), *spirits(card).1);
                card.abilities[1].effects = vec![E::CreateToken { token, amount }];
            }),
            ("Sokenzan's Spirits are 2/2", |card| {
                let token = spirits(card).0;
                token.power = 2;
                token.toughness = 2;
            }),
            ("Sokenzan's Spirits are red", |card| {
                spirits(card).0.colors = vec![crate::ir::Color::Red];
            }),
            ("Sokenzan's Spirits are Goblins", |card| {
                spirits(card).0.subtypes = vec![crate::ir::Subtype::Named("Goblin".into())];
            }),
            ("Sokenzan taps for green", |card| {
                card.abilities[0].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("Sokenzan is a plain land with no channel", |card| {
                card.abilities.pop();
            }),
        ]
    } else if crate::ir::is_utopia_sprawl_card(card) {
        vec![
            ("Utopia Sprawl adds fixed red", |card| {
                card.abilities[3].effects = vec![E::AddManaToEnchantedPermanentController {
                    mana: ManaSymbol::Red,
                    amount: 1,
                }];
            }),
            ("Utopia Sprawl adds two of the chosen color", |card| {
                card.abilities[3].effects =
                    vec![E::AddManaOfChosenColorToEnchantedPermanentController { amount: 2 }];
            }),
            ("Utopia Sprawl's controller gets the mana", |card| {
                card.abilities[3].effects = vec![E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }];
            }),
            ("Utopia Sprawl adds no mana", |card| {
                card.abilities[3].effects.clear();
            }),
            ("Utopia Sprawl chooses no color", |card| {
                card.abilities.remove(2);
            }),
            ("Utopia Sprawl enchants any permanent", |card| {
                card.abilities[0].targets[0].filter.subtypes.clear();
            }),
            ("Utopia Sprawl enchants any land", |card| {
                let filter = &mut card.abilities[0].targets[0].filter;
                filter.subtypes.clear();
                filter.card_types = vec![CardType::Land];
            }),
            ("Utopia Sprawl enchants Forest creatures only", |card| {
                card.abilities[0].targets[0].filter.card_types = vec![CardType::Creature];
            }),
            ("Utopia Sprawl enchants only your Forests", |card| {
                card.abilities[0].targets[0].filter.controller = Some(ControllerPredicate::You);
            }),
            ("Utopia Sprawl does not attach", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Utopia Sprawl loses Enchant Forest", |card| {
                card.abilities.remove(1);
            }),
            (
                "Utopia Sprawl enchants a land instead of a Forest",
                |card| {
                    card.abilities[1].effects = vec![E::EnchantLand];
                },
            ),
            ("Utopia Sprawl targets nothing", |card| {
                card.abilities[0].targets.clear();
            }),
        ]
    } else if crate::ir::is_wild_growth_card(card) {
        vec![
            ("Wild Growth adds red", |card| {
                *bonus(card).0 = ManaSymbol::Red
            }),
            ("Wild Growth adds two", |card| *bonus(card).1 = 2),
            ("Wild Growth's controller gets the mana", |card| {
                card.abilities[2].effects[0] = E::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                };
            }),
            ("Wild Growth adds no mana", |card| {
                card.abilities[2].effects.clear();
            }),
            ("Wild Growth enchants any permanent", |card| {
                card.abilities[0].targets[0].filter.card_types.clear();
            }),
            ("Wild Growth enchants creatures", |card| {
                card.abilities[0].targets[0].filter.card_types = vec![CardType::Creature];
            }),
            ("Wild Growth enchants only your lands", |card| {
                card.abilities[0].targets[0].filter.controller = Some(ControllerPredicate::You);
            }),
            ("Wild Growth does not attach", |card| {
                card.abilities[0].effects.clear();
            }),
            ("Wild Growth loses Enchant land", |card| {
                card.abilities.remove(1);
            }),
            ("Wild Growth targets nothing", |card| {
                card.abilities[0].targets.clear();
            }),
        ]
    } else {
        return vec![];
    };
    let mut mutations = Vec::new();
    for (description, edit) in edits {
        behavioral(&mut mutations, card, description, edit);
    }
    mutations
}

/// Mutations for the utility-spell shapes (`ir::is_utility_spell`) and Krosan Grip's split
/// second: Heroic Intervention (each grant removed, the keywords changed or duplicated, the
/// spell becoming activated), Commune with Dinosaurs (the count both ways, the filter narrowed
/// to lands or Dinosaurs, widened to creatures or another subtype, emptied, the spell becoming
/// activated), and Krosan Grip (split second removed or made an activated ability, plus the
/// spell mutations from `spell_mutations`). Every one is behavioral: the `spells` scenarios
/// cast and resolve in a real world, probing keywords, targeting, zones, and library order.
pub fn utility_spell_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{CardTypeOrSubtypeFilter, Keyword, Subtype};
    type Edit = fn(&mut crate::ir::Ability);
    fn filter(ability: &mut crate::ir::Ability) -> &mut CardTypeOrSubtypeFilter {
        match &mut ability.effects[0] {
            Effect::LookAtTopCardsPickToHandRestToBottom { filter, .. } => filter,
            _ => unreachable!("mutation source looks at the top cards"),
        }
    }
    fn count(ability: &mut crate::ir::Ability) -> &mut u8 {
        match &mut ability.effects[0] {
            Effect::LookAtTopCardsPickToHandRestToBottom { count, .. } => count,
            _ => unreachable!("mutation source looks at the top cards"),
        }
    }
    fn grant(ability: &mut crate::ir::Ability, index: usize, keyword: Keyword) {
        ability.effects[index] =
            Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn { keyword };
    }
    let mut mutations = Vec::new();
    if crate::ir::is_krosan_grip_card(card) {
        behavioral(&mut mutations, card, "split second removed", |card| {
            card.abilities.remove(0);
        });
        behavioral(
            &mut mutations,
            card,
            "split second becomes an activated ability",
            |card| {
                card.abilities[0].kind = AbilityKind::Activated;
                card.abilities[0].cost = Cost::TapSource;
            },
        );
    }
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let edits: Vec<(&'static str, Edit)> = if crate::ir::is_heroic_intervention_spell(ability) {
            vec![
                ("no hexproof", |ability| {
                    ability.effects.remove(0);
                }),
                ("no indestructible", |ability| {
                    ability.effects.remove(1);
                }),
                ("haste instead of hexproof", |ability| {
                    grant(ability, 0, Keyword::Haste)
                }),
                ("trample instead of indestructible", |ability| {
                    grant(ability, 1, Keyword::Trample)
                }),
                ("hexproof twice", |ability| {
                    grant(ability, 1, Keyword::Hexproof)
                }),
                ("indestructible twice", |ability| {
                    grant(ability, 0, Keyword::Indestructible)
                }),
                ("flying instead of hexproof", |ability| {
                    grant(ability, 0, Keyword::Flying)
                }),
            ]
        } else if crate::ir::is_commune_with_dinosaurs_spell(ability) {
            vec![
                ("look at four cards", |ability| *count(ability) = 4),
                ("look at six cards", |ability| *count(ability) = 6),
                ("only lands", |ability| filter(ability).subtypes.clear()),
                ("only Dinosaurs", |ability| {
                    filter(ability).card_types.clear()
                }),
                ("creatures instead of lands", |ability| {
                    filter(ability).card_types = vec![CardType::Creature];
                }),
                ("another subtype", |ability| {
                    filter(ability).subtypes = vec![Subtype::Named("Dragon".into())];
                }),
                ("artifacts too", |ability| {
                    filter(ability).card_types.push(CardType::Artifact);
                }),
                ("matches nothing", |ability| {
                    let filter = filter(ability);
                    filter.card_types.clear();
                    filter.subtypes.clear();
                }),
            ]
        } else if crate::ir::is_raise_the_past_spell(ability) {
            fn maximum(ability: &mut crate::ir::Ability, value: u8) {
                ability.effects = vec![Effect::ReturnCreatureCardsFromGraveyardToBattlefield {
                    maximum_mana_value: value,
                }];
            }
            vec![
                ("mana value 1 or less", |ability| maximum(ability, 1)),
                ("mana value 3 or less", |ability| maximum(ability, 3)),
                ("mana value 0 or less", |ability| maximum(ability, 0)),
                ("returns nothing", |ability| {
                    ability.effects.clear();
                }),
                (
                    "returns one target creature card to hand instead",
                    |ability| {
                        ability.effects = vec![Effect::ReturnFromGraveyardToHandTarget];
                        ability.targets = vec![crate::ir::creature_permanent_target()];
                    },
                ),
            ]
        } else if crate::ir::is_vitalize_spell(ability) {
            vec![
                ("untaps nothing", |ability| {
                    ability.effects.clear();
                }),
                ("untaps one target instead", |ability| {
                    ability.effects = vec![Effect::UntapTarget];
                    ability.targets = vec![crate::ir::creature_permanent_target()];
                }),
                ("grants indestructible instead", |ability| {
                    ability.effects =
                        vec![Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                            keyword: Keyword::Indestructible,
                        }];
                }),
            ]
        } else {
            continue;
        };
        behavioral(
            &mut mutations,
            card,
            "spell ability becomes activated",
            move |card| {
                card.abilities[ability_index].kind = AbilityKind::Activated;
                card.abilities[ability_index].cost = Cost::TapSource;
            },
        );
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(&mut card.abilities[ability_index])
            });
        }
    }
    mutations
}

/// Mutations for the two X-sorcery shapes (`ir::is_x_spell`): Finale of Devastation (each
/// effect removed, their order, the threshold both ways, the boost or the haste removed, the
/// keyword changed, the searched card types narrowed to lands or widened to artifacts) and
/// Subterranean Tremors (each effect removed, the flying exception removed or changed, both
/// thresholds both ways, the destroyed type changed or limited to opponents' or token
/// artifacts, the token's amount, power, toughness, color, and subtype, and the token created
/// before the damage). Both also lose `{X}` from their cost and become activated. Every one is
/// behavioral: the `spells` scenarios cast with announced X values and resolve in a real
/// world.
pub fn x_spell_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Color, ControllerPredicate, Keyword};
    type Edit = fn(&mut crate::ir::Ability);
    fn nested(ability: &mut crate::ir::Ability, index: usize) -> (&mut u16, &mut Vec<Effect>) {
        match &mut ability.effects[index] {
            Effect::IfXAtLeast { threshold, effects } => (threshold, effects),
            _ => unreachable!("mutation source has an X threshold here"),
        }
    }
    fn destroy_filter(ability: &mut crate::ir::Ability) -> &mut crate::ir::PermanentFilter {
        match &mut nested(ability, 1).1[0] {
            Effect::DestroyAll { filter, .. } => filter,
            _ => unreachable!("mutation source destroys all artifacts"),
        }
    }
    fn lizard(ability: &mut crate::ir::Ability) -> (&mut crate::ir::TokenDefinition, &mut u8) {
        match &mut nested(ability, 2).1[0] {
            Effect::CreateToken { token, amount } => (token, amount),
            _ => unreachable!("mutation source creates a token"),
        }
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let edits: Vec<(&'static str, Edit)> = if crate::ir::is_finale_of_devastation_spell(ability)
        {
            vec![
                ("Finale searches nothing", |ability| {
                    ability.effects.remove(0);
                }),
                ("Finale never pumps", |ability| {
                    ability.effects.remove(1);
                }),
                ("pump before the search", |ability| {
                    ability.effects.swap(0, 1)
                }),
                ("threshold one lower", |ability| *nested(ability, 1).0 -= 1),
                ("threshold one higher", |ability| *nested(ability, 1).0 += 1),
                ("no +X/+X", |ability| {
                    nested(ability, 1).1.remove(0);
                }),
                ("no haste", |ability| {
                    nested(ability, 1).1.remove(1);
                }),
                ("trample instead of haste", |ability| {
                    nested(ability, 1).1[1] =
                        Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                            keyword: Keyword::Trample,
                        };
                }),
                ("search finds lands", |ability| {
                    ability.effects[0] = Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                        card_types: vec![CardType::Land],
                    };
                }),
                ("search also finds artifacts", |ability| {
                    ability.effects[0] = Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                        card_types: vec![CardType::Creature, CardType::Artifact],
                    };
                }),
            ]
        } else if crate::ir::is_subterranean_tremors_spell(ability) {
            vec![
                ("Tremors deals no damage", |ability| {
                    ability.effects.remove(0);
                }),
                ("Tremors destroys no artifacts", |ability| {
                    ability.effects.remove(1);
                }),
                ("Tremors creates no Lizard", |ability| {
                    ability.effects.remove(2);
                }),
                ("flyers are damaged too", |ability| {
                    ability.effects[0] = Effect::DamageEachCreatureX {
                        except_keyword: None,
                    };
                }),
                ("reach instead of flying is spared", |ability| {
                    ability.effects[0] = Effect::DamageEachCreatureX {
                        except_keyword: Some(Keyword::Reach),
                    };
                }),
                ("destroy threshold one lower", |ability| {
                    *nested(ability, 1).0 -= 1
                }),
                ("destroy threshold one higher", |ability| {
                    *nested(ability, 1).0 += 1
                }),
                ("Lizard threshold one lower", |ability| {
                    *nested(ability, 2).0 -= 1
                }),
                ("Lizard threshold one higher", |ability| {
                    *nested(ability, 2).0 += 1
                }),
                ("destroy all creatures instead", |ability| {
                    destroy_filter(ability).card_types = vec![CardType::Creature];
                }),
                ("destroy only opponents' artifacts", |ability| {
                    destroy_filter(ability).controller = ControllerPredicate::Opponent;
                }),
                ("destroy only artifact tokens", |ability| {
                    destroy_filter(ability).token = true;
                }),
                ("two Lizards", |ability| *lizard(ability).1 = 2),
                ("Lizard power", |ability| lizard(ability).0.power -= 1),
                ("Lizard toughness", |ability| {
                    lizard(ability).0.toughness += 1
                }),
                ("Lizard color", |ability| {
                    lizard(ability).0.colors = vec![Color::Green];
                }),
                ("Lizard subtype", |ability| {
                    lizard(ability).0.subtypes = vec![crate::ir::Subtype::Named("Beast".into())];
                }),
                ("Lizard before the damage", |ability| {
                    let token = ability.effects.remove(2);
                    ability.effects.insert(0, token);
                }),
            ]
        } else {
            continue;
        };
        behavioral(
            &mut mutations,
            card,
            "spell ability becomes activated",
            move |card| {
                card.abilities[ability_index].kind = AbilityKind::Activated;
                card.abilities[ability_index].cost = Cost::TapSource;
            },
        );
        behavioral(&mut mutations, card, "{X} removed from the cost", |card| {
            card.mana_cost.retain(|symbol| *symbol != ManaSymbol::X);
        });
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(&mut card.abilities[ability_index])
            });
        }
    }
    mutations
}

/// Mutations for the token-creating spell shapes: "Create N <token>" (`ir::is_token_spell`)
/// and "Create X <token>" with an optional indestructible grant (`ir::is_x_token_spell`): no
/// token, the amount (one fewer, one more, or a fixed count instead of X), the token's power,
/// toughness, color, and subtype, `{X}` dropped from the cost, the grant removed, reordered
/// before the tokens, or changed to another keyword, and the spell becoming an activated
/// ability. Every one is behavioral: the `spells` scenarios cast and resolve in a real world.
pub fn token_spell_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Color, Keyword};
    type Edit = fn(&mut crate::ir::Ability);
    fn token(ability: &mut crate::ir::Ability) -> &mut crate::ir::TokenDefinition {
        match &mut ability.effects[0] {
            Effect::CreateToken { token, .. } | Effect::CreateTokensByX { token } => token,
            _ => unreachable!("mutation source creates a token"),
        }
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let is_x = crate::ir::is_x_token_spell(ability);
        let mut edits: Vec<(&'static str, Edit)> = if crate::ir::is_token_spell(ability) {
            vec![
                ("one token fewer", |ability| {
                    if let Effect::CreateToken { amount, .. } = &mut ability.effects[0] {
                        *amount -= 1;
                    }
                }),
                ("one token more", |ability| {
                    if let Effect::CreateToken { amount, .. } = &mut ability.effects[0] {
                        *amount += 1;
                    }
                }),
            ]
        } else if is_x {
            vec![
                ("one token regardless of X", |ability| {
                    let created = token(ability).clone();
                    ability.effects[0] = Effect::CreateToken {
                        token: created,
                        amount: 1,
                    };
                }),
                ("two tokens regardless of X", |ability| {
                    let created = token(ability).clone();
                    ability.effects[0] = Effect::CreateToken {
                        token: created,
                        amount: 2,
                    };
                }),
            ]
        } else {
            continue;
        };
        edits.extend([
            (
                "creates no token",
                (|ability| {
                    ability.effects.remove(0);
                }) as Edit,
            ),
            ("token power", |ability| token(ability).power += 1),
            ("token toughness", |ability| token(ability).toughness += 1),
            ("token color", |ability| {
                token(ability).colors = vec![Color::Red];
            }),
            ("token subtype", |ability| {
                token(ability).subtypes = vec![crate::ir::Subtype::Named("Wolf".into())];
            }),
        ]);
        if ability.effects.len() == 2 {
            edits.extend([
                (
                    "no indestructible grant",
                    (|ability| {
                        ability.effects.remove(1);
                    }) as Edit,
                ),
                ("grant before the tokens", |ability| {
                    ability.effects.swap(0, 1)
                }),
                ("trample instead of indestructible", |ability| {
                    ability.effects[1] = Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                        keyword: Keyword::Trample,
                    };
                }),
            ]);
        }
        behavioral(
            &mut mutations,
            card,
            "spell ability becomes activated",
            move |card| {
                card.abilities[ability_index].kind = AbilityKind::Activated;
                card.abilities[ability_index].cost = Cost::TapSource;
            },
        );
        if is_x {
            behavioral(&mut mutations, card, "{X} removed from the cost", |card| {
                card.mana_cost.retain(|symbol| *symbol != ManaSymbol::X);
            });
        }
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(&mut card.abilities[ability_index])
            });
        }
    }
    mutations
}

/// Mutations for Halo Fountain (`ir::is_halo_fountain_card`): in each of its three abilities the
/// mana cost (a symbol dropped, a generic added, a color changed), the tap, the untap count (one
/// fewer, one more) or the untap itself, the activation timing, and the effect (the token's
/// amount, power, toughness, color, and subtype or its removal; the draw's amount or removal;
/// the win removed or replaced by a draw), plus the abilities swapped and the last removed.
/// Every one is behavioral: the costed scenarios activate and resolve in a real world.
pub fn halo_fountain_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Color, Condition};
    if !crate::ir::is_halo_fountain_card(card) {
        return vec![];
    }
    fn parts(card: &mut CardDefinition, index: usize) -> &mut Vec<Cost> {
        match &mut card.abilities[index].cost {
            Cost::Composite(parts) => parts,
            _ => unreachable!("mutation source has a composite cost"),
        }
    }
    fn mana(card: &mut CardDefinition, index: usize) -> &mut Vec<ManaSymbol> {
        match &mut parts(card, index)[0] {
            Cost::Mana(mana) => mana,
            _ => unreachable!("mutation source pays mana first"),
        }
    }
    let mut mutations = Vec::new();
    for index in 0..3 {
        behavioral(&mut mutations, card, "a mana symbol dropped", move |card| {
            mana(card, index).pop();
        });
        behavioral(&mut mutations, card, "generic mana added", move |card| {
            mana(card, index).push(ManaSymbol::Generic(1));
        });
        behavioral(&mut mutations, card, "mana color changed", move |card| {
            mana(card, index)[0] = ManaSymbol::Red;
        });
        behavioral(&mut mutations, card, "no tap cost", move |card| {
            parts(card, index).remove(1);
        });
        behavioral(&mut mutations, card, "no untap cost", move |card| {
            parts(card, index).pop();
        });
        behavioral(&mut mutations, card, "untap one fewer", move |card| {
            if let Cost::UntapTappedCreatures { count } = &mut parts(card, index)[2] {
                *count -= 1;
            }
        });
        behavioral(&mut mutations, card, "untap one more", move |card| {
            if let Cost::UntapTappedCreatures { count } = &mut parts(card, index)[2] {
                *count += 1;
            }
        });
        behavioral(
            &mut mutations,
            card,
            "activated only at sorcery speed",
            move |card| {
                card.abilities[index].activation_condition = Some(Condition::SorcerySpeed);
            },
        );
        behavioral(&mut mutations, card, "ability has no effect", move |card| {
            card.abilities[index].effects.clear();
        });
    }
    behavioral(&mut mutations, card, "two Citizen tokens", |card| {
        if let Effect::CreateToken { amount, .. } = &mut card.abilities[0].effects[0] {
            *amount = 2;
        }
    });
    behavioral(&mut mutations, card, "Citizen power", |card| {
        if let Effect::CreateToken { token, .. } = &mut card.abilities[0].effects[0] {
            token.power += 1;
        }
    });
    behavioral(&mut mutations, card, "Citizen toughness", |card| {
        if let Effect::CreateToken { token, .. } = &mut card.abilities[0].effects[0] {
            token.toughness += 1;
        }
    });
    behavioral(&mut mutations, card, "Citizen color", |card| {
        if let Effect::CreateToken { token, .. } = &mut card.abilities[0].effects[0] {
            token.colors = vec![Color::White];
        }
    });
    behavioral(&mut mutations, card, "Citizen subtype", |card| {
        if let Effect::CreateToken { token, .. } = &mut card.abilities[0].effects[0] {
            token.subtypes = vec![crate::ir::Subtype::Named("Human".into())];
        }
    });
    behavioral(&mut mutations, card, "draw two", |card| {
        card.abilities[1].effects = vec![Effect::DrawCards { amount: 2 }];
    });
    behavioral(&mut mutations, card, "win replaced by a draw", |card| {
        card.abilities[2].effects = vec![Effect::DrawCards { amount: 1 }];
    });
    behavioral(&mut mutations, card, "abilities swapped", |card| {
        card.abilities.swap(1, 2);
    });
    behavioral(&mut mutations, card, "the win is gone", |card| {
        card.abilities.pop();
    });
    mutations
}

/// Mutations for the three removal-instant shapes (`ir::is_removal_spell`): Beast Within (each
/// effect removed, their order, the token's recipient becoming the caster via a plain
/// `CreateToken`, the token's amount, power, toughness, color, and subtype, and narrowed
/// target filters), Abrade (mode order, a mode removed, damage amount both ways, widened
/// target filters, the destroy mode dealing damage, always the damage mode), and Chaos Warp
/// (each effect removed, their order, the shuffle replaced by destruction, narrowed target
/// filters). The structural mana-cost mutation comes from the generic family.
/// Every one is behavioral: the `spells` scenarios cast and resolve in a real world.
pub fn spell_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Color, ControllerPredicate};
    type Edit = fn(&mut crate::ir::Ability);
    fn modes(ability: &mut crate::ir::Ability) -> &mut Vec<crate::ir::AbilityMode> {
        match &mut ability.effects[0] {
            Effect::Modal { modes } => modes,
            _ => unreachable!("mutation source is modal"),
        }
    }
    fn token(ability: &mut crate::ir::Ability) -> &mut crate::ir::TokenDefinition {
        match &mut ability.effects[1] {
            Effect::CreateTokenForTargetController { token, .. } => token,
            _ => unreachable!("mutation source creates a token"),
        }
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let edits: Vec<(&'static str, Edit)> = if crate::ir::is_destroy_and_beast_spell(ability) {
            vec![
                ("Beast Within destroys nothing", |ability| {
                    ability.effects.remove(0);
                }),
                ("Beast Within creates no token", |ability| {
                    ability.effects.remove(1);
                }),
                ("token is created before the destruction", |ability| {
                    ability.effects.swap(0, 1);
                }),
                ("the caster creates the token", |ability| {
                    if let Effect::CreateTokenForTargetController { token, amount } =
                        ability.effects[1].clone()
                    {
                        ability.effects[1] = Effect::CreateToken { token, amount };
                    }
                }),
                ("two tokens", |ability| {
                    if let Effect::CreateTokenForTargetController { amount, .. } =
                        &mut ability.effects[1]
                    {
                        *amount = 2;
                    }
                }),
                ("token power", |ability| token(ability).power += 1),
                ("token toughness", |ability| token(ability).toughness -= 1),
                ("token color", |ability| {
                    token(ability).colors = vec![Color::Red];
                }),
                ("token subtype", |ability| {
                    token(ability).subtypes = vec![crate::ir::Subtype::Named("Wolf".into())];
                }),
                ("target only creatures", |ability| {
                    ability.targets[0].filter.card_types = vec![CardType::Creature];
                }),
                ("target only opponents' permanents", |ability| {
                    ability.targets[0].filter.controller = Some(ControllerPredicate::Opponent);
                }),
                ("target only nontoken permanents", |ability| {
                    ability.targets[0].filter.token = Some(false);
                }),
            ]
        } else if crate::ir::is_modal_damage_or_destroy_artifact_spell(ability) {
            vec![
                ("swap the two modes", |ability| modes(ability).swap(0, 1)),
                ("remove the destroy mode", |ability| {
                    modes(ability).pop();
                }),
                ("more damage", |ability| {
                    if let Effect::DealDamageToTarget { amount } = &mut modes(ability)[0].effects[0]
                    {
                        *amount += 1;
                    }
                }),
                ("less damage", |ability| {
                    if let Effect::DealDamageToTarget { amount } = &mut modes(ability)[0].effects[0]
                    {
                        *amount -= 1;
                    }
                }),
                ("damage targets any permanent", |ability| {
                    modes(ability)[0].targets[0].filter.card_types.clear();
                }),
                ("destroy targets any permanent", |ability| {
                    modes(ability)[1].targets[0].filter.card_types.clear();
                }),
                ("destroy targets creatures", |ability| {
                    modes(ability)[1].targets[0].filter.card_types = vec![CardType::Creature];
                }),
                ("damage only opponents' creatures", |ability| {
                    modes(ability)[0].targets[0].filter.controller =
                        Some(ControllerPredicate::Opponent);
                }),
                ("destroy only opponents' artifacts", |ability| {
                    modes(ability)[1].targets[0].filter.controller =
                        Some(ControllerPredicate::Opponent);
                }),
                ("destroy mode deals damage", |ability| {
                    modes(ability)[1].effects = vec![Effect::DealDamageToTarget { amount: 3 }];
                }),
                ("Abrade always deals damage", |ability| {
                    let damage = modes(ability)[0].clone();
                    ability.targets = damage.targets;
                    ability.effects = damage.effects;
                }),
            ]
        } else if crate::ir::is_chaos_warp_spell(ability) {
            vec![
                ("Chaos Warp does not shuffle", |ability| {
                    ability.effects.remove(0);
                }),
                ("Chaos Warp reveals nothing", |ability| {
                    ability.effects.remove(1);
                }),
                ("reveal before the shuffle", |ability| {
                    ability.effects.swap(0, 1);
                }),
                ("destroy instead of shuffle", |ability| {
                    ability.effects[0] = Effect::DestroyTarget;
                }),
                ("target only creatures", |ability| {
                    ability.targets[0].filter.card_types = vec![CardType::Creature];
                }),
                ("target only opponents' permanents", |ability| {
                    ability.targets[0].filter.controller = Some(ControllerPredicate::Opponent);
                }),
                ("target only nontoken permanents", |ability| {
                    ability.targets[0].filter.token = Some(false);
                }),
            ]
        } else if crate::ir::is_exile_removal_spell(ability) {
            let mut edits: Vec<(&'static str, Edit)> = vec![
                ("target any permanent", |ability| {
                    ability.targets[0].filter.card_types.clear();
                }),
                ("target only opponents' creatures", |ability| {
                    ability.targets[0].filter.controller = Some(ControllerPredicate::Opponent);
                }),
                ("target only nontoken creatures", |ability| {
                    ability.targets[0].filter.token = Some(false);
                }),
            ];
            if ability.effects == [Effect::ExileTargetControllerGainsLifeEqualPower] {
                edits.extend([
                    (
                        "Swords gains no life",
                        (|ability| {
                            ability.effects = vec![Effect::ExileTarget];
                        }) as Edit,
                    ),
                    ("Swords destroys instead of exiling", |ability| {
                        ability.effects = vec![Effect::DestroyTarget];
                    }),
                    (
                        "Swords lets the controller fetch a basic instead",
                        |ability| {
                            ability.effects = vec![
                                Effect::ExileTarget,
                                Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped,
                            ];
                        },
                    ),
                ]);
            } else {
                edits.extend([
                    (
                        "Path offers no search",
                        (|ability| {
                            ability.effects.remove(1);
                        }) as Edit,
                    ),
                    ("Path destroys instead of exiling", |ability| {
                        ability.effects[0] = Effect::DestroyTarget;
                    }),
                    ("Path exiles nothing", |ability| {
                        ability.effects.remove(0);
                    }),
                    ("Path gains life instead of searching", |ability| {
                        ability.effects = vec![Effect::ExileTargetControllerGainsLifeEqualPower];
                    }),
                ]);
            }
            edits
        } else if crate::ir::is_krosan_grip_spell(ability) {
            vec![
                ("Grip destroys nothing", |ability| {
                    ability.effects.remove(0);
                }),
                ("shuffle instead of destroy", |ability| {
                    ability.effects[0] = Effect::ShuffleTargetIntoOwnersLibrary;
                }),
                ("target only artifacts", |ability| {
                    ability.targets[0].filter.card_types = vec![CardType::Artifact];
                }),
                ("target only enchantments", |ability| {
                    ability.targets[0].filter.card_types = vec![CardType::Enchantment];
                }),
                ("target creatures too", |ability| {
                    ability.targets[0]
                        .filter
                        .card_types
                        .push(CardType::Creature);
                }),
                ("target any permanent", |ability| {
                    ability.targets[0].filter.card_types.clear();
                }),
                ("target only opponents' permanents", |ability| {
                    ability.targets[0].filter.controller = Some(ControllerPredicate::Opponent);
                }),
                ("target only nontoken permanents", |ability| {
                    ability.targets[0].filter.token = Some(false);
                }),
            ]
        } else {
            continue;
        };
        behavioral(
            &mut mutations,
            card,
            "spell ability becomes activated",
            move |card| {
                card.abilities[ability_index].kind = AbilityKind::Activated;
                card.abilities[ability_index].cost = Cost::TapSource;
            },
        );
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(&mut card.abilities[ability_index])
            });
        }
    }
    mutations
}

/// Mutations for the ETB-draw slice's shapes: the unconditional ETB draw (amount, an added
/// intervening-if), Coveted Jewel's attack trigger (draw amount, drawing player, control
/// change and its recipient, untap, removal), The Mightstone and Weakstone's modal ETB (mode
/// order, mode removal, draw amount, boost power and toughness, target filter, the choice
/// itself), and Powerstone mana (restriction, amount). Event swaps, ability-kind, and cost
/// mutations come from the generic families. Every one is behavioral: the `etb_draw`
/// scenarios enter, attack, choose modes, and spend mana in a real world.
pub fn etb_draw_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Condition, ManaRestriction};
    type Edit = fn(&mut crate::ir::Ability);
    fn modes(ability: &mut crate::ir::Ability) -> &mut Vec<crate::ir::AbilityMode> {
        match &mut ability.effects[0] {
            Effect::Modal { modes } => modes,
            _ => unreachable!("mutation source is modal"),
        }
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let unconditional_draw = ability.kind == AbilityKind::Triggered
            && ability.trigger.as_ref().is_some_and(|trigger| {
                trigger.event == TriggerEvent::EntersBattlefield && trigger.condition.is_none()
            })
            && matches!(ability.effects.as_slice(), [Effect::DrawCards { .. }]);
        let edits: Vec<(&'static str, Edit)> = if unconditional_draw {
            vec![
                ("change ETB draw amount", |ability| {
                    if let Effect::DrawCards { amount } = &mut ability.effects[0] {
                        *amount += 1;
                    }
                }),
                (
                    "add a ferocious intervening-if to the ETB draw",
                    |ability| {
                        ability.trigger.as_mut().expect("trigger").condition =
                            Some(Condition::ControlsCreatureWithPowerAtLeast(4));
                    },
                ),
            ]
        } else if crate::ir::is_attack_steal_trigger(ability) {
            vec![
                ("change attack-trigger draw amount", |ability| {
                    if let Effect::PlayerDrawsCards { amount, .. } = &mut ability.effects[0] {
                        *amount += 1;
                    }
                }),
                (
                    "trigger controller draws instead of the attacker",
                    |ability| {
                        if let Effect::PlayerDrawsCards { player, .. } = &mut ability.effects[0] {
                            *player = AffectedPlayer::Controller;
                        }
                    },
                ),
                ("attacker does not gain control", |ability| {
                    ability.effects.remove(1);
                }),
                ("trigger controller keeps control", |ability| {
                    ability.effects[1] = Effect::GainControlOfSource {
                        player: AffectedPlayer::Controller,
                    };
                }),
                ("source is not untapped", |ability| {
                    ability.effects.remove(2);
                }),
                ("attacker draws nothing", |ability| {
                    ability.effects.remove(0);
                }),
            ]
        } else if crate::ir::is_modal_draw_or_boost_trigger(ability) {
            vec![
                ("swap the two modes", |ability| modes(ability).swap(0, 1)),
                ("remove the boost mode", |ability| {
                    modes(ability).pop();
                }),
                ("change modal draw amount", |ability| {
                    if let Effect::DrawCards { amount } = &mut modes(ability)[0].effects[0] {
                        *amount += 1;
                    }
                }),
                ("change boost power", |ability| {
                    if let Effect::BoostTarget { power, .. } = &mut modes(ability)[1].effects[0] {
                        *power += 1;
                    }
                }),
                ("change boost toughness", |ability| {
                    if let Effect::BoostTarget { toughness, .. } = &mut modes(ability)[1].effects[0]
                    {
                        *toughness += 1;
                    }
                }),
                ("boost only targets opponents' creatures", |ability| {
                    modes(ability)[1].targets[0].filter.controller =
                        Some(crate::ir::ControllerPredicate::Opponent);
                }),
                ("boost targets any permanent", |ability| {
                    modes(ability)[1].targets[0].filter.card_types.clear();
                }),
                ("modal ETB always draws", |ability| {
                    let draw = modes(ability)[0].effects.clone();
                    ability.effects = draw;
                }),
            ]
        } else if crate::ir::is_restricted_mana_ability(ability) {
            vec![
                ("Powerstone mana is unrestricted", |ability| {
                    if let Effect::AddRestrictedMana { mana, amount, .. } = ability.effects[0] {
                        ability.effects[0] = Effect::AddMana { mana, amount };
                    }
                }),
                ("change restricted mana amount", |ability| {
                    if let Effect::AddRestrictedMana {
                        amount,
                        restriction: ManaRestriction::NoNonartifactSpells,
                        ..
                    } = &mut ability.effects[0]
                    {
                        *amount += 1;
                    }
                }),
            ]
        } else {
            continue;
        };
        if ability.kind == AbilityKind::Triggered {
            behavioral(
                &mut mutations,
                card,
                "remove the ETB-draw-family trigger",
                move |card| {
                    card.abilities.remove(ability_index);
                },
            );
        }
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(&mut card.abilities[ability_index])
            });
        }
    }
    mutations
}

/// Mutations for Inventors' Fair's metalcraft shapes: the upkeep life gain (threshold both
/// ways, intervening-if removal, trigger scope, life amount and sign, life recipient) and the
/// tutor's activation restriction (threshold both ways, a different condition). Restriction
/// removal, event, cost, and search mutations come from the generic families. Every one is
/// behavioral.
pub fn metalcraft_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Condition, TriggerScope};
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        if let Some(trigger) = &ability.trigger
            && let Some(Condition::ControlsArtifactsAtLeast(count)) = trigger.condition
            && let [Effect::ChangeLife { amount, .. }] = ability.effects.as_slice()
        {
            let amount = *amount;
            let with_condition = |condition: Option<Condition>| {
                move |card: &mut CardDefinition| {
                    card.abilities[ability_index]
                        .trigger
                        .as_mut()
                        .expect("mutation source has a trigger")
                        .condition = condition;
                }
            };
            if count > 1 {
                behavioral(
                    &mut mutations,
                    card,
                    "lower metalcraft upkeep threshold",
                    with_condition(Some(Condition::ControlsArtifactsAtLeast(count - 1))),
                );
            }
            behavioral(
                &mut mutations,
                card,
                "raise metalcraft upkeep threshold",
                with_condition(Some(Condition::ControlsArtifactsAtLeast(
                    count.saturating_add(1),
                ))),
            );
            behavioral(
                &mut mutations,
                card,
                "remove metalcraft intervening-if",
                with_condition(None),
            );
            behavioral(
                &mut mutations,
                card,
                "metalcraft upkeep triggers on every player's upkeep",
                move |card| {
                    card.abilities[ability_index]
                        .trigger
                        .as_mut()
                        .expect("mutation source has a trigger")
                        .scope = TriggerScope::EachPlayer;
                },
            );
            for (description, player, changed) in [
                (
                    "metalcraft upkeep gains more life",
                    AffectedPlayer::Controller,
                    amount.saturating_add(1),
                ),
                (
                    "metalcraft upkeep loses life instead",
                    AffectedPlayer::Controller,
                    -amount,
                ),
                (
                    "metalcraft upkeep gives life to opponents",
                    AffectedPlayer::EachOpponent,
                    amount,
                ),
            ] {
                behavioral(&mut mutations, card, description, move |card| {
                    card.abilities[ability_index].effects[0] = Effect::ChangeLife {
                        player,
                        amount: changed,
                    };
                });
            }
        }
        if ability.kind == AbilityKind::Activated
            && let Some(Condition::ControlsArtifactsAtLeast(count)) = ability.activation_condition
        {
            let with_count = |count: u8| {
                move |card: &mut CardDefinition| {
                    card.abilities[ability_index].activation_condition =
                        Some(Condition::ControlsArtifactsAtLeast(count));
                }
            };
            if count > 1 {
                behavioral(
                    &mut mutations,
                    card,
                    "lower metalcraft activation threshold",
                    with_count(count - 1),
                );
            }
            behavioral(
                &mut mutations,
                card,
                "raise metalcraft activation threshold",
                with_count(count.saturating_add(1)),
            );
            behavioral(
                &mut mutations,
                card,
                "metalcraft restriction becomes ferocious",
                move |card| {
                    card.abilities[ability_index].activation_condition =
                        Some(Condition::ControlsCreatureWithPowerAtLeast(1));
                },
            );
        }
    }
    mutations
}

/// Mutations for Garruk's Uprising's shapes: the ferocious ETB draw (threshold, intervening-if,
/// amount, event), the controlled creature-enters draw (threshold, amount, event, an added
/// intervening-if, removal), and the controlled creature keyword grant (keyword, controller,
/// kind, removal). The generic ETB event swaps and removal come from
/// `triggered_step_mutations`. Every one is behavioral.
pub fn uprising_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Condition, ControllerPredicate};
    fn draw_amount_mut(card: &mut CardDefinition, ability_index: usize) -> &mut u8 {
        match &mut card.abilities[ability_index].effects[0] {
            Effect::DrawCards { amount } => amount,
            _ => unreachable!("mutation source draws"),
        }
    }
    fn trigger_mut(card: &mut CardDefinition, ability_index: usize) -> &mut crate::ir::Trigger {
        card.abilities[ability_index]
            .trigger
            .as_mut()
            .expect("mutation source has a trigger")
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let draws = matches!(ability.effects.as_slice(), [Effect::DrawCards { .. }]);
        if let Some(trigger) = &ability.trigger
            && draws
        {
            match (trigger.event, &trigger.condition) {
                (
                    TriggerEvent::EntersBattlefield,
                    Some(Condition::ControlsCreatureWithPowerAtLeast(power)),
                ) => {
                    let power = *power;
                    if power > 1 {
                        behavioral(
                            &mut mutations,
                            card,
                            "lower ferocious threshold",
                            move |card| {
                                trigger_mut(card, ability_index).condition =
                                    Some(Condition::ControlsCreatureWithPowerAtLeast(power - 1));
                            },
                        );
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "raise ferocious threshold",
                        move |card| {
                            trigger_mut(card, ability_index).condition =
                                Some(Condition::ControlsCreatureWithPowerAtLeast(
                                    power.saturating_add(1),
                                ));
                        },
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "remove ferocious intervening-if",
                        move |card| trigger_mut(card, ability_index).condition = None,
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "ferocious ETB draws more",
                        move |card| *draw_amount_mut(card, ability_index) += 1,
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "ferocious ETB becomes creature-enters trigger",
                        move |card| {
                            let trigger = trigger_mut(card, ability_index);
                            trigger.event = TriggerEvent::ControlledCreatureEnters {
                                minimum_power: power,
                            };
                            trigger.condition = None;
                        },
                    );
                }
                (TriggerEvent::ControlledCreatureEnters { minimum_power }, None) => {
                    let with_power = |power: u8| {
                        move |card: &mut CardDefinition| {
                            trigger_mut(card, ability_index).event =
                                TriggerEvent::ControlledCreatureEnters {
                                    minimum_power: power,
                                };
                        }
                    };
                    if minimum_power > 1 {
                        behavioral(
                            &mut mutations,
                            card,
                            "lower creature-enters threshold",
                            with_power(minimum_power - 1),
                        );
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "raise creature-enters threshold",
                        with_power(minimum_power.saturating_add(1)),
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "creature-enters draws more",
                        move |card| *draw_amount_mut(card, ability_index) += 1,
                    );
                    for (description, event) in [
                        (
                            "creature-enters becomes an ETB trigger",
                            TriggerEvent::EntersBattlefield,
                        ),
                        (
                            "creature-enters fires at upkeep instead",
                            TriggerEvent::Upkeep,
                        ),
                    ] {
                        behavioral(&mut mutations, card, description, move |card| {
                            trigger_mut(card, ability_index).event = event;
                        });
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "creature-enters gains a ferocious intervening-if",
                        move |card| {
                            trigger_mut(card, ability_index).condition =
                                Some(Condition::ControlsCreatureWithPowerAtLeast(minimum_power));
                        },
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "remove creature-enters trigger",
                        move |card| {
                            card.abilities.remove(ability_index);
                        },
                    );
                }
                _ => {}
            }
        }
        if let [
            Effect::GrantKeywordToCreatures {
                keyword,
                controller,
            },
        ] = ability.effects.as_slice()
        {
            let (keyword, controller) = (*keyword, *controller);
            let with = |keyword: Keyword, controller: ControllerPredicate| {
                move |card: &mut CardDefinition| {
                    card.abilities[ability_index].effects[0] = Effect::GrantKeywordToCreatures {
                        keyword,
                        controller,
                    };
                }
            };
            let other_keyword = if keyword == Keyword::Trample {
                Keyword::Flying
            } else {
                Keyword::Trample
            };
            behavioral(
                &mut mutations,
                card,
                "change granted keyword",
                with(other_keyword, controller),
            );
            for (description, replacement) in [
                ("grant keyword to every creature", ControllerPredicate::Any),
                (
                    "grant keyword to opponents' creatures",
                    ControllerPredicate::Opponent,
                ),
                (
                    "grant keyword to your creatures only",
                    ControllerPredicate::You,
                ),
            ] {
                if replacement != controller {
                    behavioral(
                        &mut mutations,
                        card,
                        description,
                        with(keyword, replacement),
                    );
                }
            }
            behavioral(
                &mut mutations,
                card,
                "remove creature keyword grant",
                move |card| {
                    card.abilities.remove(ability_index);
                },
            );
            behavioral(
                &mut mutations,
                card,
                "make creature keyword grant activated",
                move |card| {
                    card.abilities[ability_index].kind = AbilityKind::Activated;
                    card.abilities[ability_index].cost = Cost::TapSource;
                },
            );
        }
        // Akroma's Memorial: a set of keywords granted to the same creatures. Each keyword is
        // dropped and replaced individually (protection also changes color), the controller
        // is changed for the whole set, and the static is removed or made activated.
        if ability.effects.len() > 1 && crate::ir::is_keyword_grant_set(&ability.effects) {
            let Effect::GrantKeywordToCreatures { controller, .. } = ability.effects[0] else {
                unreachable!("is_keyword_grant_set checked every effect");
            };
            let granted: Vec<Keyword> = ability
                .effects
                .iter()
                .filter_map(|effect| match effect {
                    Effect::GrantKeywordToCreatures { keyword, .. } => Some(*keyword),
                    _ => None,
                })
                .collect();
            for (effect_index, keyword) in granted.iter().copied().enumerate() {
                behavioral(
                    &mut mutations,
                    card,
                    "drop one granted keyword",
                    move |card| {
                        card.abilities[ability_index].effects.remove(effect_index);
                    },
                );
                let replacement = match keyword {
                    Keyword::ProtectionFrom(_) => [
                        crate::ir::Color::White,
                        crate::ir::Color::Blue,
                        crate::ir::Color::Green,
                        crate::ir::Color::Black,
                        crate::ir::Color::Red,
                    ]
                    .into_iter()
                    .map(Keyword::ProtectionFrom)
                    .find(|candidate| !granted.contains(candidate)),
                    _ => [Keyword::Reach, Keyword::Indestructible]
                        .into_iter()
                        .find(|candidate| !granted.contains(candidate)),
                };
                if let Some(replacement) = replacement {
                    behavioral(
                        &mut mutations,
                        card,
                        "change one granted keyword",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::GrantKeywordToCreatures {
                                    keyword: replacement,
                                    controller,
                                };
                        },
                    );
                }
            }
            for (description, replacement) in [
                (
                    "grant keyword set to every creature",
                    ControllerPredicate::Any,
                ),
                (
                    "grant keyword set to opponents' creatures",
                    ControllerPredicate::Opponent,
                ),
            ] {
                if replacement != controller {
                    behavioral(&mut mutations, card, description, move |card| {
                        for effect in &mut card.abilities[ability_index].effects {
                            if let Effect::GrantKeywordToCreatures { controller, .. } = effect {
                                *controller = replacement;
                            }
                        }
                    });
                }
            }
            behavioral(
                &mut mutations,
                card,
                "remove creature keyword set grant",
                move |card| {
                    card.abilities.remove(ability_index);
                },
            );
            behavioral(
                &mut mutations,
                card,
                "make creature keyword set grant activated",
                move |card| {
                    card.abilities[ability_index].kind = AbilityKind::Activated;
                    card.abilities[ability_index].cost = Cost::TapSource;
                },
            );
        }
    }
    mutations
}

/// Mutations for Bootleggers' Stash's "lands you control have '{T}: Create a Treasure
/// token'" grant: the static itself, the granted ability (stack use, cost, token count), and
/// the Treasure (its sacrifice cost, mana, stack use, and types). Every one is behavioral:
/// the Stash scenarios activate granted abilities and sacrifice Treasures in a real world.
pub fn land_grant_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    /// Edit the card's land grant at the given ability index.
    type LandGrantEdit = fn(&mut CardDefinition, usize);
    use crate::ir::TokenDefinition;
    fn granted(card: &mut CardDefinition, ability_index: usize) -> &mut crate::ir::Ability {
        match &mut card.abilities[ability_index].effects[0] {
            Effect::GrantAbilityToControlledLands { ability } => ability,
            _ => unreachable!("mutation source is a land ability grant"),
        }
    }
    fn token(card: &mut CardDefinition, ability_index: usize) -> &mut TokenDefinition {
        match &mut granted(card, ability_index).effects[0] {
            Effect::CreateToken { token, .. } => token,
            _ => unreachable!("granted ability creates a token"),
        }
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let [Effect::GrantAbilityToControlledLands { ability: grant }] = ability.effects.as_slice()
        else {
            continue;
        };
        if !crate::ir::is_land_treasure_ability(grant) {
            continue;
        }
        let edits: [(&'static str, LandGrantEdit); 11] = [
            ("remove land ability grant", |card, index| {
                card.abilities.remove(index);
            }),
            ("make land ability grant activated", |card, index| {
                card.abilities[index].kind = AbilityKind::Activated;
                card.abilities[index].cost = Cost::TapSource;
            }),
            ("granted ability becomes a mana ability", |card, index| {
                granted(card, index).kind = AbilityKind::Mana;
            }),
            ("granted ability costs nothing", |card, index| {
                granted(card, index).cost = Cost::None;
            }),
            ("granted ability also sacrifices the land", |card, index| {
                granted(card, index).cost =
                    Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource]);
            }),
            ("granted ability creates two Treasures", |card, index| {
                if let Effect::CreateToken { amount, .. } = &mut granted(card, index).effects[0] {
                    *amount = 2;
                }
            }),
            ("Treasure is not sacrificed for mana", |card, index| {
                token(card, index).abilities[0].cost = Cost::TapSource;
            }),
            ("Treasure makes only colorless mana", |card, index| {
                token(card, index).abilities[0].effects = vec![Effect::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }];
            }),
            ("Treasure makes two mana", |card, index| {
                token(card, index).abilities[0].effects =
                    vec![Effect::AddManaAnyColor { amount: 2 }];
            }),
            ("Treasure mana ability uses the stack", |card, index| {
                token(card, index).abilities[0].kind = AbilityKind::Activated;
            }),
            ("Treasure has no mana ability", |card, index| {
                token(card, index).abilities.clear();
            }),
        ];
        for (description, edit) in edits {
            behavioral(&mut mutations, card, description, move |card| {
                edit(card, ability_index)
            });
        }
    }
    mutations
}

/// Mutations for beginning-of-upkeep/draw/first-main triggers (step, intervening-if
/// condition, optional mana payment, untap, damage, and mana effects), ETB put-from-hand
/// triggers (event, removal, count, optionality, tapped, filter), and the "doesn't untap
/// during your untap step" restriction. Every one is behavioral: the triggered-step and ETB
/// scenarios execute real steps and entries.
pub fn triggered_step_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Condition, Trigger, TriggerScope};
    fn trigger_mut(card: &mut CardDefinition, ability_index: usize) -> &mut Trigger {
        card.abilities[ability_index]
            .trigger
            .as_mut()
            .expect("mutation source has a trigger")
    }
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        if ability.effects == [Effect::DoesNotUntapDuringControllersUntapStep] {
            behavioral(
                &mut mutations,
                card,
                "remove does-not-untap restriction",
                move |card| {
                    card.abilities.remove(ability_index);
                },
            );
        }
        let Some(trigger) = &ability.trigger else {
            continue;
        };
        match trigger.event {
            TriggerEvent::Upkeep | TriggerEvent::Draw => {
                let other_step = if trigger.event == TriggerEvent::Upkeep {
                    TriggerEvent::Draw
                } else {
                    TriggerEvent::Upkeep
                };
                behavioral(
                    &mut mutations,
                    card,
                    "trigger at the other beginning-phase step",
                    move |card| trigger_mut(card, ability_index).event = other_step,
                );
                behavioral(
                    &mut mutations,
                    card,
                    "remove beginning-of-step trigger",
                    move |card| {
                        card.abilities.remove(ability_index);
                    },
                );
            }
            TriggerEvent::BeginningOfFirstMain => {
                behavioral(
                    &mut mutations,
                    card,
                    "trigger at upkeep instead of first main phase",
                    move |card| trigger_mut(card, ability_index).event = TriggerEvent::Upkeep,
                );
                behavioral(
                    &mut mutations,
                    card,
                    "remove first-main trigger",
                    move |card| {
                        card.abilities.remove(ability_index);
                    },
                );
                let (description, scope) = match trigger.scope {
                    TriggerScope::EachPlayer => (
                        "first-main trigger only on its controller's turn",
                        TriggerScope::Controller,
                    ),
                    TriggerScope::Controller => (
                        "first-main trigger on every player's turn",
                        TriggerScope::EachPlayer,
                    ),
                };
                behavioral(&mut mutations, card, description, move |card| {
                    trigger_mut(card, ability_index).scope = scope;
                });
            }
            TriggerEvent::EntersBattlefield => {
                for (description, event) in [
                    ("ETB trigger fires at upkeep instead", TriggerEvent::Upkeep),
                    (
                        "ETB trigger fires at first main phase instead",
                        TriggerEvent::BeginningOfFirstMain,
                    ),
                    ("ETB trigger fires on death instead", TriggerEvent::Dies),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        trigger_mut(card, ability_index).event = event;
                    });
                }
                behavioral(&mut mutations, card, "remove ETB trigger", move |card| {
                    card.abilities.remove(ability_index);
                });
            }
            _ => continue,
        }
        match &trigger.condition {
            Some(Condition::SourceTapped(tapped)) => {
                let tapped = *tapped;
                behavioral(
                    &mut mutations,
                    card,
                    "remove intervening-if condition",
                    move |card| trigger_mut(card, ability_index).condition = None,
                );
                behavioral(
                    &mut mutations,
                    card,
                    "invert source-tapped intervening-if",
                    move |card| {
                        trigger_mut(card, ability_index).condition =
                            Some(Condition::SourceTapped(!tapped));
                    },
                );
            }
            Some(_) => {}
            None => {
                // An optional-payment choose hint must not become a trigger condition.
                for (description, tapped) in [
                    ("add source-tapped intervening-if", true),
                    ("add source-untapped intervening-if", false),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        trigger_mut(card, ability_index).condition =
                            Some(Condition::SourceTapped(tapped));
                    });
                }
            }
        }
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            match effect {
                Effect::DoIfCostPaid { cost, .. } => {
                    if let Cost::Mana(symbols) = cost
                        && let [ManaSymbol::Generic(amount)] = symbols.as_slice()
                    {
                        let amount = *amount;
                        let changed = [
                            ("optional payment too small", amount.checked_sub(1)),
                            ("optional payment too large", amount.checked_add(1)),
                        ];
                        for (description, changed) in changed {
                            let Some(changed) = changed else {
                                continue;
                            };
                            behavioral(&mut mutations, card, description, move |card| {
                                if let Effect::DoIfCostPaid { cost, .. } =
                                    &mut card.abilities[ability_index].effects[effect_index]
                                {
                                    *cost = Cost::Mana(vec![ManaSymbol::Generic(changed)]);
                                }
                            });
                        }
                        behavioral(
                            &mut mutations,
                            card,
                            "optional payment requires colored mana",
                            move |card| {
                                if let Effect::DoIfCostPaid { cost, .. } =
                                    &mut card.abilities[ability_index].effects[effect_index]
                                {
                                    let mut symbols = vec![ManaSymbol::Green];
                                    if amount > 1 {
                                        symbols.push(ManaSymbol::Generic(amount - 1));
                                    }
                                    *cost = Cost::Mana(symbols);
                                }
                            },
                        );
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "make optional untap free",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::UntapSource;
                        },
                    );
                }
                Effect::UntapSource => behavioral(
                    &mut mutations,
                    card,
                    "make free untap cost mana",
                    move |card| {
                        card.abilities[ability_index].effects[effect_index] =
                            Effect::DoIfCostPaid {
                                cost: Cost::Mana(vec![ManaSymbol::Generic(1)]),
                                effect: Box::new(Effect::UntapSource),
                            };
                    },
                ),
                Effect::DealDamage { amount, .. } => {
                    let amount = *amount;
                    behavioral(
                        &mut mutations,
                        card,
                        "redirect step damage to opponents",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::DealDamage {
                                    player: AffectedPlayer::EachOpponent,
                                    amount,
                                };
                        },
                    );
                    if amount > 0 {
                        behavioral(&mut mutations, card, "reduce step damage", move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::DealDamage {
                                    player: AffectedPlayer::Controller,
                                    amount: amount - 1,
                                };
                        });
                    }
                }
                Effect::AddManaForEachControlledPermanent {
                    mana,
                    player,
                    card_types,
                } => {
                    let (mana, player, card_types) = (*mana, *player, card_types.clone());
                    let with =
                        |mana: ManaSymbol, player: AffectedPlayer, card_types: Vec<CardType>| {
                            move |card: &mut CardDefinition| {
                                card.abilities[ability_index].effects[effect_index] =
                                    Effect::AddManaForEachControlledPermanent {
                                        mana,
                                        player,
                                        card_types,
                                    };
                            }
                        };
                    let other_player = if player == AffectedPlayer::ActivePlayer {
                        AffectedPlayer::Controller
                    } else {
                        AffectedPlayer::ActivePlayer
                    };
                    behavioral(
                        &mut mutations,
                        card,
                        "per-permanent mana goes to the other player",
                        with(mana, other_player, card_types.clone()),
                    );
                    let other_mana = if mana == ManaSymbol::Colorless {
                        ManaSymbol::Green
                    } else {
                        ManaSymbol::Colorless
                    };
                    behavioral(
                        &mut mutations,
                        card,
                        "per-permanent mana has another color",
                        with(other_mana, player, card_types.clone()),
                    );
                    for (description, replacement) in [
                        (
                            "per-permanent mana counts creatures instead",
                            CardType::Creature,
                        ),
                        ("per-permanent mana counts lands instead", CardType::Land),
                        (
                            "per-permanent mana counts artifacts instead",
                            CardType::Artifact,
                        ),
                    ] {
                        if card_types != [replacement] {
                            behavioral(
                                &mut mutations,
                                card,
                                description,
                                with(mana, player, vec![replacement]),
                            );
                        }
                    }
                    if !card_types.contains(&CardType::Creature) {
                        let mut widened = card_types.clone();
                        widened.push(CardType::Creature);
                        behavioral(
                            &mut mutations,
                            card,
                            "per-permanent mana also counts creatures",
                            with(mana, player, widened),
                        );
                    }
                    // Off by one: the IR count has no offset, so an extra fixed mana of the
                    // same kind stands in for "one more than the count".
                    behavioral(
                        &mut mutations,
                        card,
                        "per-permanent mana adds one extra",
                        move |card| {
                            card.abilities[ability_index]
                                .effects
                                .push(Effect::AddMana { mana, amount: 1 });
                        },
                    );
                }
                // Ghalta's "put any number of <type> cards from your hand": count,
                // optionality, tapped state, and the card filter.
                Effect::PutFromHandOntoBattlefield {
                    filter,
                    optional,
                    tapped,
                    maximum,
                } => {
                    let (filter, optional, tapped, maximum) =
                        (filter.clone(), *optional, *tapped, *maximum);
                    let with = |filter: crate::ir::SearchLibraryFilter,
                                optional: bool,
                                tapped: bool,
                                maximum: Option<usize>| {
                        move |card: &mut CardDefinition| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::PutFromHandOntoBattlefield {
                                    filter,
                                    optional,
                                    tapped,
                                    maximum,
                                };
                        }
                    };
                    let one_or_two = if maximum == Some(1) { Some(2) } else { Some(1) };
                    behavioral(
                        &mut mutations,
                        card,
                        "put-from-hand trigger puts a bounded number",
                        with(filter.clone(), optional, tapped, one_or_two),
                    );
                    if maximum.is_some() {
                        behavioral(
                            &mut mutations,
                            card,
                            "put-from-hand trigger puts any number",
                            with(filter.clone(), optional, tapped, None),
                        );
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "invert put-from-hand trigger optionality",
                        with(filter.clone(), !optional, tapped, maximum),
                    );
                    behavioral(
                        &mut mutations,
                        card,
                        "invert put-from-hand trigger tapped",
                        with(filter.clone(), optional, !tapped, maximum),
                    );
                    let mut unrestricted = filter.clone();
                    unrestricted.card_types.clear();
                    behavioral(
                        &mut mutations,
                        card,
                        "remove put-from-hand trigger card-type filter",
                        with(unrestricted, optional, tapped, maximum),
                    );
                    for replacement in [CardType::Artifact, CardType::Creature, CardType::Land] {
                        if filter.card_types != [replacement] {
                            let mut changed = filter.clone();
                            changed.card_types = vec![replacement];
                            behavioral(
                                &mut mutations,
                                card,
                                "change put-from-hand trigger card type",
                                with(changed, optional, tapped, maximum),
                            );
                        }
                        if !filter.card_types.contains(&replacement) {
                            let mut widened = filter.clone();
                            widened.card_types.push(replacement);
                            behavioral(
                                &mut mutations,
                                card,
                                "widen put-from-hand trigger card types",
                                with(widened, optional, tapped, maximum),
                            );
                        }
                    }
                    if filter.basic.is_none() {
                        let mut basic_only = filter.clone();
                        basic_only.basic = Some(true);
                        behavioral(
                            &mut mutations,
                            card,
                            "restrict put-from-hand trigger to basic cards",
                            with(basic_only, optional, tapped, maximum),
                        );
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "replace put-from-hand trigger with search-to-hand",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SearchLibraryPutInHand {
                                    filter,
                                    reveal: true,
                                };
                        },
                    );
                }
                _ => {}
            }
        }
    }
    mutations
}

/// Mutations for the `SimpleActivatedAbility` family (targeted untap, keyword grant, damage,
/// graveyard return; destroy-all, put-from-hand, search-to-hand): ability kind, activation
/// cost, effect identity and parameters, and target restrictions. Every one is behavioral;
/// `DestroyAll::no_regen` is structural only because regeneration shields are not modeled,
/// so no executed scenario can distinguish it.
pub fn activated_effect_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{ControllerPredicate, Zone};
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let [effect] = ability.effects.as_slice() else {
            continue;
        };
        let targeted = matches!(
            effect,
            Effect::UntapTarget
                | Effect::GainAbilityTarget { .. }
                | Effect::DealDamageToTarget { .. }
                | Effect::ReturnFromGraveyardToHandTarget
        );
        let targetless = matches!(
            effect,
            Effect::DestroyAll { .. }
                | Effect::PutFromHandOntoBattlefield { .. }
                | Effect::SearchLibraryPutInHand { .. }
        );
        if ability.kind != AbilityKind::Activated || !(targeted || targetless) {
            continue;
        }
        macro_rules! mutate_effect {
            ($description:expr, $pattern:pat => $change:expr) => {
                behavioral(&mut mutations, card, $description, move |card| {
                    let $pattern = &mut card.abilities[ability_index].effects[0] else {
                        unreachable!("mutation source has this effect");
                    };
                    $change;
                });
            };
        }
        for (description, kind) in [
            ("make activated effect a mana ability", AbilityKind::Mana),
            ("make activated effect static", AbilityKind::Static),
        ] {
            behavioral(&mut mutations, card, description, move |card| {
                card.abilities[ability_index].kind = kind;
            });
        }
        behavioral(
            &mut mutations,
            card,
            "remove activated effect",
            move |card| {
                card.abilities[ability_index].effects.clear();
            },
        );
        let costs = match &ability.cost {
            Cost::Composite(costs) => costs.clone(),
            cost => vec![cost.clone()],
        };
        for (cost_index, cost) in costs.iter().enumerate() {
            let Cost::Mana(symbols) = cost else {
                continue;
            };
            for (symbol_index, symbol) in symbols.iter().enumerate() {
                let ManaSymbol::Generic(amount) = *symbol else {
                    continue;
                };
                let mut changes =
                    vec![("increase activation generic cost", amount.saturating_add(1))];
                if amount > 0 {
                    changes.push(("decrease activation generic cost", amount - 1));
                }
                for (description, value) in changes {
                    behavioral(&mut mutations, card, description, move |card| {
                        let cost = &mut card.abilities[ability_index].cost;
                        let mana = match cost {
                            Cost::Composite(costs) => &mut costs[cost_index],
                            cost => cost,
                        };
                        let Cost::Mana(symbols) = mana else {
                            unreachable!("mutation source has a mana cost");
                        };
                        symbols[symbol_index] = ManaSymbol::Generic(value);
                    });
                }
            }
        }
        for (cost_index, cost) in costs.iter().enumerate() {
            let Cost::RemoveCounters { counter, amount } = *cost else {
                continue;
            };
            let other = match counter {
                CounterType::Wish
                | CounterType::Burden
                | CounterType::Lore
                | CounterType::Loyalty => CounterType::PlusOnePlusOne,
                CounterType::PlusOnePlusOne => CounterType::Wish,
            };
            let mut changes = vec![
                (
                    "remove one more counter as a cost",
                    counter,
                    amount.saturating_add(1),
                ),
                ("change removed counter type", other, amount),
            ];
            if amount > 1 {
                changes.push(("remove one fewer counter as a cost", counter, amount - 1));
            }
            for (description, counter, amount) in changes {
                behavioral(&mut mutations, card, description, move |card| {
                    let cost = &mut card.abilities[ability_index].cost;
                    let part = match cost {
                        Cost::Composite(costs) => &mut costs[cost_index],
                        cost => cost,
                    };
                    *part = Cost::RemoveCounters { counter, amount };
                });
            }
        }
        if targeted {
            behavioral(
                &mut mutations,
                card,
                "remove activation target",
                move |card| {
                    card.abilities[ability_index].targets.clear();
                },
            );
            for (description, replacement) in [
                ("replace effect with untap target", Effect::UntapTarget),
                (
                    "replace effect with keyword grant",
                    Effect::GainAbilityTarget {
                        keyword: Keyword::Haste,
                        duration: Duration::EndOfTurn,
                    },
                ),
                (
                    "replace effect with targeted damage",
                    Effect::DealDamageToTarget { amount: 1 },
                ),
                (
                    "replace effect with graveyard return",
                    Effect::ReturnFromGraveyardToHandTarget,
                ),
            ] {
                if std::mem::discriminant(&replacement) == std::mem::discriminant(effect) {
                    continue;
                }
                behavioral(&mut mutations, card, description, move |card| {
                    card.abilities[ability_index].effects[0] = replacement;
                });
            }
            for (target_index, spec) in ability.targets.iter().enumerate() {
                macro_rules! mutate_target {
                    ($description:expr, |$spec:ident| $change:expr) => {
                        behavioral(&mut mutations, card, $description, move |card| {
                            let $spec = &mut card.abilities[ability_index].targets[target_index];
                            $change;
                        });
                    };
                }
                if spec.filter.card_types.is_empty() {
                    mutate_target!("restrict target to artifacts", |spec| spec
                        .filter
                        .card_types =
                        vec![CardType::Artifact]);
                } else if spec.filter.combat.is_none() {
                    mutate_target!("remove target card-type restriction", |spec| spec
                        .filter
                        .card_types
                        .clear());
                }
                // Only creatures attack or block (and a permanent that stops being a creature
                // leaves combat, CR 506.4), so dropping a combat filter's Creature restriction
                // is equivalent; changing it is not.
                if !spec.filter.card_types.is_empty() {
                    for type_index in 0..spec.filter.card_types.len() {
                        let replacement = if spec.filter.card_types[type_index] == CardType::Land {
                            CardType::Enchantment
                        } else {
                            CardType::Land
                        };
                        mutate_target!("change target card type", |spec| spec.filter.card_types
                            [type_index] =
                            replacement);
                    }
                }
                // A graveyard card's controller is its owner, so "your" controller is
                // equivalent to an existing "you own" restriction there; mutate the owner.
                let owned_graveyard = spec.filter.owner == Some(ControllerPredicate::You)
                    && spec.zones == [Zone::Graveyard];
                if owned_graveyard {
                    mutate_target!("remove target owner restriction", |spec| spec
                        .filter
                        .owner = None);
                    mutate_target!("restrict target to opponents' cards", |spec| spec
                        .filter
                        .owner =
                        Some(ControllerPredicate::Opponent));
                }
                match spec.filter.controller {
                    None if owned_graveyard => {
                        mutate_target!("restrict target to opponents' permanents", |spec| spec
                            .filter
                            .controller =
                            Some(ControllerPredicate::Opponent));
                    }
                    None => {
                        mutate_target!("restrict target to your permanents", |spec| spec
                            .filter
                            .controller =
                            Some(ControllerPredicate::You));
                        mutate_target!("restrict target to opponents' permanents", |spec| spec
                            .filter
                            .controller =
                            Some(ControllerPredicate::Opponent));
                    }
                    Some(_) => {
                        mutate_target!("remove target controller restriction", |spec| spec
                            .filter
                            .controller =
                            None);
                    }
                }
                let other_zone = if spec.zones.contains(&Zone::Battlefield) {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                };
                mutate_target!("change target zone", |spec| spec.zones = vec![other_zone]);
                mutate_target!("allow zero targets", |spec| spec.minimum = 0);
                mutate_target!("allow two targets", |spec| spec.maximum = 2);
            }
        }
        match effect {
            Effect::GainAbilityTarget { keyword, .. } => {
                let changed = if *keyword == Keyword::Flying {
                    Keyword::Haste
                } else {
                    Keyword::Flying
                };
                mutate_effect!("change granted keyword",
                    Effect::GainAbilityTarget { keyword, .. } => *keyword = changed);
            }
            Effect::DealDamageToTarget { amount } => {
                mutate_effect!("increase targeted damage",
                    Effect::DealDamageToTarget { amount } => *amount += 1);
                if *amount > 0 {
                    mutate_effect!("decrease targeted damage",
                        Effect::DealDamageToTarget { amount } => *amount -= 1);
                }
            }
            Effect::DestroyAll { filter, .. } => {
                for type_index in 0..filter.card_types.len() {
                    behavioral(
                        &mut mutations,
                        card,
                        "remove destroyed card type",
                        move |card| {
                            let Effect::DestroyAll { filter, .. } =
                                &mut card.abilities[ability_index].effects[0]
                            else {
                                unreachable!("mutation source destroys all");
                            };
                            filter.card_types.remove(type_index);
                        },
                    );
                }
                for (description, kind) in [
                    ("also destroy lands", CardType::Land),
                    ("also destroy planeswalkers", CardType::Planeswalker),
                ] {
                    if !filter.card_types.is_empty() && !filter.card_types.contains(&kind) {
                        mutate_effect!(description,
                            Effect::DestroyAll { filter, .. } => filter.card_types.push(kind));
                    }
                }
                if filter.card_types.is_empty() {
                    mutate_effect!("restrict destruction to creatures",
                        Effect::DestroyAll { filter, .. } => filter.card_types = vec![CardType::Creature]);
                }
                for (description, predicate) in [
                    ("destroy only your permanents", ControllerPredicate::You),
                    (
                        "destroy only opponents' permanents",
                        ControllerPredicate::Opponent,
                    ),
                    (
                        "destroy every controller's permanents",
                        ControllerPredicate::Any,
                    ),
                ] {
                    if filter.controller != predicate {
                        mutate_effect!(description,
                            Effect::DestroyAll { filter, .. } => filter.controller = predicate);
                    }
                }
                let token = !filter.token;
                mutate_effect!("invert destroyed token restriction",
                    Effect::DestroyAll { filter, .. } => filter.token = token);
                let untapped = !filter.untapped;
                mutate_effect!("invert destroyed untapped restriction",
                    Effect::DestroyAll { filter, .. } => filter.untapped = untapped);
                let minimum = if filter.minimum_mana_value.is_some() {
                    None
                } else {
                    Some(1)
                };
                mutate_effect!("change destroyed mana-value restriction",
                    Effect::DestroyAll { filter, .. } => filter.minimum_mana_value = minimum);
                if filter.excluded_subtypes.is_empty() {
                    mutate_effect!("exclude Equipment from destruction",
                        Effect::DestroyAll { filter, .. } => filter.excluded_subtypes = vec![Subtype::Equipment]);
                } else {
                    mutate_effect!("remove destruction subtype exclusion",
                        Effect::DestroyAll { filter, .. } => filter.excluded_subtypes.clear());
                }
                // Regeneration shields are not modeled, so this is only definition-visible.
                structural(
                    &mut mutations,
                    card,
                    "invert no-regeneration",
                    move |card| {
                        let Effect::DestroyAll { no_regen, .. } =
                            &mut card.abilities[ability_index].effects[0]
                        else {
                            unreachable!("mutation source destroys all");
                        };
                        *no_regen = !*no_regen;
                    },
                );
            }
            Effect::PutFromHandOntoBattlefield {
                filter, maximum, ..
            } => {
                hand_filter_mutations(&mut mutations, card, ability_index, filter);
                mutate_effect!("invert put-from-hand optional",
                    Effect::PutFromHandOntoBattlefield { optional, .. } => *optional = !*optional);
                mutate_effect!("invert put-from-hand tapped",
                    Effect::PutFromHandOntoBattlefield { tapped, .. } => *tapped = !*tapped);
                let changed = match maximum {
                    Some(1) => Some(2),
                    _ => Some(1),
                };
                mutate_effect!("change put-from-hand maximum",
                    Effect::PutFromHandOntoBattlefield { maximum, .. } => *maximum = changed);
                if maximum.is_some() {
                    mutate_effect!("put any number from hand",
                        Effect::PutFromHandOntoBattlefield { maximum, .. } => *maximum = None);
                }
                let filter = filter.clone();
                behavioral(
                    &mut mutations,
                    card,
                    "replace put-from-hand with search-to-hand",
                    move |card| {
                        card.abilities[ability_index].effects[0] = Effect::SearchLibraryPutInHand {
                            filter,
                            reveal: true,
                        };
                    },
                );
            }
            Effect::SearchLibraryPutInHand { filter, reveal } => {
                hand_filter_mutations(&mut mutations, card, ability_index, filter);
                mutate_effect!("invert search-to-hand reveal",
                    Effect::SearchLibraryPutInHand { reveal, .. } => *reveal = !*reveal);
                let (search_filter, reveal) = (filter.clone(), *reveal);
                behavioral(
                    &mut mutations,
                    card,
                    "search puts the card onto the battlefield instead of into hand",
                    move |card| {
                        card.abilities[ability_index].effects[0] = Effect::SearchLibraryPut {
                            filter: search_filter,
                            minimum: 0,
                            maximum: 1,
                            optional: false,
                            fail_to_find: true,
                            tapped: false,
                            reveal,
                            shuffle: true,
                            library_owner: crate::ir::AffectedPlayer::Controller,
                            destination: Zone::Battlefield,
                            destination_controller: crate::ir::AffectedPlayer::Controller,
                        };
                    },
                );
                let filter = filter.clone();
                behavioral(
                    &mut mutations,
                    card,
                    "replace search-to-hand with put-from-hand",
                    move |card| {
                        card.abilities[ability_index].effects[0] =
                            Effect::PutFromHandOntoBattlefield {
                                filter,
                                optional: true,
                                tapped: false,
                                maximum: Some(1),
                            };
                    },
                );
            }
            _ => {}
        }
    }
    mutations
}

/// Filter mutations shared by put-from-hand and search-to-hand.
fn hand_filter_mutations(
    mutations: &mut Vec<SemanticMutation>,
    card: &CardDefinition,
    ability_index: usize,
    filter: &crate::ir::SearchLibraryFilter,
) {
    fn filter_mut(effect: &mut Effect) -> &mut crate::ir::SearchLibraryFilter {
        match effect {
            Effect::PutFromHandOntoBattlefield { filter, .. }
            | Effect::SearchLibraryPutInHand { filter, .. } => filter,
            _ => unreachable!("mutation source has a card filter"),
        }
    }
    if filter.card_types.is_empty() {
        behavioral(
            mutations,
            card,
            "restrict card filter to artifacts",
            move |card| {
                filter_mut(&mut card.abilities[ability_index].effects[0]).card_types =
                    vec![CardType::Artifact];
            },
        );
    } else {
        behavioral(mutations, card, "remove card-type filter", move |card| {
            filter_mut(&mut card.abilities[ability_index].effects[0])
                .card_types
                .clear();
        });
        let changed = if filter.card_types.contains(&CardType::Artifact) {
            CardType::Enchantment
        } else {
            CardType::Artifact
        };
        behavioral(mutations, card, "change card-type filter", move |card| {
            filter_mut(&mut card.abilities[ability_index].effects[0]).card_types = vec![changed];
        });
    }
    let basic = match filter.basic {
        None => Some(true),
        Some(_) => None,
    };
    behavioral(
        mutations,
        card,
        "change card basic restriction",
        move |card| {
            filter_mut(&mut card.abilities[ability_index].effects[0]).basic = basic;
        },
    );
}

pub fn self_entry_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Condition, EntryFailureDestination, EntryReplacement, SearchLibraryFilter};
    let mut mutations = vec![];
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            let Effect::SelfEntry { replacement } = effect else {
                continue;
            };
            behavioral(
                &mut mutations,
                card,
                "remove self-entry replacement",
                move |card| {
                    card.abilities.remove(ability_index);
                },
            );
            behavioral(
                &mut mutations,
                card,
                "make entry replacement an ETB trigger",
                move |card| {
                    card.abilities[ability_index].kind = AbilityKind::Triggered;
                    card.abilities[ability_index].trigger = Some(crate::ir::Trigger {
                        event: crate::ir::TriggerEvent::EntersBattlefield,
                        condition: None,
                        scope: crate::ir::TriggerScope::Controller,
                    });
                },
            );
            behavioral(
                &mut mutations,
                card,
                "make replacement a casting cost",
                move |card| {
                    card.abilities[ability_index].cost = Cost::PayLife(1);
                },
            );
            match replacement {
                EntryReplacement::TappedUnlessPaysLife { .. } => {
                    for (description, amount) in [
                        ("entry life payment too small", 1),
                        ("entry life payment too large", 3),
                    ] {
                        behavioral(&mut mutations, card, description, move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::TappedUnlessPaysLife { amount },
                                };
                        });
                    }
                }
                EntryReplacement::TappedUnless { .. } => {
                    for (description, condition) in [
                        (
                            "opponent threshold too low",
                            Condition::ActiveOpponentsAtLeast(1),
                        ),
                        (
                            "opponent threshold too high",
                            Condition::ActiveOpponentsAtLeast(3),
                        ),
                        (
                            "reverse entry condition",
                            Condition::Not(Box::new(Condition::ActiveOpponentsAtLeast(2))),
                        ),
                        (
                            "evaluate active turn instead of opponents",
                            Condition::YourTurn,
                        ),
                    ] {
                        behavioral(&mut mutations, card, description, move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::TappedUnless { condition },
                                };
                        });
                    }
                }
                EntryReplacement::OptionalDiscard { filter, .. } => {
                    let filter = filter.clone();
                    behavioral(
                        &mut mutations,
                        card,
                        "use controller graveyard instead of owner",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::OptionalDiscard {
                                        filter,
                                        otherwise: EntryFailureDestination::ControllerGraveyard,
                                    },
                                };
                        },
                    );
                    for (description, card_types, basic) in [
                        ("allow any card as entry payment", vec![], None),
                        (
                            "discard creature instead of land",
                            vec![crate::ir::CardType::Creature],
                            None,
                        ),
                        (
                            "require basic land for entry",
                            vec![crate::ir::CardType::Land],
                            Some(true),
                        ),
                    ] {
                        behavioral(&mut mutations, card, description, move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::OptionalDiscard {
                                        filter: SearchLibraryFilter {
                                            card_types,
                                            subtypes_any: vec![],
                                            basic,
                                        },
                                        otherwise: EntryFailureDestination::OwnerGraveyard,
                                    },
                                };
                        });
                    }
                }
                EntryReplacement::WithCounters { counter, amount } => {
                    let (counter, amount) = (*counter, *amount);
                    let mut changes = vec![(
                        "enter with one more counter",
                        counter,
                        amount.saturating_add(1),
                    )];
                    if amount > 1 {
                        changes.push(("enter with one fewer counter", counter, amount - 1));
                    }
                    let other = match counter {
                        CounterType::Wish
                        | CounterType::Burden
                        | CounterType::Lore
                        | CounterType::Loyalty => CounterType::PlusOnePlusOne,
                        CounterType::PlusOnePlusOne => CounterType::Wish,
                    };
                    changes.push(("change entry counter type", other, amount));
                    for (description, counter, amount) in changes {
                        behavioral(&mut mutations, card, description, move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::WithCounters { counter, amount },
                                };
                        });
                    }
                    behavioral(
                        &mut mutations,
                        card,
                        "replace entry counters with tapped entry",
                        move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry {
                                    replacement: EntryReplacement::AlwaysTapped,
                                };
                        },
                    );
                }
                EntryReplacement::AlwaysTapped => {
                    for (description, replacement) in [
                        (
                            "replace always-tapped entry with pay-life choice",
                            EntryReplacement::TappedUnlessPaysLife { amount: 2 },
                        ),
                        (
                            "make always-tapped entry conditional",
                            EntryReplacement::TappedUnless {
                                condition: Condition::ActiveOpponentsAtLeast(2),
                            },
                        ),
                    ] {
                        behavioral(&mut mutations, card, description, move |card| {
                            card.abilities[ability_index].effects[effect_index] =
                                Effect::SelfEntry { replacement };
                        });
                    }
                }
            }
        }
    }
    mutations
}

pub fn library_search_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{AffectedPlayer, Zone};
    let mut mutations = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            let Effect::SearchLibraryPut {
                filter,
                minimum,
                maximum,
                fail_to_find,
                destination,
                ..
            } = effect
            else {
                continue;
            };
            macro_rules! mutate_search {
                ($description:expr, $pattern:pat => $change:expr) => {
                    behavioral(&mut mutations, card, $description, move |card| {
                        let $pattern = &mut card.abilities[ability_index].effects[effect_index]
                        else {
                            unreachable!("search mutation requires a search effect");
                        };
                        $change;
                    });
                };
            }
            behavioral(&mut mutations, card, "remove library search", move |card| {
                card.abilities[ability_index].effects.remove(effect_index);
            });
            if ability.kind == AbilityKind::Spell {
                behavioral(
                    &mut mutations,
                    card,
                    "make search spell an activated ability",
                    move |card| {
                        card.abilities[ability_index].kind = AbilityKind::Activated;
                    },
                );
            }
            if ability.kind == AbilityKind::Activated {
                for (description, kind) in [
                    ("make fetch ability a mana ability", AbilityKind::Mana),
                    ("make fetch ability a spell ability", AbilityKind::Spell),
                    ("make fetch ability static", AbilityKind::Static),
                ] {
                    behavioral(&mut mutations, card, description, move |card| {
                        card.abilities[ability_index].kind = kind;
                    });
                }
                if let Cost::Composite(costs) = &ability.cost {
                    for (cost_index, cost) in costs.iter().enumerate() {
                        behavioral(
                            &mut mutations,
                            card,
                            "remove fetch activation cost component",
                            move |card| {
                                let Cost::Composite(costs) =
                                    &mut card.abilities[ability_index].cost
                                else {
                                    unreachable!()
                                };
                                costs.remove(cost_index);
                            },
                        );
                        if let Cost::PayLife(amount) = cost {
                            let amount = *amount;
                            behavioral(
                                &mut mutations,
                                card,
                                "increase fetch life payment",
                                move |card| {
                                    let Cost::Composite(costs) =
                                        &mut card.abilities[ability_index].cost
                                    else {
                                        unreachable!()
                                    };
                                    costs[cost_index] = Cost::PayLife(amount.saturating_add(1));
                                },
                            );
                        }
                    }
                }
            }
            if !filter.card_types.is_empty() {
                mutate_search!("remove search card-type restriction",
                    Effect::SearchLibraryPut { filter, .. } => filter.card_types.clear());
            } else {
                mutate_search!("incorrectly restrict subtype fetch to land cards",
                    Effect::SearchLibraryPut { filter, .. } => filter.card_types = vec![CardType::Land]);
            }
            if filter.subtypes_any.is_empty() {
                mutate_search!("restrict search to Forest",
                    Effect::SearchLibraryPut { filter, .. } => filter.subtypes_any = vec![Subtype::Forest]);
            } else {
                mutate_search!("remove search land-subtype restriction",
                    Effect::SearchLibraryPut { filter, .. } => filter.subtypes_any.clear());
                for subtype_index in 0..filter.subtypes_any.len() {
                    behavioral(
                        &mut mutations,
                        card,
                        "change eligible land subtype",
                        move |card| {
                            let Effect::SearchLibraryPut { filter, .. } =
                                &mut card.abilities[ability_index].effects[effect_index]
                            else {
                                unreachable!("search mutation requires a search effect");
                            };
                            filter.subtypes_any[subtype_index] =
                                Subtype::Named("NotALandType".into());
                        },
                    );
                }
            }
            if filter.basic.is_some() {
                mutate_search!("remove search basic restriction",
                    Effect::SearchLibraryPut { filter, .. } => filter.basic = None);
                mutate_search!("invert search basic restriction",
                    Effect::SearchLibraryPut { filter, .. } => filter.basic = filter.basic.map(|basic| !basic));
            } else {
                mutate_search!("restrict search to basic cards",
                    Effect::SearchLibraryPut { filter, .. } => filter.basic = Some(true));
            }
            // An "any number" search (XMage `Integer.MAX_VALUE`) has no observable bound, so
            // moving it by one is not a semantic change; such searches get explicit bounded
            // mutations from their own family (`planeswalker_mutations`).
            let unbounded = *maximum >= i32::MAX as usize;
            if !unbounded {
                mutate_search!("increase search maximum",
                    Effect::SearchLibraryPut { maximum, .. } => *maximum += 1);
            }
            if !unbounded && *maximum > 0 && *maximum > *minimum {
                mutate_search!("decrease search maximum",
                    Effect::SearchLibraryPut { maximum, .. } => *maximum -= 1);
            }
            if !fail_to_find && *minimum > 0 {
                mutate_search!("decrease search minimum",
                    Effect::SearchLibraryPut { minimum, .. } => *minimum -= 1);
            }
            mutate_search!("invert optional search policy",
                Effect::SearchLibraryPut { optional, .. } => *optional = !*optional);
            if *minimum > 0 {
                mutate_search!("invert fail-to-find policy",
                    Effect::SearchLibraryPut { fail_to_find, .. } => *fail_to_find = !*fail_to_find);
            }
            if *destination == Zone::Battlefield {
                mutate_search!("invert searched permanent tapped state",
                    Effect::SearchLibraryPut { tapped, .. } => *tapped = !*tapped);
                mutate_search!("change searched permanent controller",
                    Effect::SearchLibraryPut { destination_controller, .. } =>
                        *destination_controller = if *destination_controller == AffectedPlayer::Controller {
                            AffectedPlayer::ActivePlayer
                        } else { AffectedPlayer::Controller });
            }
            mutate_search!("invert search reveal",
                Effect::SearchLibraryPut { reveal, .. } => *reveal = !*reveal);
            mutate_search!("invert search shuffle",
                Effect::SearchLibraryPut { shuffle, .. } => *shuffle = !*shuffle);
            mutate_search!("change searched library",
                Effect::SearchLibraryPut { library_owner, .. } =>
                    *library_owner = if *library_owner == AffectedPlayer::Controller {
                        AffectedPlayer::ActivePlayer
                    } else { AffectedPlayer::Controller });
            mutate_search!("change search destination",
                Effect::SearchLibraryPut { destination, .. } =>
                    *destination = if *destination == Zone::Battlefield { Zone::Hand } else { Zone::Battlefield });
        }
    }
    mutations
}

fn animation_mut(card: &mut CardDefinition) -> &mut crate::ir::PermanentFilter {
    animation_effect_mut(card).1
}

#[allow(clippy::type_complexity)]
fn animation_effect_mut(
    card: &mut CardDefinition,
) -> (
    &mut TurnCondition,
    &mut crate::ir::PermanentFilter,
    &mut i32,
    &mut i32,
    &mut Subtype,
    &mut Vec<Keyword>,
    &mut u8,
) {
    let Effect::AnimatePermanents {
        condition,
        filter,
        power,
        toughness,
        subtype,
        keywords,
        combat_damage_draw,
    } = &mut card.abilities[0].effects[0]
    else {
        unreachable!("Bello has one animation effect");
    };
    (
        condition,
        filter,
        power,
        toughness,
        subtype,
        keywords,
        combat_damage_draw,
    )
}
fn extend_baylen_mutations(mutations: &mut Vec<SemanticMutation>, card: &CardDefinition) {
    behavioral(mutations, card, "remove token filter", |card| {
        for ability in &mut card.abilities {
            if let crate::ir::Cost::TapPermanents { filter, .. } = &mut ability.cost {
                filter.token = false;
            }
        }
    });
    behavioral(mutations, card, "remove untapped filter", |card| {
        for ability in &mut card.abilities {
            if let crate::ir::Cost::TapPermanents { filter, .. } = &mut ability.cost {
                filter.untapped = false;
            }
        }
    });
    behavioral(mutations, card, "mana ability uses stack", |card| {
        card.abilities[0].kind = AbilityKind::Activated;
    });
    behavioral(mutations, card, "draw is mana ability", |card| {
        card.abilities[1].kind = AbilityKind::Mana;
    });
    behavioral(mutations, card, "change mana amount", |card| {
        card.abilities[0].effects[0] = Effect::AddManaAnyColor { amount: 2 };
    });
    behavioral(mutations, card, "change draw amount", |card| {
        card.abilities[1].effects[0] = Effect::DrawCards { amount: 2 };
    });
    behavioral(mutations, card, "change counter amount", |card| {
        card.abilities[2].effects[0] = Effect::AddCountersToSource {
            counter: CounterType::PlusOnePlusOne,
            amount: 2,
        };
    });
    behavioral(mutations, card, "remove trample", |card| {
        card.abilities[2]
            .effects
            .retain(|effect| !matches!(effect, Effect::GrantKeywordToSource { .. }));
    });
    behavioral(mutations, card, "remove counters", |card| {
        card.abilities[2]
            .effects
            .retain(|effect| !matches!(effect, Effect::AddCountersToSource { .. }));
    });
    behavioral(mutations, card, "reverse pump effects", |card| {
        card.abilities[2].effects.reverse();
    });
    behavioral(mutations, card, "replace trample semantics", |card| {
        card.abilities[2].effects[1] = Effect::GrantKeywordToSource {
            keyword: Keyword::Trample,
            duration: Duration::EndOfTurn,
        };
        card.abilities[2].effects.truncate(1);
    });
}

/// Mutations for the costed-activation family (`{mana}, {T}, <discard | pay life | sacrifice>:
/// <gain life | create token | return artifact | draw>`): every cost component, every token
/// characteristic, and every effect amount must be killed by an executed scenario.
pub fn costed_mutations(card: &CardDefinition) -> Vec<SemanticMutation> {
    use crate::ir::{Color, costed_activation_extra};
    fn parts(card: &mut CardDefinition, ability_index: usize) -> &mut Vec<Cost> {
        match &mut card.abilities[ability_index].cost {
            Cost::Composite(costs) => costs,
            _ => unreachable!("costed ability has a composite cost"),
        }
    }
    fn mana(card: &mut CardDefinition, ability_index: usize) -> &mut Vec<ManaSymbol> {
        match &mut parts(card, ability_index)[0] {
            Cost::Mana(symbols) => symbols,
            _ => unreachable!("costed ability starts with mana"),
        }
    }
    fn token(card: &mut CardDefinition, ability_index: usize) -> &mut crate::ir::TokenDefinition {
        match &mut card.abilities[ability_index].effects[0] {
            Effect::CreateToken { token, .. } => token,
            _ => unreachable!("mutation source creates a token"),
        }
    }
    fn sacrifice(
        card: &mut CardDefinition,
        ability_index: usize,
    ) -> &mut crate::ir::PermanentFilter {
        match &mut parts(card, ability_index)[2] {
            Cost::SacrificeTarget { filter } => filter,
            _ => unreachable!("mutation source sacrifices"),
        }
    }
    let mut mutations = Vec::new();
    // Card types some token ability of this card creates (a sacrifice of that type can use
    // the created token, so "nontoken only" is observable).
    let token_types: Vec<CardType> = card
        .abilities
        .iter()
        .flat_map(|ability| ability.effects.iter())
        .filter_map(|effect| match effect {
            Effect::CreateToken { token, .. } => Some(token.card_types.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        let Some(extra) = costed_activation_extra(&ability.cost) else {
            continue;
        };
        let Cost::Composite(costs) = &ability.cost else {
            continue;
        };
        let Cost::Mana(symbols) = &costs[0] else {
            continue;
        };
        behavioral(
            &mut mutations,
            card,
            "costed activation costs one more generic mana",
            move |card| mana(card, ability_index).push(ManaSymbol::Generic(1)),
        );
        if let Some(position) = symbols
            .iter()
            .position(|symbol| matches!(symbol, ManaSymbol::Generic(_)))
        {
            behavioral(
                &mut mutations,
                card,
                "costed activation costs one less generic mana",
                move |card| {
                    let symbols = mana(card, ability_index);
                    match symbols[position] {
                        ManaSymbol::Generic(1) => {
                            symbols.remove(position);
                        }
                        ManaSymbol::Generic(amount) => {
                            symbols[position] = ManaSymbol::Generic(amount - 1)
                        }
                        _ => unreachable!(),
                    }
                },
            );
        }
        if let Some(position) = symbols
            .iter()
            .position(|symbol| !matches!(symbol, ManaSymbol::Generic(_)))
        {
            behavioral(
                &mut mutations,
                card,
                "costed activation colored mana becomes generic",
                move |card| mana(card, ability_index)[position] = ManaSymbol::Generic(1),
            );
            behavioral(
                &mut mutations,
                card,
                "costed activation colored mana changes color",
                move |card| {
                    let symbol = &mut mana(card, ability_index)[position];
                    *symbol = if *symbol == ManaSymbol::Green {
                        ManaSymbol::Red
                    } else {
                        ManaSymbol::Green
                    };
                },
            );
        }
        match extra {
            Cost::Discard { .. } => {
                behavioral(&mut mutations, card, "discard two cards", move |card| {
                    if let Cost::Discard { count, .. } = &mut parts(card, ability_index)[2] {
                        *count = 2;
                    }
                });
                behavioral(
                    &mut mutations,
                    card,
                    "discard only a creature card",
                    move |card| {
                        if let Cost::Discard { filter, .. } = &mut parts(card, ability_index)[2] {
                            filter.card_types = vec![CardType::Creature];
                        }
                    },
                );
                behavioral(
                    &mut mutations,
                    card,
                    "discard cost becomes a life payment",
                    move |card| parts(card, ability_index)[2] = Cost::PayLife(1),
                );
            }
            Cost::PayLife(amount) => {
                let amount = *amount;
                behavioral(&mut mutations, card, "pay one more life", move |card| {
                    parts(card, ability_index)[2] = Cost::PayLife(amount.saturating_add(1));
                });
                if amount > 1 {
                    behavioral(&mut mutations, card, "pay one less life", move |card| {
                        parts(card, ability_index)[2] = Cost::PayLife(amount - 1);
                    });
                }
                behavioral(
                    &mut mutations,
                    card,
                    "life payment becomes a discard",
                    move |card| {
                        parts(card, ability_index)[2] = Cost::Discard {
                            count: 1,
                            filter: crate::ir::any_card_filter(),
                        }
                    },
                );
            }
            Cost::SacrificeTarget { filter } => {
                let kind = filter.card_types[0];
                let other = if kind == CardType::Land {
                    CardType::Artifact
                } else {
                    CardType::Land
                };
                behavioral(
                    &mut mutations,
                    card,
                    "sacrifice a permanent of another type",
                    move |card| sacrifice(card, ability_index).card_types = vec![other],
                );
                behavioral(
                    &mut mutations,
                    card,
                    "sacrifice only an untapped permanent",
                    move |card| sacrifice(card, ability_index).untapped = true,
                );
                if token_types.contains(&kind) {
                    behavioral(
                        &mut mutations,
                        card,
                        "sacrifice only a token",
                        move |card| sacrifice(card, ability_index).token = true,
                    );
                }
                behavioral(
                    &mut mutations,
                    card,
                    "sacrifice cost becomes a discard",
                    move |card| {
                        parts(card, ability_index)[2] = Cost::Discard {
                            count: 1,
                            filter: crate::ir::any_card_filter(),
                        }
                    },
                );
            }
            _ => {}
        }
        match &ability.effects[..] {
            [Effect::ChangeLife { amount, .. }] => {
                let amount = *amount;
                behavioral(&mut mutations, card, "gain one more life", move |card| {
                    card.abilities[ability_index].effects[0] = Effect::ChangeLife {
                        player: crate::ir::AffectedPlayer::Controller,
                        amount: amount + 1,
                    };
                });
                behavioral(
                    &mut mutations,
                    card,
                    "opponents gain the life",
                    move |card| {
                        card.abilities[ability_index].effects[0] = Effect::ChangeLife {
                            player: crate::ir::AffectedPlayer::EachOpponent,
                            amount,
                        };
                    },
                );
            }
            [Effect::DrawCards { amount }] => {
                let amount = *amount;
                behavioral(&mut mutations, card, "draw one more card", move |card| {
                    card.abilities[ability_index].effects[0] = Effect::DrawCards {
                        amount: amount.saturating_add(1),
                    };
                });
            }
            [Effect::CreateToken { token: created, .. }] => {
                behavioral(&mut mutations, card, "create two tokens", move |card| {
                    if let Effect::CreateToken { amount, .. } =
                        &mut card.abilities[ability_index].effects[0]
                    {
                        *amount = 2;
                    }
                });
                behavioral(&mut mutations, card, "token has more power", move |card| {
                    token(card, ability_index).power += 1
                });
                behavioral(
                    &mut mutations,
                    card,
                    "token has more toughness",
                    move |card| token(card, ability_index).toughness += 1,
                );
                if created.power > 0 {
                    behavioral(&mut mutations, card, "token has less power", move |card| {
                        token(card, ability_index).power -= 1
                    });
                }
                if created.toughness > 1 {
                    behavioral(
                        &mut mutations,
                        card,
                        "token has less toughness",
                        move |card| token(card, ability_index).toughness -= 1,
                    );
                }
                behavioral(
                    &mut mutations,
                    card,
                    "token has another name",
                    move |card| token(card, ability_index).name = "Mutant Token".into(),
                );
                behavioral(
                    &mut mutations,
                    card,
                    "token has another subtype",
                    move |card| {
                        token(card, ability_index).subtypes = vec![Subtype::Named("Mutant".into())]
                    },
                );
                for (position, kind) in created.card_types.iter().enumerate() {
                    if *kind != CardType::Creature {
                        behavioral(
                            &mut mutations,
                            card,
                            "token loses a card type",
                            move |card| {
                                token(card, ability_index).card_types.remove(position);
                            },
                        );
                    }
                }
                if !created.card_types.contains(&CardType::Artifact) {
                    behavioral(
                        &mut mutations,
                        card,
                        "token gains the artifact type",
                        move |card| {
                            token(card, ability_index)
                                .card_types
                                .insert(0, CardType::Artifact)
                        },
                    );
                }
                if created.colors.is_empty() {
                    behavioral(
                        &mut mutations,
                        card,
                        "colorless token is red",
                        move |card| token(card, ability_index).colors = vec![Color::Red],
                    );
                } else {
                    behavioral(
                        &mut mutations,
                        card,
                        "token becomes colorless",
                        move |card| token(card, ability_index).colors.clear(),
                    );
                    behavioral(&mut mutations, card, "token changes color", move |card| {
                        let colors = &mut token(card, ability_index).colors;
                        colors[0] = if colors[0] == Color::Black {
                            Color::Green
                        } else {
                            Color::Black
                        };
                    });
                }
                if !created.keywords.contains(&Keyword::Haste) {
                    behavioral(&mut mutations, card, "token gains haste", move |card| {
                        token(card, ability_index).keywords.push(Keyword::Haste)
                    });
                }
                if !created.keywords.contains(&Keyword::Flying) {
                    behavioral(&mut mutations, card, "token gains flying", move |card| {
                        token(card, ability_index).keywords.push(Keyword::Flying)
                    });
                }
                for position in 0..created.keywords.len() {
                    behavioral(&mut mutations, card, "token loses a keyword", move |card| {
                        token(card, ability_index).keywords.remove(position);
                    });
                }
            }
            _ => {}
        }
    }
    mutations
}

fn structural(
    mutations: &mut Vec<SemanticMutation>,
    card: &CardDefinition,
    description: &'static str,
    apply: impl FnOnce(&mut CardDefinition),
) {
    mutate(mutations, card, description, false, apply);
}

fn behavioral(
    mutations: &mut Vec<SemanticMutation>,
    card: &CardDefinition,
    description: &'static str,
    apply: impl FnOnce(&mut CardDefinition),
) {
    mutate(mutations, card, description, true, apply);
}

fn mutate(
    mutations: &mut Vec<SemanticMutation>,
    card: &CardDefinition,
    description: &'static str,
    requires_behavioral_kill: bool,
    apply: impl FnOnce(&mut CardDefinition),
) {
    let mut mutated = card.clone();
    apply(&mut mutated);
    mutations.push(SemanticMutation {
        description,
        requires_behavioral_kill,
        card: mutated,
    });
}

#[cfg(test)]
pub(crate) mod mana_tests {
    use super::*;
    use crate::{scenario::generate_scenarios, verifier::verify_scenarios, xmage::extract_card};

    const SOURCES: [(&str, &str, &str); 5] = [
        (
            "Mana Confluence",
            "ManaConfluence",
            r#"public final class ManaConfluence extends CardImpl {
                public ManaConfluence(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    Ability ability = new AnyColorManaAbility();
                    ability.addCost(new PayLifeCost(1));
                    this.addAbility(ability);
                }
            }"#,
        ),
        (
            "Lotus Petal",
            "LotusPetal",
            r#"public final class LotusPetal extends CardImpl {
                public LotusPetal(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{0}");
                    Ability ability = new AnyColorManaAbility();
                    ability.addCost(new SacrificeSourceCost());
                    this.addAbility(ability);
                }
            }"#,
        ),
        (
            "Grove of the Burnwillows",
            "GroveOfTheBurnwillows",
            r#"public final class GroveOfTheBurnwillows extends CardImpl {
                public GroveOfTheBurnwillows(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    Ability ability = new RedManaAbility();
                    ability.addEffect(new GainLifeAllEffect(1, TargetController.OPPONENT));
                    this.addAbility(ability);
                }
            }"#,
        ),
        (
            "City of Brass",
            "CityOfBrass",
            r#"public final class CityOfBrass extends CardImpl {
                public CityOfBrass(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new BecomesTappedSourceTriggeredAbility(
                        new DamageControllerEffect(1, "it")
                    ));
                    this.addAbility(new AnyColorManaAbility());
                }
            }"#,
        ),
        (
            "Command Tower",
            "CommandTower",
            r#"public final class CommandTower extends CardImpl {
                public CommandTower(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new CommanderColorIdentityManaAbility());
                }
            }"#,
        ),
    ];

    #[test]
    fn shared_scenarios_kill_every_new_mana_semantic_mutation() {
        for (name, class, source) in SOURCES {
            let card = extract_card(source, name, class).unwrap().card;
            let scenarios = generate_scenarios(&card)
                .into_iter()
                .filter(|scenario| scenario.expected.definition_json.is_none())
                .collect::<Vec<_>>();
            let survivors = mana_permanent_mutations(&card)
                .into_iter()
                .filter(|mutation| mutation.requires_behavioral_kill)
                .filter(|mutation| verify_scenarios(&mutation.card, &scenarios).is_empty())
                .map(|mutation| mutation.description)
                .collect::<Vec<_>>();
            assert!(survivors.is_empty(), "{name} survivors: {survivors:?}");
        }
    }

    #[test]
    fn library_search_behavioral_mutations_are_killed_without_definition_snapshots() {
        use crate::ir::{AffectedPlayer, SearchLibraryFilter, Zone};
        use crate::scenario::{test_search_effect, test_search_spell};
        for subtypes in [
            vec![],
            vec![Subtype::Forest],
            vec![Subtype::Mountain],
            vec![Subtype::Forest, Subtype::Mountain],
            vec![Subtype::Named("Plains".into())],
            vec![Subtype::Named("Island".into())],
            vec![Subtype::Named("Swamp".into())],
        ] {
            for basic in [None, Some(true), Some(false)] {
                for (minimum, maximum, optional, fail_to_find, destination) in [
                    (1, 1, false, true, Zone::Battlefield),
                    (1, 2, true, true, Zone::Battlefield),
                    (2, 3, false, false, Zone::Battlefield),
                    (0, 1, true, false, Zone::Battlefield),
                ] {
                    let mut effect = test_search_effect();
                    let Effect::SearchLibraryPut {
                        filter,
                        minimum: min,
                        maximum: max,
                        optional: may,
                        fail_to_find: fail,
                        destination: dest,
                        ..
                    } = &mut effect
                    else {
                        unreachable!()
                    };
                    *filter = SearchLibraryFilter {
                        card_types: vec![CardType::Land],
                        subtypes_any: subtypes.clone(),
                        basic,
                    };
                    *min = minimum;
                    *max = maximum;
                    *may = optional;
                    *fail = fail_to_find;
                    *dest = destination;
                    let card = test_search_spell(effect);
                    let scenarios = generate_scenarios(&card)
                        .into_iter()
                        .filter(|scenario| scenario.expected.definition_json.is_none())
                        .collect::<Vec<_>>();
                    let mutations = library_search_mutations(&card);
                    assert!(!mutations.is_empty());
                    assert!(
                        mutations
                            .iter()
                            .all(|mutation| mutation.requires_behavioral_kill)
                    );
                    let survivors = mutations
                        .iter()
                        .filter(|mutation| verify_scenarios(&mutation.card, &scenarios).is_empty())
                        .map(|mutation| mutation.description)
                        .collect::<Vec<_>>();
                    assert!(
                        survivors.is_empty(),
                        "subtypes={subtypes:?} basic={basic:?} min={minimum} max={maximum} optional={optional} fail={fail_to_find} destination={destination:?}: {survivors:?}"
                    );
                }
            }
        }
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut {
            library_owner,
            destination_controller,
            ..
        } = &mut effect
        else {
            unreachable!()
        };
        *library_owner = AffectedPlayer::ActivePlayer;
        *destination_controller = AffectedPlayer::ActivePlayer;
        assert!(test_search_spell(effect).validate().is_err());
    }

    #[test]
    fn fetchland_mutations_are_killed_by_executed_behavior_not_definition_snapshots() {
        for card in crate::scenario::test_fetchlands() {
            let scenarios = generate_scenarios(&card)
                .into_iter()
                .filter(|scenario| scenario.expected.definition_json.is_none())
                .collect::<Vec<_>>();
            let mutations = mana_permanent_mutations(&card);
            let behavioral = mutations
                .iter()
                .filter(|mutation| mutation.requires_behavioral_kill)
                .collect::<Vec<_>>();
            assert!(behavioral.len() >= 20, "{}", card.name);
            let survivors = behavioral
                .into_iter()
                .filter(|mutation| verify_scenarios(&mutation.card, &scenarios).is_empty())
                .map(|mutation| mutation.description)
                .collect::<Vec<_>>();
            assert!(survivors.is_empty(), "{}: {survivors:?}", card.name);
        }
    }

    /// Voltaic Key, Quicksilver Amulet, and Nevinyrral's Disk extracted from their pinned
    /// XMage sources (the same `source.java` bytes the importer verifies).
    pub(crate) fn pinned_activated_cards() -> Vec<CardDefinition> {
        [
            (
                "Voltaic Key",
                "VoltaicKey",
                include_str!("../references/xmage/cards/voltaic-key/source.java"),
            ),
            (
                "Quicksilver Amulet",
                "QuicksilverAmulet",
                include_str!("../references/xmage/cards/quicksilver-amulet/source.java"),
            ),
            (
                "Nevinyrral's Disk",
                "NevinyrralsDisk",
                include_str!("../references/xmage/cards/nevinyrrals-disk/source.java"),
            ),
        ]
        .into_iter()
        .map(|(name, class, source)| {
            let extraction = extract_card(source, name, class).unwrap();
            extraction.card
        })
        .collect()
    }

    #[test]
    fn activated_family_mutations_are_killed_by_executed_behavior() {
        for card in pinned_activated_cards() {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 1, "{}", card.name);
            // Mirror importer::verify_import_bundle: behavioral mutations must die without
            // the definition scenario (always scenarios[0]).
            assert!(scenarios[0].expected.definition_json.is_some());
            let behavioral_suite = &scenarios[1..];
            assert!(
                behavioral_suite
                    .iter()
                    .all(|scenario| scenario.expected.definition_json.is_none())
            );
            let mutations = mana_permanent_mutations(&card);
            let behavioral = mutations
                .iter()
                .filter(|mutation| mutation.requires_behavioral_kill)
                .collect::<Vec<_>>();
            assert!(
                behavioral.len() >= 15,
                "{}: {}",
                card.name,
                behavioral.len()
            );
            let survivors = behavioral
                .iter()
                .filter(|mutation| verify_scenarios(&mutation.card, behavioral_suite).is_empty())
                .map(|mutation| mutation.description)
                .collect::<Vec<_>>();
            assert!(
                survivors.is_empty(),
                "{} survivors: {survivors:?}",
                card.name
            );
            for mutation in mutations.iter().filter(|m| !m.requires_behavioral_kill) {
                assert!(
                    !verify_scenarios(&mutation.card, &scenarios).is_empty(),
                    "{}: structural mutation survived: {}",
                    card.name,
                    mutation.description
                );
            }
        }
    }

    /// Ring of Three Wishes, verbatim from the pinned XMage checkout
    /// (`Mage.Sets/src/mage/cards/r/RingOfThreeWishes.java`).
    pub(crate) const RING_OF_THREE_WISHES: &str = r#"
package mage.cards.r;

import mage.abilities.Ability;
import mage.abilities.common.EntersBattlefieldWithCountersAbility;
import mage.abilities.common.SimpleActivatedAbility;
import mage.abilities.costs.common.RemoveCountersSourceCost;
import mage.abilities.costs.common.TapSourceCost;
import mage.abilities.costs.mana.ManaCostsImpl;
import mage.abilities.effects.common.search.SearchLibraryPutInHandEffect;
import mage.cards.CardImpl;
import mage.cards.CardSetInfo;
import mage.constants.CardType;
import mage.counters.CounterType;
import mage.target.common.TargetCardInLibrary;

import java.util.UUID;

/**
 *
 * @author Plopman
 */
public final class RingOfThreeWishes extends CardImpl {

    public RingOfThreeWishes(UUID ownerId, CardSetInfo setInfo) {
        super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{5}");

        // Ring of Three Wishes enters the battlefield with three wish counters on it.
        this.addAbility(new EntersBattlefieldWithCountersAbility(CounterType.WISH.createInstance(3)));
        // {5}, {T}, Remove a wish counter from Ring of Three Wishes: Search your library for a card and put that card into your hand. Then shuffle your library. 
        Ability ability = new SimpleActivatedAbility(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false, true), new ManaCostsImpl<>("{5}"));
        ability.addCost(new TapSourceCost());
        ability.addCost(new RemoveCountersSourceCost(CounterType.WISH.createInstance()));
        this.addAbility(ability);
    }

    private RingOfThreeWishes(final RingOfThreeWishes card) {
        super(card);
    }

    @Override
    public RingOfThreeWishes copy() {
        return new RingOfThreeWishes(this);
    }
}
"#;

    pub(crate) fn ring_of_three_wishes() -> CardDefinition {
        extract_card(
            RING_OF_THREE_WISHES,
            "Ring of Three Wishes",
            "RingOfThreeWishes",
        )
        .unwrap()
        .card
    }

    #[test]
    fn ring_of_three_wishes_scenarios_cover_entry_counters_and_counter_cost() {
        let card = ring_of_three_wishes();
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 1);
        assert!(scenarios[0].expected.definition_json.is_some());
        // Every generated scenario passes on the true card.
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let expected = |id: &str| {
            &scenarios
                .iter()
                .find(|scenario| scenario.id == id)
                .unwrap_or_else(|| panic!("missing scenario {id}"))
                .expected
        };
        // Entering applies exactly three wish counters as a replacement (no trigger).
        let entry = expected("self-entry-ordinary-entry");
        assert!(entry.activation_error.is_none());
        assert!(entry.stack_depth == 0);
        let game = entry.search_game_json.as_ref().unwrap();
        assert!(game.contains(r#""counters":{"wish":3}"#), "{game}");
        // A valid activation pays {5}, taps, removes one wish counter, and tutors.
        let valid = expected("ability-1-activated-first-legal");
        assert!(valid.activation_error.is_none(), "{valid:?}");
        assert!(valid.mana.is_empty());
        let game = valid.search_game_json.as_ref().unwrap();
        assert!(game.contains(r#""counters":{"wish":2}"#), "{game}");
        assert!(valid.events.iter().any(|event| matches!(
            event,
            crate::engine::Event::LibrarySearchResolved { selected, revealed, shuffled: true }
                if selected.len() == 1 && revealed.is_empty()
        )));
        // Three activations (untapping between) exhaust the counters; the fourth fails.
        let exhausted = expected("ability-1-activated-cost-counters-exhaust");
        assert_eq!(
            exhausted.activation_error.as_deref(),
            Some("IllegalSelection")
        );
        assert_eq!(exhausted.hand_cards, 3);
        for id in [
            "ability-1-activated-no-cost-counters",
            "ability-1-activated-no-mana",
            "ability-1-activated-one-mana-short",
            "ability-1-activated-source-tapped",
            "ability-1-activated-repeat-while-tapped",
            "ability-1-activated-wrong-controller",
        ] {
            assert!(expected(id).activation_error.is_some(), "{id}");
        }
        // Any card type can be found.
        for id in [
            "ability-1-activated-select-land",
            "ability-1-activated-select-instant",
            "ability-1-activated-select-artifact",
            "ability-1-activated-select-sorcery",
            "ability-1-activated-select-second",
        ] {
            assert!(expected(id).activation_error.is_none(), "{id}");
        }
        // An unqualified search of a nonempty library must find a card.
        assert!(
            expected("ability-1-activated-decline")
                .activation_error
                .is_some()
        );
    }

    #[test]
    fn ring_of_three_wishes_mutations_are_killed_by_executed_behavior() {
        let card = ring_of_three_wishes();
        let scenarios = generate_scenarios(&card);
        let behavioral_suite = &scenarios[1..];
        let mutations = mana_permanent_mutations(&card);
        assert!(!mutations.is_empty());
        for required in [
            "enter with one more counter",
            "enter with one fewer counter",
            "change entry counter type",
            "remove self-entry replacement",
            "increase activation generic cost",
            "decrease activation generic cost",
            "restrict card filter to artifacts",
            "change card basic restriction",
            "invert search-to-hand reveal",
            "remove one more counter as a cost",
            "change removed counter type",
            "remove composite cost component",
            "search puts the card onto the battlefield instead of into hand",
            "replace search-to-hand with put-from-hand",
        ] {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == required),
                "missing mutation {required}"
            );
        }
        let survivors = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    behavioral_suite
                } else {
                    &scenarios[..]
                };
                verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect::<Vec<_>>();
        assert!(survivors.is_empty(), "survivors: {survivors:?}");
    }

    #[test]
    fn shared_mutation_entry_point_includes_reusable_search_mutations() {
        let card = crate::scenario::test_search_spell(crate::scenario::test_search_effect());
        let reusable = library_search_mutations(&card);
        let shared = mana_permanent_mutations(&card);
        assert!(reusable.iter().all(|mutation| {
            shared.iter().any(|other| {
                other.description == mutation.description && other.card == mutation.card
            })
        }));
    }
}
