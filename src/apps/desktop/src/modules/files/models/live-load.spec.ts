// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { BranchComparison } from "./branch-compare";
import type { ChangedFile, DiffLine, FileDiff } from "./file-view";
import {
  createLiveLoop,
  intervalText,
  isSameDiff,
  keyedLines,
  LIVE_PAUSED_TEXT,
  liveStatusText,
  mergeChangedFiles,
  mergeComparison,
  nearestKeptKey,
  nextDelay,
} from "./live-load";

type Handle = ReturnType<typeof setTimeout>;

interface Timer {
  id: number;
  at: number;
  run: () => void;
}

/** A clock that only moves when a test says so, with the timers it holds. */
function fakeClock() {
  let nowMs = 0;
  let nextId = 0;
  let timers: Timer[] = [];
  return {
    now: () => nowMs,
    spend: (ms: number) => {
      nowMs += ms;
    },
    setTimer: (run: () => void, delayMs: number): Handle => {
      nextId += 1;
      timers.push({ id: nextId, at: nowMs + delayMs, run });
      return nextId as unknown as Handle;
    },
    clearTimer: (handle: Handle) => {
      timers = timers.filter(
        (timer) => timer.id !== (handle as unknown as number),
      );
    },
    pendingTimers: () => timers.length,
    async advanceTo(targetMs: number): Promise<void> {
      for (;;) {
        const due = timers
          .filter((timer) => timer.at <= targetMs)
          .sort((left, right) => left.at - right.at)[0];
        if (due === undefined) break;
        timers = timers.filter((timer) => timer !== due);
        nowMs = Math.max(nowMs, due.at);
        due.run();
        await settle();
      }
      nowMs = Math.max(nowMs, targetMs);
    },
  };
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 5; turn += 1) await Promise.resolve();
}

/** A loop whose loads take the given durations in turn, then the last one again. */
function loopWith(
  durationsMs: number[],
  isPaused: () => boolean = () => false,
) {
  const clock = fakeClock();
  const loadStarts: number[] = [];
  const delays: number[] = [];
  const loop = createLiveLoop({
    load: async () => {
      loadStarts.push(clock.now());
      const index = Math.min(loadStarts.length - 1, durationsMs.length - 1);
      clock.spend(durationsMs[index]);
      return true;
    },
    isPaused,
    onDelay: (delayMs) => delays.push(delayMs),
    now: clock.now,
    setTimer: clock.setTimer,
    clearTimer: clock.clearTimer,
  });
  return { clock, loop, loadStarts, delays };
}

describe("nextDelay and intervalText", () => {
  test("the delay is 2 seconds or twice the last load", () => {
    expect(nextDelay(0)).toBe(2000);
    expect(nextDelay(1000)).toBe(2000);
    expect(nextDelay(8000)).toBe(16000);
  });

  test("the interval shows only above 2 seconds, rounded up", () => {
    expect(intervalText(2000)).toBeNull();
    expect(intervalText(16000)).toBe("Updates every 16 seconds");
    expect(intervalText(2001)).toBe("Updates every 3 seconds");
  });

  test("a pause replaces the interval text", () => {
    expect(liveStatusText(true, 16000)).toBe(LIVE_PAUSED_TEXT);
    expect(liveStatusText(false, 16000)).toBe("Updates every 16 seconds");
    expect(liveStatusText(false, 2000)).toBeNull();
  });
});

describe("the live loop", () => {
  test("waits 2 s, 2 s, then 16 s after an 8 second load", async () => {
    const { clock, loop, delays } = loopWith([0, 0, 8000, 0]);
    loop.start();
    await clock.advanceTo(100_000);
    expect(delays.slice(0, 4)).toEqual([2000, 2000, 2000, 16000]);
  });

  test("starts at most one load in any 16 seconds after the first (SC-003)", async () => {
    const { clock, loop, loadStarts } = loopWith([8000]);
    loop.start();
    await clock.advanceTo(600_000);
    const first = loadStarts[0];
    expect(loadStarts.filter((at) => at < first + 16_000)).toHaveLength(1);
    for (let index = 1; index < loadStarts.length; index += 1) {
      expect(loadStarts[index] - loadStarts[index - 1]).toBeGreaterThanOrEqual(
        16_000,
      );
    }
  });

  test("a load of another start counts: the next live load waits 16 s after an 8 second one ended", async () => {
    const { clock, loop, loadStarts } = loopWith([0]);
    loop.start();
    clock.spend(8000);
    loop.noteLoadEnded(8000);
    await clock.advanceTo(8000 + 15_999);
    expect(loadStarts).toHaveLength(0);
    await clock.advanceTo(8000 + 16_000);
    expect(loadStarts).toEqual([24_000]);
  });

  test("loads nothing before it starts and after it stops", async () => {
    const { clock, loop, loadStarts } = loopWith([0]);
    await clock.advanceTo(60_000);
    expect(loadStarts).toHaveLength(0);
    loop.start();
    await clock.advanceTo(62_000);
    expect(loadStarts).toHaveLength(1);
    loop.stop();
    expect(clock.pendingTimers()).toBe(0);
    await clock.advanceTo(60_000);
    expect(loadStarts).toHaveLength(1);
  });

  test("keeps one timer and one load when started twice", async () => {
    const { clock, loop, loadStarts } = loopWith([0]);
    loop.start();
    loop.start();
    expect(clock.pendingTimers()).toBe(1);
    await clock.advanceTo(2000);
    expect(loadStarts).toHaveLength(1);
  });

  test("a stop and start during a load starts no second load", async () => {
    const clock = fakeClock();
    let running = 0;
    let mostRunning = 0;
    let finishLoad: () => void = () => {};
    const loop = createLiveLoop({
      load: () => {
        running += 1;
        mostRunning = Math.max(mostRunning, running);
        return new Promise<boolean>((resolve) => {
          finishLoad = () => {
            running -= 1;
            resolve(true);
          };
        });
      },
      isPaused: () => false,
      now: clock.now,
      setTimer: clock.setTimer,
      clearTimer: clock.clearTimer,
    });
    loop.start();
    await clock.advanceTo(2000);
    loop.stop();
    loop.start();
    expect(clock.pendingTimers()).toBe(0);
    finishLoad();
    await settle();
    expect(clock.pendingTimers()).toBe(1);
    await clock.advanceTo(4000);
    finishLoad();
    await settle();
    expect(mostRunning).toBe(1);
  });

  test("a pause holds without a timer, and its end runs one load at once", async () => {
    let isPaused = true;
    const { clock, loop, loadStarts } = loopWith([0], () => isPaused);
    loop.start();
    await clock.advanceTo(60_000);
    expect(loadStarts).toHaveLength(0);
    expect(clock.pendingTimers()).toBe(0);
    loop.resume();
    expect(loadStarts).toHaveLength(0);
    isPaused = false;
    loop.resume();
    await settle();
    expect(loadStarts).toEqual([60_000]);
    loop.resume();
    await settle();
    expect(loadStarts).toHaveLength(1);
    expect(clock.pendingTimers()).toBe(1);
  });

  test("a load that throws is reported and the loop goes on", async () => {
    const clock = fakeClock();
    const failures: unknown[] = [];
    let count = 0;
    const loop = createLiveLoop({
      load: async () => {
        count += 1;
        if (count === 1) throw new Error("broken");
        return true;
      },
      isPaused: () => false,
      onError: (failure) => failures.push(failure),
      now: clock.now,
      setTimer: clock.setTimer,
      clearTimer: clock.clearTimer,
    });
    loop.start();
    await clock.advanceTo(2000);
    expect(count).toBe(1);
    expect(failures).toHaveLength(1);
    expect(clock.pendingTimers()).toBe(1);
    await clock.advanceTo(4000);
    expect(count).toBe(2);
  });

  test("stops by itself when a load says so, until it starts again", async () => {
    const clock = fakeClock();
    let count = 0;
    const loop = createLiveLoop({
      load: async () => {
        count += 1;
        return count > 1;
      },
      isPaused: () => false,
      now: clock.now,
      setTimer: clock.setTimer,
      clearTimer: clock.clearTimer,
    });
    loop.start();
    await clock.advanceTo(2000);
    expect(count).toBe(1);
    expect(clock.pendingTimers()).toBe(0);
    await clock.advanceTo(60_000);
    expect(count).toBe(1);
    loop.start();
    await clock.advanceTo(62_000);
    expect(count).toBe(2);
    expect(clock.pendingTimers()).toBe(1);
  });
});

function changed(
  path: string,
  kind: ChangedFile["kind"] = "modified",
): ChangedFile {
  return { path, kind, old_path: null, secret: false };
}

describe("merging reads", () => {
  test("a changed entry replaces only that entry", () => {
    const current = [changed("a"), changed("b"), changed("c")];
    const next = [changed("a"), changed("b", "deleted"), changed("c")];
    const merged = mergeChangedFiles(current, next);
    expect(merged[0]).toBe(current[0]);
    expect(merged[1]).toBe(next[1]);
    expect(merged[2]).toBe(current[2]);
  });

  test("the same list keeps the same array", () => {
    const current = [changed("a"), changed("b")];
    expect(mergeChangedFiles(current, [changed("a"), changed("b")])).toBe(
      current,
    );
  });

  test("a new or removed entry gives a new list that keeps the rest", () => {
    const current = [changed("a"), changed("b")];
    const merged = mergeChangedFiles(current, [changed("b"), changed("c")]);
    expect(merged.map((file) => file.path)).toEqual(["b", "c"]);
    expect(merged[0]).toBe(current[1]);
  });

  test("a comparison keeps its unchanged entries", () => {
    const answer = (files: ChangedFile[]): BranchComparison => ({
      state: "compared",
      base: "main",
      base_kind: "branch",
      tip: { kind: "branch", name: "work" },
      agent_branch: "work",
      tip_is_agent_branch: true,
      merge_base: "abc",
      merge_base_ambiguous: false,
      ahead: 1,
      ahead_more: false,
      behind: 0,
      behind_more: false,
      files,
      more: 0,
      read_at: 1,
    });
    const current = answer([changed("a"), changed("b")]);
    const merged = mergeComparison(
      current,
      answer([changed("a"), changed("b", "added")]),
    );
    if (merged.state !== "compared" || current.state !== "compared")
      throw new Error();
    expect(merged.files[0]).toBe(current.files[0]);
    expect(merged.files[1].kind).toBe("added");
    const stopped: BranchComparison = {
      state: "base_missing",
      base: "main",
      base_kind: "branch",
      read_at: 2,
    };
    expect(mergeComparison(current, stopped)).toBe(stopped);
  });

  test("two diffs are the same when state, size, and bytes match", () => {
    const diff: FileDiff = {
      path: "a",
      state: "diff",
      size: 3,
      content_base64: "YWJj",
    };
    expect(isSameDiff(diff, { ...diff })).toBe(true);
    expect(isSameDiff(diff, { ...diff, content_base64: "YWJk" })).toBe(false);
    expect(isSameDiff(null, diff)).toBe(false);
  });
});

function line(
  kind: DiffLine["kind"],
  oldNumber: number | null,
  newNumber: number | null,
): DiffLine {
  return { kind, oldNumber, newNumber, text: "" };
}

describe("line keys and the kept top line", () => {
  const before = [
    line("hunk", null, null),
    line("context", 1, 1),
    line("removed", 2, null),
    line("added", null, 2),
    line("context", 3, 3),
    line("context", 4, 4),
  ];

  test("a key holds hunk index, old number, new number, and kind", () => {
    expect(keyedLines(before).map((entry) => entry.key)).toEqual([
      "0:::hunk",
      "0:1:1:context",
      "0:2::removed",
      "0::2:added",
      "0:3:3:context",
      "0:4:4:context",
    ]);
  });

  test("a repeated key gets a count so each row stays unique", () => {
    const keys = keyedLines([
      line("hunk", null, null),
      line("note", null, null),
      line("note", null, null),
    ]).map((entry) => entry.key);
    expect(new Set(keys).size).toBe(3);
  });

  test("a top line that stayed is the kept line", () => {
    const next = keyedLines([...before, line("added", null, 5)]);
    expect(nearestKeptKey(keyedLines(before), "0:3:3:context", next)).toBe(
      "0:3:3:context",
    );
  });

  test("a top line that is gone maps to the nearest lower new number", () => {
    const after = keyedLines([
      line("hunk", null, null),
      line("context", 1, 1),
      line("context", 2, 2),
      line("context", 4, 5),
    ]);
    expect(nearestKeptKey(keyedLines(before), "0:3:3:context", after)).toBe(
      "0:2:2:context",
    );
  });

  test("a removed top line uses the line before it", () => {
    const after = keyedLines([line("hunk", null, null), line("context", 1, 1)]);
    expect(nearestKeptKey(keyedLines(before), "0:2::removed", after)).toBe(
      "0:1:1:context",
    );
  });

  test("nothing maps when no lower line holds", () => {
    const after = keyedLines([line("hunk", null, null), line("context", 9, 9)]);
    expect(
      nearestKeptKey(keyedLines(before), "0:3:3:context", after),
    ).toBeNull();
  });
});
