import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { promisify } from "node:util";

const execute = promisify(execFile);
const methods = new Set([
  "addCard", "addTarget", "setLife", "setChoice", "setStopAt", "execute", "activateAbility",
  "castSpell", "playLand", "attack", "block", "waitStackResolved", "runCode",
  "checkPlayableAbility", "checkLife", "checkPT", "checkManaPool", "assertManaPool", "assertLife",
  "assertPowerToughness", "assertAbility", "assertAbilities", "assertTappedCount",
  "assertPermanentCount", "assertGraveyardCount", "assertHandCount", "assertExileCount",
  "assertLibraryCount", "getPermanent", "setStrictChooseMode", "checkLibraryCount",
  "checkHandCount", "checkPermanentCount", "checkGraveyardCount",
  "skipInitShuffling", "createNewPlayer", "assertCounterCount",
  "getCommandCards", "removeAllCardsFromLibrary", "assertCommandZoneCount",
  "concede", "checkPlayerInGame", "checkPermanentTapped",
]);

export function extractHarnessSignatures(source) {
  return extractSignatures(source, methods, false);
}

const ruleMethods = new Set([
  "getId", "getOwnerId", "getControllerId", "getName", "getSubtype", "getSuperType",
  "getCardType", "getZoneChangeCounter", "getZone", "getCommandersIds", "addCommanderId",
  "getPlaysCount", "getPlayerCount", "getWatcher", "getState", "getPlayer", "getCard",
  "getLastKnownInformation", "getPermanent", "getLibrary", "getGraveyard", "getCards", "contains", "count",
  "moveCards", "isTapped", "getLife", "getStack",
  "isToken", "hasSummoningSickness", "wasControlledFromStartOfControllerTurn",
  "isArtifact", "isCreature", "isLand",
  "getOpponents",
  "run",
]);

export function extractRuleSignatures(source) {
  return extractSignatures(source, ruleMethods, true);
}

function extractSignatures(source, selectedMethods, includeInterfaceDeclarations) {
  const signatures = [];
  const pattern = includeInterfaceDeclarations
    ? /^\s*(?!private\b|return\b|throw\b)(?:(?:public|protected|default|static|final|synchronized)\s+)*[A-Za-z_][\w.<>, ?[\]]*\s+(\w+)\s*\([^;{}]*\)\s*(?:throws\s+[^{;]+)?[;{]/gm
    : /\b(?:public|protected)\s+(?:(?:static|final|synchronized)\s+)*[\w.<>, ?[\]]+\s+(\w+)\s*\([^;{}]*\)\s*(?:throws\s+[^{;]+)?[;{]/g;
  const declarations = source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
  for (const match of declarations.matchAll(pattern)) {
    if (selectedMethods.has(match[1])) {
      signatures.push(match[0].trim().replace(/\s+/g, " ").replace(/\s*[;{]$/, ";"));
    }
  }
  return [...new Set(signatures)].join("\n");
}

export async function loadHarnessReference(checkout, commit, baseClass) {
  const { stdout: actual } = await execute("git", ["-C", checkout, "rev-parse", "HEAD"]);
  if (actual.trim() !== commit) {
    throw new Error(`expected XMage ${commit}, found ${actual.trim()}`);
  }
  const base = "Mage.Tests/src/test/java/org/mage/test/serverside/base";
  const rules = "Mage/src/main/java/mage";
  const ruleFiles = [
    "MageObject.java", "cards/Card.java", "cards/Cards.java", "game/Ownerable.java",
    "game/Game.java", "game/GameState.java", "game/permanent/Permanent.java",
    "players/Player.java", "players/Library.java",
    "watchers/common/CommanderPlaysCountWatcher.java",
  ];
  const { stdout: status } = await execute("git", [
    "-C", checkout, "status", "--porcelain", "--untracked-files=all", "--",
    base, "Mage.Tests/src/test/java/org/mage/test/player",
    ...ruleFiles.map((file) => `${rules}/${file}`),
  ]);
  if (status.trim()) {
    throw new Error("pinned XMage harness or selected rule APIs contain modified or untracked files");
  }
  const sources = await Promise.all([
    readFile(resolve(checkout, base, "impl/CardTestPlayerAPIImpl.java"), "utf8"),
    readFile(resolve(checkout, base, "MageTestPlayerBase.java"), "utf8"),
    readFile(resolve(checkout, base, `${baseClass}.java`), "utf8"),
  ]);
  const signatures = extractHarnessSignatures(sources.join("\n"));
  if (!signatures.includes("assertManaPool(") || !signatures.includes("castSpell(")) {
    throw new Error("pinned XMage harness is missing required API signatures");
  }
  const ruleReferences = await Promise.all(ruleFiles.map(async (file) => {
    const source = await readFile(resolve(checkout, rules, file), "utf8");
    return `// ${file}\n${extractRuleSignatures(source)}`;
  }));
  const callback = await readFile(resolve(checkout, base, "CardTestCodePayload.java"), "utf8");
  const callbackSignatures = extractRuleSignatures(callback);
  if (!callbackSignatures.includes("void run(String info, Player player, Game game);")) {
    throw new Error("pinned XMage runCode callback is missing its required signature");
  }
  return `${signatures}\n\n// org.mage.test.serverside.base.CardTestCodePayload\n${callbackSignatures}\n\n${ruleReferences.join("\n\n")}`;
}
