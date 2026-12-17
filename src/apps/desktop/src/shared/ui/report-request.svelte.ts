// SPDX-License-Identifier: AGPL-3.0-or-later

/** The reason of the error of the Unavailable scene (0051/FR-005), as a fixed text. */
export type ReportReason = "cannot start" | "too slow" | "lost";

/**
 * What a Report button asks for: the fixed name of its error display and, for
 * the Unavailable scene, the reason. Never text that came from the core, a
 * file, an agent, or the person (0072/FR-005).
 */
export interface ReportRequest {
  name: string;
  reason?: ReportReason;
}

let current = $state<ReportRequest | null>(null);

/** The request that the Report window shows, or null while it is closed. */
export function shownReport(): ReportRequest | null {
  return current;
}

export function openReport(request: ReportRequest): void {
  current = request;
}

export function closeReport(): void {
  current = null;
}
