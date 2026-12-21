use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use walkdir::WalkDir;

use crate::{
    catalog::CardMetadata,
    codegen::generate_rust,
    xmage::{extract_card, extract_card_types, verify_pinned_source},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CardAudit {
    pub name: String,
    pub status: AuditStatus,
    pub xmage_class: Option<String>,
    pub source: Option<String>,
    pub detail: Option<String>,
    pub constructors: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuditStatus {
    Supported,
    Unsupported,
    Missing,
    Ambiguous,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CoverageReport {
    pub xmage_commit: String,
    pub total_cards: usize,
    pub supported_cards: usize,
    pub unsupported_cards: usize,
    pub missing_cards: usize,
    pub ambiguous_cards: usize,
    pub unsupported_constructor_frequency: BTreeMap<String, usize>,
    pub cards: Vec<CardAudit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompiledDeckCard {
    pub name: String,
    pub quantity: usize,
    pub status: AuditStatus,
    pub detail: Option<String>,
    pub definition: Option<crate::ir::CardDefinition>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompiledDeck {
    pub xmage_commit: String,
    pub total_cards: usize,
    pub supported_cards: usize,
    pub unsupported_cards: usize,
    pub cards: Vec<CompiledDeckCard>,
}

pub fn audit_repository_cards(
    repository: &Path,
    xmage: &Path,
    output: &Path,
) -> Result<CoverageReport> {
    let names = deck_card_names(&repository.join("decks"))?;
    let index = xmage_source_index(xmage)?;
    let commit = git_commit(xmage)?;
    let mut cards = Vec::with_capacity(names.len());
    let mut frequency = BTreeMap::new();

    for name in names {
        let key = normalized_identifier(&name);
        let candidates = index.get(&key).cloned().unwrap_or_default();
        let audit = match candidates.as_slice() {
            [] => CardAudit {
                name,
                status: AuditStatus::Missing,
                xmage_class: None,
                source: None,
                detail: Some("no matching XMage Java class".into()),
                constructors: vec![],
            },
            [path] => audit_card(&name, path, xmage)?,
            _ => CardAudit {
                name,
                status: AuditStatus::Ambiguous,
                xmage_class: None,
                source: None,
                detail: Some(format!(
                    "multiple XMage classes: {}",
                    candidates
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
                constructors: vec![],
            },
        };
        if matches!(audit.status, AuditStatus::Unsupported) {
            for constructor in &audit.constructors {
                *frequency.entry(constructor.clone()).or_default() += 1;
            }
        }
        cards.push(audit);
    }

    let report = CoverageReport {
        xmage_commit: commit,
        total_cards: cards.len(),
        supported_cards: count_status(&cards, |status| matches!(status, AuditStatus::Supported)),
        unsupported_cards: count_status(&cards, |status| {
            matches!(status, AuditStatus::Unsupported)
        }),
        missing_cards: count_status(&cards, |status| matches!(status, AuditStatus::Missing)),
        ambiguous_cards: count_status(&cards, |status| matches!(status, AuditStatus::Ambiguous)),
        unsupported_constructor_frequency: frequency,
        cards,
    };
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("create report directory {}", parent.display()))?;
    }
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )
    .with_context(|| format!("write {}", output.display()))?;
    Ok(report)
}

pub fn import_xmage_card(
    xmage: &Path,
    card_name: &str,
    references_root: &Path,
    generated_root: &Path,
) -> Result<CardMetadata> {
    let index = xmage_source_index(xmage)?;
    let key = normalized_identifier(card_name);
    let candidates = index.get(&key).cloned().unwrap_or_default();
    let [source_path] = candidates.as_slice() else {
        bail!(
            "expected one XMage class for {card_name}, found {}",
            candidates.len()
        );
    };
    let source = fs::read_to_string(source_path)
        .with_context(|| format!("read {}", source_path.display()))?;
    let class = java_class(&source)?;
    let package = java_package(&source)?;
    let commit = git_commit(xmage)?;
    let source_sha256 = sha256(&source);
    let slug = slugify(card_name);
    let generated_module = snake_case(&class);
    let mut metadata = CardMetadata {
        name: card_name.into(),
        slug: slug.clone(),
        xmage_class: class.clone(),
        xmage_package: package,
        xmage_test_package: "org.mage.test.cards.cic".into(),
        xmage_test_base_class: crate::catalog::default_test_base_class(),
        xmage_commit: commit,
        source_sha256: source_sha256.clone(),
        generated_module: generated_module.clone(),
        adapter_class: format!("CicGenerated{class}Test"),
    };
    verify_pinned_source(&source, &source_sha256)?;
    let extraction = extract_card(&source, card_name, &class)?;
    // Jeska's Will's "choose both" needs a commander as it is cast.
    if crate::ir::is_jeskas_will_card(&extraction.card)
        || extraction.card.abilities.iter().any(|ability| {
            ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    crate::ir::Effect::AddManaCommanderIdentity { .. }
                        | crate::ir::Effect::ReduceSpellGenericCost { .. }
                        | crate::ir::Effect::AlternativeCost {
                            condition: crate::ir::Condition::CommanderControlled,
                            ..
                        }
                )
            })
        })
    {
        metadata.xmage_test_base_class = "CardTestCommanderDuelBase".into();
    }
    let card_directory = references_root.join(&slug);
    fs::create_dir_all(&card_directory)
        .with_context(|| format!("create {}", card_directory.display()))?;
    fs::write(
        card_directory.join("card.json"),
        format!("{}\n", serde_json::to_string_pretty(&metadata)?),
    )?;
    fs::write(card_directory.join("source.java"), source)?;
    fs::create_dir_all(generated_root)?;
    fs::write(
        generated_root.join(format!("{generated_module}.rs")),
        generate_rust(&extraction.card)?,
    )?;
    Ok(metadata)
}

pub fn compile_deck(decklist: &Path, xmage: &Path, output: &Path) -> Result<CompiledDeck> {
    let entries = deck_entries(decklist)?;
    let index = xmage_source_index(xmage)?;
    let mut cards = Vec::with_capacity(entries.len());
    for (name, quantity) in entries {
        let candidates = index
            .get(&normalized_identifier(&name))
            .cloned()
            .unwrap_or_default();
        let (status, detail, definition) = match candidates.as_slice() {
            [] => (
                AuditStatus::Missing,
                Some("no matching XMage Java class".into()),
                None,
            ),
            [path] => {
                let source = fs::read_to_string(path)?;
                match java_class(&source).and_then(|class| {
                    let extraction = extract_card(&source, &name, &class)?;
                    verify_import_bundle(&extraction.card, &source, &class)?;
                    Ok(extraction)
                }) {
                    Ok(extraction) => (AuditStatus::Supported, None, Some(extraction.card)),
                    Err(error) => (AuditStatus::Unsupported, Some(error.to_string()), None),
                }
            }
            _ => (
                AuditStatus::Ambiguous,
                Some(format!("{} matching XMage classes", candidates.len())),
                None,
            ),
        };
        cards.push(CompiledDeckCard {
            name,
            quantity,
            status,
            detail,
            definition,
        });
    }
    let supported_cards = cards
        .iter()
        .filter(|card| matches!(card.status, AuditStatus::Supported))
        .map(|card| card.quantity)
        .sum();
    let total_cards = cards.iter().map(|card| card.quantity).sum();
    let deck = CompiledDeck {
        xmage_commit: git_commit(xmage)?,
        total_cards,
        supported_cards,
        unsupported_cards: total_cards - supported_cards,
        cards,
    };
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&deck)?),
    )?;
    Ok(deck)
}

fn verify_import_bundle(
    card: &crate::ir::CardDefinition,
    source: &str,
    xmage_class: &str,
) -> Result<()> {
    use crate::verifier::{XmageLiveReference, XmageVerification, verify_definition};

    let pending = verify_pending_import_bundle(card, source, xmage_class)?;
    let simulation = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| {
        fs::read_to_string(pending.directory.join(name))
            .with_context(|| format!("{} requires verification artifact {name}", card.name))
    };
    let live: XmageLiveReference = serde_json::from_str(&read("live.json")?)?;
    let adapter_path = simulation
        .join("xmage-adapter/src")
        .join(format!("{}.java", pending.metadata.adapter_class));
    let adapter = fs::read_to_string(&adapter_path)
        .with_context(|| format!("read {}", adapter_path.display()))?;
    let prompt = format!(
        "{}\n{}",
        fs::read_to_string(simulation.join("copilot/prompt.md"))?,
        read("adapter-guidance.md")?
    );
    let report = verify_definition(
        card,
        card,
        &XmageVerification {
            live_reference: &live,
            manifest: &pending.manifest,
            adapter_source: &adapter,
            prompt_source: &prompt,
            expected_commit: &pending.metadata.xmage_commit,
            expected_source_sha256: &pending.metadata.source_sha256,
        },
        &pending.scenarios,
    );
    if !report.is_success() {
        bail!(
            "{} verification failed: {}",
            card.name,
            serde_json::to_string(&report.failures)?
        );
    }
    Ok(())
}

/// The parts of a verification bundle that exist before the XMage adapter and live
/// reference are generated: pinned metadata and source, reproducible native Rust, a valid
/// manifest with adapter guidance, more than the definition scenario, and nonempty semantic
/// mutations that the generated scenarios all kill (behavioral ones without the definition
/// scenario).
struct PendingImportBundle {
    directory: PathBuf,
    metadata: CardMetadata,
    manifest: crate::verifier::XmageScenarioManifest,
    scenarios: Vec<crate::scenario::Scenario>,
    #[cfg_attr(not(test), allow(dead_code))]
    mutation_count: usize,
}

fn verify_pending_import_bundle(
    card: &crate::ir::CardDefinition,
    source: &str,
    xmage_class: &str,
) -> Result<PendingImportBundle> {
    use crate::{
        mutation::{baylen_mutations, bello_mutations, mana_permanent_mutations},
        scenario::generate_scenarios,
        verifier::{XmageScenarioManifest, verify_scenarios},
    };

    let simulation = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = simulation
        .join("references/xmage/cards")
        .join(slugify(&card.name));
    let read = |name: &str| {
        fs::read_to_string(directory.join(name))
            .with_context(|| format!("{} requires verification artifact {name}", card.name))
    };
    let metadata: CardMetadata = serde_json::from_str(&read("card.json")?)?;
    if metadata.name != card.name
        || metadata.xmage_class != xmage_class
        || metadata.xmage_commit != crate::xmage::PINNED_XMAGE_COMMIT
        || metadata.slug != slugify(&card.name)
    {
        bail!(
            "{} verification metadata differs from extraction",
            card.name
        );
    }
    verify_pinned_source(source, &metadata.source_sha256)?;
    if read("source.java")? != source {
        bail!("{} verification source differs from checkout", card.name);
    }
    let generated = simulation
        .join("src/generated")
        .join(format!("{}.rs", metadata.generated_module));
    if fs::read_to_string(&generated).with_context(|| format!("read {}", generated.display()))?
        != generate_rust(card)?
    {
        bail!("{} native Rust definition is not reproducible", card.name);
    }
    let manifest: XmageScenarioManifest = serde_json::from_str(&read("scenarios.json")?)?;
    if manifest.card != card.name || manifest.xmage_commit != metadata.xmage_commit {
        bail!("{} scenario manifest differs from metadata", card.name);
    }
    manifest
        .validate()
        .map_err(|error| anyhow::anyhow!("{} scenario manifest: {error}", card.name))?;
    if read("adapter-guidance.md")?.trim().is_empty() {
        bail!("{} adapter guidance is empty", card.name);
    }
    let scenarios = generate_scenarios(card);
    if scenarios.len() <= 1 {
        bail!("{} has no generated behavioral scenarios", card.name);
    }
    let mutations = match xmage_class {
        "BaylenTheHaymaker" => baylen_mutations(card),
        "BelloBardOfTheBrambles" => bello_mutations(card),
        _ => mana_permanent_mutations(card),
    };
    if mutations.is_empty() {
        bail!("{} has no semantic mutation coverage", card.name);
    }
    for mutation in &mutations {
        let suite = if mutation.requires_behavioral_kill {
            &scenarios[1..]
        } else {
            &scenarios
        };
        if verify_scenarios(&mutation.card, suite).is_empty() {
            bail!(
                "{} semantic mutation survived: {}",
                card.name,
                mutation.description
            );
        }
    }
    Ok(PendingImportBundle {
        directory,
        metadata,
        manifest,
        scenarios,
        mutation_count: mutations.len(),
    })
}

fn audit_card(name: &str, path: &Path, xmage: &Path) -> Result<CardAudit> {
    let source = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let constructors = semantic_constructors(&source)?;
    let relative = path
        .strip_prefix(xmage)
        .unwrap_or(path)
        .display()
        .to_string();
    let class = match java_class(&source) {
        Ok(class) => class,
        Err(error) => {
            return Ok(CardAudit {
                name: name.into(),
                status: AuditStatus::Unsupported,
                xmage_class: path
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .map(str::to_owned),
                source: Some(relative),
                detail: Some(error.to_string()),
                constructors,
            });
        }
    };
    match extract_card(&source, name, &class) {
        Ok(_) => Ok(CardAudit {
            name: name.into(),
            status: AuditStatus::Supported,
            xmage_class: Some(class),
            source: Some(relative),
            detail: None,
            constructors,
        }),
        Err(error) => Ok(CardAudit {
            name: name.into(),
            status: AuditStatus::Unsupported,
            xmage_class: Some(class),
            source: Some(relative),
            detail: Some(error.to_string()),
            constructors,
        }),
    }
}

fn deck_card_names(decks: &Path) -> Result<BTreeSet<String>> {
    let line = Regex::new(r"^\s*\d+\s+(.+?)\s*$")?;
    let mut names = BTreeSet::new();
    for entry in WalkDir::new(decks).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() || entry.file_name() != "decklist.txt" {
            continue;
        }

        let contents = fs::read_to_string(entry.path())?;
        for raw in contents.lines() {
            if let Some(captures) = line.captures(raw) {
                names.insert(captures[1].trim().to_string());
            }
        }
    }
    Ok(names)
}

/// One opponent library card's printed card types (front face), as extracted from the pinned
/// XMage source (`opponent_library_types`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpponentLibraryCard {
    pub name: String,
    pub quantity: usize,
    pub card_types: Vec<crate::ir::CardType>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpponentLibraryTypes {
    pub xmage_commit: String,
    /// Profile id -> every decklist entry (commander included, first), in decklist order.
    pub profiles: BTreeMap<String, Vec<OpponentLibraryCard>>,
}

/// The card types of every card in each opponent decklist (`opponents/<id>.txt`), read from the
/// pinned XMage source: the first `new CardType[]{...}` of the card's class (its front face;
/// a modal double-faced card's front face is the face it has in the library, CR 712.8a), and
/// `Land` for the five basic lands (their classes inherit `BasicLand`). Only the type line is
/// extracted, never abilities: it tells a library land from a nonland card (Etali, Primal
/// Conqueror's "exile until a nonland card"); casting still requires a supported compiled
/// definition. A name with no single matching class fails.
pub fn opponent_library_types(
    profiles: &[(String, PathBuf)],
    xmage: &Path,
    output: &Path,
) -> Result<OpponentLibraryTypes> {
    let index = xmage_source_index(xmage)?;
    let mut result = BTreeMap::new();
    for (id, decklist) in profiles {
        let mut cards = Vec::new();
        for (name, quantity) in deck_entries(decklist)? {
            let card_types =
                if ["Plains", "Island", "Swamp", "Mountain", "Forest"].contains(&name.as_str()) {
                    vec![crate::ir::CardType::Land]
                } else {
                    let candidates = index
                        .get(&normalized_identifier(&name))
                        .cloned()
                        .unwrap_or_default();
                    let [path] = candidates.as_slice() else {
                        bail!("{id}: {name}: {} matching XMage classes", candidates.len());
                    };
                    let source = fs::read_to_string(path)
                        .with_context(|| format!("read {}", path.display()))?;
                    extract_card_types(&source).with_context(|| format!("{id}: {name}"))?
                };
            cards.push(OpponentLibraryCard {
                name,
                quantity,
                card_types,
            });
        }
        result.insert(id.clone(), cards);
    }
    let types = OpponentLibraryTypes {
        xmage_commit: git_commit(xmage)?,
        profiles: result,
    };
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&types)?),
    )
    .with_context(|| format!("write {}", output.display()))?;
    Ok(types)
}

pub fn deck_entries(decklist: &Path) -> Result<Vec<(String, usize)>> {
    let line = Regex::new(r"^\s*(\d+)\s+(.+?)\s*$")?;
    let contents =
        fs::read_to_string(decklist).with_context(|| format!("read {}", decklist.display()))?;
    contents
        .lines()
        .filter(|raw| !raw.trim().is_empty())
        .map(|raw| {
            let captures = line
                .captures(raw)
                .with_context(|| format!("invalid deck line {raw:?}"))?;
            Ok((captures[2].trim().to_string(), captures[1].parse()?))
        })
        .collect()
}

fn xmage_source_index(xmage: &Path) -> Result<BTreeMap<String, Vec<PathBuf>>> {
    let roots = [
        xmage.join("Mage.Sets/src/mage/cards"),
        xmage.join("Mage/src/main/java/mage/cards/basiclands"),
    ];
    let mut index = BTreeMap::<String, Vec<PathBuf>>::new();
    for root in roots {
        if !root.is_dir() {
            bail!("XMage card source directory is missing: {}", root.display());
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file()
                || entry.path().extension().and_then(|value| value.to_str()) != Some("java")
            {
                continue;
            }
            let Some(stem) = entry.path().file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            index
                .entry(normalized_identifier(stem))
                .or_default()
                .push(entry.path().to_path_buf());
        }
    }
    Ok(index)
}

fn semantic_constructors(source: &str) -> Result<Vec<String>> {
    let ignored = ["CardType", "MageInt"].into_iter().collect::<BTreeSet<_>>();
    Ok(Regex::new(r"\bnew\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?
        .captures_iter(source)
        .map(|capture| capture[1].to_string())
        .filter(|name| !ignored.contains(name.as_str()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}

fn java_class(source: &str) -> Result<String> {
    Ok(
        Regex::new(
            r"public (?:final )?class ([A-Za-z0-9]+) extends (?:CardImpl|BasicLand|ModalDoubleFacedCard|TransformCard|TransformingDoubleFacedCard|AdventureCard)",
        )?
            .captures(source)
            .context("missing public XMage card class")?[1]
            .to_string(),
    )
}

fn java_package(source: &str) -> Result<String> {
    Ok(Regex::new(r"(?m)^package\s+([A-Za-z0-9_.]+);")?
        .captures(source)
        .context("missing Java package")?[1]
        .to_string())
}

fn git_commit(repository: &Path) -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repository)
        .output()
        .context("read XMage git commit")?;
    if !output.status.success() {
        bail!(
            "git rev-parse failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let commit = String::from_utf8(output.stdout)?.trim().to_owned();
    if commit != crate::xmage::PINNED_XMAGE_COMMIT {
        bail!(
            "XMage checkout must be pinned to {}, found {commit}",
            crate::xmage::PINNED_XMAGE_COMMIT
        );
    }
    let status = Command::new("git")
        .args([
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            "Mage/src/main/java",
            "Mage.Sets/src/mage/cards",
        ])
        .current_dir(repository)
        .output()
        .context("check pinned XMage source tree")?;
    if !status.status.success() {
        bail!(
            "XMage source status failed: {}",
            String::from_utf8_lossy(&status.stderr)
        );
    }
    if !status.stdout.is_empty() {
        bail!("pinned XMage engine/card source tree contains modified or untracked files");
    }
    Ok(commit)
}

fn count_status(cards: &[CardAudit], matches: impl Fn(&AuditStatus) -> bool) -> usize {
    cards.iter().filter(|card| matches(&card.status)).count()
}

fn normalized_identifier(value: &str) -> String {
    value
        .nfkd()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn slugify(value: &str) -> String {
    let normalized: String = value
        .nfkd()
        .filter(|character| !is_combining_mark(*character))
        .collect();
    words(&normalized.replace('\'', "")).join("-")
}

fn snake_case(value: &str) -> String {
    let mut output = String::new();
    for (index, character) in value.chars().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            output.push('_');
        }
        output.push(character.to_ascii_lowercase());
    }
    output
}

fn words(value: &str) -> Vec<String> {
    value
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn sha256(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accented_card_names_match_ascii_xmage_classes_and_slugs() {
        for name in ["Lim-D\u{00fb}l's Vault", "Lim-Du\u{0302}l's Vault"] {
            assert_eq!(
                normalized_identifier(name),
                normalized_identifier("LimDulsVault")
            );
            assert_eq!(slugify(name), "lim-duls-vault");
        }
        assert_eq!(normalized_identifier("J\u{00f6}tun Grunt"), "jotungrunt");
        assert_eq!(slugify("J\u{00f6}tun Grunt"), "jotun-grunt");
        assert_eq!(normalized_identifier("Nature's Lore"), "natureslore");
    }

    #[test]
    fn card_slugs_keep_possessives_in_one_word() {
        assert_eq!(slugify("Nature's Lore"), "natures-lore");
        assert_eq!(slugify("Conqueror's Flail"), "conquerors-flail");
        assert_eq!(slugify("Bootleggers' Stash"), "bootleggers-stash");
        assert_eq!(slugify("City of Brass"), "city-of-brass");
        assert_eq!(
            slugify("Bello, Bard of the Brambles"),
            "bello-bard-of-the-brambles"
        );
    }

    #[test]
    fn pending_activated_bundles_pass_every_gate_except_adapter_and_live() {
        for (name, class, slug, source) in [
            (
                "Voltaic Key",
                "VoltaicKey",
                "voltaic-key",
                include_str!("../references/xmage/cards/voltaic-key/source.java"),
            ),
            (
                "Quicksilver Amulet",
                "QuicksilverAmulet",
                "quicksilver-amulet",
                include_str!("../references/xmage/cards/quicksilver-amulet/source.java"),
            ),
            (
                "Nevinyrral's Disk",
                "NevinyrralsDisk",
                "nevinyrrals-disk",
                include_str!("../references/xmage/cards/nevinyrrals-disk/source.java"),
            ),
            (
                "Inventors' Fair",
                "InventorsFair",
                "inventors-fair",
                include_str!("../references/xmage/cards/inventors-fair/source.java"),
            ),
        ] {
            assert_eq!(slugify(name), slug);
            let card = extract_card(source, name, class).unwrap().card;
            let pending = verify_pending_import_bundle(&card, source, class)
                .unwrap_or_else(|error| panic!("{name}: {error:#}"));
            assert!(pending.manifest.waived_scenarios.is_empty(), "{name}");
            assert!(pending.manifest.required_scenarios.len() >= 7, "{name}");
            assert!(pending.scenarios.len() > 1, "{name}");
            assert!(pending.mutation_count > 0, "{name}");
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("references/xmage/cards")
                .join(slug);
            let adapter = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("xmage-adapter/src")
                .join(format!("{}.java", pending.metadata.adapter_class));
            if directory.join("live.json").exists() && adapter.exists() {
                // Once the coordinator generates the adapter and live reference, the
                // full gate must pass.
                verify_import_bundle(&card, source, class)
                    .unwrap_or_else(|error| panic!("{name}: {error:#}"));
            } else {
                // Until then the only missing piece is the live XMage evidence.
                let error = verify_import_bundle(&card, source, class).unwrap_err();
                let message = format!("{error:#}");
                assert!(
                    message.contains("requires verification artifact live.json")
                        || message.contains(&format!("{}.java", pending.metadata.adapter_class)),
                    "{name}: {message}"
                );
            }
        }
    }

    #[test]
    fn extractable_card_without_verification_bundle_is_not_deck_supported() {
        let source = include_str!("../references/xmage/cards/command-tower/source.java");
        let extraction =
            extract_card(source, "Unverified Commander Mana Test", "CommandTower").unwrap();
        let error = verify_import_bundle(&extraction.card, source, "CommandTower").unwrap_err();
        assert!(
            error.to_string().contains("requires verification artifact"),
            "{error:#}"
        );
    }
}
