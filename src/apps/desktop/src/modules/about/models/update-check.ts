// SPDX-License-Identifier: AGPL-3.0-or-later

import { compareVersions, parseVersion, versionText } from "./version";

/** What the About view shows about updates (0042/FR-005). */
export type UpdateState =
  | { kind: "checking" }
  | { kind: "up-to-date" }
  | { kind: "available"; version: string; releaseUrl: string }
  | { kind: "failed"; reason: string };

/** The answer of the releases endpoint, as the check reads it. */
export type ReleaseAnswer =
  | { kind: "release"; body: unknown }
  | { kind: "no-release" }
  | { kind: "http-error"; status: number }
  | { kind: "unreachable"; reason: string };

export const UNREADABLE_ANSWER_REASON = "The release answer could not be read.";
export const UNREADABLE_TAG_REASON =
  "The latest release has a tag that is not a version.";
export const UNREADABLE_RUNNING_VERSION_REASON =
  "The version of this app could not be read.";

function httpErrorReason(status: number): string {
  return `GitHub answered with HTTP ${status}.`;
}

interface PublishedRelease {
  tag: string;
  pageUrl: string;
}

function readRelease(body: unknown): PublishedRelease | null {
  if (typeof body !== "object" || body === null) return null;
  const fields = body as Record<string, unknown>;
  if (typeof fields.tag_name !== "string") return null;
  if (typeof fields.html_url !== "string") return null;
  return { tag: fields.tag_name, pageUrl: fields.html_url };
}

/**
 * Decides the state from the running version and the answer (FR-006,
 * FR-007). A release that is not newer, and no release at all, are both up
 * to date: nothing needs the person's action.
 */
export function updateStateOf(
  runningVersion: string,
  answer: ReleaseAnswer,
): UpdateState {
  switch (answer.kind) {
    case "no-release":
      return { kind: "up-to-date" };
    case "http-error":
      return { kind: "failed", reason: httpErrorReason(answer.status) };
    case "unreachable":
      return { kind: "failed", reason: answer.reason };
    case "release":
      return releaseStateOf(runningVersion, answer.body);
  }
}

function releaseStateOf(runningVersion: string, body: unknown): UpdateState {
  const release = readRelease(body);
  if (release === null) {
    return { kind: "failed", reason: UNREADABLE_ANSWER_REASON };
  }
  const latest = parseVersion(release.tag);
  if (latest === null) return { kind: "failed", reason: UNREADABLE_TAG_REASON };
  const running = parseVersion(runningVersion);
  if (running === null) {
    return { kind: "failed", reason: UNREADABLE_RUNNING_VERSION_REASON };
  }
  if (compareVersions(latest, running) <= 0) return { kind: "up-to-date" };
  return {
    kind: "available",
    version: versionText(latest),
    releaseUrl: release.pageUrl,
  };
}

/** The one line that tells the state, for the view and for screen readers. */
export function updateStateText(state: UpdateState): string {
  switch (state.kind) {
    case "checking":
      return "Checking for updates…";
    case "up-to-date":
      return "Up to date. You have the latest release.";
    case "available":
      return `Version ${state.version} is available.`;
    case "failed":
      return `Check failed. ${state.reason}`;
  }
}
