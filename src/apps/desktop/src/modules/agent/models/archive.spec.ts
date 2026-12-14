// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import {
  currentSetOf,
  readArchivedAgents,
  refusalReasonOf,
  stopFailedIdsOf,
} from "./archive";

describe("readArchivedAgents", () => {
  test("keeps the entries that carry an archive mark", () => {
    const marked = { id: "a", archive: { set_id: "s" } };

    const read = readArchivedAgents([marked, { id: "b" }, null]);

    expect(read.map((agent) => agent.id)).toEqual(["a"]);
  });

  test("reads a mark without a last place as a place without a role", () => {
    const unplaced = { id: "a", archive: { set_id: "s", last_place: null } };

    const [read] = readArchivedAgents([unplaced]);

    expect(read?.archive.last_place).toEqual({
      role: null,
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
    });
  });

  test("reads anything but a list as no archived agents", () => {
    expect(readArchivedAgents({ agents: [] })).toEqual([]);
  });
});

describe("currentSetOf", () => {
  test("reads the set that a stale conflict carries as its fields", () => {
    const stale = new CoreRequestError("conflict", "ask again", {
      agent_ids: ["a", "b"],
      temp_ids: ["t"],
      team_ids: ["team"],
    });

    expect(currentSetOf(stale)).toEqual({
      agentIds: ["a", "b"],
      tempIds: ["t"],
      teamIds: ["team"],
    });
  });

  test("a conflict without a set, such as already archived, has none", () => {
    expect(
      currentSetOf(new CoreRequestError("conflict", "archived already")),
    ).toBeUndefined();
  });

  test("a refusal has no set", () => {
    const refused = new CoreRequestError("refused", "no", { agent_ids: ["a"] });

    expect(currentSetOf(refused)).toBeUndefined();
  });
});

describe("refusal reasons", () => {
  test("names the reason of a refused answer", () => {
    const refused = new CoreRequestError("refused", "no", {
      reason: "not_archived",
    });

    expect(refusalReasonOf(refused)).toBe("not_archived");
  });

  test("a failed stop names the agents that did not stop", () => {
    const refused = new CoreRequestError("refused", "no", {
      reason: "stop_failed",
      agent_ids: ["a", "b"],
    });

    expect(stopFailedIdsOf(refused)).toEqual(["a", "b"]);
  });

  test("another reason names no failed stop", () => {
    const refused = new CoreRequestError("refused", "no", {
      reason: "ceo_exists",
      agent_ids: ["a"],
    });

    expect(stopFailedIdsOf(refused)).toEqual([]);
  });
});
