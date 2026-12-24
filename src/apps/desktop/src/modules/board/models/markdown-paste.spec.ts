// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { judgePaste, type ClipboardSnapshot } from "./markdown-paste";

const clipboard = (parts: Partial<ClipboardSnapshot>): ClipboardSnapshot => ({
  fileCount: 0,
  isWithoutItsFiles: false,
  html: "",
  plain: "",
  ...parts,
});

describe("judgePaste", () => {
  test("a file or a picture never reaches the document", () => {
    expect(judgePaste(clipboard({ fileCount: 1 }))).toEqual({
      kind: "picture",
    });
    expect(
      judgePaste(clipboard({ fileCount: 1, html: "<img src=x>", plain: "a" })),
    ).toEqual({ kind: "picture" });
  });

  test("the address of a withheld file is not read as text", () => {
    expect(
      judgePaste(
        clipboard({ isWithoutItsFiles: true, html: "<a>file:///a/b.txt</a>" }),
      ),
    ).toEqual({ kind: "picture" });
  });

  test("a plain text goes to the markdown reader, whatever it holds", () => {
    expect(judgePaste(clipboard({ plain: "<img src=x onerror=y>" }))).toEqual({
      kind: "text",
      text: "<img src=x onerror=y>",
    });
  });

  test("an HTML clipboard is read through its plain flavour when it has one", () => {
    expect(
      judgePaste(clipboard({ html: "<p>rich</p>", plain: "plain <i>x</i>" })),
    ).toEqual({ kind: "text", text: "plain <i>x</i>" });
  });

  test("an HTML clipboard with no plain flavour is read as its own text", () => {
    expect(judgePaste(clipboard({ html: "<p>rich</p>" }))).toEqual({
      kind: "text",
      text: "<p>rich</p>",
    });
  });
});
