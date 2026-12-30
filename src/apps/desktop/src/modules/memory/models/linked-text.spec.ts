// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import LINK_CASES from "../../../../../../modules/memory/domain/src/link_cases.json";
import { partsOf, targetsOf } from "./linked-text";
import type { EntryLink, LinkedEntry } from "./memory-entry";

const PORT: LinkedEntry = {
  entry_id: "entry-port",
  title: "Port of the test server",
  scope: { kind: "project", id: "site" },
};
const link = (fields: Partial<EntryLink>): EntryLink => ({
  written: "port",
  is_self: false,
  target: PORT,
  ...fields,
});

describe("partsOf", () => {
  test("splits a text at its links", () => {
    expect(partsOf("See [[port]] first.", [link({})])).toEqual([
      { kind: "plain", text: "See " },
      { kind: "link", text: "port", target: PORT },
      { kind: "plain", text: " first." },
    ]);
  });

  test("marks a link without a target, and not one to the entry itself", () => {
    const links = [
      link({ written: "old", target: null }),
      link({ written: "me", is_self: true }),
    ];
    expect(partsOf("[[old]][[me]]", links)).toEqual([
      { kind: "dead", text: "old" },
      { kind: "plain", text: "me" },
    ]);
  });

  test("keeps brackets that the office does not call a link", () => {
    const text = "[[Port]] [[[port]] and [[";
    expect(partsOf(text, [link({})])).toEqual([
      { kind: "plain", text: "[[Port]] [" },
      { kind: "link", text: "port", target: PORT },
      { kind: "plain", text: " and [[" },
    ]);
  });
});

test("finds every link of the cases that the office is tested with", () => {
  for (const { text, written } of LINK_CASES) {
    const links = written.map((words) => link({ written: words }));
    const parts = partsOf(text, links);
    const found = parts.filter(({ kind }) => kind === "link");
    expect([...new Set(found.map((part) => part.text))]).toEqual(written);
    const whole = parts.map((part) =>
      part.kind === "link" ? `[[${part.text}]]` : part.text,
    );
    expect(whole.join("")).toBe(text);
  }
});

test("targetsOf names each entry once", () => {
  const links = [
    link({}),
    link({ written: "Port" }),
    link({ written: "x", target: null }),
    link({ written: "me", is_self: true }),
  ];
  expect(targetsOf(links)).toEqual([PORT]);
});
