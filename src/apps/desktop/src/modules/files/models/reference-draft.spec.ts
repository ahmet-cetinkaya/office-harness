// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { parseDiff } from "./file-view";
import { diffDrafts, fileDrafts, type DraftOrigin } from "./reference-draft";

const FILE_ORIGIN: DraftOrigin = {
  path: "src/app.ts",
  source: "file",
  commit: null,
  isSecret: false,
};

describe("fileDrafts", () => {
  test("takes the lines of the range from the shown lines", () => {
    const drafts = fileDrafts(
      FILE_ORIGIN,
      ["a", "b", "c", "d"],
      [{ side: "new", firstLine: 2, lastLine: 3 }],
    );
    expect(drafts).toEqual([
      { ...FILE_ORIGIN, side: "new", first: 2, last: 3, text: ["b", "c"] },
    ]);
  });
});

describe("diffDrafts", () => {
  const lines = parseDiff(
    ["@@ -1,3 +1,3 @@", " keep", "-old", "+new", " tail"].join("\n"),
  );
  const commit = "c".repeat(40);
  const origin: DraftOrigin = {
    path: "a.ts",
    source: "against_base",
    commit,
    isSecret: false,
  };

  test("takes the new side without the removed line", () => {
    const [draft] = diffDrafts(origin, lines, [
      { side: "new", firstLine: 1, lastLine: 3 },
    ]);
    expect(draft?.text).toEqual(["keep", "new", "tail"]);
  });

  test("takes the old side without the added line and keeps the commit", () => {
    const [draft] = diffDrafts(origin, lines, [
      { side: "old", firstLine: 2, lastLine: 2 },
    ]);
    expect(draft?.text).toEqual(["old"]);
    expect(draft?.commit).toBe(commit);
    expect(draft?.source).toBe("against_base");
  });
});
