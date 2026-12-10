#!/usr/bin/env bash
set -euo pipefail

readonly adapter_dir="$(cd "$(dirname "$0")" && pwd)"
readonly simulation_dir="$(cd "${adapter_dir}/.." && pwd)"
readonly card_slug="${1:?usage: run.sh card-slug /path/to/mage}"
readonly xmage_dir="${2:?usage: run.sh card-slug /path/to/mage}"
readonly card_dir="references/xmage/cards/${card_slug}"
readonly metadata_file="${simulation_dir}/${card_dir}/card.json"

if [[ ! -s "${metadata_file}" ]]; then
  echo "missing card metadata ${metadata_file}" >&2
  exit 1
fi

input_fingerprint="$(node "${simulation_dir}/copilot/input-fingerprint.mjs" \
  "${simulation_dir}" "${card_slug}" --adapter)"
readonly input_fingerprint

config="$(node - "${metadata_file}" <<'NODE'
const metadata = require(process.argv[2]);
console.log([
  metadata.xmage_commit,
  metadata.xmage_test_package,
  metadata.adapter_class,
  metadata.source_sha256,
].join("\t"));
NODE
)"
IFS=$'\t' read -r expected_commit test_package adapter_class expected_source_sha256 <<<"${config}"
readonly expected_commit test_package adapter_class expected_source_sha256
readonly test_rel="Mage.Tests/src/test/java/${test_package//.//}/${adapter_class}.java"
readonly destination="${xmage_dir}/${test_rel}"
readonly source="${adapter_dir}/src/${adapter_class}.java"
readonly fixture="${simulation_dir}/${card_dir}/live.json"
readonly junit_report="${xmage_dir}/Mage.Tests/target/surefire-reports/TEST-${test_package}.${adapter_class}.xml"

actual_commit="$(git -C "${xmage_dir}" rev-parse HEAD)"
if [[ "${actual_commit}" != "${expected_commit}" ]]; then
  echo "expected XMage ${expected_commit}, found ${actual_commit}" >&2
  exit 1
fi
source_status="$(git -C "${xmage_dir}" status --porcelain --untracked-files=all -- \
  Mage/src/main/java Mage.Sets/src/mage/cards \
  Mage.Tests/src/test/java/org/mage/test/serverside/base \
  Mage.Tests/src/test/java/org/mage/test/player)"
if [[ -n "${source_status}" ]]; then
  echo "pinned XMage engine/card/test-harness source tree contains modified or untracked files" >&2
  exit 1
fi
node - "${metadata_file}" "${xmage_dir}" <<'NODE'
const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const metadata = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const relative = `${metadata.xmage_package.replaceAll(".", "/")}/${metadata.xmage_class}.java`;
const candidates = [
  path.join(process.argv[3], "Mage.Sets/src", relative),
  path.join(process.argv[3], "Mage/src/main/java", relative),
].filter((candidate) => fs.existsSync(candidate));
if (candidates.length !== 1) {
  throw new Error(`expected one live XMage source for ${metadata.name}, found ${candidates.length}`);
}
const actual = crypto.createHash("sha256").update(fs.readFileSync(candidates[0])).digest("hex");
if (actual !== metadata.source_sha256) {
  throw new Error(`live XMage source hash mismatch for ${metadata.name}`);
}
NODE
if [[ ! -s "${source}" ]]; then
  echo "missing generated adapter ${source}" >&2
  exit 1
fi

if [[ -n "${CIC_MAVEN:-}" ]]; then
  maven="${CIC_MAVEN}"
elif command -v mvn >/dev/null 2>&1; then
  maven="$(command -v mvn)"
else
  echo "Maven is required; set CIC_MAVEN to its executable path" >&2
  exit 1
fi

cleanup() {
  rm -f "${destination}"
  rmdir "$(dirname "${destination}")" 2>/dev/null || true
}
trap cleanup EXIT

mkdir -p "$(dirname "${destination}")"
cp "${source}" "${destination}"
rm -f "${junit_report}"
(
  cd "${xmage_dir}"
  "${maven}" -pl Mage.Tests -am \
    -DskipTests=false \
    -Dtest="${test_package}.${adapter_class}" \
    -Dsurefire.failIfNoSpecifiedTests=false \
    test
)

python3 "${adapter_dir}/check_results.py" \
  "${junit_report}" "${simulation_dir}/${card_dir}/scenarios.json" \
  "${test_package}.${adapter_class}"

node "${simulation_dir}/copilot/input-fingerprint.mjs" \
  "${simulation_dir}" "${card_slug}" --adapter --expected "${input_fingerprint}"

node - "${simulation_dir}" "${source}" "${fixture}" "${card_dir}" "${expected_source_sha256}" <<'NODE'
const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");

const [simulation, adapterSource, fixture, cardDir, expectedSourceSha256] = process.argv.slice(2);
const read = (relative) => fs.readFileSync(path.join(simulation, relative), "utf8");
const sha256 = (value) => crypto.createHash("sha256").update(value).digest("hex");
const manifest = JSON.parse(read(`${cardDir}/scenarios.json`));
const sourceSha256 = sha256(read(`${cardDir}/source.java`));
if (sourceSha256 !== expectedSourceSha256) {
  throw new Error(`source hash mismatch: expected ${expectedSourceSha256}, found ${sourceSha256}`);
}
const prompt = `${read("copilot/prompt.md")}\n${read(`${cardDir}/adapter-guidance.md`)}`;
const output = {
  engine: "XMage",
  commit: manifest.xmage_commit,
  source_sha256: sourceSha256,
  adapter_source_sha256: sha256(fs.readFileSync(adapterSource)),
  prompt_sha256: sha256(prompt),
  scenarios: Object.fromEntries(
    manifest.required_scenarios.map((scenario) => [
      scenario.id,
      { method: scenario.method, status: "passed", semantics: scenario.semantics },
    ]),
  ),
};
fs.writeFileSync(fixture, `${JSON.stringify(output, null, 2)}\n`);
NODE

test -s "${fixture}"
