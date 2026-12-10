use std::{fs, path::Path};

use cic_sim::{
    codegen::generate_rust,
    generated::{grove_of_the_burnwillows, karplusan_forest},
    mutation::mana_permanent_mutations,
    scenario::generate_scenarios,
    verifier::verify_scenarios,
    xmage::{extract_card, verify_pinned_source},
};

#[test]
fn mana_land_sources_native_bytes_scenarios_and_mutations_are_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (source, name, class, hash, module, definition) in [
        (
            include_str!("../references/xmage/cards/karplusan-forest/source.java"),
            "Karplusan Forest",
            "KarplusanForest",
            "825bb686ed52593792bb7c58ff44b08aa8992cb7401766291ca7437745b0b985",
            "karplusan_forest",
            karplusan_forest::definition(),
        ),
        (
            include_str!("../references/xmage/cards/grove-of-the-burnwillows/source.java"),
            "Grove of the Burnwillows",
            "GroveOfTheBurnwillows",
            "172ad9b074e6e04fb53d2762ce61eee62defd78df93ead55d680b96fb17497d4",
            "grove_of_the_burnwillows",
            grove_of_the_burnwillows::definition(),
        ),
    ] {
        verify_pinned_source(source, hash).unwrap();
        let card = extract_card(source, name, class).unwrap().card;
        assert_eq!(&card, definition);
        assert_eq!(
            generate_rust(&card).unwrap(),
            fs::read_to_string(root.join(format!("src/generated/{module}.rs"))).unwrap()
        );
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 1);
        assert!(verify_scenarios(&card, &scenarios).is_empty());
        let behavioral: Vec<_> = scenarios
            .iter()
            .filter(|scenario| scenario.id != "definition")
            .cloned()
            .collect();
        let mutations = mana_permanent_mutations(&card);
        assert!(!mutations.is_empty());
        for mutation in &mutations {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &scenarios
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "survived: {}",
                mutation.description
            );
        }
        println!(
            "{name}: {} behavioral scenarios; {} killed mutations",
            behavioral.len(),
            mutations.len()
        );
        if class == "GroveOfTheBurnwillows" {
            for index in [1, 2] {
                for eliminated in 1..=3 {
                    assert!(scenarios.iter().any(|scenario| scenario.id
                        == format!("ability-{index}-opponent-rider-{eliminated}-eliminated")));
                }
            }
        }
    }
}
