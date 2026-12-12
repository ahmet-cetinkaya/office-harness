// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { placeResultText } from "./place-result";

const NAMES: Record<string, string> = { cy: "Cy", eve: "Eve" };
const nameOf = (agentId: string) => NAMES[agentId] ?? agentId;

describe("placeResultText", () => {
  test("a change without holds says only what was done", () => {
    expect(
      placeResultText(
        "Cy moved to team api.",
        { keptHolds: [], coveredBy: [] },
        nameOf,
      ),
    ).toBe("Cy moved to team api.");
  });

  test("names a kept hold and a covering hold (US4 scenarios 8, 9)", () => {
    const result = {
      keptHolds: [{ agentId: "cy", reason: "kept on a change of place" }],
      coveredBy: [{ agentId: "cy", holderId: "eve" }],
    };
    expect(placeResultText("Cy moved to team api.", result, nameOf)).toBe(
      "Cy moved to team api. Cy keeps a hold of its own. The hold on Eve now covers Cy.",
    );
  });
});
