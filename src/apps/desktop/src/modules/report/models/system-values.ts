// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * What the app read for the System lines of an issue (0072/FR-005). A null
 * value means the app could not read it ("unknown" in the issue).
 */
export interface SystemValues {
  appVersion: string | null;
  /** The name and version of the system; the distribution on Linux, never the kernel release. */
  operatingSystem: string | null;
  architecture: string | null;
  /** The renderer text of the 3D drawing system; null when it could not be read. */
  graphicsRenderer: string | null;
  /** False when the computer or the app gives no 3D drawing ("not available"). */
  graphicsAvailable: boolean;
  /** "Wayland" or "X11" on Linux; "not available" on every other system; null when unknown. */
  displayServer: string | null;
  /** The kinds of the agents, once each, with "other" for the general kind; null while the app is not connected. */
  agentKinds: string[] | null;
}

/** The values that the issue text must never hold; used only to replace them. */
export interface Redactions {
  computerName: string;
  accountName: string;
  homeFolder: string;
}

/** What `readSystem` returns; tests replace the reader (0072/A17). */
export interface SystemReading {
  values: SystemValues;
  redactions: Redactions;
}
