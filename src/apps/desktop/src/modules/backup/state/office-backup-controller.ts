// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { visibleText } from "../../agent";
import type { OfficePreview } from "../models/office-preview";
import {
  countsText,
  memoryInFileText,
  type ExportResult,
  type ImportResult,
  type PreparedExport,
} from "../models/office-result";
import { createOfficeBackupService } from "../services/office-backup-service";

/** The dialog that shows, with what it needs. */
export type BackupDialog =
  | { kind: "export_notice"; prepared: PreparedExport }
  | { kind: "import_preview"; importId: string; preview: OfficePreview }
  | { kind: "import_result"; result: ImportResult }
  | { kind: "import_refused"; reason: string };

/** Which button opened the flow, so focus goes back to it. */
export type BackupFlow = "export" | "import";

/** A text for the live region; the serial makes a repeated text speak again. */
export interface Announcement {
  text: string;
  serial: number;
}

export interface BackupSnapshot {
  dialog: BackupDialog | null;
  flow: BackupFlow | null;
  /** Why the open dialog's action was refused, or null. */
  failure: string | null;
  /** The result row of the last export: counts and file name, or the reason. */
  exportStatus: string | null;
  /** True while a request of the flow is open. */
  isBusy: boolean;
  announcement: Announcement | null;
}

export const INITIAL_BACKUP: BackupSnapshot = {
  dialog: null,
  flow: null,
  failure: null,
  exportStatus: null,
  isBusy: false,
  announcement: null,
};

const EVENT_OFFICE_REPLACED = "office.replaced";
const REQUEST_FAILED = "The request failed.";

export const PREPARING_TEXT = "Preparing the export.";
export const NOTICE_READY_TEXT =
  "Read what the file holds, then choose a file.";
export const EXPORT_CANCELLED_TEXT =
  "The export was cancelled. No file was written.";
export const READING_FILE_TEXT = "Reading the file.";
export const PREVIEW_READY_TEXT =
  "The preview is ready. Nothing is imported yet.";
export const IMPORT_CANCELLED_TEXT =
  "The import was cancelled. Nothing was imported.";

function exportedText(fileName: string, result: ExportResult): string {
  return `The office was exported to ${visibleText(fileName)}: ${countsText(result.counts)}. ${memoryInFileText(result.memory_left_out)}`;
}

export function importedText(result: ImportResult): string {
  return `The office was imported: ${countsText(result.counts)}.`;
}

/**
 * Owns the office export and import flows of the Settings section (0061 D14).
 * Every refusal is the server's text, which names the record, the field, and
 * the reason and never a value of the file. A cancel of either flow tells the
 * server to drop its slot and changes nothing.
 */
export function createOfficeBackupController(client: CoreClient) {
  const service = createOfficeBackupService(client);
  let snapshot: BackupSnapshot = INITIAL_BACKUP;
  let serial = 0;
  const listeners = new Set<(snapshot: BackupSnapshot) => void>();
  const replacedListeners = new Set<() => void>();

  function publish(changes: Partial<BackupSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    for (const listener of listeners) listener(snapshot);
  }

  function announce(text: string): Announcement {
    serial += 1;
    return { text, serial };
  }

  function describe(rejection: unknown): string {
    return visibleText(toCoreRequestError(rejection).message || REQUEST_FAILED);
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type !== EVENT_OFFICE_REPLACED) return;
    for (const listener of replacedListeners) listener();
  }

  /**
   * A cancel only frees the server's slot early; a slot that the cancel does
   * not reach ends by itself after its lifetime, so a failed cancel has
   * nothing to undo and nothing for the person to do.
   */
  async function dropSlot(drop: () => Promise<void>): Promise<void> {
    try {
      await drop();
    } catch {
      // The slot expires on the server (contract 0061, SLOT_LIFETIME).
    }
  }

  async function exportOffice(): Promise<void> {
    if (snapshot.isBusy || snapshot.dialog !== null) return;
    publish({
      flow: "export",
      isBusy: true,
      failure: null,
      exportStatus: null,
      announcement: announce(PREPARING_TEXT),
    });
    try {
      const prepared = await service.prepareExport();
      publish({
        isBusy: false,
        dialog: { kind: "export_notice", prepared },
        announcement: announce(NOTICE_READY_TEXT),
      });
    } catch (rejection) {
      endExport(`The office was not exported. ${describe(rejection)}`);
    }
  }

  function endExport(status: string): void {
    publish({
      isBusy: false,
      dialog: null,
      exportStatus: status,
      announcement: announce(status),
    });
  }

  /** Asks the core to save the prepared export, then records it. */
  async function saveExport(): Promise<void> {
    const { dialog } = snapshot;
    if (dialog?.kind !== "export_notice" || snapshot.isBusy) return;
    const exportId = dialog.prepared.export_id;
    publish({ isBusy: true, failure: null });
    let fileName: string | null;
    try {
      fileName = await service.saveExport(exportId);
    } catch (rejection) {
      await dropSlot(() => service.cancelExport(exportId));
      endExport(`The office was not exported. ${describe(rejection)}`);
      return;
    }
    if (fileName === null) {
      await dropSlot(() => service.cancelExport(exportId));
      endExport(EXPORT_CANCELLED_TEXT);
      return;
    }
    try {
      endExport(exportedText(fileName, await service.finishExport(exportId)));
    } catch (rejection) {
      endExport(
        `The file ${visibleText(fileName)} was saved, but the export was not recorded. ${describe(rejection)}`,
      );
    }
  }

  /**
   * Refused while a request is open: the server may already be writing, so a
   * cancel then would tell the person that nothing happened when it did.
   */
  async function cancelExport(): Promise<void> {
    const { dialog } = snapshot;
    if (dialog?.kind !== "export_notice" || snapshot.isBusy) return;
    endExport(EXPORT_CANCELLED_TEXT);
    await dropSlot(() => service.cancelExport(dialog.prepared.export_id));
  }

  function refuseImport(reason: string): void {
    publish({
      isBusy: false,
      dialog: { kind: "import_refused", reason },
      announcement: announce(`The file was not imported. ${reason}`),
    });
  }

  /** The core opens the file, sends it, and joins the preview (FR-003). */
  async function importOffice(): Promise<void> {
    if (snapshot.isBusy || snapshot.dialog !== null) return;
    publish({
      flow: "import",
      isBusy: true,
      failure: null,
      announcement: announce(READING_FILE_TEXT),
    });
    let uploadId: string | null;
    try {
      uploadId = await service.uploadImport();
    } catch (rejection) {
      refuseImport(describe(rejection));
      return;
    }
    if (uploadId === null) {
      publish({ isBusy: false, flow: null, announcement: null });
      return;
    }
    try {
      const { importId, preview } = await service.previewImport(uploadId);
      publish({
        isBusy: false,
        dialog: { kind: "import_preview", importId, preview },
        announcement: announce(PREVIEW_READY_TEXT),
      });
    } catch (rejection) {
      refuseImport(describe(rejection));
    }
  }

  /** Writes the previewed office. A refusal stays in the preview dialog. */
  async function confirmImport(): Promise<void> {
    const { dialog } = snapshot;
    if (dialog?.kind !== "import_preview" || snapshot.isBusy) return;
    publish({ isBusy: true, failure: null });
    try {
      const result = await service.confirmImport(dialog.importId);
      publish({
        isBusy: false,
        dialog: { kind: "import_result", result },
        announcement: announce(importedText(result)),
      });
    } catch (rejection) {
      // The dialog shows the failure as an alert, which speaks it once.
      publish({ isBusy: false, failure: describe(rejection) });
    }
  }

  /** Refused while the confirm is open, as `cancelExport` is. */
  async function cancelImport(): Promise<void> {
    const { dialog } = snapshot;
    if (dialog?.kind !== "import_preview" || snapshot.isBusy) return;
    publish({
      dialog: null,
      failure: null,
      announcement: announce(IMPORT_CANCELLED_TEXT),
    });
    await dropSlot(() => service.cancelImport(dialog.importId));
  }

  /** Closes the result or the refusal; nothing is left to cancel. */
  function closeImport(): void {
    const kind = snapshot.dialog?.kind;
    if (kind !== "import_result" && kind !== "import_refused") return;
    publish({ dialog: null, failure: null });
  }

  return {
    get snapshot(): BackupSnapshot {
      return snapshot;
    },

    /**
     * Calls back on each change, starting with the current snapshot. Returns
     * the stop function, as Svelte effects expect.
     */
    subscribe(listener: (snapshot: BackupSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /**
     * Calls back each time an import replaced the office, so every office
     * store reads it again (0061 D17). Returns the stop function.
     */
    whenReplaced(listener: () => void): () => void {
      replacedListeners.add(listener);
      return () => replacedListeners.delete(listener);
    },

    /** Listens for the server's events. Call it once. */
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Without events the other stores still read the office on the next
        // connection; the import result tells the person what came.
      }
    },

    exportOffice,
    saveExport,
    cancelExport,
    importOffice,
    confirmImport,
    cancelImport,
    closeImport,
  };
}

export type OfficeBackupController = ReturnType<
  typeof createOfficeBackupController
>;
