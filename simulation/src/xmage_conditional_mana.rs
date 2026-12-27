//! Pinned-source extraction of the conditional and chosen-color mana sources at the pinned
//! XMage commit:
//!
//! - Delighted Halfling ({G} 1/2 Halfling Citizen): `ColorlessManaAbility` and
//!   `ConditionalAnyColorManaAbility(new TapSourceCost(), 1, new DelightedHalflingManaBuilder(),
//!   true)`, whose mana can be spent only to cast a legendary spell
//!   (`DelightedHalflingManaCondition`: a `SpellAbility` that is not activated, of a legendary
//!   object); the card's watcher records each spell that mana from that ability paid for, and
//!   its hidden `SimpleStaticAbility(Zone.ALL, DelightedHalflingCantCounterEffect)` stops
//!   `COUNTER` events for those spells (`Effect::AddConditionalManaAnyColor` with
//!   `SpellManaCondition::LegendarySpell` and `spell_cant_be_countered`).
//! - Cavern of Souls (land): `AsEntersBattlefieldAbility(new ChooseCreatureTypeEffect(
//!   Outcome.BoostCreature))`, `ColorlessManaAbility`, and the same conditional ability whose
//!   builder captures the source's chosen type when the mana is produced and whose condition
//!   (`CavernOfSoulsManaCondition extends CreatureCastManaCondition`) allows only creature
//!   spells with that type; same watcher/can't-counter pair
//!   (`SpellManaCondition::CreatureSpellOfChosenType`).
//! - Nykthos, Shrine to Nyx (legendary land): `ColorlessManaAbility` and
//!   `NykthosShrineToNyxManaAbility` (`{2}` `GenericManaCost` + `TapSourceCost`;
//!   `NykthosDynamicManaEffect` asks for a color and adds `DevotionCount` of it).
//! - Three Tree City (legendary land): `AsEntersBattlefieldAbility(new
//!   ChooseCreatureTypeEffect(Outcome.PutManaInPool))`, `ColorlessManaAbility`, and
//!   `ThreeTreeCityManaAbility` (`{2}`, `{T}`; adds, of a chosen color, the number of creatures
//!   its controller controls of the chosen type; nothing and no color choice if none).
//!
//! The `ValueHint`/`DevotionCount` hints are display-only. Each class is claimed only with its
//! canonical name and its exact pinned source (SHA-256), so any change at the pinned commit
//! fails closed. Sources of any other class are not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, ChosenColorManaCount, Cost, Effect, ManaSymbol,
    SpellManaCondition,
};
use crate::xmage::verify_pinned_source;

struct Pinned {
    class: &'static str,
    name: &'static str,
    sha256: &'static str,
    constructors: &'static [&'static str],
}

const PINNED: [Pinned; 4] = [
    Pinned {
        class: "DelightedHalfling",
        name: "Delighted Halfling",
        sha256: "6eef7511cd3c71aac4852c806b17b18b5a9a29f84763ef8b0adc1e9d4049943b",
        constructors: &[
            "ColorlessManaAbility",
            "ConditionalAnyColorManaAbility",
            "DelightedHalflingCantCounterEffect",
            "DelightedHalflingConditionalMana",
            "DelightedHalflingManaBuilder",
            "DelightedHalflingManaCondition",
            "DelightedHalflingWatcher",
            "MageInt",
            "MageObjectReference",
            "SimpleStaticAbility",
            "TapSourceCost",
        ],
    },
    Pinned {
        class: "CavernOfSouls",
        name: "Cavern of Souls",
        sha256: "497b437c479efbd3093369f0a2d67a9ab0be0445eebd628bc0786bfe8a2d8061",
        constructors: &[
            "AsEntersBattlefieldAbility",
            "CavernOfSoulsCantCounterEffect",
            "CavernOfSoulsConditionalMana",
            "CavernOfSoulsManaBuilder",
            "CavernOfSoulsManaCondition",
            "CavernOfSoulsWatcher",
            "ChooseCreatureTypeEffect",
            "ColorlessManaAbility",
            "ConditionalAnyColorManaAbility",
            "MageObjectReference",
            "SimpleStaticAbility",
            "TapSourceCost",
        ],
    },
    Pinned {
        class: "NykthosShrineToNyx",
        name: "Nykthos, Shrine to Nyx",
        sha256: "3c1c2aad768dc754c4e9c023dd58c50b01d863db65b07d2d439058fde0ca1502",
        constructors: &[
            "ChoiceColor",
            "ColorlessManaAbility",
            "GenericManaCost",
            "Mana",
            "NykthosDynamicManaEffect",
            "NykthosShrineToNyxManaAbility",
            "TapSourceCost",
        ],
    },
    Pinned {
        class: "ThreeTreeCity",
        name: "Three Tree City",
        sha256: "10a3dc2648aa0bcf39611245f5cd88270977141a7cc4d62ffdad90d2a7be32c5",
        constructors: &[
            "AsEntersBattlefieldAbility",
            "ChoiceColor",
            "ChooseCreatureTypeEffect",
            "ColorlessManaAbility",
            "FilterControlledCreaturePermanent",
            "GenericManaCost",
            "Mana",
            "PermanentsOnBattlefieldCount",
            "TapSourceCost",
            "ThreeTreeCityManaAbility",
            "ThreeTreeCityManaEffect",
            "ValueHint",
        ],
    },
];

fn mana_ability(cost: Cost, effect: Effect) -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects: vec![effect],
    }
}

fn colorless() -> Ability {
    mana_ability(
        Cost::TapSource,
        Effect::AddMana {
            mana: ManaSymbol::Colorless,
            amount: 1,
        },
    )
}

fn conditional(condition: SpellManaCondition) -> Ability {
    mana_ability(
        Cost::TapSource,
        Effect::AddConditionalManaAnyColor {
            amount: 1,
            condition,
            spell_cant_be_countered: true,
        },
    )
}

fn chosen_color(count: ChosenColorManaCount) -> Ability {
    mana_ability(
        Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(2)]),
            Cost::TapSource,
        ]),
        Effect::AddChosenColorManaPerCount { count },
    )
}

fn choose_creature_type() -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::ChooseCreatureTypeAsEnters],
    }
}

/// Extract one of the pinned classes, or `Ok(None)` for any other class.
pub fn extract_conditional_mana(
    source: &str,
    canonical_name: &str,
    expected_xmage_class: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Some(pinned) = PINNED
        .iter()
        .find(|pinned| pinned.class == expected_xmage_class)
    else {
        return Ok(None);
    };
    if canonical_name != pinned.name {
        bail!("{} requires its canonical name", pinned.class);
    }
    verify_pinned_source(source, pinned.sha256)?;
    let abilities = match pinned.class {
        "DelightedHalfling" => vec![colorless(), conditional(SpellManaCondition::LegendarySpell)],
        "CavernOfSouls" => vec![
            choose_creature_type(),
            colorless(),
            conditional(SpellManaCondition::CreatureSpellOfChosenType),
        ],
        "NykthosShrineToNyx" => vec![
            colorless(),
            chosen_color(ChosenColorManaCount::DevotionToChosenColor),
        ],
        "ThreeTreeCity" => vec![
            choose_creature_type(),
            colorless(),
            chosen_color(ChosenColorManaCount::CreaturesYouControlOfChosenType),
        ],
        _ => unreachable!("every pinned class is mapped"),
    };
    let mut card = characteristics.clone();
    card.abilities = abilities;
    if !crate::ir::is_conditional_mana_card(&card) {
        bail!(
            "{} characteristics differ from its supported shape",
            pinned.class
        );
    }
    Ok(Some((
        card,
        pinned
            .constructors
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [(&str, &str, &str); 4] = [
        (
            "DelightedHalfling",
            "Delighted Halfling",
            include_str!("../references/xmage/cards/delighted-halfling/source.java"),
        ),
        (
            "CavernOfSouls",
            "Cavern of Souls",
            include_str!("../references/xmage/cards/cavern-of-souls/source.java"),
        ),
        (
            "NykthosShrineToNyx",
            "Nykthos, Shrine to Nyx",
            include_str!("../references/xmage/cards/nykthos-shrine-to-nyx/source.java"),
        ),
        (
            "ThreeTreeCity",
            "Three Tree City",
            include_str!("../references/xmage/cards/three-tree-city/source.java"),
        ),
    ];

    #[test]
    fn pinned_sources_extract_exactly_and_near_misses_fail_closed() {
        for (class, name, source) in SOURCES {
            let extraction = crate::xmage::extract_card(source, name, class).expect(name);
            let card = extraction.card;
            assert!(crate::ir::is_conditional_mana_card(&card), "{name}");
            let generated = match class {
                "DelightedHalfling" => crate::generated::delighted_halfling::definition(),
                "CavernOfSouls" => crate::generated::cavern_of_souls::definition(),
                "NykthosShrineToNyx" => crate::generated::nykthos_shrine_to_nyx::definition(),
                _ => crate::generated::three_tree_city::definition(),
            };
            assert_eq!(card, *generated, "{name}");
            // Wrong canonical name, an edited source, and an unclaimed class.
            assert!(crate::xmage::extract_card(source, "Other Name", class).is_err());
            let edited = source.replacen("{T}: Add {C}.", "{T}: Add {C}{C}.", 1);
            assert!(crate::xmage::extract_card(&edited, name, class).is_err());
        }
        assert!(
            extract_conditional_mana(
                "",
                "X",
                "SomethingElse",
                &CardDefinition {
                    name: "X".into(),
                    mana_cost: vec![],
                    supertypes: vec![],
                    card_types: vec![],
                    subtypes: vec![],
                    power: 0,
                    toughness: 0,
                    abilities: vec![],
                    other_face: None,
                }
            )
            .unwrap()
            .is_none()
        );
    }
}
