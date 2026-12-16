// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  countAgentsText,
  deletedText,
  deleteQuestionText,
  permanentDeleteQuestionText,
  roleKindText,
  stopChoiceTexts,
  stopConfirmLabel,
  stopQuestionText,
  type StopSubject,
} from "./confirmations";

const AGENT: StopSubject = { name: "Bo", isTemp: false };
const TEMP: StopSubject = { name: "Tia", isTemp: true };

describe("role text and refusals", () => {
  test("roles read as words", () => {
    expect(roleKindText("ceo")).toBe("CEO");
    expect(roleKindText("lead")).toBe("team lead");
    expect(roleKindText("member")).toBe("member");
  });
});

describe("counted questions", () => {
  test("counts read as spoken text", () => {
    expect(countAgentsText(1)).toBe("1 agent");
    expect(countAgentsText(2)).toBe("2 agents");
    expect(countAgentsText(0)).toBe("0 agents");
  });

  test("a delete states the counted descendants (FR-006)", () => {
    const question = deleteQuestionText("Bo", 2);
    expect(question.title).toBe("Delete Bo?");
    expect(question.body).toContain("2 agents");
    expect(question.body).toContain("3 agents in all");
  });

  test("a delete without descendants names only the agent", () => {
    expect(deleteQuestionText("Bo", 0).body).toBe(
      "This deletes Bo. The action record keeps the entries.",
    );
  });

  test("a stop offers both outcomes in plain words (FR-007)", () => {
    const question = stopQuestionText(AGENT, 2);
    expect(question.title).toBe("Stop Bo?");
    expect(question.body).toContain("Only Bo stops");
    expect(question.body).toContain("2 agents below Bo keep running");
    expect(question.body).not.toContain("include_descendants");
  });

  test("a stop without descendants names the single outcome (FR-007)", () => {
    expect(stopQuestionText(AGENT, 0).body).toBe(
      "The agent's CLI is ended and the session stops.",
    );
  });

  test("a temp is ended, not stopped, with and without descendants", () => {
    expect(stopQuestionText(TEMP, 0)).toMatchObject({
      title: "End Tia?",
      body: expect.stringContaining("Tia will be removed"),
    });
    const question = stopQuestionText(TEMP, 2);
    expect(question.title).toBe("End Tia?");
    expect(question.body).toContain("Only Tia ends");
    expect(question.body).toContain("To end them too");
  });

  test("the stop choices say what each answer does", () => {
    expect(stopChoiceTexts(AGENT, 2)).toEqual([
      { label: "Stop only Bo", body: "2 agents below Bo keep running." },
      {
        label: "Stop Bo and 2 agents",
        body: "The agents below stop in the same action.",
      },
    ]);
    expect(stopChoiceTexts(TEMP, 1).map((choice) => choice.label)).toEqual([
      "End only Tia",
      "End Tia and 1 agent",
    ]);
  });

  test("the stop button names the answer picked", () => {
    expect(stopConfirmLabel(AGENT, 0, false)).toBe("Stop agent");
    expect(stopConfirmLabel(TEMP, 0, false)).toBe("End temp");
    expect(stopConfirmLabel(AGENT, 2, false)).toBe("Stop only Bo");
    expect(stopConfirmLabel(AGENT, 2, true)).toBe("Stop Bo and 2 agents");
    expect(stopConfirmLabel(TEMP, 2, true)).toBe("End Tia and 2 agents");
  });
});

describe("the permanent delete question (0044/FR-007)", () => {
  test("an agent alone says what goes and that it cannot be undone", () => {
    const question = permanentDeleteQuestionText("Zed", [], null);
    expect(question.title).toBe("Delete Zed permanently?");
    expect(question.body).toContain(
      "sessions, office additions, and secret grants",
    );
    expect(question.body).toContain("This cannot be undone.");
    expect(question.body).not.toContain("team");
  });

  test("a lead names the agents below, the count in all, and its team", () => {
    const question = permanentDeleteQuestionText("Lia", ["Max", "Ned"], "Ops");
    expect(question.body).toContain(
      "2 agents below Lia (Max, Ned), 3 agents in all",
    );
    expect(question.body).toContain("The team Ops is removed with its lead.");
  });

  test("a done delete names the agent and the agents below", () => {
    expect(deletedText("Zed", 0)).toBe("Zed was deleted.");
    expect(deletedText("Lia", 4)).toBe("Lia and 4 agents were deleted.");
  });
});
