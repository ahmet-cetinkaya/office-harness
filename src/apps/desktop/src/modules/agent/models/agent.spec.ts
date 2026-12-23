// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  type Agent,
  type AgentHook,
  creatorText,
  agentKeepAwakeText,
  keepAwakeText,
  readKeepAwakeState,
  type KeepAwakeState,
  listStatusText,
  locksDefinition,
  readHook,
  sessionNoteText,
  startsInProjectFolder,
  statusSourceText,
  OBJECTIVE_MAX_CHARACTERS,
  OBJECTIVE_ONE_LINE_TEXT,
  OBJECTIVE_REQUIRED_TEXT,
  objectiveProblem,
} from "./agent";

describe("objectiveProblem", () => {
  test("a blank objective is refused with the required text", () => {
    expect(objectiveProblem("")).toBe(OBJECTIVE_REQUIRED_TEXT);
    expect(objectiveProblem("  \n ")).toBe(OBJECTIVE_REQUIRED_TEXT);
    expect(OBJECTIVE_REQUIRED_TEXT).toBe("A temp needs an objective");
  });

  test("a line break inside the objective is refused, one around it is not", () => {
    expect(objectiveProblem("one\ntwo")).toBe(OBJECTIVE_ONE_LINE_TEXT);
    expect(objectiveProblem("one\r\ntwo")).toBe(OBJECTIVE_ONE_LINE_TEXT);
    expect(objectiveProblem("one\n")).toBeNull();
    expect(OBJECTIVE_ONE_LINE_TEXT).toBe("The objective must be one line.");
  });

  test("1 and 8,192 characters pass, 8,193 is refused", () => {
    expect(objectiveProblem("x")).toBeNull();
    expect(objectiveProblem("x".repeat(OBJECTIVE_MAX_CHARACTERS))).toBeNull();
    expect(
      objectiveProblem("x".repeat(OBJECTIVE_MAX_CHARACTERS + 1)),
    ).not.toBeNull();
  });
});

describe("creatorText", () => {
  const agents = [{ id: "a1", name: "Lead" }];

  test("the person, a known agent, and an agent that is gone", () => {
    expect(creatorText("user", agents)).toBe("the person");
    expect(creatorText("a1", agents)).toBe("Lead");
    expect(creatorText("a9", agents)).toBe("a9");
    expect(creatorText("office", agents)).toBe("the office");
    expect(creatorText("schedule:0a1b2c3d-1111", agents)).toBe(
      "schedule 0a1b2c3d",
    );
  });

  test("a schedule with a label reads as the label and who made it", () => {
    expect(creatorText("schedule:0a1b2c3d-1111", agents, "nightly")).toBe(
      "nightly (schedule, made by the person)",
    );
    expect(
      creatorText("schedule:0a1b2c3d-1111", agents, "nightly", "Lead"),
    ).toBe("nightly (schedule, made by Lead)");
    expect(creatorText("user", agents, "nightly")).toBe("the person");
  });
});

const EXACT: AgentHook = {
  source: "exact",
  reason: null,
  ask_open: false,
  compacting: false,
  note: null,
};

function agentWith(hook: unknown): Agent {
  return {
    id: "a",
    name: "Ada",
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 1,
    last_line: null,
    hook: hook as AgentHook | null,
  };
}

describe("readHook", () => {
  test("it reads a good hook and treats a bad shape as none", () => {
    expect(readHook(EXACT)).toEqual(EXACT);
    expect(readHook(undefined)).toBeNull();
    expect(readHook({ source: "bogus" })).toBeNull();
  });
});

describe("sessionNoteText (0053 D12)", () => {
  test("a note reads from the hook and shows for an exact session too", () => {
    const note =
      "the command chooses its own pi session, so the office cannot continue it";
    expect(readHook({ ...EXACT, note })?.note).toBe(note);
    expect(sessionNoteText(agentWith({ ...EXACT, note }))).toBe(note);
    expect(sessionNoteText(agentWith(EXACT))).toBeNull();
    expect(sessionNoteText(agentWith(null))).toBeNull();
    expect(readHook({ ...EXACT, note: 5 })?.note).toBeNull();
  });
});

describe("listStatusText", () => {
  test("the ask wins over compacting, and no hook leaves the status alone", () => {
    const both = { ...EXACT, ask_open: true, compacting: true };
    expect(listStatusText(agentWith(both), false)).toBe(
      "working, asks permission",
    );
    expect(
      listStatusText(agentWith({ ...EXACT, compacting: true }), false),
    ).toBe("working, compacting");
    expect(listStatusText(agentWith(EXACT), false)).toBe("working");
    expect(listStatusText(agentWith(null), false)).toBe("working");
  });
});

describe("statusSourceText", () => {
  test("it names the source, with the reason when not exact", () => {
    expect(statusSourceText(agentWith(null))).toBeNull();
    expect(statusSourceText(agentWith(EXACT))).toBe("exact");
    const late = {
      ...EXACT,
      source: "late",
      reason: "no report for a stalled turn",
    };
    expect(statusSourceText(agentWith(late))).toBe(
      "late (no report for a stalled turn)",
    );
    expect(statusSourceText(agentWith({ ...EXACT, source: "estimated" }))).toBe(
      "estimated",
    );
  });
});

describe("locksDefinition (0037, FR-003)", () => {
  test("starting, working, waiting for input, and asleep lock the definition", () => {
    for (const status of [
      "starting",
      "working",
      "waiting_for_input",
      "asleep",
    ]) {
      expect(locksDefinition(status)).toBe(true);
    }
  });

  test("a status without a session leaves the definition free", () => {
    for (const status of [
      "stopped",
      "exited",
      "failed",
      "interrupted",
      "unknown",
    ]) {
      expect(locksDefinition(status)).toBe(false);
    }
  });
});

describe("readKeepAwakeState (0088)", () => {
  test("a state of the wire is read as sent", () => {
    expect(
      readKeepAwakeState({
        state: "retry_wait",
        short_runs: 1,
        next_start_at: 5000,
        hold_reason: null,
      }),
    ).toEqual({
      state: "retry_wait",
      short_runs: 1,
      next_start_at: 5000,
      hold_reason: null,
    });
  });

  test("null, a missing value, and an unknown state read as null", () => {
    expect(readKeepAwakeState(null)).toBeNull();
    expect(readKeepAwakeState(undefined)).toBeNull();
    expect(readKeepAwakeState({ state: "later_state" })).toBeNull();
  });

  test("a missing count or time reads as zero or null", () => {
    expect(readKeepAwakeState({ state: "awake" })).toEqual({
      state: "awake",
      short_runs: 0,
      next_start_at: null,
      hold_reason: null,
    });
  });
});

describe("keepAwakeText (0088, FR-005)", () => {
  function state(fields: Partial<KeepAwakeState>): KeepAwakeState {
    return {
      state: "awake",
      short_runs: 0,
      next_start_at: null,
      hold_reason: null,
      ...fields,
    };
  }

  test("each state without a detail has its text", () => {
    expect(keepAwakeText(state({ state: "awake" }), 0)).toBe("awake");
    expect(keepAwakeText(state({ state: "starting" }), 0)).toBe("starting");
    expect(keepAwakeText(state({ state: "stopped_by_person" }), 0)).toBe(
      "stopped by you",
    );
    expect(keepAwakeText(state({ state: "gave_up" }), 0)).toBe(
      "stopped trying after 3 short runs",
    );
    expect(keepAwakeText(state({ state: "may_still_run" }), 0)).toBe(
      "waiting for you: a process of the last session may still run",
    );
  });

  test("a wait counts the seconds down and names the short run", () => {
    const waiting = state({
      state: "retry_wait",
      short_runs: 2,
      next_start_at: 10_000,
    });

    expect(keepAwakeText(waiting, 0)).toBe(
      "starting again in 10 seconds (short run 2 of 3)",
    );
    expect(keepAwakeText(waiting, 8_500)).toBe(
      "starting again in 2 seconds (short run 2 of 3)",
    );
    expect(keepAwakeText(waiting, 9_500)).toBe(
      "starting again in 1 second (short run 2 of 3)",
    );
  });

  test("a wait that is over or has no time says 0 seconds or soon", () => {
    const over = state({
      state: "retry_wait",
      short_runs: 1,
      next_start_at: 1,
    });

    expect(keepAwakeText(over, 5_000)).toBe(
      "starting again in 0 seconds (short run 1 of 3)",
    );
    expect(keepAwakeText({ ...over, next_start_at: null }, 0)).toBe(
      "starting again soon (short run 1 of 3)",
    );
  });

  test("a hold names the office or the agent and the reason", () => {
    expect(
      keepAwakeText(state({ state: "office_held", hold_reason: "Paused" }), 0),
    ).toBe("waiting: office on hold (Paused)");
    expect(
      keepAwakeText(
        state({ state: "held", hold_reason: "Too many starts" }),
        0,
      ),
    ).toBe("waiting: on hold (Too many starts)");
    expect(keepAwakeText(state({ state: "held" }), 0)).toBe("waiting: on hold");
  });

  test("a control character in the reason is shown as a symbol", () => {
    expect(
      keepAwakeText(state({ state: "held", hold_reason: "a\u0007b" }), 0),
    ).not.toContain("\u0007");
  });
});

describe("agentKeepAwakeText (0088)", () => {
  test("is null for an agent without a state and the text for one with it", () => {
    const base = { keep_awake: true } as Agent;

    expect(agentKeepAwakeText(base, 0)).toBeNull();
    expect(
      agentKeepAwakeText({ ...base, keep_awake_state: null }, 0),
    ).toBeNull();
    expect(
      agentKeepAwakeText(
        {
          ...base,
          keep_awake_state: {
            state: "awake",
            short_runs: 0,
            next_start_at: null,
            hold_reason: null,
          },
        },
        0,
      ),
    ).toBe("awake");
  });
});

describe("startsInProjectFolder", () => {
  const inProject = {
    working_folder: null,
    worktree: null,
    project_id: "project-site",
  };
  const worktree = {
    repository: "/work/site",
    base: "main",
    branch: "office/ada",
    folder: "/work/ada",
  };

  test("holds only for a project agent without a folder and a worktree", () => {
    expect(startsInProjectFolder(inProject)).toBe(true);
    expect(startsInProjectFolder({ ...inProject, worktree: undefined })).toBe(
      true,
    );
    expect(
      startsInProjectFolder({ ...inProject, working_folder: "/work/ada" }),
    ).toBe(false);
    expect(startsInProjectFolder({ ...inProject, worktree })).toBe(false);
    expect(startsInProjectFolder({ ...inProject, project_id: null })).toBe(
      false,
    );
  });
});
