// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "../../modules/agent";
import type { NeedsYouItem } from "../../modules/needs-you";
import type { Desk } from "./building";
import { accessibleName, deskFacts, NO_OUTPUT_TEXT } from "./desk-text";

const NOW = 1_000_000;

function deskOf(overrides: Partial<Agent> = {}, tag: Desk["tag"] = null): Desk {
  const agent: Agent = {
    id: "ada",
    name: "Ada",
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 0,
    last_line: "Building the site",
    ...overrides,
  };
  return {
    agent,
    agentId: agent.id,
    name: agent.name,
    tag,
    status: "working",
    hasNeedsYou: false,
  };
}

const ITEM: NeedsYouItem = {
  agent_id: "ada",
  kind: "permission_asked",
  detail: null,
  first_event_at: NOW - 180_000,
  latest_at: NOW - 1_000,
  origin_notification_id: null,
  report: null,
};

describe("desk facts and accessible name", () => {
  test("a plain desk names the agent, member role, status, team, and last line", () => {
    const facts = deskFacts(deskOf(), "mobile", null, undefined, NOW);

    expect(accessibleName(facts)).toBe(
      "Ada, working, member, team mobile, last output: Building the site",
    );
  });

  test("the role comes after the name", () => {
    const facts = deskFacts(deskOf({}, "lead"), "mobile", null, undefined, NOW);

    expect(accessibleName(facts)).toStartWith(
      "Ada, lead, working, team mobile",
    );
  });

  test("a project name follows the team and is left out without a project", () => {
    const withProject = deskFacts(deskOf(), "mobile", "Site", undefined, NOW);
    const without = deskFacts(deskOf(), "mobile", null, undefined, NOW);

    expect(accessibleName(withProject)).toContain(
      "team mobile, project Site, last output",
    );
    expect(without.project).toBeNull();
    expect(accessibleName(without)).not.toContain("project");
  });

  test("an agent without a team says No team", () => {
    const facts = deskFacts(deskOf(), null, null, undefined, NOW);

    expect(facts.team).toBe("No team");
  });

  test("a Needs you item adds the latest event and the wait time", () => {
    const facts = deskFacts(deskOf(), null, null, ITEM, NOW);

    expect(facts.needsYou).toBe("needs you, asks permission, waiting 3 min");
    expect(accessibleName(facts)).toContain(
      "No team, needs you, asks permission, waiting 3 min, last output",
    );
  });

  test.each([null, "", "   "])(
    "the last line %p says there is no output yet",
    (lastLine) => {
      const facts = deskFacts(
        deskOf({ last_line: lastLine }),
        null,
        null,
        undefined,
        NOW,
      );

      expect(facts.lastLine).toBe(NO_OUTPUT_TEXT);
      expect(accessibleName(facts)).toEndWith(`, ${NO_OUTPUT_TEXT}`);
    },
  );

  test("a long name stays whole in the accessible name", () => {
    const name = "A".repeat(120);
    const facts = deskFacts(deskOf({ name }), null, null, undefined, NOW);

    expect(accessibleName(facts)).toStartWith(`${name}, `);
  });
});
