// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "../../agent";
import type { AgentPlace } from "./organization-tree";
import { removeAction, rowActions } from "./row-actions";

function agentRow(place: AgentPlace, status: string) {
  const agent = { id: "a", name: "Ada", status } as Agent;
  return { kind: "agent" as const, agent, place };
}

const labelsOf = (row: Parameters<typeof rowActions>[0]) =>
  rowActions(row).map((action) => action.label);

describe("rowActions", () => {
  test("a project row offers the project actions (FR-007)", () => {
    expect(labelsOf({ kind: "project", agent: null, place: null })).toEqual([
      "Rename",
      "New team",
      "New agent",
      "From template",
      "Delete project",
    ]);
  });

  test("a team row offers the team actions", () => {
    expect(labelsOf({ kind: "team", agent: null, place: null })).toEqual([
      "Rename",
      "New member",
      "From template",
      "Delete team",
    ]);
  });

  test("a group row has no menu", () => {
    expect(rowActions({ kind: "no_team", agent: null, place: null })).toEqual(
      [],
    );
  });

  test("a stopped agent offers Start, a running one Stop, an asleep one Wake", () => {
    expect(labelsOf(agentRow("member", "stopped"))).toEqual([
      "Open",
      "Start",
      "Archive",
    ]);
    expect(labelsOf(agentRow("member", "working"))).toEqual([
      "Open",
      "Stop",
      "Archive",
    ]);
    expect(labelsOf(agentRow("lead", "asleep"))).toEqual([
      "Open",
      "Wake",
      "Archive",
    ]);
  });

  test("the CEO row also offers New team", () => {
    expect(labelsOf(agentRow("ceo", "stopped"))).toEqual([
      "Open",
      "Start",
      "New team",
      "Archive",
    ]);
  });

  test("a running temp offers End temp and no Archive", () => {
    expect(labelsOf(agentRow("temp", "working"))).toEqual(["Open", "End temp"]);
  });

  test("the actions come in the menu groups, in group order (design)", () => {
    const groups = rowActions({
      kind: "project",
      agent: null,
      place: null,
    }).map((action) => action.group);
    expect(groups).toEqual(["place", "add", "add", "add", "remove"]);
  });

  test("only the remove actions carry the danger tone", () => {
    const danger = rowActions({ kind: "project", agent: null, place: null })
      .filter((action) => action.isDanger)
      .map((action) => action.id);
    expect(danger).toEqual(["delete_project"]);
  });
});

describe("removeAction", () => {
  test("Delete asks the question of the row's kind (FR-008)", () => {
    expect(removeAction({ kind: "project", agent: null, place: null })).toBe(
      "delete_project",
    );
    expect(removeAction({ kind: "team", agent: null, place: null })).toBe(
      "delete_team",
    );
    expect(removeAction(agentRow("member", "working"))).toBe("archive");
    expect(removeAction(agentRow("temp", "working"))).toBe("end_temp");
    expect(removeAction({ kind: "no_project", agent: null, place: null })).toBe(
      null,
    );
  });
});
