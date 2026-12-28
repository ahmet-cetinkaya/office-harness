// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { Card, CardStatus } from "../../modules/board";
import {
  allProjectsShownText,
  isEveryTaskHidden,
  teamTasksOf,
  teamTasksText,
} from "./team-tasks";

function card(id: string, status: CardStatus, assigneeId: string | null): Card {
  return {
    id,
    title: id,
    status,
    projectId: null,
    assigneeId,
    changer: { kind: "person" },
    seq: Number(id.replace(/\D/g, "")),
    version: 1,
    revision: 1,
    createdAt: null,
    changedAt: null,
    commentCount: 0,
    attachmentCount: 0,
    excerpt: null,
  };
}

const TEAM = {
  id: "t",
  name: "Web",
  project_id: null,
  created_at: 0,
  lead: { id: "lead", role: "lead" as const },
  members: [{ id: "member", role: "member" as const }],
};

describe("teamTasksOf (0115/FR-001)", () => {
  test("takes the cards of the lead and the members, in the order of each column", () => {
    const cards = [
      card("c3", "todo", "member"),
      card("c1", "todo", "lead"),
      card("c2", "done", "member"),
      card("c4", "doing", "someone else"),
      card("c5", "blocked", null),
    ];
    expect(teamTasksOf(TEAM, cards)).toEqual({
      todo: ["c1", "c3"],
      doing: [],
      blocked: [],
      done: ["c2"],
    });
  });

  test("a team without a lead has the cards of its members", () => {
    const cards = [card("c1", "todo", "lead"), card("c2", "todo", "member")];
    expect(teamTasksOf({ ...TEAM, lead: null }, cards).todo).toEqual(["c2"]);
  });
});

test("teamTasksText says the number of each column (0115/FR-006)", () => {
  const tasks = { todo: ["a", "b"], doing: ["c"], blocked: [], done: ["d"] };
  expect(teamTasksText(tasks)).toBe(
    "Tasks: 2 to do, 1 doing, 0 blocked, 1 done",
  );
});

test("allProjectsShownText names the project and the team (0115/FR-007)", () => {
  expect(allProjectsShownText("Shop", "Web")).toBe(
    "Now showing all projects, because Shop has no tasks of the team Web.",
  );
});

describe("isEveryTaskHidden (0115/FR-007)", () => {
  const inShop = { ...card("c1", "todo", "lead"), projectId: "shop" };
  const inNone = card("c2", "done", "member");
  const cards = [inShop, inNone, card("c3", "todo", "someone else")];
  const tasks = teamTasksOf(TEAM, cards);

  test("is false while the choice shows at least one task, or every project", () => {
    expect(isEveryTaskHidden(tasks, cards, "shop")).toBe(false);
    expect(isEveryTaskHidden(tasks, cards, null)).toBe(false);
  });

  test("is true when the chosen project has no task of the team", () => {
    expect(isEveryTaskHidden(tasks, cards, "garden")).toBe(true);
  });

  test("is false for a team without tasks, and before the cards are read", () => {
    const none = teamTasksOf(TEAM, []);
    expect(isEveryTaskHidden(none, cards, "garden")).toBe(false);
    expect(isEveryTaskHidden(null, [], "garden")).toBe(false);
  });
});
