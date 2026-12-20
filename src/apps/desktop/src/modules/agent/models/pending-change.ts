// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleText } from "./task-text";

/** The answer of `agent.pending_change`: an accepted own change that waits for the agent to stop. */
export interface PendingChange {
  command: string | null;
  workingFolder: string | null;
}

export const NO_PENDING_CHANGE: PendingChange = {
  command: null,
  workingFolder: null,
};

const APPLIES_TEXT = "Applies after the agent stops.";

function textOrNull(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

/** The pending change of an answer; a bad answer is no change. */
export function readPendingChange(value: unknown): PendingChange {
  if (typeof value !== "object" || value === null) return NO_PENDING_CHANGE;
  const fields = value as Record<string, unknown>;
  return {
    command: textOrNull(fields.pending_command),
    workingFolder: textOrNull(fields.pending_folder),
  };
}

/** One sentence for each field that waits, in the order command then folder. */
export function pendingChangeTexts(change: PendingChange): string[] {
  const waiting: [string, string | null][] = [
    ["command", change.command],
    ["working folder", change.workingFolder],
  ];
  return waiting.flatMap(([field, value]) =>
    value === null
      ? []
      : [`Pending change of ${field}: ${visibleText(value)}. ${APPLIES_TEXT}`],
  );
}
