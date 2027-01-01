// SPDX-License-Identifier: AGPL-3.0-or-later

import { isMacPlatform } from "../shortcuts/shortcut-store";

/** The data folder that the server uses when no `--data-folder` is given, as the operations guide lists it. */
const DEFAULT_DATA_FOLDER = {
  linux: "~/.local/share/office-harness",
  mac: "~/Library/Application Support/me.ahmetcetinkaya.office-harness",
  windows: "%LOCALAPPDATA%\\ahmetcetinkaya\\office-harness\\data",
} as const;

/** The folder of the data folder that holds the server log and the token (0080/FR-001). */
const PRIVATE_FOLDER = "private";

const WINDOWS_PLATFORM = /win/i;

export type DataFolderPlatform = keyof typeof DEFAULT_DATA_FOLDER;

/** The platform of this window, for the place of the data folder. */
export function dataFolderPlatform(): DataFolderPlatform {
  if (isMacPlatform()) return "mac";
  const platformText =
    typeof navigator === "undefined"
      ? ""
      : navigator.platform || navigator.userAgent;
  return WINDOWS_PLATFORM.test(platformText) ? "windows" : "linux";
}

/** The default place of a private file of the server (0085/FR-004, FR-005). */
export function defaultPrivateFile(
  fileName: string,
  platform: DataFolderPlatform = dataFolderPlatform(),
): string {
  const separator = platform === "windows" ? "\\" : "/";
  return [DEFAULT_DATA_FOLDER[platform], PRIVATE_FOLDER, fileName].join(
    separator,
  );
}
