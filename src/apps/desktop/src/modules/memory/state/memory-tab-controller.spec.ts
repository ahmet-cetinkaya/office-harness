// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import type { MemoryEntry } from "../models/memory-entry";
import { INITIAL_CHECKS } from "../models/memory-checks";
import { memoryItem } from "../models/memory-fixture";
import type { ItemMark, MemoryItem, MemoryList } from "../models/memory-item";
import type { MemoryScope } from "../models/memory-scope";
import type { MemoryService } from "../services/memory-service";
import {
  createMemoryTabController,
  type MemoryTabSnapshot,
} from "./memory-tab-controller";

const TEAM: MemoryScope = { kind: "team", id: "web" };

const item = (id: string, changedAt: number, marks: ItemMark[]): MemoryItem =>
  memoryItem(id, { changed_at: changedAt, marks });

function listOf(items: MemoryItem[], newestChange: number): MemoryList {
  return {
    items,
    newest_change: newestChange,
    checks: INITIAL_CHECKS,
    review: null,
    counts: {
      active: items.length,
      waiting: 0,
      needs_look: 0,
      archived: 0,
      rejected: 0,
    },
  };
}

function open(
  answers: (MemoryList | Error)[],
  requests: Partial<MemoryService> = {},
) {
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
    ...requests,
  } as unknown as MemoryService;
  let isClosed = false;
  const list = createMemoryTabController(service, TEAM, () => {
    isClosed = true;
  });
  let shown: MemoryTabSnapshot | undefined;
  list.subscribe((next) => (shown = next));
  list.setOnScreen(true);
  return {
    list,
    seen,
    snapshot: () => shown as MemoryTabSnapshot,
    isClosed: () => isClosed,
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("memory tab controller", () => {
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

  test("a list that something hides counts as seen once it shows again (0119/FR-007)", async () => {
    const { list, seen } = open([listOf([], 7), listOf([], 9)]);
    await list.load();
    list.setOnScreen(false);

    await list.load();
    expect(seen).toEqual([7]);

    list.setOnScreen(true);
    expect(seen).toEqual([7, 9]);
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

  test("counts the entries of agents that came since the last reading", async () => {
    const { list, snapshot } = open([
      listOf([item("one", 1, [])], 1),
      listOf(
        [
          item("one", 1, []),
          item("two", 2, ["new"]),
          memoryItem("own", {
            author: { kind: "person", id: null, name: "Ahmet" },
          }),
        ],
        2,
      ),
    ]);
    await list.load();
    expect(snapshot().arrival.count).toBe(0);

    await list.load();

    expect(snapshot().arrival.count).toBe(1);
  });

  test("a refused save names the field, and a conflict reads the entry again", async () => {
    const versions = [1, 2];
    const refusals = [
      new CoreRequestError("invalid", "invalid", [
        { field: "title", rule: "max_length", message: "the title is long" },
      ]),
      new CoreRequestError("conflict", "the entry changed"),
    ];
    const { list, snapshot } = open([], {
      entry: async () => ({ version: versions.shift() }) as MemoryEntry,
      save: async () => {
        throw refusals.shift();
      },
    });
    await list.openEntry("one");
    const target = { entry_id: "one", version: 1 };
    const content = {
      title: "t",
      text: "x",
      kind: "fact",
      source: null,
    } as const;

    expect(await list.edit(target, content)).toEqual({
      kind: "refused",
      field: "title",
      message: "the title is long",
      isOutdated: false,
    });
    expect(snapshot().open?.entry?.version).toBe(1);
    expect(await list.edit(target, content)).toMatchObject({
      isOutdated: true,
    });
    expect(snapshot().open?.entry?.version).toBe(2);
  });

  test("an entry that was deleted elsewhere shows as gone", async () => {
    const { list, snapshot } = open([], {
      entry: async () => {
        throw new CoreRequestError("not_found", "no such entry");
      },
    });

    await list.openEntry("one");

    expect(snapshot().open).toMatchObject({ phase: "gone", failure: null });
  });

  test("a list that shows stays when a later reading fails", async () => {
    const { list, snapshot } = open([
      listOf([item("one", 1, [])], 1),
      new Error("the office is busy"),
    ]);
    await list.load();

    await list.load();

    expect(snapshot()).toMatchObject({
      phase: "ready",
      failure: "the office is busy",
    });
    expect(snapshot().items).toHaveLength(1);
  });
});

describe("the checks and reviews", () => {
  test("a list brings the checks and the open review", async () => {
    const review = {
      review_id: "r",
      agent_id: "bo",
      agent_name: "Bo",
      started_at: 5,
    };
    const checks = { ...INITIAL_CHECKS, daily_check: false };
    const tab = open([{ ...listOf([], 0), checks, review }]);
    await tab.list.load();
    expect(tab.snapshot().checks).toEqual(checks);
    expect(tab.snapshot().review).toEqual(review);
  });

  test("a refused start names the reason of the office", async () => {
    const tab = open([], {
      startReview: async () => {
        throw new CoreRequestError("conflict", "a review is open");
      },
    });
    expect(await tab.list.startReview("bo")).toMatchObject({
      kind: "refused",
      message: "a review is open",
    });
  });

  test("agents that cannot be read are a failure, not an empty list", async () => {
    const tab = open([], {
      reviewAgents: async () => {
        throw new CoreRequestError("internal", "the disk is full");
      },
    });
    expect(await tab.list.reviewAgents()).toEqual({
      kind: "failed",
      message: "the disk is full",
    });
  });
});
