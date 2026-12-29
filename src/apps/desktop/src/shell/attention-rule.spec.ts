// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../core/api";
import { createNeedsYouController } from "../modules/needs-you";
import {
  createNotificationController,
  type OsNotificationService,
} from "../modules/notification";
import {
  initialWindowState,
  openAgent,
  selectAgent,
  showAgentTab,
  terminalAgentId,
  type WindowState,
} from "./window-state";

const AGENT = "agent-ada";
const NOTIFICATION = "n-1";

/** One client for both controllers: every event reaches every watcher. */
function fakeClient() {
  const watchers: Array<(event: ServerEvent) => void> = [];
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async (callback) => {
      watchers.push(callback);
    },
    watchTerminalFrames: async () => {},
    sendRequest: async () => undefined,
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
  return {
    client,
    push: (event: ServerEvent) => watchers.forEach((watch) => watch(event)),
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

async function attentionEvent(state: WindowState, isFocused: boolean) {
  const { client, push } = fakeClient();
  const shown: string[] = [];
  const os: OsNotificationService = {
    isAllowed: async () => true,
    show: async (_agentId, _title, body) => {
      shown.push(body);
      return null;
    },
    onTap: async () => {},
  };
  const needsYou = createNeedsYouController(client);
  const notifications = createNotificationController(
    client,
    os,
    () => terminalAgentId(state),
    () => isFocused,
    needsYou.hideOrigin,
    needsYou.showOrigin,
  );
  await Promise.all([needsYou.watch(), notifications.watch()]);

  push({
    type: "notification.created",
    notification: {
      id: NOTIFICATION,
      agent_id: AGENT,
      agent_name: "Ada",
      event: "exited",
      created_at: 1_000,
      read_at: null,
    },
  });
  push({
    type: "needs_you.changed",
    items: [
      {
        agent_id: AGENT,
        kind: "exited",
        first_event_at: 1_000,
        origin_notification_id: NOTIFICATION,
      },
    ],
  });
  await settle();
  return { items: needsYou.snapshot.items.length, banners: shown.length };
}

describe("the attention rule reads the window", () => {
  const opened = openAgent(initialWindowState(), AGENT);

  test("an event for the agent whose Terminal tab shows, in the focused window, adds no item and no OS notification", async () => {
    expect(await attentionEvent(opened, true)).toEqual({
      items: 0,
      banners: 0,
    });
  });

  test("the Details tab adds the item and the OS notification", async () => {
    const onDetails = showAgentTab(opened, "details");
    expect(await attentionEvent(onDetails, true)).toEqual({
      items: 1,
      banners: 1,
    });
  });

  test("an agent that was only selected adds the item", async () => {
    const selected = selectAgent(initialWindowState(), AGENT);
    const onDetails = showAgentTab(selected, "details");
    expect(await attentionEvent(onDetails, true)).toEqual({
      items: 1,
      banners: 1,
    });
  });

  test("a window without the system focus adds the item and the OS notification", async () => {
    expect(await attentionEvent(opened, false)).toEqual({
      items: 1,
      banners: 1,
    });
  });

  test("another agent's Terminal tab does not hide this agent's item", async () => {
    const other = openAgent(initialWindowState(), "agent-bob");
    expect(await attentionEvent(other, true)).toEqual({
      items: 1,
      banners: 1,
    });
  });
});
