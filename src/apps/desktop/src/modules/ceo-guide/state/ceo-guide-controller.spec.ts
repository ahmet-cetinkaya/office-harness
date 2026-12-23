// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import {
  RULE_BLANK,
  RULE_TOO_LONG,
  type CeoGuideView,
} from "../models/ceo-guide";
import { createCeoGuideController } from "./ceo-guide-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

const DEFAULT_TEXT = "The default guide.";

function viewOf(change: Partial<CeoGuideView> = {}): CeoGuideView {
  return {
    source: "default",
    text: DEFAULT_TEXT,
    length: DEFAULT_TEXT.length,
    saved_at: null,
    has_newer_default: false,
    default_text: DEFAULT_TEXT,
    ...change,
  };
}

function customView(text: string): CeoGuideView {
  return viewOf({ source: "custom", text, length: text.length, saved_at: 1 });
}

function fakeClient(handler: Handler) {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async () => {},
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
  return { client, requests };
}

async function loaded(handler: Handler) {
  const { client, requests } = fakeClient(handler);
  const controller = createCeoGuideController(client);
  await controller.load();
  return { controller, requests };
}

function approved(controller: ReturnType<typeof createCeoGuideController>) {
  controller.requestEdit();
  controller.approveEdit();
}

describe("ceo guide controller", () => {
  test("a load gives the view and asks for nothing else", async () => {
    const { controller, requests } = await loaded(() => viewOf());
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.view).toEqual(viewOf());
    expect(requests).toEqual([{ kind: "ceo_guide.get", fields: {} }]);
  });

  test("a failed load shows the reason, and a retry reads again", async () => {
    let isFailing = true;
    const { controller } = await loaded(() => {
      if (isFailing) throw { code: "failed", message: "The office is down." };
      return viewOf();
    });
    expect(controller.snapshot.phase).toBe("failed");
    expect(controller.snapshot.failure).toBe("The office is down.");
    isFailing = false;
    await controller.load();
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.failure).toBeNull();
  });

  test("Edit asks first: the text stays read-only until the approval", async () => {
    const { controller } = await loaded(() => viewOf());
    controller.requestEdit();
    expect(controller.snapshot.phase).toBe("approving");
    controller.changeDraft("typed");
    expect(controller.snapshot.draft).toBe("");
  });

  test("Cancel in the approval changes nothing", async () => {
    const { controller } = await loaded(() => viewOf());
    controller.requestEdit();
    controller.cancelApproval();
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.view).toEqual(viewOf());
  });

  test("the approval opens the field on the guide in force", async () => {
    const { controller } = await loaded(() => viewOf());
    approved(controller);
    expect(controller.snapshot.phase).toBe("editing");
    expect(controller.snapshot.draft).toBe(DEFAULT_TEXT);
  });

  test("Save sends the draft and returns to reading with the answered view", async () => {
    const { controller, requests } = await loaded((kind, fields) =>
      kind === "ceo_guide.save" ? customView(String(fields?.text)) : viewOf(),
    );
    approved(controller);
    controller.changeDraft("My guide.");
    await controller.save();
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.view).toEqual(customView("My guide."));
    expect(requests.at(-1)).toEqual({
      kind: "ceo_guide.save",
      fields: { text: "My guide." },
    });
  });

  test("a draft that breaks a rule names it and sends nothing", async () => {
    const { controller, requests } = await loaded(() => viewOf());
    approved(controller);
    controller.changeDraft("a".repeat(4001));
    expect(controller.snapshot.problem).toBe(RULE_TOO_LONG);
    await controller.save();
    controller.changeDraft("  ");
    expect(controller.snapshot.problem).toBe(RULE_BLANK);
    await controller.save();
    expect(requests.map((request) => request.kind)).toEqual(["ceo_guide.get"]);
    expect(controller.snapshot.phase).toBe("editing");
  });

  test("a refusal of the office stays in editing with the rule and the text", async () => {
    const { controller } = await loaded((kind) => {
      if (kind === "ceo_guide.save")
        throw { code: "invalid", message: "A guide cannot be blank" };
      return viewOf();
    });
    approved(controller);
    controller.changeDraft("Text the office refuses.");
    await controller.save();
    expect(controller.snapshot.phase).toBe("editing");
    expect(controller.snapshot.problem).toBe("A guide cannot be blank");
    expect(controller.snapshot.draft).toBe("Text the office refuses.");
    expect(controller.snapshot.view).toEqual(viewOf());
  });

  test("a failed save keeps the earlier view and gives the failure text", async () => {
    const { controller } = await loaded((kind) => {
      if (kind === "ceo_guide.save")
        throw { code: "failed", message: "The office is busy." };
      return viewOf();
    });
    approved(controller);
    controller.changeDraft("Text.");
    await controller.save();
    expect(controller.snapshot.phase).toBe("editing");
    expect(controller.snapshot.failure).toBe("The office is busy.");
    expect(controller.snapshot.view).toEqual(viewOf());
  });

  test("Cancel in editing drops the approval, so the next Edit asks again", async () => {
    const { controller } = await loaded(() => viewOf());
    approved(controller);
    controller.changeDraft("Half done.");
    controller.cancelEdit();
    expect(controller.snapshot.phase).toBe("reading");
    controller.changeDraft("Typed with no approval.");
    expect(controller.snapshot.draft).toBe("Half done.");
    controller.requestEdit();
    expect(controller.snapshot.phase).toBe("approving");
  });

  test("a saved guide needs a new approval for the next edit", async () => {
    const { controller } = await loaded((kind, fields) =>
      kind === "ceo_guide.save" ? customView(String(fields?.text)) : viewOf(),
    );
    approved(controller);
    controller.changeDraft("Saved.");
    await controller.save();
    controller.requestEdit();
    expect(controller.snapshot.phase).toBe("approving");
  });

  test("Reset is off for a default guide and asks for a custom one", async () => {
    const defaults = await loaded(() => viewOf());
    defaults.controller.requestReset();
    expect(defaults.controller.snapshot.phase).toBe("reading");

    const custom = await loaded(() => customView("Mine."));
    custom.controller.requestReset();
    expect(custom.controller.snapshot.phase).toBe("confirmingReset");
    custom.controller.cancelReset();
    expect(custom.controller.snapshot.view).toEqual(customView("Mine."));
  });

  test("Reset restores the default view", async () => {
    const { controller, requests } = await loaded((kind) =>
      kind === "ceo_guide.reset" ? viewOf() : customView("Mine."),
    );
    controller.requestReset();
    await controller.confirmReset();
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.view).toEqual(viewOf());
    expect(requests.at(-1)?.kind).toBe("ceo_guide.reset");
  });

  test("a failed reset keeps the custom view and gives the failure text", async () => {
    const { controller } = await loaded((kind) => {
      if (kind === "ceo_guide.reset")
        throw { code: "failed", message: "The office is busy." };
      return customView("Mine.");
    });
    controller.requestReset();
    await controller.confirmReset();
    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.failure).toBe("The office is busy.");
    expect(controller.snapshot.view).toEqual(customView("Mine."));
  });

  test("a subscriber gets the snapshot at once and each change", async () => {
    const { controller } = await loaded(() => viewOf());
    const phases: string[] = [];
    const unsubscribe = controller.subscribe((snapshot) =>
      phases.push(snapshot.phase),
    );
    controller.requestEdit();
    unsubscribe();
    controller.cancelApproval();
    expect(phases).toEqual(["reading", "approving"]);
  });
});

describe("a change of a secret", () => {
  async function watched(texts: string[]) {
    const { client, requests } = fakeClient((kind) =>
      kind === "ceo_guide.get" ? customView(texts.shift() ?? "") : {},
    );
    let push: (event: ServerEvent) => void = () => {};
    client.watchEvents = async (listener) => {
      push = listener;
    };
    const controller = createCeoGuideController(client);
    await controller.watch();
    await controller.load();
    const secretChanges = async (): Promise<void> => {
      push({ type: "secret.changed", cause: "saved" });
      await Promise.resolve();
      await Promise.resolve();
    };
    return { controller, requests, secretChanges };
  }

  test("reads the guide again while the person reads it", async () => {
    const { controller, secretChanges } = await watched(["old", "new"]);

    await secretChanges();

    expect(controller.snapshot.phase).toBe("reading");
    expect(controller.snapshot.view?.text).toBe("new");
  });

  test("keeps the typed text, and reads the guide after the edit", async () => {
    const { controller, requests, secretChanges } = await watched([
      "old",
      "new",
    ]);
    controller.requestEdit();
    controller.approveEdit();
    controller.changeDraft("typed");

    await secretChanges();
    expect(controller.snapshot.draft).toBe("typed");
    expect(requests).toHaveLength(1);

    controller.cancelEdit();
    await Promise.resolve();
    await Promise.resolve();
    expect(controller.snapshot.view?.text).toBe("new");
  });
});
