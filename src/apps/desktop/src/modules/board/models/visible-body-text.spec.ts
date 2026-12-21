// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { hiddenCharacters, visibleBodyText } from "./visible-body-text";

describe("visibleBodyText", () => {
  test("each zero-width character gets a visible sign", () => {
    expect(visibleBodyText("a\u200bb\u200cc\u200dd\u2060e\ufeff")).toBe(
      "a\\u200Bb\\u200Cc\\u200Dd\\u2060e\\uFEFF",
    );
  });

  test("each bidirectional format character gets a visible sign", () => {
    expect(visibleBodyText("a\u202eb\u202ac\u2066d\u200fe\u061c")).toBe(
      "a\\u202Eb\\u202Ac\\u2066d\\u200Fe\\u061C",
    );
  });

  test("every bidirectional format character gets a sign", () => {
    expect(
      visibleBodyText("a\u{202b}b\u{202c}c\u{202d}d\u{2067}e\u{2068}f"),
    ).toBe("a\\u202Bb\\u202Cc\\u202Dd\\u2067e\\u2068f");
  });

  test("a tag character gets a sign with its whole code point", () => {
    expect(visibleBodyText("a\u{e0041}b")).toBe("a\\u{E0041}b");
  });

  test("a soft hyphen and an invisible operator get a sign", () => {
    expect(visibleBodyText("a\u{ad}b\u{2062}c\u{180e}d\u{34f}e")).toBe(
      "a\\u00ADb\\u2062c\\u180Ed\\u034Fe",
    );
  });

  test("an emoji variation selector stays", () => {
    expect(visibleBodyText("\u{2764}\u{fe0f}")).toBe("\u{2764}\u{fe0f}");
  });

  test("a control character shows as its picture", () => {
    expect(visibleBodyText("a\u0000b\u001bc")).toBe("a\u2400b\u241bc");
  });

  test("line feed and tab stay as they are", () => {
    expect(visibleBodyText("a\n\tb\n")).toBe("a\n\tb\n");
  });

  test("a plain text does not change", () => {
    expect(visibleBodyText("Plain text, 100% fine.")).toBe(
      "Plain text, 100% fine.",
    );
  });
});

describe("hiddenCharacters", () => {
  test("each signed character comes with its place and its sign", () => {
    expect(hiddenCharacters("a\u200Bb\u202Ec")).toEqual([
      { offset: 1, length: 1, sign: "\\u200B" },
      { offset: 3, length: 1, sign: "\\u202E" },
    ]);
  });

  test("a character beyond the basic plane counts two units", () => {
    expect(hiddenCharacters("\u{1f600}\u{e0041}")).toEqual([
      { offset: 2, length: 2, sign: "\\u{E0041}" },
    ]);
  });

  test("a line feed, a tab, and plain text have no sign", () => {
    expect(hiddenCharacters("a\tb\nc")).toEqual([]);
  });
});
