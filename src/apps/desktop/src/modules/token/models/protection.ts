// SPDX-License-Identifier: AGPL-3.0-or-later

/** The states of the private files that the server tells (contract `protection.md`). */
export const PROTECTION_STATES = [
  "not_hidden",
  "no_session",
  "hidden_file_reads",
] as const;

export type ProtectionState = (typeof PROTECTION_STATES)[number];

/** The answer of `office.protection` and the body of `protection.changed`. */
export interface Protection {
  state: ProtectionState;
  /** The reason in words, or null. */
  reason: string | null;
}

/** What the card shows: the state not read yet, a failed read, or the state. */
export type ProtectionView =
  | { kind: "loading" }
  | { kind: "failed" }
  | { kind: "read"; protection: Protection };

export const PROTECTION_REQUEST = "office.protection";
export const PROTECTION_CHANGED_EVENT = "protection.changed";

const NOT_HIDDEN_TEXT = "Private files: agents on this machine can read them";
const NO_SESSION_TEXT = "Private files: no agent session is running";
// Never a plain "hidden": the card claims only what the hiding closes (0080 A7).
const HIDDEN_FILE_READS_TEXT = "Private files: hidden from agent file reads";
const LOADING_TEXT = "Private files: reading the state";
export const PROTECTION_FAILED_TEXT = "The protection state could not be read";

/** The reason as its own sentence: a capital first letter and a full stop. */
function asSentence(reason: string): string {
  const trimmed = reason.trim().replace(/\.$/, "");
  return `${trimmed.charAt(0).toUpperCase()}${trimmed.slice(1)}.`;
}

function withReason(text: string, reason: string | null): string {
  return reason === null || reason.trim() === ""
    ? text
    : `${text}. ${asSentence(reason)}`;
}

/** The one line of the Office token card for the state (0080/FR-005, D6). */
export function protectionLine(view: ProtectionView): string {
  if (view.kind === "loading") return LOADING_TEXT;
  if (view.kind === "failed") return PROTECTION_FAILED_TEXT;
  const { state, reason } = view.protection;
  if (state === "not_hidden") return withReason(NOT_HIDDEN_TEXT, reason);
  if (state === "no_session") return withReason(NO_SESSION_TEXT, reason);
  return HIDDEN_FILE_READS_TEXT;
}

function isProtectionState(value: unknown): value is ProtectionState {
  return PROTECTION_STATES.some((state) => state === value);
}

/** The state from the server's answer or event, or null when it is not one. */
export function readProtection(value: unknown): Protection | null {
  if (typeof value !== "object" || value === null) return null;
  const { state, reason } = value as Record<string, unknown>;
  if (!isProtectionState(state)) return null;
  if (reason !== null && typeof reason !== "string") return null;
  return { state, reason };
}
