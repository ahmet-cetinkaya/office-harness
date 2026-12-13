// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  archiveActorText,
  archivedNoteText,
  archiveSetText,
} from "./archived-agent-text";

describe("archived agent text", () => {
  test("the person's own archive says the person", () => {
    expect(archiveActorText("user")).toBe("the person");
    expect(archiveActorText("office")).toBe("the office");
  });

  test("the note says when, by whom, and that everything is kept", () => {
    const note = archivedNoteText(Date.UTC(2026, 11, 12, 10), "user");
    expect(note).toStartWith("Archived 12 Dec 2026");
    expect(note).toEndWith(
      "by the person. Everything is kept. Restore to use it again.",
    );
  });

  test("the set text counts the agents of the archive", () => {
    expect(archiveSetText(1)).toBe("this agent alone");
    expect(archiveSetText(5)).toBe("5 agents archived together");
  });
});
