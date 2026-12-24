// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, setSystemTime, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import type { NeedsYouItem } from "../models/needs-you";
import { createNeedsYouController } from "./needs-you-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

function fakeClient(handler: Handler = () => ({ items: [] })) {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async (callback) => {
      onEvent = callback;
    },
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      requests.push({ kind, fields });
      return handler(kind, fields);
    },
    startServer: async () => {},
    registerLoginStart: async () => {},
    loginStartStatus: async () => false,
    retryConnection: async () => {},
    exportTemplatesFile: async () => "cancelled",
    importTemplatesFile: async () => null,
    exportOfficeFile: async () => null,
    importOfficeFile: async () => null,
    previewOfficeImport: async () => ({ import_id: "", preview: {} }),
    confirmOfficeImport: async () => ({}),
  };
  return { client, requests, push: (event: ServerEvent) => onEvent(event) };
}

function item(agentId: string, origin: string | null = null): NeedsYouItem {
  return {
    agent_id: agentId,
    kind: "bell",
    detail: null,
    first_event_at: 1_000,
    latest_at: 1_000,
    origin_notification_id: origin,
    report: null,
  };
}

function question(
  agentId: string,
  reportId: string,
  origin: string | null = null,
): NeedsYouItem {
  return {
    ...item(agentId, origin),
    kind: "report",
    report: {
      id: reportId,
      kind: "question",
      text: "Which branch?",
      at: 1_000,
      choices: [],
      document: null,
    },
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
const allKnown = () => true;

function observe(client: CoreClient, onAnswered: () => void = () => {}) {
  const controller = createNeedsYouController(client, onAnswered);
  let last = controller.snapshot;
  controller.subscribe((next) => (last = next));
  void controller.watch();
  return { controller, state: () => last };
}

describe("needs-you controller", () => {
  test("load reads needs_you.list in the server's order and announces nothing", async () => {
    const { client, requests } = fakeClient(() => ({
      items: [item("b"), item("a")],
    }));
    const { controller, state } = observe(client);

    await controller.load();

    expect(requests.map((sent) => sent.kind)).toEqual(["needs_you.list"]);
    expect(state().items.map((entry) => entry.agent_id)).toEqual(["b", "a"]);
    expect(state().announcement).toBeNull();
  });

  test("a changed event replaces the list and announces the count change once", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();

    push({ type: "needs_you.changed", items: [item("a")] });
    expect(state().announcement).toBe("Needs you: 1 agent");

    push({ type: "needs_you.changed", items: [item("a")] });
    expect(state().announcement).toBe("Needs you: 1 agent");
    expect(state().items).toHaveLength(1);
  });

  test("an item whose origin was read on arrival never shows or counts", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();

    controller.hideOrigin("n1");
    push({ type: "needs_you.changed", items: [item("a", "n1")] });

    expect(state().items).toEqual([]);
    expect(state().announcement).toBeNull();

    // The server removed the item on the read; the hide is forgotten.
    push({ type: "needs_you.changed", items: [] });
    push({ type: "needs_you.changed", items: [item("a", "n1")] });

    expect(state().items).toHaveLength(1);
  });

  test("a coalesced item with no origin always shows", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    controller.hideOrigin("n1");

    push({ type: "needs_you.changed", items: [item("a", null)] });

    expect(state().items).toHaveLength(1);
  });

  test("the top press takes the first item at once, so a second press takes the next", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();
    push({ type: "needs_you.changed", items: [item("a"), item("b")] });

    expect(controller.takeTop(allKnown)).toBe("a");
    expect(controller.takeTop(allKnown)).toBe("b");

    expect(state().items).toEqual([]);
    expect(controller.takeTop(allKnown)).toBeNull();
    expect(state().announcement).toBe("No agent needs you");
  });

  test("the top press leaves a question in the list and opens the next item", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();
    push({
      type: "needs_you.changed",
      items: [question("a", "r1"), item("b"), question("c", "r2")],
    });

    const opened = [1, 2, 3, 4].map(() => controller.takeTop(allKnown));

    expect(opened).toEqual(["a", "b", "c", "a"]);
    expect(state().items.map((entry) => entry.agent_id)).toEqual(["a", "c"]);
  });

  test("the top press opens a newer question of an agent before it starts again", async () => {
    const { client, push } = fakeClient();
    const { controller } = observe(client);
    await controller.load();
    push({
      type: "needs_you.changed",
      items: [question("a", "r1"), question("b", "r2")],
    });
    controller.takeTop(allKnown);
    controller.takeTop(allKnown);

    push({
      type: "needs_you.changed",
      items: [question("a", "r1"), question("b", "r3")],
    });

    expect(controller.takeTop(allKnown)).toBe("b");
  });

  test("a question whose origin was read on arrival still shows", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();

    controller.hideOrigin("n1");
    push({ type: "needs_you.changed", items: [question("a", "r1", "n1")] });

    expect(state().items).toHaveLength(1);
  });

  test("the top press skips an agent that no longer exists", async () => {
    const { client, push } = fakeClient();
    const { controller } = observe(client);
    await controller.load();
    push({ type: "needs_you.changed", items: [item("gone"), item("b")] });

    expect(controller.takeTop((agentId) => agentId !== "gone")).toBe("b");
  });

  test("a dismiss removes the item at once and sends the agent id", async () => {
    const { client, requests, push } = fakeClient();
    const { controller, state } = observe(client);
    await controller.load();
    push({ type: "needs_you.changed", items: [item("a"), item("b")] });

    const failure = await controller.dismiss("a");

    expect(failure).toBeNull();
    expect(state().items.map((entry) => entry.agent_id)).toEqual(["b"]);
    expect(requests.at(-1)).toEqual({
      kind: "needs_you.dismiss",
      fields: { agent_id: "a" },
    });
  });

  test("a refused dismiss reads the list again and returns the refusal", async () => {
    const list = { items: [item("a")] };
    const { client } = fakeClient((kind) => {
      if (kind === "needs_you.dismiss") {
        throw { code: "internal", message: "the item could not be removed" };
      }
      return list;
    });
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.dismiss("a");

    expect(failure).toBe("the item could not be removed");
    expect(state().items).toHaveLength(1);
  });

  test("a dismiss of an item that is already gone is no failure", async () => {
    const { client } = fakeClient((kind) => {
      if (kind === "needs_you.dismiss") {
        throw { code: "not_found", message: "no needs-you item" };
      }
      return { items: [] };
    });
    const { controller } = observe(client);

    expect(await controller.dismiss("a")).toBeNull();
  });

  test("the tick moves the clock and keeps the announcement", async () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    push({ type: "needs_you.changed", items: [item("a")] });
    const before = state().now;
    const stop = controller.startTicking(5);

    await new Promise((resolve) => setTimeout(resolve, 30));
    stop();

    expect(state().now).toBeGreaterThan(before);
    expect(state().announcement).toBe("Needs you: 1 agent");
  });

  test("a resync reads the list again", async () => {
    const { client, requests, push } = fakeClient();
    observe(client);

    push({ type: "client.resync" });
    await settle();

    expect(requests.map((sent) => sent.kind)).toEqual(["needs_you.list"]);
  });

  test("a resync from three items to one speaks no stale count", async () => {
    const { client, push } = fakeClient(() => ({ items: [item("a")] }));
    const { controller, state } = observe(client);
    push({
      type: "needs_you.changed",
      items: [item("a"), item("b"), item("c")],
    });
    expect(state().announcement).toBe("Needs you: 3 agents");

    await controller.load();

    expect(state().items).toHaveLength(1);
    expect(state().announcement).toBeNull();
  });

  test("an item that the origin hide covered shows again when the read failed", () => {
    const { client, push } = fakeClient();
    const { controller, state } = observe(client);
    controller.hideOrigin("n1");
    push({ type: "needs_you.changed", items: [item("a", "n1")] });
    expect(state().items).toEqual([]);

    controller.showOrigin("n1");

    expect(state().items).toHaveLength(1);
  });

  describe("a taken item", () => {
    test("stays out when a list that still has it arrives before the server handled the read", () => {
      const { client, push } = fakeClient();
      const { controller, state } = observe(client);
      push({ type: "needs_you.changed", items: [item("a"), item("b")] });

      controller.takeTop(allKnown);
      push({ type: "needs_you.changed", items: [item("a"), item("b")] });

      expect(state().items.map((entry) => entry.agent_id)).toEqual(["b"]);
      expect(controller.takeTop(allKnown)).toBe("b");
    });

    test("comes back as a new item once a server list had dropped it", () => {
      const { client, push } = fakeClient();
      const { controller, state } = observe(client);
      push({ type: "needs_you.changed", items: [item("a")] });
      controller.takeTop(allKnown);

      push({ type: "needs_you.changed", items: [] });
      push({ type: "needs_you.changed", items: [item("a")] });

      expect(state().items).toHaveLength(1);
    });

    test("shows again after the timeout when the server never dropped it", () => {
      const { client, push } = fakeClient();
      const { controller, state } = observe(client);
      push({ type: "needs_you.changed", items: [item("a")] });
      controller.takeTop(allKnown);
      push({ type: "needs_you.changed", items: [item("a")] });
      const stop = controller.startTicking(5);

      setSystemTime(Date.now() + 60_000);
      return new Promise<void>((resolve) =>
        setTimeout(() => {
          stop();
          setSystemTime();
          expect(state().items).toHaveLength(1);
          resolve();
        }, 30),
      );
    });
  });
});

describe("needs-you answers", () => {
  const SHOWN = { reportId: "r1", eventId: "e1" };
  const offeredAll = () => true;

  test("a send names the agent, the text as typed, and the shown item state", async () => {
    const { client, requests } = fakeClient();
    const { controller } = observe(client);

    const outcome = await controller.answer("a", "use  B\n", SHOWN, offeredAll);

    expect(outcome.kind).toBe("sent");
    expect(requests).toEqual([
      {
        kind: "needs_you.answer",
        fields: {
          agent_id: "a",
          text: "use  B\n",
          report_id: "r1",
          event_id: "e1",
        },
      },
    ]);
  });

  test("a taken answer reloads the notifications once and drops the draft", async () => {
    const { client } = fakeClient();
    let reloads = 0;
    const { controller } = observe(client, () => (reloads += 1));
    controller.setDraft("a", "use B");

    await controller.answer("a", "use B", SHOWN, offeredAll);

    expect(reloads).toBe(1);
    expect(controller.draftOf("a")).toBe("");
  });

  test("a Refused error gives its message, keeps the draft, and reloads nothing", async () => {
    const reason =
      "an answer waits for this agent; edit or withdraw it in the waiting list";
    const { client } = fakeClient((kind) => {
      if (kind === "needs_you.answer") {
        throw { code: "refused", message: reason };
      }
      return { items: [] };
    });
    let reloads = 0;
    const { controller } = observe(client, () => (reloads += 1));
    controller.setDraft("a", "use B");

    const outcome = await controller.answer("a", "use B", SHOWN, offeredAll);

    expect(outcome).toEqual({ kind: "refused", message: reason });
    expect(controller.draftOf("a")).toBe("use B");
    expect(reloads).toBe(0);
  });

  test("a draft is kept per agent, and an empty text takes it away", () => {
    const { controller } = observe(fakeClient().client);

    controller.setDraft("a", "one");
    controller.setDraft("b", "two");
    controller.setDraft("b", "");

    expect(controller.draftOf("a")).toBe("one");
    expect(controller.draftOf("b")).toBe("");
  });

  describe("focus after a send", () => {
    async function sendFrom(agentId: string, offered: string[]) {
      const { client, push } = fakeClient();
      const { controller } = observe(client);
      push({
        type: "needs_you.changed",
        items: [item("a"), item("b"), item("c")],
      });
      return controller.answer(agentId, "x", SHOWN, (id) =>
        offered.includes(id),
      );
    }

    test("moves to the Answer action of the next item", async () => {
      expect(await sendFrom("a", ["b", "c"])).toEqual({
        kind: "sent",
        focusAgentId: "b",
      });
    });

    test("skips an item that offers no Answer", async () => {
      expect(await sendFrom("a", ["c"])).toEqual({
        kind: "sent",
        focusAgentId: "c",
      });
    });

    test("falls to the heading when no later item offers Answer", async () => {
      expect(await sendFrom("c", ["a", "b"])).toEqual({
        kind: "sent",
        focusAgentId: null,
      });
      expect(await sendFrom("a", [])).toEqual({
        kind: "sent",
        focusAgentId: null,
      });
    });
  });
});

describe("confirmation items", () => {
  const confirmation = {
    kind: "confirmation",
    item_id: "i1",
    asker_id: "a1",
    asker_name: "Ada",
    action: "archive_agent",
    state: "open",
    created_at: 5,
  };

  test("the list and the event carry confirmations beside the agent items", async () => {
    const fake = fakeClient(() => ({
      items: [{ ...item("b"), first_event_at: 1 }, confirmation],
    }));
    const { controller, state } = observe(fake.client);
    await controller.load();

    expect(state().items.map((each) => each.agent_id)).toEqual(["b"]);
    expect(state().confirmations.map((each) => each.itemId)).toEqual(["i1"]);

    fake.push({ type: "needs_you.changed", items: [] } as ServerEvent);
    expect(state().confirmations).toEqual([]);
  });

  test("a decision sends the item and the choice, and the item stays", async () => {
    const fake = fakeClient((kind) =>
      kind === "needs_you.confirm"
        ? { state: "accepted" }
        : { items: [confirmation] },
    );
    const { controller, state } = observe(fake.client);
    await controller.load();

    expect(await controller.confirm("i1", true)).toEqual({
      kind: "decided",
      state: "accepted",
      reason: null,
    });
    expect(
      fake.requests.find((request) => request.kind === "needs_you.confirm")
        ?.fields,
    ).toEqual({ item_id: "i1", accept: true });
    expect(state().confirmations).toHaveLength(1);
  });

  test("a new confirmation changes the announced count", async () => {
    const fake = fakeClient(() => ({ items: [] }));
    const { controller, state } = observe(fake.client);
    await controller.load();

    fake.push({
      type: "needs_you.changed",
      items: [confirmation],
    } as ServerEvent);
    expect(state().announcement).toBe("Needs you: 1 agent");

    fake.push({ type: "needs_you.changed", items: [] } as ServerEvent);
    expect(state().announcement).toBe("Needs you is empty");
  });

  test("a refusal returns the server's words", async () => {
    const fake = fakeClient((kind) => {
      if (kind === "needs_you.confirm") throw new Error("refused");
      return { items: [confirmation] };
    });
    const { controller } = observe(fake.client);

    const outcome = await controller.confirm("i1", false);
    expect(outcome.kind).toBe("refused");
  });
});
