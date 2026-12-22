// SPDX-License-Identifier: AGPL-3.0-or-later

import type { BranchComparison } from "./branch-compare";
import type { ChangedFile, DiffLine, FileDiff } from "./file-view";

export const MIN_LIVE_DELAY_MS = 2000;
const MS_PER_SECOND = 1000;
const SLOWDOWN_FACTOR = 2;

export const LIVE_PAUSED_TEXT = "Updates pause while lines are selected";

/** The wait before the next live load: 2 seconds, or twice the last load when that is longer. */
export function nextDelay(lastDurationMs: number): number {
  return Math.max(MIN_LIVE_DELAY_MS, SLOWDOWN_FACTOR * lastDurationMs);
}

/** How often the part updates, shown only when the wait is above the 2 second floor. */
export function intervalText(delayMs: number): string | null {
  if (delayMs <= MIN_LIVE_DELAY_MS) return null;
  return `Updates every ${Math.ceil(delayMs / MS_PER_SECOND)} seconds`;
}

/** The line under the header while the Changes part loads by itself. */
export function liveStatusText(
  isPaused: boolean,
  delayMs: number,
): string | null {
  return isPaused ? LIVE_PAUSED_TEXT : intervalText(delayMs);
}

type TimerHandle = ReturnType<typeof setTimeout>;

export interface LiveLoopOptions {
  /** Reads once and settles its own failures; resolves false to stop the loop. */
  load: () => Promise<boolean>;
  isPaused: () => boolean;
  /** Told the wait before each next load. */
  onDelay?: (delayMs: number) => void;
  /** Told of a load that threw; the loop goes on, so a bug is never silent. */
  onError?: (failure: unknown) => void;
  now?: () => number;
  setTimer?: (run: () => void, delayMs: number) => TimerHandle;
  clearTimer?: (handle: TimerHandle) => void;
}

/**
 * One timer and one load at a time. The wait for the next load counts from the
 * end of the last one. A pause holds the loop without a timer; `resume` runs
 * one load at once.
 */
export function createLiveLoop(options: LiveLoopOptions) {
  const {
    load,
    isPaused,
    onDelay,
    onError = (failure) =>
      console.warn("office-harness could not reload the changes:", failure),
    now = Date.now,
    setTimer = (run, delayMs) => setTimeout(run, delayMs) as TimerHandle,
    clearTimer = (handle) => clearTimeout(handle),
  } = options;
  let isActive = false;
  let isLoading = false;
  let isHeld = false;
  let lastDurationMs = 0;
  let timer: TimerHandle | null = null;

  function clearPending(): void {
    if (timer !== null) clearTimer(timer);
    timer = null;
  }

  function schedule(): void {
    if (!isActive || isLoading) return;
    clearPending();
    const delayMs = nextDelay(lastDurationMs);
    onDelay?.(delayMs);
    timer = setTimer(() => void run(), delayMs);
  }

  async function run(): Promise<void> {
    timer = null;
    if (!isActive || isLoading) return;
    if (isPaused()) {
      isHeld = true;
      return;
    }
    isLoading = true;
    const startedAt = now();
    let isContinuing = true;
    try {
      isContinuing = await load();
    } catch (failure) {
      onError(failure);
    } finally {
      isLoading = false;
      lastDurationMs = now() - startedAt;
    }
    if (!isContinuing) isActive = false;
    schedule();
  }

  function start(): void {
    if (isActive) return;
    isActive = true;
    isHeld = false;
    schedule();
  }

  function stop(): void {
    isActive = false;
    isHeld = false;
    clearPending();
  }

  /** Ends a pause: one load runs at once. */
  function resume(): void {
    if (!isActive || !isHeld || isPaused()) return;
    isHeld = false;
    void run();
  }

  /**
   * A load that the loop did not start (the part's own first load or a
   * Refresh) ended: the next load waits from this end by the rule of its
   * duration (FR-003).
   */
  function noteLoadEnded(durationMs: number): void {
    lastDurationMs = durationMs;
    if (isActive && !isLoading && !isHeld) schedule();
  }

  return { start, stop, resume, noteLoadEnded };
}

function isSameChangedFile(left: ChangedFile, right: ChangedFile): boolean {
  return (
    left.kind === right.kind &&
    left.old_path === right.old_path &&
    left.secret === right.secret
  );
}

/** The new list, keeping the old entry object for every entry that did not change. */
export function mergeChangedFiles(
  current: ChangedFile[],
  next: ChangedFile[],
): ChangedFile[] {
  const byPath = new Map(current.map((file) => [file.path, file]));
  const merged = next.map((file) => {
    const old = byPath.get(file.path);
    return old !== undefined && isSameChangedFile(old, file) ? old : file;
  });
  const isUnchanged =
    merged.length === current.length &&
    merged.every((file, index) => file === current[index]);
  return isUnchanged ? current : merged;
}

/** The new answer, with its list merged when both answers hold one. */
export function mergeComparison(
  current: BranchComparison | null,
  next: BranchComparison,
): BranchComparison {
  if (current?.state !== "compared" || next.state !== "compared") return next;
  return { ...next, files: mergeChangedFiles(current.files, next.files) };
}

export function isSameDiff(left: FileDiff | null, right: FileDiff): boolean {
  return (
    left !== null &&
    left.state === right.state &&
    left.size === right.size &&
    left.content_base64 === right.content_base64
  );
}

/** A diff line with the key that keeps its row when the diff is read again (0091/D6). */
export interface KeyedLine {
  key: string;
  line: DiffLine;
}

/** Key of a line: hunk index, old number, new number, kind; a repeat gets a count. */
export function keyedLines(lines: DiffLine[]): KeyedLine[] {
  const seen = new Map<string, number>();
  let hunkIndex = -1;
  return lines.map((line) => {
    if (line.kind === "hunk") hunkIndex += 1;
    const base = `${hunkIndex}:${line.oldNumber ?? ""}:${line.newNumber ?? ""}:${line.kind}`;
    const count = seen.get(base) ?? 0;
    seen.set(base, count + 1);
    return { key: count === 0 ? base : `${base}#${count}`, line };
  });
}

/** The key to scroll to after a diff changed: the top line when it stayed, else the kept line with the nearest lower new number. */
export function nearestKeptKey(
  previous: KeyedLine[],
  topKey: string,
  next: KeyedLine[],
): string | null {
  if (next.some((entry) => entry.key === topKey)) return topKey;
  const topIndex = previous.findIndex((entry) => entry.key === topKey);
  if (topIndex === -1) return null;
  const topNumber = previous[topIndex].line.newNumber;
  // A removed line has no new number: the line before it is the one to keep.
  const highestKept =
    topNumber === null
      ? previous
          .slice(0, topIndex)
          .reverse()
          .find((entry) => entry.line.newNumber !== null)?.line.newNumber
      : topNumber - 1;
  if (highestKept === undefined || highestKept === null) return null;
  let nearest: KeyedLine | null = null;
  for (const entry of next) {
    const number = entry.line.newNumber;
    if (number === null || number > highestKept) continue;
    if (nearest === null || number >= (nearest.line.newNumber ?? 0)) {
      nearest = entry;
    }
  }
  return nearest?.key ?? null;
}
