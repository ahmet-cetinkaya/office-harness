// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  archivedText,
  archiveQuestionText,
  restoredText,
  restoreQuestionText,
  stopFailedText,
  type ArchiveFacts,
} from "./archive-text";

const ALONE: ArchiveFacts = {
  name: "Eve",
  belowCount: 0,
  tempNames: [],
  teamNames: [],
  isCeo: false,
};

describe("the archive question", () => {
  test("an agent alone names itself and says that it can be restored", () => {
    const question = archiveQuestionText(ALONE);
    expect(question.title).toBe("Archive Eve?");
    expect(question.paragraphs[0]).toBe("Eve goes to the archive.");
    expect(question.paragraphs.join(" ")).toContain("You can restore them.");
    expect(question.paragraphs).toHaveLength(2);
  });

  test("a lead counts the agents below it and the total", () => {
    const question = archiveQuestionText({
      ...ALONE,
      name: "Bo",
      belowCount: 4,
      teamNames: ["Web"],
    });
    expect(question.paragraphs[0]).toBe(
      "Bo and 4 agents below it go to the archive, 5 agents in all.",
    );
    expect(question.paragraphs).toContain(
      "The team Web goes to the archive with its lead.",
    );
  });

  test("temps are named as ended, one or many", () => {
    expect(
      archiveQuestionText({ ...ALONE, tempNames: ["Tmp"] }).paragraphs,
    ).toContain("1 temp below them ends: Tmp.");
    expect(
      archiveQuestionText({ ...ALONE, tempNames: ["Tmp", "Tia"] }).paragraphs,
    ).toContain("2 temps below them end: Tmp, Tia.");
  });

  test("several teams are listed with their leads", () => {
    const paragraphs = archiveQuestionText({
      ...ALONE,
      teamNames: ["Web", "Ops", "Data"],
    }).paragraphs;
    expect(paragraphs).toContain(
      "The teams Web, Ops and Data go to the archive with their leads.",
    );
  });

  test("the CEO's question says that agents without a role stay active", () => {
    expect(archiveQuestionText({ ...ALONE, isCeo: true }).paragraphs).toContain(
      "Agents without a role stay active.",
    );
  });
});

describe("the archive result and refusal", () => {
  test("a done archive names the agent and the agents below", () => {
    expect(archivedText("Eve", 0)).toBe("Eve was archived.");
    expect(archivedText("Bo", 1)).toBe("Bo and 1 agent were archived.");
    expect(archivedText("Bo", 4)).toBe("Bo and 4 agents were archived.");
  });

  test("a failed stop names the agents that did not stop and what the attempt stopped and ended", () => {
    const facts = { name: "Bo", stoppedNames: [], endedTempNames: [] };
    expect(stopFailedText({ ...facts, failedNames: ["Bo"] })).toBe(
      "Bo was not archived because Bo did not stop.",
    );
    expect(
      stopFailedText({ ...facts, failedNames: ["Cy"], stoppedNames: ["Bo"] }),
    ).toBe(
      "Bo was not archived because Cy did not stop. Bo is stopped. Every agent stays active.",
    );
    expect(
      stopFailedText({
        name: "Bo",
        failedNames: ["Cy", "Dee"],
        stoppedNames: ["Bo", "Eve"],
        endedTempNames: ["Tia"],
      }),
    ).toBe(
      "Bo was not archived because Cy and Dee did not stop. Bo and Eve are stopped, and Tia ended. Every agent stays active.",
    );
  });
});

describe("the restore question and result", () => {
  const FACTS = {
    name: "Lia",
    belowCount: 0,
    teamName: null,
    withoutTeamNames: [],
  };

  test("an agent alone comes back stopped", () => {
    const question = restoreQuestionText(FACTS);
    expect(question.title).toBe("Restore Lia?");
    expect(question.paragraphs[0]).toBe("Lia comes back stopped.");
  });

  test("a lead names the team and the count", () => {
    const question = restoreQuestionText({
      ...FACTS,
      belowCount: 4,
      teamName: "Ops",
    });
    expect(question.paragraphs[0]).toContain("5 agents in all");
    expect(question.paragraphs).toContain(
      "The team Ops comes back with its lead.",
    );
  });

  test("an agent whose lead is not active is named with the reason", () => {
    expect(
      restoreQuestionText({ ...FACTS, withoutTeamNames: ["Orla"] }).paragraphs,
    ).toContain("Orla: no team, because its team is not active.");
  });

  test("the result adds one sentence for each agent that moved to No team", () => {
    expect(restoredText("Zed", 0, [{ name: "Zed", reasonText: null }])).toBe(
      "Zed was restored.",
    );
    expect(
      restoredText("Orla", 0, [
        { name: "Orla", reasonText: "its lead is not active" },
      ]),
    ).toBe(
      "Orla was restored. Orla is now an agent without a role in No team, because its lead is not active.",
    );
    expect(restoredText("Lia", 2, [])).toBe("Lia and 2 agents were restored.");
  });
});
