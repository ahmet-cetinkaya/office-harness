// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  currentSceneCheck,
  type SceneCheck,
} from "../../../modules/notification";
import {
  nextSceneState,
  sceneStateAtStart,
  type SceneEvent,
  type SceneState,
} from "./scene-state";

const VERSION = "1.2.0";
const PREPARING: SceneState = { kind: "preparing" };
const AVAILABLE: SceneState = { kind: "available" };
const LOST: SceneState = { kind: "unavailable", reason: "lost" };
const TOO_SLOW: SceneState = { kind: "unavailable", reason: "too_slow" };
const CANNOT_START: SceneState = {
  kind: "unavailable",
  reason: "cannot_start",
};

function checkOf(
  result: SceneCheck["result"],
  reason: SceneCheck["reason"],
  version = VERSION,
): SceneCheck {
  return { result, reason, app_version: version };
}

function startOf(stored: SceneCheck | null): SceneState {
  return sceneStateAtStart(currentSceneCheck(stored, VERSION));
}

describe("sceneStateAtStart (0051/D8)", () => {
  test("no stored result runs the check", () => {
    expect(startOf(null)).toEqual(PREPARING);
  });

  test("a stored pass shows the scene at once", () => {
    expect(startOf(checkOf("available", null))).toEqual(AVAILABLE);
  });

  test("a stored failure shows Flat with its reason", () => {
    expect(startOf(checkOf("unavailable", "too_slow"))).toEqual(TOO_SLOW);
    expect(startOf(checkOf("unavailable", "cannot_start"))).toEqual(
      CANNOT_START,
    );
  });

  test("a result of another app version runs the check again", () => {
    expect(startOf(checkOf("available", null, "1.1.0"))).toEqual(PREPARING);
    expect(startOf(checkOf("unavailable", "too_slow", "1.1.0"))).toEqual(
      PREPARING,
    );
  });
});

describe("nextSceneState (0051/D8)", () => {
  test("a passed check shows the scene and stores the pass", () => {
    expect(nextSceneState(PREPARING, "check-passed")).toEqual({
      state: AVAILABLE,
      outcome: { result: "available", reason: null },
    });
  });

  test("a check too slow, by frame count or by median, stores too_slow", () => {
    expect(nextSceneState(PREPARING, "check-too-slow")).toEqual({
      state: TOO_SLOW,
      outcome: { result: "unavailable", reason: "too_slow" },
    });
  });

  test("a scene that cannot start stores cannot_start, in the check or after it", () => {
    for (const state of [PREPARING, AVAILABLE]) {
      expect(nextSceneState(state, "start-failed")).toEqual({
        state: CANNOT_START,
        outcome: { result: "unavailable", reason: "cannot_start" },
      });
    }
  });

  test("a failed drawing is cannot_start in the check and a loss of this session after it", () => {
    expect(nextSceneState(PREPARING, "draw-failed")).toEqual({
      state: CANNOT_START,
      outcome: { result: "unavailable", reason: "cannot_start" },
    });
    expect(nextSceneState(AVAILABLE, "draw-failed")).toEqual({
      state: LOST,
      outcome: null,
    });
  });

  test("a lost context holds for this session only and stores nothing", () => {
    for (const state of [PREPARING, AVAILABLE]) {
      expect(nextSceneState(state, "context-lost")).toEqual({
        state: LOST,
        outcome: null,
      });
    }
  });

  test("Try again runs the check again, from every reason", () => {
    for (const state of [LOST, TOO_SLOW, CANNOT_START]) {
      expect(nextSceneState(state, "try-again")).toEqual({
        state: PREPARING,
        outcome: null,
      });
    }
  });

  test("a report that comes too late changes nothing", () => {
    const late: [SceneState, SceneEvent][] = [
      [AVAILABLE, "check-passed"],
      [AVAILABLE, "check-too-slow"],
      [AVAILABLE, "try-again"],
      [PREPARING, "try-again"],
      [TOO_SLOW, "check-passed"],
      [TOO_SLOW, "context-lost"],
      [LOST, "draw-failed"],
    ];
    for (const [state, event] of late) {
      expect(nextSceneState(state, event)).toEqual({ state, outcome: null });
    }
  });
});
