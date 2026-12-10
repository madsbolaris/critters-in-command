import os
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SIMULATION = Path(__file__).resolve().parent.parent


class GenerationLoopTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="cic-generation-test-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        copilot = self.root / "copilot"
        copilot.mkdir()
        self.script = copilot / "generate-and-verify.sh"
        shutil.copyfile(SIMULATION / "copilot" / self.script.name, self.script)
        self.adapters = self.root / "xmage-adapter" / "src"
        self.adapters.mkdir(parents=True)
        self.bundle = self.root / "references" / "xmage" / "cards" / "test-card"
        self.bundle.mkdir(parents=True)
        (self.bundle / "card.json").write_text('{"adapter_class": "TestAdapter"}')
        self.adapter = self.adapters / "TestAdapter.java"
        self.fixture = self.bundle / "live.json"
        self.adapter.write_text("original adapter")
        self.fixture.write_text("original fixture")
        self.bin = self.root / "bin"
        self.bin.mkdir()
        node = self.bin / "node"
        node.write_text("""#!/usr/bin/env python3
import os
from pathlib import Path
import sys
root = Path(os.environ["TEST_ROOT"])
if sys.argv[1] == "-p":
    print("TestAdapter")
    sys.exit(0)
counter = root / "generations"
attempt = int(counter.read_text()) + 1 if counter.exists() else 1
counter.write_text(str(attempt))
if attempt > 1:
    assert sys.argv[4] == "--repair-log"
    assert Path(sys.argv[5]).read_text().strip()
if attempt <= int(os.environ["GENERATION_FAILURES"]):
    print("invalid generated Java: required import missing", file=sys.stderr)
    sys.exit(1)
(root / "xmage-adapter/src/TestAdapter.java").write_text("generated adapter")
print("generated valid adapter")
""")
        node.chmod(0o755)
        runner = self.root / "xmage-adapter" / "run.sh"
        runner.write_text("""#!/usr/bin/env python3
import os
from pathlib import Path
import sys
root = Path(os.environ["TEST_ROOT"])
counter = root / "live-runs"
attempt = int(counter.read_text()) + 1 if counter.exists() else 1
counter.write_text(str(attempt))
if attempt <= int(os.environ["LIVE_FAILURES"]):
    print("XMage behavioral assertion failed", file=sys.stderr)
    sys.exit(1)
(root / "references/xmage/cards/test-card/live.json").write_text("verified fixture")
print("all exact JUnit methods passed")
""")
        runner.chmod(0o755)

    def run_loop(self, generation_failures=0, live_failures=0):
        return subprocess.run(
            ["bash", str(self.script), "test-card", "/unused-xmage"],
            env={
                **os.environ,
                "PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}",
                "TEST_ROOT": str(self.root),
                "GENERATION_FAILURES": str(generation_failures),
                "LIVE_FAILURES": str(live_failures),
            },
            capture_output=True,
            text=True,
            timeout=30,
        )

    def test_generation_error_is_repaired_then_live_verified(self):
        result = self.run_loop(generation_failures=1)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual((self.root / "generations").read_text(), "2")
        self.assertEqual((self.root / "live-runs").read_text(), "1")
        self.assertIn("required import missing", result.stdout)
        self.assertIn("passed on attempt 2", result.stdout)
        self.assertEqual(self.fixture.read_text(), "verified fixture")

    def test_generation_exhaustion_restores_original_artifacts(self):
        result = self.run_loop(generation_failures=3)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.root / "generations").read_text(), "3")
        self.assertFalse((self.root / "live-runs").exists())
        self.assertEqual(self.adapter.read_text(), "original adapter")
        self.assertEqual(self.fixture.read_text(), "original fixture")

    def test_live_error_is_repaired_without_skipping_verification(self):
        result = self.run_loop(live_failures=1)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual((self.root / "generations").read_text(), "2")
        self.assertEqual((self.root / "live-runs").read_text(), "2")
        self.assertIn("XMage behavioral assertion failed", result.stderr)
        self.assertEqual(self.fixture.read_text(), "verified fixture")

    def test_live_exhaustion_restores_original_artifacts(self):
        result = self.run_loop(live_failures=3)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.root / "generations").read_text(), "3")
        self.assertEqual((self.root / "live-runs").read_text(), "3")
        self.assertEqual(self.adapter.read_text(), "original adapter")
        self.assertEqual(self.fixture.read_text(), "original fixture")

    def test_failure_without_original_artifacts_leaves_none(self):
        self.adapter.unlink()
        self.fixture.unlink()
        result = self.run_loop(live_failures=3)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.adapter.exists())
        self.assertFalse(self.fixture.exists())

    def test_missing_previous_adapter_has_explicit_repair_context(self):
        module = (SIMULATION / "copilot" / "repair-context.mjs").as_uri()
        result = subprocess.run(
            [
                "node", "--input-type=module", "-e",
                f"import {{readPreviousAdapter}} from {module!r};"
                "console.log(await readPreviousAdapter(process.argv[1]));",
                str(self.root / "missing.java"),
            ],
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("No validated previous adapter exists", result.stdout)

    def test_non_missing_read_errors_are_not_hidden(self):
        module = (SIMULATION / "copilot" / "repair-context.mjs").as_uri()
        result = subprocess.run(
            [
                "node", "--input-type=module", "-e",
                f"import {{readPreviousAdapter}} from {module!r};"
                "await readPreviousAdapter(process.argv[1]);",
                str(self.root),
            ],
            capture_output=True, text=True, timeout=30,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("EISDIR", result.stderr)

    def harness_signatures(self, source, extractor="extractHarnessSignatures"):
        path = self.root / "Harness.java"
        path.write_text(source)
        module = (SIMULATION / "copilot" / "harness-reference.mjs").as_uri()
        result = subprocess.run(
            [
                "node", "--input-type=module", "-e",
                f"import {{{extractor}}} from {module!r};"
                "import {readFile} from 'node:fs/promises';"
                f"console.log({extractor}(await readFile(process.argv[1], 'utf8')));",
                str(path),
            ],
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_pinned_api_extraction_preserves_types_and_overloads(self):
        signatures = self.harness_signatures("""
public void assertManaPool(Player player, ManaType color, int amount) {
    unrelatedCall();
}
public void attack(int turn, TestPlayer player,
                   String attacker, TestPlayer defender) { }
public void attack(int turn, TestPlayer player, String attacker) { }
public Permanent getPermanent(String name, Player player) throws AssertionError {
    return null;
}
""")
        self.assertIn("assertManaPool(Player player, ManaType color, int amount)", signatures)
        self.assertIn("attack(int turn, TestPlayer player, String attacker, TestPlayer defender)", signatures)
        self.assertIn("attack(int turn, TestPlayer player, String attacker);", signatures)
        self.assertIn("getPermanent(String name, Player player) throws AssertionError", signatures)
        self.assertNotIn("unrelatedCall", signatures)
        self.assertNotIn("return null", signatures)

    def test_api_extraction_excludes_unselected_methods_and_duplicates(self):
        declaration = "public void assertLife(Player player, int life) { }"
        signatures = self.harness_signatures(
            declaration + "\n" + declaration +
            "\npublic void internalHelper(Player player) { }" +
            "\n// public void castSpell(UUID inventedPlayer) { }\n" +
            "/* public void getPermanent(Player wrongOrder, String wrongName) { } */"
        )
        self.assertEqual(signatures.count("assertLife("), 1)
        self.assertNotIn("internalHelper", signatures)
        self.assertNotIn("inventedPlayer", signatures)
        self.assertNotIn("wrongOrder", signatures)

    def test_rule_api_extraction_preserves_interface_types_and_overloads(self):
        signatures = self.harness_signatures("""
public interface Player {
    Set<UUID> getCommandersIds();
    boolean moveCards(Card card, Zone toZone, Ability source, Game game);
    boolean moveCards(Cards cards, Zone toZone, Ability source, Game game);
    default int getLife() { return 20; }
}
public Zone getZone(UUID id) { return zones.get(id); }
    Permanent getPermanent(UUID permanentId);
public int getPlaysCount(UUID commanderId) { return 0; }
public Set<Card> unselectedHelper() {
    return getCommandersIds(player, CommanderCardType.ANY, false).stream()
        .map(this::getCard).collect(Collectors.toSet());
}
private Zone getZone(String hidden) { return null; }
// public Zone getZone(String invented) { return null; }
""", "extractRuleSignatures")
        self.assertIn("Set<UUID> getCommandersIds();", signatures)
        self.assertIn("moveCards(Card card, Zone toZone, Ability source, Game game);", signatures)
        self.assertIn("moveCards(Cards cards, Zone toZone, Ability source, Game game);", signatures)
        self.assertIn("default int getLife();", signatures)
        self.assertIn("getZone(UUID id);", signatures)
        self.assertIn("Permanent getPermanent(UUID permanentId);", signatures)
        self.assertIn("getPlaysCount(UUID commanderId);", signatures)
        self.assertNotIn("hidden", signatures)
        self.assertNotIn("invented", signatures)
        self.assertNotIn("return", signatures)

    def test_run_code_callback_extraction_preserves_three_parameter_order(self):
        signatures = self.harness_signatures("""
@FunctionalInterface
public interface CardTestCodePayload {
    void run(String info, Player player, Game game);
}
""", "extractRuleSignatures")
        self.assertEqual(signatures.strip(), "void run(String info, Player player, Game game);")

    def test_permanent_untap_api_uses_exact_pinned_method_names(self):
        signatures = self.harness_signatures("""
public interface Permanent {
    boolean isToken();
    boolean hasSummoningSickness();
    boolean wasControlledFromStartOfControllerTurn();
    default boolean isArtifact(Game game) { return true; }
    default boolean isCreature(Game game) { return true; }
    default boolean isLand(Game game) { return false; }
}
""", "extractRuleSignatures")
        for method in [
            "isToken()", "hasSummoningSickness()", "wasControlledFromStartOfControllerTurn()",
            "isArtifact(Game game)", "isCreature(Game game)", "isLand(Game game)",
        ]:
            self.assertIn(method + ";", signatures)
        self.assertNotIn("isSummoningSick", signatures)
        self.assertNotIn("isControlledFromStartOfControllerTurn", signatures)

    def test_input_fingerprints_reject_each_changed_verification_input(self):
        inputs = [
            self.root / "copilot" / "prompt.md",
            self.bundle / "adapter-guidance.md",
            self.bundle / "source.java",
            self.bundle / "scenarios.json",
        ]
        for path in inputs:
            path.write_text("original input")
        inputs.extend([self.bundle / "card.json", self.adapter])
        module = SIMULATION / "copilot" / "input-fingerprint.mjs"
        command = ["node", str(module), str(self.root), "test-card", "--adapter"]
        initial = subprocess.run(command, capture_output=True, text=True, timeout=30)
        self.assertEqual(initial.returncode, 0, initial.stderr)
        fingerprint = initial.stdout.strip()
        self.assertEqual(len(fingerprint), 64)
        check = command + ["--expected", fingerprint]
        unchanged = subprocess.run(check, capture_output=True, text=True, timeout=30)
        self.assertEqual(unchanged.returncode, 0, unchanged.stderr)
        for path in inputs:
            with self.subTest(path=path.name):
                original = path.read_text()
                path.write_text(original + "\n")
                changed = subprocess.run(check, capture_output=True, text=True, timeout=30)
                self.assertNotEqual(changed.returncode, 0)
                self.assertIn("verification inputs changed", changed.stderr)
                path.write_text(original)

    def test_generation_fingerprint_excludes_output_adapter_but_requires_inputs(self):
        for name in ["adapter-guidance.md", "source.java", "scenarios.json"]:
            (self.bundle / name).write_text("input")
        (self.root / "copilot" / "prompt.md").write_text("prompt")
        module = SIMULATION / "copilot" / "input-fingerprint.mjs"
        command = ["node", str(module), str(self.root), "test-card"]
        initial = subprocess.run(command, capture_output=True, text=True, timeout=30)
        self.assertEqual(initial.returncode, 0, initial.stderr)
        self.adapter.write_text("newly generated output")
        unchanged = subprocess.run(
            command + ["--expected", initial.stdout.strip()],
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(unchanged.returncode, 0, unchanged.stderr)
        (self.bundle / "source.java").unlink()
        missing = subprocess.run(command, capture_output=True, text=True, timeout=30)
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("ENOENT", missing.stderr)

    def submission_check(self, body):
        module = (SIMULATION / "copilot" / "submission.mjs").as_uri()
        prefix = f"""
import {{createSubmissionValidator, validateGeneratedSource}} from {module!r};
const metadata = {{name:"Test Card",xmage_test_package:"test",adapter_class:"TestAdapter"}};
const scenarios = [{{method:"works"}}];
const valid = 'package test; import org.mage.test.serverside.base.CardTestPlayerBase; ' +
  'class TestAdapter extends CardTestPlayerBase {{ String card="Test Card"; @Test public void works() {{}} }}';
"""
        result = subprocess.run(
            ["node", "--input-type=module", "-e", prefix + body],
            capture_output=True, text=True, timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_invalid_submission_receives_feedback_without_claiming_acceptance(self):
        result = self.submission_check("""
const validator = createSubmissionValidator(metadata, scenarios);
const first = validator.submit(valid.replace("void works(", "void omitted("));
const second = validator.submit(valid);
console.log(JSON.stringify({first, second, attempts:validator.attempts, sourceAccepted:validator.source===valid}));
""")
        self.assertFalse(result["first"]["accepted"])
        self.assertTrue(result["first"]["retry_allowed"])
        self.assertIn("missing method works", result["first"]["validation_error"])
        self.assertTrue(result["second"]["accepted"])
        self.assertEqual(result["attempts"], 2)
        self.assertTrue(result["sourceAccepted"])

    def test_submission_retry_bound_and_single_accepted_source_are_enforced(self):
        result = self.submission_check("""
const validator = createSubmissionValidator(metadata, scenarios);
const rejected = [validator.submit(""), validator.submit(""), validator.submit("")];
const fourth = validator.submit(valid);
const accepted = createSubmissionValidator(metadata, scenarios);
accepted.submit(valid);
let duplicate;
try { accepted.submit(valid); } catch(error) { duplicate=error.message; }
console.log(JSON.stringify({rejected,fourth,attempts:validator.attempts,unset:validator.source===undefined,duplicate,original:accepted.source===valid}));
""")
        self.assertEqual([r["retry_allowed"] for r in result["rejected"]], [True, True, False])
        self.assertFalse(result["fourth"]["accepted"])
        self.assertFalse(result["fourth"]["retry_allowed"])
        self.assertEqual(result["attempts"], 3)
        self.assertTrue(result["unset"])
        self.assertIn("only one adapter", result["duplicate"])
        self.assertTrue(result["original"])

    def test_submission_feedback_preserves_all_existing_prohibitions(self):
        result = self.submission_check("""
const results = ["setTapped", ".addMana(", "java.io.", "moveToZone", ".resolve()"].map(fragment=>{
  const validator=createSubmissionValidator(metadata,scenarios);
  return validator.submit(valid+" "+fragment);
});
console.log(JSON.stringify(results));
""")
        for response in result:
            self.assertFalse(response["accepted"])
            self.assertIn("prohibited pattern", response["validation_error"])


if __name__ == "__main__":
    unittest.main()
