// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { createLinkOpener } from "./link-opener";

const REFUSAL = "the address was not opened: only web and mail addresses open";
const BOARD_MODULE = join(import.meta.dir, "..");

function sourceFiles(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return /\.(ts|svelte)$/.test(entry.name) && !entry.name.endsWith(".spec.ts")
      ? [path]
      : [];
  });
}

describe("link opener", () => {
  test("passes the address to the core and reports it opened", async () => {
    const asked: string[] = [];
    const openLink = createLinkOpener(async (address) => {
      asked.push(address);
    });

    expect(await openLink("https://example.com")).toEqual({ opened: true });
    expect(asked).toEqual(["https://example.com"]);
  });

  test("returns the refusal text of the core", async () => {
    const openLink = createLinkOpener(() =>
      Promise.reject({ code: "link_open_failed", message: REFUSAL }),
    );

    expect(await openLink("file:///etc/passwd")).toEqual({
      opened: false,
      message: REFUSAL,
    });
  });
});

// The webview of the main window has no new-window handler, so the board
// module must never ask for a new window or a link target (0090/D7).
describe("board module source", () => {
  test("holds no window.open and no target attribute", () => {
    const files = sourceFiles(BOARD_MODULE);
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      const text = readFileSync(file, "utf8");
      expect(text, file).not.toMatch(/window\.open\b/);
      expect(text, file).not.toMatch(/\starget=["'{]/);
    }
  });
});
