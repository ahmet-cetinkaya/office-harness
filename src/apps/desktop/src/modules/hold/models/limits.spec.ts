// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { AGENTS_CHANGE_STRUCTURE_HELP_TEXT, LIMIT_SETTINGS } from "./limits";

describe("the structure switch help", () => {
  test("it says what goes on with the switch off, after what the switch stops", () => {
    const [stopped, goesOn] = AGENTS_CHANGE_STRUCTURE_HELP_TEXT.split(
      "Turning this off stops all of this.",
    );

    expect(stopped).toContain("change team leads");
    expect(stopped).not.toContain("members");
    expect(goesOn).toContain(
      "A team lead can still create members of its own team",
    );
    expect(goesOn).toContain(
      "a CEO can still create members below a team lead",
    );
  });

  test("it is one line", () => {
    expect(AGENTS_CHANGE_STRUCTURE_HELP_TEXT).not.toContain("\n");
  });
});

describe("the lifecycle limit (0088)", () => {
  test("its label names the sleeps and wakes and its key and default stay", () => {
    const lifecycle = LIMIT_SETTINGS.find(
      (setting) => setting.key === "limit_lifecycle_per_agent",
    );

    expect(lifecycle?.label).toBe(
      "Starts, stops, new tasks, sleeps, and wakes by one agent",
    );
    expect(lifecycle?.defaultValue).toBe(10);
  });
});
