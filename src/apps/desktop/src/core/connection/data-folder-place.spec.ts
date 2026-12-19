// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { defaultDataFolderFile } from "./data-folder-place";

const TAURI_CONFIG = join(
  import.meta.dir,
  "../../../src-tauri/tauri.conf.json",
);

/** The organization and application names in the app's bundle identifier. */
function bundleIdentifierNames(): {
  identifier: string;
  organization: string;
  application: string;
} {
  const { identifier } = JSON.parse(readFileSync(TAURI_CONFIG, "utf8")) as {
    identifier: string;
  };
  const [, organization, application] = identifier.split(".");
  return { identifier, organization, application };
}

describe("defaultDataFolderFile", () => {
  test("names the file in the default data folder of each platform", () => {
    expect(defaultDataFolderFile("server.log", "linux")).toBe(
      "~/.local/share/office-harness/server.log",
    );
    expect(defaultDataFolderFile("token", "mac")).toBe(
      "~/Library/Application Support/me.ahmetcetinkaya.office-harness/token",
    );
    expect(defaultDataFolderFile("server.log", "windows")).toBe(
      "%LOCALAPPDATA%\\ahmetcetinkaya\\office-harness\\data\\server.log",
    );
  });

  test("follows the bundle identifier, which names the data folder on macOS and Windows", () => {
    const { identifier, organization, application } = bundleIdentifierNames();

    expect(defaultDataFolderFile("token", "mac")).toBe(
      `~/Library/Application Support/${identifier}/token`,
    );
    expect(defaultDataFolderFile("token", "windows")).toBe(
      `%LOCALAPPDATA%\\${organization}\\${application}\\data\\token`,
    );
  });
});
