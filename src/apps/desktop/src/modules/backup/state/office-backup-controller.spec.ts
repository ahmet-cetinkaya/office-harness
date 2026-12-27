// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import {
  createOfficeBackupController,
  EXPORT_CANCELLED_TEXT,
  IMPORT_CANCELLED_TEXT,
  type BackupSnapshot,
} from "./office-backup-controller";

const COUNTS = {
  projects: 1,
  agents: 2,
  teams: 0,
  templates: 0,
  schedules: 1,
  cards: 0,
  tasks: 0,
  task_sessions: 0,
  memory_entries: 3,
};
const PREPARED = {
  export_id: "export-1",
  size_bytes: 100,
  notice: {
    not_held: ["secrets and their grants"],
    environment_values_emptied: 1,
    placeholders_made_nameless: 0,
    written_as_is: ["flags"],
  },
  counts: COUNTS,
};
const RESULT = {
  counts: COUNTS,
  placeholders_nameless: 0,
  environment_variables_without_value: [],
  schedules_off: [],
  links_not_carried: { cards: [], task_sessions: [], schedules: [] },
  agents_held: [],
  holds_in_force: true,
  secrets_not_carried: true,
  card_data_not_carried: ["comments", "activity", "attachments"],
  left_to_do: ["Start the agents you need."],
};
const REFUSED_FILE = new CoreRequestError(
  "refused",
  "agents[2], field command: must not be empty",
  { record: "agents[2]", field: "command", reason: "must not be empty" },
);
const NOT_EMPTY = new CoreRequestError(
  "refused",
  "the office is not empty; it already holds: agents, schedules",
  { reason: "office_not_empty", kinds: ["agents", "schedules"] },
);

interface Script {
  answers?: Record<string, unknown>;
  failures?: Record<string, CoreRequestError>;
  savedName?: string | null;
  saveFailure?: CoreRequestError;
  uploadId?: string | null;
  previewFailure?: CoreRequestError;
  confirmFailure?: CoreRequestError;
}

interface Sent {
  kind: string;
  fields?: Record<string, unknown>;
}

function fakeClient(script: Script = {}) {
  const sent: Sent[] = [];
  const commands: string[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async (callback) => {
      onEvent = callback;
    },
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      sent.push({ kind, fields });
      const failure = script.failures?.[kind];
      if (failure !== undefined) throw failure;
      return script.answers?.[kind] ?? {};
    },
    startServer: async () => {},
    registerLoginStart: async () => {},
    loginStartStatus: async () => false,
    retryConnection: async () => {},
    exportTemplatesFile: async () => "cancelled",
    importTemplatesFile: async () => null,
    exportOfficeFile: async (exportId) => {
      commands.push(`export_office_file ${exportId}`);
      if (script.saveFailure !== undefined) throw script.saveFailure;
      return script.savedName === undefined
        ? "office-backup.json"
        : script.savedName;
    },
    importOfficeFile: async () => {
      commands.push("import_office_file");
      return script.uploadId === undefined ? "upload-1" : script.uploadId;
    },
    previewOfficeImport: async (uploadId) => {
      commands.push(`preview_office_import ${uploadId}`);
      if (script.previewFailure !== undefined) throw script.previewFailure;
      return {
        import_id: "import-1",
        preview: { agents: [{ name: "Ana", command: "claude" }] },
      };
    },
    confirmOfficeImport: async (importId) => {
      commands.push(`confirm_office_import ${importId}`);
      if (script.confirmFailure !== undefined) throw script.confirmFailure;
      return RESULT;
    },
  };
  return {
    client,
    sent,
    commands,
    push: (event: ServerEvent) => onEvent(event),
  };
}

function observe(script: Script = {}) {
  const fake = fakeClient({
    ...script,
    answers: {
      "office.export.prepare": PREPARED,
      "office.export.done": { counts: COUNTS },
      ...script.answers,
    },
  });
  const controller = createOfficeBackupController(fake.client);
  let last: BackupSnapshot = controller.snapshot;
  const spoken: string[] = [];
  controller.subscribe((next) => {
    if (next.announcement !== last.announcement && next.announcement !== null)
      spoken.push(next.announcement.text);
    last = next;
  });
  return { ...fake, controller, spoken, last: () => last };
}

describe("the office export flow", () => {
  test("prepare, notice, core command, done: the row shows the counts and the file name", async () => {
    const run = observe();
    await run.controller.exportOffice();
    expect(run.last().dialog?.kind).toBe("export_notice");
    expect(run.sent.map((item) => item.kind)).toEqual([
      "office.export.prepare",
    ]);

    await run.controller.saveExport();
    expect(run.commands).toEqual(["export_office_file export-1"]);
    expect(run.sent.at(-1)).toEqual({
      kind: "office.export.done",
      fields: { export_id: "export-1" },
    });
    expect(run.last().dialog).toBeNull();
    expect(run.last().exportStatus).toBe(
      "The office was exported to office-backup.json: 1 project, 2 agents, 0 teams, 0 templates, 1 schedule, 0 cards, 0 tasks, 0 task sessions, 3 memory entries. Earlier versions of memory entries are not in the file.",
    );
    expect(run.spoken.at(-1)).toBe(run.last().exportStatus ?? "");
  });

  test("a cancel of the notice sends cancel and writes nothing", async () => {
    const run = observe();
    await run.controller.exportOffice();
    await run.controller.cancelExport();
    expect(run.commands).toEqual([]);
    expect(run.sent.at(-1)).toEqual({
      kind: "office.export.cancel",
      fields: { export_id: "export-1" },
    });
    expect(run.last().dialog).toBeNull();
    expect(run.last().exportStatus).toBe(EXPORT_CANCELLED_TEXT);
  });

  test("a cancel while the file is saved changes nothing", async () => {
    const run = observe();
    await run.controller.exportOffice();
    const saving = run.controller.saveExport();
    await run.controller.cancelExport();
    await saving;
    expect(run.sent.map((item) => item.kind)).toEqual([
      "office.export.prepare",
      "office.export.done",
    ]);
    expect(run.spoken).not.toContain(EXPORT_CANCELLED_TEXT);
    expect(run.last().exportStatus).toStartWith("The office was exported to ");
  });

  test("a closed save dialog cancels the export and records nothing", async () => {
    const run = observe({ savedName: null });
    await run.controller.exportOffice();
    await run.controller.saveExport();
    const kinds = run.sent.map((item) => item.kind);
    expect(kinds).toContain("office.export.cancel");
    expect(kinds).not.toContain("office.export.done");
    expect(run.last().exportStatus).toBe(EXPORT_CANCELLED_TEXT);
  });

  test("a failed save shows the reason and frees the slot", async () => {
    const run = observe({
      saveFailure: new CoreRequestError(
        "office_file_failed",
        "the file is inside the data folder",
      ),
    });
    await run.controller.exportOffice();
    await run.controller.saveExport();
    expect(run.sent.at(-1)?.kind).toBe("office.export.cancel");
    expect(run.last().exportStatus).toBe(
      "The office was not exported. the file is inside the data folder",
    );
  });

  test("a refused prepare names both records and opens no dialog", async () => {
    const run = observe({
      failures: {
        "office.export.prepare": new CoreRequestError(
          "refused",
          'two agents would have the name "ana" ignoring case: "Ana" and "ANA"',
        ),
      },
    });
    await run.controller.exportOffice();
    expect(run.last().dialog).toBeNull();
    expect(run.last().exportStatus).toContain('"Ana" and "ANA"');
  });
});

describe("the office import flow", () => {
  test("core upload, preview, confirm: the result shows the counts and what is left to do", async () => {
    const run = observe();
    await run.controller.importOffice();
    expect(run.commands).toEqual([
      "import_office_file",
      "preview_office_import upload-1",
    ]);
    const dialog = run.last().dialog;
    expect(dialog?.kind).toBe("import_preview");
    if (dialog?.kind === "import_preview") {
      expect(dialog.preview.agents[0]?.name).toBe("Ana");
    }

    await run.controller.confirmImport();
    expect(run.commands.at(-1)).toBe("confirm_office_import import-1");
    const shown = run.last().dialog;
    expect(shown?.kind).toBe("import_result");
    if (shown?.kind === "import_result") {
      expect(shown.result.left_to_do).toEqual(["Start the agents you need."]);
      expect(shown.result.counts.agents).toBe(2);
    }
    expect(run.spoken.at(-1)).toStartWith("The office was imported: ");
  });

  test("a closed open dialog changes nothing", async () => {
    const run = observe({ uploadId: null });
    await run.controller.importOffice();
    expect(run.commands).toEqual(["import_office_file"]);
    expect(run.last().dialog).toBeNull();
    expect(run.last().isBusy).toBe(false);
  });

  test("a cancel of the preview sends cancel and imports nothing", async () => {
    const run = observe();
    await run.controller.importOffice();
    await run.controller.cancelImport();
    expect(run.sent).toEqual([
      { kind: "office.import.cancel", fields: { import_id: "import-1" } },
    ]);
    expect(run.commands).not.toContain("confirm_office_import import-1");
    expect(run.last().dialog).toBeNull();
    expect(run.spoken.at(-1)).toBe(IMPORT_CANCELLED_TEXT);
  });

  test("a cancel while the import is written changes nothing", async () => {
    const run = observe();
    await run.controller.importOffice();
    const confirming = run.controller.confirmImport();
    await run.controller.cancelImport();
    await confirming;
    expect(run.sent.map((item) => item.kind)).not.toContain(
      "office.import.cancel",
    );
    expect(run.spoken).not.toContain(IMPORT_CANCELLED_TEXT);
    expect(run.last().dialog?.kind).toBe("import_result");
  });

  test("a refused file shows the record, the field, and the reason, never a value", async () => {
    const run = observe({ previewFailure: REFUSED_FILE });
    await run.controller.importOffice();
    expect(run.last().dialog).toEqual({
      kind: "import_refused",
      reason: "agents[2], field command: must not be empty",
    });
  });

  test("office not empty stays in the preview and names the kinds", async () => {
    const run = observe({ confirmFailure: NOT_EMPTY });
    await run.controller.importOffice();
    await run.controller.confirmImport();
    expect(run.last().dialog?.kind).toBe("import_preview");
    expect(run.last().failure).toBe(
      "the office is not empty; it already holds: agents, schedules",
    );
  });

  test("a second click while a flow runs starts nothing", async () => {
    const run = observe();
    const first = run.controller.importOffice();
    await run.controller.exportOffice();
    await first;
    expect(run.sent.map((item) => item.kind)).not.toContain(
      "office.export.prepare",
    );
  });
});

describe("an import that replaced the office", () => {
  test("office.replaced asks every office store to read again", async () => {
    const run = observe();
    await run.controller.watch();
    let reloads = 0;
    const stop = run.controller.whenReplaced(() => (reloads += 1));
    run.push({ type: "schedule.changed" });
    run.push({ type: "office.replaced" });
    expect(reloads).toBe(1);
    stop();
    run.push({ type: "office.replaced" });
    expect(reloads).toBe(1);
  });
});
