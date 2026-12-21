// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { isTextReadable, textViewOf, tooLargeView } from "./attachment-text";

const bytesOf = (text: string) => new TextEncoder().encode(text);

describe("text attachment view", () => {
  test("shows the lines as plain text and keeps markup as it is", () => {
    expect(textViewOf(bytesOf("# Title\n<b>x</b>\r\n\tcode\n"))).toEqual({
      kind: "lines",
      text: "# Title\n<b>x</b>\n\tcode",
    });
  });

  test("shows a control and a bidirectional character as a sign", () => {
    const view = textViewOf(bytesOf("a\u001bb‮c"));
    expect(view.kind).toBe("lines");
    expect(view.text).not.toContain("\u001b");
    expect(view.text).not.toContain("‮");
  });

  test("an empty file and a binary file are told, not shown", () => {
    expect(textViewOf(new Uint8Array())).toMatchObject({ kind: "notice" });
    expect(textViewOf(Uint8Array.from([65, 0, 66]))).toEqual({
      kind: "notice",
      text: "Binary file, not shown",
    });
  });

  test("a file over 512 KiB is not read and the notice names the size", () => {
    expect(isTextReadable(524_288)).toBe(true);
    expect(isTextReadable(524_289)).toBe(false);
    expect(tooLargeView("big.log", 600_000).text).toContain("600,000 bytes");
  });
});
