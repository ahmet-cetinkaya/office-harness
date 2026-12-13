// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import { compactionServiceOf } from "./compaction-service";

const VIEW = {
  rule: { share_level: 70, daily_time: null },
  command_offered: true,
  share_offered: true,
  level_state: "armed",
  waiting_place: null,
  runs: [],
};

function fakeClient() {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  const listeners: ((event: ServerEvent) => void)[] = [];
  const client = {
    sendRequest: async (kind: string, fields?: Record<string, unknown>) => {
      requests.push({ kind, fields });
      return kind === "compaction.compact_now"
        ? { run_id: 1, outcome: "waiting", reason: null, view: VIEW }
        : VIEW;
    },
    watchEvents: async (listener: (event: ServerEvent) => void) => {
      listeners.push(listener);
    },
  } as unknown as CoreClient;
  return { client, requests, listeners };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("compaction service", () => {
  test("the three requests carry the contract fields", async () => {
    const { client, requests } = fakeClient();
    const service = compactionServiceOf(client);
    await service.get("a1");
    await service.setRule("a1", { share_level: 70, daily_time: null });
    const result = await service.compactNow("a1");
    expect(requests).toEqual([
      { kind: "compaction.get", fields: { agent_id: "a1" } },
      {
        kind: "compaction.set_rule",
        fields: { agent_id: "a1", share_level: 70, daily_time: null },
      },
      { kind: "compaction.compact_now", fields: { agent_id: "a1" } },
    ]);
    expect(result.outcome).toBe("waiting");
    expect(result.view.rule.share_level).toBe(70);
  });

  test("the service of a client is shared and listens once", async () => {
    const { client, listeners } = fakeClient();
    const first = compactionServiceOf(client);
    expect(compactionServiceOf(client)).toBe(first);
    first.watch("a1", () => {});
    first.watch("a2", () => {});
    await settle();
    expect(listeners).toHaveLength(1);
  });

  test("a watch reads again on a change of its agent only", async () => {
    const { client, requests, listeners } = fakeClient();
    const seen: unknown[] = [];
    const stop = compactionServiceOf(client).watch("a1", (view) =>
      seen.push(view),
    );
    await settle();
    expect(seen).toHaveLength(1);

    listeners[0]({ type: "compaction.changed", agent_id: "a2" });
    await settle();
    expect(seen).toHaveLength(1);

    listeners[0]({ type: "compaction.changed", agent_id: "a1" });
    await settle();
    expect(seen).toHaveLength(2);

    stop();
    listeners[0]({ type: "compaction.changed", agent_id: "a1" });
    await settle();
    expect(seen).toHaveLength(2);
    expect(requests.every((request) => request.kind === "compaction.get")).toBe(
      true,
    );
  });
});
