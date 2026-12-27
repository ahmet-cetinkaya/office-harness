// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, LastPlace } from "../../agent";
import type { HoldState } from "../../hold";
import type { OrganizationRow } from "./organization-tree";
import {
  agentRowName,
  archivedPlaceText,
  countsText,
  holdMark,
  placeRowName,
} from "./row-text";

const AGENT: Agent = {
  id: "a",
  name: "web-2",
  command: "claude",
  working_folder: "/work",
  project_id: "p-web",
  machine_id: "m",
  status: "working",
  created_at: 1,
  last_line: null,
};

function holdsOf(...agentIds: string[]): HoldState {
  return {
    office: null,
    agents: agentIds.map((agentId) => ({
      agent_id: agentId,
      set_by: "user",
      since: 1,
    })),
  };
}

describe("organization row text", () => {
  test("says the counts, leaving out a zero part but the agents", () => {
    expect(countsText({ agents: 6, running: 4, needsYou: 1 })).toBe(
      "6 agents, 4 running, 1 needs you",
    );
    expect(countsText({ agents: 1, running: 0, needsYou: 0 })).toBe("1 agent");
    expect(countsText({ agents: 0, running: 0, needsYou: 0 })).toBe("0 agents");
  });

  test("marks an agent's own hold, else the nearest held agent above it", () => {
    const parents: Record<string, string | null> = {
      temp: "member",
      member: "lead",
      lead: "ceo",
      ceo: null,
    };
    const parentOf = (agentId: string) => parents[agentId] ?? null;
    const nameOf = (agentId: string) => `${agentId}-name`;

    expect(holdMark("member", holdsOf("member"), parentOf, nameOf)).toBe(
      "On hold",
    );
    expect(holdMark("temp", holdsOf("lead", "ceo"), parentOf, nameOf)).toBe(
      "held by lead-name",
    );
    expect(holdMark("temp", holdsOf(), parentOf, nameOf)).toBeNull();
  });

  test("names an agent row with its visible text first, then its role, latest event, and parent", () => {
    expect(
      agentRowName({
        agent: AGENT,
        place: "member",
        isStopping: false,
        holdMark: "held by api-lead",
        needsYouEvent: "asks permission",
        parentName: "api-lead",
        otherProjectName: "docs",
        secondLine: "Task given 5 min ago: fix the cart",
        archived: null,
      }),
    ).toBe(
      "web-2, project: docs, working, held by api-lead, needs you, Task given 5 min ago: fix the cart, member, latest event: asks permission, parent api-lead",
    );
  });

  test("names a kept-awake agent row with its keep-awake text right after the status (0088)", () => {
    expect(
      agentRowName({
        agent: AGENT,
        place: "ceo",
        isStopping: false,
        holdMark: null,
        needsYouEvent: null,
        parentName: null,
        otherProjectName: null,
        secondLine: null,
        keepAwakeText: "stopped by you",
        archived: null,
      }),
    ).toBe("web-2, CEO, working, stopped by you");
  });

  test("names a place row with its kind, name, and counts", () => {
    const row = {
      kind: "team",
      name: "web",
      counts: { agents: 2, running: 1, needsYou: 0 },
    } as OrganizationRow;

    expect(placeRowName(row)).toBe("Team web, 2 agents, 1 running");
    expect(placeRowName({ ...row, hasNoLead: true })).toBe(
      "Team web, no lead, 2 agents, 1 running",
    );
    expect(placeRowName(row, "memory: 3 new")).toBe(
      "Team web, 2 agents, 1 running, memory: 3 new",
    );
  });

  test("names the Archived group with its name and the number as text (SPEC accessibility)", () => {
    const row = {
      kind: "archived",
      name: "Archived",
      counts: { agents: 3, running: 0, needsYou: 0 },
    } as OrganizationRow;

    expect(placeRowName(row)).toBe("Archived, 3 agents");
  });

  test("names an archived agent row with 'archived' as its status, its last place, and the date (0040/FR-008 with 0044/FR-005)", () => {
    expect(
      agentRowName({
        agent: AGENT,
        place: "lead",
        isStopping: false,
        holdMark: null,
        needsYouEvent: null,
        parentName: null,
        otherProjectName: null,
        secondLine: "last output",
        archived: {
          placeText: "was in Team web, project: shop",
          dateText: "archived 12 Dec 2026, 10:00:00",
        },
      }),
    ).toBe(
      "web-2, lead, archived, was in Team web, project: shop, archived 12 Dec 2026, 10:00:00, last output",
    );
  });

  test("says the last place of an archived agent: its team, else No team, with its own project; a CEO has none", () => {
    const place = (overrides: Partial<LastPlace>): LastPlace => ({
      role: "member",
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
      ...overrides,
    });

    expect(archivedPlaceText(place({ team_name: "web" }), "shop")).toBe(
      "was in Team web, project: shop",
    );
    expect(archivedPlaceText(place({ role: null }), null)).toBe(
      "was in No team",
    );
    expect(archivedPlaceText(place({ role: "ceo" }), "shop")).toBeNull();
  });
});
