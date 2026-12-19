// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

/** Every use of the shared message: its lead is the fixed name of a report (0072/FR-005). */
const USE = /<FailureMessage\b([^>]*?)\/>/gs;
const LEAD = /\blead=(?:"([^"{}]*)"|\{([^{}]*)\})/s;
/** The leads that are a constant or a field that the app owns, never inserted text. */
const OWNED_LEAD =
  /^(?:[A-Z][A-Z0-9_]*|office\.notice\.lead|hint\.lead|failureLead)$/;

function svelteFiles(folder: string): string[] {
  return readdirSync(folder).flatMap((entry) => {
    const path = join(folder, entry);
    if (statSync(path).isDirectory()) return svelteFiles(path);
    return path.endsWith(".svelte") ? [path] : [];
  });
}

describe("every failure message has a fixed name (0072/SC-002)", () => {
  const sourceFolder = join(import.meta.dir, "..", "..");
  const uses = svelteFiles(sourceFolder).flatMap((path) =>
    [...readFileSync(path, "utf8").matchAll(USE)].map((use) => ({
      path,
      attributes: use[1] ?? "",
    })),
  );

  test("the scan finds the uses", () => {
    expect(uses.length).toBeGreaterThan(50);
  });

  test("a lead is a literal text or a constant, never a template with a value", () => {
    const unnamed = uses
      .filter(({ attributes }) => {
        const lead = LEAD.exec(attributes);
        if (lead === null) return true;
        return lead[2] !== undefined && !OWNED_LEAD.test(lead[2].trim());
      })
      .map(({ path }) => path);
    expect(unnamed).toEqual([]);
  });
});
