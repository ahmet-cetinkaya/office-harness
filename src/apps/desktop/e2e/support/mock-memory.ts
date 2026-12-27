// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Page } from "@playwright/test";
import type { MemoryItem } from "../../src/modules/memory/models/memory-item";
import type { MemoryScope } from "../../src/modules/memory/models/memory-scope";

/** One item of a memory; what is left out gets a plain value. */
export type MemoryItemSeed = Pick<MemoryItem, "item_id" | "title"> &
  Partial<MemoryItem>;

export interface MemorySeed {
  scope: MemoryScope;
  items: MemoryItemSeed[];
}

export interface MemoryMockOptions {
  memories: MemorySeed[];
  /** How many items one page of the list holds. */
  pageSize?: number;
  /** The next readings of a list fail with this text. */
  listFailure?: string;
}

/** The faked memory of 0100 and 0101, one state for all windows of a test. */
export interface MemoryMock {
  /** Answers a `memory.*` request. */
  answer(kind: string, fields: Record<string, unknown>): unknown;
  /** An agent adds an entry, and its event is sent to every window. */
  addAsAgent(scope: MemoryScope, seed: MemoryItemSeed): void;
  /** From now on a list is read without a failure. */
  repairList(): void;
}

declare global {
  interface Window {
    __mockMemory?: MemoryMock;
  }
}

/** Installs the memory before `installMockCore`, which passes the requests on. */
export async function installMockMemory(
  page: Page,
  options: MemoryMockOptions,
): Promise<void> {
  await page.addInitScript((mock: MemoryMockOptions) => {
    interface Memory {
      scope: MemoryScope;
      items: MemoryItem[];
      newestChange: number;
      revision: number;
    }
    const DEFAULT_PAGE_SIZE = 100;
    const pageSize = mock.pageSize ?? DEFAULT_PAGE_SIZE;
    let listFailure = mock.listFailure ?? null;
    let clock = 1_800_000_000_000;

    const itemOf = (seed: MemoryItemSeed): MemoryItem => ({
      entry_id: seed.item_id,
      proposal_id: null,
      item_kind: "entry",
      text: `Text of ${seed.title}`,
      kind: "fact",
      source: null,
      state: "active",
      version: 1,
      author: { kind: "agent", id: "agent-lead", name: "Bo" },
      changed_at: (clock += 1),
      reason: null,
      base_version: null,
      marks: [],
      flags: [],
      ...seed,
    });
    const keyOf = (scope: MemoryScope) => `${scope.kind}:${scope.id}`;
    const memories = new Map<string, Memory>(
      mock.memories.map(({ scope, items }) => [
        keyOf(scope),
        { scope, items: items.map(itemOf), newestChange: 1, revision: 1 },
      ]),
    );
    const memoryOf = (scope: MemoryScope): Memory => {
      const key = keyOf(scope);
      const known = memories.get(key);
      if (known !== undefined) return known;
      const empty = { scope, items: [], newestChange: 0, revision: 0 };
      memories.set(key, empty);
      return empty;
    };
    const countOf = (memory: Memory, mark: string) =>
      memory.items.filter((item) => item.marks.some((known) => known === mark))
        .length;
    const newsOf = (memory: Memory) => ({
      scope: memory.scope,
      new: countOf(memory, "new"),
      changed: countOf(memory, "changed"),
      waiting: countOf(memory, "waiting"),
    });
    const tellThisWindow = (memory: Memory) =>
      window.__mockCore.pushEvent({
        type: "memory.changed",
        ...newsOf(memory),
        newest_change: memory.newestChange,
      });

    // The office is one: a change in one window reaches the others.
    const otherWindows = new BroadcastChannel("mock-core-memory");
    otherWindows.onmessage = (message) => {
      const memory = message.data as Memory;
      memories.set(keyOf(memory.scope), memory);
      tellThisWindow(memory);
    };
    const keepChange = (memory: Memory) => {
      memory.revision += 1;
      otherWindows.postMessage(memory);
      tellThisWindow(memory);
    };

    const stateCount = (memory: Memory, state: string) =>
      memory.items.filter((item) => item.state === state).length;
    const listPage = (memory: Memory, after: string | null) => {
      const items = [...memory.items].sort((first, second) =>
        first.item_id < second.item_id ? -1 : 1,
      );
      const start = items.findIndex(
        (item) => after !== null && item.item_id > after,
      );
      const page = items.slice(after === null ? 0 : start).slice(0, pageSize);
      const last = page.at(-1)?.item_id ?? null;
      return {
        items: structuredClone(page),
        next: last === null || last === items.at(-1)?.item_id ? null : last,
        revision: memory.revision,
        newest_change: memory.newestChange,
        counts: {
          active: stateCount(memory, "active"),
          waiting: countOf(memory, "waiting"),
          needs_look: countOf(memory, "needs_look"),
          archived: stateCount(memory, "archived"),
          rejected: stateCount(memory, "rejected"),
        },
      };
    };

    const markSeen = (memory: Memory) => {
      for (const item of memory.items) {
        item.marks = item.marks.filter(
          (mark) => mark !== "new" && mark !== "changed",
        );
      }
      keepChange(memory);
      return {};
    };

    window.__mockMemory = {
      answer(kind, fields) {
        if (kind === "memory.scopes") {
          const scopes = [...memories.values()].map(newsOf);
          return {
            scopes: scopes.filter(
              (news) => news.new + news.changed + news.waiting > 0,
            ),
          };
        }
        const memory = memoryOf(fields.scope as MemoryScope);
        switch (kind) {
          case "memory.list":
            if (listFailure !== null) {
              throw { code: "internal", message: listFailure };
            }
            return listPage(
              memory,
              (fields.after as string | undefined) ?? null,
            );
          case "memory.seen":
            return markSeen(memory);
          default:
            throw { code: "invalid", message: `unknown request ${kind}` };
        }
      },
      addAsAgent(scope, seed) {
        const memory = memoryOf(scope);
        memory.items.push(itemOf({ marks: ["new"], ...seed }));
        memory.newestChange += 1;
        keepChange(memory);
      },
      repairList() {
        listFailure = null;
      },
    };
  }, options);
}
