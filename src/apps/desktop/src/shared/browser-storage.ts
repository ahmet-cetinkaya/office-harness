// SPDX-License-Identifier: AGPL-3.0-or-later

/** The storage of the webview, or null where reading it throws. */
export function browserStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}
