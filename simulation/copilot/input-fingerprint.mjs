import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

export async function fingerprintCardInputs(simulation, slug, includeAdapter = false) {
  const card = `references/xmage/cards/${slug}`;
  const metadataPath = `${card}/card.json`;
  const metadataBytes = await readFile(resolve(simulation, metadataPath));
  const metadata = JSON.parse(metadataBytes);
  const paths = [
    "copilot/prompt.md",
    `${card}/adapter-guidance.md`,
    `${card}/source.java`,
    `${card}/scenarios.json`,
  ];
  if (includeAdapter) {
    if (typeof metadata.adapter_class !== "string" || !metadata.adapter_class) {
      throw new Error("card metadata requires an adapter_class");
    }
    paths.push(`xmage-adapter/src/${metadata.adapter_class}.java`);
  }
  const records = [
    [metadataPath, metadataBytes],
    ...await Promise.all(paths.map(async (path) => [
      path, await readFile(resolve(simulation, path)),
    ])),
  ];
  const hash = createHash("sha256");
  for (const [path, bytes] of records) {
    hash.update(JSON.stringify([path, bytes.length]));
    hash.update(bytes);
  }
  return hash.digest("hex");
}

export async function assertInputsUnchanged(simulation, slug, expected, includeAdapter = false) {
  const actual = await fingerprintCardInputs(simulation, slug, includeAdapter);
  if (actual !== expected) {
    throw new Error(`verification inputs changed for ${slug}; discard this result and retry with stable inputs`);
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  const [simulation, slug] = process.argv.slice(2);
  if (!simulation || !slug) {
    throw new Error("usage: input-fingerprint.mjs simulation-dir card-slug [--adapter] [--expected hash]");
  }
  const includeAdapter = process.argv.includes("--adapter");
  const expectedIndex = process.argv.indexOf("--expected");
  if (expectedIndex !== -1) {
    const expected = process.argv[expectedIndex + 1];
    if (!expected || !/^[a-f0-9]{64}$/.test(expected)) {
      throw new Error("--expected requires a SHA-256 fingerprint");
    }
    await assertInputsUnchanged(simulation, slug, expected, includeAdapter);
  } else {
    console.log(await fingerprintCardInputs(simulation, slug, includeAdapter));
  }
}
