use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::ir::{
    Ability, AbilityKind, AffectedPlayer, CardDefinition, CardType, ControllerPredicate, Cost,
    CounterType, Duration, Effect, Keyword, ManaSymbol, PermanentFilter, SearchLibraryFilter,
    Subtype, Supertype, TurnCondition, Zone,
};
use crate::xmage_mana::{ManaDiagnostic, extract_mana_permanent, validate_basic_land_constructor};

pub const PINNED_XMAGE_COMMIT: &str = "9baa6fdd2c78aa525b21b42a637c418c272999c2";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extraction {
    pub card: CardDefinition,
    pub semantic_nodes: usize,
    pub source_sha256: String,
    pub mapped_constructors: BTreeSet<String>,
}

fn extract_basic_land(
    source: &str,
    canonical_name: &str,
    class: &str,
    source_sha256: String,
) -> Result<Extraction> {
    let (subtype, mana, constructor, frame_method) = match class {
        "Forest" => (
            Subtype::Forest,
            ManaSymbol::Green,
            "GreenManaAbility",
            "setGreen",
        ),
        "Mountain" => (
            Subtype::Mountain,
            ManaSymbol::Red,
            "RedManaAbility",
            "setRed",
        ),
        "Island" => (
            Subtype::Named("Island".into()),
            ManaSymbol::Blue,
            "BlueManaAbility",
            "setBlue",
        ),
        "Plains" => (
            Subtype::Named("Plains".into()),
            ManaSymbol::White,
            "WhiteManaAbility",
            "setWhite",
        ),
        "Swamp" => (
            Subtype::Named("Swamp".into()),
            ManaSymbol::Black,
            "BlackManaAbility",
            "setBlack",
        ),
        _ => bail!("unsupported basic land class {class}"),
    };
    validate_basic_land_constructor(source, constructor, frame_method)?;
    let mapped_constructors = [constructor.to_owned()].into_iter().collect();
    let card = CardDefinition {
        name: canonical_name.into(),
        mana_cost: vec![],
        supertypes: vec![Supertype::Basic],
        card_types: vec![CardType::Land],
        subtypes: vec![subtype],
        power: 0,
        toughness: 0,
        abilities: vec![Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana { mana, amount: 1 }],
        }],
        other_face: None,
    };
    card.validate().map_err(|error| anyhow!(error))?;
    Ok(Extraction {
        semantic_nodes: count_semantic_nodes(&card),
        card,
        source_sha256,
        mapped_constructors,
    })
}

pub fn verify_pinned_source(source: &str, expected_sha256: &str) -> Result<()> {
    let actual = format!("{:x}", Sha256::digest(source.as_bytes()));
    if actual != expected_sha256 {
        bail!(
            "XMage source hash mismatch for commit {PINNED_XMAGE_COMMIT}: \
             expected {expected_sha256}, got {actual}"
        );
    }

    Ok(())
}

pub fn extract_card(
    source: &str,
    canonical_name: &str,
    expected_xmage_class: &str,
) -> Result<Extraction> {
    let source_sha256 = format!("{:x}", Sha256::digest(source.as_bytes()));
    // Etali, Primal Conqueror is the only supported transforming double-faced card.
    if let Some(extraction) =
        crate::xmage_etali::extract_etali(source, canonical_name, expected_xmage_class)?
    {
        return Ok(extraction);
    }
    verify_card_class(source, expected_xmage_class)?;
    // Two-faced cards (modal double-faced, adventurer) have their own constructor shapes.
    if let Some(extraction) =
        crate::xmage_faces::extract_two_faced(source, canonical_name, expected_xmage_class)?
    {
        return Ok(extraction);
    }
    if let Some(extraction) = extract_fetchland(source, canonical_name, expected_xmage_class)? {
        return Ok(extraction);
    }
    if source.contains(" extends BasicLand") {
        return extract_basic_land(source, canonical_name, expected_xmage_class, source_sha256);
    }
    let mana_cost = extract_mana_cost(source)?;
    let power = extract_optional_i32(source, r"this\.power\s*=\s*new MageInt\((-?\d+)\)")?;
    let toughness = extract_optional_i32(source, r"this\.toughness\s*=\s*new MageInt\((-?\d+)\)")?;

    let supertypes =
        extract_enum_values(
            source,
            "this.supertype.add(SuperType.",
            |value| match value {
                "LEGENDARY" => Ok(Supertype::Legendary),
                "BASIC" => Ok(Supertype::Basic),
                "SNOW" => Ok(Supertype::Snow),
                "WORLD" => Ok(Supertype::World),
                other => bail!("unsupported supertype {other}"),
            },
        )?;
    let subtypes = extract_enum_values(source, "this.subtype.add(SubType.", convert_subtype)?;
    let card_types = extract_card_types(source)?;

    let characteristics = CardDefinition {
        name: canonical_name.into(),
        mana_cost,
        supertypes,
        card_types,
        subtypes,
        power,
        toughness,
        abilities: vec![],
        other_face: None,
    };
    let (card, mapped_constructors) = if let Some(entry) =
        extract_self_entry(source, expected_xmage_class, &characteristics)?
    {
        entry
    } else if let Some(shockland) = extract_shockland(source, &characteristics)? {
        shockland
    } else if let Some(saga) =
        crate::xmage_urzas_saga::extract_urzas_saga(source, &characteristics)?
    {
        saga
    } else if let Some(walker) =
        crate::xmage_planeswalkers::extract_planeswalker(source, &characteristics)?
    {
        walker
    } else if let Some(search) = extract_library_search(
        source,
        canonical_name,
        expected_xmage_class,
        &characteristics,
    )? {
        search
    } else if source.contains("new AnyColorManaAbility") && source.contains("new TapTargetCost") {
        let (abilities, mapped) = extract_activated_abilities(source)?;
        let mut card = characteristics;
        card.abilities = abilities;
        (card, mapped)
    } else if source.contains("new SimpleStaticAbility")
        && source.contains("BelloBardOfTheBramblesEffect")
    {
        let (abilities, mapped) = extract_static_animation_ability(source)?;
        let mut card = characteristics;
        card.abilities = abilities;
        (card, mapped)
    } else if matches!(expected_xmage_class, "FoundryInspector" | "StoneCalendar") {
        let (name, hash, card_types, optional) = if expected_xmage_class == "FoundryInspector" {
            (
                "Foundry Inspector",
                "7a37e83a276159a47188991346065ce5ea60ad1b97e47aec0cb34e81fe981119",
                vec![CardType::Artifact],
                false,
            )
        } else {
            (
                "Stone Calendar",
                "f7d5ece9f9ad636ac9292309570e6c78cb8baca20aefde32db2da5c396cea446",
                vec![],
                true,
            )
        };
        if canonical_name != name {
            bail!("{expected_xmage_class} requires its canonical name");
        }
        verify_pinned_source(source, hash)?;
        let mut card = characteristics;
        card.abilities = vec![Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::ReduceSpellGenericCost {
                amount: 1,
                card_types,
                optional,
            }],
        }];
        let mut mapped: BTreeSet<String> = [
            "SimpleStaticAbility",
            "SpellsCostReductionControllerEffect",
            "FilterCard",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        if expected_xmage_class == "FoundryInspector" {
            mapped.insert("MageInt".into());
        }
        (card, mapped)
    } else if let Some(extraction) = crate::xmage_statics::extract_statics(
        source,
        canonical_name,
        expected_xmage_class,
        &characteristics,
    )? {
        extraction
    } else if let Some(extraction) = crate::xmage_conditional_mana::extract_conditional_mana(
        source,
        canonical_name,
        expected_xmage_class,
        &characteristics,
    )? {
        extraction
    } else if expected_xmage_class == "UnwindingClock" {
        if canonical_name != "Unwinding Clock" {
            bail!("UnwindingClock requires its canonical name");
        }
        verify_pinned_source(
            source,
            "af9b6cc0060db8c06838a826f304972f6a08ac53e5817c5b0a7c06759018eca3",
        )?;
        let mut card = characteristics;
        card.abilities = vec![Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::UntapDuringUntapStep {
                condition: TurnCondition::OtherPlayersTurn,
                card_types: vec![CardType::Artifact],
                controller: crate::ir::ControllerPredicate::You,
            }],
        }];
        (
            card,
            [
                "SimpleStaticAbility",
                "UnwindingClockEffect",
                "FilterArtifactPermanent",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        )
    } else if expected_xmage_class == "Exploration" {
        if canonical_name != "Exploration" {
            bail!("Exploration requires its canonical name");
        }
        verify_pinned_source(
            source,
            "444ed13a16979039aa3beaa0e3f171a5d1c2fe47fd606ff0010abee838cdb123",
        )?;
        let mut card = characteristics;
        card.abilities = vec![Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::AdditionalLandPlays { amount: 1 }],
        }];
        (
            card,
            ["SimpleStaticAbility", "PlayAdditionalLandsControllerEffect"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        )
    } else if let Some(extraction) =
        crate::xmage_land_trigger_overload::extract_land_trigger_overload(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_vehicle_historic::extract_vehicle_historic(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_cube_rings::extract_cube_rings(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_sokenzan_utopia_rex::extract_sokenzan_utopia_rex(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_lands::extract_lands_family(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_upkeep_draw::extract_upkeep_draw_family(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_portal_key_forge::extract_portal_key_forge(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_flail_fanatic_vaultborn::extract_flail_fanatic_vaultborn(
            source,
            &characteristics,
        )?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_random_spells::extract_random_spells(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_jeskas_will::extract_jeskas_will(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_ring_carnosaur::extract_ring_carnosaur(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_hanweir::extract_hanweir(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_alt_cost_modal::extract_alt_cost_modal(source, &characteristics)?
    {
        extraction
    } else if let Some(extraction) =
        crate::xmage_etb_tokens::extract_etb_tokens(source, &characteristics)?
    {
        extraction
    } else if let Some(spell) = crate::xmage_spell::extract_spell(source, &characteristics)? {
        spell
    } else if let Some(extraction) = extract_mana_permanent(source, &characteristics)? {
        if !extraction.diagnostics.is_empty() {
            let constructors = extraction
                .diagnostics
                .iter()
                .map(|diagnostic| match diagnostic {
                    ManaDiagnostic::UnrepresentedAbility { constructor } => constructor.as_str(),
                })
                .collect::<Vec<_>>();
            bail!("unrepresented XMage abilities prevent complete extraction: {constructors:?}");
        }

        let mut mapped = extraction.mapped_constructors;
        if source.contains("new MageInt(") {
            mapped.insert("MageInt".to_owned());
        }
        (extraction.card, mapped)
    } else {
        bail!("card has no mapped XMage ability constructor");
    };
    reject_unknown_semantic_constructors(source, &mapped_constructors)?;
    card.validate().map_err(|error| anyhow!(error))?;
    let semantic_nodes = count_semantic_nodes(&card);
    Ok(Extraction {
        card,
        semantic_nodes,
        source_sha256,
        mapped_constructors,
    })
}

pub(crate) fn java_tokens(source: &str) -> Result<Vec<String>> {
    let tokens = Regex::new(
        r#"(?s)"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|//[^\n]*|/\*.*?\*/|\s+|[A-Za-z_$][A-Za-z0-9_$]*|[0-9]+|."#,
    )?;
    Ok(tokens
        .find_iter(source)
        .map(|token| token.as_str())
        .filter(|token| {
            !token.starts_with("//")
                && !token.starts_with("/*")
                && !token.chars().all(char::is_whitespace)
        })
        .map(str::to_owned)
        .collect())
}

/// Validate the complete shared helper, including overload defaults and copy behavior.
pub fn verify_fetchland_helper(source: &str) -> Result<()> {
    let template =
        include_str!("../references/xmage/cards/arid-mesa/FetchLandActivatedAbility.java");
    verify_pinned_source(
        template,
        "c09b603e7cdcb6763563780247c874e480b14f45515377e689943e1e5123fd4a",
    )?;
    if java_tokens(source)? != java_tokens(template)? {
        bail!("unmapped FetchLandActivatedAbility helper semantics");
    }
    Ok(())
}

fn extract_fetchland(source: &str, name: &str, class: &str) -> Result<Option<Extraction>> {
    let named = |name: &str| Subtype::Named(name.into());
    let (canonical_name, template, hash, subtypes_any) = match class {
        "AridMesa" => (
            "Arid Mesa",
            include_str!("../references/xmage/cards/arid-mesa/source.java"),
            "f09910311874f7014b3b8cfc548ac7dc10bc592b5d34e004e078d01a82b0bf8b",
            vec![Subtype::Mountain, named("Plains")],
        ),
        "BloodstainedMire" => (
            "Bloodstained Mire",
            include_str!("../references/xmage/cards/bloodstained-mire/source.java"),
            "ad7b75c9e75559f73faa1cc900cf37d2c8469abdb53952ca03d462e19973c98b",
            vec![named("Swamp"), Subtype::Mountain],
        ),
        "FloodedStrand" => (
            "Flooded Strand",
            include_str!("../references/xmage/cards/flooded-strand/source.java"),
            "43c7e8e23621978279daef2a7d10a6697753a4bd309192baf3a8a652f1c1475e",
            vec![named("Plains"), named("Island")],
        ),
        "MistyRainforest" => (
            "Misty Rainforest",
            include_str!("../references/xmage/cards/misty-rainforest/source.java"),
            "44b93c3f5f7cc10db8408a9495ac943c2198f526557e59b3bbdc9ae3c7d1c9b0",
            vec![Subtype::Forest, named("Island")],
        ),
        "ScaldingTarn" => (
            "Scalding Tarn",
            include_str!("../references/xmage/cards/scalding-tarn/source.java"),
            "088ec8f0920bb0db447127d3ec526f2e2beafb0b82e43b56be1aafbeab690e34",
            vec![named("Island"), Subtype::Mountain],
        ),
        "VerdantCatacombs" => (
            "Verdant Catacombs",
            include_str!("../references/xmage/cards/verdant-catacombs/source.java"),
            "44afa154e9d85c3a39e679f2353b7c2c6c48b173acd567c6dfacb86b0f0378f3",
            vec![named("Swamp"), Subtype::Forest],
        ),
        "WindsweptHeath" => (
            "Windswept Heath",
            include_str!("../references/xmage/cards/windswept-heath/source.java"),
            "4b1e52e55dc9b88b8aa70605cde948e5f20e8b81d99391f84f31ffa5c7abd31a",
            vec![Subtype::Forest, named("Plains")],
        ),
        "WoodedFoothills" => (
            "Wooded Foothills",
            include_str!("../references/xmage/cards/wooded-foothills/source.java"),
            "481a537e0861c1747c2659faaeefbd7a26a1d893e136501413e4ce13eb5131ac",
            vec![Subtype::Mountain, Subtype::Forest],
        ),
        "PrismaticVista" => (
            "Prismatic Vista",
            include_str!("../references/xmage/cards/prismatic-vista/source.java"),
            "814e71f9de24ddddee179afe849f293a7a3370ebbe24cad34a85f709a10eedf3",
            vec![],
        ),
        _ if source.contains("FetchLandActivatedAbility") => {
            bail!("unsupported fetchland card class {class}");
        }
        _ => return Ok(None),
    };
    verify_pinned_source(template, hash)?;
    if name != canonical_name {
        bail!("fetchland class {class} requires canonical name {canonical_name}");
    }
    if java_tokens(source)? != java_tokens(template)? {
        bail!("unmapped fetchland Java semantics for {class}: expected complete pinned card");
    }
    let vista = class == "PrismaticVista";
    let mapped_constructors: BTreeSet<String> = if vista {
        [
            "SimpleActivatedAbility",
            "SearchLibraryPutInPlayEffect",
            "TargetCardInLibrary",
            "TapSourceCost",
            "PayLifeCost",
            "SacrificeSourceCost",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    } else {
        verify_fetchland_helper(include_str!(
            "../references/xmage/cards/arid-mesa/FetchLandActivatedAbility.java"
        ))?;
        [
            "ObjectColor",
            "FetchLandActivatedAbility",
            "FilterCard",
            "TargetCardInLibrary",
            "SearchLibraryPutInPlayEffect",
            "TapSourceCost",
            "PayLifeCost",
            "SacrificeSourceCost",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    };
    // Four pinned cards use null rather than "" for their absent printed mana cost.
    let card = CardDefinition {
        name: canonical_name.into(),
        mana_cost: vec![],
        supertypes: vec![],
        card_types: vec![CardType::Land],
        subtypes: vec![],
        power: 0,
        toughness: 0,
        abilities: vec![Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Composite(vec![
                Cost::TapSource,
                Cost::PayLife(1),
                Cost::SacrificeSource,
            ]),
            targets: vec![],
            effects: vec![Effect::SearchLibraryPut {
                filter: SearchLibraryFilter {
                    card_types: if vista { vec![CardType::Land] } else { vec![] },
                    subtypes_any,
                    basic: vista.then_some(true),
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
            }],
        }],
        other_face: None,
    };
    reject_unknown_semantic_constructors(source, &mapped_constructors)?;
    card.validate().map_err(|error| anyhow!(error))?;
    Ok(Some(Extraction {
        semantic_nodes: count_semantic_nodes(&card),
        card,
        source_sha256: format!("{:x}", Sha256::digest(source.as_bytes())),
        mapped_constructors,
    }))
}

fn extract_self_entry(
    source: &str,
    class: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    use crate::ir::{Condition, EntryFailureDestination, EntryReplacement};
    let (name, template, hash, replacement, constructors, mana) = match class {
        "StompingGround" => (
            "Stomping Ground",
            include_str!("../references/xmage/cards/stomping-ground/source.java"),
            "ca22dab2e8d3e6ce9dc4f5785124bc40f051875bd0333203dffbc02ffd46eb99",
            EntryReplacement::TappedUnlessPaysLife { amount: 2 },
            vec![
                "AsEntersBattlefieldAbility",
                "TapSourceUnlessPaysEffect",
                "PayLifeCost",
                "RedManaAbility",
                "GreenManaAbility",
            ],
            vec![
                Effect::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                },
                Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                },
            ],
        ),
        "SpireGarden" => (
            "Spire Garden",
            include_str!("../references/xmage/cards/spire-garden/source.java"),
            "b60ac1078d8681ede9f1abcf0b8337c5f66c5fd5a517f501db8addf43895ff22",
            EntryReplacement::TappedUnless {
                condition: Condition::ActiveOpponentsAtLeast(2),
            },
            vec![
                "EntersBattlefieldTappedUnlessAbility",
                "RedManaAbility",
                "GreenManaAbility",
            ],
            vec![
                Effect::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                },
                Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                },
            ],
        ),
        // Battlebond's other bond lands share Spire Garden's exact shape (same condition
        // singleton, same mana-ability helpers), differing only in their two colors.
        "BountifulPromenade" => (
            "Bountiful Promenade",
            include_str!("../references/xmage/cards/bountiful-promenade/source.java"),
            "cad43964791ebe3aa278fca280ed37b848a00ebf47af05adbb8a7e4280ea1ce7",
            EntryReplacement::TappedUnless {
                condition: Condition::ActiveOpponentsAtLeast(2),
            },
            vec![
                "EntersBattlefieldTappedUnlessAbility",
                "GreenManaAbility",
                "WhiteManaAbility",
            ],
            vec![
                Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                },
                Effect::AddMana {
                    mana: ManaSymbol::White,
                    amount: 1,
                },
            ],
        ),
        "SpectatorSeating" => (
            "Spectator Seating",
            include_str!("../references/xmage/cards/spectator-seating/source.java"),
            "bbe5fd87352cd353de91ee8b6925020c218529ddcd8ad9ef7bbea0f76d49fa60",
            EntryReplacement::TappedUnless {
                condition: Condition::ActiveOpponentsAtLeast(2),
            },
            vec![
                "EntersBattlefieldTappedUnlessAbility",
                "RedManaAbility",
                "WhiteManaAbility",
            ],
            vec![
                Effect::AddMana {
                    mana: ManaSymbol::Red,
                    amount: 1,
                },
                Effect::AddMana {
                    mana: ManaSymbol::White,
                    amount: 1,
                },
            ],
        ),
        "MoxDiamond" => (
            "Mox Diamond",
            include_str!("../references/xmage/cards/mox-diamond/source.java"),
            "b939d1c8e96974377b326432bb18c1c3b194c4bd5f4dd44a8ff8e8267e8f8335",
            EntryReplacement::OptionalDiscard {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Land],
                    subtypes_any: vec![],
                    basic: None,
                },
                otherwise: EntryFailureDestination::OwnerGraveyard,
            },
            vec![
                "SimpleStaticAbility",
                "MoxDiamondReplacementEffect",
                "TargetCardInHand",
                "FilterLandCard",
                "DiscardTargetCost",
                "AnyColorManaAbility",
            ],
            vec![Effect::AddManaAnyColor { amount: 1 }],
        ),
        _ => return Ok(None),
    };
    if characteristics.name != name {
        bail!("self-entry class {class} requires canonical name {name}");
    }
    // Custom Java control flow is accepted only as a whole pinned implementation.
    // This covers helper methods and every branch, not just constructor names.
    verify_pinned_source(template, hash)?;
    if source != template {
        bail!("unmapped self-entry constructor, statement, or replacement branch in {class}");
    }
    let mut card = characteristics.clone();
    card.abilities.push(Ability {
        kind: AbilityKind::Replacement,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::SelfEntry { replacement }],
    });
    card.abilities
        .extend(mana.into_iter().map(|effect| Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![effect],
        }));
    Ok(Some((
        card,
        constructors.into_iter().map(str::to_owned).collect(),
    )))
}
/// Extract a shockland: a dual land whose only entry replacement is paying
/// life to enter untapped, plus plain colored mana abilities.
///
/// The shape is exactly the ten Ravnica shocklands: one `super` land call,
/// subtype adds, one `AsEntersBattlefieldAbility` wrapping
/// `TapSourceUnlessPaysEffect(PayLifeCost(N))` with its matching reminder
/// text, and plain `XxxManaAbility` adds. Any other statement means the card
/// is not this shape and later extractors decide its fate.
fn extract_shockland(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
    if !source.contains("TapSourceUnlessPaysEffect") {
        return Ok(None);
    }
    let body = primary_constructor_body(source)?;
    let statements = split_statements(&strip_comments(body))?;
    let superclass = Regex::new(
        r#"^super\s*\(\s*(?:ownerId|null)\s*,\s*(?:setInfo|null)\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.LAND\s*\}\s*,\s*(?:""|null)\s*\)$"#,
    )?;
    let enum_statement = Regex::new(
        r"^this\.(?:subtype\.add\(SubType\.[A-Z0-9_]+(?:\s*,\s*SubType\.[A-Z0-9_]+)*|supertype\.add\(SuperType\.[A-Z0-9_]+(?:\s*,\s*SuperType\.[A-Z0-9_]+)*)\)$",
    )?;
    let entry = Regex::new(
        r#"^this\.addAbility\s*\(\s*new\s+AsEntersBattlefieldAbility\s*\(\s*new\s+TapSourceUnlessPaysEffect\s*\(\s*new\s+PayLifeCost\s*\(\s*(\d+)\s*\)\s*\)\s*,\s*"you may pay (\d+) life\. If you don't, it enters tapped"\s*\)\s*\)$"#,
    )?;
    let mana_ability = Regex::new(
        r"^this\.addAbility\s*\(\s*new\s+(White|Blue|Black|Red|Green|Colorless)ManaAbility\s*\(\s*\)\s*\)$",
    )?;
    let mut superclass_calls = 0;
    let mut entry_cost: Option<u8> = None;
    let mut mana: Vec<(ManaSymbol, String)> = Vec::new();
    for statement in statements {
        let statement = statement.trim();
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        if enum_statement.is_match(statement) {
            continue;
        }
        if let Some(captures) = entry.captures(statement) {
            let cost: u8 = captures[1].parse()?;
            let text: u8 = captures[2].parse()?;
            if cost != text {
                bail!("shockland entry life payment disagrees with its reminder text");
            }
            if entry_cost.replace(cost).is_some() {
                bail!("shockland has multiple entry replacements");
            }
            continue;
        }
        if let Some(captures) = mana_ability.captures(statement) {
            let (symbol, constructor) = match &captures[1] {
                "White" => (ManaSymbol::White, "WhiteManaAbility"),
                "Blue" => (ManaSymbol::Blue, "BlueManaAbility"),
                "Black" => (ManaSymbol::Black, "BlackManaAbility"),
                "Red" => (ManaSymbol::Red, "RedManaAbility"),
                "Green" => (ManaSymbol::Green, "GreenManaAbility"),
                "Colorless" => (ManaSymbol::Colorless, "ColorlessManaAbility"),
                _ => unreachable!("mana ability regex only matches known colors"),
            };
            mana.push((symbol, constructor.to_owned()));
            continue;
        }
        return Ok(None);
    }
    let Some(entry_cost) = entry_cost else {
        return Ok(None);
    };
    if superclass_calls != 1 {
        bail!("shockland requires exactly one mapped superclass constructor");
    }
    if characteristics.subtypes.len() != 2 {
        bail!("shockland requires exactly two land subtypes");
    }
    if mana.is_empty() {
        bail!("shockland requires at least one mana ability");
    }
    let mut card = characteristics.clone();
    let mut abilities = vec![Ability {
        kind: AbilityKind::Replacement,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::SelfEntry {
            replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount: entry_cost },
        }],
    }];
    abilities.extend(mana.iter().map(|(symbol, _)| Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddMana {
            mana: *symbol,
            amount: 1,
        }],
    }));
    card.abilities = abilities;
    let mut mapped: BTreeSet<String> = [
        "AsEntersBattlefieldAbility",
        "TapSourceUnlessPaysEffect",
        "PayLifeCost",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for (_, constructor) in &mana {
        mapped.insert(constructor.clone());
    }
    Ok(Some((card, mapped)))
}

/// Claim Jumper ({2}{W} 3/3 Rabbit Mercenary) at the pinned commit, claimed only with its
/// exact source (SHA-256): `VigilanceAbility.getInstance()` and
/// `EntersBattlefieldTriggeredAbility(new SearchLibraryPutInPlayEffect(new
/// TargetCardInLibrary(filter), true), true).withInterveningIf(condition)` plus
/// `addEffect(new ConditionalOneShotEffect(new SearchLibraryPutInPlayEffect(new
/// TargetCardInLibrary(filter), true, false, true), condition, ...))`, where `filter` is
/// `FilterCard("Plains card")` + `SubType.PLAINS.getPredicate()` and `condition` is
/// `OpponentControlsMoreCondition(StaticFilters.FILTER_LANDS)` (`ir::is_claim_jumper_card`).
/// XMage shuffles after each search; so does the IR (the shuffle is part of each search).
fn extract_claim_jumper(
    source: &str,
    canonical_name: &str,
    characteristics: &CardDefinition,
) -> Result<(CardDefinition, BTreeSet<String>)> {
    if canonical_name != "Claim Jumper" {
        bail!("ClaimJumper class claimed for {canonical_name}");
    }
    verify_pinned_source(
        source,
        "6e799748d3b943ac2548cd8e943238e37db935aa6c0302b57b3b0b20efa0e4ce",
    )?;
    let mut card = characteristics.clone();
    card.abilities = vec![
        Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword {
                keyword: crate::ir::Keyword::Vigilance,
            }],
        },
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::EntersBattlefield,
                condition: Some(crate::ir::Condition::OpponentControlsMoreLands),
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![
                crate::ir::claim_jumper_plains_search(),
                Effect::RepeatPreviousSearchIf {
                    condition: crate::ir::Condition::OpponentControlsMoreLands,
                },
            ],
        },
    ];
    if !crate::ir::is_claim_jumper_card(&card) {
        bail!("Claim Jumper's characteristics differ from its pinned shape");
    }
    let mapped = [
        "MageInt",
        "VigilanceAbility",
        "EntersBattlefieldTriggeredAbility",
        "SearchLibraryPutInPlayEffect",
        "TargetCardInLibrary",
        "FilterCard",
        "OpponentControlsMoreCondition",
        "ConditionalOneShotEffect",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    Ok((card, mapped))
}

fn extract_library_search(
    source: &str,
    canonical_name: &str,
    class: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    if class == "ClaimJumper" {
        return extract_claim_jumper(source, canonical_name, characteristics).map(Some);
    }
    let (name, template, hash, filter, tapped, filter_constructor) = match class {
        "NaturesLore" => (
            "Nature's Lore",
            include_str!("../references/xmage/cards/natures-lore/source.java"),
            "2b5bd10dccb43b29e3e86ec89f39fee951408adc0067ef303afde2757ec8ca8d",
            SearchLibraryFilter {
                card_types: vec![],
                subtypes_any: vec![Subtype::Forest],
                basic: None,
            },
            false,
            Some("FilterCard"),
        ),
        "ThreeVisits" => (
            "Three Visits",
            include_str!("../references/xmage/cards/three-visits/source.java"),
            "82aaa1fee9ce63c30f08f716dd6558e7820fed93a313b861029564d89753a03d",
            SearchLibraryFilter {
                card_types: vec![CardType::Land],
                subtypes_any: vec![Subtype::Forest],
                basic: None,
            },
            false,
            Some("FilterLandCard"),
        ),
        "RampantGrowth" => (
            "Rampant Growth",
            include_str!("../references/xmage/cards/rampant-growth/source.java"),
            "076a03948d6fc5d84f695fe231afbf22f0cd57d9e4d7f7ae897d7eb1ca61f146",
            SearchLibraryFilter {
                card_types: vec![CardType::Land],
                subtypes_any: vec![],
                basic: Some(true),
            },
            true,
            None,
        ),
        "Farseek" => (
            "Farseek",
            include_str!("../references/xmage/cards/farseek/source.java"),
            "16c3ff07c3e9f75556b44d4c1f3068ca24ca4f13719bb146eb6b3bbf12310aeb",
            SearchLibraryFilter {
                card_types: vec![],
                subtypes_any: vec![
                    Subtype::Named("Plains".into()),
                    Subtype::Named("Island".into()),
                    Subtype::Named("Swamp".into()),
                    Subtype::Mountain,
                ],
                basic: None,
            },
            true,
            Some("FilterCard"),
        ),
        "CropRotation" => (
            "Crop Rotation",
            include_str!("../references/xmage/cards/crop-rotation/source.java"),
            "8ea36284937cc4c0f72df26ba51973478b8f93c07d965ed7dc5da0ac68a40107",
            SearchLibraryFilter {
                card_types: vec![CardType::Land],
                subtypes_any: vec![],
                basic: None,
            },
            false,
            Some("FilterLandCard"),
        ),
        _ if source.contains("SearchLibraryPutInPlayEffect") => {
            bail!("unsupported library-search card class {class}");
        }
        _ => return Ok(None),
    };
    verify_pinned_source(template, hash)?;
    if canonical_name != name {
        bail!("library-search class {class} requires canonical name {name}");
    }
    // Exact Java token coverage rejects extra statements, branches, predicates and overloads.
    // Whitespace/comments may differ, but string literals remain semantically significant.
    let tokens = Regex::new(
        r#"(?s)"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/|\s+|[A-Za-z_$][A-Za-z0-9_$]*|[0-9]+|."#,
    )?;
    let normalized = |text: &str| {
        tokens
            .find_iter(text)
            .map(|value| value.as_str())
            .filter(|value| {
                !value.starts_with("//")
                    && !value.starts_with("/*")
                    && !value.chars().all(char::is_whitespace)
            })
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    if normalized(source) != normalized(template) {
        bail!(
            "unmapped library-search Java semantics for {class}: expected complete pinned constructor and filter"
        );
    }
    // Crop Rotation's "As an additional cost to cast this spell, sacrifice a land."
    let cost = if class == "CropRotation" {
        Cost::SacrificeTarget {
            filter: crate::ir::sacrifice_a_land_filter(),
        }
    } else {
        Cost::None
    };
    let mut card = characteristics.clone();
    card.abilities = vec![Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects: vec![Effect::SearchLibraryPut {
            filter,
            minimum: 1,
            maximum: 1,
            optional: false,
            fail_to_find: true,
            tapped,
            reveal: false,
            shuffle: true,
            library_owner: AffectedPlayer::Controller,
            destination: Zone::Battlefield,
            destination_controller: AffectedPlayer::Controller,
        }],
    }];
    let mut mapped = ["SearchLibraryPutInPlayEffect", "TargetCardInLibrary"]
        .into_iter()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if let Some(constructor) = filter_constructor {
        mapped.insert(constructor.into());
    }
    if class == "CropRotation" {
        if !crate::ir::is_crop_rotation_card(&card) {
            bail!("Crop Rotation's characteristics differ from its pinned shape");
        }
        mapped.insert("SacrificeTargetCost".into());
    }
    Ok(Some((card, mapped)))
}

fn extract_activated_abilities(source: &str) -> Result<(Vec<Ability>, BTreeSet<String>)> {
    let filter = PermanentFilter {
        controller: ControllerPredicate::You,
        token: source.contains("filter.add(TokenPredicate.TRUE)"),
        untapped: source.contains("filter.add(TappedPredicate.UNTAPPED)"),
        card_types: Vec::new(),
        excluded_subtypes: Vec::new(),
        minimum_mana_value: None,
    };
    if !filter.token || !filter.untapped {
        bail!("tap-target source is missing a mapped permanent filter predicate");
    }

    let mana_count = capture_usize(
        source,
        r"AnyColorManaAbility\s*\(\s*new TapTargetCost\s*\(\s*new TargetControlledPermanent\s*\(\s*(\d+)\s*,\s*filter",
    )?;
    let draw = Regex::new(
        r"(?s)new SimpleActivatedAbility\s*\(\s*new DrawCardSourceControllerEffect\s*\(\s*(\d+)\s*\)\s*,\s*new TapTargetCost\s*\(\s*new TargetControlledPermanent\s*\(\s*(\d+)\s*,\s*filter",
    )?
    .captures(source)
    .context("missing draw activated ability")?;
    let draw_amount = draw[1].parse::<u8>()?;
    let draw_count = draw[2].parse::<usize>()?;
    let counters = Regex::new(
        r"(?s)new SimpleActivatedAbility\s*\(\s*new AddCountersSourceEffect\s*\(\s*CounterType\.P1P1\.createInstance\s*\(\s*(\d+)\s*\)\s*\)\s*,\s*new TapTargetCost\s*\(\s*new TargetControlledPermanent\s*\(\s*(\d+)\s*,\s*filter",
    )?
    .captures(source)
    .context("missing counter activated ability")?;
    let counter_amount = counters[1].parse::<u8>()?;
    let counter_count = counters[2].parse::<usize>()?;

    if !source.contains("GainAbilitySourceEffect(TrampleAbility.getInstance(), Duration.EndOfTurn)")
    {
        bail!("unsupported or missing temporary trample effect");
    }

    let mapped: BTreeSet<String> = [
        "MageInt",
        "FilterControlledPermanent",
        "AnyColorManaAbility",
        "TapTargetCost",
        "TargetControlledPermanent",
        "SimpleActivatedAbility",
        "DrawCardSourceControllerEffect",
        "AddCountersSourceEffect",
        "GainAbilitySourceEffect",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    let make_cost = |count| Cost::TapPermanents {
        count,
        filter: filter.clone(),
    };
    Ok((
        vec![
            Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: make_cost(mana_count),
                targets: vec![],
                effects: vec![Effect::AddManaAnyColor { amount: 1 }],
            },
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost: make_cost(draw_count),
                targets: vec![],
                effects: vec![Effect::DrawCards {
                    amount: draw_amount,
                }],
            },
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost: make_cost(counter_count),
                targets: vec![],
                effects: vec![
                    Effect::AddCountersToSource {
                        counter: CounterType::PlusOnePlusOne,
                        amount: counter_amount,
                    },
                    Effect::GrantKeywordToSource {
                        keyword: Keyword::Trample,
                        duration: Duration::EndOfTurn,
                    },
                ],
            },
        ],
        mapped,
    ))
}

fn extract_static_animation_ability(source: &str) -> Result<(Vec<Ability>, BTreeSet<String>)> {
    for required in [
        "source.isControlledBy(game.getActivePlayerId())",
        "CardType.ARTIFACT.getPredicate()",
        "CardType.ENCHANTMENT.getPredicate()",
        "Predicates.not(SubType.EQUIPMENT.getPredicate())",
        "Predicates.not(SubType.AURA.getPredicate())",
        "permanent.addCardType(game, CardType.CREATURE)",
        "permanent.addSubType(game, SubType.ELEMENTAL)",
        "IndestructibleAbility.getInstance()",
        "HasteAbility.getInstance()",
    ] {
        if !source.contains(required) {
            bail!("static animation source is missing mapped semantic {required}");
        }
    }
    let minimum_mana_value = capture_usize(
        source,
        r"ManaValuePredicate\s*\(\s*ComparisonType\.OR_GREATER\s*,\s*(\d+)\s*\)",
    )? as u8;
    let power = extract_i32(source, r"setModifiedBaseValue\((\d+)\)")?;
    let toughness = Regex::new(r"getToughness\(\)\.setModifiedBaseValue\((\d+)\)")?
        .captures(source)
        .context("missing static animation toughness")?[1]
        .parse::<i32>()?;
    let combat_damage_draw = capture_usize(
        source,
        r"DealsCombatDamageToAPlayerTriggeredAbility\s*\(\s*new DrawCardSourceControllerEffect\s*\(\s*(\d+)\s*\)",
    )? as u8;
    let filter = PermanentFilter {
        controller: ControllerPredicate::You,
        token: false,
        untapped: false,
        card_types: vec![CardType::Artifact, CardType::Enchantment],
        excluded_subtypes: vec![Subtype::Equipment, Subtype::Aura],
        minimum_mana_value: Some(minimum_mana_value),
    };
    let mapped = [
        "MageInt",
        "SimpleStaticAbility",
        "BelloBardOfTheBramblesEffect",
        "FilterControlledPermanent",
        "ManaValuePredicate",
        "MageObjectReference",
        "DealsCombatDamageToAPlayerTriggeredAbility",
        "DrawCardSourceControllerEffect",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    Ok((
        vec![Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::AnimatePermanents {
                condition: TurnCondition::YourTurn,
                filter,
                power,
                toughness,
                subtype: Subtype::Elemental,
                keywords: vec![Keyword::Indestructible, Keyword::Haste],
                combat_damage_draw,
            }],
        }],
        mapped,
    ))
}

fn verify_card_class(source: &str, expected: &str) -> Result<()> {
    let class = Regex::new(
        r"public (?:final )?class ([A-Za-z0-9]+) extends (?:CardImpl|BasicLand|ModalDoubleFacedCard|TransformCard|AdventureCard)",
    )?
    .captures(source)
    .context("missing public XMage card class")?[1]
        .to_string();
    if class != expected {
        bail!("expected XMage class {expected}, found {class}");
    }
    Ok(())
}

fn extract_mana_cost(source: &str) -> Result<Vec<ManaSymbol>> {
    let pattern =
        Regex::new(r#"new\s+CardType\s*\[\s*\]\s*\{([^}]+)}\s*,\s*(?:"([^"]*)"|(null))\s*\)"#)?;
    let captures = pattern.captures(source).context("missing mana cost")?;
    let raw = if let Some(cost) = captures.get(2) {
        cost.as_str()
    } else if captures[1].trim() == "CardType.LAND" {
        ""
    } else {
        bail!("absent nonland mana costs require distinct casting rules");
    };
    // `{X}` is only valid in a printed spell cost (never in an activation cost); whether
    // the card is an X spell at all is checked by `CardDefinition::validate`.
    let without_x = raw.replace("{X}", "");
    let mut symbols = parse_mana_symbols(&without_x)?;
    // One or more leading `{X}` (`{X}{X}{G}`: each `{X}` is paid as X, CR 107.3a and
    // `game::GameState::casting_cost_with_x`).
    let x_count = raw.matches("{X}").count();
    if x_count > 0 {
        if !raw.starts_with(&"{X}".repeat(x_count)) {
            bail!("unmapped mana cost {raw}: only leading {{X}} symbols are mapped");
        }
        for _ in 0..x_count {
            symbols.insert(0, ManaSymbol::X);
        }
    }
    Ok(symbols)
}

/// Parses the `{...}` symbols of an XMage mana-cost string (shared by printed card costs and
/// `ManaCostsImpl` activation costs).
pub(crate) fn parse_mana_symbols(raw: &str) -> Result<Vec<ManaSymbol>> {
    Regex::new(r"\{([^}]+)\}")?
        .captures_iter(raw)
        .map(|capture| match &capture[1] {
            "W" => Ok(ManaSymbol::White),
            "U" => Ok(ManaSymbol::Blue),
            "B" => Ok(ManaSymbol::Black),
            "R" => Ok(ManaSymbol::Red),
            "G" => Ok(ManaSymbol::Green),
            "C" => Ok(ManaSymbol::Colorless),
            "G/W" => Ok(ManaSymbol::HybridGreenWhite),
            value => value
                .parse::<u8>()
                .map(ManaSymbol::Generic)
                .map_err(Into::into),
        })
        .collect()
}

pub(crate) fn extract_card_types(source: &str) -> Result<Vec<CardType>> {
    let raw = Regex::new(r"new\s+CardType\s*\[\s*\]\s*\{([^}]+)\}")?
        .captures(source)
        .context("missing card types")?[1]
        .to_string();
    Regex::new(r"CardType\.([A-Z]+)")?
        .captures_iter(&raw)
        .map(|capture| match &capture[1] {
            "CREATURE" => Ok(CardType::Creature),
            "ARTIFACT" => Ok(CardType::Artifact),
            "ENCHANTMENT" => Ok(CardType::Enchantment),
            "LAND" => Ok(CardType::Land),
            "INSTANT" => Ok(CardType::Instant),
            "SORCERY" => Ok(CardType::Sorcery),
            "PLANESWALKER" => Ok(CardType::Planeswalker),
            "BATTLE" => Ok(CardType::Battle),
            other => bail!("unsupported card type {other}"),
        })
        .collect()
}

fn convert_subtype(value: &str) -> Result<Subtype> {
    match value {
        "RABBIT" => Ok(Subtype::Rabbit),
        "WARRIOR" => Ok(Subtype::Warrior),
        "RACCOON" => Ok(Subtype::Raccoon),
        "BARD" => Ok(Subtype::Bard),
        "EQUIPMENT" => Ok(Subtype::Equipment),
        "AURA" => Ok(Subtype::Aura),
        "ELEMENTAL" => Ok(Subtype::Elemental),
        "FOREST" => Ok(Subtype::Forest),
        "MOUNTAIN" => Ok(Subtype::Mountain),
        other => Ok(Subtype::Named(other.to_owned())),
    }
}

fn extract_i32(source: &str, pattern: &str) -> Result<i32> {
    Ok(Regex::new(pattern)?
        .captures(source)
        .context("missing integer characteristic")?[1]
        .parse()?)
}

fn extract_optional_i32(source: &str, pattern: &str) -> Result<i32> {
    let captures = Regex::new(pattern)?.captures(source);
    if let Some(captures) = captures {
        return captures[1].parse().map_err(Into::into);
    }
    let characteristic = if pattern.contains("power") {
        "this.power"
    } else {
        "this.toughness"
    };
    if source.contains(characteristic) {
        bail!("unmapped printed characteristic expression for {characteristic}");
    }
    Ok(0)
}

fn capture_usize(source: &str, pattern: &str) -> Result<usize> {
    Ok(Regex::new(pattern)?
        .captures(source)
        .context("missing numeric semantic value")?[1]
        .parse()?)
}

fn extract_enum_values<T>(
    source: &str,
    prefix: &str,
    convert: impl Fn(&str) -> Result<T>,
) -> Result<Vec<T>> {
    let (call, enum_prefix) = prefix
        .split_once(".add(")
        .context("enum characteristic prefix must contain an add call")?;
    let call = format!("{call}.add");
    let call_pattern = format!(r"{}\s*\(([^)]*)\)", regex::escape(&call));
    let value_pattern = format!(r"^\s*{}\s*([A-Z0-9_]+)\s*$", regex::escape(enum_prefix));
    let value_regex = Regex::new(&value_pattern)?;
    let mut values = Vec::new();
    for call_captures in Regex::new(&call_pattern)?.captures_iter(source) {
        let arguments = &call_captures[1];
        for part in arguments.split(',') {
            let value = value_regex
                .captures(part)
                .with_context(|| format!("unsupported enum characteristic argument: {part}"))?;
            values.push(convert(&value[1])?);
        }
    }
    Ok(values)
}

fn reject_unknown_semantic_constructors(source: &str, mapped: &BTreeSet<String>) -> Result<()> {
    let card_class = Regex::new(
        r"public (?:final )?class ([A-Za-z0-9]+) extends (?:CardImpl|BasicLand|ModalDoubleFacedCard|TransformCard|AdventureCard)",
    )?
        .captures(source)
        .map(|capture| capture[1].to_string());
    let ignored: BTreeSet<&str> = ["CardType"].into_iter().collect();
    let constructors = Regex::new(r"\bnew\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?
        .captures_iter(source)
        .map(|capture| capture[1].to_string())
        .collect::<BTreeSet<_>>();
    let unknown: Vec<_> = constructors
        .iter()
        .filter(|name| {
            !mapped.contains(*name)
                && !ignored.contains(name.as_str())
                && card_class.as_ref() != Some(*name)
        })
        .collect();
    if !unknown.is_empty() {
        bail!("unmapped XMage semantic constructors: {unknown:?}");
    }
    Ok(())
}

pub fn count_semantic_nodes(card: &CardDefinition) -> usize {
    let characteristics = 6 + card.supertypes.len() + card.subtypes.len();
    let abilities = card
        .abilities
        .iter()
        .map(|ability| {
            1 + 1
                + ability.effects.len()
                + usize::from(ability.trigger.is_some())
                + usize::from(ability.activation_condition.is_some())
        })
        .sum::<usize>();
    let other_face = match card.other_face.as_deref() {
        Some(
            crate::ir::OtherFace::ModalBack(face)
            | crate::ir::OtherFace::Adventure(face)
            | crate::ir::OtherFace::TransformBack { face, .. },
        ) => 1 + count_semantic_nodes(face),
        None => 0,
    };
    characteristics + abilities + other_face
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_null_land_cost_is_not_a_free_nonland_spell() {
        assert_eq!(
            extract_mana_cost("super(ownerId, info, new CardType[]{CardType.LAND}, null);")
                .unwrap(),
            vec![]
        );
        for kind in ["CREATURE", "ARTIFACT", "SORCERY"] {
            assert!(
                extract_mana_cost(&format!(
                    "super(ownerId, info, new CardType[]{{CardType.{kind}}}, null);"
                ))
                .is_err()
            );
        }
        assert!(extract_mana_cost("new CardType[]{CardType.LAND}, unknown").is_err());
        assert_eq!(
            extract_mana_cost("super(ownerId, info, new CardType[]{CardType.ARTIFACT}, \"\");")
                .unwrap(),
            vec![]
        );
    }

    fn search_cases() -> [(&'static str, &'static str, &'static str, &'static str); 4] {
        [
            (
                "Nature's Lore",
                "NaturesLore",
                include_str!("../references/xmage/cards/natures-lore/source.java"),
                include_str!("generated/natures_lore.rs"),
            ),
            (
                "Three Visits",
                "ThreeVisits",
                include_str!("../references/xmage/cards/three-visits/source.java"),
                include_str!("generated/three_visits.rs"),
            ),
            (
                "Rampant Growth",
                "RampantGrowth",
                include_str!("../references/xmage/cards/rampant-growth/source.java"),
                include_str!("generated/rampant_growth.rs"),
            ),
            (
                "Farseek",
                "Farseek",
                include_str!("../references/xmage/cards/farseek/source.java"),
                include_str!("generated/farseek.rs"),
            ),
        ]
    }

    #[test]
    fn extracts_complete_library_search_family_and_reproduces_modules() {
        for (name, class, source, generated) in search_cases() {
            let extraction = extract_card(source, name, class).unwrap();
            assert_eq!(
                extraction.card.mana_cost,
                vec![ManaSymbol::Generic(1), ManaSymbol::Green]
            );
            assert_eq!(extraction.card.card_types, vec![CardType::Sorcery]);
            assert_eq!(extraction.card.abilities.len(), 1);
            let ability = &extraction.card.abilities[0];
            assert_eq!(ability.kind, AbilityKind::Spell);
            assert_eq!(ability.cost, Cost::None);
            assert!(ability.targets.is_empty());
            assert!(ability.trigger.is_none());
            assert!(ability.activation_condition.is_none());
            let [
                Effect::SearchLibraryPut {
                    filter,
                    minimum,
                    maximum,
                    optional,
                    fail_to_find,
                    tapped,
                    reveal,
                    shuffle,
                    library_owner,
                    destination,
                    destination_controller,
                },
            ] = ability.effects.as_slice()
            else {
                panic!("expected exactly one complete search effect for {name}");
            };
            assert_eq!((*minimum, *maximum), (1, 1));
            assert!(!optional && *fail_to_find && !reveal && *shuffle);
            assert_eq!(*library_owner, AffectedPlayer::Controller);
            assert_eq!(*destination, Zone::Battlefield);
            assert_eq!(*destination_controller, AffectedPlayer::Controller);
            assert_eq!(*tapped, matches!(class, "RampantGrowth" | "Farseek"));
            assert_eq!(filter.basic, (class == "RampantGrowth").then_some(true));
            assert_eq!(
                filter.card_types,
                if matches!(class, "ThreeVisits" | "RampantGrowth") {
                    vec![CardType::Land]
                } else {
                    vec![]
                }
            );
            assert_eq!(
                filter.subtypes_any,
                match class {
                    "RampantGrowth" => vec![],
                    "Farseek" => vec![
                        Subtype::Named("Plains".into()),
                        Subtype::Named("Island".into()),
                        Subtype::Named("Swamp".into()),
                        Subtype::Mountain,
                    ],
                    _ => vec![Subtype::Forest],
                }
            );
            assert_eq!(
                crate::codegen::generate_rust(&extraction.card).unwrap(),
                generated
            );
            let serialized = serde_json::to_string(&extraction.card).unwrap();
            assert_eq!(
                serde_json::from_str::<CardDefinition>(&serialized).unwrap(),
                extraction.card
            );
        }
    }

    #[test]
    fn farseek_search_filter_uses_exact_canonical_subtype_names() {
        let (name, class, source, _) = search_cases()[3];
        let card = extract_card(source, name, class).unwrap().card;
        let Effect::SearchLibraryPut { filter, .. } = &card.abilities[0].effects[0] else {
            panic!("expected Farseek library search");
        };
        let named = filter
            .subtypes_any
            .iter()
            .filter_map(|subtype| match subtype {
                Subtype::Named(name) => Some(name.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(named, ["Plains", "Island", "Swamp"]);
        assert_eq!(filter.subtypes_any[3], Subtype::Mountain);
    }

    #[test]
    fn library_search_extraction_rejects_every_unmapped_source_branch() {
        for (name, class, source, _) in search_cases() {
            let effect = "this.getSpellAbility().addEffect(";
            let changed = [
                source.replace(effect, &format!("if (true) {effect}")),
                source.replace(
                    effect,
                    &format!(
                        "this.getSpellAbility().addTarget(new TargetCardInLibrary()); {effect}"
                    ),
                ),
                source.replace(
                    effect,
                    &format!("this.addAbility(TrampleAbility.getInstance()); {effect}"),
                ),
                source.replace(
                    effect,
                    &format!("this.getSpellAbility().addEffect(new UnknownEffect()); {effect}"),
                ),
                source.replace("new TargetCardInLibrary(", "new TargetCardInLibrary(0, 2, "),
                source.replace("\"{1}{G}\"", "\"{2}{G}\""),
                source.replace(
                    "super(card);",
                    "super(card); this.getSpellAbility().clear();",
                ),
            ];
            for mutation in changed {
                assert_ne!(mutation, source);
                assert!(extract_card(&mutation, name, class).is_err(), "{class}");
            }
            if class != "RampantGrowth" {
                let mutation = source.replace("filter.add(", "filter.add(Predicates.not(");
                assert!(extract_card(&mutation, name, class).is_err());
            }
            assert!(extract_card(source, "Wrong card name", class).is_err());
        }
        let source = search_cases()[3].2;
        for mutation in [
            source.replace("Predicates.or(", "Predicates.and("),
            source.replace("SubType.MOUNTAIN", "SubType.FOREST"),
            source.replace("filter), true)", "filter), true, false, true)"),
        ] {
            assert!(extract_card(&mutation, "Farseek", "Farseek").is_err());
        }
    }

    #[test]
    fn library_search_extraction_ignores_only_comments_and_token_spacing() {
        for (name, class, source, _) in search_cases() {
            let formatted = source.replace("super(ownerId", "super ( ownerId").replace(
                "this.getSpellAbility()",
                "this /* harmless formatting */ . getSpellAbility ()",
            );
            assert_eq!(
                extract_card(source, name, class).unwrap().card,
                extract_card(&formatted, name, class).unwrap().card
            );
        }
    }

    #[test]
    fn library_search_ir_rejects_invalid_bounds_and_context() {
        let (name, class, source, _) = search_cases()[0];
        let card = extract_card(source, name, class).unwrap().card;
        for which in 0..5 {
            let mut invalid = card.clone();
            let Effect::SearchLibraryPut {
                minimum,
                maximum,
                library_owner,
                destination,
                destination_controller,
                ..
            } = &mut invalid.abilities[0].effects[0]
            else {
                unreachable!();
            };
            match which {
                0 => *maximum = 0,
                1 => *minimum = 2,
                2 => *library_owner = AffectedPlayer::TargetPlayer,
                3 => *destination = Zone::Hand,
                _ => *destination_controller = AffectedPlayer::EachOpponent,
            }
            assert!(invalid.validate().is_err());
        }
    }

    #[test]
    fn library_search_reference_bundles_have_pinned_provenance_and_complete_manifests() {
        let bundles = [
            (
                include_str!("../references/xmage/cards/natures-lore/card.json"),
                include_str!("../references/xmage/cards/natures-lore/scenarios.json"),
                13,
            ),
            (
                include_str!("../references/xmage/cards/three-visits/card.json"),
                include_str!("../references/xmage/cards/three-visits/scenarios.json"),
                13,
            ),
            (
                include_str!("../references/xmage/cards/rampant-growth/card.json"),
                include_str!("../references/xmage/cards/rampant-growth/scenarios.json"),
                17,
            ),
            (
                include_str!("../references/xmage/cards/farseek/card.json"),
                include_str!("../references/xmage/cards/farseek/scenarios.json"),
                20,
            ),
        ];
        for ((name, class, source, _), (metadata, manifest, scenario_count)) in
            search_cases().into_iter().zip(bundles)
        {
            let metadata: crate::catalog::CardMetadata = serde_json::from_str(metadata).unwrap();
            assert_eq!(metadata.name, name);
            assert_eq!(metadata.xmage_class, class);
            assert_eq!(metadata.xmage_commit, PINNED_XMAGE_COMMIT);
            verify_pinned_source(source, &metadata.source_sha256).unwrap();
            let manifest: crate::verifier::XmageScenarioManifest =
                serde_json::from_str(manifest).unwrap();
            assert_eq!(manifest.card, name);
            assert_eq!(manifest.xmage_commit, PINNED_XMAGE_COMMIT);
            assert_eq!(manifest.required_scenarios.len(), scenario_count);
            let ids = manifest
                .required_scenarios
                .iter()
                .map(|scenario| &scenario.id)
                .collect::<BTreeSet<_>>();
            let methods = manifest
                .required_scenarios
                .iter()
                .map(|scenario| &scenario.method)
                .collect::<BTreeSet<_>>();
            assert_eq!(ids.len(), scenario_count);
            assert_eq!(methods.len(), scenario_count);
            assert!(manifest.required_scenarios.iter().all(|scenario| {
                !scenario.id.is_empty()
                    && !scenario.method.is_empty()
                    && !scenario.semantics.is_empty()
            }));
        }
    }

    const BAYLEN: &str = include_str!("../references/xmage/cards/baylen-the-haymaker/source.java");
    const BELLO: &str =
        include_str!("../references/xmage/cards/bello-bard-of-the-brambles/source.java");

    #[test]
    fn extracts_every_baylen_semantic() {
        verify_pinned_source(
            BAYLEN,
            "0178a954b417293b822fc6c35c324dd89923953a4dbf2057ccc01a2b5f06222d",
        )
        .unwrap();
        let extraction = extract_card(BAYLEN, "Baylen, the Haymaker", "BaylenTheHaymaker").unwrap();
        assert_eq!(extraction.card.name, "Baylen, the Haymaker");
        assert_eq!(extraction.card.power, 4);
        assert_eq!(extraction.card.toughness, 3);
        assert_eq!(extraction.card.abilities.len(), 3);
        assert_eq!(extraction.card.abilities[0].kind, AbilityKind::Mana);
        assert_eq!(extraction.card.abilities[2].effects.len(), 2);
    }

    #[test]
    fn unknown_constructor_fails_closed() {
        let changed = BAYLEN.replace(
            "this.addAbility(new AnyColorManaAbility",
            "this.addAbility(new UnknownManaAbility",
        );
        let error = extract_card(&changed, "Baylen, the Haymaker", "BaylenTheHaymaker")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("missing")
                || error.contains("unmapped")
                || error.contains("no mapped XMage ability")
                || error.contains("unsupported mana ability shape"),
            "{error}"
        );
    }

    #[test]
    fn extracts_every_bello_semantic() {
        verify_pinned_source(
            BELLO,
            "3b7c289d5f660dad4c35f163b07bc3246e6beb37a5516097660d55240971af0e",
        )
        .unwrap();
        let extraction = extract_card(
            BELLO,
            "Bello, Bard of the Brambles",
            "BelloBardOfTheBrambles",
        )
        .unwrap();
        assert_eq!(extraction.card.name, "Bello, Bard of the Brambles");
        assert_eq!(
            extraction.card.mana_cost,
            vec![ManaSymbol::Generic(1), ManaSymbol::Red, ManaSymbol::Green]
        );
        assert_eq!(
            extraction.card.subtypes,
            vec![Subtype::Raccoon, Subtype::Bard]
        );
        assert_eq!(extraction.card.abilities.len(), 1);
        assert_eq!(extraction.card.abilities[0].kind, AbilityKind::Static);
        assert!(matches!(
            extraction.card.abilities[0].effects.as_slice(),
            [Effect::AnimatePermanents {
                power: 4,
                toughness: 4,
                combat_damage_draw: 1,
                ..
            }]
        ));
    }

    #[test]
    fn extracts_basic_land_and_simple_mana_permanent() {
        let forest = r#"
            package mage.cards.basiclands;
            public class Forest extends BasicLand {
                public Forest() { super(null, null, new GreenManaAbility()); }
            }
        "#;
        let forest = extract_card(forest, "Forest", "Forest").unwrap().card;
        assert_eq!(forest.card_types, vec![CardType::Land]);
        assert_eq!(forest.subtypes, vec![Subtype::Forest]);
        assert_eq!(
            forest.abilities[0].effects,
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1
            }]
        );

        let mana_rock = r#"
            package mage.cards.s;
            public final class TestRock extends CardImpl {
                public TestRock() {
                    super(null, null, new CardType[]{CardType.ARTIFACT}, "{2}");
                    this.addAbility(new SimpleManaAbility(
                        Zone.BATTLEFIELD,
                        Mana.ColorlessMana(3),
                        new TapSourceCost()
                    ));
                }
            }
        "#;
        let mana_rock = extract_card(mana_rock, "Test Rock", "TestRock")
            .unwrap()
            .card;
        assert_eq!(mana_rock.card_types, vec![CardType::Artifact]);
        assert_eq!(
            mana_rock.abilities[0].effects,
            vec![Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 3
            }]
        );
    }

    #[test]
    fn extracts_remaining_basic_lands() {
        for (name, class, mana_ability, frame_method, mana, subtype) in [
            (
                "Island",
                "Island",
                "BlueManaAbility",
                "setBlue",
                ManaSymbol::Blue,
                Subtype::Named("Island".into()),
            ),
            (
                "Plains",
                "Plains",
                "WhiteManaAbility",
                "setWhite",
                ManaSymbol::White,
                Subtype::Named("Plains".into()),
            ),
            (
                "Swamp",
                "Swamp",
                "BlackManaAbility",
                "setBlack",
                ManaSymbol::Black,
                Subtype::Named("Swamp".into()),
            ),
        ] {
            let source = format!(
                r#"
            package mage.cards.basiclands;
            public class {class} extends BasicLand {{
                public {class}(UUID ownerId, CardSetInfo setInfo) {{
                    super(ownerId, setInfo, new {mana_ability}());
                    this.frameColor.{frame_method}(true);
                }}
            }}
        "#
            );
            let card = extract_card(&source, name, class).unwrap().card;
            assert_eq!(card.card_types, vec![CardType::Land]);
            assert_eq!(card.supertypes, vec![Supertype::Basic]);
            assert_eq!(card.subtypes, vec![subtype]);
            assert_eq!(card.mana_cost, vec![] as Vec<ManaSymbol>);
            assert_eq!(
                card.abilities[0].effects,
                vec![Effect::AddMana { mana, amount: 1 }]
            );
            assert_eq!(card.abilities[0].cost, Cost::TapSource);
            // A mismatched mana ability or frame color must not extract.
            let wrong_mana = source.replace(mana_ability, "RedManaAbility");
            assert!(extract_card(&wrong_mana, name, class).is_err());
            let wrong_frame = source.replace(frame_method, "setRed");
            assert!(extract_card(&wrong_frame, name, class).is_err());
            let extra = source.replace(
                &format!("this.frameColor.{frame_method}(true);"),
                &format!(
                    "this.frameColor.{frame_method}(true); this.addAbility(new GreenManaAbility());"
                ),
            );
            assert!(extract_card(&extra, name, class).is_err());
        }
        // An unknown basic land class stays unsupported.
        let wastes = r#"
            package mage.cards.basiclands;
            public class Wastes extends BasicLand {
                public Wastes(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new ColorlessManaAbility());
                    this.frameColor.setColorless(true);
                }
            }
        "#;
        assert!(extract_card(wastes, "Wastes", "Wastes").is_err());
    }

    #[test]
    fn generic_mana_extractor_accepts_city_and_commander_identity() {
        let city = r#"
            public final class CityOfBrass extends CardImpl {
                public CityOfBrass(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new BecomesTappedSourceTriggeredAbility(
                        new DamageControllerEffect(1, "it")
                    ));
                    this.addAbility(new AnyColorManaAbility());
                }
            }
        "#;
        let city = extract_card(city, "City of Brass", "CityOfBrass").unwrap();
        assert_eq!(city.card.abilities.len(), 2);
        assert!(city.mapped_constructors.contains("DamageControllerEffect"));
        assert!(
            city.mapped_constructors
                .contains("BecomesTappedSourceTriggeredAbility")
        );

        let tower = r#"
            public final class CommandTower extends CardImpl {
                public CommandTower(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new CommanderColorIdentityManaAbility());
                }
            }
        "#;
        let tower = extract_card(tower, "Command Tower", "CommandTower").unwrap();
        assert!(matches!(
            tower.card.abilities[0].effects.as_slice(),
            [Effect::AddManaCommanderIdentity { amount: 1 }]
        ));
    }

    #[test]
    fn birds_reference_provenance_and_external_manifest_are_complete() {
        let source = include_str!("../references/xmage/cards/birds-of-paradise/source.java");
        let metadata: crate::catalog::CardMetadata = serde_json::from_str(include_str!(
            "../references/xmage/cards/birds-of-paradise/card.json"
        ))
        .unwrap();
        assert_eq!(metadata.xmage_commit, PINNED_XMAGE_COMMIT);
        assert_eq!(metadata.name, "Birds of Paradise");
        assert_eq!(metadata.xmage_class, "BirdsOfParadise");
        assert_eq!(metadata.generated_module, "birds_of_paradise");
        verify_pinned_source(source, &metadata.source_sha256).unwrap();
        let manifest: crate::verifier::XmageScenarioManifest = serde_json::from_str(include_str!(
            "../references/xmage/cards/birds-of-paradise/scenarios.json"
        ))
        .unwrap();
        assert_eq!(manifest.card, metadata.name);
        assert_eq!(manifest.xmage_commit, metadata.xmage_commit);
        assert_eq!(manifest.required_scenarios.len(), 22);
        let ids = manifest
            .required_scenarios
            .iter()
            .map(|scenario| &scenario.id)
            .collect::<BTreeSet<_>>();
        let methods = manifest
            .required_scenarios
            .iter()
            .map(|scenario| &scenario.method)
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), manifest.required_scenarios.len());
        assert_eq!(methods.len(), manifest.required_scenarios.len());
        assert!(
            manifest
                .required_scenarios
                .iter()
                .all(|scenario| !scenario.id.is_empty()
                    && !scenario.method.is_empty()
                    && !scenario.semantics.is_empty())
        );
        let card = extract_card(source, &metadata.name, &metadata.xmage_class)
            .unwrap()
            .card;
        for mutate in [
            |ability: &mut Ability| ability.kind = AbilityKind::Activated,
            |ability: &mut Ability| ability.cost = Cost::TapSource,
            |ability: &mut Ability| {
                ability.activation_condition = Some(crate::ir::Condition::YourTurn)
            },
            |ability: &mut Ability| ability.effects.push(Effect::DrawCards { amount: 1 }),
        ] {
            let mut invalid = card.clone();
            mutate(&mut invalid.abilities[0]);
            assert!(
                invalid
                    .validate()
                    .unwrap_err()
                    .contains("intrinsic source keywords")
            );
        }
    }

    #[test]
    fn pinned_mana_card_definitions_have_exact_sources_and_kill_mutations() {
        use crate::{
            generated::{
                birds_of_paradise, city_of_brass, command_tower, forest, lotus_petal,
                mana_confluence, mountain, sol_ring, taiga, thran_dynamo,
            },
            mutation::mana_permanent_mutations,
            scenario::generate_scenarios,
            verifier::verify_scenarios,
        };
        for (name, class, source, generated, filename) in [
            (
                "Birds of Paradise",
                "BirdsOfParadise",
                include_str!("../references/xmage/cards/birds-of-paradise/source.java"),
                birds_of_paradise::definition(),
                "birds_of_paradise.rs",
            ),
            (
                "City of Brass",
                "CityOfBrass",
                include_str!("../references/xmage/cards/city-of-brass/source.java"),
                city_of_brass::definition(),
                "city_of_brass.rs",
            ),
            (
                "Command Tower",
                "CommandTower",
                include_str!("../references/xmage/cards/command-tower/source.java"),
                command_tower::definition(),
                "command_tower.rs",
            ),
            (
                "Lotus Petal",
                "LotusPetal",
                include_str!("../references/xmage/cards/lotus-petal/source.java"),
                lotus_petal::definition(),
                "lotus_petal.rs",
            ),
            (
                "Forest",
                "Forest",
                include_str!("../references/xmage/cards/forest/source.java"),
                forest::definition(),
                "forest.rs",
            ),
            (
                "Mountain",
                "Mountain",
                include_str!("../references/xmage/cards/mountain/source.java"),
                mountain::definition(),
                "mountain.rs",
            ),
            (
                "Sol Ring",
                "SolRing",
                include_str!("../references/xmage/cards/sol-ring/source.java"),
                sol_ring::definition(),
                "sol_ring.rs",
            ),
            (
                "Thran Dynamo",
                "ThranDynamo",
                include_str!("../references/xmage/cards/thran-dynamo/source.java"),
                thran_dynamo::definition(),
                "thran_dynamo.rs",
            ),
            (
                "Mana Confluence",
                "ManaConfluence",
                include_str!("../references/xmage/cards/mana-confluence/source.java"),
                mana_confluence::definition(),
                "mana_confluence.rs",
            ),
            (
                "Taiga",
                "Taiga",
                include_str!("../references/xmage/cards/taiga/source.java"),
                taiga::definition(),
                "taiga.rs",
            ),
        ] {
            let extracted = extract_card(source, name, class).unwrap();
            assert_eq!(&extracted.card, generated, "{name}");
            assert_eq!(
                crate::codegen::generate_rust(&extracted.card).unwrap(),
                std::fs::read_to_string(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("src/generated")
                        .join(filename)
                )
                .unwrap(),
                "{name} native definition must regenerate exactly"
            );
            let scenarios = generate_scenarios(&extracted.card);
            assert!(scenarios.len() > 1, "{name} must have behavioral scenarios");
            assert!(verify_scenarios(&extracted.card, &scenarios).is_empty());
            for mutation in mana_permanent_mutations(&extracted.card) {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios
                };
                assert!(
                    !verify_scenarios(&mutation.card, suite).is_empty(),
                    "{name}: survived {}",
                    mutation.description
                );
            }
        }
    }

    #[test]
    fn basic_land_extraction_rejects_unmapped_semantics() {
        let forest = include_str!("../references/xmage/cards/forest/source.java");
        for statement in [
            "this.addAbility(new AnyColorManaAbility());",
            "this.addAbility(new GreenManaAbility());",
            "this.subtype.add(SubType.MOUNTAIN);",
            "this.power = new MageInt(2);",
        ] {
            let changed = forest.replace(
                "this.frameColor.setGreen(true);",
                &format!("this.frameColor.setGreen(true); {statement}"),
            );
            let error = extract_card(&changed, "Forest", "Forest").unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("unmapped basic-land constructor statement"),
                "{error}"
            );
        }
        let wrong_mana = forest.replace("new GreenManaAbility()", "new RedManaAbility()");
        assert!(extract_card(&wrong_mana, "Forest", "Forest").is_err());
    }

    #[test]
    fn incomplete_permanents_remain_unsupported() {
        let birds = r#"
            public final class BirdsOfParadise extends CardImpl {
                public BirdsOfParadise(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{G}");
                    this.subtype.add(SubType.BIRD);
                    this.power = new MageInt(0);
                    this.toughness = new MageInt(1);
                    this.addAbility(DefenderAbility.getInstance());
                    this.addAbility(new AnyColorManaAbility());
                }
            }
        "#;
        let error = extract_card(birds, "Birds of Paradise", "BirdsOfParadise")
            .unwrap_err()
            .to_string();
        assert!(error.contains("unrepresented XMage abilities"), "{error}");

        // This simplified Mana Vault has no intervening-if clause, so it honestly extracts
        // as an unconditional draw-step trigger: the condition is never invented.
        let vault = r#"
            public final class ManaVault extends CardImpl {
                public ManaVault(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{1}");
                    this.addAbility(new SimpleStaticAbility(
                        new DontUntapInControllersUntapStepSourceEffect()
                    ));
                    this.addAbility(new BeginningOfUpkeepTriggeredAbility(
                        new DoIfCostPaid(new UntapSourceEffect(), new GenericManaCost(4), "pay")
                    ));
                    this.addAbility(new BeginningOfDrawTriggeredAbility(
                        new DamageControllerEffect(1, "it"), false
                    ));
                    this.addAbility(new SimpleManaAbility(
                        Zone.BATTLEFIELD,
                        Mana.ColorlessMana(3),
                        new TapSourceCost()
                    ));
                }
            }
        "#;
        let simplified = extract_card(vault, "Mana Vault", "ManaVault").unwrap();
        assert_eq!(simplified.card.abilities.len(), 4);
        assert_eq!(
            simplified.card.abilities[2].trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::Draw,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            })
        );

        // Genuinely unmapped variants stay unsupported: an unknown intervening-if condition,
        // a dynamic damage amount, a non-optional payment, and an unknown static effect.
        for (from, to) in [
            (
                "new DamageControllerEffect(1, \"it\"), false\n                    ));",
                "new DamageControllerEffect(1, \"it\"), false\n                    ).withInterveningIf(MyTurnCondition.instance));",
            ),
            (
                "new DamageControllerEffect(1, \"it\")",
                "new DamageControllerEffect(ManacostVariableValue.REGULAR)",
            ),
            (
                "new GenericManaCost(4), \"pay\")",
                "new GenericManaCost(4), \"pay\", false)",
            ),
            (
                "new DontUntapInControllersUntapStepSourceEffect()",
                "new DontUntapInControllersUntapStepAllEffect(Duration.WhileOnBattlefield, TargetController.YOU, StaticFilters.FILTER_PERMANENT_ARTIFACTS)",
            ),
        ] {
            let changed = vault.replace(from, to);
            assert_ne!(changed, vault, "{from} must occur in the fixture");
            assert!(
                extract_card(&changed, "Mana Vault", "ManaVault").is_err(),
                "{to} must not extract"
            );
        }
    }

    #[test]
    fn pinned_mana_vault_extracts_completely() {
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("HOME"))
                .join("workspace/mage/Mage.Sets/src/mage/cards/m/ManaVault.java"),
        );
        // The pinned checkout is optional in CI; the inline fixture above covers parsing.
        let Ok(source) = source else {
            return;
        };
        let extracted = extract_card(&source, "Mana Vault", "ManaVault").unwrap();
        assert_eq!(extracted.card.abilities.len(), 4);
        assert_eq!(
            extracted.card.abilities[2]
                .trigger
                .as_ref()
                .unwrap()
                .condition,
            Some(crate::ir::Condition::SourceTapped(true))
        );
        let generated = crate::codegen::generate_rust(&extracted.card).unwrap();
        assert!(generated.contains("Effect::DoIfCostPaid"), "{generated}");
        assert!(
            generated.contains("Effect::DoesNotUntapDuringControllersUntapStep"),
            "{generated}"
        );
        assert!(
            generated.contains("condition: Some(Condition::SourceTapped(true))"),
            "{generated}"
        );
        let scenarios = crate::scenario::generate_scenarios(&extracted.card);
        assert!(scenarios.len() > 1);
        assert!(crate::verifier::verify_scenarios(&extracted.card, &scenarios).is_empty());
        let mutations = crate::mutation::mana_permanent_mutations(&extracted.card);
        assert!(!mutations.is_empty());
        for mutation in mutations {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !crate::verifier::verify_scenarios(&mutation.card, suite).is_empty(),
                "Mana Vault: survived {}",
                mutation.description
            );
        }
    }

    #[test]
    fn extracts_shockland_dual_land() {
        let source = r#"
            public final class BreedingPool extends CardImpl {
                public BreedingPool(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, null);
                    this.subtype.add(SubType.FOREST, SubType.ISLAND);
                    this.addAbility(new AsEntersBattlefieldAbility(new TapSourceUnlessPaysEffect(new PayLifeCost(2)), "you may pay 2 life. If you don't, it enters tapped"));
                    this.addAbility(new GreenManaAbility());
                    this.addAbility(new BlueManaAbility());
                }
            }
        "#;
        let extraction = extract_card(source, "Breeding Pool", "BreedingPool").unwrap();
        assert_eq!(extraction.card.mana_cost, vec![]);
        assert_eq!(extraction.card.card_types, vec![CardType::Land]);
        assert_eq!(
            extraction.card.subtypes,
            vec![Subtype::Forest, Subtype::Named("ISLAND".into())]
        );
        assert_eq!(extraction.card.abilities.len(), 3);
        assert!(matches!(
            extraction.card.abilities[0].effects.as_slice(),
            [Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount: 2 },
            }]
        ));
        assert_eq!(extraction.card.abilities[0].kind, AbilityKind::Replacement);
        assert_eq!(extraction.card.abilities[1].kind, AbilityKind::Mana);
        assert_eq!(
            extraction.card.abilities[1].effects,
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1
            }]
        );
        assert_eq!(
            extraction.card.abilities[2].effects,
            vec![Effect::AddMana {
                mana: ManaSymbol::Blue,
                amount: 1
            }]
        );
        for constructor in [
            "AsEntersBattlefieldAbility",
            "TapSourceUnlessPaysEffect",
            "PayLifeCost",
            "GreenManaAbility",
            "BlueManaAbility",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn extracts_original_dual_land_with_multi_arg_subtypes() {
        let source = r#"
            public final class Badlands extends CardImpl {
                public Badlands(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId,setInfo,new CardType[]{CardType.LAND},"");
                    this.subtype.add(SubType.SWAMP, SubType.MOUNTAIN);
                    this.addAbility(new BlackManaAbility());
                    this.addAbility(new RedManaAbility());
                }
            }
        "#;
        let extraction = extract_card(source, "Badlands", "Badlands").unwrap();
        assert_eq!(
            extraction.card.subtypes,
            vec![Subtype::Named("SWAMP".into()), Subtype::Mountain]
        );
        assert_eq!(extraction.card.abilities.len(), 2);
        assert!(
            extraction
                .card
                .abilities
                .iter()
                .all(|ability| ability.kind == AbilityKind::Mana)
        );
        assert!(extraction.mapped_constructors.contains("BlackManaAbility"));
        assert!(extraction.mapped_constructors.contains("RedManaAbility"));
    }

    #[test]
    fn shockland_extraction_rejects_non_dual_shapes() {
        let source = r#"
            public final class BreedingPool extends CardImpl {
                public BreedingPool(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, null);
                    this.subtype.add(SubType.FOREST, SubType.ISLAND);
                    this.addAbility(new AsEntersBattlefieldAbility(new TapSourceUnlessPaysEffect(new PayLifeCost(2)), "you may pay 2 life. If you don't, it enters tapped"));
                    this.addAbility(new GreenManaAbility());
                    this.addAbility(new BlueManaAbility());
                }
            }
        "#;
        for (label, changed) in [
            (
                "reminder text",
                source.replace("you may pay 2 life", "you may pay 3 life"),
            ),
            (
                "payment mismatch",
                source.replace("new PayLifeCost(2)", "new PayLifeCost(3)"),
            ),
            (
                "single subtype",
                source.replace(
                    "this.subtype.add(SubType.FOREST, SubType.ISLAND);",
                    "this.subtype.add(SubType.FOREST);",
                ),
            ),
            (
                "extra ability",
                source.replace(
                    "this.addAbility(new BlueManaAbility());",
                    "this.addAbility(new BlueManaAbility());\n                    this.addAbility(FlyingAbility.getInstance());",
                ),
            ),
            (
                "different entry effect",
                source.replace(
                    "TapSourceUnlessPaysEffect",
                    "TapSourceUnlessPaysEffectX",
                ),
            ),
        ] {
            assert_ne!(changed, source, "{label}");
            assert!(
                extract_card(&changed, "Breeding Pool", "BreedingPool").is_err(),
                "{label}"
            );
        }
    }

    #[test]
    fn multi_arg_subtype_extraction() {
        let values = extract_enum_values(
            "this.subtype.add(SubType.SWAMP, SubType.MOUNTAIN);",
            "this.subtype.add(SubType.",
            convert_subtype,
        )
        .unwrap();
        assert_eq!(
            values,
            vec![Subtype::Named("SWAMP".into()), Subtype::Mountain]
        );
        let values = extract_enum_values(
            "this.subtype.add(SubType.FOREST);\nthis.subtype.add(SubType.ISLAND);",
            "this.subtype.add(SubType.",
            convert_subtype,
        )
        .unwrap();
        assert_eq!(
            values,
            vec![Subtype::Forest, Subtype::Named("ISLAND".into())]
        );
        assert!(
            extract_enum_values(
                "this.subtype.add(SubType.FOREST, 3);",
                "this.subtype.add(SubType.",
                convert_subtype,
            )
            .is_err()
        );
    }

    #[test]
    fn stomping_ground_keeps_its_hardcoded_self_entry_path() {
        let source = include_str!("../references/xmage/cards/stomping-ground/source.java");
        let extraction = extract_card(source, "Stomping Ground", "StompingGround").unwrap();
        assert_eq!(extraction.card.abilities.len(), 3);
        assert!(matches!(
            extraction.card.abilities[0].effects.as_slice(),
            [Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount: 2 },
            }]
        ));
    }
}
