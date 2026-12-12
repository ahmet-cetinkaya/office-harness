// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { lookOf } from "../../assets/characters/character-eyes";
import { motionTimingOf } from "../motion";
import {
  characterPose,
  DRIFT_LIFT_PX,
  isMoving,
  nextPoseChangeAt,
  REST_POSE,
  type CharacterPose,
} from "./character-pose";
import { BOB_LIFT_PX } from "./isometric-layout";

const WORKING = lookOf("working");
const WAITING = lookOf("waiting_for_input");
const STOPPED = lookOf("stopped");
const ASLEEP = lookOf("asleep");
const DRIFT_SECONDS = 4;
const BREATHE_SECONDS = 6;
const BLINK_SECONDS = 5;
/** Far from the clock's start, so no phase is near zero by accident. */
const CYCLES_IN = 1000;

/** The time at which a motion of `periodSeconds` is at `phase` for this agent. */
function timeAt(agentId: string, periodSeconds: number, phase: number): number {
  const { delaySeconds } = motionTimingOf(agentId);
  const seconds =
    (CYCLES_IN + phase) * periodSeconds - (delaySeconds % periodSeconds);
  return seconds * 1000;
}

describe("characterPose (0051/D7)", () => {
  test("a working character bobs: down for half its period, up for the other half", () => {
    const agentId = "agent-bob";
    const period = motionTimingOf(agentId).bobSeconds;
    expect(
      characterPose(timeAt(agentId, period, 0.25), agentId, WORKING, false)
        .lift,
    ).toBe(0);
    expect(
      characterPose(timeAt(agentId, period, 0.75), agentId, WORKING, false)
        .lift,
    ).toBe(BOB_LIFT_PX);
  });

  test("a waiting character breathes over 6 seconds", () => {
    const agentId = "agent-breathe";
    const resting = characterPose(
      timeAt(agentId, BREATHE_SECONDS, 0.25),
      agentId,
      WAITING,
      false,
    );
    const breathing = characterPose(
      timeAt(agentId, BREATHE_SECONDS, 0.75),
      agentId,
      WAITING,
      false,
    );
    expect(resting.scale).toBe(1);
    expect(breathing.scale).toBeGreaterThan(1);
    expect(breathing.lift).toBe(0);
  });

  test("the eyes close for 2 percent of the 5-second blink", () => {
    const agentId = "agent-blink";
    const closed = timeAt(agentId, BLINK_SECONDS, 0.97);
    const open = timeAt(agentId, BLINK_SECONDS, 0.5);
    expect(characterPose(closed, agentId, WORKING, false).areEyesClosed).toBe(
      true,
    );
    expect(characterPose(open, agentId, WORKING, false).areEyesClosed).toBe(
      false,
    );
  });

  test("each desk has its own phase", () => {
    const ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
    const delays = new Set(ids.map((id) => motionTimingOf(id).delaySeconds));
    expect(delays.size).toBeGreaterThan(1);
    const now = 123_456;
    const lifts = new Set(
      ids.map((id) => characterPose(now, id, WORKING, false).lift),
    );
    const scales = new Set(
      ids.map((id) => characterPose(now, id, WAITING, false).scale),
    );
    expect(lifts.size + scales.size).toBeGreaterThan(2);
  });

  test("with motion off every character keeps its rest pose", () => {
    for (const now of [0, 1_250, 2_500, 3_750, 98_765]) {
      expect(characterPose(now, "agent", WORKING, true)).toEqual(REST_POSE);
      expect(characterPose(now, "agent", WAITING, true)).toEqual(REST_POSE);
    }
  });

  test("the sleep sign drifts up for the second half of its period, as in Flat", () => {
    const agentId = "agent-asleep";
    const signLiftAt = (phase: number) =>
      characterPose(
        timeAt(agentId, DRIFT_SECONDS, phase),
        agentId,
        ASLEEP,
        false,
      ).signLift;
    expect(isMoving(ASLEEP)).toBe(true);
    expect(signLiftAt(0.25)).toBe(0);
    expect(signLiftAt(0.75)).toBe(DRIFT_LIFT_PX);
    expect(characterPose(5_000, agentId, WORKING, false).signLift).toBe(0);
  });

  test("a still character never changes pose", () => {
    expect(isMoving(STOPPED)).toBe(false);
    expect(isMoving(WORKING)).toBe(true);
    expect(nextPoseChangeAt(5_000, "agent", STOPPED)).toBeNull();
    expect(characterPose(5_000, "agent", STOPPED, false)).toEqual(REST_POSE);
  });
});

describe("nextPoseChangeAt (0051/D7)", () => {
  test("the pose holds until the next change and differs at it", () => {
    for (const agentId of ["one", "two", "three"]) {
      for (const look of [WORKING, WAITING]) {
        const now = timeAt(agentId, BREATHE_SECONDS, 0.1);
        const changeAt = nextPoseChangeAt(now, agentId, look);
        expect(changeAt).not.toBeNull();
        const at = changeAt as number;
        expect(at).toBeGreaterThan(now);
        const before = characterPose(at - 1, agentId, look, false);
        const after = characterPose(at + 1, agentId, look, false);
        expect(before).toEqual(characterPose(now, agentId, look, false));
        expect(after).not.toEqual(before);
      }
    }
  });

  test("no change comes later than half the longest period", () => {
    const now = 77_000;
    const changeAt = nextPoseChangeAt(now, "agent", WAITING) as number;
    expect(changeAt - now).toBeLessThanOrEqual((BREATHE_SECONDS / 2) * 1000);
  });
});

/*
 * The scene draws each character in the pose of `characterPose` and changes
 * nothing else over time (0051/D7), so a scan of the poses is the scan of
 * 0032/SC-006 in the Isometric style. The floors and the ids are those of the
 * Flat scan in the e2e suite: 30 working agents.
 */
const SCAN_MS = 60_000;
const SAMPLE_MS = 50;
const WINDOW_MS = 1_000;
const MAX_CHANGES_PER_WINDOW = 3;
const FLOOR_SIZES = [8, 8, 8, 5];
const SCAN_START_MS = 1_000_000;
/** A pose holds a place, a size, and the eyes: no colour or light that could flash. */
const POSE_FIELDS = ["areEyesClosed", "lift", "scale", "signLift"];

function floorsOfAgentIds(): string[][] {
  let next = 0;
  return FLOOR_SIZES.map((size) =>
    Array.from({ length: size }, () => `agent-${next++}`),
  );
}

const scanTimes = Array.from(
  { length: SCAN_MS / SAMPLE_MS },
  (_, step) => SCAN_START_MS + step * SAMPLE_MS,
);

const poseAt = (nowMs: number, agentId: string): CharacterPose =>
  characterPose(nowMs, agentId, WORKING, false);

function mostChangesInOneWindow(changeTimes: number[]): number {
  return Math.max(
    0,
    ...changeTimes.map(
      (start) =>
        changeTimes.filter((time) => time >= start && time - start < WINDOW_MS)
          .length,
    ),
  );
}

describe("0032/SC-006 in the Isometric style: a 60-second scan of 30 agents", () => {
  test("no character flashes or changes more than 3 times in one second", () => {
    for (const agentId of floorsOfAgentIds().flat()) {
      const changeTimes: number[] = [];
      let last = poseAt(SCAN_START_MS, agentId);
      for (const now of scanTimes) {
        const pose = poseAt(now, agentId);
        expect(Object.keys(pose).sort()).toEqual(POSE_FIELDS);
        if (!Bun.deepEquals(pose, last)) changeTimes.push(now);
        last = pose;
      }
      expect(changeTimes.length).toBeGreaterThan(0);
      expect(mostChangesInOneWindow(changeTimes)).toBeLessThanOrEqual(
        MAX_CHANGES_PER_WINDOW,
      );
    }
  });

  test("on no floor do all desks blink at the same moment", () => {
    const floors = floorsOfAgentIds();
    for (const floor of floors) {
      const blinksSeen = scanTimes.some((now) =>
        floor.some((agentId) => poseAt(now, agentId).areEyesClosed),
      );
      expect(blinksSeen).toBe(true);
    }
    const floorsBlinkingTogether = floors.filter((floor) =>
      scanTimes.some((now) =>
        floor.every((agentId) => poseAt(now, agentId).areEyesClosed),
      ),
    );
    expect(floorsBlinkingTogether).toEqual([]);
  });
});
