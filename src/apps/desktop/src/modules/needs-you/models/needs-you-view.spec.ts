// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { ConfirmationRow } from "./confirmation";
import type { NeedsYouRow } from "./needs-you";
import {
  changeOf,
  choiceIntoDraft,
  entryName,
  kindChoices,
  nextEntry,
  NO_FILTERS,
  projectChoices,
  projectGroups,
  viewEntries,
  viewKindOf,
} from "./needs-you-view";

const item = (agentId: string, changes: Partial<NeedsYouRow> = {}) => ({
  type: "item" as const,
  row: {
    agentId,
    agentName: agentId.toUpperCase(),
    projectName: "Pay",
    viewKind: "reports",
    reportId: "r1",
    event: "sent a report",
    wait: "waiting 1 min",
    document: null,
    reportLine: null,
    answer: { state: "none", stateText: null },
    ...changes,
  } as NeedsYouRow,
});

const request = (itemId: string, actionText = "asks to archive agent Bo") => ({
  type: "confirmation" as const,
  row: {
    itemId,
    askerId: "ceo",
    askerName: "Maya",
    actionText,
    wait: "waiting 2 min",
    document: null,
  } as ConfirmationRow,
});

const entriesOf = (...queue: Parameters<typeof viewEntries>[0]) =>
  viewEntries(queue, () => "Office");

describe("viewKindOf", () => {
  test("takes the first rule that holds", () => {
    const kindOf = (
      kind: Parameters<typeof viewKindOf>[0]["kind"],
      detail: string | null = null,
      reportKind: string | null = null,
    ) => viewKindOf({ kind, detail, reportKind });

    expect(kindOf("failed", null, "question")).toBe("problems");
    expect(kindOf("waiting_for_input", "turn_failed")).toBe("problems");
    expect(kindOf("permission_asked")).toBe("decisions");
    expect(kindOf("report", null, "blocked")).toBe("decisions");
    expect(kindOf("report", null, "done")).toBe("reports");
    expect(kindOf("bell")).toBe("reports");
  });
});

describe("projectGroups and filters", () => {
  const entries = entriesOf(
    item("a", { projectName: null }),
    item("b", { projectName: "Web", viewKind: "problems" }),
    item("c"),
    request("q1"),
    item("d", { viewKind: "problems" }),
  );

  test("orders the groups by name with no project last", () => {
    expect(
      projectGroups(entries, NO_FILTERS).map((group) => [
        group.name,
        group.entries.map((entry) => entry.key),
      ]),
    ).toEqual([
      ["Office", ["confirmation:q1"]],
      ["Pay", ["c", "d"]],
      ["Web", ["b"]],
      ["No project", ["a"]],
    ]);
  });

  test("counts each choice under the other filter", () => {
    const filters = { project: "Pay", kind: "problems" as const };

    expect(kindChoices(entries, filters).map((choice) => choice.count)).toEqual(
      [2, 1, 0, 1],
    );
    expect(
      projectChoices(entries, filters).map((choice) => [
        choice.name,
        choice.count,
      ]),
    ).toEqual([
      ["All", 2],
      ["Office", 0],
      ["Pay", 1],
      ["Web", 1],
      ["No project", 0],
    ]);
  });
});

describe("nextEntry", () => {
  const waiting = { state: "waits", stateText: "Answer waits" };
  const entries = entriesOf(
    item("a"),
    item("b"),
    item("c", { answer: waiting as NeedsYouRow["answer"] }),
  );

  test("takes the next below, else the first, that waits for no answer", () => {
    expect(nextEntry(entries, "a", entries)?.key).toBe("b");
    expect(nextEntry(entries, "b", entries)?.key).toBe("a");
    expect(nextEntry(entries.slice(2), "c", entries.slice(2))).toBeNull();
  });

  test("skips an item that left while the action ran", () => {
    const [a, b, c, d] = entriesOf(item("a"), item("b"), item("c"), item("d"));

    expect(nextEntry([a, b, c, d], "b", [a, d])?.key).toBe("d");
    expect(nextEntry([a, b, c], "b", [a])?.key).toBe("a");
  });
});

describe("changeOf", () => {
  const [held, ask] = entriesOf(item("a"), request("q1"));

  test("sees a replaced report, not another event", () => {
    expect(changeOf(held, entriesOf(item("a", { event: "bell" })))).toBeNull();
    expect(changeOf(held, entriesOf(item("a", { reportId: "r2" })))).toBe(
      "changed",
    );
    expect(changeOf(held, [])).toBe("gone");
  });

  test("sees a newer request for the same action and target", () => {
    expect(changeOf(ask, entriesOf(request("q2")))).toBe("changed");
    expect(changeOf(ask, entriesOf(request("q2", "asks to x")))).toBe("gone");
  });
});

describe("choiceIntoDraft", () => {
  const offered = new Set(["Yes", "No"]);

  test("replaces nothing or a pick and follows typed text", () => {
    expect(choiceIntoDraft("", "Yes", offered)).toBe("Yes");
    expect(choiceIntoDraft("No", "Yes", offered)).toBe("Yes");
    expect(choiceIntoDraft("but later", "Yes", offered)).toBe("but later Yes");
  });
});

describe("entryName", () => {
  test("says agent, project, kind, event, wait, and document", () => {
    const [entry] = entriesOf(
      item("a", { document: {} as NeedsYouRow["document"] }),
    );

    expect(entryName(entry)).toBe(
      "A, project Pay, Reports, sent a report, waiting 1 min, has a document",
    );
  });

  test("ends with the report that the item holds, also after the end of the turn", () => {
    const [entry] = entriesOf(
      item("a", {
        event: "finished its turn",
        reportLine: { kind: "done", text: "All tests pass" },
      }),
    );

    expect(entryName(entry)).toBe(
      "A, project Pay, Reports, finished its turn, waiting 1 min, done: All tests pass",
    );
  });
});
