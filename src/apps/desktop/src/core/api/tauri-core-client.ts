// SPDX-License-Identifier: AGPL-3.0-or-later

import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type { CoreClient, ServerEvent } from "./core-client";
import { toCoreRequestError } from "./core-request-error";
import type { ConnectionState } from "./generated/ConnectionState";

async function call<Result>(
  command: string,
  arguments_: InvokeArgs = {},
): Promise<Result> {
  try {
    return await invoke<Result>(command, arguments_);
  } catch (rejection) {
    throw toCoreRequestError(rejection);
  }
}

/**
 * One `watch_events` channel for every listener (0008 D8): separate channels
 * have no order between them, and the Needs you rule needs the notification
 * event to reach its listener before the needs_you event. The channel opens
 * on the first call and each event goes to the listeners in arrival order.
 */
function createEventFanOut() {
  const listeners = new Set<(event: ServerEvent) => void>();
  let opening: Promise<void> | null = null;

  function open(): Promise<void> {
    return call("watch_events", {
      onEvent: new Channel<ServerEvent>((event) => {
        for (const listener of listeners) listener(event);
      }),
    });
  }

  return (onEvent: (event: ServerEvent) => void): Promise<void> => {
    listeners.add(onEvent);
    opening ??= open();
    // A failed open is retried by the next call, and its listener leaves.
    return opening.catch((failure) => {
      listeners.delete(onEvent);
      opening = null;
      throw failure;
    });
  };
}

export function createTauriCoreClient(): CoreClient {
  return {
    watchConnection: (onState) =>
      call("watch_connection", {
        onState: new Channel<ConnectionState>(onState),
      }),
    watchEvents: createEventFanOut(),
    watchTerminalFrames: (onFrame) =>
      call("watch_terminal_frames", {
        onFrame: new Channel<ArrayBuffer | number[]>((frame) =>
          onFrame(new Uint8Array(frame)),
        ),
      }),
    sendRequest: (kind, fields) => call("send_request", { kind, fields }),
    startServer: () => call("start_server"),
    registerLoginStart: () => call("register_login_start"),
    loginStartStatus: () => call("login_start_status"),
    retryConnection: () => call("retry_connection"),
    exportTemplatesFile: (contents) =>
      call("export_templates_file", { contents }),
    importTemplatesFile: () => call("import_templates_file"),
    exportOfficeFile: (exportId) => call("export_office_file", { exportId }),
    importOfficeFile: () => call("import_office_file"),
    previewOfficeImport: (uploadId) =>
      call("preview_office_import", { uploadId }),
    confirmOfficeImport: (importId) =>
      call("confirm_office_import", { importId }),
  };
}

/**
 * The folder that the person picks in the system's own folder dialog, or null
 * when the dialog is closed (0041). The webview never reads the disk itself.
 */
export function pickFolder(): Promise<string | null> {
  return call("pick_folder");
}

/** Where an export of a memory is, and how many files it has. */
export interface WrittenMemory {
  folder: string;
  file_count: number;
}

/**
 * Writes the active entries of one memory as files into a new folder, in the
 * one that the person picks in the system's own dialog (0101/FR-005). Null
 * when the dialog is closed. The webview never holds the files.
 */
export function exportMemoryFolder(scope: {
  kind: string;
  id: string;
}): Promise<WrittenMemory | null> {
  return call("export_memory_folder", { scope });
}

/** The name of the machine that runs the office, for the status bar. */
export function readMachineName(): Promise<string> {
  return call("machine_name");
}

/**
 * What the core reads about the computer for the Report window (0072/D4). A
 * null value is one that could not be read. The name, the account, and the
 * home folder are only for removal and never go into an issue.
 */
export interface SystemInfo {
  operatingSystem: string | null;
  architecture: string;
  displayServer: string | null;
  computerName: string;
  accountName: string | null;
  homeFolder: string | null;
}

export function readSystemInfo(): Promise<SystemInfo> {
  return call("system_info");
}

/**
 * Opens a folder in the code editor of the `code_editor` setting (0043). The
 * core reads the program from the office, so the webview never names it.
 */
export function openInEditor(folder: string): Promise<void> {
  return call("open_in_editor", { folder });
}

/**
 * Shows the count in the window title (0008 D7). A failed call is dropped:
 * the count also shows as text in the panel, and some desktops show no title.
 */
export async function setWindowTitleCount(count: number): Promise<void> {
  try {
    await call("set_window_title", { count });
  } catch {
    // The count stays visible as text beside Needs you.
  }
}

/**
 * Shows an icon PNG in the running icons (0071/FR-002). A refusal is
 * dropped: where the system keeps its icon, the person sees no error and
 * the accent still changes (0071/FR-009).
 */
export async function setAppIcon(png: Uint8Array): Promise<void> {
  try {
    await invoke("set_app_icon", png);
  } catch {
    // The system keeps the icon it shows.
  }
}

/** The version of the running app, as the build set it (0042/FR-002). */
export async function readAppVersion(): Promise<string> {
  try {
    return await getVersion();
  } catch (rejection) {
    throw toCoreRequestError(rejection);
  }
}

/**
 * Shows a system notification on Linux. A click on it brings the window to the
 * front and reports the agent (0111/FR-001).
 */
export function showClickNotification(
  agentId: string | null,
  title: string,
  body: string,
): Promise<void> {
  return call("show_click_notification", { agentId, title, body });
}

/** Calls back with the agent of each clicked notification on Linux. */
export function watchNotificationClicks(
  onClick: (agentId: string) => void,
): Promise<void> {
  return call("watch_notification_clicks", {
    onClick: new Channel<string>(onClick),
  });
}

/** The files of a drop, by their names, in the order of the drop. */
export interface DroppedFileNames {
  readonly drop_number: number;
  readonly names: readonly string[];
}

/** Names the files of the last drop on the window. Only Linux has it, where the
 * web view gives the page no dropped file (0090/FR-010). */
export function namesOfDroppedFiles(): Promise<DroppedFileNames> {
  return call("dropped_files");
}

/** Reads one file of that drop. Each file can be read once. */
export function readDroppedFile(
  dropNumber: number,
  place: number,
): Promise<ArrayBuffer> {
  return call("read_dropped_file", { dropNumber, place });
}

/**
 * Opens a page of the repository in the system browser. The core refuses any
 * other address (0042/FR-011).
 */
export function openRepositoryLink(url: string): Promise<void> {
  return call("open_repository_link", { url });
}

/**
 * Opens a web or mail address of a card body or comment in the system browser
 * or mail program. The core refuses any other address (0090/FR-005).
 */
export function openBodyLink(address: string): Promise<void> {
  return call("open_body_link", { address });
}

/**
 * Opens a PDF with the system program for its type. The core checks the first
 * bytes again, writes them to a private temporary folder, and opens that copy
 * (0090/D14). The bytes go as the raw body of the call.
 */
export function openAttachmentCopy(bytes: Uint8Array): Promise<void> {
  return call("open_attachment_copy", bytes);
}

/**
 * Saves a copy of an attachment to a file that the person picks in the system
 * save dialog. The core reads the file from the office itself, so the webview
 * names no path and never holds the bytes. Resolves to the name of the saved
 * file, never its folder, or null when the person closes the dialog.
 */
export function saveAttachmentCopy(
  attachmentId: string,
  fileName: string,
): Promise<string | null> {
  return call("save_attachment_copy", { attachmentId, fileName });
}
