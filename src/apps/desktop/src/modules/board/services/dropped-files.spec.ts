// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, it, mock } from "bun:test";
import { droppedFileSources } from "./dropped-files";

const DROP = { drop_number: 7, names: ["a.txt", "b"] };

describe("droppedFileSources", () => {
  it("reads each file by its drop and place, and only when asked", async () => {
    const read = mock(async () => new TextEncoder().encode("hello").buffer);

    const [first] = await droppedFileSources(async () => DROP, read);
    expect(read).not.toHaveBeenCalled();
    const file = await first();

    expect(read).toHaveBeenCalledWith(7, 0);
    expect(file.name).toBe("a.txt");
    expect(await file.text()).toBe("hello");
  });

  it("names the file that the core did not read", async () => {
    const sources = await droppedFileSources(
      async () => DROP,
      () =>
        Promise.reject({
          code: "dropped_file_failed",
          message: "it is not a regular file",
        }),
    );

    await expect(sources[1]()).rejects.toThrow("b: it is not a regular file");
  });

  it("has no file where the core has no such request", async () => {
    const sources = await droppedFileSources(() =>
      Promise.reject(new Error("command dropped_files not found")),
    );

    expect(sources).toEqual([]);
  });
});
