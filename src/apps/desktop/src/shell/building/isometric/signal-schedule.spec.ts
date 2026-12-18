// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { SignalPair } from "./signal-events";
import {
  createSignalSchedule,
  DESK_NOT_YET,
  EARLY_FADE_MS,
  MAX_DURATION_MS,
  MAX_RUNNING,
  MAX_WAIT_MS,
  MIN_DURATION_MS,
  RAMP_MS,
  signalDurationMs,
  signalLightAt,
  START_SPACING_MS,
  type LineLength,
} from "./signal-schedule";

const SHORT_LINE_PX = 100;
const FRAME_MS = 33;
const SAMPLE_MS = 100;
const SECOND_MS = 1_000;
const BURST_EVENTS = 40;
const BURST_SPAN_MS = 5_000;

const anyLine: LineLength = () => SHORT_LINE_PX;
const pair = (sender: string, receiver: string): SignalPair => ({
  sender,
  receiver,
});

interface Start {
  id: number;
  startMs: number;
  eventMs: number;
}

/** Runs the schedule frame by frame and records each start and the count at each sample. */
function runBurst(
  events: { pair: SignalPair; atMs: number }[],
  untilMs: number,
) {
  const schedule = createSignalSchedule();
  const starts: Start[] = [];
  const counts: number[] = [];
  const eventOf = new Map<string, number>();
  let pending = [...events];
  for (let now = 0; now <= untilMs; now += 1) {
    const due = pending.filter((event) => event.atMs <= now);
    pending = pending.filter((event) => event.atMs > now);
    for (const event of due) {
      schedule.add(event.pair, now);
      eventOf.set(`${event.pair.sender}>${event.pair.receiver}`, now);
    }
    if (now % FRAME_MS === 0 || due.length > 0) {
      for (const signal of schedule.advance(now, anyLine)) {
        if (starts.some((start) => start.id === signal.id)) continue;
        const key = `${signal.sender}>${signal.receiver}`;
        starts.push({
          id: signal.id,
          startMs: signal.startMs,
          eventMs: eventOf.get(key) ?? signal.startMs,
        });
      }
    }
    if (now % SAMPLE_MS === 0) counts.push(schedule.running().length);
  }
  return { starts, counts };
}

describe("signal schedule", () => {
  test("a burst stays within the limits (SC-003)", () => {
    const events = Array.from({ length: BURST_EVENTS }, (_, index) => ({
      pair: pair("ceo", `member-${index}`),
      atMs: Math.floor((index * BURST_SPAN_MS) / BURST_EVENTS),
    }));
    const { starts, counts } = runBurst(events, BURST_SPAN_MS + 3 * SECOND_MS);

    expect(Math.max(...counts)).toBeLessThanOrEqual(MAX_RUNNING);
    expect(starts.length).toBeGreaterThan(0);
    for (const [index, start] of starts.entries()) {
      expect(start.startMs - start.eventMs).toBeLessThanOrEqual(MAX_WAIT_MS);
      const previous = starts[index - 1];
      if (previous !== undefined) {
        expect(start.startMs - previous.startMs).toBeGreaterThanOrEqual(
          START_SPACING_MS,
        );
      }
      const inSecond = starts.filter(
        (other) =>
          other.startMs >= start.startMs &&
          other.startMs < start.startMs + SECOND_MS,
      );
      expect(inSecond.length).toBeLessThanOrEqual(3);
    }
  });

  test("events of one pair within 2 seconds give one signal", () => {
    const events = [0, 300, 900, 1500, 1990].map((atMs) => ({
      pair: pair("lead", "member"),
      atMs,
    }));
    expect(runBurst(events, 4_000).starts).toHaveLength(1);
  });

  test("the join window is fixed from the first event", () => {
    const events = [0, 1500, 3000].map((atMs) => ({
      pair: pair("lead", "member"),
      atMs,
    }));
    expect(runBurst(events, 5_000).starts).toHaveLength(2);
  });

  test("direction counts: B to A is not joined into A to B", () => {
    const events = [
      { pair: pair("a", "b"), atMs: 0 },
      { pair: pair("b", "a"), atMs: 10 },
    ];
    expect(runBurst(events, 3_000).starts).toHaveLength(2);
  });

  test("a line that cannot show is dropped, not retried, and takes no slot", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("a", "hidden"), 0);
    schedule.add(pair("a", "b"), 0);
    const hidden: LineLength = ({ receiver }) =>
      receiver === "hidden" ? null : SHORT_LINE_PX;

    const running = schedule.advance(0, hidden);

    expect(running.map(({ receiver }) => receiver)).toEqual(["b"]);
    schedule.advance(START_SPACING_MS, anyLine);
    expect(schedule.running()).toHaveLength(1);
  });

  test("a signal that waits more than 1 second never shows", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("a", "b"), 0);
    schedule.advance(MAX_WAIT_MS + 1, anyLine);
    expect(schedule.running()).toHaveLength(0);
    expect(schedule.hasWork()).toBe(false);
  });

  test("endAll ends signals at once and fadeOutWhere fades them within 200 ms", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("a", "b"), 0);
    schedule.add(pair("a", "c"), 0);
    schedule.advance(0, anyLine);
    schedule.advance(START_SPACING_MS, anyLine);
    schedule.fadeOutWhere(({ receiver }) => receiver === "b", 500);
    const [fading] = schedule.running();
    expect(fading.fadeEndMs).toBe(500 + EARLY_FADE_MS);
    expect(EARLY_FADE_MS).toBeLessThanOrEqual(200);
    schedule.advance(500 + EARLY_FADE_MS, anyLine);
    expect(schedule.running().map(({ receiver }) => receiver)).toEqual(["c"]);

    schedule.endAll();
    expect(schedule.hasWork()).toBe(false);
  });

  test("fadeOutAll fades the running signals and forgets the waiting ones", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("a", "b"), 0);
    schedule.add(pair("a", "c"), 0);
    schedule.advance(0, anyLine);
    schedule.fadeOutAll(100);
    schedule.advance(100 + EARLY_FADE_MS, anyLine);
    expect(schedule.hasWork()).toBe(false);
  });

  test("a signal waits for a new desk within its 1 second, then gives up", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("lead", "new"), 0);
    schedule.add(pair("lead", "never"), 0);
    let isShown = false;
    const desks: LineLength = ({ receiver }) =>
      receiver === "new" && isShown ? SHORT_LINE_PX : DESK_NOT_YET;

    schedule.advance(0, desks);
    expect(schedule.running()).toHaveLength(0);
    isShown = true;
    schedule.advance(600, desks);
    expect(schedule.running().map(({ receiver }) => receiver)).toEqual(["new"]);
    schedule.advance(MAX_WAIT_MS + 1, desks);
    expect(schedule.running()).toHaveLength(1);
    schedule.advance(600 + MAX_DURATION_MS, desks);
    expect(schedule.hasWork()).toBe(false);
  });

  test("a signal ends when its time is over", () => {
    const schedule = createSignalSchedule();
    schedule.add(pair("a", "b"), 0);
    const [signal] = schedule.advance(0, anyLine);
    schedule.advance(signal.durationMs, anyLine);
    expect(schedule.hasWork()).toBe(false);
  });
});

describe("signal timing and light", () => {
  test("an early end fades smoothly to dark within 200 ms", () => {
    const signal = {
      startMs: 0,
      durationMs: MAX_DURATION_MS,
      fadeEndMs: 1_000 + EARLY_FADE_MS,
    };
    const slope = 1.5 / EARLY_FADE_MS;
    let previous = signalLightAt(signal, 1_000).brightness;
    expect(previous).toBeCloseTo(1, 5);
    for (let now = 1_001; now <= 1_000 + EARLY_FADE_MS; now += 1) {
      const brightness = signalLightAt(signal, now).brightness;
      expect(previous - brightness).toBeLessThanOrEqual(slope + 1e-9);
      previous = brightness;
    }
    expect(previous).toBe(0);
  });

  test("durations run from 0.8 to 2.4 seconds, longer for a longer line (SC-002)", () => {
    expect(signalDurationMs(0)).toBe(MIN_DURATION_MS);
    expect(signalDurationMs(5_000)).toBe(MAX_DURATION_MS);
    expect(signalDurationMs(400)).toBeGreaterThan(signalDurationMs(100));
  });

  test("the light rises and falls smoothly over 300 ms or more (SC-004)", () => {
    const smoothstepSlope = 1.5 / RAMP_MS;
    for (const durationMs of [MIN_DURATION_MS, 1_500, MAX_DURATION_MS]) {
      const signal = { startMs: 0, durationMs, fadeEndMs: null };
      let previous = signalLightAt(signal, 0);
      let firstFullMs: number | null = null;
      let lastFullMs = 0;
      for (let now = 1; now <= durationMs; now += 1) {
        const light = signalLightAt(signal, now);
        expect(
          Math.abs(light.brightness - previous.brightness),
        ).toBeLessThanOrEqual(smoothstepSlope + 1e-9);
        expect(Math.abs(light.glow - previous.glow)).toBeLessThanOrEqual(
          smoothstepSlope + 1e-9,
        );
        expect(light.progress).toBeGreaterThanOrEqual(previous.progress);
        if (light.brightness >= 0.999) {
          firstFullMs ??= now;
          lastFullMs = now;
        }
        previous = light;
      }
      expect(signalLightAt(signal, 0).brightness).toBe(0);
      expect(signalLightAt(signal, durationMs).brightness).toBe(0);
      expect(firstFullMs ?? 0).toBeGreaterThanOrEqual(300);
      expect(durationMs - lastFullMs).toBeGreaterThanOrEqual(300);
    }
  });

  test("the pulse reaches the receiver before the light falls", () => {
    const signal = { startMs: 0, durationMs: MIN_DURATION_MS, fadeEndMs: null };
    const arrived = signalLightAt(signal, MIN_DURATION_MS - RAMP_MS);
    expect(arrived.progress).toBe(1);
    expect(arrived.glow).toBeCloseTo(1, 5);
  });
});
