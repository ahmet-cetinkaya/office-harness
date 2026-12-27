// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  alsoLinesOf,
  confirmationActionText,
  confirmationRowOf,
  confirmationStateText,
  decisionText,
  markText,
  mergeEntries,
  NEVER_APPROVED_TEXT,
  readConfirmations,
  type ConfirmationEntry,
  type ConfirmationRow,
} from "./confirmation";

const NOW = Date.UTC(2026, 0, 5, 12, 0, 0);

function wire(
  overrides: Record<string, unknown> = {},
): Record<string, unknown> {
  return {
    kind: "confirmation",
    item_id: "i1",
    asker_id: "a1",
    asker_name: "Ada",
    action: "archive_agent",
    target_kind: "agent",
    target_id: "t1",
    target_name: "Bo",
    expected_agent_ids: [],
    expected_temp_ids: [],
    expected_team_ids: [],
    expected_team_id: null,
    secret_name: null,
    current_command: null,
    new_command: null,
    current_folder: null,
    new_folder: null,
    shown_command: null,
    shown_folder: null,
    command_mark: "none",
    folder_mark: "none",
    mark_detail: null,
    state: "open",
    reason: null,
    created_at: NOW - 5_000,
    ...overrides,
  };
}

function entry(overrides: Record<string, unknown> = {}): ConfirmationEntry {
  return readConfirmations({ items: [wire(overrides)] })[0];
}

function row(itemId: string, createdAt: number): ConfirmationRow {
  return confirmationRowOf(
    entry({ item_id: itemId, created_at: createdAt }),
    new Map(),
    NOW,
  );
}

describe("confirmation entries", () => {
  test("only confirmation entries are read, in the server's order", () => {
    const answer = {
      items: [
        wire({ item_id: "x" }),
        { agent_id: "a", kind: "bell", first_event_at: 1 },
        wire({ item_id: "y" }),
        wire({ item_id: "z", state: "unknown" }),
      ],
    };
    expect(readConfirmations(answer).map((read) => read.itemId)).toEqual([
      "x",
      "y",
    ]);
    expect(readConfirmations(undefined)).toEqual([]);
  });

  test("an agent may have several, each with its own key", () => {
    const read = readConfirmations({
      items: [wire({ item_id: "x" }), wire({ item_id: "y" })],
    });
    expect(read.map((each) => each.askerId)).toEqual(["a1", "a1"]);
    expect(new Set(read.map((each) => each.itemId)).size).toBe(2);
  });
});

describe("confirmation texts", () => {
  test("the action reads as what the asker wants", () => {
    expect(confirmationActionText(entry())).toBe("asks to archive agent Bo");
    expect(confirmationActionText(entry({ action: "delete_team" }))).toBe(
      "asks to delete team Bo",
    );
    expect(confirmationActionText(entry({ action: "grant_secret" }))).toBe(
      "asks to grant a secret to agent Bo",
    );
    expect(confirmationActionText(entry({ action: "own_change" }))).toBe(
      "asks to change its own settings",
    );
  });

  test("the state reads as text, with the reason of a stale or refused item", () => {
    expect(confirmationStateText("open", null)).toBe("Waiting for you");
    expect(confirmationStateText("declined", null)).toBe("Declined");
    expect(confirmationStateText("stale", "a newer request replaced it")).toBe(
      "Stale: a newer request replaced it",
    );
  });

  test("the agents, temps, and teams an action also ends are named", () => {
    const names = new Map([
      ["g1", "Cy"],
      ["m1", "Temp Di"],
      ["tm1", "Web"],
    ]);
    const lines = alsoLinesOf(
      entry({
        expected_agent_ids: ["g1", "gone"],
        expected_temp_ids: ["m1"],
        expected_team_ids: ["tm1"],
      }),
      names,
    );
    expect(lines).toEqual([
      "Also archives agents: Cy, an agent that is gone",
      "Also archives temps: Temp Di",
      "Also archives teams: Web",
    ]);
  });

  test("a restore names the team that comes back", () => {
    const lines = alsoLinesOf(
      entry({ action: "restore_agent", expected_team_id: "tm1" }),
      new Map([["tm1", "Web"]]),
    );
    expect(lines).toEqual(["Also restores team: Web"]);
  });

  test("a delete names the memory entries that go with it (0100/FR-007)", () => {
    const linesOf = (count: number) =>
      alsoLinesOf(
        entry({ action: "delete_team", expected_memory_entries: count }),
        new Map(),
      );
    expect(linesOf(12)).toEqual(["12 memory entries are deleted with it"]);
    expect(linesOf(0)).toEqual(["No memory entries"]);
  });
});

describe("grant marks", () => {
  const changedAt = Date.UTC(2026, 0, 5, 9, 30, 0);

  test("a change by an agent names the agent and the time", () => {
    const text = markText("changed_by_agent", `Eve at ${changedAt}`, NOW);
    expect(text?.startsWith("changed by an agent: Eve, ")).toBe(true);
  });

  test("an agent-made value that no one approved says so", () => {
    expect(markText("never_approved", null, NOW)).toBe(NEVER_APPROVED_TEXT);
    expect(NEVER_APPROVED_TEXT).toBe("set by an agent, never approved");
  });

  test("a value the person approved has no mark", () => {
    expect(markText("none", null, NOW)).toBeNull();
  });

  test("a detail that does not parse is shown as sent", () => {
    expect(markText("changed_by_agent", "Eve", NOW)).toBe(
      "changed by an agent: Eve",
    );
    expect(markText("changed_by_agent", null, NOW)).toBe("changed by an agent");
  });

  test("a grant row shows each value with its own mark", () => {
    const shown = confirmationRowOf(
      entry({
        action: "grant_secret",
        secret_name: "token",
        shown_command: "tool",
        shown_folder: "/work",
        command_mark: "never_approved",
        folder_mark: "none",
      }),
      new Map(),
      NOW,
    );
    expect(shown.secretText).toBe("Secret: token");
    expect(shown.grantValues).toEqual([
      { label: "Command", value: "tool", mark: NEVER_APPROVED_TEXT },
      { label: "Working folder", value: "/work", mark: null },
    ]);
  });
});

describe("own change rows", () => {
  test("only a changed field shows, with its current and new value", () => {
    const shown = confirmationRowOf(
      entry({
        action: "own_change",
        current_command: "old",
        new_command: "new",
      }),
      new Map(),
      NOW,
    );
    expect(shown.changes).toEqual([
      { field: "command", current: "old", next: "new" },
    ]);
  });

  test("an empty folder reads as the project folder", () => {
    const shown = confirmationRowOf(
      entry({ action: "own_change", current_folder: "/a", new_folder: "" }),
      new Map(),
      NOW,
    );
    expect(shown.changes[0].next).toBe("the project folder");
  });
});

describe("confirmation rows", () => {
  test("an open row offers a decision; a decided row does not", () => {
    expect(row("i1", NOW).isOpen).toBe(true);
    const done = confirmationRowOf(
      entry({ state: "accepted" }),
      new Map(),
      NOW,
    );
    expect(done.isOpen).toBe(false);
    expect(done.stateText).toBe("Accepted");
  });

  test("the accessible name holds the asker, action, state, and wait", () => {
    const shown = confirmationRowOf(entry(), new Map(), NOW);
    expect(shown.label).toBe(
      "Ada, asks to archive agent Bo, Waiting for you, waiting 5 s",
    );
  });
});

describe("order by wait time", () => {
  function item(agentId: string, group: string, waitStart: number) {
    return { agentId, group, waitStart };
  }

  test("a confirmation goes before the first agent row that began to wait later", () => {
    const merged = mergeEntries(
      [item("early", "waiting", 100), item("late", "waiting", 300)],
      [row("c", 200)],
    );
    expect(
      merged.map((each) =>
        each.type === "item" ? each.row.agentId : each.row.itemId,
      ),
    ).toEqual(["early", "c", "late"]);
  });

  test("failed agents stay first and exited agents last", () => {
    const merged = mergeEntries(
      [
        item("failed", "failed", 900),
        item("waiting", "waiting", 100),
        item("exited", "exited", 50),
      ],
      [row("c", 500)],
    );
    expect(
      merged.map((each) =>
        each.type === "item" ? each.row.agentId : each.row.itemId,
      ),
    ).toEqual(["failed", "waiting", "c", "exited"]);
  });

  test("several confirmations keep their wait order", () => {
    const merged = mergeEntries([], [row("c1", 100), row("c2", 200)]);
    expect(merged.map((each) => each.row.itemId)).toEqual(["c1", "c2"]);
  });
});

describe("the outcome of a decision", () => {
  const decided = confirmationRowOf(entry(), new Map(), NOW);

  test("a refused decision names the asker, the action, and the reason", () => {
    expect(
      decisionText(decided, { state: "refused", reason: "the agent is held" }),
    ).toBe("Ada asks to archive agent Bo: Refused: the agent is held");
  });

  test("a stale decision says it is stale with its reason", () => {
    expect(
      decisionText(decided, { state: "stale", reason: "Cy left the team" }),
    ).toBe("Ada asks to archive agent Bo: Stale: Cy left the team");
  });

  test("an accepted decision has no reason", () => {
    expect(decisionText(decided, { state: "accepted", reason: null })).toBe(
      "Ada asks to archive agent Bo: Accepted",
    );
  });
});
