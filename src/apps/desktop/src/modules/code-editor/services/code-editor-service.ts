// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import { CODE_EDITOR_KEY } from "../models/code-editor";

/** Opens a folder in the editor of the setting; the core reads the setting itself. */
export type EditorLauncher = (folder: string) => Promise<void>;

/** The typed face of the code editor setting. */
export function createCodeEditorService(client: CoreClient) {
  return {
    read: async (): Promise<string> => {
      const setting = (await client.sendRequest("settings.get", {
        key: CODE_EDITOR_KEY,
      })) as { value?: unknown } | null;
      return typeof setting?.value === "string" ? setting.value : "";
    },
    write: async (program: string): Promise<void> => {
      await client.sendRequest("settings.set", {
        key: CODE_EDITOR_KEY,
        value: program,
      });
    },
  };
}

export type CodeEditorService = ReturnType<typeof createCodeEditorService>;
