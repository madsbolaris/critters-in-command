export class GeneratedSourceValidationError extends Error {}

export function validateGeneratedSource(source, metadata, requiredScenarios) {
  const base = metadata.xmage_test_base_class || "CardTestPlayerBase";
  const requiredFragments = [
    `package ${metadata.xmage_test_package};`,
    `import org.mage.test.serverside.base.${base};`,
    `class ${metadata.adapter_class} extends ${base}`,
    metadata.name,
  ];
  for (const fragment of requiredFragments) {
    if (!source.includes(fragment)) {
      throw new GeneratedSourceValidationError(`generated source is missing ${JSON.stringify(fragment)}`);
    }
  }
  for (const scenario of requiredScenarios) {
    if (!source.includes(`void ${scenario.method}(`)) {
      throw new GeneratedSourceValidationError(`generated source is missing method ${scenario.method}`);
    }
  }
  const testCount = (source.match(/@Test\b/g) || []).length;
  if (testCount !== requiredScenarios.length) {
    throw new GeneratedSourceValidationError(`expected ${requiredScenarios.length} @Test methods, found ${testCount}`);
  }
  for (const fragment of [
    "getStack().add", ".resolve()", "setTapped", ".tap(", ".drawCards(", ".addMana(",
    ".addCounter(", ".addAbility(", "moveToZone", "System.out", "java.io.", "java.nio.file",
  ]) {
    if (source.includes(fragment)) {
      throw new GeneratedSourceValidationError(`generated source contains prohibited pattern ${fragment}`);
    }
  }
}

export function createSubmissionValidator(metadata, requiredScenarios) {
  let source;
  let attempts = 0;
  let lastError;
  return {
    get source() { return source; },
    get attempts() { return attempts; },
    get lastError() { return lastError; },
    submit(candidate) {
      if (source !== undefined) {
        throw new Error("submit_xmage_test may accept only one adapter");
      }
      if (attempts >= 3) {
        return {
          accepted: false,
          retry_allowed: false,
          validation_error: "three submissions rejected; stop this session",
        };
      }
      attempts++;
      try {
        validateGeneratedSource(candidate, metadata, requiredScenarios);
      } catch (error) {
        if (!(error instanceof GeneratedSourceValidationError)) {
          throw error;
        }
        lastError = error.message;
        return {
          accepted: false,
          retry_allowed: attempts < 3,
          validation_error: lastError,
        };
      }
      source = candidate;
      return { accepted: true };
    },
  };
}
