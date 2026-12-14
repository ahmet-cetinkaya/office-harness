// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  currentSceneCheck,
  type SceneCheck,
} from "../../../modules/notification";
import {
  nextSceneState,
  officeShowOf,
  PREPARING_TEXT,
  SCENE_NOTICES,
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

describe("what the Office view shows (0070/FR-004, FR-005)", () => {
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
    ).toBe("fallback");
  });

  test("an available scene shows the scene, and each reason shows the fallback", () => {
    expect(officeShowOf({ ...ready, sceneState: AVAILABLE })).toBe("scene");
    for (const sceneState of [CANNOT_START, TOO_SLOW, LOST]) {
      expect(officeShowOf({ ...ready, sceneState })).toBe("fallback");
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

  test("each notice says what happened, that the flat office shows, and one next step, in at most 25 words", () => {
    for (const reason of REASONS) {
      const notice = SCENE_NOTICES[reason];
      expect(wordsOf(notice)).toBeLessThanOrEqual(25);
      expect(notice).toContain("The flat office shows instead.");
      expect(notice).toContain("Try again");
    }
  });

  test("the notices are the texts of the spec", () => {
    expect(SCENE_NOTICES).toEqual({
      cannot_start:
        "The 3D office cannot start on this computer. The flat office shows instead. Select Try again to check again.",
      too_slow:
        "This computer draws the 3D office too slowly. The flat office shows instead. Close other busy apps, then select Try again.",
      lost: "The 3D office stopped drawing. The flat office shows instead. Select Try again to start it again.",
    });
    expect(PREPARING_TEXT).toBe("Preparing the 3D office.");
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
