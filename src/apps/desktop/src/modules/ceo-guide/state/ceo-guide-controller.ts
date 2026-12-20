// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type CoreClient } from "../../../core/api";
import {
  draftProblem,
  resetOffReason,
  type CeoGuideView,
} from "../models/ceo-guide";
import { createCeoGuideService } from "../services/ceo-guide-service";

/**
 * `approving` and `confirmingReset` are the two dialogs. The approval of an
 * edit lives only in `editing`, so a cancel, a save, or a closed dialog drops
 * it and the next edit asks again (0073 FR-004).
 */
export type CeoGuidePhase =
  | "loading"
  | "reading"
  | "approving"
  | "editing"
  | "saving"
  | "confirmingReset"
  | "resetting"
  | "failed";

export interface CeoGuideSnapshot {
  phase: CeoGuidePhase;
  /** The guide in force; null until the first read answers. */
  view: CeoGuideView | null;
  /** The text in the field while the person edits. */
  draft: string;
  /** The rule that the draft breaks, named under the field; null if none. */
  problem: string | null;
  /** The reason that a read, a save, or a reset failed; null if none. */
  failure: string | null;
}

const INITIAL: CeoGuideSnapshot = {
  phase: "loading",
  view: null,
  draft: "",
  problem: null,
  failure: null,
};
const CODE_INVALID = "invalid";
const REQUEST_FAILED = "The request failed.";

/** Owns the CEO guide card: the read, the approval, the save, and the reset. */
export function createCeoGuideController(client: CoreClient) {
  const service = createCeoGuideService(client);
  let snapshot: CeoGuideSnapshot = INITIAL;
  const listeners = new Set<(snapshot: CeoGuideSnapshot) => void>();

  function publish(change: Partial<CeoGuideSnapshot>): void {
    snapshot = { ...snapshot, ...change };
    for (const listener of listeners) listener(snapshot);
  }

  function isIn(phase: CeoGuidePhase): boolean {
    return snapshot.phase === phase;
  }

  function showRead(view: CeoGuideView): void {
    publish({
      phase: "reading",
      view,
      draft: "",
      problem: null,
      failure: null,
    });
  }

  const describeFailure = (rejection: unknown): string =>
    toCoreRequestError(rejection).message || REQUEST_FAILED;

  return {
    get snapshot(): CeoGuideSnapshot {
      return snapshot;
    },

    /** Calls back on each change, starting with the current snapshot. */
    subscribe(listener: (snapshot: CeoGuideSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /** Reads the guide; also the retry after a failed read. */
    load: async (): Promise<void> => {
      publish({ phase: "loading", failure: null });
      try {
        showRead(await service.get());
      } catch (rejection) {
        publish({ phase: "failed", failure: describeFailure(rejection) });
      }
    },

    /** Opens the approval dialog; the text stays read-only. */
    requestEdit(): void {
      if (isIn("reading")) publish({ phase: "approving", failure: null });
    },

    cancelApproval(): void {
      if (isIn("approving")) publish({ phase: "reading" });
    },

    /** The person confirmed the risk: the field starts from the guide in force. */
    approveEdit(): void {
      if (!isIn("approving") || snapshot.view === null) return;
      publish({
        phase: "editing",
        draft: snapshot.view.text,
        problem: null,
        failure: null,
      });
    },

    changeDraft(draft: string): void {
      if (!isIn("editing")) return;
      publish({ draft, problem: draftProblem(draft), failure: null });
    },

    cancelEdit(): void {
      if (isIn("editing"))
        publish({ phase: "reading", problem: null, failure: null });
    },

    /** A refusal of the office keeps the text and names the rule. */
    save: async (): Promise<void> => {
      if (!isIn("editing") || snapshot.problem !== null) return;
      publish({ phase: "saving", failure: null });
      try {
        showRead(await service.save(snapshot.draft));
      } catch (rejection) {
        const failure = toCoreRequestError(rejection);
        const isRefusal = failure.code === CODE_INVALID;
        publish({
          phase: "editing",
          problem: isRefusal ? failure.message : null,
          failure: isRefusal ? null : failure.message || REQUEST_FAILED,
        });
      }
    },

    /** Opens the reset dialog; a default guide has nothing to reset. */
    requestReset(): void {
      const { view } = snapshot;
      if (!isIn("reading") || view === null || resetOffReason(view) !== null)
        return;
      publish({ phase: "confirmingReset", failure: null });
    },

    cancelReset(): void {
      if (isIn("confirmingReset")) publish({ phase: "reading" });
    },

    confirmReset: async (): Promise<void> => {
      if (!isIn("confirmingReset")) return;
      publish({ phase: "resetting" });
      try {
        showRead(await service.reset());
      } catch (rejection) {
        publish({ phase: "reading", failure: describeFailure(rejection) });
      }
    },
  };
}

export type CeoGuideController = ReturnType<typeof createCeoGuideController>;
