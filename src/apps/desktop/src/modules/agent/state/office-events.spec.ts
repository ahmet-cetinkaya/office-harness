// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, AgentTask } from "../models/agent";
import {
  changesTaskSession,
  withDefinition,
  withKeepAwake,
  withTask,
  withTaskLabels,
} from "./office-events";

function agent(id: string, task?: AgentTask | null): Agent {
  return {
    id,
    name: `Agent ${id}`,
    command: "claude",
    working_folder: "/work",
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 1,
    last_line: "building",
    task,
  };
}

const TASK: AgentTask = { text: "Fix the build", set_at: 5, source: "user" };

describe("withTask", () => {
  test("patches only the task of the named agent", () => {
    const agents = [agent("a"), agent("b")];

    const patched = withTask(agents, "b", TASK);

    expect(patched[1]).toEqual({ ...agents[1], task: TASK });
    expect(patched[1]?.last_line).toBe("building");
    expect(patched[0]).toBe(agents[0]);
  });

  test("a null task clears the task", () => {
    const patched = withTask([agent("a", TASK)], "a", null);

    expect(patched[0]?.task).toBeNull();
  });

  test("an unknown agent changes nothing and the input is not mutated", () => {
    const agents = [agent("a", TASK)];

    const patched = withTask(agents, "missing", null);

    expect(patched).toEqual(agents);
    expect(agents[0]?.task).toBe(TASK);
  });
});

describe("withDefinition (0037, PB-5)", () => {
  const WORKTREE = {
    repository: "/repo",
    base: "main",
    branch: "ada",
    folder: "/repo/ada",
  };

  test("patches the definition and keeps status, task, and last line", () => {
    const agents = [agent("a", TASK), agent("b")];
    const changed: Agent = {
      ...agent("a"),
      name: "Renamed",
      command: "cc",
      working_folder: null,
      project_id: "p1",
      worktree: WORKTREE,
      status: "stopped",
      last_line: null,
      task: null,
    };

    const patched = withDefinition(agents, changed);

    expect(patched[0]).toEqual({
      ...agents[0],
      name: "Renamed",
      command: "cc",
      working_folder: null,
      project_id: "p1",
      worktree: WORKTREE,
      persona: null,
    });
    expect(patched[0]?.status).toBe("working");
    expect(patched[0]?.task).toBe(TASK);
    expect(patched[0]?.last_line).toBe("building");
    expect(patched[1]).toBe(agents[1]);
  });

  test("takes the persona of the change, and no persona clears it (0068)", () => {
    const agents = [{ ...agent("a"), persona: "Old" }];

    const patched = withDefinition(agents, { ...agent("a"), persona: "New" });
    expect(patched[0]?.persona).toBe("New");

    expect(withDefinition(patched, agent("a"))[0]?.persona).toBeNull();
  });

  test("an unknown agent changes nothing", () => {
    const agents = [agent("a")];

    expect(withDefinition(agents, agent("missing"))).toEqual(agents);
  });

  test("copies the keep-awake switch and nothing else of the keep-awake fields", () => {
    const agents = [{ ...agent("a"), keep_awake: false }];

    const patched = withDefinition(agents, { ...agent("a"), keep_awake: true });

    expect(patched[0]?.keep_awake).toBe(true);
    expect(patched[0]?.keep_awake_state).toBeUndefined();
  });
});

describe("withKeepAwake (0088)", () => {
  const AWAKE = {
    state: "awake" as const,
    short_runs: 0,
    next_start_at: null,
    hold_reason: null,
  };

  test("patches only the keep-awake state of the named agent", () => {
    const agents = [agent("a", TASK), agent("b")];

    const patched = withKeepAwake(agents, "a", AWAKE);

    expect(patched[0]).toEqual({ ...agents[0], keep_awake_state: AWAKE });
    expect(patched[1]).toBe(agents[1]);
  });

  test("a null state clears the state", () => {
    const patched = withKeepAwake(
      [{ ...agent("a"), keep_awake_state: AWAKE }],
      "a",
      null,
    );

    expect(patched[0]?.keep_awake_state).toBeNull();
  });
});

describe("withTaskLabels (0052)", () => {
  test("patches only the task id and name from the fresh list", () => {
    const agents = [agent("a"), agent("b")];
    const fresh = [
      { ...agent("a"), status: "stopped", last_line: "old" },
      { ...agent("b"), task_id: "T-2", task_name: "add search" },
    ];

    const patched = withTaskLabels(agents, fresh);

    expect(patched[0]).toEqual({
      ...agents[0],
      task_id: null,
      task_name: null,
    });
    expect(patched[1]?.task_id).toBe("T-2");
    expect(patched[1]?.task_name).toBe("add search");
    expect(patched[1]?.last_line).toBe("building");
  });

  test("keeps an agent that the fresh list does not hold", () => {
    const agents = [agent("a")];

    expect(withTaskLabels(agents, [])[0]).toBe(agents[0]);
  });
});

describe("changesTaskSession (0052)", () => {
  test("is true for the entries that change a task session", () => {
    for (const action of [
      "task_session_opened",
      "task_session_reopened",
      "task_session_named",
      "task_name_in_office",
      "session_rename",
      "entry_withdrawn",
      "start",
      "new_task",
      "continue",
      "wake",
    ])
      expect(changesTaskSession(action)).toBe(true);
  });

  test("is false for other entries", () => {
    expect(changesTaskSession("task_cut_off")).toBe(false);
    expect(changesTaskSession("stop")).toBe(false);
  });
});
