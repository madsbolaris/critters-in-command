use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    ir::CardDefinition,
    scenario::{Scenario, execute},
    xmage::count_semantic_nodes,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationFailure {
    pub scenario: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationReport {
    pub card: String,
    pub scenarios: usize,
    pub covered_semantic_nodes: usize,
    pub scenario_features: usize,
    pub structural_match: bool,
    pub xmage_behavior_match: bool,
    pub failures: Vec<VerificationFailure>,
}

impl VerificationReport {
    pub fn is_success(&self) -> bool {
        self.structural_match && self.xmage_behavior_match && self.failures.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmageLiveReference {
    pub engine: String,
    pub commit: String,
    pub source_sha256: String,
    pub adapter_source_sha256: String,
    pub prompt_sha256: String,
    pub scenarios: BTreeMap<String, XmageScenarioResult>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmageScenarioResult {
    pub method: String,
    pub status: String,
    pub semantics: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmageScenarioManifest {
    pub card: String,
    pub xmage_commit: String,
    pub required_scenarios: Vec<XmageRequiredScenario>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmageRequiredScenario {
    pub id: String,
    pub method: String,
    pub semantics: Vec<String>,
}

pub struct XmageVerification<'a> {
    pub live_reference: &'a XmageLiveReference,
    pub manifest: &'a XmageScenarioManifest,
    pub adapter_source: &'a str,
    pub prompt_source: &'a str,
    pub expected_commit: &'a str,
    pub expected_source_sha256: &'a str,
}

pub fn verify_definition(
    card: &CardDefinition,
    generated: &CardDefinition,
    xmage: &XmageVerification<'_>,
    scenarios: &[Scenario],
) -> VerificationReport {
    let structural_match = card == generated;
    let mut failures = verify_scenarios(card, scenarios);
    if !structural_match {
        failures.push(VerificationFailure {
            scenario: "generated-card-definition".into(),
            detail: "generated Rust card differs from the pinned XMage extraction".into(),
        });
    }
    let xmage_behavior_match = verify_xmage_reference(card, xmage, &mut failures);
    let scenario_features = scenarios
        .iter()
        .flat_map(|scenario| scenario.semantic_nodes.iter().cloned())
        .collect::<BTreeSet<_>>()
        .len();
    VerificationReport {
        card: card.name.clone(),
        scenarios: scenarios.len(),
        covered_semantic_nodes: if structural_match {
            count_semantic_nodes(card)
        } else {
            0
        },
        scenario_features,
        structural_match,
        xmage_behavior_match,
        failures,
    }
}

fn verify_xmage_reference(
    card: &CardDefinition,
    xmage: &XmageVerification<'_>,
    failures: &mut Vec<VerificationFailure>,
) -> bool {
    let methods = xmage
        .manifest
        .required_scenarios
        .iter()
        .map(|scenario| &scenario.method)
        .collect::<BTreeSet<_>>();
    let ids = xmage
        .manifest
        .required_scenarios
        .iter()
        .map(|scenario| &scenario.id)
        .collect::<BTreeSet<_>>();
    if ids.is_empty()
        || ids.len() != xmage.manifest.required_scenarios.len()
        || methods.len() != xmage.manifest.required_scenarios.len()
        || xmage.manifest.required_scenarios.iter().any(|scenario| {
            scenario.id.trim().is_empty()
                || scenario.method.trim().is_empty()
                || scenario.semantics.is_empty()
        })
    {
        failures.push(VerificationFailure {
            scenario: "xmage-live-coverage".into(),
            detail: "required scenarios must have nonempty unique IDs, methods, and semantics"
                .into(),
        });
        return false;
    }
    let adapter_sha256 = format!("{:x}", Sha256::digest(xmage.adapter_source.as_bytes()));
    let prompt_sha256 = format!("{:x}", Sha256::digest(xmage.prompt_source.as_bytes()));
    if xmage.live_reference.engine != "XMage"
        || xmage.live_reference.commit != xmage.expected_commit
        || xmage.live_reference.source_sha256 != xmage.expected_source_sha256
        || xmage.live_reference.adapter_source_sha256 != adapter_sha256
        || xmage.live_reference.prompt_sha256 != prompt_sha256
        || xmage.manifest.card != card.name
        || xmage.manifest.xmage_commit != xmage.expected_commit
    {
        failures.push(VerificationFailure {
            scenario: "xmage-live-provenance".into(),
            detail: "live XMage result has unrecognized provenance".into(),
        });
        return false;
    }

    let required_ids = xmage
        .manifest
        .required_scenarios
        .iter()
        .map(|scenario| scenario.id.clone())
        .collect::<BTreeSet<_>>();
    let actual_ids = xmage
        .live_reference
        .scenarios
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    if actual_ids != required_ids {
        failures.push(VerificationFailure {
            scenario: "xmage-live-coverage".into(),
            detail: format!("required scenario IDs {required_ids:?}, found {actual_ids:?}"),
        });
        return false;
    }

    for required in &xmage.manifest.required_scenarios {
        let Some(actual) = xmage.live_reference.scenarios.get(&required.id) else {
            failures.push(VerificationFailure {
                scenario: required.id.clone(),
                detail: "required XMage scenario is missing".into(),
            });
            return false;
        };
        if actual.method != required.method
            || actual.status != "passed"
            || actual.semantics != required.semantics
        {
            failures.push(VerificationFailure {
                scenario: required.id.clone(),
                detail: format!(
                    "XMage scenario metadata differs: expected {}, actual {}",
                    serde_json::to_string(required).unwrap(),
                    serde_json::to_string(actual).unwrap()
                ),
            });
            return false;
        }
    }
    !xmage.manifest.required_scenarios.is_empty()
}

pub fn verify_scenarios(card: &CardDefinition, scenarios: &[Scenario]) -> Vec<VerificationFailure> {
    scenarios
        .iter()
        .filter_map(|scenario| {
            let actual = execute(card, &scenario.setup, &scenario.action);
            (actual != scenario.expected).then(|| VerificationFailure {
                scenario: scenario.id.clone(),
                detail: format!(
                    "expected {}, actual {}",
                    serde_json::to_string(&scenario.expected).unwrap(),
                    serde_json::to_string(&actual).unwrap()
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::card_bundle;

    #[test]
    fn manifest_requires_nonempty_unique_behavioral_scenarios() {
        let bundle = card_bundle("baylen-the-haymaker").unwrap();
        let metadata = bundle.metadata().unwrap();
        let live: XmageLiveReference = serde_json::from_str(bundle.live_reference).unwrap();
        let manifest: XmageScenarioManifest =
            serde_json::from_str(bundle.scenario_manifest).unwrap();
        let prompt = bundle.prompt_source();
        let mut malformed = Vec::new();
        let mut empty = manifest.clone();
        empty.required_scenarios.clear();
        malformed.push(empty);
        let mut duplicate_id = manifest.clone();
        duplicate_id.required_scenarios[1].id = duplicate_id.required_scenarios[0].id.clone();
        malformed.push(duplicate_id);
        let mut duplicate_method = manifest.clone();
        duplicate_method.required_scenarios[1].method =
            duplicate_method.required_scenarios[0].method.clone();
        malformed.push(duplicate_method);
        let mut missing_semantics = manifest;
        missing_semantics.required_scenarios[0].semantics.clear();
        malformed.push(missing_semantics);
        for manifest in malformed {
            let mut failures = Vec::new();
            assert!(!verify_xmage_reference(
                (bundle.definition)(),
                &XmageVerification {
                    live_reference: &live,
                    manifest: &manifest,
                    adapter_source: bundle.adapter_source,
                    prompt_source: &prompt,
                    expected_commit: &metadata.xmage_commit,
                    expected_source_sha256: &metadata.source_sha256,
                },
                &mut failures,
            ));
            assert_eq!(failures[0].scenario, "xmage-live-coverage");
        }
    }
}
