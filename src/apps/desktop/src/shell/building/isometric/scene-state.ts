// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  SceneCheck,
  SceneCheckFailure,
} from "../../../modules/notification";
import type { ReportReason } from "../../../modules/report";

/*
 * Whether this computer shows the scene (0051/D8, FR-005, FR-006): it is
 * checked, it shows, or an error with the reason shows in its place.
 */

/** A stored reason of the check, or a loss that holds for this session only. */
export type UnavailableReason = SceneCheckFailure | "lost";

export type SceneState =
  | { kind: "preparing" }
  | { kind: "available" }
  | { kind: "unavailable"; reason: UnavailableReason };

/** What the check, the scene, or the user reports. */
export type SceneEvent =
  | "check-passed"
  | "check-too-slow"
  | "start-failed"
  | "draw-failed"
  | "context-lost"
  | "try-again"
  | "preparing-timed-out";

/** What the scene itself reports when it stops drawing. */
export type SceneFailure = Extract<
  SceneEvent,
  "start-failed" | "draw-failed" | "context-lost"
>;

/** How a speed check ends. */
export type CheckReport = Extract<
  SceneEvent,
  "check-passed" | "check-too-slow" | SceneFailure
>;

/** The check result to store on this computer, without the app version. */
export type CheckOutcome = Pick<SceneCheck, "result" | "reason">;

export interface SceneStep {
  state: SceneState;
  /** The result to store, or null to keep the stored one. */
  outcome: CheckOutcome | null;
}

const PREPARING: SceneState = { kind: "preparing" };
const AVAILABLE: SceneState = { kind: "available" };

function unavailable(reason: UnavailableReason): SceneState {
  return { kind: "unavailable", reason };
}

function stored(state: SceneState, reason: SceneCheckFailure): SceneStep {
  return { state, outcome: { result: "unavailable", reason } };
}

/** The state at the first show: a stored result of this app version, or a new check. */
export function sceneStateAtStart(check: SceneCheck | null): SceneState {
  if (check === null) return PREPARING;
  if (check.result === "available" || check.reason === null) return AVAILABLE;
  return unavailable(check.reason);
}

export function nextSceneState(
  state: SceneState,
  event: SceneEvent,
): SceneStep {
  const unchanged: SceneStep = { state, outcome: null };
  if (event === "try-again") {
    return state.kind === "unavailable"
      ? { state: PREPARING, outcome: null }
      : unchanged;
  }
  if (state.kind === "unavailable") return unchanged;
  const isChecking = state.kind === "preparing";
  switch (event) {
    case "check-passed":
      return isChecking
        ? { state: AVAILABLE, outcome: { result: "available", reason: null } }
        : unchanged;
    case "check-too-slow":
      return isChecking
        ? stored(unavailable("too_slow"), "too_slow")
        : unchanged;
    case "start-failed":
      return stored(unavailable("cannot_start"), "cannot_start");
    // A drawing that fails in the check means the scene cannot run here; one
    // that fails after it passed is a loss of this session.
    case "draw-failed":
      return isChecking
        ? stored(unavailable("cannot_start"), "cannot_start")
        : { state: unavailable("lost"), outcome: null };
    case "context-lost":
      return { state: unavailable("lost"), outcome: null };
    // The limit ends only a check that still runs (0070/FR-005).
    case "preparing-timed-out":
      return isChecking
        ? stored(unavailable("cannot_start"), "cannot_start")
        : unchanged;
  }
}

/** What the Office view shows in place of the building (0070/D1). */
export type OfficeShow = "preparing" | "scene" | "error";

/**
 * The one rule for what the Office view shows: the error of 0051/FR-005 while
 * the scene is Unavailable, and the Preparing state until the last view and
 * the app version are read and the check ends (0070/FR-005). An unknown
 * version (`""`) counts as read (0051/FR-006). The limit of the Preparing
 * state can end it before the last view or the version is read, so an
 * Unavailable state shows the error first (D5).
 */
export function officeShowOf({
  isLastViewRestored,
  appVersion,
  sceneState,
}: {
  isLastViewRestored: boolean;
  appVersion: string | null;
  sceneState: SceneState | null;
}): OfficeShow {
  if (sceneState?.kind === "unavailable") return "error";
  const isReady =
    isLastViewRestored && appVersion !== null && sceneState !== null;
  return isReady && sceneState.kind === "available" ? "scene" : "preparing";
}

/** The error text of each reason: what happened and the next steps (0072, table "Error by reason"). */
export const SCENE_ERRORS: Record<UnavailableReason, string> = {
  cannot_start:
    "The 3D office cannot start on this computer. Select Try again to check again, or report the problem.",
  too_slow:
    "This computer draws the 3D office too slowly. Close other busy apps, then select Try again, or report the problem.",
  lost: "The 3D office stopped drawing. Select Try again to start it again, or report the problem.",
};

/** The fixed name of the error of the Unavailable scene in a report (0072/FR-005). */
export const SCENE_ERROR_NAME = "The Unavailable 3D office";

/** The reason of the error as the report writes it (0072/FR-005). */
export const REPORT_REASONS: Record<UnavailableReason, ReportReason> = {
  cannot_start: "cannot start",
  too_slow: "too slow",
  lost: "lost",
};

/** The text in place of the building while the scene prepares (0070/FR-005). */
export const PREPARING_TEXT = "Preparing the 3D office.";

/**
 * The text that the Office view shows in place of the building, the Preparing
 * text or the error text, or null while the scene shows (0070/FR-005,
 * 0051/FR-005).
 */
export function officeTextOf(
  show: OfficeShow,
  sceneState: SceneState | null,
): string | null {
  if (show === "preparing") return PREPARING_TEXT;
  if (sceneState?.kind === "unavailable")
    return SCENE_ERRORS[sceneState.reason];
  return null;
}

/** How long the Preparing state may show before the scene counts as not able to start (0070/FR-005). */
export const PREPARING_LIMIT_MS = 10_000;

/** Where the speed check stands: its scene loads, or it draws its frames. */
export type CheckStage = "loading" | "checking";

/**
 * The step that was still waiting when the Preparing state reached its limit,
 * for the log, so a slow read or load can be told apart from a scene that
 * failed (0070/D5, review N2). A check that has not reported a stage yet is
 * still loading its scene.
 */
export function preparingCauseOf({
  isLastViewRestored,
  appVersion,
  checkStage,
}: {
  isLastViewRestored: boolean;
  appVersion: string | null;
  checkStage: CheckStage | null;
}): string {
  if (!isLastViewRestored) return "the stored last view";
  if (appVersion === null) return "the app version";
  return checkStage === "checking" ? "the speed check" : "the scene load";
}
