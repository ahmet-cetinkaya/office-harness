// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Readers for the server's answers. A missing or wrongly typed field reads as
 * empty, so an answer of a newer server never breaks the page.
 */

export function readRecord(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

export function readText(value: unknown): string {
  return typeof value === "string" ? value : "";
}

export function readNumber(value: unknown): number {
  return typeof value === "number" && Number.isFinite(value) ? value : 0;
}

export function readBoolean(value: unknown): boolean {
  return value === true;
}

export function readTextList(value: unknown): string[] {
  return Array.isArray(value)
    ? value.filter((item): item is string => typeof item === "string")
    : [];
}
