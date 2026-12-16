// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { createTokenController } from "./token-controller";

function fakeClient(handler: () => unknown) {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async () => {},
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      requests.push({ kind, fields });
      return handler();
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
  return { client, requests };
}

describe("token controller", () => {
  test("it sends token.regenerate once and remembers the success", async () => {
    const { client, requests } = fakeClient(() => null);
    const controller = createTokenController(client);
    await controller.regenerate();
    expect(requests).toEqual([{ kind: "token.regenerate", fields: {} }]);
    expect(controller.snapshot).toEqual({
      isRegenerating: false,
      failure: null,
      isRegenerated: true,
    });
  });

  test("the server's refusal is kept as sent", async () => {
    const { client } = fakeClient(() => {
      throw { code: "internal", message: "the token file is not writable" };
    });
    const controller = createTokenController(client);
    await controller.regenerate();
    expect(controller.snapshot.failure).toBe("the token file is not writable");
    expect(controller.snapshot.isRegenerated).toBe(false);
  });

  test("a second press while one request runs sends nothing", async () => {
    const { client, requests } = fakeClient(() => null);
    const controller = createTokenController(client);
    const first = controller.regenerate();
    await controller.regenerate();
    await first;
    expect(requests).toHaveLength(1);
  });

  test("a new attempt clears the old result", async () => {
    const { client } = fakeClient(() => null);
    const controller = createTokenController(client);
    await controller.regenerate();
    const seen: boolean[] = [];
    controller.subscribe((snapshot) => seen.push(snapshot.isRegenerated));
    await controller.regenerate();
    expect(seen).toEqual([true, false, true]);
  });

  test("a dismissed success is gone", async () => {
    const { client } = fakeClient(() => null);
    const controller = createTokenController(client);
    await controller.regenerate();
    controller.dismissResult();
    expect(controller.snapshot.isRegenerated).toBe(false);
  });
});
