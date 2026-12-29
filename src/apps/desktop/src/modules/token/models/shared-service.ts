// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ProtectionView } from "./protection";

export const SHARED_SERVICE_REQUEST = "office.shared_service";
/** The least time between two looks while the card is open (0116/FR-001). */
export const SHARED_SERVICE_LOOK_MS = 30_000;

export const SHARED_SERVICE_TEXT =
  "An OpenCode service also runs on this machine, outside the agent sessions. The office does not hide files from it.";

/** Whether the answer says that a service runs; any other answer says no. */
export function readSharedService(value: unknown): boolean {
  return (
    typeof value === "object" &&
    value !== null &&
    (value as Record<string, unknown>).runs === true
  );
}

/** The second line of the card, or "" when there is nothing to tell. */
export function sharedServiceLine(
  view: ProtectionView,
  isServiceRunning: boolean,
): string {
  const isSessionRunning =
    view.kind === "read" && view.protection.state !== "no_session";
  return isSessionRunning && isServiceRunning ? SHARED_SERVICE_TEXT : "";
}
