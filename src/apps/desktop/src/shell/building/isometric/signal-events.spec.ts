// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { ActionEntry } from "../../../modules/audit";
import { SIGNAL_KINDS, signalPairOf } from "./signal-events";

function entry(changes: Partial<ActionEntry> = {}): ActionEntry {
  return {
    id: 1,
    actor: "agent:lead",
    agent_id: "member",
    action: "directive",
    result: "ok",
    at: 1,
    detail: null,
    ...changes,
  };
}

describe("signal events", () => {
  test("each kind of an agent toward another agent is a signal event", () => {
    for (const action of SIGNAL_KINDS) {
      expect(signalPairOf(entry({ action }))).toEqual({
        sender: "lead",
        receiver: "member",
      });
    }
    expect(SIGNAL_KINDS).toHaveLength(8);
  });

  test("a report runs from the member up to its lead", () => {
    const report = entry({
      actor: "agent:member",
      agent_id: "lead",
      action: "report",
    });
    expect(signalPairOf(report)).toEqual({
      sender: "member",
      receiver: "lead",
    });
  });

  test("refused and failed entries show no signal", () => {
    expect(signalPairOf(entry({ result: "refused: not running" }))).toBeNull();
    expect(signalPairOf(entry({ action: "refused" }))).toBeNull();
  });

  test("the person, a schedule, and the office are no sender", () => {
    for (const actor of ["user", "office", "schedule:daily"]) {
      expect(signalPairOf(entry({ actor }))).toBeNull();
    }
  });

  test("an entry with no target or with one agent on both sides shows none", () => {
    expect(signalPairOf(entry({ agent_id: null }))).toBeNull();
    expect(signalPairOf(entry({ agent_id: "lead" }))).toBeNull();
    expect(signalPairOf(entry({ actor: "agent:" }))).toBeNull();
  });

  test("other kinds show no signal", () => {
    for (const action of ["sleep", "wake", "delete", "archive", "task_text"]) {
      expect(signalPairOf(entry({ action }))).toBeNull();
    }
  });
});
