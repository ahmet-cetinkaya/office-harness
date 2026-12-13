// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  SceneCheck,
  SceneCheckFailure,
} from "../../../modules/notification";

/*
 * Whether this computer shows the scene (0051/D8, FR-005, FR-006): it is
 * checked, it shows, or the Flat building shows in its place with the reason.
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
  | "try-again";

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
  }
}
