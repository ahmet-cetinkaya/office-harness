// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readChoices, readDocument, readDocumentPart } from "./item-document";
import { readConfirmations } from "./confirmation";
import { readItems } from "./needs-you";

const wireDocument = {
  id: "d1",
  name: "plan.md",
  format: "markdown" as const,
  size: 12,
  copied_at: 3_000,
};
function reportItem(report: Record<string, unknown>) {
  return {
    items: [
      {
        agent_id: "a1",
        kind: "report",
        first_event_at: 1,
        report: { id: "r1", kind: "question", text: "Keep?", at: 2, ...report },
      },
    ],
  };
}

function confirmationList(extra: Record<string, unknown>) {
  return {
    items: [
      {
        kind: "confirmation",
        item_id: "c1",
        asker_id: "a1",
        action: "archive_agent",
        state: "open",
        created_at: 1,
        ...extra,
      },
    ],
  };
}

describe("documents and choices of an item", () => {
  test("a report carries its choices and its document", () => {
    const [item] = readItems(
      reportItem({ choices: ["Keep", "Remove"], document: wireDocument }),
    );

    expect(item.report?.choices).toEqual(["Keep", "Remove"]);
    expect(item.report?.document).toEqual(wireDocument);
  });

  test("a server that sends neither gives no choice and no document", () => {
    const [item] = readItems(reportItem({}));
    const [entry] = readConfirmations(confirmationList({}));

    expect(item.report?.choices).toEqual([]);
    expect(item.report?.document).toBeNull();
    expect(entry.document).toBeNull();
  });

  test("a confirmation entry carries its document", () => {
    const [entry] = readConfirmations(
      confirmationList({ document: wireDocument }),
    );

    expect(entry.document).toEqual(wireDocument);
  });

  test("a document with a missing or unknown field is no document", () => {
    expect(readDocument({ ...wireDocument, format: "pdf" })).toBeNull();
    expect(readDocument({ ...wireDocument, size: "12" })).toBeNull();
    expect(readDocument(null)).toBeNull();
    expect(readChoices("Keep")).toEqual([]);
  });

  test("a part needs its data, end, size, and fingerprint", () => {
    const part = { data: "YQ==", end: true, size: 1, fingerprint: "f" };

    expect(readDocumentPart(part)).toEqual(part);
    expect(readDocumentPart({ ...part, fingerprint: undefined })).toBeNull();
  });
});
