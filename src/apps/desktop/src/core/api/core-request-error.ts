// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ApiError } from "./generated/ApiError";
import type { FieldFailure } from "./generated/FieldFailure";

export const CORE_UNAVAILABLE = "core_unavailable";
export const NOT_CONNECTED = "not_connected";

/** A failed command: the server's error code or one of the core's own. */
export class CoreRequestError extends Error {
  readonly code: string;
  /**
   * What the server sent under `error.fields`, unchanged and unchecked: read
   * it with `fieldFailures`, `conflictCurrent`,
   * `conflictMemoryCount`, or `capLimit`.
   */
  readonly fields: unknown;

  constructor(code: string, message: string, fields?: unknown) {
    super(message);
    this.name = "CoreRequestError";
    this.code = code;
    this.fields = fields;
  }
}

function isApiError(value: unknown): value is ApiError {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === "string" && typeof candidate.message === "string"
  );
}

/** Tauri rejects with the serialized Rust error, or with text when the call
 * never reached a command. */
export function toCoreRequestError(rejection: unknown): CoreRequestError {
  if (rejection instanceof CoreRequestError) return rejection;
  if (isApiError(rejection)) {
    return new CoreRequestError(
      rejection.code,
      rejection.message,
      rejection.fields,
    );
  }
  const message =
    rejection instanceof Error ? rejection.message : String(rejection);
  return new CoreRequestError(CORE_UNAVAILABLE, message);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFieldFailure(value: unknown): value is FieldFailure {
  return (
    isRecord(value) &&
    typeof value.field === "string" &&
    typeof value.rule === "string" &&
    typeof value.message === "string"
  );
}

/** The failing fields of an `invalid` answer, each with its rule. Entries
 * that do not read as a failing field (a cap entry, for one) are left out. */
export function fieldFailures(error: CoreRequestError): FieldFailure[] {
  return Array.isArray(error.fields) ? error.fields.filter(isFieldFailure) : [];
}

/** The reason to show for a refusal: the first failing field's message,
 * which names the rule, else the error's own message. */
export function reasonText(error: CoreRequestError): string {
  return fieldFailures(error)[0]?.message ?? error.message;
}

/** The card the office keeps now, from a `conflict` answer, or undefined when
 * the answer carries none. The caller reads the card with its own model. */
export function conflictCurrent(
  error: CoreRequestError,
): Record<string, unknown> | undefined {
  if (!isRecord(error.fields)) return undefined;
  const { current } = error.fields;
  return isRecord(current) ? current : undefined;
}

/** The number of memory entries that a delete would take now, from the
 * `conflict` answer to a delete that named another one, or undefined. */
export function conflictMemoryCount(
  error: CoreRequestError,
): number | undefined {
  if (!isRecord(error.fields)) return undefined;
  const { memory_entry_count: count } = error.fields;
  return typeof count === "number" ? count : undefined;
}

/** The card cap from a refusal that names it, or undefined. */
export function capLimit(error: CoreRequestError): number | undefined {
  if (!Array.isArray(error.fields)) return undefined;
  for (const entry of error.fields) {
    if (isRecord(entry) && typeof entry.cap === "number") return entry.cap;
  }
  return undefined;
}
