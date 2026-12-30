// SPDX-License-Identifier: AGPL-3.0-or-later

/** One entry of the action record (FR-011). `result` is "ok" or error text. */
export interface ActionEntry {
  id: number;
  /** "user", "office", "agent:<id>", or "schedule:<id>". */
  actor: string;
  /** The schedule's name when a schedule made the entry (0025). */
  actor_label?: string;
  /** Null for an office-level entry, such as an office hold. */
  agent_id: string | null;
  action: string;
  result: string;
  at: number;
  /** Why a start began a new session instead of a continue; null otherwise. */
  detail: string | null;
}

export const ACTION_OK = "ok";

const ACTION_TEXT: Record<string, string> = {
  create: "Created",
  start: "Started",
  stop: "Stopped",
  delete: "Deleted",
  new_task: "Started a new task",
  team_create: "Created a team",
  team_delete: "Deleted a team",
  directive: "Got a directive",
  refused: "Refused a request",
  dismiss: "Dismissed from Needs you",
  references: "Got file references",
  briefing_given: "Got its briefing",
  briefing_update_given: "Got a change of its briefing",
  persona_change: "Changed the persona",
  system_prompt_change: "Changed the system prompt",
  system_prompt_restore: "Restored the default system prompt",
  expert_mode_on: "Turned on Expert mode",
  expert_mode_off: "Turned off Expert mode",
  guide_change: "Changed the CEO guide",
  continue: "Continued a session",
  task_text: "Changed the task text",
  hold: "Put on hold",
  release: "Released from hold",
  report: "Sent a report",
  end_leftover: "Checked a leftover process",
  helper_limit: "Stopped storing helpers",
  sleep: "Put to sleep",
  wake: "Woke",
  end: "Ended",
  secret_read: "Read a secret",
  secret_change: "Changed a secret",
  board_card_delete: "Deleted a board card",
  schedule_change: "Changed a schedule",
  definition_change: "Changed the definition",
  place_change: "Changed the place",
  task_session_opened: "Opened a task session",
  task_session_named: "Named the session in the CLI",
  task_name_in_office: "Kept the session name in the office",
  task_session_reopened: "Reopened a task session",
  task_cut_off: "Cut off a task",
  session_rename: "Renamed the session",
  entry_withdrawn: "Withdrew a waiting entry",
  entry_edited: "Edited a waiting entry",
  entries_kept: "Kept across restart",
  entries_lost: "Lost at start",
  answer: "Answered from Needs you",
  archive: "Archived",
  restore: "Restored",
  export: "Exported the office",
  import: "Imported the office",
  structure_change: "Changed the office structure",
  confirmation_requested: "Asked you to confirm an action",
  confirmation_decided: "Confirmation decided",
  pending_change_dropped: "Dropped a pending change",
  keep_awake_change: "Changed the keep-awake switch",
  project_folder_change: "Changed the folder of the project",
  memory_entry_add: "Added a memory entry",
  memory_entry_replace: "Replaced a memory entry",
  memory_entry_propose: "Proposed a memory entry",
  memory_change_propose: "Proposed a change of a memory entry",
  memory_removal_propose: "Proposed the removal of a memory entry",
  memory_entry_pin: "Pinned a memory entry",
  memory_entry_unpin: "Unpinned a memory entry",
  memory_entry_confirm: "Confirmed a memory entry",
  memory_entry_archive: "Archived a memory entry",
  memory_entry_restore: "Restored a memory entry",
  memory_entry_delete: "Deleted a memory entry",
  memory_proposal_approve: "Approved a memory proposal",
  memory_proposal_approve_edited: "Edited and approved a memory proposal",
  memory_proposal_reject: "Rejected a memory proposal",
  memory_undo: "Undid the memory writes of an agent",
  memory_meaning_on: "Switched search by meaning on",
  memory_meaning_off: "Switched search by meaning off",
  memory_meaning_change: "Changed search by meaning",
  private_files_not_hidden: "Started while agents can read the private files",
};

/**
 * Entries whose detail is not a reason but a record of what happened, so it
 * is labelled "Detail" (0017, D9).
 */
const DETAIL_ACTIONS: readonly string[] = [
  "end_leftover",
  "helper_limit",
  "secret_read",
  "secret_change",
  "board_card_delete",
  "schedule_change",
  "definition_change",
  "place_change",
  "task_session_opened",
  "task_session_named",
  "task_name_in_office",
  "task_session_reopened",
  "task_cut_off",
  "session_rename",
  "entry_withdrawn",
  "entry_edited",
  "entries_kept",
  "entries_lost",
  "answer",
  "archive",
  "restore",
  "export",
  "import",
  "structure_change",
  "confirmation_requested",
  "confirmation_decided",
  "pending_change_dropped",
  "keep_awake_change",
  "project_folder_change",
  "memory_entry_add",
  "memory_entry_replace",
  "memory_entry_propose",
  "memory_change_propose",
  "memory_removal_propose",
  "memory_entry_pin",
  "memory_entry_unpin",
  "memory_entry_confirm",
  "memory_entry_archive",
  "memory_entry_restore",
  "memory_entry_delete",
  "memory_proposal_approve",
  "memory_proposal_approve_edited",
  "memory_proposal_reject",
  "memory_undo",
  "memory_meaning_on",
  "memory_meaning_off",
  "memory_meaning_change",
];

/**
 * Control and format characters (which include the zero-width and the
 * bidirectional controls) and the line and paragraph separators. The server
 * escapes the same set.
 */
const UNSAFE_CHARACTERS = /[\p{Cc}\p{Cf}\u2028\u2029]/gu;

const OFFICE_ACTOR = "office";
const SCHEDULE_ACTOR_PREFIX = "schedule:";
const SCHEDULE_ID_SHORT_LENGTH = 8;

export function actionText(action: string): string {
  return ACTION_TEXT[action] ?? action.replaceAll("_", " ");
}

/**
 * The detail as safe text. The server already writes such characters as
 * `\u{..}`; the desktop does it again for any that remain, so a command line
 * cannot reorder or hide text (0017, D9).
 */
export function visibleDetail(detail: string): string {
  return detail.replace(
    UNSAFE_CHARACTERS,
    (character) => `\\u{${(character.codePointAt(0) ?? 0).toString(16)}}`,
  );
}

/** The detail line of an entry: "Reason: ..." or "Detail: ...", or null. */
export function detailText(entry: ActionEntry): string | null {
  if (entry.detail === null) return null;
  const label = DETAIL_ACTIONS.includes(entry.action) ? "Detail" : "Reason";
  return `${label}: ${visibleDetail(entry.detail)}`;
}

/**
 * The actor as text. The actor is read by its kind, the text before the
 * colon: the id after "schedule:" names a schedule, never an agent. A
 * schedule is named by its name and its id (0025/FR-012), so two schedules
 * that had the same name read apart. The entry does not say who made the
 * schedule, so the text does not either.
 */
export function actorText(actor: string, label?: string | null): string {
  if (actor === OFFICE_ACTOR) return "the office";
  if (!actor.startsWith(SCHEDULE_ACTOR_PREFIX)) return actor;
  const id = actor.slice(SCHEDULE_ACTOR_PREFIX.length);
  const shortId = id.slice(0, SCHEDULE_ID_SHORT_LENGTH);
  if (label) return `${label} (schedule ${shortId})`;
  return `schedule ${shortId}`;
}

export function resultText(result: string): string {
  return result === ACTION_OK ? "Succeeded" : `Failed: ${result}`;
}

/** The actions that start the program of an agent. */
const START_ACTIONS: readonly string[] = [
  "start",
  "new_task",
  "continue",
  "wake",
];

/**
 * Why the last start of an agent failed; null when it succeeded or when the
 * agent was never started. The entries are oldest first.
 */
export function failedStartReason(
  entries: readonly ActionEntry[],
): string | null {
  const lastStart = entries
    .filter(({ action }) => START_ACTIONS.includes(action))
    .at(-1);
  return lastStart === undefined || lastStart.result === ACTION_OK
    ? null
    : visibleDetail(lastStart.result);
}

/** Adds an entry that is not in the list yet, newest last. */
export function mergeEntry(
  entries: ActionEntry[],
  entry: ActionEntry,
): ActionEntry[] {
  if (entries.some((known) => known.id === entry.id)) return entries;
  return [...entries, entry].sort((first, second) => first.id - second.id);
}
