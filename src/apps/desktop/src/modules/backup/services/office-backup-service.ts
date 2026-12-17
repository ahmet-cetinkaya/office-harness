// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  readOfficePreview,
  type OfficePreview,
} from "../models/office-preview";
import {
  readCounts,
  readImportResult,
  readPreparedExport,
  type ImportResult,
  type OfficeCounts,
  type PreparedExport,
} from "../models/office-result";
import { readRecord } from "../models/office-fields";

export interface PreviewedImport {
  importId: string;
  preview: OfficePreview;
}

/**
 * The typed face of the `office.export.*` and `office.import.*` requests that
 * the webview may send, and of the four core commands that move the file
 * (contract 0061). The webview never holds a path or the file text.
 */
export function createOfficeBackupService(client: CoreClient) {
  return {
    /** Reads the office into a server slot and answers the notice (FR-002). */
    prepareExport: async (): Promise<PreparedExport> =>
      readPreparedExport(await client.sendRequest("office.export.prepare")),

    /** The saved file's name, or null when the save dialog was closed. */
    saveExport: (exportId: string): Promise<string | null> =>
      client.exportOfficeFile(exportId),

    /** Records the export once the file is in place (FR-008). */
    finishExport: async (exportId: string): Promise<OfficeCounts> =>
      readCounts(
        readRecord(
          await client.sendRequest("office.export.done", {
            export_id: exportId,
          }),
        ).counts,
      ),

    cancelExport: async (exportId: string): Promise<void> => {
      await client.sendRequest("office.export.cancel", {
        export_id: exportId,
      });
    },

    /** The upload id of the picked file, or null when the dialog was closed. */
    uploadImport: (): Promise<string | null> => client.importOfficeFile(),

    previewImport: async (uploadId: string): Promise<PreviewedImport> => {
      const answer = await client.previewOfficeImport(uploadId);
      return {
        importId: answer.import_id,
        preview: readOfficePreview(answer.preview),
      };
    },

    confirmImport: async (importId: string): Promise<ImportResult> =>
      readImportResult(await client.confirmOfficeImport(importId)),

    cancelImport: async (importId: string): Promise<void> => {
      await client.sendRequest("office.import.cancel", { import_id: importId });
    },
  };
}

export type OfficeBackupService = ReturnType<typeof createOfficeBackupService>;
