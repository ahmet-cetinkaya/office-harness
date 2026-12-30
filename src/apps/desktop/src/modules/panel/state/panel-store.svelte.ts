// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  createNotificationController,
  createOsNotificationService,
} from "../../notification";
import { createOfficeStore } from "../../agent";
import { createOfficeBackupController } from "../../backup";
import { createBoardController, createCardPageStore } from "../../board";
import { createCeoGuideController } from "../../ceo-guide";
import { createHoldController } from "../../hold";
import { createMemoryController } from "../../memory";
import { createNeedsYouController } from "../../needs-you";
import { createResumeController } from "../../resume";
import { createSweepController } from "../../sweep";
import { createMeaningController } from "../../search-by-meaning";
import { createSecretsController } from "../../secrets";
import { createSetupController } from "../../setup-wizard";
import { createSleepController } from "../../sleep";
import { createSchedulesController } from "../../schedule";
import { createTempsController } from "../../temps";
import { createTemplateController } from "../../template";
import { createHookStatusController } from "../../hook-status";
import { createProtectionController, createTokenController } from "../../token";
import { createWaitingController } from "../../waiting";
import { createWorktreeDependenciesController } from "../../worktree-dependencies";

/**
 * The panel's stores over one client: the office, the project choice, the
 * notification list with its OS notifications, the holds (0007), Needs you
 * (0008), the resume of interrupted agents (0013), the orphan sweep (0017),
 * the templates (0009), the waiting lists (0058), and the office backup
 * (0061), the CEO guide (0073), the first-run setup (0078), and the
 * memory of the projects and teams (0101) with its search by meaning (0120).
 * `terminalAgentId` names the agent whose Terminal tab shows, which the
 * attention rule needs (0031 D9).
 */
export function createPanelStore(
  client: CoreClient,
  terminalAgentId: () => string | null,
) {
  const office = createOfficeStore(client, () => void notifications.load());
  const needsYou = createNeedsYouController(
    client,
    () => void notifications.load(),
  );
  const waiting = createWaitingController(client);
  const notifications = createNotificationController(
    client,
    createOsNotificationService(),
    terminalAgentId,
    () => document.hasFocus(),
    needsYou.hideOrigin,
    needsYou.showOrigin,
  );
  const templates = createTemplateController(client);
  const board = createBoardController(client);
  // The open card page and its typed text outlive every component (0104).
  const cardPage = createCardPageStore((cardId, version, edit) =>
    board.updateCard(cardId, version, edit),
  );
  board.subscribeOwnChanges(cardPage.ownChangeKept);
  board.subscribeRemovals((removal) => cardPage.cardDeleted(removal.cardId));
  const hold = createHoldController(
    client,
    (agentId) =>
      office.snapshot.agents.find((agent) => agent.id === agentId)?.name ??
      null,
  );
  const resume = createResumeController(client);
  const sweep = createSweepController(client);
  const secrets = createSecretsController(client);
  const sleep = createSleepController(client);
  const temps = createTempsController(client);
  const schedules = createSchedulesController(client);
  const worktreeDependencies = createWorktreeDependenciesController(client);
  const hookStatus = createHookStatusController(client);
  const ceoGuide = createCeoGuideController(client);
  const setup = createSetupController(client, office.controller.startAgent);
  const token = createTokenController(client);
  const protection = createProtectionController(client);
  const backup = createOfficeBackupController(client);
  const memory = createMemoryController(client);
  const meaning = createMeaningController(client);
  let projectChoice = $state<string | null>(null);

  return {
    /** The project id, or null for "All projects". */
    get projectChoice(): string | null {
      return projectChoice;
    },
    setProjectChoice(choice: string | null): void {
      projectChoice = choice;
    },
    office: {
      get snapshot() {
        return office.snapshot;
      },
      controller: office.controller,
      client,
    },
    notifications,
    needsYou,
    waiting,
    hold,
    resume,
    sweep,
    secrets,
    sleep,
    temps,
    schedules,
    worktreeDependencies,
    hookStatus,
    ceoGuide,
    setup,
    token,
    protection,
    templates,
    board,
    cardPage,
    backup,
    memory,
    meaning,
    client,
  };
}

export type PanelStore = ReturnType<typeof createPanelStore>;
