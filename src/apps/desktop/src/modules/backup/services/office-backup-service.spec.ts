// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { createOfficeBackupService } from "./office-backup-service";

interface Sent {
  kind: string;
  fields?: Record<string, unknown>;
}

function recordingClient(answers: Record<string, unknown> = {}) {
  const sent: Sent[] = [];
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async () => {},
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      sent.push({ kind, fields });
      return answers[kind] ?? {};
    },
    startServer: async () => {},
    registerLoginStart: async () => {},
    loginStartStatus: async () => false,
    retryConnection: async () => {},
    exportTemplatesFile: async () => "cancelled",
    importTemplatesFile: async () => null,
    exportOfficeFile: async () => "office-backup.json",
    importOfficeFile: async () => "upload-1",
    previewOfficeImport: async () => ({ import_id: "import-1", preview: {} }),
    confirmOfficeImport: async () => ({ left_to_do: ["Start"] }),
  };
  return { client, sent };
}

describe("the office backup requests (contract 0061)", () => {
  test("each request carries the fields of the contract and nothing else", async () => {
    const { client, sent } = recordingClient({
      "office.export.done": { counts: { agents: 3 } },
    });
    const service = createOfficeBackupService(client);
    await service.prepareExport();
    expect((await service.finishExport("export-1")).counts.agents).toBe(3);
    await service.cancelExport("export-1");
    await service.cancelImport("import-1");
    expect(sent).toEqual([
      { kind: "office.export.prepare", fields: undefined },
      { kind: "office.export.done", fields: { export_id: "export-1" } },
      { kind: "office.export.cancel", fields: { export_id: "export-1" } },
      { kind: "office.import.cancel", fields: { import_id: "import-1" } },
    ]);
  });

  test("the file moves only through the core commands, never a request", async () => {
    const { client, sent } = recordingClient();
    const service = createOfficeBackupService(client);
    expect(await service.saveExport("export-1")).toBe("office-backup.json");
    expect(await service.uploadImport()).toBe("upload-1");
    expect((await service.previewImport("upload-1")).importId).toBe("import-1");
    expect((await service.confirmImport("import-1")).left_to_do).toEqual([
      "Start",
    ]);
    expect(sent).toEqual([]);
  });
});
