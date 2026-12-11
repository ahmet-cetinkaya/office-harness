// SPDX-License-Identifier: AGPL-3.0-or-later

import { LATEST_RELEASE_API_URL } from "../models/project-links";
import type { ReleaseAnswer } from "../models/update-check";

/** The check gives up after this long (0042/FR-007). */
export const RELEASE_CHECK_TIMEOUT_MS = 10_000;
const HTTP_NOT_FOUND = 404;

export const OFFLINE_REASON =
  "GitHub could not be reached. Check the internet connection.";
export const TIMEOUT_REASON = "GitHub did not answer in 10 seconds.";

export type FetchRelease = typeof fetch;

function timeoutFailure(): DOMException {
  return new DOMException(TIMEOUT_REASON, "TimeoutError");
}

function isTimeout(signal: AbortSignal): boolean {
  return (
    signal.reason instanceof DOMException &&
    signal.reason.name === "TimeoutError"
  );
}

async function askGitHub(
  fetchRelease: FetchRelease,
  signal: AbortSignal,
): Promise<ReleaseAnswer> {
  let response: Response;
  try {
    response = await fetchRelease(LATEST_RELEASE_API_URL, {
      headers: { Accept: "application/vnd.github+json" },
      credentials: "omit",
      referrerPolicy: "no-referrer",
      cache: "no-store",
      signal,
    });
  } catch {
    const reason = isTimeout(signal) ? TIMEOUT_REASON : OFFLINE_REASON;
    return { kind: "unreachable", reason };
  }
  if (response.status === HTTP_NOT_FOUND) return { kind: "no-release" };
  if (!response.ok) return { kind: "http-error", status: response.status };
  try {
    return { kind: "release", body: await response.json() };
  } catch {
    if (isTimeout(signal))
      return { kind: "unreachable", reason: TIMEOUT_REASON };
    return { kind: "release", body: null };
  }
}

/**
 * Asks GitHub for the latest published release. The request sends no
 * credentials, no referrer, and no header but `Accept` (FR-012). `cancel`
 * stops it when the view closes; the caller then drops the answer. One
 * controller holds both stops, as older webviews lack `AbortSignal.any`.
 */
export async function fetchLatestRelease(
  cancel: AbortSignal,
  fetchRelease: FetchRelease = fetch,
): Promise<ReleaseAnswer> {
  const stop = new AbortController();
  const stopWithCancel = () => stop.abort(cancel.reason);
  cancel.addEventListener("abort", stopWithCancel, { once: true });
  const timer = setTimeout(
    () => stop.abort(timeoutFailure()),
    RELEASE_CHECK_TIMEOUT_MS,
  );
  try {
    return await askGitHub(fetchRelease, stop.signal);
  } finally {
    clearTimeout(timer);
    cancel.removeEventListener("abort", stopWithCancel);
  }
}
