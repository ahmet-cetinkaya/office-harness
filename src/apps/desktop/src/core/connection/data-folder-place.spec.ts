// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { defaultPrivateFile } from "./data-folder-place";

const TAURI_CONFIG = join(
  import.meta.dir,
  "../../../src-tauri/tauri.conf.json",
);

const APP_IDENTITIES = join(
  import.meta.dir,
  "../../../../../shared/wire/src/app_identity.rs",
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

describe("defaultPrivateFile", () => {
  test("names the file in the private folder of each platform", () => {
    expect(defaultPrivateFile("server.log", "linux")).toBe(
      "~/.local/share/office-harness/private/server.log",
    );
    expect(defaultPrivateFile("token", "mac")).toBe(
      "~/Library/Application Support/me.ahmetcetinkaya.office-harness/private/token",
    );
    expect(defaultPrivateFile("server.log", "windows")).toBe(
      "%LOCALAPPDATA%\\ahmetcetinkaya\\office-harness\\data\\private\\server.log",
    );
  });

  test("names the folder of a development build, which is not that of the installed app", () => {
    const identities = readFileSync(APP_IDENTITIES, "utf8");
    const development = /DEVELOPMENT_IDENTITY[^}]*application: "([^"]+)"/.exec(
      identities,
    )?.[1];

    expect(development).toBeDefined();
    expect(defaultPrivateFile("server.log", "linux", true)).toBe(
      `~/.local/share/${development}/private/server.log`,
    );
  });

  test("follows the bundle identifier, which names the data folder on macOS and Windows", () => {
    const { identifier, organization, application } = bundleIdentifierNames();

    expect(defaultPrivateFile("token", "mac")).toBe(
      `~/Library/Application Support/${identifier}/private/token`,
    );
    expect(defaultPrivateFile("token", "windows")).toBe(
      `%LOCALAPPDATA%\\${organization}\\${application}\\data\\private\\token`,
    );
  });
});
