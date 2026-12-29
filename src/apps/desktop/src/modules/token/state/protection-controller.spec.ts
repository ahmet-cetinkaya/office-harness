// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import { createProtectionController } from "./protection-controller";

function fakeClient(answer: () => unknown) {
  const requests: string[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async (listener) => {
      onEvent = listener;
    },
    watchTerminalFrames: async () => {},
    sendRequest: async (kind) => {
      requests.push(kind);
      return answer();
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
  return { client, requests, send: (event: ServerEvent) => onEvent(event) };
}

describe("protection controller", () => {
  test("it reads the state once on load", async () => {
    const { client, requests } = fakeClient(() => ({
      state: "hidden_file_reads",
      reason: null,
    }));
    const controller = createProtectionController(client);
    expect(controller.view).toEqual({ kind: "loading" });

    await controller.load();

    expect(requests).toEqual(["office.protection"]);
    expect(controller.view).toEqual({
      kind: "read",
      protection: { state: "hidden_file_reads", reason: null },
    });
  });

  test("a refused or a wrong answer is a failed read, and Retry reads again", async () => {
    let answers = 0;
    const { client, requests } = fakeClient(() => {
      answers += 1;
      if (answers === 1) throw new Error("no state");
      if (answers === 2) return { state: "unknown" };
      return { state: "no_session", reason: null };
    });
    const controller = createProtectionController(client);

    await controller.load();
    expect(controller.view).toEqual({ kind: "failed" });
    await controller.load();
    expect(controller.view).toEqual({ kind: "failed" });
    await controller.load();

    expect(requests).toHaveLength(3);
    expect(controller.view).toEqual({
      kind: "read",
      protection: { state: "no_session", reason: null },
    });
  });

  test("a refused look for the shared service counts as no service", async () => {
    let answers = 0;
    const { client, requests } = fakeClient(() => {
      answers += 1;
      if (answers === 1) return { runs: true };
      throw new Error("no answer");
    });
    const controller = createProtectionController(client);

    expect(await controller.isSharedServiceRunning()).toBe(true);
    expect(await controller.isSharedServiceRunning()).toBe(false);
    expect(requests).toEqual([
      "office.shared_service",
      "office.shared_service",
    ]);
  });

  test("each protection.changed event replaces the state", async () => {
    const { client, send } = fakeClient(() => null);
    const controller = createProtectionController(client);
    const seen: string[] = [];
    controller.subscribe((view) => seen.push(view.kind));
    await controller.watch();

    send({
      type: "protection.changed",
      state: "not_hidden",
      reason: "the move did not finish",
    });
    send({ type: "agent.status", state: "no_session", reason: null });

    expect(controller.view).toEqual({
      kind: "read",
      protection: { state: "not_hidden", reason: "the move did not finish" },
    });
    expect(seen).toEqual(["loading", "read"]);
  });
});
