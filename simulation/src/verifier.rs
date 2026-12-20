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
    /// Scenarios the pinned XMage engine cannot verify because it diverges
    /// from the Comprehensive Rules. They stay in the manifest in full plus a
    /// reason and provenance (an upstream `tracker` URL or an explicit
    /// `waived_by` direction), are never required, and must never appear in the
    /// live reference (the adapter must not generate a test for them; see
    /// `xmage-adapter/check_results.py`). Older manifests omit the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waived_scenarios: Vec<XmageWaivedScenario>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmageWaivedScenario {
    pub id: String,
    pub method: String,
    pub semantics: Vec<String>,
    pub reason: String,
    /// `https://` URL of the upstream issue tracking the divergence. Exactly
    /// one of `tracker` and `waived_by` must be present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker: Option<String>,
    /// Who directed a trackerless waiver and when, e.g. "Matthew, Dec 20,
    /// 2026 — no upstream tracker". Makes a trackerless waiver explicit,
    /// never silent. Exactly one of `tracker` and `waived_by` must be present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waived_by: Option<String>,
}

impl XmageScenarioManifest {
    /// Fail-closed structural validation of required and waived scenarios.
    ///
    /// Requires at least one required scenario; nonempty IDs, methods, and
    /// semantics everywhere; nonempty waiver reasons; exactly one of an
    /// `https://` tracker or a nonempty `waived_by` per waiver (mirrored in
    /// `xmage-adapter/check_results.py`); and
    /// IDs and methods unique across required and waived scenarios combined
    /// (so a scenario can never be both required and waived).
    pub fn validate(&self) -> Result<(), String> {
        if self.required_scenarios.is_empty() {
            return Err("manifest must contain at least one required scenario".into());
        }
        let mut ids = BTreeSet::new();
        let mut methods = BTreeSet::new();
        let entries = self
            .required_scenarios
            .iter()
            .map(|s| ("required", &s.id, &s.method, &s.semantics))
            .chain(
                self.waived_scenarios
                    .iter()
                    .map(|s| ("waived", &s.id, &s.method, &s.semantics)),
            );
        for (kind, id, method, semantics) in entries {
            if id.trim().is_empty() || method.trim().is_empty() {
                return Err(format!(
                    "{kind} scenario {id:?} needs a nonempty ID and method"
                ));
            }
            if semantics.is_empty() || semantics.iter().any(|item| item.trim().is_empty()) {
                return Err(format!("{kind} scenario {id:?} needs nonempty semantics"));
            }
            if !ids.insert(id.as_str()) {
                return Err(format!(
                    "scenario ID {id:?} is duplicated across required and waived scenarios"
                ));
            }
            if !methods.insert(method.as_str()) {
                return Err(format!(
                    "scenario method {method:?} is duplicated across required and waived scenarios"
                ));
            }
        }
        for waived in &self.waived_scenarios {
            if waived.reason.trim().is_empty() {
                return Err(format!(
                    "waived scenario {:?} needs a nonempty reason",
                    waived.id
                ));
            }
            match (&waived.tracker, &waived.waived_by) {
                (Some(_), Some(_)) => {
                    return Err(format!(
                        "waived scenario {:?} must carry exactly one of tracker or waived_by, not both",
                        waived.id
                    ));
                }
                (None, None) => {
                    return Err(format!(
                        "waived scenario {:?} must carry exactly one of tracker or waived_by",
                        waived.id
                    ));
                }
                (Some(tracker), None) => {
                    let tracker = tracker.trim();
                    if !tracker.starts_with("https://") || tracker.len() <= "https://".len() {
                        return Err(format!(
                            "waived scenario {:?} needs an https:// tracker URL",
                            waived.id
                        ));
                    }
                }
                (None, Some(waived_by)) => {
                    if waived_by.trim().is_empty() {
                        return Err(format!(
                            "waived scenario {:?} needs a nonempty waived_by",
                            waived.id
                        ));
                    }
                }
            }
        }
        Ok(())
    }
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
    if let Err(detail) = xmage.manifest.validate() {
        failures.push(VerificationFailure {
            scenario: "xmage-live-coverage".into(),
            detail: format!("invalid scenario manifest: {detail}"),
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
    let live_waived = xmage
        .manifest
        .waived_scenarios
        .iter()
        .filter(|waived| {
            xmage.live_reference.scenarios.contains_key(&waived.id)
                || xmage
                    .live_reference
                    .scenarios
                    .values()
                    .any(|actual| actual.method == waived.method)
        })
        .map(|waived| waived.id.clone())
        .collect::<Vec<_>>();
    if !live_waived.is_empty() {
        failures.push(VerificationFailure {
            scenario: "xmage-live-coverage".into(),
            detail: format!(
                "waived scenarios {live_waived:?} appear in the live XMage reference; waived scenarios must not be tested"
            ),
        });
        return false;
    }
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

    fn baylen_fixture() -> (
        &'static crate::catalog::CardBundle,
        crate::catalog::CardMetadata,
        XmageLiveReference,
        XmageScenarioManifest,
        String,
    ) {
        let bundle = card_bundle("baylen-the-haymaker").unwrap();
        (
            bundle,
            bundle.metadata().unwrap(),
            serde_json::from_str(bundle.live_reference).unwrap(),
            serde_json::from_str(bundle.scenario_manifest).unwrap(),
            bundle.prompt_source(),
        )
    }

    fn check(
        bundle: &crate::catalog::CardBundle,
        metadata: &crate::catalog::CardMetadata,
        live: &XmageLiveReference,
        manifest: &XmageScenarioManifest,
        prompt: &str,
    ) -> (bool, Vec<VerificationFailure>) {
        let mut failures = Vec::new();
        let ok = verify_xmage_reference(
            (bundle.definition)(),
            &XmageVerification {
                live_reference: live,
                manifest,
                adapter_source: bundle.adapter_source,
                prompt_source: prompt,
                expected_commit: &metadata.xmage_commit,
                expected_source_sha256: &metadata.source_sha256,
            },
            &mut failures,
        );
        (ok, failures)
    }

    fn waiver(id: &str, method: &str) -> XmageWaivedScenario {
        XmageWaivedScenario {
            id: id.into(),
            method: method.into(),
            semantics: vec!["engine divergence".into()],
            reason: "pinned engine diverges from the Comprehensive Rules".into(),
            tracker: Some("https://github.com/magefree/mage/issues/4202".into()),
            waived_by: None,
        }
    }

    #[test]
    fn old_manifests_default_to_no_waivers_and_round_trip() {
        let (_, _, _, manifest, _) = baylen_fixture();
        assert!(manifest.waived_scenarios.is_empty());
        let json = serde_json::to_string(&manifest).unwrap();
        assert!(!json.contains("waived_scenarios"));
        let mut waived = manifest.clone();
        waived.waived_scenarios.push(waiver("w", "WaivedMethod"));
        let parsed: XmageScenarioManifest =
            serde_json::from_str(&serde_json::to_string(&waived).unwrap()).unwrap();
        assert_eq!(parsed, waived);
    }

    #[test]
    fn valid_waiver_is_recorded_but_not_required_live() {
        let (bundle, metadata, live, manifest, prompt) = baylen_fixture();
        assert!(check(bundle, &metadata, &live, &manifest, &prompt).0);
        let mut waived = manifest.clone();
        waived
            .waived_scenarios
            .push(waiver("engine-divergence", "EngineDivergenceIsWaived"));
        let (ok, failures) = check(bundle, &metadata, &live, &waived, &prompt);
        assert!(ok, "{failures:?}");
        assert!(failures.is_empty());
        assert!(!live.scenarios.contains_key("engine-divergence"));
    }

    #[test]
    fn waived_scenario_present_in_live_reference_fails_closed() {
        let (bundle, metadata, live, manifest, prompt) = baylen_fixture();
        // Moving a required scenario into the waived list while the live
        // reference still reports it must fail: waived scenarios are never
        // tested, so a live result for one means the manifest is inconsistent.
        let mut moved = manifest.clone();
        let required = moved.required_scenarios.remove(0);
        moved.waived_scenarios.push(XmageWaivedScenario {
            id: required.id.clone(),
            method: required.method.clone(),
            semantics: required.semantics.clone(),
            ..waiver("", "")
        });
        let (ok, failures) = check(bundle, &metadata, &live, &moved, &prompt);
        assert!(!ok);
        assert_eq!(failures[0].scenario, "xmage-live-coverage");
        assert!(failures[0].detail.contains("waived"), "{failures:?}");
        // Same method under a different id is also caught.
        let mut renamed = moved.clone();
        renamed.waived_scenarios[0].id = "renamed".into();
        let (ok, failures) = check(bundle, &metadata, &live, &renamed, &prompt);
        assert!(!ok);
        assert!(failures[0].detail.contains("waived"), "{failures:?}");
        // Once the live result is gone too, the waiver is accepted and the
        // scenario is no longer counted as required or passed.
        let mut trimmed_live = live.clone();
        trimmed_live.scenarios.remove(&required.id);
        let (ok, failures) = check(bundle, &metadata, &trimmed_live, &moved, &prompt);
        assert!(ok, "{failures:?}");
        // A waiver never substitutes for a required scenario's live result.
        let (ok, _) = check(bundle, &metadata, &trimmed_live, &manifest, &prompt);
        assert!(!ok);
    }

    #[test]
    fn waiver_overlap_duplicates_and_missing_metadata_fail_closed() {
        let (bundle, metadata, live, manifest, prompt) = baylen_fixture();
        let first = manifest.required_scenarios[0].clone();
        let mut cases: Vec<(&str, XmageScenarioManifest)> = Vec::new();
        let mut with = |label, edit: &dyn Fn(&mut XmageScenarioManifest)| {
            let mut m = manifest.clone();
            m.waived_scenarios.push(waiver("a", "MethodA"));
            m.waived_scenarios.push(waiver("b", "MethodB"));
            edit(&mut m);
            cases.push((label, m));
        };
        with("overlap id", &|m| {
            m.waived_scenarios[0].id = first.id.clone()
        });
        with("overlap method", &|m| {
            m.waived_scenarios[0].method = first.method.clone()
        });
        with("duplicate waived id", &|m| {
            m.waived_scenarios[1].id = "a".into()
        });
        with("duplicate waived method", &|m| {
            m.waived_scenarios[1].method = "MethodA".into()
        });
        with("empty id", &|m| m.waived_scenarios[0].id = " ".into());
        with("empty method", &|m| m.waived_scenarios[0].method.clear());
        with("empty semantics", &|m| {
            m.waived_scenarios[0].semantics.clear()
        });
        with("blank semantic", &|m| {
            m.waived_scenarios[0].semantics = vec!["".into()]
        });
        with("missing reason", &|m| {
            m.waived_scenarios[0].reason = "  ".into()
        });
        with("missing tracker", &|m| {
            m.waived_scenarios[0].tracker = Some(String::new())
        });
        with("non-url tracker", &|m| {
            m.waived_scenarios[0].tracker = Some("magefree/mage#4202".into())
        });
        with("bare scheme tracker", &|m| {
            m.waived_scenarios[0].tracker = Some("https://".into())
        });
        with("neither tracker nor waived_by", &|m| {
            m.waived_scenarios[0].tracker = None
        });
        with("both tracker and waived_by", &|m| {
            m.waived_scenarios[0].waived_by = Some("Matthew, Dec 20, 2026".into())
        });
        with("blank waived_by", &|m| {
            m.waived_scenarios[0].tracker = None;
            m.waived_scenarios[0].waived_by = Some("  ".into())
        });
        with("only waivers", &|m| m.required_scenarios.clear());
        for (label, manifest) in cases {
            assert!(manifest.validate().is_err(), "{label}");
            let (ok, failures) = check(bundle, &metadata, &live, &manifest, &prompt);
            assert!(!ok, "{label}");
            assert_eq!(failures[0].scenario, "xmage-live-coverage", "{label}");
        }
        // Serde rejects a waiver that omits its reason entirely; one that
        // omits both tracker and waived_by parses but fails validation.
        let mut value = serde_json::to_value(&manifest).unwrap();
        value["waived_scenarios"] = serde_json::json!([{
            "id": "x", "method": "X", "semantics": ["s"],
            "tracker": "https://github.com/magefree/mage/issues/4202"
        }]);
        assert!(serde_json::from_value::<XmageScenarioManifest>(value.clone()).is_err());
        value["waived_scenarios"] = serde_json::json!([{
            "id": "x", "method": "X", "semantics": ["s"], "reason": "r"
        }]);
        let neither: XmageScenarioManifest = serde_json::from_value(value).unwrap();
        let error = neither.validate().unwrap_err();
        assert!(
            error.contains("exactly one of tracker or waived_by"),
            "{error}"
        );
    }

    #[test]
    fn trackerless_waiver_with_waived_by_is_accepted_and_round_trips() {
        let (bundle, metadata, live, manifest, prompt) = baylen_fixture();
        let mut waived = manifest.clone();
        waived.waived_scenarios.push(XmageWaivedScenario {
            tracker: None,
            waived_by: Some("Matthew, Dec 20, 2026 — no upstream tracker".into()),
            ..waiver("trackerless", "TrackerlessDivergenceIsWaived")
        });
        waived.validate().unwrap();
        let (ok, failures) = check(bundle, &metadata, &live, &waived, &prompt);
        assert!(ok, "{failures:?}");
        let json = serde_json::to_string(&waived).unwrap();
        assert!(json.contains("\"waived_by\""));
        assert!(!json.contains("\"tracker\""));
        let parsed: XmageScenarioManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, waived);
        // Tracked waivers serialize without waived_by, unchanged from before.
        let mut tracked = manifest.clone();
        tracked.waived_scenarios.push(waiver("w", "WaivedMethod"));
        let json = serde_json::to_string(&tracked).unwrap();
        assert!(json.contains("\"tracker\""));
        assert!(!json.contains("\"waived_by\""));
    }
}
