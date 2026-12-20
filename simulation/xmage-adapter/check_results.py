"""Require exact, successful JUnit results for a card's scenario manifest.

A manifest may also carry a ``waived_scenarios`` list: scenarios the pinned
XMage engine cannot verify because it diverges from the Comprehensive Rules
(the known case is the Blood Moon / Blood Sun entry-payment divergence, CR
614.12, tracked at magefree/mage #4202). A waived scenario stays in the
manifest in full (id, method, semantics) plus a ``reason`` and exactly one of
two provenance fields:

* ``tracker``: an ``https://`` URL of the upstream issue tracking the
  divergence (the Blood Moon / Blood Sun waivers), or
* ``waived_by``: a nonempty statement of who directed a trackerless waiver
  and when (e.g. ``"Matthew, Dec 20, 2026 — no upstream tracker"``).

Both present or both absent is an error, so a trackerless waiver is always
explicit, never silent. A waived scenario is not required to pass and must not
appear in the JUnit report at all: the adapter must not generate a test method
for it. Waiving never removes a scenario from the record and never applies to
a scenario the engine could verify; it only records a known engine divergence.
"""

import argparse
import json
from pathlib import Path
import xml.etree.ElementTree as ET


def _nonempty(entry: dict, field: str) -> bool:
    return isinstance(entry.get(field), str) and bool(entry[field].strip())


def waiver_provenance(entry: dict) -> str:
    """Validate a waiver's tracker/waived_by and return it for messages.

    Mirrors ``XmageScenarioManifest::validate`` in ``simulation/src/verifier.rs``.
    """
    has_tracker = "tracker" in entry
    has_waived_by = "waived_by" in entry
    if has_tracker and has_waived_by:
        raise ValueError(
            f"waived scenario {entry.get('id')!r} must carry exactly one of tracker or waived_by, not both"
        )
    if has_tracker:
        tracker = entry["tracker"].strip() if isinstance(entry["tracker"], str) else ""
        if not tracker.startswith("https://") or len(tracker) <= len("https://"):
            raise ValueError(f"waived scenario {entry.get('id')!r} needs an https:// tracker URL")
        return tracker
    if has_waived_by:
        if not _nonempty(entry, "waived_by"):
            raise ValueError(f"waived scenario {entry.get('id')!r} requires a nonempty waived_by")
        return f"waived by {entry['waived_by'].strip()}"
    raise ValueError(
        f"waived scenario {entry.get('id')!r} must carry exactly one of tracker or waived_by"
    )


def check_results(report: Path, manifest_path: Path, test_class: str) -> None:
    manifest = json.loads(manifest_path.read_text())
    scenarios = manifest["required_scenarios"]
    methods = [scenario["method"] for scenario in scenarios]
    ids = [scenario["id"] for scenario in scenarios]
    if not methods or len(set(methods)) != len(methods) or len(set(ids)) != len(ids):
        raise ValueError("manifest must contain nonempty, unique methods and scenario IDs")
    waived = manifest.get("waived_scenarios", [])
    waived_methods = {}
    waived_ids = set()
    for entry in waived:
        for field in ("id", "method", "reason"):
            if not _nonempty(entry, field):
                raise ValueError(f"waived scenario {entry.get('id')!r} requires a nonempty {field}")
        entry = {**entry, "provenance": waiver_provenance(entry)}
        if entry["id"] in waived_ids or entry["id"] in ids:
            raise ValueError(f"waived scenario ID {entry['id']!r} is duplicated or required")
        if entry["method"] in waived_methods or entry["method"] in methods:
            raise ValueError(f"waived scenario method {entry['method']!r} is duplicated or required")
        waived_ids.add(entry["id"])
        waived_methods[entry["method"]] = entry
    root = ET.parse(report).getroot()
    if root.tag != "testsuite" or root.get("name") != test_class:
        raise ValueError(f"unexpected JUnit suite: {root.get('name')!r}")
    cases = list(root.findall("testcase"))
    actual_methods = [case.get("name") for case in cases]
    if len(actual_methods) != len(set(actual_methods)):
        raise ValueError("duplicate JUnit test methods")
    for method in actual_methods:
        if method in waived_methods:
            entry = waived_methods[method]
            raise ValueError(
                f"JUnit scenario {method} is waived ({entry['id']}: {entry['reason']} "
                f"[{entry['provenance']}]) and must not be tested"
            )
    if set(actual_methods) != set(methods):
        raise ValueError(
            f"JUnit coverage mismatch: missing={sorted(set(methods) - set(actual_methods))}, "
            f"unexpected={sorted(set(actual_methods) - set(methods))}"
        )
    for case in cases:
        if case.get("classname") != test_class:
            raise ValueError(f"unexpected test class for {case.get('name')}")
        if any(case.find(tag) is not None for tag in ("failure", "error", "skipped")):
            raise ValueError(f"JUnit scenario did not pass: {case.get('name')}")
    for attribute in ("failures", "errors", "skipped"):
        if int(root.get(attribute, "0")) != 0:
            raise ValueError(f"JUnit suite contains {attribute}")
    if int(root.get("tests", "-1")) != len(methods):
        raise ValueError("JUnit suite test count differs from the manifest")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("test_class")
    args = parser.parse_args()
    check_results(args.report, args.manifest, args.test_class)
    print(f"Verified exact successful JUnit coverage for {args.test_class}")


if __name__ == "__main__":
    main()
