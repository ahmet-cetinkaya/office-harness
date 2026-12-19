// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { defaultDataFolderFile } from "./data-folder-place";

describe("defaultDataFolderFile", () => {
  test("names the file in the default data folder of each platform", () => {
    expect(defaultDataFolderFile("server.log", "linux")).toBe(
      "~/.local/share/office-harness/server.log",
    );
    expect(defaultDataFolderFile("token", "mac")).toBe(
      "~/Library/Application Support/dev.office-harness.office-harness/token",
    );
    expect(defaultDataFolderFile("server.log", "windows")).toBe(
      "%LOCALAPPDATA%\\office-harness\\office-harness\\data\\server.log",
    );
  });
});
