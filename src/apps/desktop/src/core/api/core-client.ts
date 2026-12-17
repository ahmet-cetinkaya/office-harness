// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ConnectionState } from "./generated/ConnectionState";

/** A message from the server, as the core forwards it. Its `type` names it. */
export type ServerEvent = { type: string } & Record<string, unknown>;

/** What an export did. A closed save dialog is `cancelled`, not a failure. */
export type ExportOutcome = "saved" | "cancelled";

/** What the core answers for a preview: the import to confirm and its preview. */
export type OfficeImportPreviewAnswer = { import_id: string; preview: unknown };

/**
 * The webview's only way to reach the office server. The Rust core owns the
 * socket and the token; this interface has no place for either.
 */
export interface CoreClient {
  /** Calls back with the current state, then with each change. */
  watchConnection(onState: (state: ConnectionState) => void): Promise<void>;
  watchEvents(onEvent: (event: ServerEvent) => void): Promise<void>;
  /**
   * Calls back with each binary terminal frame (contract: "Terminal data
   * frames"). The core forwards them for every attached agent.
   */
  watchTerminalFrames(onFrame: (frame: Uint8Array) => void): Promise<void>;
  sendRequest(kind: string, fields?: Record<string, unknown>): Promise<unknown>;
  /** Resolves once the new server answers; rejects when it does not. */
  startServer(): Promise<void>;
  /** Asks the server program to start at each login; safe to repeat. */
  registerLoginStart(): Promise<void>;
  /** Whether the server program is registered to start at login. */
  loginStartStatus(): Promise<boolean>;
  /** Skips the wait before the next connection attempt. */
  retryConnection(): Promise<void>;
  /**
   * Writes the text to a file that the user picks in the system save dialog.
   * The webview names no path (0009 D6).
   */
  exportTemplatesFile(contents: string): Promise<ExportOutcome>;
  /**
   * The text of a file that the user picks in the system open dialog, or null
   * when the user closes the dialog. The core refuses a file that is not a
   * regular file or is over 256 KiB (0009 D6).
   */
  importTemplatesFile(): Promise<string | null>;
  /**
   * Saves the prepared office export to a file that the user picks in the
   * system save dialog, owner-only. The webview names no path and never holds
   * the file text (0061 D11). Resolves to the name of the saved file, never
   * its folder, or null when the user closes the dialog.
   */
  exportOfficeFile(exportId: string): Promise<string | null>;
  /**
   * Sends a file that the user picks in the system open dialog to the server
   * and resolves to its upload id, or null when the user closes the dialog.
   * The core refuses a file that is not a regular file or is over 32 MiB.
   */
  importOfficeFile(): Promise<string | null>;
  /** The whole preview of an uploaded office file, joined from its pages. */
  previewOfficeImport(uploadId: string): Promise<OfficeImportPreviewAnswer>;
  /** Imports the previewed file and resolves to the whole result. */
  confirmOfficeImport(importId: string): Promise<unknown>;
}
