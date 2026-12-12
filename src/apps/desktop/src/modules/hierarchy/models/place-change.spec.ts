// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readPlaceChange } from "./place-change";

describe("readPlaceChange", () => {
  test("reads the kept holds and the covered agents of the answer", () => {
    const answer = {
      changed: [],
      kept_holds: [
        { agent_id: "a", set_by: "user", reason: "kept on a change of place" },
      ],
      covered_by: [{ agent_id: "b", holder_id: "lead" }],
    };

    expect(readPlaceChange(answer)).toEqual({
      keptHolds: [{ agentId: "a", reason: "kept on a change of place" }],
      coveredBy: [{ agentId: "b", holderId: "lead" }],
    });
  });

  test("an answer without holds, or with broken entries, reads as none", () => {
    expect(readPlaceChange(null)).toEqual({ keptHolds: [], coveredBy: [] });
    expect(
      readPlaceChange({ kept_holds: [{ reason: "x" }], covered_by: [{}] }),
    ).toEqual({ keptHolds: [], coveredBy: [] });
  });
});
