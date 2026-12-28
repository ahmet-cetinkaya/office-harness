// SPDX-License-Identifier: AGPL-3.0-or-later

import { REPOSITORY_URL } from "../../about";
import type { SetupStatus, SetupStep } from "./setup-state";

/** The heading of each step (FR-002, 0078 D12). */
export const STEP_TITLES: Record<SetupStep, string> = {
  welcome: "Welcome",
  cli: "Command line",
  ceo: "CEO",
  project: "Project and team",
  look: "Look",
  done: "Done",
};

export const WELCOME_TEXT =
  "office-harness runs your AI command line agents as one office: a CEO, teams, and projects, on your own computer.";
export const CREATING_TEXT = "Creating";
export const SAVE_FAILED_TEXT =
  "Your setup progress could not be saved. The setup goes on.";
export const SYSTEM_THEME_TEXT =
  "Match system follows the dark or light setting of your system.";

/** The action of the Setup guide card in each state (FR-010). */
export const CARD_ACTIONS: Record<SetupStatus, string> = {
  not_started: "Start setup",
  in_progress: "Continue setup",
  skipped: "Continue setup",
  done: "Run setup again",
};

const STRUCTURE_TEXT =
  'The CEO may create and change projects, teams, and agents on its own while the setting "Agents may change the office structure" is on.';

/** What the CEO may do on its own, with the setting as it is now (FR-004). */
export function structureText(isOn: boolean): string {
  const now = isOn
    ? "It is on now. You turn it off in the Safety group of Settings."
    : "It is off now, so the CEO may not change the structure until you turn it on in the Safety group of Settings.";
  return `${STRUCTURE_TEXT} ${now}`;
}

/** Said in the Done step after a team was made without a lead (FR-007). */
export const TEAM_NEXT_TEXT =
  "Add a lead and members to the team in the Organization view, or let the CEO do it.";

export const CLAUDE_CALLS_TEXT =
  'Claude Code asks before the CEO first calls the office. "Yes, and don\'t ask again" stops this question in its working folder, also for starting other agents.';
/** What the answer allows, in full. */
export const CLAUDE_CALLS_URL = `${REPOSITORY_URL}/blob/main/docs/supported-clis.md#questions-of-claude-code`;

export type GuideSource = "default" | "custom";

/** Which CEO guide applies to the CEO of the setup (FR-007). */
export function guideText(source: GuideSource): string {
  return source === "default"
    ? "The CEO starts with the default CEO guide. You can read and change it in Settings."
    : "The CEO starts with the custom CEO guide that you saved. You can read and change it in Settings.";
}
