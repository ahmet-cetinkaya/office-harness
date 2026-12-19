// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  currentSceneCheck,
  type SceneCheck,
} from "../../../modules/notification";
import {
  nextSceneState,
  officeShowOf,
  officeTextOf,
  PREPARING_TEXT,
  REPORT_REASONS,
  SCENE_ERROR_NAME,
  SCENE_ERRORS,
  sceneStateAtStart,
  preparingCauseOf,
  type SceneEvent,
  type SceneState,
  type UnavailableReason,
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

  test("a stored failure shows the error with its reason", () => {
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

describe("what the Office view shows (0051/FR-005, 0070/FR-005)", () => {
  const ready = { isLastViewRestored: true, appVersion: VERSION };

  test("it prepares until the last view and the version are read and the check ends", () => {
    for (const sceneState of [null, PREPARING, AVAILABLE]) {
      expect(
        officeShowOf({ ...ready, isLastViewRestored: false, sceneState }),
      ).toBe("preparing");
      expect(officeShowOf({ ...ready, appVersion: null, sceneState })).toBe(
        "preparing",
      );
    }
    expect(officeShowOf({ ...ready, sceneState: null })).toBe("preparing");
    expect(officeShowOf({ ...ready, sceneState: PREPARING })).toBe("preparing");
  });

  test("the limit can end the Preparing state before the last view or the version is read (0070/D5)", () => {
    expect(
      officeShowOf({
        isLastViewRestored: false,
        appVersion: null,
        sceneState: CANNOT_START,
      }),
    ).toBe("error");
  });

  test("an available scene shows the scene, and each reason shows the error", () => {
    expect(officeShowOf({ ...ready, sceneState: AVAILABLE })).toBe("scene");
    for (const sceneState of [CANNOT_START, TOO_SLOW, LOST]) {
      expect(officeShowOf({ ...ready, sceneState })).toBe("error");
    }
  });

  test("an unknown version counts as read (0051/FR-006)", () => {
    expect(
      officeShowOf({ ...ready, appVersion: "", sceneState: AVAILABLE }),
    ).toBe("scene");
    expect(
      officeShowOf({ ...ready, appVersion: "", sceneState: PREPARING }),
    ).toBe("preparing");
  });
});

describe("the texts of the Office view (0070/FR-002, FR-005, SC-004)", () => {
  const REASONS: UnavailableReason[] = ["cannot_start", "too_slow", "lost"];
  const wordsOf = (text: string) => text.split(/\s+/).filter(Boolean).length;

  test("each error says what happened and the next steps, names no flat office, in at most 25 words", () => {
    for (const reason of REASONS) {
      const error = SCENE_ERRORS[reason];
      expect(wordsOf(error)).toBeLessThanOrEqual(25);
      expect(error).not.toMatch(/flat/i);
      expect(error).toContain("Try again");
      expect(error).toContain("report the problem");
    }
  });

  test("the errors are the texts of the table Error by reason (0072)", () => {
    expect(SCENE_ERRORS).toEqual({
      cannot_start:
        "The 3D office cannot start on this computer. Select Try again to check again, or report the problem.",
      too_slow:
        "This computer draws the 3D office too slowly. Close other busy apps, then select Try again, or report the problem.",
      lost: "The 3D office stopped drawing. Select Try again to start it again, or report the problem.",
    });
    expect(PREPARING_TEXT).toBe("Preparing the 3D office.");
  });

  test("the report names the error by a fixed name and its reason (0072/FR-005)", () => {
    expect(SCENE_ERROR_NAME).toBe("The Unavailable 3D office");
    expect(REPORT_REASONS).toEqual({
      cannot_start: "cannot start",
      too_slow: "too slow",
      lost: "lost",
    });
  });

  test("the view says the Preparing text or the error text, and nothing while the scene shows", () => {
    expect(officeTextOf("preparing", null)).toBe(PREPARING_TEXT);
    expect(officeTextOf("scene", AVAILABLE)).toBeNull();
    for (const reason of REASONS) {
      expect(officeTextOf("error", { kind: "unavailable", reason })).toBe(
        SCENE_ERRORS[reason],
      );
    }
  });
});

describe("the limit of the Preparing state (0070/FR-005, D5)", () => {
  test("it ends the check as cannot start and stores it", () => {
    expect(nextSceneState(PREPARING, "preparing-timed-out")).toEqual({
      state: CANNOT_START,
      outcome: { result: "unavailable", reason: "cannot_start" },
    });
  });

  test("it changes nothing once the check has ended", () => {
    for (const state of [AVAILABLE, CANNOT_START, TOO_SLOW, LOST]) {
      expect(nextSceneState(state, "preparing-timed-out")).toEqual({
        state,
        outcome: null,
      });
    }
  });

  test("the log names the first step that was still waiting", () => {
    const allRead = { isLastViewRestored: true, appVersion: VERSION };
    expect(
      preparingCauseOf({
        isLastViewRestored: false,
        appVersion: null,
        checkStage: null,
      }),
    ).toBe("the stored last view");
    expect(
      preparingCauseOf({ ...allRead, appVersion: null, checkStage: null }),
    ).toBe("the app version");
    expect(preparingCauseOf({ ...allRead, checkStage: null })).toBe(
      "the scene load",
    );
    expect(preparingCauseOf({ ...allRead, checkStage: "loading" })).toBe(
      "the scene load",
    );
    expect(preparingCauseOf({ ...allRead, checkStage: "checking" })).toBe(
      "the speed check",
    );
  });
});
