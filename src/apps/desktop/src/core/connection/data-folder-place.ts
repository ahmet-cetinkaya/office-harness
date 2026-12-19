// SPDX-License-Identifier: AGPL-3.0-or-later

import { isMacPlatform } from "../shortcuts/shortcut-store";

/** The data folder that the server uses when no `--data-folder` is given, as the operations guide lists it. */
const DEFAULT_DATA_FOLDER = {
  linux: "~/.local/share/office-harness",
  mac: "~/Library/Application Support/dev.office-harness.office-harness",
  windows: "%LOCALAPPDATA%\\office-harness\\office-harness\\data",
} as const;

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

/** The default place of a file in the data folder (0085/FR-004, FR-005). */
export function defaultDataFolderFile(
  fileName: string,
  platform: DataFolderPlatform = dataFolderPlatform(),
): string {
  const separator = platform === "windows" ? "\\" : "/";
  return `${DEFAULT_DATA_FOLDER[platform]}${separator}${fileName}`;
}
