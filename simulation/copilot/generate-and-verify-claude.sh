#!/usr/bin/env bash
# Claude Code backend for the XMage adapter loop. Mirrors
# generate-and-verify.sh (Copilot SDK) with one change: generation runs
# through generate-xmage-tests-claude.mjs (`claude -p` on the saved
# claude.ai login) instead of the Copilot SDK. Same live suite
# (simulation/xmage-adapter/run.sh), same repair loop (up to two
# compiler/test-informed repairs), same rollback on failure.
set -euo pipefail

readonly copilot_dir="$(cd "$(dirname "$0")" && pwd)"
readonly simulation_dir="$(cd "${copilot_dir}/.." && pwd)"
readonly card_slug="${1:?usage: generate-and-verify-claude.sh card-slug /path/to/mage}"
readonly xmage_dir="${2:?usage: generate-and-verify-claude.sh card-slug /path/to/mage}"
readonly metadata="${simulation_dir}/references/xmage/cards/${card_slug}/card.json"
readonly adapter_class="$(node -p "require(process.argv[1]).adapter_class" "${metadata}")"
readonly log_file="$(mktemp -t cic-xmage-claude.XXXXXX)"
readonly generation_log="$(mktemp -t cic-xmage-generation.XXXXXX)"
readonly adapter="${simulation_dir}/xmage-adapter/src/${adapter_class}.java"
readonly fixture="${simulation_dir}/references/xmage/cards/${card_slug}/live.json"
readonly adapter_backup="$(mktemp -t cic-xmage-adapter.XXXXXX)"
readonly fixture_backup="$(mktemp -t cic-xmage-fixture.XXXXXX)"
success=false
had_adapter=false
had_fixture=false
generated_any=false

if [[ -f "${adapter}" ]]; then
  cp "${adapter}" "${adapter_backup}"
  had_adapter=true
fi
if [[ -f "${fixture}" ]]; then
  cp "${fixture}" "${fixture_backup}"
  had_fixture=true
fi

cleanup() {
  rm -f "${log_file}" "${generation_log}"
  if [[ "${success}" != true ]]; then
    if [[ "${had_adapter}" == true ]]; then
      cp "${adapter_backup}" "${adapter}"
    else
      rm -f "${adapter}"
    fi
    if [[ "${had_fixture}" == true ]]; then
      cp "${fixture_backup}" "${fixture}"
    else
      rm -f "${fixture}"
    fi
  fi
  rm -f "${adapter_backup}" "${fixture_backup}"
}
trap cleanup EXIT

for attempt in 1 2 3; do
  generated=false
  if [[ "${attempt}" -eq 1 ]]; then
    if node "${copilot_dir}/generate-xmage-tests-claude.mjs" --card "${card_slug}" --xmage "${xmage_dir}" >"${generation_log}" 2>&1; then
      generated=true
    fi
  else
    if node "${copilot_dir}/generate-xmage-tests-claude.mjs" --card "${card_slug}" --repair-log "${log_file}" --xmage "${xmage_dir}" >"${generation_log}" 2>&1; then
      generated=true
    fi
  fi

  cat "${generation_log}"
  if [[ "${generated}" != true ]]; then
    echo "Claude source generation failed on attempt ${attempt}" >&2
    cp "${generation_log}" "${log_file}"
    continue
  fi
  generated_any=true

  if "${simulation_dir}/xmage-adapter/run.sh" "${card_slug}" "${xmage_dir}" >"${log_file}" 2>&1; then
    success=true
    cat "${log_file}"
    echo "Claude XMage generation passed on attempt ${attempt}"
    exit 0
  fi

  cat "${log_file}" >&2
done

if [[ "${generated_any}" == true ]]; then
  echo "Last generated adapter before rollback (not accepted):" >&2
  cat "${adapter}" >&2
fi
echo "Claude XMage generation failed after 3 attempts" >&2
exit 1
