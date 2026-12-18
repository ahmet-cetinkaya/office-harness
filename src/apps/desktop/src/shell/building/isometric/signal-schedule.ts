// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SignalPair } from "./signal-events";

/*
 * When the signals between desks start and end, and how bright they are
 * (0081/FR-003, FR-004). Pure: the caller passes the time, so a burst of
 * events gives a few calm signals and never a storm.
 */

/** Events of one sender and one receiver within this time give one signal. */
export const JOIN_WINDOW_MS = 2_000;
export const MAX_RUNNING = 6;
/** The least time between two starts; it also keeps starts at 3 in any second. */
export const START_SPACING_MS = 350;
/** A signal that would start later than this after its event never shows. */
export const MAX_WAIT_MS = 1_000;
export const MIN_DURATION_MS = 800;
export const MAX_DURATION_MS = 2_400;
/** How much longer a signal runs for each pixel of its line. */
const DURATION_MS_PER_PX = 1.6;
/** Each rise and each fall of the light; the spec asks for 300 ms or more. */
export const RAMP_MS = 360;

export interface RunningSignal extends SignalPair {
  id: number;
  startMs: number;
  durationMs: number;
}

interface WaitingSignal extends SignalPair {
  eventMs: number;
}

/**
 * The length in px of the line of a pair that can start now, or null when a
 * desk does not show or the whole line lies outside the visible part.
 */
export type LineLength = (pair: SignalPair) => number | null;

export interface SignalSchedule {
  /** Takes one signal event; a second event of a pair within the join window adds nothing. */
  add(pair: SignalPair, nowMs: number): void;
  /** Ends the signals whose time is over, drops late ones, and starts what the limits allow. */
  advance(nowMs: number, lineLength: LineLength): readonly RunningSignal[];
  running(): readonly RunningSignal[];
  /** True while a signal runs or waits, so the caller keeps drawing. */
  hasWork(): boolean;
  /** Ends every signal and forgets the waiting ones at once. */
  endAll(): void;
  /** Ends at once the running signals that `isGone` names. */
  endWhere(isGone: (signal: RunningSignal) => boolean): void;
}

function pairKeyOf({ sender, receiver }: SignalPair): string {
  return `${sender}>${receiver}`;
}

export function signalDurationMs(lineLengthPx: number): number {
  const duration = MIN_DURATION_MS + lineLengthPx * DURATION_MS_PER_PX;
  return Math.min(MAX_DURATION_MS, Math.max(MIN_DURATION_MS, duration));
}

export function createSignalSchedule(): SignalSchedule {
  let running: RunningSignal[] = [];
  let waiting: WaitingSignal[] = [];
  const joinWindowStarts = new Map<string, number>();
  let lastStartMs: number | null = null;
  let nextId = 1;

  function forgetClosedWindows(nowMs: number): void {
    for (const [key, startMs] of joinWindowStarts) {
      if (nowMs - startMs >= JOIN_WINDOW_MS) joinWindowStarts.delete(key);
    }
  }

  function canStartAnother(nowMs: number): boolean {
    if (running.length >= MAX_RUNNING) return false;
    return lastStartMs === null || nowMs - lastStartMs >= START_SPACING_MS;
  }

  function startWaiting(nowMs: number, lineLength: LineLength): void {
    while (waiting.length > 0 && canStartAnother(nowMs)) {
      const [next, ...rest] = waiting;
      waiting = rest;
      // A line that cannot show now is not tried again and takes no slot.
      const length = lineLength(next);
      if (length === null) continue;
      running.push({
        id: nextId++,
        sender: next.sender,
        receiver: next.receiver,
        startMs: nowMs,
        durationMs: signalDurationMs(length),
      });
      lastStartMs = nowMs;
    }
  }

  return {
    add(pair, nowMs) {
      forgetClosedWindows(nowMs);
      const key = pairKeyOf(pair);
      if (joinWindowStarts.has(key)) return;
      joinWindowStarts.set(key, nowMs);
      waiting.push({ ...pair, eventMs: nowMs });
    },
    advance(nowMs, lineLength) {
      running = running.filter(
        (signal) => nowMs < signal.startMs + signal.durationMs,
      );
      waiting = waiting.filter(
        (signal) => nowMs - signal.eventMs <= MAX_WAIT_MS,
      );
      startWaiting(nowMs, lineLength);
      return running;
    },
    running: () => running,
    hasWork: () => running.length > 0 || waiting.length > 0,
    endAll() {
      running = [];
      waiting = [];
    },
    endWhere(isGone) {
      running = running.filter((signal) => !isGone(signal));
    },
  };
}

function clampUnit(value: number): number {
  return Math.min(1, Math.max(0, value));
}

/** A smooth 0 to 1 curve with no step at either end. */
function smoothstep(value: number): number {
  const unit = clampUnit(value);
  return unit * unit * (3 - 2 * unit);
}

/** The light of one signal at a time: each part from 0 (dark) to 1 (full). */
export interface SignalLight {
  /** The brightness of the line and the pulse. */
  brightness: number;
  /** Where the pulse is on the line: 0 at the sender, 1 at the receiver. */
  progress: number;
  /** The glow on the receiver's desk, which rises as the pulse arrives. */
  glow: number;
}

export function signalLightAt(
  signal: Pick<RunningSignal, "startMs" | "durationMs">,
  nowMs: number,
): SignalLight {
  const elapsed = nowMs - signal.startMs;
  const remaining = signal.durationMs - elapsed;
  const fall = smoothstep(remaining / RAMP_MS);
  const travelMs = signal.durationMs - RAMP_MS;
  const arrivalStartMs = travelMs - RAMP_MS;
  return {
    brightness: smoothstep(elapsed / RAMP_MS) * fall,
    progress: smoothstep(elapsed / travelMs),
    glow: smoothstep((elapsed - arrivalStartMs) / RAMP_MS) * fall,
  };
}
