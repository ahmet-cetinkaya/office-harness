// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { confirmationText, needsConfirmation } from "./confirmations";

describe("confirmations", () => {
  test("stop and delete always ask", () => {
    expect(needsConfirmation({ kind: "stop" })).toBe(true);
    expect(needsConfirmation({ kind: "delete" })).toBe(true);
  });

  test("a new task asks only when it ends a running session", () => {
    expect(needsConfirmation({ kind: "new_task", isRunning: true })).toBe(true);
    expect(needsConfirmation({ kind: "new_task", isRunning: false })).toBe(
      false,
    );
  });

  test("a continue asks only when it ends a running session", () => {
    const running = {
      kind: "continue",
      sessionId: "s",
      isRunning: true,
    } as const;
    expect(needsConfirmation(running)).toBe(true);
    expect(needsConfirmation({ ...running, isRunning: false })).toBe(false);
  });

  test("the text names the agent and the running session", () => {
    const text = confirmationText({ kind: "new_task", isRunning: true }, "Ada");
    expect(text.title).toContain("Ada");
    expect(text.body).toContain("running session ends");
    expect(text.isDestructive).toBe(true);
  });
});

describe("temp confirmation", () => {
  test("ending a temp asks with the removal text", () => {
    expect(needsConfirmation({ kind: "end_temp" })).toBe(true);
    expect(confirmationText({ kind: "end_temp" }, "Scout").body).toBe(
      "Scout will be removed. Work that is not merged stays in its worktree and branch. Files that git ignores are removed with a removed worktree.",
    );
  });
});

describe("system prompt confirmations (0079)", () => {
  test("turning on Expert mode names the risk and what stays", () => {
    const text = confirmationText({ kind: "expert_mode_on" }, "Bo");
    expect(text.title).toContain("Bo");
    expect(text.body).toContain("misread its role or the office");
    expect(text.body).toContain("stop doing what you expect");
    expect(text.body).toContain("The office facts stay");
    expect(text.confirmLabel).toBe("Turn on Expert mode");
  });

  test("a restore names the agent and its role", () => {
    const text = confirmationText(
      { kind: "restore_system_prompt", role: "team lead" },
      "Lee",
    );
    expect(text.body).toContain("Lee (team lead)");
    expect(text.confirmLabel).toBe("Restore default");
  });
});
