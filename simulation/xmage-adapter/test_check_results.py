import json
from pathlib import Path
import tempfile
import unittest

from check_results import check_results


class CheckResultsTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.report = Path(self.directory.name) / "report.xml"
        self.manifest = Path(self.directory.name) / "manifest.json"
        self.manifest.write_text(
            json.dumps({"required_scenarios": [{"id": "one", "method": "testOne"}]})
        )

    def write_report(self, cases, *, count=1, name="cic.CardTest", **attributes):
        extras = " ".join(f'{key}="{value}"' for key, value in attributes.items())
        self.report.write_text(
            f'<testsuite name="{name}" tests="{count}" {extras}>{cases}</testsuite>'
        )

    def case(self, name="testOne", body="", classname="cic.CardTest"):
        return f'<testcase classname="{classname}" name="{name}">{body}</testcase>'

    def check(self):
        check_results(self.report, self.manifest, "cic.CardTest")

    def test_exact_success_passes(self):
        self.write_report(self.case(), failures=0, errors=0, skipped=0)
        self.check()

    def test_missing_method_fails(self):
        self.write_report("", count=0)
        with self.assertRaisesRegex(ValueError, "coverage mismatch"):
            self.check()

    def test_unexpected_method_fails(self):
        self.write_report(self.case() + self.case("testExtra"), count=2)
        with self.assertRaisesRegex(ValueError, "coverage mismatch"):
            self.check()

    def test_duplicate_results_fail(self):
        self.write_report(self.case() + self.case(), count=2)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            self.check()

    def test_failed_errored_and_skipped_cases_fail(self):
        for outcome in ("failure", "error", "skipped"):
            with self.subTest(outcome=outcome):
                self.write_report(self.case(body=f"<{outcome}/>"))
                with self.assertRaisesRegex(ValueError, "did not pass"):
                    self.check()

    def test_suite_summary_cannot_hide_failures(self):
        self.write_report(self.case(), failures=1)
        with self.assertRaisesRegex(ValueError, "contains failures"):
            self.check()

    def test_suite_identity_and_counts_are_checked(self):
        for args in ({"count": 2}, {"name": "cic.OtherTest"}):
            with self.subTest(args=args):
                self.write_report(self.case(), **args)
                with self.assertRaises(ValueError):
                    self.check()

    def test_testcase_identity_is_checked(self):
        self.write_report(self.case(classname="cic.OtherTest"))
        with self.assertRaisesRegex(ValueError, "unexpected test class"):
            self.check()

    def test_empty_and_duplicate_manifests_fail(self):
        for scenarios in (
            [],
            [{"id": "one", "method": "testOne"}, {"id": "one", "method": "testTwo"}],
            [{"id": "one", "method": "testOne"}, {"id": "two", "method": "testOne"}],
        ):
            with self.subTest(scenarios=scenarios):
                self.manifest.write_text(json.dumps({"required_scenarios": scenarios}))
                with self.assertRaisesRegex(ValueError, "nonempty, unique"):
                    self.check()

    def test_waived_scenario_absent_from_report_passes(self):
        self.manifest.write_text(
            json.dumps(
                {
                    "required_scenarios": [{"id": "one", "method": "testOne"}],
                    "waived_scenarios": [
                        {
                            "id": "two",
                            "method": "testTwo",
                            "reason": "known engine divergence",
                            "tracker": "https://example.invalid/issue",
                        }
                    ],
                }
            )
        )
        self.write_report(self.case(), failures=0, errors=0, skipped=0)
        self.check()

    def test_waived_method_in_report_fails(self):
        self.manifest.write_text(
            json.dumps(
                {
                    "required_scenarios": [{"id": "one", "method": "testOne"}],
                    "waived_scenarios": [
                        {
                            "id": "two",
                            "method": "testTwo",
                            "reason": "known engine divergence",
                            "tracker": "https://example.invalid/issue",
                        }
                    ],
                }
            )
        )
        self.write_report(self.case() + self.case("testTwo"), count=2)
        with self.assertRaisesRegex(ValueError, "waived"):
            self.check()

    def test_waived_entry_requires_reason_and_tracker(self):
        for waived in (
            [{"id": "two", "method": "testTwo", "tracker": "https://example.invalid/issue"}],
            [{"id": "two", "method": "testTwo", "reason": "known engine divergence"}],
            [{"id": "two", "method": "testTwo", "reason": "", "tracker": "https://example.invalid/issue"}],
        ):
            with self.subTest(waived=waived):
                self.manifest.write_text(
                    json.dumps(
                        {
                            "required_scenarios": [{"id": "one", "method": "testOne"}],
                            "waived_scenarios": waived,
                        }
                    )
                )
                self.write_report(self.case())
                with self.assertRaisesRegex(ValueError, "requires a nonempty"):
                    self.check()

    def test_waived_overlap_with_required_fails(self):
        for waived in (
            [
                {
                    "id": "one",
                    "method": "testTwo",
                    "reason": "known engine divergence",
                    "tracker": "https://example.invalid/issue",
                }
            ],
            [
                {
                    "id": "two",
                    "method": "testOne",
                    "reason": "known engine divergence",
                    "tracker": "https://example.invalid/issue",
                }
            ],
            [
                {
                    "id": "two",
                    "method": "testTwo",
                    "reason": "known engine divergence",
                    "tracker": "https://example.invalid/issue",
                },
                {
                    "id": "two",
                    "method": "testThree",
                    "reason": "known engine divergence",
                    "tracker": "https://example.invalid/issue",
                },
            ],
        ):
            with self.subTest(waived=waived):
                self.manifest.write_text(
                    json.dumps(
                        {
                            "required_scenarios": [{"id": "one", "method": "testOne"}],
                            "waived_scenarios": waived,
                        }
                    )
                )
                self.write_report(self.case())
                with self.assertRaisesRegex(ValueError, "duplicated or required"):
                    self.check()


if __name__ == "__main__":
    unittest.main()
