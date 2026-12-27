// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  memoryMarkText,
  newsText,
  NO_MEMORY_NEWS,
  readScopeNews,
} from "./memory-scope";

describe("the news of a memory", () => {
  test("the memory line names new and waiting always, and changed when there is one (0101 US1/S1)", () => {
    expect(newsText({ new: 3, changed: 0, waiting: 0 })).toBe(
      "3 new, 0 waiting",
    );
    expect(newsText({ new: 0, changed: 2, waiting: 1 })).toBe(
      "0 new, 2 changed, 1 waiting",
    );
  });

  test("the mark names only what there is, and is gone without news (0101/FR-006)", () => {
    expect(memoryMarkText({ new: 0, changed: 0, waiting: 2 })).toBe(
      "memory: 2 waiting",
    );
    expect(memoryMarkText({ new: 3, changed: 1, waiting: 2 })).toBe(
      "memory: 3 new, 1 changed, 2 waiting",
    );
    expect(memoryMarkText(NO_MEMORY_NEWS)).toBeNull();
  });

  test("the answer becomes the news by scope, and a bad answer none", () => {
    const row = {
      scope: { kind: "team", id: "web" },
      new: 1,
      changed: 0,
      waiting: 0,
    };

    expect([...readScopeNews({ scopes: [row] })]).toEqual([
      ["team:web", { new: 1, changed: 0, waiting: 0 }],
    ]);
    expect(readScopeNews(null).size).toBe(0);
  });
});
