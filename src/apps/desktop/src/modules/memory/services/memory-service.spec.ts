// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { INITIAL_CHECKS } from "../models/memory-checks";
import { createMemoryService } from "./memory-service";

const TEAM = { kind: "team", id: "team-1" } as const;

/** The answer to `memory.list` of an empty memory, with these checks. */
function serviceWithChecks(checks: Record<string, unknown>) {
  const page = {
    items: [],
    counts: { active: 0, waiting: 0, needs_look: 0, archived: 0, rejected: 0 },
    checks,
    review: null,
    newest_change: 0,
    revision: 0,
    next: null,
  };
  const client = { sendRequest: async () => page } as unknown as CoreClient;
  return createMemoryService(client);
}

describe("the list of a memory", () => {
  test("an office without the daily check gives the checks that nobody set", async () => {
    const service = serviceWithChecks({ last_check_at: null });

    expect((await service.list(TEAM)).checks).toEqual(INITIAL_CHECKS);
  });

  test("what the office says about the checks stays", async () => {
    const checks = {
      daily_check: false,
      last_check_at: 1_700_000_000_000,
      sources_checked: false,
      is_near_cap: true,
      weekly_review: null,
    };

    expect((await serviceWithChecks(checks).list(TEAM)).checks).toEqual(checks);
  });
});
