// SPDX-License-Identifier: AGPL-3.0-or-later

import { isMacPlatform } from "../shortcuts/shortcut-store";

/** The data folder that the server uses when no `--data-folder` is given, as the operations guide lists it. */
const DEFAULT_DATA_FOLDER = {
  linux: (application: string) => `~/.local/share/${application}`,
  mac: (application: string) =>
    `~/Library/Application Support/me.ahmetcetinkaya.${application}`,
  windows: (application: string) =>
    `%LOCALAPPDATA%\\ahmetcetinkaya\\${application}\\data`,
} as const;

/** The `application` of both identities in `src/shared/wire/src/app_identity.rs`. */
const RELEASE_APPLICATION = "office-harness";
const DEVELOPMENT_APPLICATION = "office-harness-dev";

/** Tauri sets this variable while it builds the webview of a build without `--release`. */
export const isDevelopmentBuild = import.meta.env?.TAURI_ENV_DEBUG === "true";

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
  isDevelopment: boolean = isDevelopmentBuild,
): string {
  const application = isDevelopment
    ? DEVELOPMENT_APPLICATION
    : RELEASE_APPLICATION;
  const separator = platform === "windows" ? "\\" : "/";
  return [
    DEFAULT_DATA_FOLDER[platform](application),
    PRIVATE_FOLDER,
    fileName,
  ].join(separator);
}
