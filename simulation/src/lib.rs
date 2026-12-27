pub mod catalog;
pub mod codegen;
pub mod engine;
pub mod game;
pub mod generated;
pub mod goldfish;
pub mod importer;
pub mod ir;
pub mod mutation;
pub mod scenario;
pub mod verifier;
pub mod xmage;
pub mod xmage_alt_cost_modal;
pub mod xmage_conditional_mana;
pub mod xmage_cube_rings;
pub mod xmage_etali;
pub mod xmage_etb_tokens;
pub mod xmage_faces;
pub mod xmage_flail_fanatic_vaultborn;
pub mod xmage_halo_fountain;
pub mod xmage_hanweir;
pub mod xmage_jeskas_will;
pub mod xmage_land_trigger_overload;
pub mod xmage_lands;
pub mod xmage_mana;
pub mod xmage_planeswalkers;
pub mod xmage_portal_key_forge;
pub mod xmage_random_spells;
pub mod xmage_ring_carnosaur;
pub mod xmage_sokenzan_utopia_rex;
pub mod xmage_spell;
pub mod xmage_statics;
pub mod xmage_upkeep_draw;
pub mod xmage_urzas_saga;
pub mod xmage_vehicle_historic;

#[cfg(test)]
mod integration_tests {
    use crate::{
        catalog::{all_cards, card_bundle},
        generated::baylen_the_haymaker,
        mutation::{baylen_mutations, bello_mutations},
        scenario::generate_scenarios,
        verifier::{
            XmageLiveReference, XmageScenarioManifest, XmageVerification, verify_definition,
        },
        xmage::extract_card,
    };

    #[test]
    fn generated_definitions_match_all_xmage_references() {
        for bundle in all_cards() {
            let metadata = bundle.metadata().unwrap();
            let extracted = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)
                .expect("pinned XMage source must compile");
            let xmage_live: XmageLiveReference =
                serde_json::from_str(bundle.live_reference).unwrap();
            let manifest: XmageScenarioManifest =
                serde_json::from_str(bundle.scenario_manifest).unwrap();
            let scenarios = generate_scenarios(&extracted.card);
            let report = verify_definition(
                &extracted.card,
                (bundle.definition)(),
                &XmageVerification {
                    live_reference: &xmage_live,
                    manifest: &manifest,
                    adapter_source: bundle.adapter_source,
                    prompt_source: &bundle.prompt_source(),
                    expected_commit: &metadata.xmage_commit,
                    expected_source_sha256: &metadata.source_sha256,
                },
                &scenarios,
            );
            assert!(report.is_success(), "{report:#?}");
            assert_eq!(report.covered_semantic_nodes, extracted.semantic_nodes);
        }
    }

    #[test]
    fn generated_tests_kill_every_baylen_mutation() {
        let extracted = extract_card(
            include_str!("../references/xmage/cards/baylen-the-haymaker/source.java"),
            "Baylen, the Haymaker",
            "BaylenTheHaymaker",
        )
        .expect("pinned XMage source must compile");
        let scenarios = generate_scenarios(&extracted.card);
        let behavioral: Vec<_> = scenarios
            .iter()
            .filter(|scenario| scenario.id != "definition")
            .cloned()
            .collect();
        let mutations = baylen_mutations(&extracted.card);
        let surviving: Vec<_> = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    &behavioral
                } else {
                    &scenarios
                };
                crate::verifier::verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect();

        assert!(
            surviving.is_empty(),
            "generated scenarios did not kill: {surviving:?}"
        );
    }

    #[test]
    fn generated_tests_kill_every_bello_mutation() {
        let bundle = card_bundle("bello-bard-of-the-brambles").unwrap();
        let metadata = bundle.metadata().unwrap();
        let extracted = extract_card(bundle.source, &metadata.name, &metadata.xmage_class).unwrap();
        let scenarios = generate_scenarios(&extracted.card);
        let mutations = bello_mutations(&extracted.card);
        let surviving: Vec<_> = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios
                };
                crate::verifier::verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect();
        assert!(
            surviving.is_empty(),
            "generated scenarios did not kill: {surviving:?}"
        );
    }

    #[test]
    fn xmage_reference_rejects_partial_coverage_and_provenance_drift() {
        let extracted = extract_card(
            include_str!("../references/xmage/cards/baylen-the-haymaker/source.java"),
            "Baylen, the Haymaker",
            "BaylenTheHaymaker",
        )
        .expect("pinned XMage source must compile");
        let manifest: XmageScenarioManifest = serde_json::from_str(include_str!(
            "../references/xmage/cards/baylen-the-haymaker/scenarios.json"
        ))
        .expect("XMage scenario manifest must parse");
        let scenarios = generate_scenarios(&extracted.card);
        let adapter = include_str!("../xmage-adapter/src/CicGeneratedBaylenTest.java");
        let prompt = format!(
            "{}\n{}",
            include_str!("../copilot/prompt.md"),
            include_str!("../references/xmage/cards/baylen-the-haymaker/adapter-guidance.md")
        );
        let reference: XmageLiveReference = serde_json::from_str(include_str!(
            "../references/xmage/cards/baylen-the-haymaker/live.json"
        ))
        .expect("live XMage reference must parse");

        let mut partial = reference.clone();
        partial.scenarios.pop_first();
        let partial_report = verify_definition(
            &extracted.card,
            baylen_the_haymaker::definition(),
            &XmageVerification {
                live_reference: &partial,
                manifest: &manifest,
                adapter_source: adapter,
                prompt_source: &prompt,
                expected_commit: "9baa6fdd2c78aa525b21b42a637c418c272999c2",
                expected_source_sha256: "0178a954b417293b822fc6c35c324dd89923953a4dbf2057ccc01a2b5f06222d",
            },
            &scenarios,
        );
        assert!(!partial_report.is_success());
        assert!(
            partial_report
                .failures
                .iter()
                .any(|failure| failure.scenario == "xmage-live-coverage")
        );

        let mut drifted = reference;
        drifted.adapter_source_sha256 = "0".repeat(64);
        let drifted_report = verify_definition(
            &extracted.card,
            baylen_the_haymaker::definition(),
            &XmageVerification {
                live_reference: &drifted,
                manifest: &manifest,
                adapter_source: adapter,
                prompt_source: &prompt,
                expected_commit: "9baa6fdd2c78aa525b21b42a637c418c272999c2",
                expected_source_sha256: "0178a954b417293b822fc6c35c324dd89923953a4dbf2057ccc01a2b5f06222d",
            },
            &scenarios,
        );
        assert!(!drifted_report.is_success());
        assert!(
            drifted_report
                .failures
                .iter()
                .any(|failure| failure.scenario == "xmage-live-provenance")
        );
    }
}
