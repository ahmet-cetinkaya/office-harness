// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SetupStatus } from "./setup-state";

/** What the window knows of the office; "unreachable" while not connected. */
export type OfficeContent = "empty" | "in_use" | "unreachable";

/**
 * Whether the wizard shows by itself when the window connects (0078 D5): for a
 * setup in progress in any office, and for one that is not started only in an
 * office with no agent, active or archived.
 */
export function showsByItself(
  status: SetupStatus,
  office: OfficeContent,
): boolean {
  if (office === "unreachable") return false;
  if (status === "in_progress") return true;
  return status === "not_started" && office === "empty";
}
