// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { AGENTS_CHANGE_STRUCTURE_HELP_TEXT, LIMIT_SETTINGS } from "./limits";

describe("the structure switch help", () => {
  test("a team lead is not said to do what a CEO does, and the help is one line", () => {
    expect(AGENTS_CHANGE_STRUCTURE_HELP_TEXT).not.toContain("do the same");
    expect(AGENTS_CHANGE_STRUCTURE_HELP_TEXT).toContain(
      "team lead may make and rename members of its own team",
    );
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
