// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { activityText, type ActivityNames } from "./activity-text";
import type { ActivityEntry } from "./board";

const NAMES: ActivityNames = {
  project: (id) => (id === "p1" ? "Docs" : null),
  assignee: (id) => (id === "a1" ? "Ada" : null),
};

function entry(overrides: Partial<ActivityEntry>): ActivityEntry {
  return {
    id: 1,
    kind: "created",
    oldValue: null,
    newValue: null,
    actor: { kind: "person" },
    at: 1000,
    ...overrides,
  };
}

describe("activity text", () => {
  test("a creation and a move name the actor and the columns", () => {
    expect(activityText(entry({}), NAMES)).toBe("You made the card");
    expect(
      activityText(
        entry({
          kind: "status",
          oldValue: "todo",
          newValue: "doing",
          actor: { kind: "agent", name: "Planner" },
        }),
        NAMES,
      ),
    ).toBe("Planner moved the card from To do to Doing");
  });

  test("a body change says that it changed and holds no text", () => {
    expect(activityText(entry({ kind: "body" }), NAMES)).toBe(
      "You changed the description",
    );
  });

  test("a link change names the project or the assignee, or says none", () => {
    expect(
      activityText(
        entry({ kind: "project", oldValue: null, newValue: "p1" }),
        NAMES,
      ),
    ).toBe("You changed the project from No project to Docs");
    expect(
      activityText(
        entry({ kind: "assignee", oldValue: "a1", newValue: "gone" }),
        NAMES,
      ),
    ).toBe("You changed the assignee from Ada to an agent that is gone");
  });

  test("a title change names both titles", () => {
    expect(
      activityText(
        entry({ kind: "title", oldValue: "A", newValue: "B" }),
        NAMES,
      ),
    ).toBe("You changed the title from A to B");
  });

  test("a removed comment names its author", () => {
    expect(activityText(entry({ kind: "comment_removed" }), NAMES)).toBe(
      "You removed your comment",
    );
    expect(
      activityText(entry({ kind: "comment_removed", oldValue: "Ada" }), NAMES),
    ).toBe("You removed the comment by Ada");
  });

  test("an attachment added, removed, or copied by an agent names the file", () => {
    expect(
      activityText(
        entry({ kind: "attachment_added", newValue: "plan.png" }),
        NAMES,
      ),
    ).toBe("You added the attachment plan.png");
    expect(
      activityText(
        entry({
          kind: "attachment_removed",
          oldValue: "plan.png",
          actor: { kind: "agent", name: "Ada" },
        }),
        NAMES,
      ),
    ).toBe("Ada removed the attachment plan.png");
    expect(
      activityText(
        entry({
          kind: "attachment_copied",
          newValue: "plan.png",
          actor: { kind: "agent", name: "Ada" },
        }),
        NAMES,
      ),
    ).toBe("Ada got a copy of the attachment plan.png");
  });

  test("the office and the missing history have their own words", () => {
    expect(
      activityText(
        entry({ kind: "assignee", oldValue: "a1", actor: { kind: "office" } }),
        NAMES,
      ),
    ).toStartWith("The office changed the assignee");
    expect(activityText(entry({ kind: "history_not_kept" }), NAMES)).toBe(
      "Earlier history was not kept",
    );
  });
});
