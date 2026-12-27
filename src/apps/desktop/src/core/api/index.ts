// SPDX-License-Identifier: AGPL-3.0-or-later

export type { CoreClient, ExportOutcome, ServerEvent } from "./core-client";
export {
  CORE_UNAVAILABLE,
  CoreRequestError,
  NOT_CONNECTED,
  capLimit,
  conflictCurrent,
  conflictMemoryCount,
  fieldFailures,
  reasonText,
  toCoreRequestError,
} from "./core-request-error";
export type { ApiError } from "./generated/ApiError";
export type { FieldFailure } from "./generated/FieldFailure";
export type { ConnectionState } from "./generated/ConnectionState";
export {
  closeAppWindow,
  confirmCloseQuestion,
  onCloseRequested,
  setUnsavedText,
} from "./app-window-close";
export { hasDrawingNote, setDrawingNote } from "./drawing-notes";
export {
  createTauriCoreClient,
  namesOfDroppedFiles,
  openAttachmentCopy,
  openInEditor,
  openBodyLink,
  openRepositoryLink,
  readAppVersion,
  exportMemoryFolder,
  pickFolder,
  readDroppedFile,
  readMachineName,
  saveAttachmentCopy,
  setAppIcon,
  setWindowTitleCount,
} from "./tauri-core-client";
