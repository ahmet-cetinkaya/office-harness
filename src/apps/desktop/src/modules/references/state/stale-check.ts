// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError } from "../../../core/api";
import {
  contentLines,
  decodeContent,
  type createFileViewService,
} from "../../files";
import type { Reference } from "../models/reference";
import {
  STALE_CHECK_INTERVAL_MS,
  staleIdsOf,
  type FileSnapshot,
  type StaleSources,
} from "../models/stale";
import { scheduleWithTimeout, type Schedule } from "./send-controller";

/** The codes of a read that found no readable file at the path (contract 0016). */
const UNREADABLE_FILE_CODES = ["internal", "invalid"];

type FileReader = Pick<
  ReturnType<typeof createFileViewService>,
  "read" | "changes" | "compare"
>;

/**
 * What a pass reads, through the read service of the files module. A file is
 * read without a reveal, so a secret-looking file never gives its text.
 */
export function createStaleSources(
  agentId: string,
  files: FileReader,
): StaleSources {
  return {
    async readFile(path): Promise<FileSnapshot> {
      try {
        const read = await files.read(agentId, path, false);
        if (read.state !== "text") return { state: read.state };
        const text = decodeContent(read.content_base64 ?? "");
        return { state: "text", lines: contentLines(text) };
      } catch (rejection) {
        if (UNREADABLE_FILE_CODES.includes(toCoreRequestError(rejection).code))
          return { state: "gone" };
        throw rejection;
      }
    },
    readHead: async () => (await files.changes(agentId)).head,
    async readMergeBase() {
      const comparison = await files.compare(agentId);
      return comparison.state === "compared" ? comparison.merge_base : null;
    },
  };
}

export interface StaleCheckDeps {
  sourcesOf: (agentId: string) => StaleSources;
  /** Tells the ids that a pass found changed, so a view can mark them. */
  onchange: (agentId: string, staleIds: ReadonlySet<string>) => void;
  schedule?: Schedule;
}

/** Checks the references of a tray against their files and their commits (0091/D15). */
export function createStaleCheck(deps: StaleCheckDeps) {
  const schedule = deps.schedule ?? scheduleWithTimeout;

  async function check(
    agentId: string,
    references: readonly Reference[],
  ): Promise<ReadonlySet<string>> {
    const staleIds = await staleIdsOf(references, deps.sourcesOf(agentId));
    deps.onchange(agentId, staleIds);
    return staleIds;
  }

  return {
    check,

    /**
     * Checks at once and then every 5 seconds after the last pass ended, until
     * the returned function is called. A tray list calls it while it shows.
     */
    watch(
      agentId: string,
      referencesOf: () => readonly Reference[],
    ): () => void {
      let cancelNext = () => {};
      let isStopped = false;

      async function pass(): Promise<void> {
        const references = referencesOf();
        if (references.length > 0) await check(agentId, references);
        if (isStopped) return;
        cancelNext = schedule(() => void pass(), STALE_CHECK_INTERVAL_MS);
      }

      void pass();
      return () => {
        isStopped = true;
        cancelNext();
      };
    },
  };
}

export type StaleCheck = ReturnType<typeof createStaleCheck>;
