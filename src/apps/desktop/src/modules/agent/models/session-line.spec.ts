// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { formatTimestamp } from "$shared/utils";
import type { Session } from "./agent";
import {
  CANNOT_BE_REOPENED,
  cannotContinueText,
  currentSession,
  NAME_ARRIVALS,
  NAME_NOT_IN_CLI,
  offersContinue,
  sessionAccessibleName,
  sessionLabel,
  sessionStates,
  sessionTimesText,
} from "./session-line";

const STARTED_AT = 1_000;
const LAST_USED_AT = 5_000;

function run(changes: Partial<Session> = {}): Session {
  return {
    id: "s1",
    agent_id: "a",
    cli_session_id: "c1",
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: STARTED_AT,
    ended_at: null,
    exit_result: null,
    can_continue: true,
    ...changes,
  };
}

function taskSession(changes: Partial<Session> = {}): Session {
  return run({
    session_name: "web add search T-2",
    task_id: "T-2",
    task_name: "add search",
    last_used_at: LAST_USED_AT,
    name_in_cli: true,
    can_reopen: true,
    ...changes,
  });
}

describe("sessionLabel", () => {
  test("is the session name and the task id of a task session", () => {
    expect(sessionLabel(taskSession())).toBe("web add search T-2, task T-2");
  });

  test("is null for a run that holds no task session", () => {
    expect(sessionLabel(run())).toBeNull();
  });

  test("is the name alone for a named session with no task", () => {
    expect(sessionLabel(run({ session_name: "Fix login" }))).toBe("Fix login");
  });

  test("shows a control character in the name as a visible symbol", () => {
    expect(sessionLabel(taskSession({ session_name: "a\u0007" }))).toBe(
      "a␇, task T-2",
    );
  });
});

describe("currentSession", () => {
  test("is the newest session that started", () => {
    const failed = run({ id: "s3", exit_result: "spawn-error: no such file" });
    const running = run({ id: "s2" });

    expect(currentSession([failed, running, run()])).toBe(running);
    expect(currentSession([failed])).toBeUndefined();
  });
});

describe("sessionStates", () => {
  test("a task session the CLI names and can reopen has no state", () => {
    expect(sessionStates(taskSession())).toEqual([]);
  });

  test("names both states as text", () => {
    const line = taskSession({ name_in_cli: false, can_reopen: false });

    expect(sessionStates(line)).toEqual([NAME_NOT_IN_CLI, CANNOT_BE_REOPENED]);
    expect(NAME_NOT_IN_CLI).toBe("name not in the CLI");
    expect(CANNOT_BE_REOPENED).toBe("cannot be reopened");
  });

  test.each([
    ["when_free", "the CLI gets this name when the agent is free"],
    ["with_next_message", "the CLI gets this name with the next message"],
    ["at_next_continue", "the CLI gets this name when the session continues"],
  ] as const)("a name that arrives %s says so (0109)", (arrival, text) => {
    const line = run({
      session_name: "Fix login",
      name_in_cli: false,
      name_arrival: arrival,
    });

    expect(sessionStates(line)).toEqual([text]);
    expect(NAME_ARRIVALS[arrival]).toBe(text);
    expect(sessionAccessibleName(line)).toContain(text);
  });

  test("a plain run has no task session state", () => {
    expect(sessionStates(run())).toEqual([]);
  });
});

describe("sessionTimesText", () => {
  test("a task session shows its start and its last use", () => {
    expect(sessionTimesText(taskSession())).toBe(
      `Started ${formatTimestamp(STARTED_AT)}. Last used ${formatTimestamp(LAST_USED_AT)}. Running.`,
    );
  });

  test("a plain run shows its start and its end", () => {
    const ended = run({ ended_at: LAST_USED_AT, exit_result: "0" });

    expect(sessionTimesText(ended)).toStartWith(
      `Started ${formatTimestamp(STARTED_AT)}. Ended ${formatTimestamp(LAST_USED_AT)}, result `,
    );
  });
});

describe("sessionAccessibleName", () => {
  test("reads the session name, the times, and both states", () => {
    const line = taskSession({ name_in_cli: false, can_reopen: false });

    expect(sessionAccessibleName(line)).toBe(
      `web add search T-2, task T-2 ${sessionTimesText(line)} name not in the CLI cannot be reopened`,
    );
  });

  test("a plain run reads its times", () => {
    expect(sessionAccessibleName(run())).toBe(sessionTimesText(run()));
  });
});

describe("offersContinue", () => {
  test("a line that cannot be reopened offers no continue action", () => {
    expect(offersContinue(taskSession({ can_reopen: false }))).toBe(false);
  });

  test("a line that can be reopened follows can_continue", () => {
    expect(offersContinue(taskSession())).toBe(true);
    expect(offersContinue(taskSession({ can_continue: false }))).toBe(false);
    expect(offersContinue(run())).toBe(true);
  });
});

describe("cannotContinueText", () => {
  test("a refused pick shows the reason as text", () => {
    expect(
      cannotContinueText(
        run({ can_continue: false, reason: "pi no longer stores it" }),
      ),
    ).toBe("Cannot continue: pi no longer stores it");
  });

  test("a refusal with no reason shows the default words", () => {
    expect(cannotContinueText(run({ can_continue: false }))).toBe(
      "Cannot continue: The CLI cannot continue this session.",
    );
  });
});
