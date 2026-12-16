// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { nextFocusKey, typeaheadKey } from "./tree-focus";

function rows(...names: string[]) {
  return names.map((name) => ({ key: name.toLowerCase(), name }));
}

describe("tree typeahead (FR-008)", () => {
  const shown = rows("Api", "Alpha", "web", "Ana", "beta");

  test("moves to the next row whose name starts with the typed text, ignoring case", () => {
    expect(typeaheadKey(shown, "api", "a")).toBe("alpha");
    expect(typeaheadKey(shown, "alpha", "A")).toBe("ana");
    expect(typeaheadKey(shown, "web", "B")).toBe("beta");
  });

  test("wraps round to the first rows", () => {
    expect(typeaheadKey(shown, "ana", "a")).toBe("api");
  });

  test("keeps a focused row that still matches longer text", () => {
    expect(typeaheadKey(shown, "alpha", "al")).toBe("alpha");
    expect(typeaheadKey(shown, "api", "an")).toBe("ana");
  });

  test("finds nothing for text that no row starts with, or for no text", () => {
    expect(typeaheadKey(shown, "api", "z")).toBeNull();
    expect(typeaheadKey(shown, "api", "")).toBeNull();
  });

  test("searches from the top while no row has focus", () => {
    expect(typeaheadKey(shown, null, "w")).toBe("web");
  });
});

describe("tree focus after a row leaves (FR-008)", () => {
  const before = rows("Project", "Team", "Lead", "Member", "Other");

  test("keeps focus on a row that stays, also at a new place", () => {
    const after = rows("Project", "Member", "Team", "Lead", "Other");

    expect(nextFocusKey(before, after, "member")).toBe("member");
  });

  test("moves to the next shown row", () => {
    expect(nextFocusKey(before, rows("Project", "Team", "Other"), "lead")).toBe(
      "other",
    );
  });

  test("moves to the previous shown row when no row follows", () => {
    expect(nextFocusKey(before, rows("Project", "Team"), "other")).toBe("team");
  });

  test("moves to the parent row when it is the only row left above", () => {
    expect(nextFocusKey(before, rows("Project"), "member")).toBe("project");
  });

  test("moves to the heading when no row is left", () => {
    expect(nextFocusKey(before, [], "team")).toBeNull();
  });
});

describe("tree focus after an archive (0044, FR-008)", () => {
  test("goes to the next row when the archived row leaves the tree", () => {
    const before = rows("Team", "Lead", "Member", "Other");
    const after = rows("Team", "Lead", "Other");

    expect(nextFocusKey(before, after, "member")).toBe("other");
  });

  test("goes to the previous row when no row follows", () => {
    const before = rows("Team", "Lead", "Member");

    expect(nextFocusKey(before, rows("Team", "Lead"), "member")).toBe("lead");
  });

  test("an archived row under an open Archived group has its own key, so focus does not follow the agent into the group", () => {
    const before = [
      { key: "agent:ada", name: "Ada" },
      { key: "agent:bo", name: "Bo" },
    ];
    const after = [
      { key: "agent:bo", name: "Bo" },
      { key: "archived-group", name: "Archived" },
      { key: "archived-agent:ada", name: "Ada" },
    ];

    expect(nextFocusKey(before, after, "agent:ada")).toBe("agent:bo");
  });
});
