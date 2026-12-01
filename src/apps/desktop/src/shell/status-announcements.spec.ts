// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "../modules/agent";
import { statusChangeTexts, statusesOf } from "./status-announcements";

const NO_STOPPING: ReadonlySet<string> = new Set();

function agent(id: string, name: string, status: string): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "machine",
    status,
    created_at: 0,
    last_line: null,
  };
}

describe("statusChangeTexts", () => {
  test("a changed status gives the name and the status text", () => {
    const before = statusesOf([agent("a", "Ada", "working")]);
    expect(
      statusChangeTexts(
        before,
        [agent("a", "Ada", "waiting_for_input")],
        NO_STOPPING,
      ),
    ).toEqual(["Ada, waiting for input"]);
  });

  test("an unchanged status says nothing", () => {
    const agents = [agent("a", "Ada", "working")];
    expect(statusChangeTexts(statusesOf(agents), agents, NO_STOPPING)).toEqual(
      [],
    );
  });

  test("the first load and a new agent say nothing", () => {
    const agents = [agent("a", "Ada", "working")];
    expect(statusChangeTexts(new Map(), agents, NO_STOPPING)).toEqual([]);
    expect(
      statusChangeTexts(
        statusesOf(agents),
        [...agents, agent("b", "Bo", "starting")],
        NO_STOPPING,
      ),
    ).toEqual([]);
  });

  test("changes of two agents in one snapshot give two texts in order", () => {
    const before = statusesOf([
      agent("a", "Ada", "working"),
      agent("b", "Bo", "working"),
    ]);
    expect(
      statusChangeTexts(
        before,
        [agent("a", "Ada", "stopped"), agent("b", "Bo", "failed")],
        NO_STOPPING,
      ),
    ).toEqual(["Ada, stopped", "Bo, failed"]);
  });

  test("an agent with an open stop request says Stopping", () => {
    const before = statusesOf([agent("a", "Ada", "working")]);
    expect(
      statusChangeTexts(before, [agent("a", "Ada", "exited")], new Set(["a"])),
    ).toEqual(["Ada, Stopping"]);
  });

  // The tracker does not read the open tabs, so the count is the same with
  // the Office and Agents tabs open; the shell mounts the one live region.
  test("20 changes over 20 snapshots give 20 texts", () => {
    let known = statusesOf([agent("a", "Ada", "working")]);
    const texts: string[] = [];
    for (let change = 1; change <= 20; change += 1) {
      const status = change % 2 === 1 ? "waiting_for_input" : "working";
      const next = [agent("a", "Ada", status)];
      texts.push(...statusChangeTexts(known, next, NO_STOPPING));
      known = statusesOf(next);
    }
    expect(texts).toHaveLength(20);
  });
});
