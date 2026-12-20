// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CardDetails } from "./board";
import { cardEditOf, draftOf, NO_LINK } from "./page-draft";

const details = (overrides: Partial<CardDetails> = {}): CardDetails => ({
  id: "c1",
  title: "Fix it",
  note: "Body.",
  status: "todo",
  projectId: "p1",
  assigneeId: "a1",
  changer: { kind: "person" },
  seq: 1,
  version: 1,
  revision: 1,
  createdAt: null,
  changedAt: null,
  commentCount: 0,
  attachmentCount: 0,
  excerpt: "",
  ...overrides,
});

describe("draftOf", () => {
  test("a link to a project or an agent that is gone shows as none", () => {
    expect(draftOf(details(), ["p1"], [])).toMatchObject({
      project: "p1",
      assignee: NO_LINK,
    });
  });
});

describe("cardEditOf", () => {
  const opening = draftOf(details(), ["p1"], ["a1"]);

  test("an untouched body sends no note, whatever else changed", () => {
    const draft = { ...opening, title: "Fix it for good" };
    expect(cardEditOf(opening, draft, false)).toEqual({
      title: "Fix it for good",
    });
  });

  test("a body that the person changed is sent", () => {
    const draft = { ...opening, note: "Longer." };
    expect(cardEditOf(opening, draft, true)).toEqual({ note: "Longer." });
  });

  test("a body that was typed and put back sends nothing", () => {
    expect(cardEditOf(opening, { ...opening }, true)).toEqual({});
  });

  test("a link that the person cleared is sent as null and one they set as its id", () => {
    const draft = { ...opening, project: NO_LINK, assignee: "a2" };
    expect(cardEditOf(opening, draft, false)).toEqual({
      projectId: null,
      assigneeId: "a2",
    });
  });
});
