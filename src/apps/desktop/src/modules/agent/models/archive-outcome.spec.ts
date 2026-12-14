// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import { archiveFailure, restoreFailure } from "./archive-outcome";

describe("archiveFailure", () => {
  test("a stale conflict asks again with the current set", () => {
    const stale = new CoreRequestError("conflict", "ask again", {
      agent_ids: ["a"],
      temp_ids: [],
      team_ids: [],
    });

    expect(archiveFailure(stale)).toEqual({
      kind: "stale",
      current: { agentIds: ["a"], tempIds: [], teamIds: [] },
    });
  });

  test("a failed stop names the agents that did not stop", () => {
    const refused = new CoreRequestError("refused", "no", {
      reason: "stop_failed",
      agent_ids: ["a", "b"],
    });

    expect(archiveFailure(refused)).toEqual({
      kind: "stop_failed",
      agentIds: ["a", "b"],
    });
  });

  test("any other answer is a refusal with the server's text", () => {
    const refused = new CoreRequestError("refused", "a temp ends", {
      reason: "is_temp",
    });

    expect(archiveFailure(refused)).toEqual({
      kind: "refused",
      message: "a temp ends",
    });
  });

  test("a conflict without a set is a refusal", () => {
    const conflict = new CoreRequestError("conflict", "archived already");

    expect(archiveFailure(conflict)).toEqual({
      kind: "refused",
      message: "archived already",
    });
  });
});

describe("restoreFailure", () => {
  test("an active CEO is its own outcome", () => {
    const refused = new CoreRequestError("refused", "has a CEO", {
      reason: "ceo_exists",
    });

    expect(restoreFailure(refused)).toEqual({ kind: "ceo_exists" });
  });

  test("a stale conflict asks again with the current set", () => {
    const stale = new CoreRequestError("conflict", "ask again", {
      agent_ids: ["a"],
      temp_ids: [],
      team_ids: ["team"],
    });

    expect(restoreFailure(stale)).toEqual({
      kind: "stale",
      current: { agentIds: ["a"], tempIds: [], teamIds: ["team"] },
    });
  });

  test("a gone agent is a refusal with the server's text", () => {
    const gone = new CoreRequestError("not_found", "the agent does not exist");

    expect(restoreFailure(gone)).toEqual({
      kind: "refused",
      message: "the agent does not exist",
    });
  });
});
