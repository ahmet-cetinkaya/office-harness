// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  baseText,
  choiceGroupName,
  choiceLabel,
  commitCountText,
  comparisonHeader,
  emptyAgainstBaseText,
  nextChangesChoice,
  NO_COMMIT_TEXT,
  NO_SHARED_HISTORY_TEXT,
  shortCommit,
  stoppedText,
  type ComparedAnswer,
} from "./branch-compare";

const COMMIT = "0123456789abcdef0123456789abcdef01234567";
const OTHER_COMMIT = "fedcba9876543210fedcba9876543210fedcba98";

function compared(overrides: Partial<ComparedAnswer> = {}): ComparedAnswer {
  return {
    state: "compared",
    base: "main",
    base_kind: "branch",
    tip: { kind: "branch", name: "agent/work" },
    agent_branch: "agent/work",
    tip_is_agent_branch: true,
    merge_base: COMMIT,
    merge_base_ambiguous: false,
    ahead: 3,
    ahead_more: false,
    behind: 2,
    behind_more: false,
    files: [],
    more: 0,
    read_at: 0,
    ...overrides,
  };
}

describe("choice", () => {
  test("labels both values", () => {
    expect(choiceLabel("since_last_commit")).toBe("Since last commit");
    expect(choiceLabel("against_base")).toBe("Against base");
  });

  test("the group name holds the selected value", () => {
    expect(choiceGroupName("against_base")).toBe("Changes shown: Against base");
  });
});

describe("nextChangesChoice", () => {
  test("Left and Right move between the two values", () => {
    expect(nextChangesChoice("since_last_commit", "ArrowRight")).toBe(
      "against_base",
    );
    expect(nextChangesChoice("against_base", "ArrowRight")).toBe(
      "since_last_commit",
    );
    expect(nextChangesChoice("since_last_commit", "ArrowLeft")).toBe(
      "against_base",
    );
    expect(nextChangesChoice("against_base", "ArrowLeft")).toBe(
      "since_last_commit",
    );
  });

  test("another key moves nothing", () => {
    expect(nextChangesChoice("against_base", "Tab")).toBeNull();
  });
});

describe("shortCommit and baseText", () => {
  test("a commit is 7 characters", () => {
    expect(shortCommit(COMMIT)).toBe("0123456");
  });

  test("a commit base shows short, a branch base by name", () => {
    expect(baseText(COMMIT, "commit")).toBe("0123456");
    expect(baseText("main", "branch")).toBe("main");
  });

  test("a hostile branch name is made visible", () => {
    const text = baseText("<script>\u001b‮", "branch");
    expect(text).toContain("<script>");
    expect(text).not.toContain("\u001b");
    expect(text).not.toContain("‮");
  });
});

describe("commitCountText", () => {
  test("0, 1, many, the cap, and above", () => {
    expect(commitCountText(0, false)).toBe("0 commits");
    expect(commitCountText(1, false)).toBe("1 commit");
    expect(commitCountText(10_000, false)).toBe("10,000 commits");
    expect(commitCountText(10_000, true)).toBe("more than 10,000 commits");
  });
});

describe("comparisonHeader", () => {
  test("shows base, tip, merge base, ahead and behind", () => {
    expect(comparisonHeader(compared())).toEqual([
      "Base: main",
      "Tip: agent/work",
      "Merge base: 0123456",
      "Ahead: 3 commits",
      "Behind: 2 commits",
    ]);
  });

  test("shows a commit base as 7 characters", () => {
    const lines = comparisonHeader(
      compared({ base: OTHER_COMMIT, base_kind: "commit" }),
    );
    expect(lines[0]).toBe("Base: fedcba9");
  });

  test("shows a detached tip with the short id", () => {
    const lines = comparisonHeader(
      compared({
        tip: { kind: "detached", commit: OTHER_COMMIT },
        tip_is_agent_branch: false,
      }),
    );
    expect(lines[1]).toBe("Tip: detached at fedcba9");
  });

  test("says that more than one merge base exists", () => {
    const lines = comparisonHeader(compared({ merge_base_ambiguous: true }));
    expect(lines[2]).toBe(
      "Merge base: 0123456 (more than one merge base exists)",
    );
  });

  test("shows counts above the cap", () => {
    const lines = comparisonHeader(
      compared({ ahead: 10_000, ahead_more: true, behind: 0 }),
    );
    expect(lines[3]).toBe("Ahead: more than 10,000 commits");
    expect(lines[4]).toBe("Behind: 0 commits");
  });

  test("names the agent's branch when the tip is another branch", () => {
    const lines = comparisonHeader(
      compared({
        tip: { kind: "branch", name: "other" },
        tip_is_agent_branch: false,
      }),
    );
    expect(lines.at(-1)).toBe(
      "The checkout is on other, not on the agent's branch agent/work.",
    );
  });

  test("adds no such line when the tip is the agent's branch", () => {
    expect(comparisonHeader(compared())).toHaveLength(5);
  });
});

describe("emptyAgainstBaseText", () => {
  test("names the base and the tip with no commits ahead", () => {
    expect(emptyAgainstBaseText(compared({ ahead: 0 }))).toBe(
      "No change against base: main and agent/work.",
    );
  });

  test("names the commits ahead with no net change", () => {
    expect(emptyAgainstBaseText(compared({ ahead: 2 }))).toBe(
      "No change against base: main and agent/work. The branch is 2 commits ahead with no net change inside the root.",
    );
  });

  test("names a count above the cap", () => {
    expect(
      emptyAgainstBaseText(compared({ ahead: 10_000, ahead_more: true })),
    ).toContain("more than 10,000 commits ahead");
  });
});

describe("stoppedText", () => {
  test("names a missing base", () => {
    expect(
      stoppedText({
        state: "base_missing",
        base: "gone",
        base_kind: "branch",
        read_at: 0,
      }),
    ).toBe("The base gone cannot be found.");
  });

  test("shows a hostile missing base as visible text", () => {
    const text = stoppedText({
      state: "base_missing",
      base: "a\u001b‮b",
      base_kind: "branch",
      read_at: 0,
    });
    expect(text).not.toContain("\u001b");
    expect(text).not.toContain("‮");
  });

  test("states no shared history and no commit", () => {
    expect(
      stoppedText({
        state: "no_shared_history",
        base: "main",
        base_kind: "branch",
        read_at: 0,
      }),
    ).toBe(NO_SHARED_HISTORY_TEXT);
    expect(stoppedText({ state: "no_commit", read_at: 0 })).toBe(
      NO_COMMIT_TEXT,
    );
  });
});
