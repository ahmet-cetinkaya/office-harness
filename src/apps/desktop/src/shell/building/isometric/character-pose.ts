// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CharacterLook } from "../../assets/characters/character-eyes";
import { motionTimingOf } from "../motion";
import { BOB_LIFT_PX } from "./isometric-layout";

/*
 * The poses of the Flat characters' CSS motion, as pure functions of the time
 * and the agent, so that the scene needs no timer per character (0051/D7).
 * Each motion holds one pose per step, as the keyframes of `character.svelte`
 * do: a pose changes at most twice per period.
 */

const MS_PER_SECOND = 1000;
const BREATHE_PERIOD_SECONDS = 6;
const BLINK_PERIOD_SECONDS = 5;
const DRIFT_PERIOD_SECONDS = 4;
const BREATHE_SCALE = 1.03;
/** How far the sleep sign rises in its drift, in CSS px on screen. */
export const DRIFT_LIFT_PX = 2;
/** The two steps of the bob and the breathe: rest, then the moved pose. */
const HALF_STEPS = [0, 0.5] as const;
/** The blink closes the eyes from 96 to 98 percent of its period. */
const BLINK_CLOSED_FROM = 0.96;
const BLINK_CLOSED_UNTIL = 0.98;
const BLINK_STEPS = [BLINK_CLOSED_FROM, BLINK_CLOSED_UNTIL] as const;

/** The part of a character's look that its motion reads. */
export type MotionLook = Pick<
  CharacterLook,
  "movement" | "blinks" | "hasSleepSign"
>;

export interface CharacterPose {
  /** How far the character rises, in CSS px on screen. */
  lift: number;
  scale: number;
  areEyesClosed: boolean;
  /** How far the sleep sign rises, in CSS px on screen. */
  signLift: number;
}

export const REST_POSE: CharacterPose = {
  lift: 0,
  scale: 1,
  areEyesClosed: false,
  signLift: 0,
};

/** Where in its cycle a motion of `periodSeconds` is, from 0 up to 1. */
function phaseOf(
  nowMs: number,
  agentId: string,
  periodSeconds: number,
): number {
  const seconds = nowMs / MS_PER_SECOND + motionTimingOf(agentId).delaySeconds;
  return (seconds % periodSeconds) / periodSeconds;
}

function isSecondHalf(phase: number): boolean {
  return phase >= HALF_STEPS[1];
}

/** The pose of an agent's character at `nowMs`; still while motion is off. */
export function characterPose(
  nowMs: number,
  agentId: string,
  look: MotionLook,
  isMotionOff: boolean,
): CharacterPose {
  if (isMotionOff) return REST_POSE;
  const bobPeriod = motionTimingOf(agentId).bobSeconds;
  const isBobUp =
    look.movement === "bob" && isSecondHalf(phaseOf(nowMs, agentId, bobPeriod));
  const isBreathIn =
    look.movement === "breathe" &&
    isSecondHalf(phaseOf(nowMs, agentId, BREATHE_PERIOD_SECONDS));
  const blinkPhase = phaseOf(nowMs, agentId, BLINK_PERIOD_SECONDS);
  const isSignUp =
    look.hasSleepSign &&
    isSecondHalf(phaseOf(nowMs, agentId, DRIFT_PERIOD_SECONDS));
  return {
    lift: isBobUp ? BOB_LIFT_PX : 0,
    scale: isBreathIn ? BREATHE_SCALE : 1,
    areEyesClosed:
      look.blinks &&
      blinkPhase >= BLINK_CLOSED_FROM &&
      blinkPhase < BLINK_CLOSED_UNTIL,
    signLift: isSignUp ? DRIFT_LIFT_PX : 0,
  };
}

/** True when the character of `look` changes pose while motion is on. */
export function isMoving(look: MotionLook): boolean {
  return look.movement !== "still" || look.blinks || look.hasSleepSign;
}

/** Milliseconds from `phase` to the next of `steps` in a cycle of `periodSeconds`. */
function msToNextStep(
  phase: number,
  periodSeconds: number,
  steps: readonly number[],
): number {
  const next = steps.find((step) => step > phase) ?? steps[0] + 1;
  return (next - phase) * periodSeconds * MS_PER_SECOND;
}

interface Cycle {
  periodSeconds: number;
  steps: readonly number[];
}

/** The motions of a look that change its pose, each with its period and steps. */
function cyclesOf(agentId: string, look: MotionLook): Cycle[] {
  const cycles: Cycle[] = [];
  if (look.movement === "bob") {
    const periodSeconds = motionTimingOf(agentId).bobSeconds;
    cycles.push({ periodSeconds, steps: HALF_STEPS });
  }
  if (look.movement === "breathe") {
    cycles.push({ periodSeconds: BREATHE_PERIOD_SECONDS, steps: HALF_STEPS });
  }
  if (look.blinks) {
    cycles.push({ periodSeconds: BLINK_PERIOD_SECONDS, steps: BLINK_STEPS });
  }
  if (look.hasSleepSign) {
    cycles.push({ periodSeconds: DRIFT_PERIOD_SECONDS, steps: HALF_STEPS });
  }
  return cycles;
}

/**
 * The time of the character's next pose change after `nowMs`, or null for a
 * character that stays still.
 */
export function nextPoseChangeAt(
  nowMs: number,
  agentId: string,
  look: MotionLook,
): number | null {
  const waits = cyclesOf(agentId, look).map(({ periodSeconds, steps }) =>
    msToNextStep(phaseOf(nowMs, agentId, periodSeconds), periodSeconds, steps),
  );
  return waits.length === 0 ? null : nowMs + Math.min(...waits);
}
