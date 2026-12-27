// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { isWithoutItsFiles, needsTakingOnLinux } from "./file-transfer";

const transfer = (
  types: string[],
  { addressList = "", fileCount = 0 } = {},
) => ({
  types,
  files: { length: fileCount },
  getData: (type: string) => (type === "text/uri-list" ? addressList : ""),
});

describe("isWithoutItsFiles", () => {
  test("an address list that is named and empty stands for withheld files", () => {
    // A drop, then a paste, as the web view of Linux sends them.
    expect(isWithoutItsFiles(transfer(["text/uri-list", "text/html"]))).toBe(
      true,
    );
    expect(isWithoutItsFiles(transfer(["text/uri-list"]))).toBe(true);
  });

  test("files that came are not missing", () => {
    expect(
      isWithoutItsFiles(transfer(["Files", "text/uri-list"], { fileCount: 1 })),
    ).toBe(false);
  });

  test("a web link and a picture of the page hold their address", () => {
    const types = ["text/plain", "text/html", "text/uri-list"];
    for (const addressList of [
      "https://example.org/page\r\n",
      "data:image/png;base64,AAAA",
    ]) {
      expect(isWithoutItsFiles(transfer(types, { addressList }))).toBe(false);
    }
  });

  test("a text and an empty transfer name no address list", () => {
    expect(isWithoutItsFiles(transfer(["text/plain"]))).toBe(false);
    expect(isWithoutItsFiles(transfer([]))).toBe(false);
    expect(isWithoutItsFiles(null)).toBe(false);
  });
});

describe("needsTakingOnLinux", () => {
  const over = (isWritable: boolean, types: string[]) =>
    needsTakingOnLinux({
      dataTransfer: transfer(types) as unknown as DataTransfer,
      target: { matches: () => isWritable } as unknown as EventTarget,
    });

  test("the page takes an address list, but not over a field that takes it", () => {
    expect(over(false, ["text/uri-list"])).toBe(true);
    expect(over(true, ["text/uri-list"])).toBe(false);
  });

  test("a drag of plain text is never taken", () => {
    expect(over(false, ["text/plain"])).toBe(false);
  });
});
