// SPDX-License-Identifier: AGPL-3.0-or-later

/** The phase of the office read, as the office store reports it. */
export type OfficePhase = "loading" | "ready" | "failed";

export type ServerTone = "ok" | "pending" | "bad";

export interface ServerStatus {
  text: string;
  tone: ServerTone;
}

/**
 * The status bar's server state. The window shows only while the connection
 * is up, so what varies is whether the server answered the office read
 * (0031/FR-006).
 */
export function serverStatusOf(phase: OfficePhase): ServerStatus {
  switch (phase) {
    case "ready":
      return { text: "Server running", tone: "ok" };
    case "loading":
      return { text: "Reading the office", tone: "pending" };
    case "failed":
      return { text: "Server did not answer", tone: "bad" };
  }
}
