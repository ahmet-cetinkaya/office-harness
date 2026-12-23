// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchiveMark } from "../../agent";
import type { AgentPlace } from "./organization-tree";
import { removeAction, rowActions, withAddedEntries } from "./row-actions";

function agentRow(place: AgentPlace, status: string) {
  const agent = { id: "a", name: "Ada", status } as Agent;
  return {
    kind: "agent" as const,
    agent,
    place,
    archive: null,
    hasNoLead: false,
  };
}

const ARCHIVE: ArchiveMark = {
  at: 1,
  by: "user",
  set_id: "set-1",
  last_place: {
    role: "member",
    parent_id: null,
    parent_name: null,
    team_id: null,
    team_name: null,
    project_id: null,
  },
};

function archivedRow() {
  const agent = { id: "a", name: "Ada", status: "stopped" } as Agent;
  return {
    kind: "agent" as const,
    agent,
    place: "member" as const,
    archive: ARCHIVE,
    hasNoLead: false,
  };
}

const labelsOf = (row: Parameters<typeof rowActions>[0]) =>
  rowActions(row).map((action) => action.label);

describe("rowActions", () => {
  test("a project row offers the project actions (FR-007)", () => {
    expect(
      labelsOf({
        kind: "project",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: false,
      }),
    ).toEqual([
      "Rename",
      "New team",
      "New agent",
      "From template",
      "Delete project",
    ]);
  });

  test("a team row offers the team actions", () => {
    expect(
      labelsOf({
        kind: "team",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: false,
      }),
    ).toEqual([
      "Rename",
      "Move to",
      "Change lead",
      "Add member",
      "From template",
      "Delete team",
    ]);
  });

  test("a team without a lead offers Add lead and no Change lead (0098)", () => {
    expect(
      labelsOf({
        kind: "team",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: true,
      }),
    ).toEqual([
      "Rename",
      "Move to",
      "Add lead",
      "Add member",
      "From template",
      "Delete team",
    ]);
  });

  test("a group row has no menu, the Archived group too", () => {
    for (const kind of ["no_team", "archived"] as const) {
      expect(
        rowActions({
          kind,
          agent: null,
          place: null,
          archive: null,
          hasNoLead: false,
        }),
      ).toEqual([]);
    }
  });

  test("a stopped agent offers Start, a running one Stop, an asleep one Wake", () => {
    expect(labelsOf(agentRow("member", "stopped"))).toEqual([
      "Open",
      "Start",
      "Rename",
      "Move to",
      "Make lead",
      "Archive",
    ]);
    expect(labelsOf(agentRow("none", "working"))).toEqual([
      "Open",
      "Stop",
      "Rename",
      "Move to",
      "Make lead",
      "Archive",
    ]);
    expect(labelsOf(agentRow("lead", "asleep"))).toEqual([
      "Open",
      "Wake",
      "Rename",
      "Change lead",
      "Archive",
    ]);
  });

  test("an active agent that is not a temp offers Archive and never Delete permanently (US3 scenario 1)", () => {
    for (const place of ["ceo", "lead", "member", "none"] as const) {
      const ids = rowActions(agentRow(place, "stopped")).map(
        (action) => action.id,
      );
      expect(ids).toContain("archive_agent");
      expect(ids).not.toContain("delete_permanently");
      expect(ids).not.toContain("restore_agent");
    }
  });

  test("an archived agent offers Open, Restore, and Delete permanently, and no other action (FR-005)", () => {
    expect(labelsOf(archivedRow())).toEqual([
      "Open",
      "Restore",
      "Delete permanently",
    ]);
  });

  test("Delete permanently is set off by a separator and has the danger tone; Archive has not (design)", () => {
    const actions = rowActions(archivedRow());
    expect(actions.map((action) => action.group)).toEqual([
      "run",
      "run",
      "remove",
    ]);
    expect(actions.filter((action) => action.isDanger)).toHaveLength(1);
    const archive = rowActions(agentRow("member", "stopped")).find(
      (action) => action.id === "archive_agent",
    );
    expect(archive?.isDanger).toBe(false);
  });

  test("the CEO row also offers New team", () => {
    expect(labelsOf(agentRow("ceo", "stopped"))).toEqual([
      "Open",
      "Start",
      "Rename",
      "New team",
      "Archive",
    ]);
  });

  test("the CEO and a temp get no Move to, Make lead, or Change lead (FR-006)", () => {
    for (const place of ["ceo", "temp"] as const) {
      const ids = rowActions(agentRow(place, "working")).map(
        (action) => action.id,
      );
      expect(ids).not.toContain("move_to");
      expect(ids).not.toContain("make_lead");
      expect(ids).not.toContain("change_lead");
    }
  });

  test("a running temp offers End temp and no Archive (PB-2, US3 scenario 4)", () => {
    expect(labelsOf(agentRow("temp", "working"))).toEqual([
      "Open",
      "End temp",
      "Rename",
    ]);
  });

  test("the actions come in the menu groups, in group order (design)", () => {
    const groups = rowActions({
      kind: "project",
      agent: null,
      place: null,
      archive: null,
      hasNoLead: false,
    }).map((action) => action.group);
    expect(groups).toEqual(["place", "add", "add", "add", "remove"]);
  });

  test("only the remove actions carry the danger tone", () => {
    const danger = rowActions({
      kind: "project",
      agent: null,
      place: null,
      archive: null,
      hasNoLead: false,
    })
      .filter((action) => action.isDanger)
      .map((action) => action.id);
    expect(danger).toEqual(["delete_project"]);
  });
});

describe("removeAction", () => {
  test("Delete asks the question of the row's kind (FR-008)", () => {
    expect(
      removeAction({
        kind: "project",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: false,
      }),
    ).toBe("delete_project");
    expect(
      removeAction({
        kind: "team",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: false,
      }),
    ).toBe("delete_team");
    expect(removeAction(agentRow("member", "working"))).toBe("archive_agent");
    expect(removeAction(archivedRow())).toBe("delete_permanently");
    expect(removeAction(agentRow("temp", "working"))).toBe("end_temp");
    expect(
      removeAction({
        kind: "no_project",
        agent: null,
        place: null,
        archive: null,
        hasNoLead: false,
      }),
    ).toBe(null);
  });
});

describe("withAddedEntries", () => {
  const ADDED = [{ id: "add_member", label: "Add member" }];

  test("keeps the row actions first and adds the entries after them", () => {
    const actions = rowActions(agentRow("member", "working"));
    const items = withAddedEntries(actions, ADDED);
    expect(items.map((item) => item.label)).toEqual([
      ...actions.map((action) => action.label),
      "Add member",
    ]);
  });

  test("puts the added entries in a group that no agent action has", () => {
    const actions = rowActions(agentRow("member", "working"));
    const items = withAddedEntries(actions, ADDED);
    const addedGroup = items[items.length - 1].group;
    expect(actions.some((action) => action.group === addedGroup)).toBe(false);
  });

  test("shows an entry that the row offers once, as the row's action", () => {
    const actions = rowActions(agentRow("ceo", "working"));
    const items = withAddedEntries(actions, [
      { id: "new_team", label: "New team" },
      { id: "new_agent", label: "New agent" },
    ]);
    const labels = items.map((item) => item.label);
    expect(labels.filter((label) => label === "New team")).toHaveLength(1);
    expect(labels[labels.length - 1]).toBe("New agent");
  });

  test("returns the row actions alone when nothing is added", () => {
    const actions = rowActions(agentRow("member", "working"));
    expect(withAddedEntries(actions, []).map((item) => item.id)).toEqual(
      actions.map((action) => action.id),
    );
  });
});
