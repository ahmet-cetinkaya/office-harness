// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { agentKindsOf } from "./agent-kinds";

describe("agentKindsOf", () => {
  test("an office with no agent has no kind", () => {
    expect(agentKindsOf([])).toEqual([]);
  });

  test("each kind shows once, in the fixed order, whatever the agent order", () => {
    expect(
      agentKindsOf(["/usr/bin/pi", "codex", "claude", "claude", "gemini"]),
    ).toEqual(["claude", "codex", "gemini", "pi"]);
  });

  test("the general kind is written as other and comes last", () => {
    expect(agentKindsOf(["./my-tool", "claude", "bash"])).toEqual([
      "claude",
      "other",
    ]);
  });

  test("a successor program shows the kind it follows", () => {
    expect(agentKindsOf(["agy"])).toEqual(["gemini"]);
  });

  test("the command and its folders never leave", () => {
    expect(agentKindsOf(["/home/person/secret/claude"])).toEqual(["claude"]);
  });
});
