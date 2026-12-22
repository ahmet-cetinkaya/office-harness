// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Reference } from "../models/reference";
import { STALE_CHECK_INTERVAL_MS, type StaleSources } from "../models/stale";
import { createStaleCheck } from "./stale-check";
import { createSendConfirmation } from "./send-confirmation";

const AGENT = "a-1";

const taken: Reference = {
  id: "r-1",
  agentId: AGENT,
  path: "src/a.ts",
  side: "new",
  source: "file",
  first: 1,
  last: 1,
  text: ["one"],
  commit: null,
  isSecret: false,
  note: "",
};

/** A scheduler that waits for the test to run the timers. */
function fakeClock() {
  let pending: { callback: () => void; delayMs: number } | null = null;
  return {
    schedule: (callback: () => void, delayMs: number) => {
      pending = { callback, delayMs };
      return () => {
        pending = null;
      };
    },
    get delayMs() {
      return pending?.delayMs ?? null;
    },
    async fire() {
      const due = pending;
      pending = null;
      due?.callback();
      await settle();
    },
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

function countingSources() {
  const counts = { reads: 0 };
  let line = "one";
  const sources: StaleSources = {
    readFile: async () => {
      counts.reads += 1;
      return { state: "text", lines: [line] };
    },
    readHead: async () => null,
    readMergeBase: async () => null,
  };
  return {
    sources,
    counts,
    changeFile: () => {
      line = "changed";
    },
  };
}

function setup(references: readonly Reference[]) {
  const clock = fakeClock();
  const files = countingSources();
  const marks: ReadonlySet<string>[] = [];
  const staleCheck = createStaleCheck({
    sourcesOf: () => files.sources,
    onchange: (_agentId, staleIds) => marks.push(staleIds),
    schedule: clock.schedule,
  });
  return { clock, files, marks, staleCheck, references };
}

describe("the watch while the list shows", () => {
  test("checks at once and again every 5 seconds", async () => {
    const { clock, files, marks, staleCheck, references } = setup([taken]);
    staleCheck.watch(AGENT, () => references);
    await settle();
    expect(files.counts.reads).toBe(1);
    expect(clock.delayMs).toBe(STALE_CHECK_INTERVAL_MS);

    files.changeFile();
    await clock.fire();
    expect(files.counts.reads).toBe(2);
    expect([...marks[marks.length - 1]]).toEqual(["r-1"]);
  });

  test("checks nothing while the list is hidden", async () => {
    const { clock, files, staleCheck } = setup([taken]);
    const stop = staleCheck.watch(AGENT, () => [taken]);
    await settle();
    stop();
    expect(clock.delayMs).toBeNull();
    expect(files.counts.reads).toBe(1);

    await clock.fire();
    expect(files.counts.reads).toBe(1);
  });

  test("reads nothing for a tray that holds no unlocked reference", async () => {
    const { files, staleCheck } = setup([]);
    staleCheck.watch(AGENT, () => []);
    await settle();
    expect(files.counts.reads).toBe(0);
  });
});

describe("Send with a check first", () => {
  function sendSetup(staleIds: readonly string[]) {
    const sent: string[] = [];
    const questions: (number | null)[] = [];
    const confirmation = createSendConfirmation({
      check: async () => new Set(staleIds),
      send: async (agentId) => void sent.push(agentId),
      onchange: (_agentId, staleCount) => questions.push(staleCount),
    });
    return { sent, questions, confirmation };
  }

  test("sends at once when nothing changed", async () => {
    const { sent, questions, confirmation } = sendSetup([]);
    await confirmation.request(AGENT, [taken]);
    expect(sent).toEqual([AGENT]);
    expect(questions).toEqual([]);
  });

  test("asks first when a reference changed, and sends nothing yet", async () => {
    const { sent, questions, confirmation } = sendSetup(["r-1"]);
    await confirmation.request(AGENT, [taken]);
    expect(questions).toEqual([1]);
    expect(sent).toEqual([]);
  });

  test("Cancel sends nothing", async () => {
    const { sent, questions, confirmation } = sendSetup(["r-1"]);
    await confirmation.request(AGENT, [taken]);
    confirmation.cancel(AGENT);
    await confirmation.confirm(AGENT);
    expect(questions).toEqual([1, null]);
    expect(sent).toEqual([]);
  });

  test("Confirm sends once, with the tray as taken", async () => {
    const { sent, questions, confirmation } = sendSetup(["r-1"]);
    await confirmation.request(AGENT, [taken]);
    await confirmation.confirm(AGENT);
    await confirmation.confirm(AGENT);
    expect(questions).toEqual([1, null]);
    expect(sent).toEqual([AGENT]);
  });

  test("a second Send while the question shows asks nothing new", async () => {
    const { questions, confirmation } = sendSetup(["r-1"]);
    await confirmation.request(AGENT, [taken]);
    await confirmation.request(AGENT, [taken]);
    expect(questions).toEqual([1]);
  });
});
