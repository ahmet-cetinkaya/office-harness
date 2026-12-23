// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchivedAgent } from "../../agent";
import {
  folderAgentsOf,
  folderAgentsText,
  KEEPS_OLD_FOLDER_TEXT,
  NEXT_WAKE_TEXT,
} from "./folder-agents";

const PROJECT = "project-site";

function agent(name: string, status: string, more: Partial<Agent> = {}): Agent {
  return {
    id: name.toLowerCase(),
    name,
    command: "claude",
    working_folder: null,
    project_id: PROJECT,
    machine_id: "machine",
    status,
    created_at: 0,
    last_line: null,
    ...more,
  };
}

describe("folderAgentsOf", () => {
  test("names each agent that starts in the folder, with what happens to it", () => {
    const archived = {
      ...agent("Di", "stopped"),
      archive: { at: 1, by: "user", set_id: "set", last_place: null },
    } as unknown as ArchivedAgent;
    const agents = [
      agent("Bo", "working"),
      agent("Cy", "stopped"),
      agent("Ed", "asleep"),
      agent("Own", "working", { working_folder: "/work/own" }),
      agent("Else", "working", { project_id: "project-docs" }),
    ];

    expect(folderAgentsOf(PROJECT, agents, [archived], new Set())).toEqual([
      { id: "bo", name: "Bo", status: "working", note: KEEPS_OLD_FOLDER_TEXT },
      { id: "cy", name: "Cy", status: "stopped", note: null },
      { id: "ed", name: "Ed", status: "asleep", note: NEXT_WAKE_TEXT },
      { id: "di", name: "Di", status: "archived", note: null },
    ]);
  });
});

test("the line above the list counts the agents", () => {
  expect([0, 1, 4].map(folderAgentsText)).toEqual([
    "No agent starts in this folder.",
    "1 agent starts in this folder:",
    "4 agents start in this folder:",
  ]);
});
