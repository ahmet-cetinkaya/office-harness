// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "./agent";
import {
  definitionChanges,
  draftOf,
  editableChanges,
  lockReason,
  mergeDraft,
  WORKTREE_LOCK_TEXT,
} from "./definition";

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "a",
    name: "Ada",
    command: "claude",
    working_folder: "/work",
    project_id: "p1",
    machine_id: "m",
    status: "stopped",
    created_at: 1,
    last_line: null,
    ...overrides,
  };
}

describe("definitionChanges", () => {
  test("an untouched draft has no change", () => {
    expect(definitionChanges(agent(), draftOf(agent()))).toEqual({});
  });

  test("only the edited fields are sent", () => {
    const draft = { ...draftOf(agent()), name: "Bo", command: "cc" };

    expect(definitionChanges(agent(), draft)).toEqual({
      name: "Bo",
      command: "cc",
    });
  });

  test("an empty working folder is sent as an empty text", () => {
    const draft = { ...draftOf(agent()), workingFolder: "" };

    expect(definitionChanges(agent(), draft)).toEqual({ working_folder: "" });
  });

  test("an agent that uses its project has an empty folder in the draft", () => {
    const using = agent({ working_folder: null });

    expect(draftOf(using).workingFolder).toBe("");
    expect(definitionChanges(using, draftOf(using))).toEqual({});
  });

  test("no project is sent as null", () => {
    const draft = { ...draftOf(agent()), projectId: "" };

    expect(definitionChanges(agent(), draft)).toEqual({ project_id: null });
  });

  test("a chosen project is sent as its id", () => {
    const none = agent({ project_id: null });
    const draft = { ...draftOf(none), projectId: "p2" };

    expect(definitionChanges(none, draft)).toEqual({ project_id: "p2" });
  });
});

describe("lockReason and editableChanges", () => {
  const worktree = {
    repository: "/r",
    base: "main",
    branch: "b",
    folder: "/f",
  };

  test("the name is never locked", () => {
    expect(lockReason(agent({ status: "working" }), "name")).toBeNull();
  });

  test("a locking status locks command, folder, and project with the status word", () => {
    const working = agent({ status: "waiting_for_input" });

    for (const field of ["command", "working_folder", "project_id"] as const) {
      expect(lockReason(working, field)).toBe(
        "Locked while the agent is waiting for input.",
      );
    }
  });

  test("an own worktree locks the folder and the project but not the command", () => {
    const own = agent({ worktree });

    expect(lockReason(own, "command")).toBeNull();
    expect(lockReason(own, "working_folder")).toBe(WORKTREE_LOCK_TEXT);
    expect(lockReason(own, "project_id")).toBe(WORKTREE_LOCK_TEXT);
  });

  test("a locked field is left out of the save so the name alone is kept", () => {
    const working = agent({ status: "working" });
    const draft = { ...draftOf(working), name: "Bo", command: "cc" };

    expect(editableChanges(working, draft)).toEqual({ name: "Bo" });
  });
});

describe("mergeDraft", () => {
  const baseline = draftOf(agent());

  test("an untouched field takes the new saved value", () => {
    const saved = { ...baseline, command: "codex" };
    const merged = mergeDraft({ ...baseline, name: "Grace" }, baseline, saved);
    expect(merged.draft).toEqual({ ...saved, name: "Grace" });
    expect(merged.isContested).toBe(false);
  });

  test("the own save of an edited field is not contested", () => {
    const edited = { ...baseline, name: "Grace", command: "codex" };
    const saved = { ...baseline, name: "Grace" };
    const merged = mergeDraft(edited, baseline, saved);
    expect(merged.draft).toEqual(edited);
    expect(merged.isContested).toBe(false);
  });

  test("another save of an edited field keeps the edit and is contested", () => {
    const edited = { ...baseline, name: "Grace" };
    const saved = { ...baseline, name: "Hopper" };
    const merged = mergeDraft(edited, baseline, saved);
    expect(merged.draft.name).toBe("Grace");
    expect(merged.isContested).toBe(true);
  });
});
