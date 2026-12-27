// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  MAX_RESTARTS,
  MemoryKeepsChangingError,
  readPages,
} from "./memory-pages";

describe("the pages of a memory", () => {
  test("are read one after the other until the last one", async () => {
    const asked: (string | null)[] = [];

    const pages = await readPages(async (after) => {
      asked.push(after);
      return { next: after === null ? "b" : null, revision: 1 };
    });

    expect(asked).toEqual([null, "b"]);
    expect(pages).toHaveLength(2);
  });

  test("start again when the memory changed between two of them", async () => {
    let revision = 1;
    const asked: (string | null)[] = [];

    const pages = await readPages(async (after) => {
      asked.push(after);
      if (asked.length === 2) revision = 2;
      return { next: after === null ? "b" : null, revision };
    });

    expect(asked).toEqual([null, "b", null, "b"]);
    expect(pages.map((page) => page.revision)).toEqual([2, 2]);
  });

  test("give up when the memory changes at each try", async () => {
    let revision = 0;
    let firstPages = 0;

    const reading = readPages(async (after) => {
      if (after === null) firstPages += 1;
      revision += 1;
      return { next: "more", revision };
    });

    await expect(reading).rejects.toBeInstanceOf(MemoryKeepsChangingError);
    expect(firstPages).toBe(MAX_RESTARTS + 1);
  });
});
