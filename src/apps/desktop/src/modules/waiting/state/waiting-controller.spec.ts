// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { createWaitingController } from "./waiting-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

function fakeClient(handler: Handler) {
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
    exportOfficeFile: async () => "cancelled",
    importOfficeFile: async () => null,
    previewOfficeImport: async () => ({ import_id: "", preview: {} }),
    confirmOfficeImport: async () => ({}),
  };
  return { client, requests, push: (event: ServerEvent) => onEvent(event) };
}

function wireList(agentId: string, texts: string[]) {
  return {
    agent_id: agentId,
    entries: texts.map((text, index) => ({
      entry_id: `e-${index}`,
      version: 1,
      place: index + 1,
      kind: "directive",
      report_kind: null,
      task_id: null,
      task_name: null,
      sender: { kind: "person", id: null, name: "" },
      accepted_at: 0,
      text,
      being_typed: false,
      editable: true,
      reason: { code: "ready" },
    })),
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

function observe(handler: Handler) {
  const fake = fakeClient(handler);
  const controller = createWaitingController(fake.client);
  void controller.watch();
  return { ...fake, controller };
}

describe("waiting controller", () => {
  test("load reads directive.waiting.list for the agent", async () => {
    const { controller, requests } = observe(() => wireList("a", ["one"]));

    await controller.load("a");

    expect(requests).toEqual([
      { kind: "directive.waiting.list", fields: { agent_id: "a" } },
    ]);
    expect(controller.snapshotOf("a").phase).toBe("ready");
    expect(controller.snapshotOf("a").entries.map((item) => item.text)).toEqual(
      ["one"],
    );
  });

  test("the first state is loading, and a failed read is the error state until retry", async () => {
    let isFailing = true;
    const { controller } = observe(() => {
      if (isFailing) {
        throw new CoreRequestError(
          "internal",
          "the waiting list could not be read: x",
        );
      }
      return wireList("a", []);
    });
    const phases: string[] = [];
    controller.subscribe("a", (snapshot) => phases.push(snapshot.phase));

    await controller.load("a");
    isFailing = false;
    await controller.retry("a");

    expect(phases).toEqual(["loading", "loading", "error", "loading", "ready"]);
  });

  test("a malformed answer is the error state", async () => {
    const { controller } = observe(() => ({ nothing: true }));
    await controller.load("a");
    expect(controller.snapshotOf("a").phase).toBe("error");
  });

  test("there is one state per agent", async () => {
    const { controller } = observe((_, fields) =>
      wireList(String(fields?.agent_id), [`text of ${fields?.agent_id}`]),
    );

    await controller.load("a");
    await controller.load("b");

    expect(controller.snapshotOf("a").entries[0].text).toBe("text of a");
    expect(controller.snapshotOf("b").entries[0].text).toBe("text of b");
  });

  test("a changed event reads again for a shown agent only", async () => {
    let texts = ["one"];
    const { controller, push, requests } = observe(() => wireList("a", texts));
    await controller.load("a");

    texts = ["one", "two"];
    push({ type: "directive.waiting.changed", agent_id: "a" });
    push({ type: "directive.waiting.changed", agent_id: "other" });
    await settle();

    expect(controller.snapshotOf("a").entries).toHaveLength(2);
    expect(requests.map((sent) => sent.fields?.agent_id)).toEqual(["a", "a"]);
  });

  test("withdraw sends the id and version, adopts the list, and announces", async () => {
    const { controller, requests } = observe((kind) =>
      kind === "directive.waiting.list"
        ? wireList("a", ["one", "two"])
        : { withdrawn: true, list: wireList("a", ["two"]) },
    );
    await controller.load("a");
    const target = controller.snapshotOf("a").entries[0];

    const isDone = await controller.withdraw("a", target);

    expect(isDone).toBe(true);
    expect(requests.at(-1)).toEqual({
      kind: "directive.waiting.withdraw",
      fields: { agent_id: "a", entry_id: "e-0", version: 1 },
    });
    expect(controller.snapshotOf("a").entries).toHaveLength(1);
    expect(controller.snapshotOf("a").announcement).toBe(
      "Withdrawn: place 1, directive from the person.",
    );
  });

  test("a refused withdraw announces the refusal and shows the fresh list", async () => {
    const { controller } = observe((kind) =>
      kind === "directive.waiting.list"
        ? wireList("a", ["one"])
        : { withdrawn: false, refusal: "changed", list: wireList("a", []) },
    );
    await controller.load("a");

    const isDone = await controller.withdraw(
      "a",
      controller.snapshotOf("a").entries[0],
    );

    expect(isDone).toBe(false);
    expect(controller.snapshotOf("a").entries).toHaveLength(0);
    expect(controller.snapshotOf("a").announcement).toBe(
      "Not done: The entry changed after the list showed it.",
    );
  });

  test("each announcement raises the count, even for the same text", async () => {
    const { controller } = observe((kind) =>
      kind === "directive.waiting.list"
        ? wireList("a", ["one"])
        : {
            withdrawn: false,
            refusal: "changed",
            list: wireList("a", ["one"]),
          },
    );
    await controller.load("a");
    const target = controller.snapshotOf("a").entries[0];
    expect(controller.snapshotOf("a").announcementCount).toBe(0);

    await controller.withdraw("a", target);
    await controller.withdraw("a", target);

    expect(controller.snapshotOf("a").announcementCount).toBe(2);
  });

  test("edit sends a blank or long text unchecked and announces the server's rule", async () => {
    const longText = "x".repeat(9_000);
    const { controller, requests } = observe((kind, fields) => {
      if (kind === "directive.waiting.list") return wireList("a", ["one"]);
      return {
        edited: false,
        refusal: "invalid",
        rule:
          fields?.text === ""
            ? "the text is blank"
            : "the text is longer than 8,192 characters",
        list: wireList("a", ["one"]),
      };
    });
    await controller.load("a");
    const target = controller.snapshotOf("a").entries[0];

    await controller.edit("a", target, "");
    expect(controller.snapshotOf("a").announcement).toBe(
      "Not done: Not saved: the text is blank",
    );
    await controller.edit("a", target, longText);
    expect(controller.snapshotOf("a").announcement).toBe(
      "Not done: Not saved: the text is longer than 8,192 characters",
    );
    expect(
      requests
        .filter((sent) => sent.kind === "directive.waiting.edit")
        .map((sent) => sent.fields?.text),
    ).toEqual(["", longText]);
  });

  test("a saved edit announces the place", async () => {
    const { controller } = observe((kind) =>
      kind === "directive.waiting.list"
        ? wireList("a", ["one"])
        : { edited: true, version: 2, list: wireList("a", ["new"]) },
    );
    await controller.load("a");

    const isDone = await controller.edit(
      "a",
      controller.snapshotOf("a").entries[0],
      "new",
    );

    expect(isDone).toBe(true);
    expect(controller.snapshotOf("a").announcement).toBe(
      "Saved the new text of place 1.",
    );
    expect(controller.snapshotOf("a").entries[0].text).toBe("new");
  });

  test("an answer with list null makes a new read", async () => {
    let texts = ["one"];
    const { controller, requests } = observe((kind) => {
      if (kind === "directive.waiting.list") return wireList("a", texts);
      texts = [];
      return { withdrawn: true, list: null };
    });
    await controller.load("a");

    await controller.withdraw("a", controller.snapshotOf("a").entries[0]);

    expect(requests.map((sent) => sent.kind)).toEqual([
      "directive.waiting.list",
      "directive.waiting.withdraw",
      "directive.waiting.list",
    ]);
    expect(controller.snapshotOf("a").entries).toHaveLength(0);
    expect(controller.snapshotOf("a").announcement).toStartWith("Withdrawn");
  });

  test("a rejected request announces its message and reads the list again", async () => {
    const { controller, requests } = observe((kind) => {
      if (kind === "directive.waiting.list") return wireList("a", ["one"]);
      throw new CoreRequestError("not_found", "no such agent");
    });
    await controller.load("a");

    const isDone = await controller.withdraw(
      "a",
      controller.snapshotOf("a").entries[0],
    );

    expect(isDone).toBe(false);
    expect(controller.snapshotOf("a").announcement).toBe(
      "Not done: no such agent",
    );
    expect(requests.at(-1)?.kind).toBe("directive.waiting.list");
  });

  test("a slow older read cannot replace a newer list", async () => {
    const resolvers: ((value: unknown) => void)[] = [];
    const { controller } = observe(
      () => new Promise((resolve) => resolvers.push(resolve)),
    );
    const first = controller.load("a");
    const second = controller.load("a");
    await settle();

    resolvers[1](wireList("a", ["new"]));
    await second;
    resolvers[0](wireList("a", ["old"]));
    await first;

    expect(controller.snapshotOf("a").entries[0].text).toBe("new");
  });

  test("a failed read behind a shown list keeps the list", async () => {
    let isFailing = false;
    const { controller, push } = observe(() => {
      if (isFailing) throw new CoreRequestError("internal", "x");
      return wireList("a", ["one"]);
    });
    await controller.load("a");

    isFailing = true;
    push({ type: "directive.waiting.changed", agent_id: "a" });
    await settle();

    expect(controller.snapshotOf("a").phase).toBe("ready");
    expect(controller.snapshotOf("a").entries[0].text).toBe("one");
  });

  test("the answer of an older action cannot replace the list of a newer one", async () => {
    const resolvers: ((value: unknown) => void)[] = [];
    const { controller } = observe((kind) =>
      kind === "directive.waiting.list"
        ? wireList("a", ["one", "two"])
        : new Promise((resolve) => resolvers.push(resolve)),
    );
    await controller.load("a");
    const [first, second] = controller.snapshotOf("a").entries;
    const older = controller.withdraw("a", first);
    const newer = controller.withdraw("a", second);
    await settle();

    resolvers[1]({ withdrawn: true, list: wireList("a", []) });
    await newer;
    resolvers[0]({ withdrawn: true, list: wireList("a", ["two"]) });
    await older;

    expect(controller.snapshotOf("a").entries).toEqual([]);
  });
});
