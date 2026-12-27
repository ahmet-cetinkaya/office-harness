// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { ItemMark, MemoryItem, MemoryList } from "../models/memory-item";
import type { MemoryScope } from "../models/memory-scope";
import type { MemoryService } from "../services/memory-service";
import {
  createMemoryListController,
  type MemoryListSnapshot,
} from "./memory-list-controller";

const TEAM: MemoryScope = { kind: "team", id: "web" };

function item(id: string, changedAt: number, marks: ItemMark[]): MemoryItem {
  return {
    item_id: id,
    entry_id: id,
    proposal_id: null,
    item_kind: "entry",
    title: id,
    text: "text",
    kind: "fact",
    source: null,
    state: "active",
    version: 1,
    author: { kind: "agent", id: "a", name: "Ada" },
    changed_at: changedAt,
    reason: null,
    base_version: null,
    marks,
    flags: [],
  };
}

function listOf(items: MemoryItem[], newestChange: number): MemoryList {
  return {
    items,
    newest_change: newestChange,
    counts: {
      active: items.length,
      waiting: 0,
      needs_look: 0,
      archived: 0,
      rejected: 0,
    },
  };
}

function open(answers: (MemoryList | Error)[]) {
  const seen: number[] = [];
  const service = {
    list: async () => {
      const answer = answers.shift();
      if (answer === undefined) throw new Error("no answer left");
      if (answer instanceof Error) throw answer;
      return answer;
    },
    markSeen: async (_scope: MemoryScope, change: number) => {
      seen.push(change);
    },
  } as unknown as MemoryService;
  let isClosed = false;
  const list = createMemoryListController(service, TEAM, () => {
    isClosed = true;
  });
  let shown: MemoryListSnapshot | undefined;
  list.subscribe((next) => (shown = next));
  return {
    list,
    seen,
    snapshot: () => shown as MemoryListSnapshot,
    isClosed: () => isClosed,
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("memory list controller", () => {
  test("shows the newest change first and marks what it read as seen", async () => {
    const { list, seen, snapshot } = open([
      listOf([item("old", 1, []), item("young", 9, ["new"])], 7),
    ]);

    await list.load();

    expect(snapshot().items.map((shown) => shown.item_id)).toEqual([
      "young",
      "old",
    ]);
    expect(seen).toEqual([7]);
  });

  test("a new entry keeps its mark while the tab is open (0101/FR-006)", async () => {
    const { list, seen, snapshot } = open([
      listOf([item("one", 1, ["new"])], 7),
      listOf([item("one", 1, ["pinned"])], 7),
    ]);
    await list.load();

    list.handleEvent({ type: "memory.changed", scope: TEAM });
    await settle();

    expect(snapshot().items[0].marks).toEqual(["new", "pinned"]);
    expect(seen).toEqual([7]);
  });

  test("a change of another scope reads nothing", async () => {
    const { list, snapshot } = open([listOf([], 0)]);
    await list.load();

    list.handleEvent({
      type: "memory.changed",
      scope: { kind: "project", id: "web" },
    });
    await settle();

    expect(snapshot().phase).toBe("ready");
  });

  test("a failed reading shows its reason and marks nothing as seen", async () => {
    const { list, seen, snapshot } = open([new Error("the office is gone")]);

    await list.load();

    expect(snapshot()).toMatchObject({
      phase: "failed",
      failure: "the office is gone",
    });
    expect(seen).toEqual([]);
  });

  test("a tab that closed before the answer marks nothing as seen", async () => {
    const { list, seen, isClosed } = open([listOf([], 3)]);
    const loading = list.load();

    list.close();
    await loading;

    expect(isClosed()).toBe(true);
    expect(seen).toEqual([]);
  });
});
