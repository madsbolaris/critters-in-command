// Claude Code backend for the XMage adapter generator.
//
// Mirrors generate-xmage-tests.mjs (Copilot SDK) with one change: the model
// that writes the adapter is `claude -p` instead of the Copilot SDK client.
// Same inputs (prompt.md, per-card adapter-guidance.md, source.java,
// scenarios.json, card.json, harness reference from the pinned XMage
// checkout), same submission validation (submission.mjs, up to 3 submissions,
// one accepted adapter), same repair loop (up to two compiler/test-informed
// repairs fed back in by generate-and-verify-claude.sh). No gate is weakened.
//
// Auth: the CLI uses the saved interactive login in ~/.claude/ (claude.ai
// OAuth). It must be invoked with a clean environment: CLAUDE_CODE_OAUTH_TOKEN
// and ANTHROPIC_API_KEY unset, or they outrank the saved login. Do NOT pass
// the vault surrogate here; the CLI rejects it before any network call.
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readPreviousAdapter } from "./repair-context.mjs";
import { loadHarnessReference } from "./harness-reference.mjs";
import { assertInputsUnchanged, fingerprintCardInputs } from "./input-fingerprint.mjs";
import { createSubmissionValidator, validateGeneratedSource } from "./submission.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const simulation = resolve(here, "..");
const cardFlag = process.argv.indexOf("--card");
const cardSlug = cardFlag === -1 ? "baylen-the-haymaker" : process.argv[cardFlag + 1];
if (!cardSlug || cardSlug.startsWith("--")) {
  throw new Error("--card requires a card slug");
}
const cardDirectory = resolve(simulation, "references/xmage/cards", cardSlug);
const generationFingerprint = process.argv.includes("--validate")
  ? undefined
  : await fingerprintCardInputs(simulation, cardSlug);
const metadata = JSON.parse(await readFile(resolve(cardDirectory, "card.json"), "utf8"));
const testBaseClass = metadata.xmage_test_base_class || "CardTestPlayerBase";
if (!["CardTestPlayerBase", "CardTestCommanderDuelBase", "CardTestCommander4Players", "CardTestMultiPlayerBaseWithRangeAll"].includes(testBaseClass)) {
  throw new Error(`unsupported XMage test base class ${testBaseClass}`);
}
if (metadata.slug !== cardSlug) {
  throw new Error(`card metadata slug ${metadata.slug} does not match ${cardSlug}`);
}
const output = resolve(simulation, "xmage-adapter/src", `${metadata.adapter_class}.java`);
const promptTemplate = await readFile(resolve(here, "prompt.md"), "utf8");
const cardGuidance = await readFile(resolve(cardDirectory, "adapter-guidance.md"), "utf8");
const cardSource = await readFile(resolve(cardDirectory, "source.java"), "utf8");
const manifest = JSON.parse(
  await readFile(resolve(cardDirectory, "scenarios.json"), "utf8"),
);
const sourceHash = createHash("sha256").update(cardSource).digest("hex");
if (sourceHash !== metadata.source_sha256) {
  throw new Error(
    `source hash mismatch for ${cardSlug}: expected ${metadata.source_sha256}, found ${sourceHash}`,
  );
}
if (manifest.card !== metadata.name || manifest.xmage_commit !== metadata.xmage_commit) {
  throw new Error(`scenario manifest metadata does not match ${cardSlug}`);
}
const validateOnly = process.argv.includes("--validate");
const repairLogFlag = process.argv.indexOf("--repair-log");
const repairLog =
  repairLogFlag === -1 ? undefined : await readFile(process.argv[repairLogFlag + 1], "utf8");

if (validateOnly) {
  const existing = await readFile(output, "utf8");
  validateGeneratedSource(existing, metadata, manifest.required_scenarios);
  console.log(`validated=${output}`);
  process.exit(0);
}

const xmageFlag = process.argv.indexOf("--xmage");
const xmage = xmageFlag === -1 ? process.env.CIC_XMAGE : process.argv[xmageFlag + 1];
if (!xmage || xmage.startsWith("--")) {
  throw new Error("generation requires --xmage /path/to/pinned/mage or CIC_XMAGE");
}
const harnessReference = await loadHarnessReference(xmage, metadata.xmage_commit, testBaseClass);

const claudeBin = process.env.CIC_CLAUDE_BIN
  || resolve(process.env.HOME, ".npm-global/bin/claude");
const claudeTimeoutMs = Number(process.env.CIC_CLAUDE_TIMEOUT_MS || 480_000);
const claudeModel = process.env.CIC_CLAUDE_MODEL || undefined;

function cleanEnv() {
  const env = { ...process.env };
  // Either variable outranks the saved claude.ai login; never inherit them.
  delete env.CLAUDE_CODE_OAUTH_TOKEN;
  delete env.ANTHROPIC_API_KEY;
  return env;
}

function extractJava(response) {
  const fencedJava = response.match(/```java\s*\n([\s\S]*?)```/);
  if (fencedJava) {
    return fencedJava[1].trim();
  }
  const fenced = response.match(/```\s*\n([\s\S]*?)```/);
  if (fenced) {
    return fenced[1].trim();
  }
  return response.trim();
}

function runClaude(prompt) {
  return new Promise((resolvePromise, reject) => {
    const args = ["-p", "--tools", "", "--output-format", "text"];
    if (claudeModel) {
      args.push("--model", claudeModel);
    }
    const child = execFile(
      claudeBin,
      args,
      {
        env: cleanEnv(),
        cwd: simulation,
        timeout: claudeTimeoutMs,
        maxBuffer: 64 * 1024 * 1024,
      },
      (error, stdout, stderr) => {
        if (error) {
          const detail = String(stderr || "").trim().slice(-2000);
          reject(new Error(
            `claude -p failed (${error.code ?? error.message})${detail ? `: ${detail}` : ""}`,
          ));
          return;
        }
        resolvePromise(stdout);
      },
    );
    child.stdin.on("error", () => {});
    child.stdin.end(prompt);
  });
}

async function buildPrompt(feedback) {
  return `${promptTemplate}

## Submission format

There is no submission tool in this session. Output ONLY the complete Java
compilation unit as your entire response: no prose, no Markdown fences, no
explanation, no summary. The response is validated structurally before
acceptance: it must contain the required package, imports, class, exactly one
@Test method per required method name, and none of the prohibited patterns.
If validation fails you will receive the validation error and the rejected
candidate and must output a corrected complete unit. At most three responses
are accepted per generation; never omit a manifest method to shorten output.

## Card metadata

${JSON.stringify(metadata, null, 2)}

## Card-specific guidance

${cardGuidance}

## Required scenarios

${JSON.stringify(manifest.required_scenarios, null, 2)}

## Pinned XMage card source

\`\`\`java
${cardSource}
\`\`\`

## Pinned XMage harness API data

These signatures are extracted from the exact pinned checkout. You cannot
inspect files or call tools other than submission. Use these signatures rather
than guessing. playerA/playerB are TestPlayer objects implementing Player, not
UUIDs. In particular attack/block have no PhaseStep argument, assertManaPool
takes Player and ManaType, and getPermanent takes card name before Player.

\`\`\`java
${harnessReference}
\`\`\`
${repairLog === undefined ? "" : `
## Repair request

The previous generated source and its bounded XMage build output follow.
Correct the source while preserving every required scenario.

\`\`\`java
${await readPreviousAdapter(output)}
\`\`\`

\`\`\`text
${repairLog.slice(-20000)}
\`\`\`
`}
${feedback === undefined ? "" : `
## Validation feedback

Your previous response was rejected by structural validation with this error:

\`\`\`text
${feedback.error}
\`\`\`

The rejected candidate follows. Output a corrected complete Java compilation
unit that fixes the error while preserving every required scenario.

\`\`\`java
${feedback.candidate}
\`\`\`
`}
`;
}

const submissions = createSubmissionValidator(metadata, manifest.required_scenarios);
let lastCandidate;
let lastError;
for (let attempt = 1; attempt <= 3; attempt++) {
  console.error(`Claude generation attempt ${attempt} started`);
  let raw;
  try {
    raw = await runClaude(await buildPrompt(
      lastCandidate === undefined
        ? undefined
        : { candidate: lastCandidate, error: lastError },
    ));
  } catch (error) {
    console.error(`Claude invocation failed on attempt ${attempt}: ${error.message}`);
    lastError = error.message;
    continue;
  }
  const candidate = extractJava(raw);
  const result = submissions.submit(candidate);
  if (result.accepted) {
    console.error(`Claude generation attempt ${attempt} accepted`);
    break;
  }
  console.error(`Claude submission rejected: ${result.validation_error}`);
  lastCandidate = candidate;
  lastError = result.validation_error;
}

const generatedSource = submissions.source;
if (!generatedSource) {
  throw new Error(`Claude did not submit a validated adapter${submissions.lastError ? `: ${submissions.lastError}` : ""}`);
}

validateGeneratedSource(generatedSource, metadata, manifest.required_scenarios);
const normalized = `${generatedSource.trim()}\n`;
await assertInputsUnchanged(simulation, cardSlug, generationFingerprint);
await writeFile(output, normalized);

const hash = createHash("sha256").update(normalized).digest("hex");
console.log(`generated=${output}`);
console.log(`sha256=${hash}`);
