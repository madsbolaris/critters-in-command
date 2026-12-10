import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { approveAll, CopilotClient, defineTool } from "@github/copilot-sdk";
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

const submissions = createSubmissionValidator(metadata, manifest.required_scenarios);
const submitTool = defineTool("submit_xmage_test", {
  description: "Submit complete Java for validation. Correct rejected candidates using the returned error, at most three submissions and one accepted adapter.",
  parameters: {
    type: "object",
    properties: {
      java_source: {
        type: "string",
        description: "Complete Java compilation unit with no Markdown.",
      },
    },
    required: ["java_source"],
    additionalProperties: false,
  },
  handler: ({ java_source }) => {
    const result = submissions.submit(java_source);
    if (!result.accepted) {
      console.error(`Copilot submission rejected: ${result.validation_error}`);
    }
    return result;
  },
});

const prompt = `${promptTemplate}

## Submission validation feedback

Exactly one adapter may be ACCEPTED. The submission tool validates every
required header, method, test count, and prohibited mutation before acceptance.
If it returns accepted=false and retry_allowed=true, correct your candidate
using validation_error and resubmit within this same session. At most three
submissions are allowed; if retry_allowed=false, stop. Do not stop after a
rejection that permits repair, and never omit a manifest method to shorten output.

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
`;

const gitHubToken = process.env.COPILOT_GITHUB_TOKEN || process.env.GH_TOKEN;
const client = new CopilotClient({
  logLevel: "error",
  ...(gitHubToken
    ? { gitHubToken, useLoggedInUser: false }
    : { useLoggedInUser: true }),
});
try {
  await client.start();
  const session = await client.createSession({
    model: process.env.CIC_COPILOT_MODEL || "auto",
    tools: [submitTool],
    availableTools: ["submit_xmage_test"],
    onPermissionRequest: approveAll,
    systemMessage: {
      mode: "replace",
      content:
        "You are a deterministic test-code generator. Follow the user specification exactly. " +
        "You have no permission to edit files or run commands. Submit code only through the provided tool.",
    },
    workingDirectory: simulation,
  });
  try {
    let timeout;
    const idle = new Promise((resolveIdle, reject) => {
      session.on("session.idle", resolveIdle);
      session.on("session.error", (event) => reject(new Error(String(event.data?.message))));
      timeout = setTimeout(
        () => reject(new Error("Copilot generation timed out after 240 seconds")),
        240_000,
      );
    });
    console.error("Copilot generation started");
    try {
      await session.send({ prompt });
      await idle;
      console.error("Copilot generation completed");
    } finally {
      clearTimeout(timeout);
    }
  } finally {
    await session.disconnect();
  }
} finally {
  await client.stop();
}

const generatedSource = submissions.source;
if (!generatedSource) {
  throw new Error(`Copilot did not submit a validated adapter${submissions.lastError ? `: ${submissions.lastError}` : ""}`);
}

validateGeneratedSource(generatedSource, metadata, manifest.required_scenarios);
const normalized = `${generatedSource.trim()}\n`;
await assertInputsUnchanged(simulation, cardSlug, generationFingerprint);
await writeFile(output, normalized);

const hash = createHash("sha256").update(normalized).digest("hex");
console.log(`generated=${output}`);
console.log(`sha256=${hash}`);
