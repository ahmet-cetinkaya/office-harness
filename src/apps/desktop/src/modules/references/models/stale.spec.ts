// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Reference } from "./reference";
import {
  staleIdsOf,
  staleQuestion,
  type FileSnapshot,
  type StaleSources,
} from "./stale";

const COMMIT = "c".repeat(40);
const MOVED_COMMIT = "d".repeat(40);

function reference(id: string, overrides: Partial<Reference> = {}): Reference {
  return {
    id,
    agentId: "a-1",
    path: `src/${id}.ts`,
    side: "new",
    source: "file",
    first: 2,
    last: 3,
    text: ["two", "three"],
    commit: null,
    isSecret: false,
    note: "",
    ...overrides,
  };
}

function textFile(...lines: string[]): FileSnapshot {
  return { state: "text", lines };
}

const UNCHANGED = textFile("one", "two", "three", "four");

interface Reads {
  files: string[];
  heads: number;
  mergeBases: number;
}

function sourcesOf(
  files: Record<string, FileSnapshot>,
  head: string | null = COMMIT,
  mergeBase: string | null = COMMIT,
): { sources: StaleSources; reads: Reads } {
  const reads: Reads = { files: [], heads: 0, mergeBases: 0 };
  const sources: StaleSources = {
    readFile: async (path) => {
      reads.files.push(path);
      return files[path] ?? { state: "gone" };
    },
    readHead: async () => {
      reads.heads += 1;
      return head;
    },
    readMergeBase: async () => {
      reads.mergeBases += 1;
      return mergeBase;
    },
  };
  return { sources, reads };
}

async function staleOf(taken: Reference, now: FileSnapshot): Promise<boolean> {
  const { sources } = sourcesOf({ [taken.path]: now });
  return (await staleIdsOf([taken], sources)).has(taken.id);
}

describe("the check of a new-side reference", () => {
  test("an unchanged file is not stale", async () => {
    expect(await staleOf(reference("a"), UNCHANGED)).toBe(false);
  });

  test("a changed line is stale", async () => {
    const changed = textFile("one", "two", "THREE", "four");
    expect(await staleOf(reference("a"), changed)).toBe(true);
  });

  test("a change outside the lines is not stale", async () => {
    const elsewhere = textFile("ONE", "two", "three", "FOUR");
    expect(await staleOf(reference("a"), elsewhere)).toBe(false);
  });

  test("a deleted file is stale", async () => {
    expect(await staleOf(reference("a"), { state: "gone" })).toBe(true);
  });

  test("a shortened file is stale", async () => {
    expect(await staleOf(reference("a"), textFile("one", "two"))).toBe(true);
  });

  test("a file that is binary now is stale", async () => {
    expect(await staleOf(reference("a"), { state: "binary" })).toBe(true);
  });

  test("a file that is too large now is stale", async () => {
    expect(await staleOf(reference("a"), { state: "too_large" })).toBe(true);
  });

  test("a diff reference that skipped lines between hunks is not stale", async () => {
    const spanning = reference("a", {
      first: 1,
      last: 4,
      text: ["one", "four"],
    });
    expect(await staleOf(spanning, UNCHANGED)).toBe(false);
  });

  test("a file that looks like a secret now is stale", async () => {
    expect(await staleOf(reference("a"), { state: "secret" })).toBe(true);
  });

  test("a secret file that is still secret is not stale", async () => {
    const taken = reference("a", { isSecret: true });
    expect(await staleOf(taken, { state: "secret" })).toBe(false);
  });

  test("a secret file that is gone is stale", async () => {
    const taken = reference("a", { isSecret: true });
    expect(await staleOf(taken, { state: "gone" })).toBe(true);
  });
});

describe("the check of an old-side reference", () => {
  const sinceLastCommit = reference("a", {
    side: "old",
    source: "since_last_commit",
    commit: COMMIT,
  });
  const againstBase = reference("b", {
    side: "old",
    source: "against_base",
    commit: COMMIT,
  });

  test("a moved last commit marks Since last commit and not Against base", async () => {
    const { sources } = sourcesOf({}, MOVED_COMMIT, COMMIT);
    const stale = await staleIdsOf([sinceLastCommit, againstBase], sources);
    expect([...stale]).toEqual(["a"]);
  });

  test("a moved merge base marks Against base and not Since last commit", async () => {
    const { sources } = sourcesOf({}, COMMIT, MOVED_COMMIT);
    const stale = await staleIdsOf([sinceLastCommit, againstBase], sources);
    expect([...stale]).toEqual(["b"]);
  });

  test("the same commits mark nothing", async () => {
    const { sources } = sourcesOf({});
    expect(
      (await staleIdsOf([sinceLastCommit, againstBase], sources)).size,
    ).toBe(0);
  });

  test("a repository that has no commit now marks Since last commit", async () => {
    const { sources } = sourcesOf({}, null);
    expect((await staleIdsOf([sinceLastCommit], sources)).has("a")).toBe(true);
  });

  test("an old-side reference reads no file", async () => {
    const { sources, reads } = sourcesOf({});
    await staleIdsOf([sinceLastCommit, againstBase], sources);
    expect(reads.files).toEqual([]);
  });
});

describe("one pass", () => {
  test("reads each path once, however many references hold it", async () => {
    const { sources, reads } = sourcesOf({ "src/a.ts": UNCHANGED });
    const both = [
      reference("a", { path: "src/a.ts" }),
      reference("b", { path: "src/a.ts", first: 1, last: 1, text: ["one"] }),
    ];
    await staleIdsOf(both, sources);
    expect(reads.files).toEqual(["src/a.ts"]);
  });

  test("reads each commit source once and only when a reference needs it", async () => {
    const { sources, reads } = sourcesOf({});
    const old = (id: string) =>
      reference(id, {
        side: "old",
        source: "since_last_commit",
        commit: COMMIT,
      });
    await staleIdsOf([old("a"), old("b")], sources);
    expect(reads).toEqual({ files: [], heads: 1, mergeBases: 0 });
  });

  test("a read that fails marks nothing", async () => {
    const failing: StaleSources = {
      readFile: () => Promise.reject(new Error("down")),
      readHead: () => Promise.reject(new Error("down")),
      readMergeBase: () => Promise.reject(new Error("down")),
    };
    const old = reference("b", {
      side: "old",
      source: "against_base",
      commit: COMMIT,
    });
    expect((await staleIdsOf([reference("a"), old], failing)).size).toBe(0);
  });
});

describe("the question at Send", () => {
  test("is singular for one reference", () => {
    expect(staleQuestion(1).body).toBe(
      "1 reference changed since you took it. Send anyway?",
    );
  });

  test("is plural for two or more", () => {
    expect(staleQuestion(3).body).toBe(
      "3 references changed since you took them. Send anyway?",
    );
  });
});
