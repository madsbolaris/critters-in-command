use std::{collections::BTreeSet, path::Path};

use cic_sim::{
    codegen::generate_rust,
    ir::{AbilityKind, AffectedPlayer, CardType, Cost, Effect, Subtype, Zone},
    xmage::{PINNED_XMAGE_COMMIT, extract_card, verify_fetchland_helper, verify_pinned_source},
};

const CASES: [(&str, &str, &str); 8] = [
    ("Arid Mesa", "AridMesa", "arid-mesa"),
    ("Bloodstained Mire", "BloodstainedMire", "bloodstained-mire"),
    ("Misty Rainforest", "MistyRainforest", "misty-rainforest"),
    ("Scalding Tarn", "ScaldingTarn", "scalding-tarn"),
    ("Verdant Catacombs", "VerdantCatacombs", "verdant-catacombs"),
    ("Windswept Heath", "WindsweptHeath", "windswept-heath"),
    ("Wooded Foothills", "WoodedFoothills", "wooded-foothills"),
    ("Prismatic Vista", "PrismaticVista", "prismatic-vista"),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn all_registered_bundles_preserve_definitions_reproducibility_and_live_provenance() {
    use cic_sim::{
        catalog::all_cards,
        mutation::{baylen_mutations, bello_mutations, mana_permanent_mutations},
        scenario::generate_scenarios,
        verifier::{
            XmageLiveReference, XmageScenarioManifest, XmageVerification, verify_definition,
            verify_scenarios,
        },
    };
    let bundles = all_cards();
    let slugs: BTreeSet<_> = bundles
        .iter()
        .map(|bundle| bundle.metadata().unwrap().slug)
        .collect();
    assert_eq!(slugs.len(), bundles.len());
    for baseline in [
        "baylen-the-haymaker",
        "bello-bard-of-the-brambles",
        "city-of-brass",
        "command-tower",
        "forest",
        "mountain",
        "sol-ring",
        "lotus-petal",
        "taiga",
        "thran-dynamo",
        "mana-confluence",
        "birds-of-paradise",
        "natures-lore",
        "three-visits",
        "rampant-growth",
        "farseek",
        "mox-diamond",
        "spire-garden",
    ] {
        assert!(slugs.contains(baseline), "lost baseline bundle {baseline}");
    }
    let mut live_count = 0;
    for bundle in bundles {
        let metadata = bundle.metadata().unwrap();
        assert_eq!(metadata.xmage_commit, PINNED_XMAGE_COMMIT);
        verify_pinned_source(bundle.source, &metadata.source_sha256).unwrap();
        let extracted = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)
            .unwrap()
            .card;
        assert_eq!(&extracted, (bundle.definition)(), "{}", metadata.name);
        assert_eq!(
            generate_rust(&extracted).unwrap(),
            std::fs::read_to_string(
                root().join(format!("src/generated/{}.rs", metadata.generated_module))
            )
            .unwrap(),
            "{}",
            metadata.name
        );
        let manifest: XmageScenarioManifest =
            serde_json::from_str(bundle.scenario_manifest).unwrap();
        let live: XmageLiveReference = serde_json::from_str(bundle.live_reference).unwrap();
        let prompt = bundle.prompt_source();
        let scenarios = generate_scenarios(&extracted);
        let report = verify_definition(
            &extracted,
            (bundle.definition)(),
            &XmageVerification {
                live_reference: &live,
                manifest: &manifest,
                adapter_source: bundle.adapter_source,
                prompt_source: &prompt,
                expected_commit: &metadata.xmage_commit,
                expected_source_sha256: &metadata.source_sha256,
            },
            &scenarios,
        );
        assert!(
            report.is_success(),
            "{}: {:?}",
            metadata.name,
            report.failures
        );
        let behavioral: Vec<_> = scenarios
            .iter()
            .filter(|scenario| scenario.id != "definition")
            .cloned()
            .collect();
        let mutations = match metadata.xmage_class.as_str() {
            "BaylenTheHaymaker" => baylen_mutations(&extracted),
            "BelloBardOfTheBrambles" => bello_mutations(&extracted),
            _ => mana_permanent_mutations(&extracted),
        };
        assert!(!mutations.is_empty(), "{}", metadata.name);
        for mutation in mutations {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &scenarios
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{}: survived {}",
                metadata.name,
                mutation.description
            );
        }
        live_count += manifest.required_scenarios.len();
        println!(
            "{}: definition/native bytes/provenance valid; {} live cases",
            metadata.name,
            manifest.required_scenarios.len()
        );
    }
    println!(
        "All {} registered bundles valid; {live_count} live cases",
        bundles.len()
    );
}

fn source(slug: &str) -> String {
    std::fs::read_to_string(root().join(format!("references/xmage/cards/{slug}/source.java")))
        .unwrap()
}

#[test]
fn pinned_fetchlands_have_exact_costs_filters_and_complete_search_context() {
    let named = |name: &str| Subtype::Named(name.into());
    let expected_subtypes = [
        vec![Subtype::Mountain, named("Plains")],
        vec![named("Swamp"), Subtype::Mountain],
        vec![Subtype::Forest, named("Island")],
        vec![named("Island"), Subtype::Mountain],
        vec![named("Swamp"), Subtype::Forest],
        vec![Subtype::Forest, named("Plains")],
        vec![Subtype::Mountain, Subtype::Forest],
        vec![],
    ];
    for ((name, class, slug), subtypes) in CASES.into_iter().zip(expected_subtypes) {
        let extraction = extract_card(&source(slug), name, class).unwrap();
        let card = extraction.card;
        assert_eq!(card.name, name);
        assert!(card.mana_cost.is_empty());
        assert!(card.supertypes.is_empty());
        assert!(card.subtypes.is_empty());
        assert_eq!(card.card_types, vec![CardType::Land]);
        assert_eq!(card.abilities.len(), 1);
        let ability = &card.abilities[0];
        assert_eq!(ability.kind, AbilityKind::Activated);
        assert_eq!(ability.trigger, None);
        assert_eq!(ability.activation_condition, None);
        assert_eq!(
            ability.cost,
            Cost::Composite(vec![
                Cost::TapSource,
                Cost::PayLife(1),
                Cost::SacrificeSource
            ])
        );
        assert!(ability.targets.is_empty());
        let vista = class == "PrismaticVista";
        assert_eq!(
            ability.effects,
            vec![Effect::SearchLibraryPut {
                filter: cic_sim::ir::SearchLibraryFilter {
                    card_types: if vista { vec![CardType::Land] } else { vec![] },
                    subtypes_any: subtypes,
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
            }]
        );
        card.validate().unwrap();
    }
}

#[test]
fn fetchland_codegen_is_byte_reproducible_and_native_modules_match() {
    let definitions = [
        cic_sim::generated::arid_mesa::definition(),
        cic_sim::generated::bloodstained_mire::definition(),
        cic_sim::generated::misty_rainforest::definition(),
        cic_sim::generated::scalding_tarn::definition(),
        cic_sim::generated::verdant_catacombs::definition(),
        cic_sim::generated::windswept_heath::definition(),
        cic_sim::generated::wooded_foothills::definition(),
        cic_sim::generated::prismatic_vista::definition(),
    ];
    for ((name, class, slug), definition) in CASES.into_iter().zip(definitions) {
        let card = extract_card(&source(slug), name, class).unwrap().card;
        assert_eq!(&card, definition);
        let generated = generate_rust(&card).unwrap();
        let path = root().join(format!("src/generated/{}.rs", slug.replace('-', "_")));
        assert_eq!(generated, std::fs::read_to_string(path).unwrap());
        let reformatted = source(slug).replace("this.addAbility", "this . addAbility");
        assert_eq!(extract_card(&reformatted, name, class).unwrap().card, card);
    }
}

#[test]
fn fetchland_extraction_rejects_unmapped_card_envelopes_and_aliases() {
    for (name, class, slug) in CASES {
        let original = source(slug);
        let changed = [
            original.replace("CardType.LAND", "CardType.ARTIFACT"),
            original.replace("super(card);", "super(card); this.setName(\"changed\");"),
            original.replace(
                "this.addAbility(",
                "this.setPower(new MageInt(1)); this.addAbility(",
            ),
            original.replace("super(card);", "super(card); if (true) { return; }"),
            original.replace(
                "this.addAbility(",
                "this.addAbility(new UnknownHelper()); this.addAbility(",
            ),
        ];
        for mutation in changed {
            assert!(
                extract_card(&mutation, name, class).is_err(),
                "{slug}: {mutation}"
            );
        }
        assert!(extract_card(&original, "unmapped name", class).is_err());
        let unknown = original.replace(class, "UnknownFetchland");
        assert!(extract_card(&unknown, name, "UnknownFetchland").is_err());
        if class != "PrismaticVista" {
            let removed_life = original.replace(
                "new FetchLandActivatedAbility(",
                "new FetchLandActivatedAbility(false, ",
            );
            assert!(extract_card(&removed_life, name, class).is_err());
        } else {
            for mutation in [
                original.replace("PayLifeCost(1)", "PayLifeCost(2)"),
                original.replace("FILTER_CARD_BASIC_LAND", "FILTER_CARD_LAND"),
                original.replace("ability.addCost(new SacrificeSourceCost());", ""),
                original.replace(
                    "StaticFilters.FILTER_CARD_BASIC_LAND))",
                    "StaticFilters.FILTER_CARD_BASIC_LAND), true)",
                ),
            ] {
                assert!(extract_card(&mutation, name, class).is_err());
            }
        }
    }
}

#[test]
fn fetchland_helper_validation_covers_the_full_pinned_envelope() {
    let source = include_str!("../references/xmage/cards/arid-mesa/FetchLandActivatedAbility.java");
    verify_fetchland_helper(source).unwrap();
    verify_fetchland_helper(&source.replace("filter.add", "filter . add")).unwrap();
    for changed in [
        source.replace("this(true,", "this(false,"),
        source.replace("Predicates.or(", "Predicates.and("),
        source.replace("new FilterCard(", "new FilterLandCard("),
        source.replace("PayLifeCost(1)", "PayLifeCost(2)"),
        source.replace("new SacrificeSourceCost()", "new UnknownCost()"),
        source.replace(
            "new TargetCardInLibrary(filter)",
            "new TargetCardInLibrary(0, 2, filter)",
        ),
        source.replace(
            "SearchLibraryPutInPlayEffect(target, false)",
            "SearchLibraryPutInPlayEffect(target, true)",
        ),
        source.replace(
            "return new FetchLandActivatedAbility(this);",
            "return null;",
        ),
        source.replace(
            "super(ability);",
            "super(ability); addEffect(new UnknownEffect());",
        ),
    ] {
        assert!(verify_fetchland_helper(&changed).is_err());
    }
}

#[test]
fn extracted_fetchlands_execute_native_scenarios_and_kill_semantic_mutations() {
    for (name, class, slug) in CASES {
        let card = extract_card(&source(slug), name, class).unwrap().card;
        let scenarios = cic_sim::scenario::generate_scenarios(&card);
        assert!(
            cic_sim::verifier::verify_scenarios(&card, &scenarios).is_empty(),
            "{name}"
        );
        for suffix in [
            "ability-on-stack",
            "countered",
            "first-legal-maximum",
            "fail-to-find-zero",
            "already-tapped-atomic",
            "wrong-controller-atomic",
            "source-absent-atomic",
            "zero-life-atomic",
            "one-life-to-zero",
            "needle-prohibits",
            "summoning-sick-creature-atomic",
            "summoning-sick-land",
            "borrowed-ability-owner",
            "source-controller-changed",
            "fetched-card-enters-tapped-replacement",
            "fetched-card-discard-entry-replacement",
            "fetched-card-failed-entry-replacement",
        ] {
            assert!(
                scenarios
                    .iter()
                    .any(|scenario| scenario.id.ends_with(suffix)),
                "{name}: missing executed native scenario {suffix}"
            );
        }
        let behavioral: Vec<_> = scenarios
            .iter()
            .filter(|scenario| scenario.id != "definition")
            .cloned()
            .collect();
        let mutations = cic_sim::mutation::mana_permanent_mutations(&card);
        assert!(!mutations.is_empty(), "{name}");
        for mutation in &mutations {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &scenarios
            };
            assert!(
                !cic_sim::verifier::verify_scenarios(&mutation.card, suite).is_empty(),
                "{name}: survived {}",
                mutation.description
            );
        }
        println!(
            "{name}: {} native scenarios, {} killed semantic mutations",
            scenarios.len(),
            mutations.len()
        );
    }
}

#[test]
fn fetchland_reference_bundles_have_pinned_provenance_and_complete_manifests() {
    for (name, class, slug) in CASES {
        let path = root().join(format!("references/xmage/cards/{slug}"));
        let metadata: cic_sim::catalog::CardMetadata =
            serde_json::from_str(&std::fs::read_to_string(path.join("card.json")).unwrap())
                .unwrap();
        assert_eq!(metadata.name, name);
        assert_eq!(metadata.xmage_class, class);
        assert_eq!(metadata.xmage_commit, PINNED_XMAGE_COMMIT);
        verify_pinned_source(&source(slug), &metadata.source_sha256).unwrap();
        let manifest: cic_sim::verifier::XmageScenarioManifest =
            serde_json::from_str(&std::fs::read_to_string(path.join("scenarios.json")).unwrap())
                .unwrap();
        assert_eq!(manifest.card, name);
        assert_eq!(manifest.xmage_commit, PINNED_XMAGE_COMMIT);
        let count = if class == "PrismaticVista" { 36 } else { 35 };
        assert_eq!(manifest.required_scenarios.len(), count);
        assert_eq!(
            manifest
                .required_scenarios
                .iter()
                .map(|scenario| &scenario.id)
                .collect::<BTreeSet<_>>()
                .len(),
            count
        );
        assert_eq!(
            manifest
                .required_scenarios
                .iter()
                .map(|scenario| &scenario.method)
                .collect::<BTreeSet<_>>()
                .len(),
            count
        );
        assert!(
            manifest
                .required_scenarios
                .iter()
                .all(|scenario| !scenario.semantics.is_empty())
        );
        let guide = std::fs::read_to_string(path.join("adapter-guidance.md")).unwrap();
        for required in [
            "chooseTarget",
            "target.isNotTarget()",
            "target.isRequired()",
            "skipInitShuffling()",
            "setStrictChooseMode(true)",
            "return false;",
            "Pithing Needle",
            "Stifle",
            "runCode",
            "Platinum Angel",
        ] {
            assert!(guide.contains(required), "{slug} missing {required}");
        }
    }
}

#[test]
#[ignore = "explicit library-only regeneration; does not change catalog or reference evidence"]
fn regenerate_fetchland_modules() {
    for (name, class, slug) in CASES {
        let card = extract_card(&source(slug), name, class).unwrap().card;
        std::fs::write(
            root().join(format!("src/generated/{}.rs", slug.replace('-', "_"))),
            generate_rust(&card).unwrap(),
        )
        .unwrap();
    }
}
