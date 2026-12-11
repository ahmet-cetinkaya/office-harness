// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const SOURCE_ROOT = resolve(import.meta.dir, "../..");
const NATIVE_SELECT = /<select[\s>]/;

function svelteFiles(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return svelteFiles(path);
    return entry.name.endsWith(".svelte") ? [path] : [];
  });
}

test("no view uses a system dropdown; choice fields are app-styled (0046/FR-001, SC-005)", () => {
  const withNativeSelect = svelteFiles(SOURCE_ROOT).filter((file) =>
    NATIVE_SELECT.test(readFileSync(file, "utf8")),
  );
  expect(withNativeSelect).toEqual([]);
});
