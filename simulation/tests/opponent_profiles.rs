use std::{collections::BTreeSet, fs, path::Path};

use cic_sim::importer::deck_entries;
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profiles {
    mode: String,
    initial_life: u32,
    normal_turns_and_draws: bool,
    legal_land_plays_per_turn: u8,
    cast_spells: bool,
    attack: bool,
    block: bool,
    snapshot_date: String,
    profiles: Vec<Profile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    id: String,
    commander: String,
    archetype: String,
    decklist: String,
    source_url: String,
    source_sha256: String,
    decklist_sha256: String,
    original_decklist_sha256: Option<String>,
    #[serde(default)]
    substitutions: Vec<Substitution>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Substitution {
    removed: String,
    added: String,
    reason: String,
    scryfall_url: String,
}

#[test]
fn approved_opponent_snapshots_are_fixed_singleton_hundred_card_decks() {
    let profiles: Profiles =
        serde_json::from_str(include_str!("../opponents/profiles.json")).unwrap();
    assert_eq!(profiles.mode, "passive");
    assert_eq!(profiles.initial_life, 40);
    assert!(profiles.normal_turns_and_draws);
    assert_eq!(profiles.legal_land_plays_per_turn, 1);
    assert!(!profiles.cast_spells);
    assert!(!profiles.attack);
    assert!(!profiles.block);
    assert_eq!(profiles.snapshot_date, "2026-10-07");
    assert_eq!(profiles.profiles.len(), 3);
    let basics = ["Forest", "Island", "Mountain", "Plains", "Swamp"];
    let mut ids = BTreeSet::new();
    let mut archetypes = BTreeSet::new();
    for profile in profiles.profiles {
        assert!(ids.insert(profile.id.clone()));
        assert!(archetypes.insert(profile.archetype));
        assert_eq!(profile.decklist, format!("{}.txt", profile.id));
        assert!(
            profile
                .source_url
                .starts_with("https://json.edhrec.com/pages/average-decks/")
        );
        assert_eq!(profile.source_sha256.len(), 64);
        assert!(
            profile
                .source_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("opponents")
            .join(profile.decklist);
        let bytes = fs::read(&path).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            profile.decklist_sha256,
            "{} snapshot drift",
            profile.id
        );
        let entries = deck_entries(&path).unwrap();
        assert_eq!(entries.first(), Some(&(profile.commander.clone(), 1)));
        assert_eq!(entries.iter().map(|(_, count)| count).sum::<usize>(), 100);
        let mut names = BTreeSet::new();
        for (name, count) in entries {
            assert!(names.insert(name.clone()), "duplicate line: {name}");
            assert!(count > 0);
            assert!(count == 1 || basics.contains(&name.as_str()));
        }
        assert_eq!(
            profile.substitutions.len(),
            usize::from(profile.id == "atraxa")
        );
        let mut original = String::from_utf8(bytes).unwrap();
        for substitution in profile.substitutions.iter().rev() {
            assert_eq!(substitution.removed, "Sanctum Lurker");
            assert_eq!(substitution.added, "Djeru, With Eyes Open");
            assert!(!substitution.reason.is_empty());
            assert_eq!(
                substitution.scryfall_url,
                "https://scryfall.com/card/hou/10/djeru-with-eyes-open"
            );
            assert!(!names.contains(&substitution.removed));
            assert!(names.contains(&substitution.added));
            let added = format!("1 {}\n", substitution.added);
            assert_eq!(original.matches(&added).count(), 1);
            original = original.replace(&added, &format!("1 {}\n", substitution.removed));
        }
        let original_hash = profile
            .original_decklist_sha256
            .as_ref()
            .unwrap_or(&profile.decklist_sha256);
        assert_eq!(
            &format!("{:x}", Sha256::digest(original.as_bytes())),
            original_hash,
            "{} undeclared curation",
            profile.id
        );
    }
}
