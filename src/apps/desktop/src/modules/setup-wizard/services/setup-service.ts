// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import { createAgentService } from "../../agent";
import { createHierarchyService } from "../../hierarchy";
import { readCliCheck, type CliCheckResult } from "../models/cli-result";
import type { OfficeView } from "../models/made-things";
import {
  readSetupState,
  SETUP_STATE_KEY,
  writeSetupState,
  type SetupState,
} from "../models/setup-state";
import type { GuideSource } from "../models/setup-texts";

const STRUCTURE_KEY = "agents_change_structure";

/** The requests of the setup: the ones that the dialogs send (0078 D9). */
export function createSetupService(client: CoreClient) {
  const agents = createAgentService(client);
  const hierarchy = createHierarchyService(client);

  async function readSetting(key: string): Promise<string> {
    const answer = await client.sendRequest("settings.get", { key });
    return String((answer as { value?: unknown })?.value ?? "");
  }

  return {
    readState: async (): Promise<SetupState> =>
      readSetupState(await readSetting(SETUP_STATE_KEY)),

    saveState: async (state: SetupState): Promise<void> => {
      await client.sendRequest("settings.set", {
        key: SETUP_STATE_KEY,
        value: writeSetupState(state),
      });
    },

    /** Whether the office has no agent, active or archived (0078/A1). */
    isOfficeEmpty: async (): Promise<boolean> => {
      const [active, archived] = await Promise.all([
        agents.listAgents(),
        agents.listArchivedAgents(),
      ]);
      return active.length === 0 && archived.length === 0;
    },

    readOffice: async (): Promise<OfficeView> => {
      const [active, projects, tree] = await Promise.all([
        agents.listAgents(),
        agents.listProjects(),
        hierarchy.fetchTree(),
      ]);
      return { agents: active, projects, tree };
    },

    checkCli: async (command: string): Promise<CliCheckResult> =>
      readCliCheck(await client.sendRequest("agent.cli_check", { command })),

    canChangeStructure: async (): Promise<boolean> =>
      (await readSetting(STRUCTURE_KEY)) !== "off",

    guideSource: async (): Promise<GuideSource> => {
      const guide = await client.sendRequest("ceo_guide.get", {});
      const source = (guide as { source?: unknown })?.source;
      return source === "custom" ? "custom" : "default";
    },

    createCeo: hierarchy.createCeo,
    createProject: agents.createProject,
    createTeam: hierarchy.createTeam,
  };
}
