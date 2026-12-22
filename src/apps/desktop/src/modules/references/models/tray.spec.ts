// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { ReferenceDraft } from "../../files";
import type { Reference } from "./reference";
import {
  addedText,
  addReferences,
  editNote,
  firstLineOf,
  keepTraysOfAgents,
  moveReference,
  referenceSummary,
  removeAllQuestion,
  removeReference,
  trayCountText,
  trayOf,
  withTray,
  type Trays,
} from "./tray";

function draft(overrides: Partial<ReferenceDraft> = {}): ReferenceDraft {
  return {
    path: "src/app.ts",
    side: "new",
    source: "file",
    first: 10,
    last: 20,
    text: ["const a = 1;"],
    commit: null,
    isSecret: false,
    ...overrides,
  };
}

let counter = 0;
const nextId = () => `ref-${++counter}`;

function trayOfPaths(...paths: string[]): readonly Reference[] {
  const added = addReferences(
    [],
    "a",
    paths.map((path) => draft({ path })),
    nextId,
  );
  return added.tray;
}

const pathsOf = (tray: readonly Reference[]) => tray.map((r) => r.path);

describe("addReferences", () => {
  test("appends a reference with the agent, an empty note, and the draft", () => {
    const { tray, refusal } = addReferences([], "a", [draft()], nextId);
    expect(refusal).toBeNull();
    expect(tray).toHaveLength(1);
    expect(tray[0]).toMatchObject({
      agentId: "a",
      note: "",
      path: "src/app.ts",
      first: 10,
      last: 20,
    });
  });

  test("keeps the order of the drafts after the references of the tray", () => {
    const first = trayOfPaths("one.ts");
    const { tray } = addReferences(
      first,
      "a",
      [draft({ path: "two.ts" })],
      nextId,
    );
    expect(pathsOf(tray)).toEqual(["one.ts", "two.ts"]);
  });

  test("refuses the 51st reference and leaves the tray as it was", () => {
    const full = trayOfPaths(
      ...Array.from({ length: 50 }, (_, i) => `f${i}.ts`),
    );
    const { tray, refusal } = addReferences(full, "a", [draft()], nextId);
    expect(refusal).toBe("The tray holds 50 references");
    expect(tray).toBe(full);
  });

  test("refuses drafts that together pass the limit, and adds none", () => {
    const almost = trayOfPaths(
      ...Array.from({ length: 49 }, (_, i) => `f${i}.ts`),
    );
    const { tray, refusal } = addReferences(
      almost,
      "a",
      [draft(), draft({ side: "old" })],
      nextId,
    );
    expect(refusal).toBe("The tray holds 50 references");
    expect(tray).toHaveLength(49);
  });

  test("refuses a path with a control character", () => {
    const { tray, refusal } = addReferences(
      [],
      "a",
      [draft({ path: "a\u0007b.ts" })],
      nextId,
    );
    expect(refusal).toBe("The path holds a control character");
    expect(tray).toHaveLength(0);
  });
});

describe("moveReference", () => {
  const tray = trayOfPaths("one.ts", "two.ts", "three.ts");

  test("moves a reference up by one place", () => {
    const moved = moveReference(tray, tray[2]!.id, -1);
    expect(pathsOf(moved)).toEqual(["one.ts", "three.ts", "two.ts"]);
  });

  test("moves a reference down by one place", () => {
    const moved = moveReference(tray, tray[0]!.id, 1);
    expect(pathsOf(moved)).toEqual(["two.ts", "one.ts", "three.ts"]);
  });

  test("keeps the tray when the first moves up or the last moves down", () => {
    expect(moveReference(tray, tray[0]!.id, -1)).toBe(tray);
    expect(moveReference(tray, tray[2]!.id, 1)).toBe(tray);
  });

  test("keeps the tray for an id that is not in it", () => {
    expect(moveReference(tray, "missing", 1)).toBe(tray);
  });
});

describe("removeReference", () => {
  test("removes one reference and keeps the order of the others", () => {
    const tray = trayOfPaths("one.ts", "two.ts", "three.ts");
    expect(pathsOf(removeReference(tray, tray[1]!.id))).toEqual([
      "one.ts",
      "three.ts",
    ]);
  });
});

describe("removeAllQuestion", () => {
  test("asks with the count and the agent, and confirms with Remove all", () => {
    const question = removeAllQuestion(3, "Ada");
    expect(question.title).toBe("Remove all references?");
    expect(question.body).toBe("Remove the 3 references in the tray of Ada?");
    expect(question.confirmLabel).toBe("Remove all");
    expect(question.isDestructive).toBe(true);
  });

  test("uses the singular for one reference", () => {
    expect(removeAllQuestion(1, "Ada").body).toBe(
      "Remove the 1 reference in the tray of Ada?",
    );
  });
});

describe("editNote", () => {
  const tray = trayOfPaths("one.ts");
  const id = tray[0]!.id;

  test("sets the note of one reference", () => {
    const { tray: edited, refusal } = editNote(tray, id, "why is this async");
    expect(refusal).toBeNull();
    expect(edited[0]?.note).toBe("why is this async");
  });

  test("takes a note of 300 characters", () => {
    expect(editNote(tray, id, "x".repeat(300)).refusal).toBeNull();
  });

  test("refuses a note of 301 characters", () => {
    const { tray: kept, refusal } = editNote(tray, id, "x".repeat(301));
    expect(refusal).toBe("A note holds at most 300 characters");
    expect(kept).toBe(tray);
  });

  test("counts a character outside the basic plane once", () => {
    expect(editNote(tray, id, "\u{1F600}".repeat(300)).refusal).toBeNull();
  });

  test("refuses a note with a line feed", () => {
    const { tray: kept, refusal } = editNote(tray, id, "one\ntwo");
    expect(refusal).toBe("A note holds no line break or control character");
    expect(kept).toBe(tray);
  });
});

describe("firstLineOf", () => {
  const [reference] = addReferences(
    [],
    "a",
    [draft({ text: ["a␇b", "second"] })],
    nextId,
  ).tray;

  // The draft holds the lines as the view showed them, already in visible form.
  test("shows the first line in visible form", () => {
    expect(firstLineOf(reference!)).toBe("a␇b");
  });

  test("shows none for a secret-looking file", () => {
    expect(firstLineOf({ ...reference!, isSecret: true })).toBeNull();
  });

  test("shows none for a reference without a line", () => {
    expect(firstLineOf({ ...reference!, text: [] })).toBeNull();
  });
});

describe("referenceSummary", () => {
  test("names the path and the lines of a file reference", () => {
    const [reference] = trayOfPaths("src/app.ts");
    expect(referenceSummary(reference!)).toBe("src/app.ts, lines 10 to 20");
  });

  test("names one line alone", () => {
    const [reference] = addReferences(
      [],
      "a",
      [draft({ first: 4, last: 4 })],
      nextId,
    ).tray;
    expect(referenceSummary(reference!)).toBe("src/app.ts, line 4");
  });

  test("adds the side and the source when it is not a file reference", () => {
    const [reference] = addReferences(
      [],
      "a",
      [draft({ side: "old", source: "against_base" })],
      nextId,
    ).tray;
    expect(referenceSummary(reference!)).toBe(
      "src/app.ts, lines 10 to 20, old side, against the base",
    );
  });
});

describe("texts", () => {
  test("the count of the bar reads singular and plural", () => {
    expect(trayCountText(1)).toBe("1 reference");
    expect(trayCountText(2)).toBe("2 references");
  });

  test("the announcement names the agent of the tab and the count", () => {
    expect(addedText(1, 1, "Ada")).toBe(
      "Reference added, 1 in the tray of Ada",
    );
    expect(addedText(2, 5, "Ada")).toBe(
      "References added, 5 in the tray of Ada",
    );
  });
});

describe("the trays of the window", () => {
  const ada = trayOfPaths("one.ts");

  test("the tray of A stays while the tray of B is read, and shows again with A", () => {
    const trays: Trays = withTray({}, "a", ada);
    expect(trayOf(trays, "b")).toEqual([]);
    expect(trayOf(trays, "a")).toBe(ada);
  });

  test("an empty tray leaves no entry", () => {
    expect(withTray({ a: ada }, "a", [])).toEqual({});
  });

  test("the trays of a deleted or archived agent go", () => {
    const trays: Trays = { a: ada, b: ada, c: ada };
    expect(Object.keys(keepTraysOfAgents(trays, ["a", "b"], ["b"]))).toEqual([
      "a",
    ]);
  });

  test("the same object comes back when no tray goes", () => {
    const trays: Trays = { a: ada };
    expect(keepTraysOfAgents(trays, ["a"], [])).toBe(trays);
  });
});
