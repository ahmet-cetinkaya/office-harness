// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import type { WaitingSnapshot } from "../../waiting";
import type { Reference } from "../models/reference";
import {
  OUTCOME_UNKNOWN_TEXT,
  SETTLE_GRACE_MS,
  type SendState,
} from "../models/send";
import { createSendController } from "./send-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;
type WaitingListener = (snapshot: WaitingSnapshot) => void;

const AGENT = "a-1";
const ENTRY = "e-1";

function reference(id: string): Reference {
  return {
    id,
    agentId: AGENT,
    path: `src/${id}.ts`,
    side: "new",
    source: "file",
    first: 1,
    last: 2,
    text: [],
    commit: null,
    isSecret: false,
    note: "",
  };
}

function wireEntry(entryId: string, place: number) {
  return {
    entry_id: entryId,
    version: 1,
    place,
    kind: "references",
    report_kind: null,
    task_id: null,
    task_name: null,
    sender: { kind: "person", id: null, name: "" },
    accepted_at: 0,
    text: "",
    being_typed: false,
    editable: false,
    reason: { code: "ready" },
  };
}

function snapshotOf(entryIds: string[]): WaitingSnapshot {
  return {
    phase: "ready",
    entries: entryIds.map((entryId, index) => ({
      entryId,
      version: 1,
      place: index + 1,
      kind: "references",
      reportKind: null,
      quotedAt: null,
      taskId: null,
      taskName: null,
      sender: { kind: "person", id: null, name: "" },
      acceptedAt: 0,
      text: "",
      beingTyped: false,
      editable: false,
      reason: { code: "ready", status: null, count: null },
    })),
    announcement: null,
    announcementCount: 0,
  };
}

function setup(handler: Handler) {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client = {
    watchEvents: async (callback: (event: ServerEvent) => void) => {
      onEvent = callback;
    },
    sendRequest: async (kind: string, fields?: Record<string, unknown>) => {
      requests.push({ kind, fields });
      return handler(kind, fields);
    },
  } as unknown as CoreClient;

  let listener: WaitingListener = () => {};
  const waiting = {
    load: async () => {},
    subscribe: (_agentId: string, next: WaitingListener) => {
      listener = next;
      return () => {};
    },
  };

  const timers: { callback: () => void; delayMs: number; isActive: boolean }[] =
    [];
  const schedule = (callback: () => void, delayMs: number) => {
    const timer = { callback, delayMs, isActive: true };
    timers.push(timer);
    return () => {
      timer.isActive = false;
    };
  };
  const fire = () => {
    for (const timer of timers) {
      if (!timer.isActive) continue;
      timer.isActive = false;
      timer.callback();
    }
  };

  const announcements: string[] = [];
  const removals: string[][] = [];
  let state: SendState | null = null;
  const controller = createSendController({
    client,
    waiting,
    agentNameOf: () => "Lead",
    onannounce: (text) => announcements.push(text),
    onsubmitted: (_agentId, ids) => removals.push([...ids]),
    onchange: (_agentId, next) => (state = next),
    schedule,
  });
  return {
    controller,
    requests,
    announcements,
    removals,
    timers,
    fire,
    state: () => state!,
    push: (event: ServerEvent) => onEvent(event),
    showWaitingList: (entryIds: string[]) => listener(snapshotOf(entryIds)),
  };
}

const sendAnswer = () => ({
  entry_id: ENTRY,
  position: 2,
  reason: { code: "ready" },
  waits_for_wake: false,
});

function settledEvent(outcome: string, reason: string | null = null) {
  return {
    type: "agent.references.settled",
    agent_id: AGENT,
    entry_id: ENTRY,
    outcome,
    reason,
  };
}

async function sentTray() {
  const harness = setup((kind) =>
    kind === "agent.references.send" ? sendAnswer() : undefined,
  );
  await harness.controller.watch();
  await harness.controller.send(AGENT, [reference("r1"), reference("r2")]);
  return harness;
}

describe("send", () => {
  test("asks the office with the references and locks them with the place", async () => {
    const harness = setup(sendAnswer);
    harness.controller.setMessage(AGENT, "Look");
    await harness.controller.send(AGENT, [reference("r1"), reference("r2")]);
    expect(harness.requests[0]?.kind).toBe("agent.references.send");
    expect(harness.requests[0]?.fields?.message).toBe("Look");
    expect(harness.state().pending).toMatchObject({
      entryId: ENTRY,
      referenceIds: ["r1", "r2"],
      isLocked: true,
      waiting: { place: 2, reasonText: "ready to be typed" },
    });
  });

  test("a second press while a message waits asks nothing", async () => {
    const harness = await sentTray();
    await harness.controller.send(AGENT, [reference("r1")]);
    expect(harness.requests).toHaveLength(1);
  });

  test("a refusal keeps the tray unlocked with its reason and announces it", async () => {
    const harness = setup(() => {
      throw new CoreRequestError("refused", "The agent does not run.");
    });
    await harness.controller.send(AGENT, [reference("r1")]);
    expect(harness.state().pending).toBeNull();
    expect(harness.state().isSending).toBe(false);
    expect(harness.state().outcome).toBe("Not sent: The agent does not run.");
    expect(harness.announcements).toEqual([
      "Not sent: The agent does not run.",
    ]);
  });
});

describe("a lost answer", () => {
  const lostAnswer = (list: () => unknown) =>
    setup((kind) => {
      if (kind === "agent.references.send") {
        throw new CoreRequestError("not_connected", "closed");
      }
      return list();
    });

  test("keeps the references locked while the waiting list cannot be read", async () => {
    const harness = lostAnswer(() => {
      throw new CoreRequestError("not_connected", "closed");
    });
    await harness.controller.send(AGENT, [reference("r1")]);
    await harness.controller.send(AGENT, [reference("r1")]);
    expect(harness.state().pending?.isLocked).toBe(true);
    expect(harness.state().outcome).toBeNull();
    const sends = harness.requests.filter(
      ({ kind }) => kind === "agent.references.send",
    );
    expect(sends).toHaveLength(1);
  });

  test("takes the queued entry from the waiting list and follows its outcome", async () => {
    const harness = lostAnswer(() => ({
      agent_id: AGENT,
      entries: [
        { ...wireEntry("e-0", 1), kind: "directive" },
        wireEntry(ENTRY, 2),
      ],
    }));
    await harness.controller.watch();
    await harness.controller.send(AGENT, [reference("r1")]);
    expect(harness.state().pending).toMatchObject({
      entryId: ENTRY,
      isLocked: true,
      waiting: { place: 2 },
    });
    harness.push(settledEvent("submitted"));
    expect(harness.removals).toEqual([["r1"]]);
  });

  test("says that the outcome is not known when no entry waits", async () => {
    const harness = lostAnswer(() => ({ agent_id: AGENT, entries: [] }));
    await harness.controller.send(AGENT, [reference("r1")]);
    expect(harness.state().pending?.isLocked).toBe(false);
    expect(harness.state().outcome).toBe(OUTCOME_UNKNOWN_TEXT);
    expect(harness.announcements).toEqual([OUTCOME_UNKNOWN_TEXT]);
  });
});

describe("the outcome by event", () => {
  test("submitted removes the locked references and announces", async () => {
    const harness = await sentTray();
    harness.push(settledEvent("submitted"));
    expect(harness.removals).toEqual([["r1", "r2"]]);
    expect(harness.announcements).toEqual(["References sent to Lead"]);
    expect(harness.state().pending).toBeNull();
  });

  test("withdrawn unlocks with its reason and announces it", async () => {
    const harness = await sentTray();
    harness.push(settledEvent("withdrawn", "withdrawn by the person"));
    expect(harness.removals).toEqual([]);
    expect(harness.state().outcome).toBe("Not sent: withdrawn by the person");
    expect(harness.announcements).toEqual([
      "Not sent: withdrawn by the person",
    ]);
  });

  test("an event that comes before the answer is held and applied with it", async () => {
    let answer: (value: unknown) => void = () => {};
    const harness = setup(() => new Promise((resolve) => (answer = resolve)));
    await harness.controller.watch();
    const sending = harness.controller.send(AGENT, [reference("r1")]);
    harness.push(settledEvent("submitted"));
    expect(harness.removals).toEqual([]);
    answer(sendAnswer());
    await sending;
    expect(harness.removals).toEqual([["r1"]]);
    expect(harness.announcements).toEqual(["References sent to Lead"]);
    expect(harness.state().pending).toBeNull();
  });

  test("an early event for another entry is dropped", async () => {
    let answer: (value: unknown) => void = () => {};
    const harness = setup(() => new Promise((resolve) => (answer = resolve)));
    await harness.controller.watch();
    const sending = harness.controller.send(AGENT, [reference("r1")]);
    harness.push({ ...settledEvent("submitted"), entry_id: "e-9" });
    answer(sendAnswer());
    await sending;
    expect(harness.removals).toEqual([]);
    expect(harness.state().pending?.isLocked).toBe(true);
  });
});

describe("the waiting list", () => {
  test("the place and the reason follow the list", async () => {
    const harness = await sentTray();
    harness.showWaitingList(["e-0", ENTRY]);
    expect(harness.state().pending?.waiting?.place).toBe(2);
    harness.showWaitingList([ENTRY]);
    expect(harness.state().pending?.waiting?.place).toBe(1);
  });

  test("an entry that left the list with no event unlocks after the grace time", async () => {
    const harness = await sentTray();
    harness.showWaitingList([]);
    expect(harness.timers).toHaveLength(1);
    expect(harness.timers[0]?.delayMs).toBe(SETTLE_GRACE_MS);
    expect(harness.state().pending?.isLocked).toBe(true);
    harness.fire();
    expect(harness.state().pending?.isLocked).toBe(false);
    expect(harness.state().outcome).toBe(OUTCOME_UNKNOWN_TEXT);
    expect(harness.announcements).toEqual([OUTCOME_UNKNOWN_TEXT]);
  });

  test("the event inside the grace time wins", async () => {
    const harness = await sentTray();
    harness.showWaitingList([]);
    harness.push(settledEvent("submitted"));
    harness.fire();
    expect(harness.removals).toEqual([["r1", "r2"]]);
    expect(harness.announcements).toEqual(["References sent to Lead"]);
  });

  test("the entry back in the list stops the grace time", async () => {
    const harness = await sentTray();
    harness.showWaitingList([]);
    harness.showWaitingList([ENTRY]);
    harness.fire();
    expect(harness.state().pending?.isLocked).toBe(true);
  });

  test("a late submitted for the kept entry id removes the references", async () => {
    const harness = await sentTray();
    harness.showWaitingList([]);
    harness.fire();
    harness.push(settledEvent("submitted"));
    expect(harness.removals).toEqual([["r1", "r2"]]);
    expect(harness.state().pending).toBeNull();
  });
});

describe("a resync", () => {
  test("unlocks at once when the entry is gone from the waiting list", async () => {
    const harness = setup((kind) =>
      kind === "agent.references.send"
        ? sendAnswer()
        : { agent_id: AGENT, entries: [] },
    );
    await harness.controller.watch();
    await harness.controller.send(AGENT, [reference("r1")]);
    harness.push({ type: "client.resync" });
    await Promise.resolve();
    await Promise.resolve();
    expect(harness.state().pending?.isLocked).toBe(false);
    expect(harness.state().outcome).toBe(OUTCOME_UNKNOWN_TEXT);
  });

  test("a new connection asks again about a locked message", async () => {
    const harness = setup((kind) =>
      kind === "agent.references.send"
        ? sendAnswer()
        : { agent_id: AGENT, entries: [] },
    );
    await harness.controller.send(AGENT, [reference("r1")]);
    harness.controller.recheckLocked();
    await Promise.resolve();
    await Promise.resolve();
    expect(harness.state().pending?.isLocked).toBe(false);
    expect(harness.state().outcome).toBe(OUTCOME_UNKNOWN_TEXT);
  });

  test("keeps the lock when the entry still waits", async () => {
    const harness = setup((kind) =>
      kind === "agent.references.send"
        ? sendAnswer()
        : { agent_id: AGENT, entries: [wireEntry(ENTRY, 1)] },
    );
    await harness.controller.watch();
    await harness.controller.send(AGENT, [reference("r1")]);
    harness.push({ type: "client.resync" });
    await Promise.resolve();
    await Promise.resolve();
    expect(harness.state().pending?.isLocked).toBe(true);
    expect(harness.state().pending?.waiting?.place).toBe(1);
  });

  test("keeps the lock when the list cannot be read", async () => {
    const harness = setup((kind) => {
      if (kind === "agent.references.send") return sendAnswer();
      throw new CoreRequestError("core_unavailable", "down");
    });
    await harness.controller.watch();
    await harness.controller.send(AGENT, [reference("r1")]);
    harness.push({ type: "client.resync" });
    await Promise.resolve();
    await Promise.resolve();
    expect(harness.state().pending?.isLocked).toBe(true);
  });
});
