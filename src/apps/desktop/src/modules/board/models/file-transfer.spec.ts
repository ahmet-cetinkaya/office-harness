// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { isWithoutItsFiles } from "./file-transfer";

const transfer = (types: string[], fileCount = 0) => ({
  types,
  files: { length: fileCount },
});

describe("isWithoutItsFiles", () => {
  test("files that are named and not handed over", () => {
    expect(isWithoutItsFiles(transfer(["Files"]))).toBe(true);
    expect(
      isWithoutItsFiles(transfer(["text/uri-list", "text/plain", "Files"])),
    ).toBe(true);
  });

  test("files that came are not missing", () => {
    expect(isWithoutItsFiles(transfer(["Files"], 1))).toBe(false);
  });

  test("a card, a text, and a picture of the page name no files from outside", () => {
    expect(isWithoutItsFiles(transfer(["text/plain"]))).toBe(false);
    expect(
      isWithoutItsFiles(transfer(["text/uri-list", "text/html", "Files"])),
    ).toBe(false);
    expect(isWithoutItsFiles(null)).toBe(false);
  });
});
