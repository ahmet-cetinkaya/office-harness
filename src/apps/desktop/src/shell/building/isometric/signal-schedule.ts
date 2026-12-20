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
/**
 * The fade of a signal that ends early because reduce motion turns on or a
 * desk stops showing; the spec asks for 200 ms or less (0081/FR-003). The
 * signal leaves the layer at the first drawing after the fade, and at 30
 * drawings a second on a 60 Hz display that can come 50 ms later.
 */
export const EARLY_FADE_MS = 120;

export interface RunningSignal extends SignalPair {
  id: number;
  startMs: number;
  durationMs: number;
  /** When an early end has faded out, or null while the signal runs its course. */
  fadeEndMs: number | null;
}

interface WaitingSignal extends SignalPair {
  eventMs: number;
}

/** A desk of the pair does not show yet; the signal may still start within its wait. */
export const DESK_NOT_YET = "desk-not-yet";

/**
 * The length in px of the line of a pair that can start now, `DESK_NOT_YET`,
 * or null when the whole line lies outside the visible part: such a signal is
 * dropped, not tried again, and takes no slot (0081/FR-006).
 */
export type LineLength = (
  pair: SignalPair,
) => number | null | typeof DESK_NOT_YET;

export interface SignalSchedule {
  /** Takes one signal event; a second event of a pair within the join window adds nothing. */
  add(pair: SignalPair, nowMs: number): void;
  /** Ends the signals whose time is over, drops late ones, and starts what the limits allow. */
  advance(nowMs: number, lineLength: LineLength): readonly RunningSignal[];
  running(): readonly RunningSignal[];
  /** True while a signal runs or waits, so the caller keeps drawing. */
  hasWork(): boolean;
  /** Ends every signal and forgets the waiting ones at once, with no fade. */
  endAll(): void;
  /** Fades out every running signal and forgets the waiting ones. */
  fadeOutAll(nowMs: number): void;
  /** Fades out the running signals that `isEnding` names. */
  fadeOutWhere(
    isEnding: (signal: RunningSignal) => boolean,
    nowMs: number,
  ): void;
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

  function start(next: WaitingSignal, length: number, nowMs: number): void {
    running.push({
      id: nextId++,
      sender: next.sender,
      receiver: next.receiver,
      startMs: nowMs,
      durationMs: signalDurationMs(length),
      fadeEndMs: null,
    });
    lastStartMs = nowMs;
  }

  function startWaiting(nowMs: number, lineLength: LineLength): void {
    const stillWaiting: WaitingSignal[] = [];
    for (const next of waiting) {
      if (!canStartAnother(nowMs)) {
        stillWaiting.push(next);
        continue;
      }
      const length = lineLength(next);
      if (length === DESK_NOT_YET) stillWaiting.push(next);
      else if (length !== null) start(next, length, nowMs);
    }
    waiting = stillWaiting;
  }

  function fadeOut(signal: RunningSignal, nowMs: number): RunningSignal {
    if (signal.fadeEndMs !== null) return signal;
    return { ...signal, fadeEndMs: nowMs + EARLY_FADE_MS };
  }

  function endMsOf(signal: RunningSignal): number {
    return signal.fadeEndMs ?? signal.startMs + signal.durationMs;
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
      running = running.filter((signal) => nowMs < endMsOf(signal));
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
    fadeOutAll(nowMs) {
      waiting = [];
      running = running.map((signal) => fadeOut(signal, nowMs));
    },
    fadeOutWhere(isEnding, nowMs) {
      running = running.map((signal) =>
        isEnding(signal) ? fadeOut(signal, nowMs) : signal,
      );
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
  signal: Pick<RunningSignal, "startMs" | "durationMs" | "fadeEndMs">,
  nowMs: number,
): SignalLight {
  const elapsed = nowMs - signal.startMs;
  const remaining = signal.durationMs - elapsed;
  const earlyFade =
    signal.fadeEndMs === null
      ? 1
      : smoothstep((signal.fadeEndMs - nowMs) / EARLY_FADE_MS);
  const fall = smoothstep(remaining / RAMP_MS) * earlyFade;
  const travelMs = signal.durationMs - RAMP_MS;
  const arrivalStartMs = travelMs - RAMP_MS;
  return {
    brightness: smoothstep(elapsed / RAMP_MS) * fall,
    progress: smoothstep(elapsed / travelMs),
    glow: smoothstep((elapsed - arrivalStartMs) / RAMP_MS) * fall,
  };
}
