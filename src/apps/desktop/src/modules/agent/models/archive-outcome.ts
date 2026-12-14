// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreRequestError } from "../../../core/api";
import {
  currentSetOf,
  refusalReasonOf,
  stopFailedIdsOf,
  type ArchiveExpectation,
  type ArchiveResult,
  type RestoreResult,
} from "./archive";

const REQUEST_FAILED = "The request failed.";

/** What an archive did: it is done, the set changed, or it was refused (0044 contract). */
export type ArchiveOutcome =
  | { kind: "archived"; result: ArchiveResult }
  | { kind: "stale"; current: ArchiveExpectation }
  /** The agents whose stop failed; nothing was archived. */
  | { kind: "stop_failed"; agentIds: string[] }
  | { kind: "refused"; message: string };

/** What a restore did: it is done, the set changed, or it was refused (0044 contract). */
export type RestoreOutcome =
  | { kind: "restored"; result: RestoreResult }
  | { kind: "stale"; current: ArchiveExpectation }
  | { kind: "ceo_exists" }
  | { kind: "refused"; message: string };

/** Maps the rejection of `agent.archive` to the outcome that the question acts on. */
export function archiveFailure(
  error: CoreRequestError,
): Exclude<ArchiveOutcome, { kind: "archived" }> {
  const current = currentSetOf(error);
  if (current !== undefined) return { kind: "stale", current };
  if (refusalReasonOf(error) === "stop_failed") {
    return { kind: "stop_failed", agentIds: stopFailedIdsOf(error) };
  }
  return { kind: "refused", message: error.message || REQUEST_FAILED };
}

/** Maps the rejection of `agent.restore` to the outcome that the question acts on. */
export function restoreFailure(
  error: CoreRequestError,
): Exclude<RestoreOutcome, { kind: "restored" }> {
  const current = currentSetOf(error);
  if (current !== undefined) return { kind: "stale", current };
  if (refusalReasonOf(error) === "ceo_exists") return { kind: "ceo_exists" };
  return { kind: "refused", message: error.message || REQUEST_FAILED };
}
