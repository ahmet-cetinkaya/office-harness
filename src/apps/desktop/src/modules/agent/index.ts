// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createOfficeStore,
  type OfficeStore,
} from "./state/office.store.svelte";
export { createCountdownClock } from "./state/countdown-clock.svelte";
export { default as KeepAwakeSwitch } from "./components/keep-awake-switch.svelte";
export { default as CommandField } from "./components/command-field.svelte";
export { default as ModelChoiceFields } from "./components/model-choice-fields.svelte";
export { MODEL_SOURCE, type ModelSource } from "./models/model-source";
export { default as AgentFormDialog } from "./components/agent-form-dialog.svelte";
export type { AgentFormPlace } from "./models/agent-form-place";
export type { CreateOutcome } from "./state/office-controller";
export { default as AgentDetails } from "./components/agent-details.svelte";
export { default as BriefingSection } from "./components/briefing-section.svelte";
export { default as PersonaEditor } from "./components/persona-editor.svelte";
export { default as SystemPromptSection } from "./components/system-prompt-section.svelte";
export { default as DefinitionEditor } from "./components/definition-editor.svelte";
export { default as PendingChangeNotice } from "./components/pending-change.svelte";
export { default as AdditionsEditor } from "./components/additions-editor.svelte";
export { default as WorktreeDeleteDialog } from "./components/worktree-delete-dialog.svelte";
export { default as WorktreeField } from "./components/worktree-field.svelte";
export { default as SessionList } from "./components/session-list.svelte";
export { default as ConfirmDialog } from "./components/confirm-dialog.svelte";
export { default as ProjectFormDialog } from "./components/project-form-dialog.svelte";
export { default as ProjectList } from "./components/project-list.svelte";
export type {
  Additions,
  Agent,
  EnvironmentEntry,
  KeepAwakeState,
  NewAgent,
  NewAgentRole,
  Project,
} from "./models/agent";
export type {
  ArchiveExpectation,
  ArchiveMark,
  ArchiveResult,
  ArchivedAgent,
  LastPlace,
  LastRole,
  RestoreResult,
  RestoredAgent,
} from "./models/archive";
export {
  agentKeepAwakeText,
  creatorText,
  isActive,
  listStatusText,
  shownStatusText,
  startsInProjectFolder,
  sessionNoteText,
  statusSourceText,
  statusText,
} from "./models/agent";
export { readArchivedAgents } from "./models/archive";
export {
  NO_PENDING_CHANGE,
  pendingChangeTexts,
  readPendingChange,
  type PendingChange,
} from "./models/pending-change";
export {
  argumentsOf,
  composeCommand,
  DEFAULT_PRESET,
  presetOfCommand,
  programOf,
} from "./models/command-preset";
export {
  archiveFailure,
  restoreFailure,
  type ArchiveOutcome,
  type RestoreOutcome,
} from "./models/archive-outcome";
export { confirmationText } from "./services/confirmations";
export {
  LINE_BREAKS,
  TASK_LINE_MAX_GRAPHEMES,
  escapeText,
  isBidiFormat,
  taskAge,
  taskLabel,
  taskLine,
  taskRowText,
  visibleText,
} from "./models/task-text";
export {
  environmentLineText,
  formatEnvironment,
  formatFlags,
  parseEnvironment,
  parseFlags,
  parseStartupPrompt,
} from "./services/additions-text";
export {
  KEEP_WORKTREES,
  SHORT_COMMIT_LENGTH,
  deleteResultText,
  failedOutcome,
  readDeleteResult,
  type DeleteOutcome,
  type DeleteResult,
  type WorktreeChoice,
  type WorktreeInfo,
  type WorktreeSelection,
  type WorktreeQuery,
  type WorktreeStatus,
} from "./models/worktree";
export { createAgentService } from "./services/agent-service";
export {
  LAST_AGENT_GONE_LEAD,
  LAST_AGENT_GONE_MESSAGE,
  REQUEST_FAILED,
  type AgentDetails as AgentDetailsState,
} from "./state/office-controller";
