"""Require exact, successful JUnit results for a card's scenario manifest."""

import argparse
import json
from pathlib import Path
import xml.etree.ElementTree as ET


def check_results(report: Path, manifest_path: Path, test_class: str) -> None:
    manifest = json.loads(manifest_path.read_text())
    scenarios = manifest["required_scenarios"]
    methods = [scenario["method"] for scenario in scenarios]
    ids = [scenario["id"] for scenario in scenarios]
    if not methods or len(set(methods)) != len(methods) or len(set(ids)) != len(ids):
        raise ValueError("manifest must contain nonempty, unique methods and scenario IDs")
    root = ET.parse(report).getroot()
    if root.tag != "testsuite" or root.get("name") != test_class:
        raise ValueError(f"unexpected JUnit suite: {root.get('name')!r}")
    cases = list(root.findall("testcase"))
    actual_methods = [case.get("name") for case in cases]
    if len(actual_methods) != len(set(actual_methods)):
        raise ValueError("duplicate JUnit test methods")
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
