// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Page } from "@playwright/test";
import type {
  EntryContent,
  EntryPart,
  EntryProposal,
  EntryVersion,
} from "../../src/modules/memory/models/memory-entry";
import type {
  MemoryChecks,
  OpenReview,
  ReviewAgent,
  WeeklyReview,
} from "../../src/modules/memory/models/memory-checks";
import type { MemoryItem } from "../../src/modules/memory/models/memory-item";
import type { UndoPreview } from "../../src/modules/memory/models/memory-undo";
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
  /** What an undo of any agent would do; nothing when left out. */
  undo?: UndoPreview;
  /** The checks of every memory, over a new office's. */
  checks?: Partial<MemoryChecks>;
  /** The office is one from before the checks and reviews of 0101: it sends
   * only the time of the last check, and knows none of their requests. */
  isWithoutChecks?: boolean;
  /** The agents that can review a memory; none when left out. */
  reviewAgents?: ReviewAgent[];
  /** The start of a review is refused with this text. */
  reviewFailure?: string;
  /** The end of a review and of the weekly review is refused with this text. */
  endFailure?: string;
}

/** The faked memory of 0100 and 0101, one state for all windows of a test. */
export interface MemoryMock {
  /** Answers a `memory.*` request. */
  answer(kind: string, fields: Record<string, unknown>): unknown;
  /** An agent adds an entry, and its event is sent to every window. */
  addAsAgent(scope: MemoryScope, seed: MemoryItemSeed): void;
  /** An agent replaces an entry, as another window or a request would. */
  changeAsAgent(scope: MemoryScope, entryId: string, text: string): void;
  /** Another window deletes an entry. */
  deleteElsewhere(scope: MemoryScope, entryId: string): void;
  /** From now on an undo has this list; one that names the old plan is refused. */
  setUndo(undo: UndoPreview): void;
  /** The items now kept, in no order. */
  items(scope: MemoryScope): MemoryItem[];
  /** The agent ends the open review with its report. */
  endReviewAsAgent(scope: MemoryScope): void;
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
      checks: MemoryChecks;
      review: OpenReview | null;
      /** The versions of each entry before the current one, by entry id. */
      history: Record<string, EntryVersion[]>;
      /** The version of an entry that the person approved, by entry id. */
      approved: Record<string, number>;
    }
    const ACTIVE_CAP = 200;
    const TEXT_MAX_LENGTH = 2000;
    const DEFAULT_PAGE_SIZE = 100;
    const GRAPH_PAGE_SIZE = 500;
    const pageSize = mock.pageSize ?? DEFAULT_PAGE_SIZE;
    let listFailure = mock.listFailure ?? null;
    const NO_UNDO: UndoPreview = {
      writers: [],
      plan_id: null,
      archived: [],
      reverted: [],
      rejected: [],
      kept: [],
    };
    let undo = mock.undo ?? NO_UNDO;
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
    const newChecks = (): MemoryChecks => ({
      daily_check: true,
      last_check_at: null,
      sources_checked: true,
      is_near_cap: false,
      weekly_review: null,
      ...mock.checks,
    });
    const keyOf = (scope: MemoryScope) => `${scope.kind}:${scope.id}`;
    const memories = new Map<string, Memory>(
      mock.memories.map(({ scope, items }) => [
        keyOf(scope),
        {
          scope,
          items: items.map(itemOf),
          newestChange: 1,
          revision: 1,
          checks: newChecks(),
          review: null,
          history: {},
          approved: {},
        },
      ]),
    );
    const memoryOf = (scope: MemoryScope): Memory => {
      const key = keyOf(scope);
      const known = memories.get(key);
      if (known !== undefined) return known;
      const empty = {
        scope,
        items: [],
        newestChange: 0,
        revision: 0,
        checks: newChecks(),
        review: null,
        history: {},
        approved: {},
      };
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
    const tellEveryWindow = (memory: Memory) => {
      otherWindows.postMessage(memory);
      tellThisWindow(memory);
    };
    const keepChange = (memory: Memory) => {
      memory.revision += 1;
      tellEveryWindow(memory);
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
        checks: mock.isWithoutChecks
          ? { last_check_at: null }
          : structuredClone(memory.checks),
        review: structuredClone(memory.review),
      };
    };

    const refuse = (code: string, message: string): never => {
      throw { code, message };
    };
    const refuseField = (
      field: string,
      rule: string,
      message: string,
    ): never => {
      throw { code: "invalid", message, fields: [{ field, rule, message }] };
    };
    /** The entry itself, not one of its proposals. */
    const entryIn = (memory: Memory, entryId: unknown) =>
      memory.items.find(
        (item) => item.entry_id === entryId && item.proposal_id === null,
      );
    const findEntry = (entryId: unknown): [Memory, MemoryItem] => {
      for (const memory of memories.values()) {
        const entry = entryIn(memory, entryId);
        if (entry !== undefined) return [memory, entry];
      }
      return refuse("not_found", "no such project, team, or memory entry");
    };
    const hasPersonWord = (memory: Memory, entry: MemoryItem) =>
      entry.author.kind === "person" ||
      memory.approved[entry.entry_id] === entry.version;
    const versionOf = (memory: Memory, item: MemoryItem): EntryVersion => ({
      part_kind: "version",
      number: item.version,
      title: item.title,
      text: item.text,
      kind: item.kind,
      source: item.source,
      author: item.author,
      written_at: item.changed_at,
      has_person_word: hasPersonWord(memory, item),
    });
    const proposalOf = (item: MemoryItem): EntryProposal => ({
      part_kind: "proposal",
      item_id: item.item_id,
      action: item.item_kind === "removal" ? "removal" : "change",
      state: item.state === "rejected" ? "rejected" : "waiting",
      base_version: item.base_version ?? 0,
      title: item.title,
      text: item.text,
      kind: item.kind,
      source: item.source,
      reason: item.reason,
      author: item.author,
      made_at: item.changed_at,
    });
    /** The words between double brackets, each once (0119/FR-002). */
    const linksIn = (text: string) => [
      ...new Set(
        [...text.matchAll(/\[\[([^[\]]+)\]\]/g)].map(([, word]) => word!),
      ),
    ];
    const isShown = (item: MemoryItem) =>
      item.proposal_id === null &&
      (item.state === "active" || item.state === "proposed");
    /** The entry with the title: of the same memory first, then the oldest. */
    const targetOf = (from: Memory, title: string) => {
      const wanted = title.trim().toLowerCase();
      const found = [...memories.values()].flatMap((memory) =>
        memory.items
          .filter(
            (item) =>
              isShown(item) &&
              item.state === "active" &&
              item.title.toLowerCase() === wanted,
          )
          .map((item) => ({ memory, item })),
      );
      return found.find(({ memory }) => memory === from) ?? found[0] ?? null;
    };
    const linkedEntry = (memory: Memory, item: MemoryItem) => ({
      entry_id: item.entry_id,
      title: item.title,
      scope: memory.scope,
    });
    const targetIdsOf = (memory: Memory, item: MemoryItem) => {
      if (item.state !== "active") return [];
      const ids = linksIn(item.text)
        .map((word) => targetOf(memory, word)?.item.entry_id)
        .filter((id) => id !== undefined && id !== item.entry_id);
      return [...new Set(ids)] as string[];
    };
    const officeRevision = () =>
      [...memories.values()].map(({ revision }) => revision).join("-");
    const graphEntries = () =>
      [...memories.values()].flatMap((memory) =>
        memory.items.filter(isShown).map((item) => ({
          entry_id: item.entry_id,
          scope: memory.scope,
          title: item.title,
          kind: item.kind,
          state: item.state,
          author: item.author,
          changed_at: item.changed_at,
          marks: memory.items.some(
            (other) =>
              other.entry_id === item.entry_id &&
              other.marks.includes("waiting"),
          )
            ? [...new Set([...item.marks, "waiting"])]
            : item.marks,
          links: targetIdsOf(memory, item),
        })),
      );
    const graphPage = (after: string | undefined) => {
      const entries = graphEntries()
        .sort((first, second) => (first.entry_id < second.entry_id ? -1 : 1))
        .filter((entry) => after === undefined || entry.entry_id > after);
      const page = entries.slice(0, GRAPH_PAGE_SIZE);
      return {
        revision: officeRevision(),
        entries: structuredClone(page),
        next: entries.length > page.length ? page.at(-1)!.entry_id : null,
      };
    };
    const graphMatches = (query: string) => {
      const words = query.toLowerCase().split(/\s+/).filter(Boolean);
      const found = [...memories.values()].flatMap((memory) =>
        memory.items.filter((item) => {
          const text = `${item.title} ${item.text}`.toLowerCase();
          return words.every((word) => text.includes(word));
        }),
      );
      return {
        revision: officeRevision(),
        entry_ids: [...new Set(found.map((item) => item.entry_id))],
      };
    };
    const linkFields = (memory: Memory, entry: MemoryItem) => {
      if (entry.state !== "active")
        return { links: [], linked_from: [], linked_from_more: 0 };
      const from = [...memories.values()].flatMap((other) =>
        other.items
          .filter((item) => targetIdsOf(other, item).includes(entry.entry_id))
          .map((item) => linkedEntry(other, item)),
      );
      return {
        links: linksIn(entry.text).map((written) => {
          const target = targetOf(memory, written);
          return {
            written,
            is_self: target?.item === entry,
            target:
              target === null ? null : linkedEntry(target.memory, target.item),
          };
        }),
        linked_from: from,
        linked_from_more: 0,
      };
    };
    const entryPage = (entryId: unknown) => {
      const [memory, entry] = findEntry(entryId);
      const parts: EntryPart[] = [
        ...(memory.history[entry.entry_id] ?? []),
        versionOf(memory, entry),
        ...memory.items
          .filter(
            (item) => item.entry_id === entryId && item.proposal_id !== null,
          )
          .map(proposalOf),
      ];
      return {
        entry_id: entry.entry_id,
        scope: memory.scope,
        title: entry.title,
        text: entry.text,
        kind: entry.kind,
        source: entry.source,
        state: entry.state,
        version: entry.version,
        author: entry.author,
        changed_at: entry.changed_at,
        has_person_word: hasPersonWord(memory, entry),
        is_pinned: entry.marks.includes("pinned"),
        flags: entry.flags,
        last_read_at: null,
        parts: structuredClone(parts),
        ...linkFields(memory, entry),
        next: null,
        revision: memory.revision,
      };
    };

    const PERSON = { kind: "person", id: null, name: "Person" } as const;
    const checkContent = (
      memory: Memory,
      content: EntryContent,
      ownEntryId: unknown,
    ) => {
      if (content.title.trim() === "") {
        refuseField("title", "blank", "the title is empty");
      }
      if (content.text.length > TEXT_MAX_LENGTH) {
        refuseField(
          "text",
          "too_long",
          `the text has more than ${TEXT_MAX_LENGTH} characters`,
        );
      }
      const twin = memory.items.find(
        (item) =>
          item.state === "active" &&
          item.proposal_id === null &&
          item.entry_id !== ownEntryId &&
          item.title.toLowerCase() === content.title.toLowerCase(),
      );
      if (twin !== undefined) {
        refuseField(
          "title",
          "duplicate",
          `an active entry has this title: ${twin.entry_id}`,
        );
      }
    };
    const checkCap = (memory: Memory) => {
      const active = memory.items.filter(
        (item) => item.state === "active" && item.proposal_id === null,
      );
      if (active.length >= ACTIVE_CAP) {
        refuse(
          "invalid",
          `a project or a team has at most ${ACTIVE_CAP} active entries`,
        );
      }
    };
    const checkVersion = (entry: MemoryItem, version: unknown) => {
      if (entry.version !== version) {
        refuse(
          "conflict",
          `the entry changed; its current version is ${entry.version}`,
        );
      }
    };
    const checkIs = (state: MemoryItem["state"], entry: MemoryItem) => {
      if (entry.state === state) return;
      refuse(
        "conflict",
        state === "active"
          ? "the entry is not active"
          : "this proposal does not wait any more",
      );
    };
    const contentOf = (fields: Record<string, unknown>): EntryContent => ({
      title: String(fields.title),
      text: String(fields.text),
      kind: fields.kind as EntryContent["kind"],
      source: (fields.source as string | null) ?? null,
    });
    const wordsOf = ({ title, text, kind, source }: EntryContent) => ({
      title,
      text,
      kind,
      source,
    });
    const replaceContent = (
      memory: Memory,
      entry: MemoryItem,
      content: EntryContent,
      author: MemoryItem["author"],
    ) => {
      const { [entry.entry_id]: earlier = [] } = memory.history;
      memory.history[entry.entry_id] = [...earlier, versionOf(memory, entry)];
      Object.assign(entry, content, {
        author,
        version: entry.version + 1,
        changed_at: (clock += 1),
      });
    };
    const without = (item: MemoryItem, mark: string) =>
      item.marks.filter((known) => known !== mark);
    const answerOf = (memory: Memory, entry: MemoryItem) => {
      keepChange(memory);
      return {
        entry_id: entry.entry_id,
        version: entry.version,
        state: entry.state,
      };
    };

    const save = (fields: Record<string, unknown>) => {
      const content = contentOf(fields);
      if (fields.entry_id !== undefined) {
        const [memory, entry] = findEntry(fields.entry_id);
        checkVersion(entry, fields.version);
        checkContent(memory, content, entry.entry_id);
        replaceContent(memory, entry, content, PERSON);
        return answerOf(memory, entry);
      }
      const memory = memoryOf(fields.scope as MemoryScope);
      checkContent(memory, content, null);
      checkCap(memory);
      const entry = itemOf({
        item_id: `entry-of-person-${memory.revision}`,
        ...content,
        author: PERSON,
      });
      memory.items.push(entry);
      return answerOf(memory, entry);
    };
    const setPinned = (fields: Record<string, unknown>) => {
      const [memory, entry] = findEntry(fields.entry_id);
      checkVersion(entry, fields.version);
      checkIs("active", entry);
      entry.marks = without(entry, "pinned");
      if (fields.is_pinned === true) entry.marks.push("pinned");
      return answerOf(memory, entry);
    };
    const putAway = (memory: Memory, entry: MemoryItem) => {
      entry.state = "archived";
      entry.marks = [];
      for (const item of memory.items) {
        if (item.entry_id !== entry.entry_id || item === entry) continue;
        item.state = "rejected";
        item.marks = [];
      }
    };
    const activate = (memory: Memory, entry: MemoryItem) => {
      checkContent(memory, entry, entry.entry_id);
      checkCap(memory);
      entry.state = "active";
      entry.item_kind = "entry";
      entry.marks = without(entry, "waiting");
    };
    const removeEntry = (memory: Memory, entry: MemoryItem) => {
      memory.items = memory.items.filter(
        (item) => item.entry_id !== entry.entry_id,
      );
      keepChange(memory);
    };
    const itemIn = (itemId: unknown): [Memory, MemoryItem] => {
      for (const memory of memories.values()) {
        const item = memory.items.find((known) => known.item_id === itemId);
        if (item !== undefined) return [memory, item];
      }
      return refuse("not_found", "no such project, team, or memory entry");
    };
    const decide = (fields: Record<string, unknown>) => {
      const [memory, item] = itemIn(fields.item_id);
      const [, entry] = findEntry(item.entry_id);
      checkVersion(entry, fields.version);
      checkIs("proposed", item);
      if (fields.decision === "reject") {
        item.state = "rejected";
        item.marks = [];
        return answerOf(memory, entry);
      }
      // The same words again are no edit.
      const words = JSON.stringify(wordsOf(item));
      const isEdited =
        fields.decision === "approve_edited" &&
        JSON.stringify(contentOf(fields)) !== words;
      if (item !== entry) checkIs("active", entry);
      if (!isEdited && item !== entry && item.base_version !== entry.version) {
        refuse("conflict", "the entry changed after this proposal was made");
      }
      const content = isEdited ? contentOf(fields) : item;
      if (item === entry) {
        if (isEdited) {
          checkContent(memory, content, entry.entry_id);
          replaceContent(memory, entry, content, PERSON);
        }
        activate(memory, entry);
        memory.approved[entry.entry_id] = entry.version;
        return answerOf(memory, entry);
      }
      if (item.item_kind === "removal") {
        putAway(memory, entry);
      } else {
        checkContent(memory, content, entry.entry_id);
        // The office keeps the words of the agent as a version of their own,
        // before the ones that the person made of them.
        replaceContent(memory, entry, wordsOf(item), item.author);
        if (isEdited) {
          replaceContent(memory, entry, wordsOf(content), PERSON);
        } else {
          memory.approved[entry.entry_id] = entry.version;
        }
      }
      memory.items = memory.items.filter((known) => known !== item);
      return answerOf(memory, entry);
    };

    const runUndo = (memory: Memory, planId: unknown) => {
      if (planId !== undo.plan_id) {
        throw {
          code: "conflict",
          message: "the memory changed after the list was made",
          fields: { preview: structuredClone(undo) },
        };
      }
      for (const { entry_id } of undo.archived) {
        const entry = entryIn(memory, entry_id);
        if (entry !== undefined) putAway(memory, entry);
      }
      const { archived, reverted, rejected } = undo;
      undo = { ...NO_UNDO, writers: undo.writers };
      keepChange(memory);
      return {
        archived: archived.length,
        reverted: reverted.length,
        rejected: rejected.length,
      };
    };

    const reviewerName = (agentId: unknown): string => {
      const agent = mock.reviewAgents?.find(
        (known) => known.agent_id === agentId,
      );
      return (
        agent?.name ??
        refuseField(
          "agent_id",
          "cannot_review",
          "only a running or asleep agent that is no temp and that can read this memory can review it",
        )
      );
    };
    const setWeeklyReview = (
      memory: Memory,
      fields: Record<string, unknown>,
    ) => {
      if (fields.is_on === false) {
        if (mock.endFailure !== undefined) {
          refuse("internal", mock.endFailure);
        }
        memory.checks.weekly_review = null;
        keepChange(memory);
        return {};
      }
      const repeat = fields.repeat as WeeklyReview["repeat"];
      if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(repeat.time ?? "")) {
        refuseField(
          "repeat",
          "time",
          "a time must be hours and minutes, HH:MM",
        );
      }
      memory.checks.weekly_review = {
        schedule_id: "schedule-review",
        agent_id: String(fields.agent_id),
        agent_name: reviewerName(fields.agent_id),
        repeat,
        is_on: true,
        off_reason: null,
      };
      keepChange(memory);
      return {};
    };
    const startReview = (memory: Memory, agentId: unknown) => {
      if (mock.reviewFailure !== undefined) {
        refuse("refused", mock.reviewFailure);
      }
      if (memory.review !== null) {
        refuse("conflict", "an agent reviews this memory already");
      }
      memory.review = {
        review_id: "review-1",
        agent_id: String(agentId),
        agent_name: reviewerName(agentId),
        started_at: (clock += 1),
      };
      keepChange(memory);
      return { review_id: memory.review.review_id };
    };
    const endReview = (reviewId: unknown) => {
      if (mock.endFailure !== undefined) refuse("internal", mock.endFailure);
      for (const memory of memories.values()) {
        if (memory.review?.review_id !== reviewId) continue;
        memory.review = null;
        keepChange(memory);
      }
      return {};
    };

    /** The numbers can change by it, the revision does not. */
    const markSeen = (memory: Memory) => {
      if (countOf(memory, "new") + countOf(memory, "changed") === 0) return {};
      for (const item of memory.items) {
        item.marks = item.marks.filter(
          (mark) => mark !== "new" && mark !== "changed",
        );
      }
      tellEveryWindow(memory);
      return {};
    };
    const CHECK_REQUESTS = /^memory\.(checks|weekly_review|review)\./;

    window.__mockMemory = {
      answer(kind, fields) {
        if (mock.isWithoutChecks && CHECK_REQUESTS.test(kind)) {
          refuse("not_found", "unknown memory request");
        }
        if (kind === "memory.scopes") {
          const scopes = [...memories.values()].map(newsOf);
          return {
            scopes: scopes.filter(
              (news) => news.new + news.changed + news.waiting > 0,
            ),
          };
        }
        switch (kind) {
          case "memory.graph":
            return graphPage(fields.after as string | undefined);
          case "memory.graph.search":
            return graphMatches(String(fields.query));
          case "memory.entry":
            return entryPage(fields.entry_id);
          case "memory.review.end":
            return endReview(fields.review_id);
          case "memory.save":
            return save(fields);
          case "memory.pin":
            return setPinned(fields);
          case "memory.decide":
            return decide(fields);
          case "memory.confirm":
          case "memory.archive":
          case "memory.restore":
          case "memory.delete": {
            const [memory, entry] = findEntry(fields.entry_id);
            checkVersion(entry, fields.version);
            if (kind === "memory.archive" || kind === "memory.confirm") {
              checkIs("active", entry);
            }
            if (kind === "memory.delete") {
              removeEntry(memory, entry);
              return { entry_id: entry.entry_id };
            }
            if (kind === "memory.archive") putAway(memory, entry);
            if (kind === "memory.restore") activate(memory, entry);
            if (kind === "memory.confirm") {
              entry.flags = [];
              entry.marks = without(entry, "needs_look");
            }
            return answerOf(memory, entry);
          }
        }
        const memory = memoryOf(fields.scope as MemoryScope);
        switch (kind) {
          case "memory.undo.preview":
            return structuredClone(
              fields.agent_id === undefined
                ? { ...NO_UNDO, writers: undo.writers }
                : undo,
            );
          case "memory.undo.run":
            return runUndo(memory, fields.plan_id);
          case "memory.checks.set":
            memory.checks.daily_check = fields.daily_check === true;
            keepChange(memory);
            return {};
          case "memory.weekly_review.set":
            return setWeeklyReview(memory, fields);
          case "memory.review.agents":
            return { agents: structuredClone(mock.reviewAgents ?? []) };
          case "memory.review.start":
            return startReview(memory, fields.agent_id);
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
      changeAsAgent(scope, entryId, text) {
        const memory = memoryOf(scope);
        const entry = entryIn(memory, entryId);
        if (entry === undefined) return;
        const author = { kind: "agent", id: "agent-lead", name: "Bo" } as const;
        const { title, kind, source } = entry;
        replaceContent(memory, entry, { title, text, kind, source }, author);
        memory.newestChange += 1;
        keepChange(memory);
      },
      deleteElsewhere(scope, entryId) {
        const memory = memoryOf(scope);
        const entry = entryIn(memory, entryId);
        if (entry !== undefined) removeEntry(memory, entry);
      },
      setUndo(next) {
        undo = next;
      },
      items: (scope) => structuredClone(memoryOf(scope).items),
      endReviewAsAgent(scope) {
        const memory = memoryOf(scope);
        memory.review = null;
        keepChange(memory);
      },
      repairList() {
        listFailure = null;
      },
    };
  }, options);
}
