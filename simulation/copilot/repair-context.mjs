import { readFile } from "node:fs/promises";

export async function readPreviousAdapter(path) {
  try {
    return await readFile(path, "utf8");
  } catch (error) {
    if (error.code === "ENOENT") {
      return "No validated previous adapter exists. Generate the complete source using the reported generation error.";
    }
    throw error;
  }
}
