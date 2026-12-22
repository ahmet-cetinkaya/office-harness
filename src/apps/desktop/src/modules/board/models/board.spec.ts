// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  ADD_NOT_CONFIRMED_HINT,
  EDIT_NOT_CONFIRMED_HINT,
  cardsIn,
  changerText,
  conflictText,
  countText,
  initialsOf,
  isBoardEmpty,
  moveTargets,
  neighbourStatus,
  placeOf,
  placeText,
  readActivity,
  readCard,
  readCardDetails,
  readCardPage,
  readComment,
  readComments,
  deleteBodyText,
  withActivityEntry,
  withComment,
  withoutComment,
  readCards,
  relativeTimeText,
  visibleCards,
  type Card,
} from "./board";

import { card, toWire } from "./card-fixture";

describe("board reading", () => {
  test("a card is read field by field and a malformed one is null", () => {
    expect(readCard({ ...(toWire(card()) as object), extra: 1 })).toEqual(
      card(),
    );
    expect(
      readCard({ ...(toWire(card()) as object), status: "later" }),
    ).toBeNull();
    expect(readCard({ id: "c1" })).toBeNull();
    expect(readCard(null)).toBeNull();
  });

  test("a card needs its links, its changer, and its revision", () => {
    const wire = toWire(card()) as Record<string, unknown>;
    expect(readCard({ ...wire, project_id: undefined })).toBeNull();
    expect(readCard({ ...wire, revision: "1" })).toBeNull();
    expect(readCard({ ...wire, changer: { kind: "robot" } })).toBeNull();
    expect(readCard({ ...wire, changer: { kind: "agent" } })).toBeNull();
    expect(
      readCard({
        ...wire,
        project_id: "p1",
        assignee_id: "a1",
        changer: { kind: "agent", name: "Lead" },
      }),
    ).toEqual(
      card({
        projectId: "p1",
        assigneeId: "a1",
        changer: { kind: "agent", name: "Lead" },
      }),
    );
  });

  test("details need the note, and the list drops malformed entries", () => {
    expect(
      readCardDetails({ ...(toWire(card()) as object), note: "n" })?.note,
    ).toBe("n");
    expect(readCardDetails(toWire(card()))).toBeNull();
    expect(readCards({ cards: [toWire(card()), { id: 3 }] })).toEqual([card()]);
    expect(readCards({})).toEqual([]);
  });
});

describe("board order and place", () => {
  const cards = [
    card({ id: "a", seq: 5 }),
    card({ id: "b", seq: 2, status: "doing" }),
    card({ id: "c", seq: 3 }),
    card({ id: "d", seq: 9 }),
  ];

  test("a column lists its cards by seq", () => {
    expect(cardsIn(cards, "todo").map((item) => item.id)).toEqual([
      "c",
      "a",
      "d",
    ]);
  });

  test("the place is the rank by seq inside the column", () => {
    expect(placeOf(cards, cards[0])).toEqual({ place: 2, total: 3 });
    expect(placeText(cards, cards[1])).toBe("Doing, 1 of 1");
  });
});

describe("board moves", () => {
  test("a neighbour is null past the first and the last column", () => {
    expect(neighbourStatus("todo", -1)).toBeNull();
    expect(neighbourStatus("todo", 1)).toBe("doing");
    expect(neighbourStatus("done", 1)).toBeNull();
  });

  test("the Actions list offers every other column", () => {
    expect(moveTargets(card({ status: "doing" })).map((c) => c.status)).toEqual(
      ["todo", "blocked", "done"],
    );
  });
});

describe("empty board", () => {
  test("the board is empty only when it is loaded and has no cards", () => {
    expect(isBoardEmpty([], true)).toBe(true);
    expect(isBoardEmpty([], false)).toBe(false);
    expect(isBoardEmpty([card()], true)).toBe(false);
  });
});

describe("project choice", () => {
  // 3 projects and 30 cards: 10 each, 5 of them with no project (0029/SC-007).
  const projects = ["p1", "p2", "p3"];
  const cards = Array.from({ length: 30 }, (_, index) =>
    card({
      id: `c${index}`,
      seq: index,
      status: index % 2 === 0 ? "todo" : "doing",
      projectId: index < 15 ? null : projects[index % 3],
    }),
  );

  test("a picked project shows exactly its cards and the columns add up", () => {
    for (const project of projects) {
      const shown = visibleCards(cards, project);
      expect(shown.every((item) => item.projectId === project)).toBe(true);
      expect(
        cardsIn(shown, "todo").length + cardsIn(shown, "doing").length,
      ).toBe(shown.length);
    }
  });

  test("All projects shows every card, and a card with no project shows only there", () => {
    expect(visibleCards(cards, null)).toHaveLength(30);
    const noProject = cards.filter((item) => item.projectId === null);
    for (const project of projects) {
      const ids = visibleCards(cards, project).map((item) => item.id);
      expect(noProject.some((item) => ids.includes(item.id))).toBe(false);
    }
  });

  test("the place counts only the visible cards", () => {
    const shown = visibleCards(cards, "p1");
    const last = shown[shown.length - 1];
    expect(placeText(shown, last)).toBe(
      `${last.status === "todo" ? "To do" : "Doing"}, ${cardsIn(shown, last.status).length} of ${cardsIn(shown, last.status).length}`,
    );
  });
});

describe("who changed a card", () => {
  test("the changer reads as text", () => {
    expect(changerText({ kind: "person" })).toBe("Changed by you");
    expect(changerText({ kind: "agent", name: "Lead" })).toBe(
      "Changed by Lead",
    );
    expect(changerText({ kind: "office" })).toBe("Changed by the office");
  });

  test("a conflict names the agent or the office that changed the card", () => {
    const by = (changer: Card["changer"]) => card({ changer });
    expect(
      conflictText(by({ kind: "agent", name: "Lead" }), "fallback"),
    ).toContain("Lead");
    expect(conflictText(by({ kind: "office" }), "fallback")).toContain(
      "the office",
    );
    expect(conflictText(by({ kind: "person" }), "fallback")).toBe("fallback");
    expect(conflictText(null, "fallback")).toBe("fallback");
  });
});

describe("card times, counts, and excerpt", () => {
  const wire = toWire(card()) as Record<string, unknown>;

  test("a card with no time and no counts reads as null times and 0 counts", () => {
    const optionalKeys = [
      "created_at",
      "changed_at",
      "comment_count",
      "attachment_count",
    ];
    const bare = Object.fromEntries(
      Object.entries(wire).filter(([key]) => !optionalKeys.includes(key)),
    );
    expect(readCard(bare)).toEqual(card());
  });

  test("times and counts of the server are kept, and a bad count reads as 0", () => {
    const read = readCard({
      ...wire,
      created_at: 1_000,
      changed_at: 2_000,
      comment_count: 2,
      attachment_count: -1,
    });
    expect(read?.createdAt).toBe(1_000);
    expect(read?.changedAt).toBe(2_000);
    expect(read?.commentCount).toBe(2);
    expect(read?.attachmentCount).toBe(0);
  });

  test("the excerpt is the start of the body without marks", () => {
    expect(
      readCard({ ...wire, body_start: "# Plan\n\nDo **it** now" })?.excerpt,
    ).toBe("Plan Do it now");
    expect(readCard({ ...wire, body_start: "" })?.excerpt).toBe("");
  });

  test("an answer without the start of the body has no excerpt yet", () => {
    const withoutStart = { ...wire, body_start: undefined };
    expect(readCard(withoutStart)?.excerpt).toBeNull();
    expect(readCard({ ...withoutStart, note: "# Plan" })?.excerpt).toBeNull();
  });
});

describe("card time text", () => {
  const NOW = 10 * 24 * 3_600_000;
  const minutesAgo = (count: number) => NOW - count * 60_000;

  test("a time reads in its largest whole unit", () => {
    expect(relativeTimeText(NOW - 5_000, NOW)).toBe("just now");
    expect(relativeTimeText(minutesAgo(5), NOW)).toBe("5 minutes ago");
    expect(relativeTimeText(minutesAgo(180), NOW)).toBe("3 hours ago");
    expect(relativeTimeText(minutesAgo(3 * 24 * 60), NOW)).toBe("3 days ago");
  });

  test("a time in the future reads as now", () => {
    expect(relativeTimeText(NOW + 60_000, NOW)).toBe("just now");
  });

  test("a count names its noun in the singular or the plural", () => {
    expect(countText(1, "comment")).toBe("1 comment");
    expect(countText(2, "attachment")).toBe("2 attachments");
  });

  test("initials are the first letters of the first two words", () => {
    expect(initialsOf("ada lovelace byron")).toBe("AL");
    expect(initialsOf("  Ada ")).toBe("A");
    expect(initialsOf("")).toBe("");
  });
});

describe("not confirmed hints", () => {
  test("the hint of an edit does not promise that a repeated save keeps one card", () => {
    expect(ADD_NOT_CONFIRMED_HINT).toContain("a repeated save keeps one card");
    expect(EDIT_NOT_CONFIRMED_HINT).not.toContain("keeps one card");
    expect(EDIT_NOT_CONFIRMED_HINT).toContain("changed in another window");
  });
});

const COMMENT_WIRE = {
  id: "m1",
  card_id: "c1",
  text: "You, 5 minutes ago",
  author: { kind: "agent", id: "a1", name: "Ada" },
  created_at: 1000,
  edited_at: null,
  mention_ids: ["a2", 5],
};

const ACTIVITY_WIRE = {
  id: 7,
  kind: "status",
  old_value: "todo",
  new_value: "doing",
  actor: { kind: "agent", name: "Ada" },
  at: 2000,
};

describe("comment and activity reading", () => {
  test("a comment keeps its author apart from its text", () => {
    expect(readComment(COMMENT_WIRE)).toEqual({
      id: "m1",
      cardId: "c1",
      text: "You, 5 minutes ago",
      author: { kind: "agent", id: "a1", name: "Ada" },
      createdAt: 1000,
      editedAt: null,
      mentionIds: ["a2"],
    });
    expect(
      readComment({ ...COMMENT_WIRE, author: { kind: "person" } }),
    ).toMatchObject({
      author: { kind: "person" },
    });
  });

  test("a malformed comment is null and a list drops it", () => {
    expect(readComment({ ...COMMENT_WIRE, text: 5 })).toBeNull();
    expect(
      readComment({ ...COMMENT_WIRE, author: { kind: "agent" } }),
    ).toBeNull();
    expect(readComment(null)).toBeNull();
    expect(readComments([COMMENT_WIRE, { id: "x" }])).toHaveLength(1);
    expect(readComments(undefined)).toEqual([]);
  });

  test("an activity entry is read with its actor and an unknown kind is dropped", () => {
    expect(
      readActivity([ACTIVITY_WIRE, { ...ACTIVITY_WIRE, id: 8, kind: "later" }]),
    ).toEqual([
      {
        id: 7,
        kind: "status",
        oldValue: "todo",
        newValue: "doing",
        actor: { kind: "agent", name: "Ada" },
        at: 2000,
      },
    ]);
  });

  test("a card page carries the card, its comments, and its activity", () => {
    const wire = {
      card: { ...(toWire(card()) as object), note: "n" },
      comments: [COMMENT_WIRE],
      activity: [ACTIVITY_WIRE],
      activity_trimmed: true,
    };
    const page = readCardPage(wire);
    expect(page?.card.note).toBe("n");
    expect(page?.comments).toHaveLength(1);
    expect(page?.activity).toHaveLength(1);
    expect(page?.isActivityTrimmed).toBe(true);
    expect(page?.attachments).toEqual([]);
    expect(readCardPage({ card: {} })).toBeNull();
  });

  test("a card page carries its attachments", () => {
    const page = readCardPage({
      card: { ...(toWire(card()) as object), note: "" },
      attachments: [
        {
          id: "a1",
          card_id: "c1",
          name: "plan.png",
          kind: "png",
          size: 10,
          author: { kind: "person" },
          created_at: 1,
          missing: false,
        },
      ],
    });
    expect(page?.attachments).toMatchObject([{ id: "a1", name: "plan.png" }]);
  });

  test("an answer without comments or activity reads as none", () => {
    const page = readCardPage({
      card: { ...(toWire(card()) as object), note: "" },
    });
    expect(page).toMatchObject({
      comments: [],
      activity: [],
      isActivityTrimmed: false,
    });
  });
});

describe("comment and activity lists", () => {
  const first = readComment(COMMENT_WIRE)!;
  const second = { ...first, id: "m2", createdAt: 2000 };

  test("a new comment goes last and a known one is replaced in place", () => {
    expect(withComment([first], second).map((item) => item.id)).toEqual([
      "m1",
      "m2",
    ]);
    const edited = { ...first, text: "new", editedAt: 3000 };
    expect(withComment([first, second], edited)).toEqual([edited, second]);
  });

  test("a comment is removed by its id", () => {
    expect(withoutComment([first, second], "m1")).toEqual([second]);
  });

  test("an activity entry goes in newest first and is kept once", () => {
    const [older] = readActivity([ACTIVITY_WIRE]);
    const newer = { ...older, id: 9 };
    expect(withActivityEntry([older], newer).map((item) => item.id)).toEqual([
      9, 7,
    ]);
    expect(withActivityEntry([newer, older], newer)).toHaveLength(2);
  });
});

describe("delete question", () => {
  test("the text names the comments of the card", () => {
    expect(deleteBodyText(card({ commentCount: 3 }))).toContain("3 comments");
    expect(deleteBodyText(card({ commentCount: 1 }))).toContain("1 comment ");
    expect(deleteBodyText(card())).not.toContain("comment");
  });

  test("the text names the comments and the attachments that go with the card", () => {
    expect(deleteBodyText(card({ commentCount: 3, attachmentCount: 2 }))).toBe(
      "The card with its 3 comments and 2 attachments leaves the board in every window. It cannot be undone.",
    );
    expect(deleteBodyText(card({ attachmentCount: 1 }))).toContain(
      "with its 1 attachment leaves",
    );
    expect(deleteBodyText(card())).not.toContain("attachment");
  });
});
