// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  fieldFailures,
  reasonText,
  toCoreRequestError,
} from "../../../core/api";
import type { EntryContent, MemoryEntry } from "../models/memory-entry";
import type { MemoryScope } from "../models/memory-scope";
import type {
  Decision,
  EntryAtVersion,
  MemoryService,
} from "../services/memory-service";

/** The entry whose page shows. */
export interface OpenEntry {
  entryId: string;
  /** "gone" when it was deleted, here or in another window. */
  phase: "loading" | "ready" | "failed" | "gone";
  failure: string | null;
  entry: MemoryEntry | null;
}

/**
 * What a change of the person came to. A refusal names the field that broke a
 * rule, when there is one, and whether the entry has another version now.
 */
export type ActionResult =
  | { kind: "done" }
  | {
      kind: "refused";
      field: string | null;
      message: string;
      isOutdated: boolean;
    };

const CONFLICT = "conflict";
const NOT_FOUND = "not_found";
const REQUEST_FAILED = "The request failed.";

export const failureText = (rejection: unknown): string =>
  toCoreRequestError(rejection).message || REQUEST_FAILED;

/**
 * Owns the one entry that is open in the Memory tab or in the Memory view, and
 * the changes that the person makes to an entry.
 */
export function createOpenEntryController(
  service: MemoryService,
  publish: (open: OpenEntry | null) => void,
) {
  let shown: OpenEntry | null = null;
  let isEnded = false;
  let newestRead = 0;

  function show(open: OpenEntry | null): void {
    shown = open;
    publish(open);
  }

  async function reload(): Promise<void> {
    const entryId = shown?.entryId;
    if (entryId === undefined) return;
    const readId = ++newestRead;
    const isStale = () =>
      isEnded || readId !== newestRead || shown?.entryId !== entryId;
    try {
      const entry = await service.entry(entryId);
      if (!isStale()) show({ entryId, phase: "ready", failure: null, entry });
    } catch (rejection) {
      if (isStale()) return;
      const isGone = toCoreRequestError(rejection).code === NOT_FOUND;
      const entry = shown?.entry ?? null;
      // An entry that shows stays, for the text that the person types about it.
      if (!isGone && entry !== null) return;
      show({
        entryId,
        phase: isGone ? "gone" : "failed",
        failure: isGone ? null : failureText(rejection),
        entry,
      });
    }
  }

  /** Runs one change. The event of the office then brings the new state. */
  async function act(work: () => Promise<unknown>): Promise<ActionResult> {
    try {
      await work();
      return { kind: "done" };
    } catch (rejection) {
      const error = toCoreRequestError(rejection);
      const isOutdated = error.code === CONFLICT;
      if (isOutdated) await reload();
      return {
        kind: "refused",
        field: fieldFailures(error)[0]?.field ?? null,
        message: reasonText(error) || REQUEST_FAILED,
        isOutdated,
      };
    }
  }

  return {
    act,
    reload,
    open(entryId: string): Promise<void> {
      show({ entryId, phase: "loading", failure: null, entry: null });
      return reload();
    },
    close: (): void => show(null),
    /** Nothing is read or published any more. */
    end(): void {
      isEnded = true;
    },
    add: (scope: MemoryScope, content: EntryContent) =>
      act(() => service.save({ scope }, content)),
    /** What the person can do with the open entry. */
    changes: {
      edit: (entry: EntryAtVersion, content: EntryContent) =>
        act(() =>
          service.save(
            { entry_id: entry.entry_id, version: entry.version },
            content,
          ),
        ),
      pin: (entry: EntryAtVersion, isPinned: boolean) =>
        act(() => service.pin(entry, isPinned)),
      confirm: (entry: EntryAtVersion) => act(() => service.confirm(entry)),
      archive: (entry: EntryAtVersion) => act(() => service.archive(entry)),
      restore: (entry: EntryAtVersion) => act(() => service.restore(entry)),
      remove: (entry: EntryAtVersion) => act(() => service.remove(entry)),
      decide: (
        itemId: string,
        version: number,
        decision: Decision,
        content?: EntryContent,
      ) => act(() => service.decide(itemId, version, decision, content)),
    },
  };
}

/** What the page of an entry can do with it. */
export type EntryChanges = ReturnType<
  typeof createOpenEntryController
>["changes"];
