// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import writtenState from "../../../../../../modules/agent/domain/src/value_objects/setup_state.written.json";
import { allowsNext, cliResultText, readCliCheck } from "./cli-result";
import {
  emptySetup,
  readSetupState,
  SETUP_STEPS,
  writeSetupState,
  type SetupState,
  type SetupStatus,
} from "./setup-state";
import {
  firstUnfinishedStep,
  nextStep,
  previousStep,
  setupStateText,
  stepCountText,
} from "./setup-steps";
import { CARD_ACTIONS, guideText, structureText } from "./setup-texts";
import { showsByItself, type OfficeContent } from "./show-rule";

const setupAt = (change: Partial<SetupState>): SetupState => ({
  ...emptySetup(),
  status: "in_progress",
  ...change,
});

describe("the stored setup state", () => {
  test("reads back what it wrote", () => {
    const state = setupAt({ step: "project" });
    state.values.folder = "/work";
    state.values.startCeo = false;
    state.made.ceoId = "agent-1";
    expect(readSetupState(writeSetupState(state))).toEqual(state);
  });

  // The server refuses a value that it does not know, and its test reads the
  // same file.
  test("holds exactly the values that the server's test accepts", () => {
    const { step, values, made } = writtenState;
    const state = setupAt({ step: step as SetupState["step"], values, made });
    expect(JSON.parse(writeSetupState(state))).toEqual(writtenState);
    expect(Object.keys(values)).toEqual(Object.keys(emptySetup().values));
    expect(Object.keys(made)).toEqual(Object.keys(emptySetup().made));
  });

  test("a setup that is not started is the empty text", () => {
    expect(writeSetupState(emptySetup())).toBe("");
    expect(readSetupState("")).toEqual(emptySetup());
  });

  test.each([
    "{",
    "[]",
    "null",
    '{"state":"paused","step":"cli"}',
    '{"state":"done"}',
  ])("%s reads as not started", (text) => {
    expect(readSetupState(text)).toEqual(emptySetup());
  });

  test("a missing or wrong field takes its default", () => {
    const read = readSetupState(
      '{"state":"in_progress","step":"ceo","values":{"folder":7,"command":"codex"}}',
    );
    expect(read.values).toEqual({ ...emptySetup().values, command: "codex" });
    expect(read.made).toEqual(emptySetup().made);
  });
});

describe("the steps", () => {
  test("go forward and back and stop at the ends", () => {
    expect(SETUP_STEPS.map(nextStep)).toEqual([
      "cli",
      "ceo",
      "project",
      "look",
      "done",
      "done",
    ]);
    expect(SETUP_STEPS.map(previousStep)).toEqual([
      "welcome",
      "welcome",
      "cli",
      "ceo",
      "project",
      "look",
    ]);
  });

  test("are counted from the CLI step on (FR-002)", () => {
    expect(SETUP_STEPS.map(stepCountText)).toEqual([
      null,
      "Step 1 of 5",
      "Step 2 of 5",
      "Step 3 of 5",
      "Step 4 of 5",
      "Step 5 of 5",
    ]);
  });

  test("Continue opens the step reached, or the CEO step while no CEO is known", () => {
    const made = { ...emptySetup().made, ceoId: "agent-1" };
    expect(firstUnfinishedStep(setupAt({ step: "cli" }))).toBe("cli");
    expect(firstUnfinishedStep(setupAt({ step: "look" }))).toBe("ceo");
    expect(firstUnfinishedStep(setupAt({ step: "look", made }))).toBe("look");
  });
});

test("the wizard shows by itself by the state and the office (D5)", () => {
  const shown: Record<SetupStatus, OfficeContent[]> = {
    not_started: ["empty"],
    in_progress: ["empty", "in_use"],
    skipped: [],
    done: [],
  };
  const offices: OfficeContent[] = ["empty", "in_use", "unreachable"];
  for (const [status, expected] of Object.entries(shown)) {
    expect(
      offices.filter((office) => showsByItself(status as SetupStatus, office)),
    ).toEqual(expected);
  }
});

describe("the CLI check", () => {
  const resultOf = (outcome: string, reason?: string) =>
    readCliCheck({ outcome, program: "claude", reason });

  test("each result has its text, and Next is on for 2 of 4 (SC-002)", () => {
    const results = [
      resultOf("signed_in"),
      resultOf("not_signed_in", 'It said "Not logged in".'),
      resultOf("cannot_check", "no_known_check"),
      resultOf("not_found"),
    ];
    expect(results.map(cliResultText)).toEqual([
      { title: "Found and signed in", detail: null },
      { title: "Found, not signed in", detail: 'It said "Not logged in".' },
      {
        title: "Found, sign-in cannot be checked",
        detail: "The office knows no sign-in check for this CLI.",
      },
      {
        title: "Not found",
        detail: "The program claude is not on your path.",
      },
    ]);
    expect(results.map(allowsNext)).toEqual([true, false, true, false]);
  });

  test("each reason has its own sentence, and an unknown one is unclear", () => {
    const words = [
      "no_known_check",
      "own_arguments",
      "sign_in_key_set",
      "timed_out",
      "could_not_run",
      "unclear",
    ];
    const details = words.map(
      (word) => cliResultText(resultOf("cannot_check", word)).detail,
    );
    expect(new Set(details).size).toBe(words.length);
    expect(cliResultText(resultOf("cannot_check", "new_word")).detail).toBe(
      details[details.length - 1],
    );
  });
});

describe("the texts", () => {
  test("the structure line names the state of the setting (SC-011)", () => {
    expect(structureText(true)).toContain("It is on now.");
    expect(structureText(false)).toContain("It is off now");
  });

  test("the guide line names the guide that applies", () => {
    expect(guideText("default")).toContain("default CEO guide");
    expect(guideText("custom")).toContain("custom CEO guide");
  });

  test("the card says each state and its action (SC-007)", () => {
    const rows = (
      ["not_started", "in_progress", "skipped", "done"] as const
    ).map((status) => [
      setupStateText(setupAt({ status, step: "ceo" })),
      CARD_ACTIONS[status],
    ]);
    expect(rows).toEqual([
      ["Not started", "Start setup"],
      ["In progress at step 2", "Continue setup"],
      ["Skipped", "Continue setup"],
      ["Done", "Run setup again"],
    ]);
    expect(setupStateText(setupAt({ step: "welcome" }))).toBe(
      "In progress at the welcome",
    );
  });
});
