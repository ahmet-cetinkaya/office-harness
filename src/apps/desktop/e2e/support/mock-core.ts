// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Page } from "@playwright/test";
import type { ChangedFile } from "../../src/modules/files/models/file-view";
import type { ConnectionState, ServerEvent } from "../../src/core/api";
import type {
  AdditionsView,
  Agent,
  Project,
  Session,
} from "../../src/modules/agent/models/agent";
import type {
  ArchiveMark,
  RestoreReason,
} from "../../src/modules/agent/models/archive";
import type {
  FinishedTemp,
  TempRow,
} from "../../src/modules/temps/models/temps";
import type {
  ChangeRecord,
  RunRecord,
  Schedule,
} from "../../src/modules/schedule/models/schedule";
import { OFFICE_LIGHT_KEY } from "../../src/modules/office-light/models/office-light";
import type { ActionEntry } from "../../src/modules/audit/models/action-entry";
import type { HierarchyTree } from "../../src/modules/hierarchy/models/hierarchy";
import type { BriefingView } from "../../src/modules/agent/models/briefing";
import { LATEST_RELEASE_API_URL } from "../../src/modules/about/models/project-links";
import type { KeepAwakeState } from "../../src/modules/agent/models/agent";
import type { Hold, HoldState } from "../../src/modules/hold/models/hold";
import type {
  ItemAnswer,
  NeedsYouItem,
  NeedsYouKind,
} from "../../src/modules/needs-you/models/needs-you";
import type { NotificationRow } from "../../src/modules/notification/models/notification";
import {
  buildFileFixture,
  type FileFixture,
  type FixtureContent,
} from "./file-fixture";
import type {} from "./mock-memory";

/** One seeded agent with the fields the 0003 suites assert on. The mock
 * answers them on every agent it returns; left out, the office holds none. */
export type SeededAgent = Agent & {
  /** The agent's place in the company, as the tree names it. */
  role?: "ceo" | "lead" | "member" | null;
  /** The name of the team the agent sits in. */
  team?: string | null;
};

/** One seeded archived agent: an agent with the mark of its archive (0044). */
export type SeededArchivedAgent = Agent & { archive: ArchiveMark };

/** One seeded archived team: the team of an archived lead (0044). */
export interface ArchivedTeamSeed {
  id: string;
  name: string;
  project_id: string | null;
  lead_id: string;
  member_ids: string[];
}

/** One saved template, as `template.list` answers it. */
export interface TemplateSeed {
  id: string;
  name: string;
  kind: "agent" | "team";
  /** The body of the data model, with `body_version`. */
  body: Record<string, unknown>;
}

/** What the two file commands do. Each answers as a closed dialog when left out. */
export interface TemplateFilesOptions {
  /** The text that the open dialog returns; null is a closed dialog. */
  importText?: string | null;
  /** A refusal of the read, as the core words it. */
  importFailure?: { code: string; message: string };
  /** What the save dialog does. Saves when left out. */
  exportOutcome?: "saved" | "cancelled";
  exportFailure?: { code: string; message: string };
}

/** A refusal of the faked core or server, as the webview receives it. */
export interface MockRefusal {
  code: string;
  message: string;
  fields?: unknown;
}

/** The own system prompt of one agent (0079), beside the default text of its role. */
export interface SystemPromptSeed {
  /** The custom text; the default text of the role when left out. */
  customText?: string | null;
  isExpertMode?: boolean;
}

/** The failures of the four system prompt requests (0079), by request kind. */
export type SystemPromptFailures = Record<
  string,
  { code: string; message: string }
>;

/** The default texts of the roles in the mock office (0079). */
export const ROLE_TEXTS = {
  ceo: "The CEO text of the mock office.\n\nIt leads the office.",
  lead: "The team lead text of the mock office.\n\nIt leads a team.",
  member: "The member text of the mock office.\n\nIt does the work.",
};

/** The CEO guide of 0073: the office's three requests, kept in memory. */
export interface CeoGuideOptions {
  /** The default guide of the app version; a short fixed text when left out. */
  defaultText?: string;
  /** A saved custom guide; the default guide when left out. */
  customText?: string;
  /** True gives the saved guide the note "A newer default guide exists". */
  hasNewerDefault?: boolean;
  /** Each read fails with this, as an office that is not ready does. */
  getFailure?: { code: string; message: string };
  /** Each save is refused with this rule, as the office does for a text that
   * the window let through. */
  saveRefusal?: string;
  /** Each save fails with this, as an office that is busy does. */
  saveFailure?: { code: string; message: string };
  /** Each reset fails with this. */
  resetFailure?: { code: string; message: string };
}

/** The office export and import of 0061: the core's dialogs and the server. */
export interface OfficeBackupOptions {
  /** The `office.export.prepare` answer; a small office when left out. */
  prepared?: Record<string, unknown>;
  /** The name of the file that the save dialog picks; null closes it. */
  savedName?: string | null;
  /** The upload id of the file that the open dialog picks; null closes it. */
  uploadId?: string | null;
  /** The joined preview; an empty one when left out. */
  preview?: Record<string, unknown>;
  previewFailure?: MockRefusal;
  /** The joined result; empty counts when left out. */
  result?: Record<string, unknown>;
  confirmFailure?: MockRefusal;
  /** The agents that a confirm brings in; the confirm then sends
   * `office.replaced`, as the server does after its commit. */
  importedAgents?: SeededAgent[];
  /** The settings that a confirm writes, as an imported file does. */
  importedSettings?: Record<string, string>;
}

/** One answer of the folder dialog (0041): a picked path, null for a dialog
 * closed without a pick, or a failure as the core words it. */
export type FolderPick =
  string | null | { failure: { code: string; message: string } };

/** How the faked server resumes one interrupted agent (0013). */
export interface ResumeSeed {
  /** False when the CLI cannot continue the last session. */
  canContinue?: boolean;
  /** Why the session cannot be continued. */
  reason?: string;
  /** The last session was lost at an unclean stop. Shorthand for a
   * `may_run` finding; the answer then also carries the old boolean. */
  afterUncleanStop?: boolean;
  /** What the sweep found for the lost session (0017, D8): `null` for
   * nothing, `{ ended }` for leftovers it ended, `{ may_run }` with the
   * reason for a process that may still run. */
  uncleanStop?: { ended: number } | { may_run: string } | null;
  /** What a start does: "continues" runs the session (the default),
   * "refuses" has the CLI refuse it so that a new session starts, and
   * "fails" has the new session end too, which puts the agent on hold. */
  outcome?: "continues" | "refuses" | "fails";
}

/** What the faked office holds when the page opens. */
/** What `secret.list` answers with when the page opens (0026). */
export interface SecretsSeed {
  store?: { state: string; custody?: string; locked_reason?: string };
  /** The note a reset answers with when the custody mark stays. */
  resetNote?: string;
  /** Milliseconds that `secret.list` waits before it answers, as a server
   * whose read lands after the answer to a change. Answers at once when left
   * out. */
  listDelayMs?: number;
  secrets?: {
    name: string;
    version: number;
    unreadable?: boolean;
    grants?: {
      agent_id: string;
      last_read_version: number | null;
      last_read_at: number | null;
    }[];
  }[];
}

/** One card the faked board holds when the page opens. */
export interface BoardCardSeed {
  title: string;
  note?: string;
  status: "todo" | "doing" | "blocked" | "done";
  /** The project and the assignee of the card, by id. None when left out. */
  projectId?: string;
  assigneeId?: string;
  /** When the card was made and last changed, in milliseconds; none when left out. */
  createdAt?: number;
  changedAt?: number;
  /** The counts that later phases keep; 0 when left out. */
  commentCount?: number;
  attachmentCount?: number;
  /** The comments that the card holds when the page opens, oldest first. A
   * card with these needs no `commentCount`. */
  comments?: BoardCommentSeed[];
  /** The attachments that the card holds when the page opens, oldest first.
   * A card with these needs no `attachmentCount`. */
  attachments?: BoardAttachmentSeed[];
  /** The activity entries that the card holds, oldest first. */
  activity?: BoardActivitySeed[];
  /** The card says that older entries were removed (0090 Deviation 3). */
  isActivityTrimmed?: boolean;
}

/** One comment of a seeded card; an agent when `authorName` is given. */
export interface BoardCommentSeed {
  text: string;
  authorId?: string;
  authorName?: string;
  createdAt?: number;
  editedAt?: number;
}

/** One attachment of a seeded card; an agent when `authorName` is given. The
 * file is `text`, else a few bytes of its kind; none when `isMissing`. */
export interface BoardAttachmentSeed {
  name: string;
  text?: string;
  authorName?: string;
  createdAt?: number;
  isMissing?: boolean;
}

/** One activity entry of a seeded card; by an agent when `actorName` is given. */
export interface BoardActivitySeed {
  kind: string;
  oldValue?: string;
  newValue?: string;
  actorName?: string;
  at?: number;
}

/** What the next board change does instead of the normal answer. */
export type BoardOutcome =
  | { kind: "fail"; code: string; message: string }
  | { kind: "hang" }
  /** Keeps the change, then never answers: the answer is lost. */
  | { kind: "lose_answer" }
  /** Keeps the change, then loses its answer and its event: a lost connection. */
  | { kind: "lose_answer_and_event" }
  /** Answers after this many milliseconds. */
  | { kind: "delay"; ms: number }
  | { kind: "delay_answer"; ms: number }
  | { kind: "conflict" };

/** One waiting entry that a test puts in an agent's queue (0058). */
export interface WaitingSeed {
  /** The kind word of the server. A directive when left out. */
  kind?: string;
  reportKind?: string | null;
  taskId?: string | null;
  taskName?: string | null;
  sender?: { kind: string; id: string | null; name: string };
  text: string;
  /** Unix ms. A minute ago when left out. */
  acceptedAt?: number;
}

/** The wait reason of the head entry, as the list answer words it. */
export interface WaitingReason {
  code: string;
  status?: string;
  count?: number;
  /** The stage of the wake, for `being_woken`. */
  stage?: string;
}

/** The answer of one program; a held one waits for `modelLists.release`. */
export interface ModelListSeed {
  models?: {
    name: string;
    label?: string;
    levels?: string[];
    default_level?: string;
  }[];
  read_at?: number;
  failure?: string;
  isHeld?: boolean;
  /** The office refuses the request, as without a connection. */
  isOfficeGone?: boolean;
}

export interface OfficeSeed {
  /** The cards of the board, in board order. None when left out (0027). */
  board?: BoardCardSeed[];
  /** Milliseconds that `board.list` waits before it answers, as a slow office. */
  boardListDelayMs?: number;
  agents?: SeededAgent[];
  /** The archived agents `agent.list_archived` answers (0044). */
  archivedAgents?: SeededArchivedAgent[];
  /** The archived teams that a restore of their lead brings back (0044). */
  archivedTeams?: ArchivedTeamSeed[];
  projects?: Project[];
  sessions?: Record<string, Session[]>;
  /** Entries already in the action record, oldest first (0052). */
  actions?: ActionEntry[];
  /** Ids of seeded sessions that started under another command or folder
   * than their agent has now (0037). Every other seeded session counts as
   * started under the agent's definition at the seed. */
  sessionsOfOtherOrigin?: string[];
  /** The reason that the CLI gives for each seeded session it cannot
   * continue, by session id (0053). The list shows the line as refused and a
   * pick answers `refused` with the reason. */
  refusedSessions?: Record<string, string>;
  additions?: Record<string, AdditionsView>;
  /** What `agent.briefing.get` answers for an agent (0068), by agent id; left
   * out, the answer is a never-briefed briefing with the agent's name. */
  briefings?: Record<string, Partial<BriefingView>>;
  /** The first reads of `agent.briefing.get` that fail, as a busy office (0068). */
  briefingFailures?: number;
  /** The system prompt of an agent (0079), by agent id; left out, the agent
   * uses the default text of its role with Expert mode off. */
  systemPrompts?: Record<string, SystemPromptSeed>;
  /** The 0002 tree shape that `hierarchy.tree` answers with. Left out, the
   * office holds no tree answer at all and `hierarchy.tree` answers empty. */
  hierarchy?: HierarchyTree;
  /** The memory entries that a delete takes, by the id of the team, the
   * project, or the archived agent (0100/FR-007). Zero when left out. */
  memoryEntryCounts?: Record<string, number>;
  /** The count of the memory entries for a delete question fails with this. */
  memoryCountFailure?: string;
  /** Milliseconds that this count waits before it answers. */
  memoryCountDelayMs?: number;
  /** The text of the snapshot frame that follows `terminal.attach`. */
  snapshots?: Record<string, string>;
  /** Agents that never ran: `terminal.attach` answers `not_found`. */
  neverRunAgentIds?: string[];
  /** The `focus_shortcut` setting. The server's default when left out. */
  focusShortcut?: string;
  /** The `agent_language` setting (0099). The system language when left out. */
  agentLanguage?: string;
  /** Each save of the agent language fails with this. */
  agentLanguageFailure?: string;
  /** The `system_language` setting. The one of the test browser when left out,
   *  so that the window has nothing to report. */
  systemLanguage?: string;
  /** The folders that do not exist on the machine of the mock (0097). */
  missingFolders?: string[];
  /** The `code_editor` setting (0043). No editor when left out. */
  codeEditor?: string;
  /** The `app_shortcuts` setting: the person's shortcut changes as JSON. */
  appShortcuts?: string;
  /** The `terminal_appearance` setting (0038). Every default when left out. */
  terminalAppearance?: string;
  /** The templates the faked server keeps. None when left out. */
  templates?: TemplateSeed[];
  /** The notifications the faked server keeps. None when left out. */
  notifications?: NotificationRow[];
  /** The Needs you items the faked server keeps when the page opens. None
   * when left out. */
  needsYou?: NeedsYouItem[];
  /** The confirmation items of agents the faked server keeps when the page
   * opens, as the server sends them in `needs_you.list` (0074). None when
   * left out. */
  confirmations?: ConfirmationSeed[];
  /** The content of the kept documents of items, by document id (0107). A
   * document that an item names and that is not here is missing. */
  documents?: Record<string, string>;
  /** The documents whose drawing never ended before this start (0107). */
  drawingNotes?: string[];
  /** How `needs_you.confirm` ends for an item, by item id, when it does not
   * end accepted or declined: a refused or stale outcome with its reason. */
  confirmOutcomes?: Record<
    string,
    { state: "refused" | "stale"; reason: string }
  >;
  /** The accepted own change that waits for an agent to stop, by agent id
   * (0074). None when left out. */
  pendingChanges?: Record<string, PendingChangeSeed>;
  /** Milliseconds that `notification.read_agent` waits before it answers and
   * clears the agent's item, as a slow server. Answers at once when left out. */
  readAgentDelayMs?: number;
  /** Milliseconds that `agent.task.set` waits after it publishes the task
   * event and before it answers, as a slow server. Answers at once when left
   * out. */
  setTaskDelayMs?: number;
  /** The holds the faked server keeps. None when left out. */
  holds?: Partial<HoldState>;
  /** The secrets the faked server keeps (0026). None, and an empty store,
   * when left out. */
  secrets?: SecretsSeed;
  /** How each interrupted agent resumes, by agent id. An agent left out
   * continues its session. A held agent is one of `holds`. */
  resume?: Record<string, ResumeSeed>;
  /** Milliseconds between the "checking" and the final result of a resume,
   * as a start with a real check period. Zero when left out. */
  resumeCheckMs?: number;
  /** The sweep state when the page opens (0017). "done" when left out. */
  sweep?: "running" | "done";
  /** How a wake of an asleep agent ends, by agent id, with the resume seed's
   * meaning of `canContinue`, `reason`, and `outcome`. An agent left out
   * continues its session. */
  wake?: Record<string, ResumeSeed>;
  /** Milliseconds between the "checking" and the final result of a wake, as a
   * start with a real check period. Zero when left out. */
  wakeCheckMs?: number;
  /** Limit settings that differ from the server's defaults, by key. */
  limits?: Record<string, string>;
  /**
   * The stored `last_view` JSON text, as `settings.get` answers with it; null
   * stores none. Left out, the Office in the Isometric style with the scene
   * checked, so no speed check runs (0051 spec A12).
   */
  lastView?: string | null;
  /** Milliseconds the `last_view` read waits before it answers, as a slow
   * server. Answers at once when left out. */
  lastViewDelayMs?: number;
  /** Milliseconds the `agent.list` read waits before it answers, as an
   * office that is slow to load. Answers at once when left out. */
  agentListDelayMs?: number;
  /** Each `agent.list` read fails with this, so the office does not load.
   * It answers when left out. */
  agentListFailure?: { code: string; message: string };
  /** The git repositories the faked server knows, by their folder. A folder
   * inside one answers `agent.worktree_info` as in a repository; any other
   * folder answers as outside one (0010). */
  repositories?: Record<
    string,
    {
      base: string;
      branches: string[];
      /** False for a detached head, where `base` is the commit id. */
      baseIsBranch?: boolean;
      branchName: string;
    }
  >;
  /** What `agent.worktree_status` reads for an agent's worktree, by agent id.
   * A worktree left out has no changes and can be read. */
  worktreeStates?: Record<
    string,
    { changedFiles?: number; reachable?: boolean; ownCommits?: number }
  >;
  /** Milliseconds that every `agent.files.*` request waits before it answers,
   * as a slow office. Answers at once when left out. */
  fileViewDelayMs?: number;
  /** What `temp.list` answers for each seeded temp agent, by agent id. A temp
   * left out answers the person as creator, no parent, and zero seconds. */
  tempRows?: Record<
    string,
    Partial<Pick<TempRow, "creator_name" | "parent_name" | "run_seconds">> & {
      quiet_seconds?: number | null;
    }
  >;
  /** The finished temps that `temp.list` answers, newest first. None when left out. */
  finishedTemps?: FinishedTemp[];
  /** The schedules that `schedule.list` answers, in the wire shape (0025). */
  schedules?: Schedule[];
  /** The history of each seeded schedule, newest first, by schedule id. */
  scheduleRuns?: Record<string, RunRecord[]>;
  /** The kept changes of each seeded schedule, newest first, by schedule id. */
  scheduleChanges?: Record<string, ChangeRecord[]>;
  /** A refusal to answer with, by request type. The tree reads it too. */
  refusals?: Record<string, { code: string; message: string }>;
  /** The answer of `office.protection`; every session hidden by default. */
  protection?: { state: string; reason: string | null };
  /** Whether a shared OpenCode service runs beside the sessions; none by default. */
  hasSharedService?: boolean;
}

export interface MockCoreOptions {
  initialState: ConnectionState;
  /** The theme that the Tauri window reports at launch. None reports none. */
  windowTheme?: "light" | "dark";
  /** Makes "open_attachment_copy" fail, as a core that refuses the bytes. */
  attachmentCopyRefusal?: { code: string; message: string };
  /** The files that the core of Linux knows of the last drop, with their text,
   * or with null for one that it cannot read. */
  droppedFiles?: Array<{ name: string; text: string | null }>;
  /** Makes "set_app_icon" fail, as a system that keeps its icon (0071/FR-009). */
  appIconRefused?: boolean;
  /**
   * The Office light that the window starts with (0092/D10). "day" is the
   * default, so a test does not meet the night look when the CI clock is in
   * the night. A value is written only while nothing is saved, so a reload
   * keeps a pick; `null` saves nothing, which is "Follow the time of day".
   */
  officeLight?: "follow" | "day" | "night" | null;
  /**
   * The stored text of `setup_state` (0078 D13). A setup that is done when
   * left out, so an empty office shows no wizard; "" is not started.
   */
  setupState?: string;
  /** What `agent.cli_check` answers (0078); signed in when left out. */
  cliCheck?: { outcome: string; reason?: string };
  /** What each preset answers to `agent.model_list` (0103). */
  modelLists?: Record<string, ModelListSeed>;
  /** The office that the faked server holds. It starts empty. */
  office?: OfficeSeed;
  /** What "start_server" answers with. When it succeeds the state becomes
   * `stateAfterStart`. */
  startServer?:
    | { outcome: "ok"; stateAfterStart: ConnectionState }
    | { outcome: "fail"; code: string; message: string };
  /** Milliseconds that "start_server" waits before it answers, as a server
   * that takes its time to start. Answers at once when left out. */
  startDelayMs?: number;
  /** Milliseconds that "agent.stop" waits before it answers, as a CLI that
   * takes its time to end. Answers at once when left out. */
  stopDelayMs?: number;
  /** The first "hierarchy.tree" read fails with this, so the failed state
   * and its retry can be tested. Later reads answer the office. */
  hierarchyTreeFailure?: { code: string; message: string };
  /** The save and open dialogs of the template files (0009 D6). */
  templateFiles?: TemplateFilesOptions;
  /** The office export and import (0061). */
  officeBackup?: OfficeBackupOptions;
  /** The CEO guide (0073). The default guide, read-only, when left out. */
  ceoGuide?: CeoGuideOptions;
  /** System prompt requests that fail, until `clearSystemPromptFailures`. */
  systemPromptFailures?: SystemPromptFailures;
  /** The folder dialog's answers, one per "pick_folder", in order. A dialog
   * closes without a pick once the list runs out. */
  folderPicks?: FolderPick[];
  /** What an export of a memory answers: what it wrote, a failure, or null
   * for a closed folder dialog, which is also the default (0101/FR-005). */
  memoryExport?:
    | { folder: string; file_count: number }
    | { failure: { code: string; message: string } }
    | null;
  /** True lets the OS grant the permission to notify, so each notification
   * that the webview sends shows in `calls` as `plugin:notification|notify`.
   * Left out, the browser's own notification object stays, as before. */
  osNotifications?: boolean;
  /** Why the desktop shows no notification, on the way of the Linux app (0111). */
  notificationFailure?: string | null;
  /** True makes the clipboard plugin refuse to read and write, as a system
   * without a clipboard does (0038). It works when left out. */
  clipboardRefused?: boolean;
  /** The machine name that the core reports; "test-machine" when left out. */
  machineName?: string;
  /** The app version that the build set; `MOCK_APP_VERSION` when left out (0042). */
  appVersion?: string;
  /** True makes the read of the app version fail, so the app cannot tell its
   * version (0070/D6). It answers when left out. */
  appVersionFailure?: boolean;
  /** Each `open_repository_link` call fails with this; opens when left out. */
  linkOpenFailure?: { code: string; message: string };
  /** The login item. Not registered, and registering works, when left out. */
  loginStart?: {
    registered?: boolean;
    failure?: { code: string; message: string };
    statusFailure?: { code: string; message: string };
  };
}

export interface RecordedCall {
  command: string;
  args: Record<string, unknown>;
}

/** One card of the faked board, as the server keeps it. */
export interface BoardCardRow {
  id: string;
  title: string;
  note: string;
  status: string;
  project_id: string | null;
  assignee_id: string | null;
  /** Who changed the card last: `person`, `agent`, or `office`. */
  changer_kind: "person" | "agent" | "office";
  changer_name: string | null;
  seq: number;
  version: number;
  /** Rises with every kept change, the office's clear included. */
  revision: number;
  /** Kept times in milliseconds; a card made another way keeps none. */
  created_at?: number | null;
  changed_at?: number | null;
  comment_count?: number;
  attachment_count?: number;
  request_key: string | null;
}

/** One comment of the faked board, as the server sends it. */
export interface BoardCommentRow {
  id: string;
  card_id: string;
  text: string;
  author: { kind: "person" } | { kind: "agent"; id: string; name: string };
  created_at: number;
  edited_at: number | null;
  mention_ids: string[];
}

/** One attachment of the faked board, as the server sends it. */
export interface BoardAttachmentRow {
  id: string;
  card_id: string;
  name: string;
  kind: string;
  size: number;
  author: { kind: "person" } | { kind: "agent"; id: string; name: string };
  created_at: number;
  missing: boolean;
}

/** One activity entry of the faked board, with the card that holds it. */
export interface BoardActivityRow {
  id: number;
  card_id: string;
  kind: string;
  old_value: string | null;
  new_value: string | null;
  actor: { kind: string; name?: string };
  at: number;
}

/** One confirmation entry of `needs_you.list`, as the server sends it (0074). */
export interface ConfirmationSeed {
  kind: "confirmation";
  item_id: string;
  asker_id: string;
  asker_name: string;
  action: string;
  state: "open" | "deciding" | "accepted" | "declined" | "stale" | "refused";
  created_at: number;
  target_kind?: string;
  target_id?: string;
  target_name?: string;
  expected_agent_ids?: string[];
  expected_temp_ids?: string[];
  expected_team_ids?: string[];
  expected_team_id?: string | null;
  expected_memory_entries?: number | null;
  secret_name?: string | null;
  shown_command?: string | null;
  shown_folder?: string | null;
  command_mark?: "none" | "changed_by_agent" | "never_approved";
  folder_mark?: "none" | "changed_by_agent" | "never_approved";
  mark_detail?: string | null;
  new_command?: string | null;
  current_folder?: string | null;
  new_folder?: string | null;
  reason?: string | null;
  document?: DocumentSeed | null;
}

/** The `document` object of an item as the server sends it (0107). */
export interface DocumentSeed {
  id: string;
  name: string;
  format: "markdown" | "html";
  size: number;
  copied_at: number;
}

/** What a report of the faked office can carry beside its text. */
export interface ReportAttachments {
  choices?: string[];
  document?: { name: string; content: string };
}

/** The answer of `agent.pending_change` (0074). */
export interface PendingChangeSeed {
  pending_command: string | null;
  pending_folder: string | null;
}

/** One `settings.set` invoke, as the mock records it beside `calls`. */
export interface RecordedSetting {
  key: string;
  value: unknown;
}

/** One `notification.list` entry, as the 0003 contract carries it. */
export interface NotificationSeed {
  id: string;
  agent_id: string;
  agent_name: string;
  event:
    | "exited"
    | "failed"
    | "waiting_for_input"
    | "bell"
    | "auto_hold"
    | "resume_hold"
    | "leftover_kept"
    | "waiting_entries_lost"
    | "report";
  detail?: string | null;
  created_at: number;
  read_at: number | null;
}

/** A code editor program that the mock core does not find (0043). */
export const MISSING_EDITOR = "missing-editor";

declare global {
  interface Window {
    __mockCore: {
      push(state: ConnectionState): void;
      /** Sends a server event to the webview, as the core forwards it. */
      pushEvent(event: ServerEvent): void;
      /** Changes a text file of the file view on disk; null deletes it. */
      writeFile(path: string, text: string | null): void;
      /** From now on every file view request waits this long before it answers. */
      delayFileView(ms: number): void;
      /** From now on a shared OpenCode service runs, or none does (0116). */
      setSharedService(isRunning: boolean): void;
      /** The office reads another folder for the agent from now on (0097). */
      setFilesRoot(root: string): void;
      /**
       * From now on `agent.files.changes` answers these files, as the agent's
       * writes would change them; `diffs` sets the text of a diff by path.
       */
      setChanges(files: ChangedFile[], diffs?: Record<string, string>): void;
      /** The files that the comparison of this agent with its base answers from now on. */
      setComparedFiles(agentId: string, files: ChangedFile[]): void;
      /** The last commit of the changes answer is now this id (0091/D15). */
      setHead(commitId: string): void;
      /** The faked first-run setup of 0078. */
      setup: {
        /** What another start of this office would find. */
        kept(): {
          setupState: string;
          agents: Agent[];
          projects: Project[];
          hierarchy: HierarchyTree;
        };
        /** Another window stores a setup state, and its event is sent. */
        storeElsewhere(setupState: string): void;
        /** The next CLI checks end with this. */
        setCliCheck(check: { outcome: string; reason?: string }): void;
        /** The next request of this kind is refused with the message. */
        refuseNext(kind: string, message: string): void;
      };
      /** The faked model lists of 0103. */
      modelLists: {
        /** The program of the preset answers this from now on. */
        set(preset: string, answer: ModelListSeed): void;
        /** Every held answer arrives. */
        release(): void;
      };
      /** The faked references queue of 0091. */
      references: {
        /** The office ends the first waiting references entry of the agent: it leaves the queue and the settled event is sent. */
        settle(agentId: string, outcome: string, reason?: string | null): void;
        /** The office queues the next message, but the connection goes before its answer. */
        loseNextAnswer(): void;
      };
      /** Sends a binary terminal frame: kind 1 snapshot, 2 output, 3 dropped. */
      pushTerminalFrame(kind: number, agentId: string, text: string): void;
      /** Another window edits the schedule's text: its version rises and its event is sent. */
      changeScheduleElsewhere(scheduleId: string): void;
      /** Another window renames a team: the tree changes and its event is sent. */
      renameTeamElsewhere(teamId: string, name: string): void;
      /** The person's other window changes how many entries a memory holds. */
      setMemoryEntryCount(id: string, count: number): void;
      /** The delete questions that hold their memory now, by the id of it. */
      openDeleteQuestions(): string[];
      /** Another window deletes a team; its agents lose their team. */
      deleteTeamElsewhere(teamId: string): void;
      /** Another window moves an agent into a team as a member. */
      moveAgentElsewhere(agentId: string, teamId: string): void;
      /** The faked board: what a person's other window does, and the next outcomes. */
      board: {
        /** The cards now held, in board order, with their notes. */
        cards(): BoardCardRow[];
        /** The comments now kept on a card, oldest first. */
        comments(cardId: string): BoardCommentRow[];
        /** The activity entries now kept on a card, newest first. */
        activity(cardId: string): BoardActivityRow[];
        /** The attachments now kept on a card, oldest first. */
        attachments(cardId: string): BoardAttachmentRow[];
        /** An agent attaches a text file to a card: its events are sent. Returns the id. */
        attachAsAgent(
          cardId: string,
          agentName: string,
          name: string,
          text: string,
        ): string;
        /** An agent got a copy of an attachment: its activity entry is sent. */
        copyAsAgent(cardId: string, agentName: string, name: string): void;
        /** An agent comments on a card: its event is sent. Returns the id. */
        commentAsAgent(cardId: string, agentName: string, text: string): string;
        /** Another window of the person comments on a card. Returns the id. */
        commentElsewhere(cardId: string, text: string): string;
        /** Another window deletes a comment: its events are sent. */
        deleteCommentElsewhere(commentId: string): void;
        /** Another window moves a card: the card changes and its event is sent. */
        moveElsewhere(cardId: string, status: string): void;
        /** An agent changes a card: its changer is that agent, and its event is sent. */
        changeAsAgent(
          cardId: string,
          agentName: string,
          changes: {
            title?: string;
            note?: string;
            status?: string;
            projectId?: string | null;
            assigneeId?: string | null;
          },
        ): void;
        /** An agent deletes a card: the delete event names the agent. */
        deleteAsAgent(cardId: string, agentName: string): void;
        /** Another window deletes a card. */
        deleteElsewhere(cardId: string): void;
        /** A card is deleted and no event reaches this window: a lost event. */
        deleteUnseen(cardId: string): void;
        /** An agent adds a card: its changer is that agent, and its event is sent. */
        createAsAgent(agentName: string, title: string, status: string): string;
        /** What a second window did: the card as that window kept it replaces
         * the card here, and its event is sent. */
        receive(row: BoardCardRow): void;
        /** Another window deletes an agent or a project: the office clears the
         * links of the cards that named it, as the real server does. */
        deleteAgentElsewhere(agentId: string): Promise<void>;
        deleteProjectElsewhere(projectId: string): Promise<void>;
        /** Another window renames a project (0040/FR-005). */
        renameProjectElsewhere(projectId: string, name: string): Promise<void>;
        /** Another window gives a project another folder (0097). */
        moveProjectElsewhere(projectId: string, folder: string): Promise<void>;
        /** Another window ends a temp: the office clears its cards' assignee. */
        endTempElsewhere(agentId: string): Promise<void>;
        /** Another window adds a card: the card exists and its event is sent. */
        addElsewhere(title: string, status: string): string;
        /** The next create or move answers with this failure and changes nothing. */
        failNext(code: string, message: string): void;
        /** The next create or move never answers and changes nothing. */
        hangNext(): void;
        /** The next create or move is kept, but its answer never arrives. */
        loseAnswerNext(): void;
        /** The next `board.list` never answers: a server that hangs. */
        hangListNext(): void;
        /** The next create or move is kept, but neither its answer nor its event arrives. */
        loseAnswerAndEventNext(): void;
        /** The next create or move answers after this many milliseconds. */
        delayNext(ms: number): void;
        /** The next change is kept and its event sent at once, and its answer
         * arrives after this many milliseconds. */
        delayAnswerNext(ms: number): void;
        /** The next `board.get` is read now and answers after this many
         * milliseconds, so what arrives meanwhile is not in its answer. */
        delayGetNext(ms: number): void;
        /** Another window changes the card just before the next move, unseen. */
        conflictNext(): void;
      };
      /** Hooks of the agent archive (0044). */
      archive: {
        /** The stop of this agent fails: an archive of a set that holds it answers `refused` `stop_failed` and changes nothing. */
        failStopOf(agentId: string): void;
        /** The stop of this agent works again. */
        healStopOf(agentId: string): void;
        /** The next archive or restore answers `conflict` with the current set and changes nothing, as if another window had changed the set. */
        staleNext(): void;
        /** Another window archives the agent with the set that it computes. */
        archiveElsewhere(agentId: string): Promise<void>;
        /** Another window restores the archived agent with the set that it computes. */
        restoreElsewhere(agentId: string): Promise<void>;
        /** Another window deletes the archived agent permanently. */
        deleteElsewhere(agentId: string): Promise<void>;
      };
      /** The faked waiting lists of 0058, one queue per agent. */
      waiting: {
        /** Appends an entry to the queue; its event is sent. Returns its id. */
        add(agentId: string, seed: WaitingSeed): string;
        /** The office begins to type the head entry. */
        beginTyping(agentId: string): void;
        /** The office has typed the head entry: it leaves the queue. */
        take(agentId: string): void;
        /** Sets the reason of the head entry while it is not being typed. */
        setHeadReason(agentId: string, reason: WaitingReason): void;
        /** Another window changes the text of an entry: its version rises. */
        editElsewhere(agentId: string, entryId: string, text: string): void;
        /** The next request of this kind is refused with this error. */
        refuseNext(request: string, code: string, message: string): void;
        /** The texts of the queue, in order. */
        texts(agentId: string): string[];
        /** The entry ids of the queue, in order. */
        ids(agentId: string): string[];
      };
      /** The faked wake on directive of 0059: the office wakes an asleep agent for a waiting entry. */
      directiveWake: {
        /** The wake is claimed: the stage is waking, and the head entry waits for it. Unannounced, no event is sent, as for a window that opened after it. */
        begin(agentId: string, isAnnounced?: boolean): void;
        /** The CLI started: the stage is checking and the agent works. */
        check(agentId: string): void;
        /** The wake ends with a final result: `continued`, `not_continued` with its reason, or `no_longer_asleep`. */
        end(agentId: string, result: string, reason?: string): void;
      };
      /** The answer states of Needs you items that only the server reaches (0055). */
      answers: {
        /** Sets fields of the item's answer, for example `not_delivered` or a wake result. Its event is sent. */
        set(agentId: string, fields: Partial<ItemAnswer>): void;
        /** The office submits the answer: the entry leaves the queue and the item leaves Needs you. */
        submit(agentId: string): void;
      };
      /** Replaces the tree that `hierarchy.tree` answers with. */
      setHierarchy(tree: HierarchyTree): void;
      /** Confirmation items of agents, as the server keeps them (0074). */
      confirmations: {
        /** A new item is asked; `needs_you.changed` follows. */
        add(entry: ConfirmationSeed): void;
        /** An item goes by itself, for example decided in another window. */
        remove(itemId: string): void;
        /** From now on a decision is kept, and its answer waits for the release. */
        holdAnswers(): void;
        releaseAnswers(): void;
      };
      /**
       * Structure changes that an agent makes, as the server applies and
       * announces them without a request of the window (0074). Each sends
       * the events that tell every window.
       */
      agentMade: {
        project(name: string, folder: string): string;
        /** Makes a team, with a new lead unless it is null; answers the team id. */
        team(name: string, leadName: string | null): string;
        /** Gives a team without a lead a new one; answers the lead id. */
        lead(teamId: string, name: string): string;
        /** Adds a new member to a team; answers the member id. */
        member(teamId: string, name: string): string;
      };
      /** Sends one `agent.line` frame, as the line bridge does (0003). */
      pushAgentLine(agentId: string, line: string): void;
      /** Gives or takes the system focus of the window, which the attention rule reads. */
      setWindowFocus(isFocused: boolean): void;
      /** Sends the window's theme event, as the Tauri window reports a system change. */
      pushThemeChanged(theme: "light" | "dark"): void;
      appWindow: {
        state(): {
          hasUnsavedText: boolean;
          confirmations: number;
          closes: number;
        };
        requestClose(): void;
      };
      /** Taps an OS notification of the agent, as the notification plugin reports it. */
      pushNotificationTap(agentId: string): void;
      /** Makes the desktop refuse each notification with this reason, or show them again. */
      setNotificationFailure(reason: string | null): void;
      /** Creates one notification, as the bridge does, with its event. */
      notify(
        agentName: string,
        agentId: string,
        event: string,
        detail?: string,
      ): void;
      /**
       * An attention event, as the server sees it: the notification is
       * created and announced, then the agent's Needs you item is recorded or
       * updated and `needs_you.changed` follows (0008 D3).
       */
      attention(
        agentId: string,
        kind: NeedsYouKind,
        detail?: string,
        firstEventAt?: number,
      ): void;
      /**
       * An agent sends a report, as the server records it (0015): a
       * "report" notification (none while the agent has an unread one) and a
       * Needs you item that holds the report text.
       */
      report(
        agentId: string,
        reportKind: string,
        text: string,
        firstEventAt?: number,
      ): void;
      /** The office puts an agent on hold by itself, as a limit does (0007). */
      autoHold(agentId: string, limitName: string): void;
      /** The office changes the keep-awake state of a CEO and sends `keep_awake.changed` (0088). */
      pushKeepAwakeState(
        agentId: string,
        keepAwakeState: KeepAwakeState | null,
      ): void;
      /** Sets the sweep state and sends `office.sweep`, as the server does (0017). */
      setSweep(state: "running" | "done"): void;
      /** The office sets the status of an agent, as a start or a wake does: its status event is sent. */
      setAgentStatus(agentId: string, status: string): void;
      /** Adds one action record entry of the agent, as the server writes it. */
      recordAction(
        agentId: string,
        action: string,
        actor: string,
        detail: string | null,
      ): void;
      /** The briefing of an agent changes (0068): its answer now holds these
       * fields, and the event that names the agent is sent. */
      setBriefing(agentId: string, changes: Partial<BriefingView>): void;
      /** Another window changes the system prompt of an agent (0079): the
       * event that names the agent is sent. */
      setSystemPrompt(agentId: string, changes: SystemPromptSeed): void;
      /** The system prompt requests of the seed succeed from now on. */
      clearSystemPromptFailures(): void;
      /** The text on the system clipboard, as the clipboard plugin sees it. */
      readClipboard(): string;
      /** Puts text on the system clipboard, as another app does. */
      writeClipboard(text: string): void;
      calls: RecordedCall[];
      /** Every `settings.set` invoke, oldest first, beside `calls`. */
      settings: RecordedSetting[];
    };
  }
}

/** The options with the seeded folder of the file view (0016). */
type SeededMockCore = MockCoreOptions & {
  files: FileFixture;
  missingEditor: string;
  roleTexts: typeof ROLE_TEXTS;
};

/** The app version of the mock build when a test sets none (0042). */
export const MOCK_APP_VERSION = "0.1.0";

/** A stored result of the scene's speed check (0051 data model). */
export interface StoredSceneCheck {
  result: "available" | "unavailable";
  reason: "cannot_start" | "too_slow" | null;
  app_version: string;
}

/** A check that passed on the app version, so no speed check runs (0051 spec A12). */
export function checkedAvailable(
  appVersion = MOCK_APP_VERSION,
): StoredSceneCheck {
  return { result: "available", reason: null, app_version: appVersion };
}

/** A check that failed on the app version with the given reason (0051 spec A12). */
export function checkedUnavailable(
  reason: "cannot_start" | "too_slow",
  appVersion = MOCK_APP_VERSION,
): StoredSceneCheck {
  return { result: "unavailable", reason, app_version: appVersion };
}

/**
 * The stored `last_view` of a window on the Office view. A null check leaves
 * the field out, as an app from before 0051 stored it; `legacyStyle` writes
 * the `office_style` that an app from before 0070 stored (0070/FR-001).
 */
export function storedOfficeView(
  sceneCheck: StoredSceneCheck | null = checkedAvailable(),
  { legacyStyle }: { legacyStyle?: unknown } = {},
): string {
  return JSON.stringify({
    project: null,
    agent: null,
    terminal_open: false,
    view: "office",
    agent_tab: "terminal",
    ...(legacyStyle === undefined ? {} : { office_style: legacyStyle }),
    ...(sceneCheck === null ? {} : { scene_check: sceneCheck }),
  });
}

/**
 * Stands in for the Tauri IPC the webview talks to, so the real client code
 * runs against a scripted core. The mock never holds a token, as the real
 * webview does not either.
 */
export async function installMockCore(
  page: Page,
  options: MockCoreOptions,
): Promise<void> {
  const appVersion = options.appVersion ?? MOCK_APP_VERSION;
  const seeded: SeededMockCore = {
    ...options,
    office:
      options.office === undefined
        ? undefined
        : {
            ...options.office,
            lastView:
              options.office.lastView === undefined
                ? storedOfficeView(checkedAvailable(appVersion))
                : options.office.lastView,
          },
    appVersion,
    files: buildFileFixture(),
    missingEditor: MISSING_EDITOR,
    roleTexts: ROLE_TEXTS,
  };
  // No test reaches the internet: the About view's release check gets "no
  // release" unless a test routes its own answer after this one (0042).
  await page.route(LATEST_RELEASE_API_URL, (route) =>
    route.fulfill({
      status: 404,
      headers: { "access-control-allow-origin": "*" },
      json: { message: "Not Found" },
    }),
  );
  const officeLight =
    options.officeLight === undefined ? "day" : options.officeLight;
  if (officeLight !== null) {
    await page.addInitScript(
      ({ key, value }) => {
        try {
          if (window.localStorage.getItem(key) === null) {
            window.localStorage.setItem(key, value);
          }
        } catch {
          // A window without storage keeps the default look.
        }
      },
      { key: OFFICE_LIGHT_KEY, value: JSON.stringify({ officeLight }) },
    );
  }
  await page.addInitScript((mock: SeededMockCore) => {
    const callbacks = new Map<number, (message: unknown) => void>();
    const nextIndex = new Map<number, number>();
    const stateChannels: number[] = [];
    const eventChannels: number[] = [];
    const notificationActionChannels: number[] = [];
    const notificationClickChannels: number[] = [];
    const terminalChannels: number[] = [];
    const themeHandlers: number[] = [];
    // The shell's side of a window close with unsaved text (0104).
    const closeHandlers: number[] = [];
    const appWindow = { hasUnsavedText: false, confirmations: 0, closes: 0 };
    const decisionAnswers = { gate: Promise.resolve(), release: () => {} };
    const calls: RecordedCall[] = [];
    const settings: RecordedSetting[] = [];
    let clipboardText = "";
    // The limits of the contract, with the server's defaults (0007).
    const LIMIT_DEFAULTS: Record<string, string> = {
      limit_directives_per_agent: "10",
      limit_directives_per_target: "3",
      limit_creates_per_agent: "5",
      limit_lifecycle_per_agent: "10",
      limit_reports_per_agent: "5",
      limit_secret_reads_per_agent: "20",
      limit_board_changes_per_agent: "20",
      limit_schedule_changes_per_agent: "10",
    };
    const LIMIT_INVALID =
      "invalid: a limit is a whole number of at least 1 and at most 1000";
    // The idle sleep setting of 0018: "0" is off, else 5 to 1440 minutes.
    const IDLE_SLEEP_KEY = "idle_sleep_minutes";
    const DEPENDENCY_LINKS_KEY = "worktree_dependency_links";
    const DEPENDENCY_LINKS_INVALID = "worktree_dependency_links is on or off";
    const HOOK_STATUS_KEY = "hook_status";
    const HOOK_STATUS_INVALID = "hook_status is on or off";
    const AGENTS_MANAGE_SCHEDULES_KEY = "agents_manage_schedules";
    const AGENTS_MANAGE_SCHEDULES_INVALID =
      "agents_manage_schedules is on or off";
    const AGENTS_EDIT_DEFINITIONS_KEY = "agents_edit_definitions";
    const AGENTS_EDIT_DEFINITIONS_INVALID =
      "agents_edit_definitions is on or off";
    const AGENTS_CHANGE_STRUCTURE_KEY = "agents_change_structure";
    const AGENTS_CHANGE_STRUCTURE_INVALID =
      "agents_change_structure is on or off";
    /** What `settings.get` answers for a key nobody stored. */
    const SETTING_DEFAULTS: Record<string, string> = {
      [IDLE_SLEEP_KEY]: "0",
      [DEPENDENCY_LINKS_KEY]: "on",
      [HOOK_STATUS_KEY]: "on",
      [AGENTS_MANAGE_SCHEDULES_KEY]: "on",
      [AGENTS_EDIT_DEFINITIONS_KEY]: "on",
      [AGENTS_CHANGE_STRUCTURE_KEY]: "on",
    };
    const IDLE_SLEEP_INVALID =
      "idle_sleep_minutes is 0 (off) or a whole number of minutes from 5 to 1440";
    // The temp settings of 0020, with their ranges and refusal texts.
    const TEMP_SETTING_RULES: Record<
      string,
      { fallback: string; min: number; max: number; refusal: string }
    > = {
      temp_cap: {
        fallback: "8",
        min: 1,
        max: 100,
        refusal: "temp_cap is a whole number from 1 to 100",
      },
      schedule_cap: {
        fallback: "50",
        min: 1,
        max: 200,
        refusal: "schedule_cap is a whole number from 1 to 200",
      },
      limit_schedules_per_agent: {
        fallback: "10",
        min: 1,
        max: 50,
        refusal: "limit_schedules_per_agent is a whole number from 1 to 50",
      },
      limit_structure_changes_per_agent: {
        fallback: "20",
        min: 1,
        max: 100,
        refusal:
          "limit_structure_changes_per_agent is a whole number from 1 to 100",
      },
      limit_memory_writes_per_agent: {
        fallback: "20",
        min: 1,
        max: 100,
        refusal:
          "limit_memory_writes_per_agent is a whole number from 1 to 100",
      },
      temp_idle_minutes: {
        fallback: "30",
        min: 5,
        max: 1440,
        refusal:
          "temp_idle_minutes is a whole number of minutes from 5 to 1440",
      },
    };
    const NO_LONGER_ASLEEP = "the agent is no longer asleep";
    let nextCallbackId = 1;
    let current = mock.initialState;
    let loginStartRegistered = mock.loginStart?.registered ?? false;
    const folderPicks = [...(mock.folderPicks ?? [])];
    let hierarchyTreeFailedOnce = false;

    const send = (channelId: number, message: unknown) => {
      const index = nextIndex.get(channelId) ?? 0;
      nextIndex.set(channelId, index + 1);
      callbacks.get(channelId)?.({ index, message });
    };
    const push = (state: ConnectionState) => {
      current = state;
      stateChannels.forEach((id) => send(id, state));
    };

    // The files of attachments (0090/FR-010): the kind of an allowed name, the
    // first bytes that each checked kind needs, and base64 of bytes.
    const ATTACHMENT_EXTENSIONS: Record<string, string> = {
      png: "png",
      jpg: "jpeg",
      jpeg: "jpeg",
      gif: "gif",
      webp: "webp",
      pdf: "pdf",
      zip: "zip",
      txt: "text",
      md: "text",
      log: "text",
      csv: "text",
      json: "text",
      yaml: "text",
      yml: "text",
      toml: "text",
      diff: "text",
      patch: "text",
    };
    const ATTACHMENT_SIGNATURES: Record<string, string> = {
      png: "\x89PNG\r\n\x1a\n",
      jpeg: "\xff\xd8\xff",
      gif: "GIF89a",
      pdf: "%PDF-",
      webp: "RIFF\0\0\0\0WEBP",
    };
    const TINY_PNG_BASE64 =
      "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    /** As the server reads them, for ids that no bracket or escape splits. The
     * mock keeps the id of a gone agent too, as a comment of before its delete
     * does. */
    const mentionedAgentIds = (text: string): string[] => [
      ...new Set(
        [...text.matchAll(/\[@[^\]]*\]\(mention:([^)]+)\)/g)].map(
          (match) => match[1],
        ),
      ),
    ];
    const attachmentKindOf = (name: string): string | null => {
      const dot = name.lastIndexOf(".");
      if (dot <= 0) return null;
      return ATTACHMENT_EXTENSIONS[name.slice(dot + 1).toLowerCase()] ?? null;
    };
    const base64OfBytes = (bytes: Uint8Array): string => {
      let text = "";
      for (let start = 0; start < bytes.length; start += 0x8000) {
        text += String.fromCharCode(...bytes.subarray(start, start + 0x8000));
      }
      return btoa(text);
    };
    const attachmentSeedBytes = (kind: string, text?: string): Uint8Array => {
      if (text !== undefined) return new TextEncoder().encode(text);
      if (kind === "png") {
        return Uint8Array.from(atob(TINY_PNG_BASE64), (c) => c.charCodeAt(0));
      }
      const signature = ATTACHMENT_SIGNATURES[kind] ?? "seed";
      return Uint8Array.from(signature + " seeded file", (c) =>
        c.charCodeAt(0),
      );
    };
    const office = {
      agents: structuredClone(mock.office?.agents ?? []),
      /** The archived agents, each with its mark (0044). */
      archivedAgents: structuredClone(mock.office?.archivedAgents ?? []),
      /** The teams that an archive took with their lead (0044). */
      archivedTeams: [] as ArchivedTeamRow[],
      archiveStopFailures: new Set<string>(),
      isArchiveStaleNext: false,
      projects: structuredClone(mock.office?.projects ?? []),
      sessions: structuredClone(mock.office?.sessions ?? {}),
      /** The program and folder that each session started under (0037). */
      sessionOrigins: {} as Record<string, { program: string; folder: string }>,
      additions: structuredClone(mock.office?.additions ?? {}),
      briefings: structuredClone(mock.office?.briefings ?? {}),
      briefingFailuresLeft: mock.office?.briefingFailures ?? 0,
      systemPrompts: structuredClone(mock.office?.systemPrompts ?? {}),
      systemPromptFailures: structuredClone(mock.systemPromptFailures ?? {}),
      /** The 0002 hierarchy shape, kept in step with the agents. */
      hierarchy: structuredClone(mock.office?.hierarchy ?? null),
      memoryEntryCounts: { ...mock.office?.memoryEntryCounts },
      /** The open delete questions, each with the id of its memory. */
      deleteQuestions: new Map<string, string>(),
      actions: structuredClone(mock.office?.actions ?? []) as ActionEntry[],
      notifications: structuredClone(mock.office?.notifications ?? []),
      needsYou: structuredClone(mock.office?.needsYou ?? []),
      confirmations: structuredClone(mock.office?.confirmations ?? []),
      documents: new Map(Object.entries(mock.office?.documents ?? {})),
      drawingNotes: new Set(mock.office?.drawingNotes ?? []),
      confirmOutcomes: structuredClone(mock.office?.confirmOutcomes ?? {}),
      pendingChanges: structuredClone(mock.office?.pendingChanges ?? {}),
      templates: (mock.office?.templates ?? []).map((seed) => ({
        ...structuredClone(seed),
        updated_at: 1,
      })),
      secretStore: structuredClone(
        mock.office?.secrets?.store ?? { state: "empty" },
      ) as Record<string, unknown>,
      secretsResetNote: mock.office?.secrets?.resetNote ?? null,
      secrets: (mock.office?.secrets?.secrets ?? []).map((seed) => ({
        updated_at: 1,
        created_at: 1,
        unreadable: false,
        grants: [] as Record<string, unknown>[],
        ...structuredClone(seed),
      })),
      holds: {
        office: mock.office?.holds?.office ?? null,
        agents: structuredClone(mock.office?.holds?.agents ?? []),
      } as HoldState,
      settings: {
        ...LIMIT_DEFAULTS,
        temp_cap: TEMP_SETTING_RULES.temp_cap.fallback,
        temp_idle_minutes: TEMP_SETTING_RULES.temp_idle_minutes.fallback,
        schedule_cap: TEMP_SETTING_RULES.schedule_cap.fallback,
        ...mock.office?.limits,
        focus_shortcut: mock.office?.focusShortcut ?? "Ctrl+Shift+F12",
        code_editor: mock.office?.codeEditor ?? "",
        agent_language: mock.office?.agentLanguage ?? "",
        system_language: mock.office?.systemLanguage ?? "en",
        app_shortcuts: mock.office?.appShortcuts ?? "",
        terminal_appearance: mock.office?.terminalAppearance ?? "",
        last_view: mock.office?.lastView ?? null,
        setup_state: mock.setupState ?? '{"state":"done","step":"done"}',
      } as Record<string, string | null>,
      finishedTemps: structuredClone(mock.office?.finishedTemps ?? []),
      schedules: structuredClone(mock.office?.schedules ?? []),
      scheduleRuns: structuredClone(mock.office?.scheduleRuns ?? {}),
      scheduleChanges: structuredClone(mock.office?.scheduleChanges ?? {}),
      sweep: mock.office?.sweep ?? "done",
      nextId: 1,
      board: (mock.office?.board ?? []).map((seed, index) => ({
        id: `card-${index + 1}`,
        title: seed.title,
        note: seed.note ?? "",
        status: seed.status,
        project_id: seed.projectId ?? null,
        assignee_id: seed.assigneeId ?? null,
        changer_kind: "person",
        changer_name: null,
        seq: index + 1,
        version: 1,
        revision: 1,
        created_at: seed.createdAt ?? null,
        changed_at: seed.changedAt ?? null,
        comment_count: seed.commentCount ?? 0,
        attachment_count: seed.attachmentCount ?? 0,
        request_key: null as string | null,
      })) as BoardCardRow[],
      nextBoardId: (mock.office?.board?.length ?? 0) + 1,
      boardComments: [] as BoardCommentRow[],
      boardAttachments: [] as BoardAttachmentRow[],
      /** The file of each attachment, as base64, by attachment id. */
      attachmentFiles: new Map<string, string>(),
      /** The uploads that are open: their parts so far, as base64. */
      attachmentUploads: new Map<
        string,
        { cardId: string; name: string; size: number; parts: string[] }
      >(),
      nextAttachmentId: 1,
      nextUploadId: 1,
      boardActivity: [] as BoardActivityRow[],
      activityTrimmedCardIds: [] as string[],
      nextCommentId: 1,
      nextActivityId: 1,
      boardOutcomes: [] as BoardOutcome[],
      isConflictNext: false,
      isBoardEventLost: false,
      isBoardListHungNext: false,
      boardGetDelayMs: 0,
    };
    (mock.office?.board ?? []).forEach((seed, index) => {
      const cardId = `card-${index + 1}`;
      for (const comment of seed.comments ?? []) {
        office.boardComments.push({
          id: `comment-${office.nextCommentId++}`,
          card_id: cardId,
          text: comment.text,
          author:
            comment.authorName === undefined
              ? { kind: "person" }
              : {
                  kind: "agent",
                  id:
                    comment.authorId ??
                    `agent-${comment.authorName.toLowerCase()}`,
                  name: comment.authorName,
                },
          created_at: comment.createdAt ?? Date.now(),
          edited_at: comment.editedAt ?? null,
          mention_ids: mentionedAgentIds(comment.text),
        });
      }
      for (const attachment of seed.attachments ?? []) {
        const kind = attachmentKindOf(attachment.name) ?? "text";
        const bytes = attachmentSeedBytes(kind, attachment.text);
        const row: BoardAttachmentRow = {
          id: `attachment-${office.nextAttachmentId++}`,
          card_id: cardId,
          name: attachment.name,
          kind,
          size: bytes.length,
          author:
            attachment.authorName === undefined
              ? { kind: "person" }
              : {
                  kind: "agent",
                  id: `agent-${attachment.authorName.toLowerCase()}`,
                  name: attachment.authorName,
                },
          created_at: attachment.createdAt ?? Date.now(),
          missing: attachment.isMissing === true,
        };
        office.boardAttachments.push(row);
        if (!row.missing) {
          office.attachmentFiles.set(row.id, base64OfBytes(bytes));
        }
      }
      if (
        seed.attachments !== undefined &&
        seed.attachmentCount === undefined
      ) {
        office.board[index].attachment_count = seed.attachments.length;
      }
      for (const entry of seed.activity ?? []) {
        office.boardActivity.push({
          id: office.nextActivityId++,
          card_id: cardId,
          kind: entry.kind,
          old_value: entry.oldValue ?? null,
          new_value: entry.newValue ?? null,
          actor:
            entry.actorName === undefined
              ? { kind: "person" }
              : { kind: "agent", name: entry.actorName },
          at: entry.at ?? Date.now(),
        });
      }
      if (seed.isActivityTrimmed === true) {
        office.activityTrimmedCardIds.push(cardId);
      }
      if (seed.comments !== undefined && seed.commentCount === undefined) {
        office.board[index].comment_count = seed.comments.length;
      }
    });
    for (const team of mock.office?.archivedTeams ?? []) {
      office.archivedTeams.push({
        created_at: 1,
        ...structuredClone(team),
      });
    }
    for (const agent of office.archivedAgents) {
      agent.status = "stopped";
      office.additions[agent.id] ??= {
        flags: [],
        env: [],
        startup_prompt: null,
        updated_at: 1,
        applies_next_session: false,
      };
    }
    for (const agent of office.agents) {
      // Seeded roles and teams answer as given, or as no role at all, so
      // every existing seed keeps its old shape.
      agent.role ??= null;
      agent.team ??= null;
      office.additions[agent.id] ??= {
        flags: [],
        env: [],
        startup_prompt: null,
        updated_at: 1,
        applies_next_session: false,
      };
    }

    // What `office.export.prepare` answers when a test names no export.
    const DEFAULT_PREPARED_EXPORT: Record<string, unknown> = {
      export_id: "export-1",
      size_bytes: 2048,
      notice: {
        not_held: ["secrets and their grants"],
        environment_values_emptied: 0,
        placeholders_made_nameless: 0,
        written_as_is: ["flags"],
      },
      counts: { agents: 1, projects: 0 },
    };

    const pushEvent = (event: ServerEvent) => {
      eventChannels.forEach((id) => send(id, event));
    };
    // The 0003 line event, as the line bridge sends it.
    const pushAgentLine = (agentId: string, line: string) => {
      pushEvent({ type: "agent.line", agent_id: agentId, line });
    };
    // The 0003 notification event, as the notification bridge sends it.
    const pushNotificationCreated = (notification: NotificationSeed) => {
      pushEvent({ type: "notification.created", notification });
    };
    // The contract's frame: 1 byte kind, 16 bytes agent UUID, then the payload.
    const pushTerminalFrame = (kind: number, agentId: string, text: string) => {
      const uuid = agentId.replaceAll("-", "").match(/../g) ?? [];
      const payload = new TextEncoder().encode(text);
      const frame = new Uint8Array(17 + payload.length);
      frame[0] = kind;
      frame.set(
        uuid.map((byte) => Number.parseInt(byte, 16)),
        1,
      );
      frame.set(payload, 17);
      terminalChannels.forEach((id) => send(id, frame.buffer));
    };
    const refuse = (
      code: string,
      message: string,
      fields?:
        | { field: string; rule: string; message: string }[]
        | { cap: number }[]
        | { current: unknown }
        | { memory_entry_count: number }
        | { agent_ids: string[]; temp_ids: string[]; team_ids: string[] }
        | { reason: string; agent_ids?: string[] },
    ): never => {
      throw fields === undefined
        ? { code, message }
        : { code, message, fields };
    };
    /** Refuses a delete that does not name the memory entries it takes now. */
    const refuseOtherMemoryCount = (id: string, expected: unknown): void => {
      const count = office.memoryEntryCounts[id] ?? 0;
      if (Number(expected ?? 0) === count) return;
      refuse("conflict", `conflict: the memory has ${count} entries now`, {
        memory_entry_count: count,
      });
    };
    // The CEO guide of 0073, as the office answers its three requests.
    const GUIDE_DEFAULT_TEXT =
      mock.ceoGuide?.defaultText ??
      "The default CEO guide of the mock office.\n\nIt teaches the office.";
    const GUIDE_MAX_CHARS = 4000;
    let guideCustom: string | null = mock.ceoGuide?.customText ?? null;
    /** The values that `secret.set` got, which the office replaces in the
     * texts for the agents (0096). */
    const secretValues = new Map<string, string>();
    const withPlaceholders = (text: string): string =>
      [...secretValues].reduce(
        (replaced, [name, value]) =>
          replaced.replaceAll(value, `[secret ${name}]`),
        text,
      );
    let guideHasNewerDefault = mock.ceoGuide?.hasNewerDefault ?? false;
    let guideSavedAt: number | null = guideCustom === null ? null : 1;
    const guideView = () => ({
      source: guideCustom === null ? "default" : "custom",
      text: guideCustom ?? GUIDE_DEFAULT_TEXT,
      length: [...(guideCustom ?? GUIDE_DEFAULT_TEXT)].length,
      saved_at: guideSavedAt,
      has_newer_default: guideCustom !== null && guideHasNewerDefault,
      default_text: GUIDE_DEFAULT_TEXT,
    });
    /** The rule of a save that a text breaks (0073/FR-005), or null. */
    const guideRule = (text: string): string | null => {
      const isForbidden = (character: string): boolean => {
        const code = character.codePointAt(0) ?? 0;
        return (
          (code <= 0x1f && code !== 0x0a) || (code >= 0x7f && code <= 0x9f)
        );
      };
      if ([...text].some(isForbidden)) {
        return "A guide holds line breaks and no other control character";
      }
      if ([...text].length > GUIDE_MAX_CHARS) {
        return "A guide has at most 4,000 characters";
      }
      return text.trim() === "" ? "A guide cannot be blank" : null;
    };
    let idSerial = 0;
    /** The ids of the events and reports that an item carries (0055). */
    const nextId = (prefix: string) => `${prefix}-${++idSerial}`;
    const emptyAnswer = (): ItemAnswer => ({
      offered: false,
      state: "none",
      reason: null,
      undelivered_text: null,
      place: null,
      wait_reason: null,
      waits_for_wake: false,
      wake_result: null,
      quoted: null,
    });
    /** The name rule of a rename (0040/FR-005): 1 to 64 characters after
     * the trim, unique without regard to case. */
    const refuseTakenName = (
      name: string,
      otherNames: string[],
      takenMessage: string,
    ): void => {
      const failure = (rule: string, message: string): never =>
        refuse("invalid", message, [{ field: "name", rule, message }]);
      if (name === "") failure("empty", "the name must not be empty");
      if ([...name].length > 64) {
        failure("too_long", "the name must be at most 64 characters");
      }
      const key = name.toLowerCase();
      if (otherNames.some((other) => other.toLowerCase() === key)) {
        failure("taken", takenMessage);
      }
    };
    /** One new notification row, as the bridge makes it, with its event. */
    const createNotification = (
      agent: Agent,
      event: NotificationRow["event"],
      detail: string | null = null,
    ): NotificationRow => {
      const row: NotificationRow = {
        id: `notification-${office.nextId++}`,
        agent_id: agent.id,
        agent_name: agent.name,
        event,
        detail,
        created_at: Date.now(),
        read_at: null,
      };
      office.notifications.unshift(row);
      pushEvent({ type: "notification.created", notification: row });
      return row;
    };
    /** Marks one agent's unread rows read, as `notification.read_agent` does. */
    const readAgentRows = (agentId: string) => {
      for (const row of office.notifications) {
        if (row.agent_id === agentId && row.read_at === null) {
          row.read_at = Date.now();
        }
      }
    };
    // The group of the contract's order: failed, then the agents that wait,
    // then exited.
    const needsYouRank = (kind: string) =>
      kind === "failed" ? 0 : kind === "exited" ? 2 : 1;
    const nameOf = (agentId: string) =>
      office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
    /** The items in the FR-003 order: group, longest wait, then name. */
    const orderedNeedsYou = (): NeedsYouItem[] =>
      structuredClone(
        office.needsYou
          .map((item) => {
            // A seeded item has no event id yet; it keeps the one it gets.
            item.event_id ??= nextId("event");
            return { ...item, answer: shownAnswer(item) };
          })
          .sort(
            (first, second) =>
              needsYouRank(first.kind) - needsYouRank(second.kind) ||
              first.first_event_at - second.first_event_at ||
              nameOf(first.agent_id).localeCompare(nameOf(second.agent_id)),
          ),
      );
    /** The list as the server sends it: the agents' items, then the
     * confirmation entries, which the window places by their wait. */
    const needsYouEntries = () => [
      ...orderedNeedsYou(),
      ...structuredClone(office.confirmations),
    ];
    const pushNeedsYouChanged = () => {
      pushEvent({ type: "needs_you.changed", items: needsYouEntries() });
    };
    /** 0008/FR-004: an open does not answer a question of an agent. */
    const holdsQuestion = (item: NeedsYouItem) =>
      item.report?.kind === "question";
    /** Removes the items that match and publishes only when one left. */
    const clearNeedsYou = (matches: (item: NeedsYouItem) => boolean) => {
      const before = office.needsYou.length;
      office.needsYou = office.needsYou.filter((item) => !matches(item));
      if (office.needsYou.length !== before) pushNeedsYouChanged();
    };
    const recordAttention = (
      agent: Agent,
      kind: NeedsYouKind,
      detail: string | null,
      firstEventAt: number,
    ) => {
      // 0003 drops a bell while the agent has an unread bell; the item still
      // records it, and a new item then has no origin (0008 D3).
      const isCoalesced =
        kind === "bell" &&
        office.notifications.some(
          (row) =>
            row.agent_id === agent.id &&
            row.event === "bell" &&
            row.read_at === null,
        );
      const row = isCoalesced ? null : createNotification(agent, kind, detail);
      const known = office.needsYou.find((item) => item.agent_id === agent.id);
      if (known === undefined) {
        office.needsYou.push({
          agent_id: agent.id,
          kind,
          detail,
          first_event_at: firstEventAt,
          latest_at: Date.now(),
          origin_notification_id: row?.id ?? null,
          report: null,
          event_id: nextId("event"),
          answer: emptyAnswer(),
        });
      } else {
        Object.assign(known, {
          kind,
          detail,
          latest_at: Date.now(),
          event_id: nextId("event"),
        });
      }
      pushNeedsYouChanged();
    };
    /** Keeps the content of a named document, as the office copies it. */
    const keptDocument = (named: ReportAttachments["document"]) => {
      if (named === undefined) return null;
      const id = nextId("document");
      office.documents.set(id, named.content);
      return {
        id,
        name: named.name,
        format: named.name.toLowerCase().endsWith(".html")
          ? ("html" as const)
          : ("markdown" as const),
        size: new TextEncoder().encode(named.content).length,
        copied_at: Date.now(),
      };
    };
    const recordReport = (
      agent: Agent,
      reportKind: string,
      text: string,
      firstEventAt: number,
      attached: ReportAttachments = {},
    ) => {
      const hasUnreadReport = office.notifications.some(
        (row) =>
          row.agent_id === agent.id &&
          row.event === "report" &&
          row.read_at === null,
      );
      const row = hasUnreadReport
        ? null
        : createNotification(agent, "report", reportKind);
      const report = {
        id: nextId("report"),
        kind: reportKind,
        text,
        at: Date.now(),
        choices: attached.choices ?? [],
        document: keptDocument(attached.document),
      };
      const known = office.needsYou.find((item) => item.agent_id === agent.id);
      if (known === undefined) {
        office.needsYou.push({
          agent_id: agent.id,
          kind: "report",
          detail: reportKind,
          first_event_at: firstEventAt,
          latest_at: report.at,
          origin_notification_id: row?.id ?? null,
          report,
          event_id: nextId("event"),
          answer: emptyAnswer(),
        });
      } else {
        Object.assign(known, {
          kind: "report",
          detail: reportKind,
          latest_at: report.at,
          report,
          event_id: nextId("event"),
        });
      }
      pushNeedsYouChanged();
    };
    const isActive = (status: string) =>
      ["starting", "working", "waiting_for_input"].includes(status);
    const findAgent = (agentId: unknown) =>
      office.agents.find((agent) => agent.id === agentId) ??
      refuseArchivedOrMissing(agentId);
    /** An agent that the office keeps, active or archived: the reads that an
     * archived agent keeps (its details, its last output). */
    const findAnyAgent = (agentId: unknown): Agent =>
      office.agents.find((agent) => agent.id === agentId) ??
      office.archivedAgents.find((agent) => agent.id === agentId) ??
      refuse("not_found", "no such agent");
    const record = (
      agentId: string | null,
      action: string,
      actor = "user",
      detail: string | null = null,
    ) => {
      const entry: ActionEntry = {
        id: office.actions.length + 1,
        actor,
        agent_id: agentId,
        action,
        result: "ok",
        at: Date.now(),
        detail,
      };
      office.actions.push(entry);
      pushEvent({ type: "action.recorded", entry });
    };
    /** The refusal for an id that is not active: an archived agent is refused
     * as `archived` (0044/FR-002), any other id is gone. */
    const refuseArchivedOrMissing = (agentId: unknown): never =>
      office.archivedAgents.some((agent) => agent.id === agentId)
        ? refuse("refused", "refused: archived: the agent is archived")
        : refuse("not_found", "no such agent");
    /** The server counts Unicode scalar values, not UTF-16 units. Declared
     * here because this function is serialized into the page. */
    const TASK_TEXT_MAX_CHARACTERS = 8192;
    /** The task of the real server: its own event, never `agent.changed`. */
    const setTask = (agent: Agent, task: Agent["task"]) => {
      agent.task = task;
      pushEvent({ type: "agent.task", agent_id: agent.id, task });
    };
    /** The full state after a hold change, as `hold.changed` carries it. */
    const pushHoldChanged = () => {
      pushEvent({ type: "hold.changed", ...structuredClone(visibleHolds()) });
    };
    const heldAgent = (agentId: string) =>
      office.holds.agents.find((hold) => hold.agent_id === agentId);
    // FR-005: these statuses end an agent's attention.
    const CLEARING_STATUSES = ["starting", "working", "stopped"];
    const setStatus = (agent: Agent, status: string) => {
      agent.status = status;
      pushEvent({ type: "agent.status", agent_id: agent.id, status });
      if (CLEARING_STATUSES.includes(status)) {
        clearNeedsYou((item) => item.agent_id === agent.id);
      }
    };
    const endSessions = (agentId: string) => {
      for (const session of office.sessions[agentId] ?? []) {
        session.ended_at ??= Date.now();
        session.exit_result ??= "signal";
      }
    };
    // A session continues only under the program and the effective folder
    // that it started under (0037, FR-007).
    const OTHER_ORIGIN_REASON =
      "Started with another command or folder; it cannot be continued.";
    const programOf = (command: string) => command.trim().split(/\s+/)[0];
    const effectiveFolderOf = (agent: Agent) =>
      agent.worktree?.folder ??
      agent.working_folder ??
      office.projects.find((project) => project.id === agent.project_id)
        ?.folder ??
      "";
    const originOf = (agent: Agent) => ({
      program: programOf(agent.command),
      folder: effectiveFolderOf(agent),
    });
    const hasOtherOrigin = (agent: Agent, session: Session) => {
      if (mock.office?.sessionsOfOtherOrigin?.includes(session.id)) return true;
      const origin = office.sessionOrigins[session.id];
      const now = originOf(agent);
      return (
        origin !== undefined &&
        (origin.program !== now.program || origin.folder !== now.folder)
      );
    };
    const refusalOf = (agent: Agent, session: Session): string | null => {
      const refused = mock.office?.refusedSessions?.[session.id];
      if (refused !== undefined) return refused;
      return hasOtherOrigin(agent, session) ? OTHER_ORIGIN_REASON : null;
    };
    const sessionsWithOrigin = (agentId: string): Session[] => {
      const agent = office.agents.find((known) => known.id === agentId);
      return (office.sessions[agentId] ?? []).map((session) => {
        const reason = agent === undefined ? null : refusalOf(agent, session);
        return reason === null
          ? session
          : { ...session, can_continue: false, reason };
      });
    };
    // The event of a stored setup state, as the server builds it (0078 D2).
    const pushSetupChanged = () => {
      const { state, step } = JSON.parse(office.settings.setup_state || "{}");
      pushEvent({
        type: "setup.changed",
        state: state ?? "not_started",
        step: step ?? null,
      });
    };
    /** The values that the server stores (`setup_state.rs`). */
    const SETUP_VALUE_NAMES = [
      "command",
      "ceoCommand",
      "ceoName",
      "folder",
      "startCeo",
      "projectName",
      "projectFolder",
      "teamName",
      "leadName",
    ];
    const refuseUnknownSetupValues = (stored: string) => {
      const { values = {} } = JSON.parse(stored || "{}");
      const unknown = Object.keys(values).find(
        (name) => !SETUP_VALUE_NAMES.includes(name),
      );
      if (unknown !== undefined)
        refuse("invalid", `setup_state: "${unknown}" is not a setup value`);
    };
    const heldLists: (() => void)[] = [];
    const modelLists = { ...mock.modelLists };
    const modelListOf = (preset: string): ModelListSeed =>
      modelLists[preset] ?? { failure: "not_found" };
    const setupRefusals = new Map<string, string>();

    const startSession = (agent: Agent, continuedFrom: string | null) => {
      endSessions(agent.id);
      const session: Session = {
        id: `session-${office.nextId++}`,
        agent_id: agent.id,
        cli_session_id: null,
        continued_from: continuedFrom,
        additions_snapshot: { flags: [], env: [], startup_prompt: null },
        started_at: Date.now(),
        ended_at: null,
        exit_result: null,
        can_continue: true,
      };
      office.sessions[agent.id] = [
        session,
        ...(office.sessions[agent.id] ?? []),
      ];
      office.sessionOrigins[session.id] = originOf(agent);
      setStatus(agent, "starting");
      return session;
    };

    for (const agent of office.agents) {
      for (const session of office.sessions[agent.id] ?? []) {
        office.sessionOrigins[session.id] = originOf(agent);
      }
    }

    // The tree the faked server keeps in step with the agents: the CEO, the
    // teams with their leads and members, and the agents without a role.
    interface TreeAgentRow {
      id: string;
      role: string | null;
    }
    interface TreeTeamRow {
      id: string;
      name: string;
      project_id: string | null;
      created_at: number;
      /** Null for a team without a lead (0098). */
      lead: TreeAgentRow | null;
      members: TreeAgentRow[];
    }
    interface TreeRow {
      ceo: TreeAgentRow | null;
      teams: TreeTeamRow[];
      unassigned: TreeAgentRow[];
    }

    /** A team that an archive took with its lead (0044/FR-003). */
    interface ArchivedTeamRow {
      id: string;
      name: string;
      project_id: string | null;
      created_at: number;
      lead_id: string;
      member_ids: string[];
    }

    const EMPTY_TREE: TreeRow = { ceo: null, teams: [], unassigned: [] };
    const treeOf = (): TreeRow => {
      office.hierarchy ??= structuredClone(EMPTY_TREE);
      return office.hierarchy;
    };
    const treeChanged = (cause: string) => {
      if (office.hierarchy !== null) {
        pushEvent({ type: "hierarchy.changed", cause });
      }
    };

    /** The agents of a team, its lead first while it has one. */
    const teamRows = (team: TreeTeamRow): TreeAgentRow[] => [
      ...(team.lead === null ? [] : [team.lead]),
      ...team.members,
    ];
    /** Every agent's parent as the tree holds it: the CEO has none, a lead's
     * is the CEO, a member's is its lead, or the CEO while there is none. */
    const parentOf = (): Map<string, string | null> => {
      const tree = treeOf();
      const up = new Map<string, string | null>();
      if (tree.ceo !== null) up.set(tree.ceo.id, null);
      for (const team of tree.teams) {
        const ceoId = tree.ceo?.id ?? null;
        if (team.lead !== null) up.set(team.lead.id, ceoId);
        for (const member of team.members) {
          up.set(member.id, team.lead?.id ?? ceoId);
        }
      }
      for (const agent of tree.unassigned) up.set(agent.id, null);
      return up;
    };

    /** An agent's role and team as the tree holds them (0040). */
    const placeNow = (
      agentId: string,
    ): { role: string | null; teamId: string | null } => {
      const tree = treeOf();
      if (tree.ceo?.id === agentId) return { role: "ceo", teamId: null };
      for (const team of tree.teams) {
        if (team.lead?.id === agentId) {
          return { role: "lead", teamId: team.id };
        }
        if (team.members.some((member) => member.id === agentId)) {
          return { role: "member", teamId: team.id };
        }
      }
      return { role: null, teamId: null };
    };
    const removeFromPlace = (agentId: string): void => {
      const tree = treeOf();
      for (const team of tree.teams) {
        team.members = team.members.filter((member) => member.id !== agentId);
      }
      tree.unassigned = tree.unassigned.filter((row) => row.id !== agentId);
    };
    const nameOfAgent = (agentId: string): string =>
      office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
    /** The agent whose hold covers this one: its own, else the nearest held
     * ancestor's (0007/FR-004), or null. */
    const holderOf = (
      agentId: string,
      up: Map<string, string | null>,
    ): string | null => {
      let current: string | null = agentId;
      while (current !== null) {
        if (heldAgent(current) !== undefined) return current;
        current = up.get(current) ?? null;
      }
      return null;
    };
    /** Applies one change of place as the server does: an agent that a hold
     * covered before and that no held ancestor covers after keeps a hold of
     * its own; one that comes under a held ancestor is named (0040/FR-006). */
    const changePlaces = (cause: string, change: () => void) => {
      const before = parentOf();
      const coveredBefore = new Map(
        office.agents.map((agent) => [agent.id, holderOf(agent.id, before)]),
      );
      change();
      const after = parentOf();
      const keptHolds: { agent_id: string; set_by: string; reason: string }[] =
        [];
      const coveredBy: { agent_id: string; holder_id: string }[] = [];
      for (const agent of office.agents) {
        const holderBefore = coveredBefore.get(agent.id) ?? null;
        const holderAfter = holderOf(agent.id, after);
        if (holderBefore !== null && holderAfter === null) {
          const covering = heldAgent(holderBefore);
          const reason = [covering?.reason, "kept on a change of place"]
            .filter(Boolean)
            .join("; ");
          office.holds.agents.push({
            agent_id: agent.id,
            set_by: covering?.set_by ?? "user",
            reason,
            since: Date.now(),
          });
          keptHolds.push({
            agent_id: agent.id,
            set_by: covering?.set_by ?? "user",
            reason,
          });
        } else if (
          holderBefore === null &&
          holderAfter !== null &&
          holderAfter !== agent.id
        ) {
          coveredBy.push({ agent_id: agent.id, holder_id: holderAfter });
        }
      }
      pushEvent({ type: "hierarchy.changed", cause });
      if (keptHolds.length > 0) pushHoldChanged();
      return { changed: [], kept_holds: keptHolds, covered_by: coveredBy };
    };

    /** Deletes a team: its lead and members stay, without a role. */
    const deleteTeamRow = (team: TreeTeamRow) =>
      changePlaces("team.deleted", () => {
        const tree = treeOf();
        tree.teams = tree.teams.filter((known) => known !== team);
        for (const row of teamRows(team)) {
          tree.unassigned.push({ id: row.id, role: null });
        }
      });

    /** The agents that sit below one agent, in tree order (FR-006, FR-007). */
    const descendantsOf = (agentId: string): string[] => {
      const up = parentOf();
      const below: string[] = [];
      const walk = (parent: string): void => {
        for (const [child, of] of up) {
          if (of === parent) {
            below.push(child);
            walk(child);
          }
        }
      };
      walk(agentId);
      return below;
    };

    /** Drops deleted agents from the tree rows, as the server's cascade
     * does: a deleted lead or member leaves its team list. */
    const removeFromTree = (agentIds: readonly string[]): void => {
      const gone = new Set(agentIds);
      const tree = treeOf();
      if (tree.ceo !== null && gone.has(tree.ceo.id)) tree.ceo = null;
      for (const team of tree.teams) {
        team.members = team.members.filter((member) => !gone.has(member.id));
      }
      tree.teams = tree.teams.filter(
        (team) => team.lead === null || !gone.has(team.lead.id),
      );
      tree.unassigned = tree.unassigned.filter((agent) => !gone.has(agent.id));
    };

    // The archive (0044): the set it names, the stop, the marks, and the
    // places that a restore picks. The faked server keeps the archived agents
    // in their own list, so every active read stays free of them (FR-002).
    interface ArchiveSet {
      agentIds: string[];
      tempIds: string[];
      teamIds: string[];
    }
    const isTempAgent = (agent: Agent) =>
      agent.temp !== null && agent.temp !== undefined;
    const sameIds = (given: unknown, current: string[]) =>
      Array.isArray(given) &&
      given.length === current.length &&
      current.every((id) => given.includes(id));
    /** The agent, its active descendants that are not temps, the temps below
     * them, and the team of each lead (FR-001). */
    const archiveSetOf = (agentId: string): ArchiveSet => {
      const agentIds = [agentId, ...descendantsOf(agentId)].filter((id) => {
        const agent = office.agents.find((known) => known.id === id);
        return agent !== undefined && !isTempAgent(agent);
      });
      const parents = new Set(agentIds);
      const tempIds: string[] = [];
      for (let grew = true; grew;) {
        grew = false;
        for (const agent of office.agents) {
          const creator = agent.temp?.creator;
          if (
            isTempAgent(agent) &&
            !tempIds.includes(agent.id) &&
            creator !== undefined &&
            parents.has(creator)
          ) {
            tempIds.push(agent.id);
            parents.add(agent.id);
            grew = true;
          }
        }
      }
      const teamIds = treeOf()
        .teams.filter(({ lead }) => lead !== null && agentIds.includes(lead.id))
        .map((team) => team.id);
      return { agentIds, tempIds, teamIds };
    };
    /** The `conflict` of a stale set: the current set is the `fields`. */
    const staleSetRefusal = (current: {
      agent_ids: string[];
      temp_ids: string[];
      team_ids: string[];
    }): never =>
      refuse(
        "conflict",
        "conflict: the agents changed since the question; ask again",
        current,
      );
    /** The archived agents of one set below an archived agent by last place. */
    const archivedBelow = (agentId: string): string[] => {
      const root = office.archivedAgents.find((known) => known.id === agentId);
      if (root === undefined) return [];
      const below: string[] = [];
      const walk = (parentId: string): void => {
        for (const row of office.archivedAgents) {
          if (
            row.archive.set_id === root.archive.set_id &&
            row.archive.last_place.parent_id === parentId &&
            !below.includes(row.id)
          ) {
            below.push(row.id);
            walk(row.id);
          }
        }
      };
      walk(agentId);
      return below;
    };
    const archivedTeamOf = (leadId: string) =>
      office.archivedTeams.find((team) => team.lead_id === leadId);
    /** The holds that the person sees: an archived agent's hold stays kept
     * and leaves the list (FR-002). */
    const visibleHolds = (): HoldState => ({
      office: office.holds.office,
      agents: office.holds.agents.filter(
        (hold) =>
          !office.archivedAgents.some((known) => known.id === hold.agent_id),
      ),
    });
    const lastPlaceOf = (agent: Agent) => {
      const tree = treeOf();
      const place = placeNow(agent.id);
      const team = tree.teams.find((known) => known.id === place.teamId);
      const parentId = parentOf().get(agent.id) ?? null;
      return {
        role: place.role as "ceo" | "lead" | "member" | null,
        parent_id: parentId,
        parent_name: parentId === null ? null : nameOfAgent(parentId),
        team_id: place.teamId,
        team_name: team?.name ?? null,
        project_id: team?.project_id ?? agent.project_id,
      };
    };
    /** Ends a temp as `temp.end` does, with the reason that the entry keeps. */
    const endTempRow = (agent: Agent, reason: string) => {
      office.agents = office.agents.filter((known) => known.id !== agent.id);
      office.finishedTemps.unshift({
        id: `ended-${office.nextId++}`,
        agent_id: agent.id,
        name: agent.name,
        objective: agent.temp?.objective ?? "",
        creator: agent.temp?.creator ?? "user",
        creator_name: "the person",
        parent_name: null,
        started_at: agent.created_at,
        ended_at: Date.now(),
        reason,
        report: null,
        kept_folder: null,
        kept_branch: null,
        removal_failure: null,
      });
      pushEvent({ type: "agent.deleted", agent_id: agent.id });
      clearGoneBoardLinks();
      pushEvent({ type: "temp.changed" });
      record(agent.id, "end", "user", reason);
    };
    /** An agent with no hold of its own that an ancestor's hold covers keeps a
     * hold of its own at the archive (FR-001). */
    const keepHoldsOfArchive = (agentIds: string[]) => {
      const up = parentOf();
      const kept: { agent_id: string; set_by: string; reason: string }[] = [];
      for (const id of agentIds) {
        if (heldAgent(id) !== undefined) continue;
        const holder = holderOf(id, up);
        if (holder === null) continue;
        const covering = heldAgent(holder);
        const reason = [covering?.reason, "kept on an archive"]
          .filter(Boolean)
          .join("; ");
        const set_by = covering?.set_by ?? "user";
        office.holds.agents.push({
          agent_id: id,
          set_by,
          reason,
          since: Date.now(),
        });
        kept.push({ agent_id: id, set_by, reason });
      }
      return kept;
    };
    const archiveAgent = (fields: Record<string, unknown>) => {
      const agentId = String(fields.agent_id);
      const agent = findAnyAgent(agentId);
      if (office.archivedAgents.some((known) => known.id === agentId)) {
        refuse("conflict", `conflict: ${agent.name} is archived already`);
      }
      if (isTempAgent(agent)) {
        refuse("refused", "refused: is_temp: a temp ends, it is not archived", {
          reason: "is_temp",
        });
      }
      const set = archiveSetOf(agentId);
      const isStale =
        office.isArchiveStaleNext ||
        !sameIds(fields.expected_agent_ids, set.agentIds) ||
        !sameIds(fields.expected_temp_ids, set.tempIds) ||
        !sameIds(fields.expected_team_ids, set.teamIds);
      office.isArchiveStaleNext = false;
      if (isStale) {
        staleSetRefusal({
          agent_ids: set.agentIds,
          temp_ids: set.tempIds,
          team_ids: set.teamIds,
        });
      }
      const failed = set.agentIds.filter((id) =>
        office.archiveStopFailures.has(id),
      );
      if (failed.length > 0) {
        // The office tries every stop, temps first, before it refuses.
        for (const id of [...set.tempIds].reverse())
          endTempRow(findAgent(id), "ended by an archive");
        for (const id of set.agentIds.filter((id) => !failed.includes(id))) {
          const row = findAgent(id);
          endSessions(id);
          if (row.status !== "stopped") setStatus(row, "stopped");
        }
        refuse(
          "refused",
          `refused: stop_failed: ${failed.map(nameOfAgent).join(", ")} did not stop`,
          { reason: "stop_failed", agent_ids: failed },
        );
      }
      const setId = `set-${office.nextId++}`;
      const places = new Map(
        set.agentIds.map((id) => [id, lastPlaceOf(findAgent(id))]),
      );
      const keptHolds = keepHoldsOfArchive(set.agentIds);
      for (const id of set.tempIds)
        endTempRow(findAgent(id), "ended by an archive");
      const teams = treeOf().teams.filter((team) =>
        set.teamIds.includes(team.id),
      );
      for (const team of teams) {
        office.archivedTeams.push({
          id: team.id,
          name: team.name,
          project_id: team.project_id,
          created_at: team.created_at,
          lead_id: team.lead?.id ?? "",
          member_ids: team.members.map((member) => member.id),
        });
      }
      const archivedRows = set.agentIds.map((id) => {
        const row = findAgent(id);
        endSessions(id);
        setStatus(row, "stopped");
        clearNeedsYou((item) => item.agent_id === id);
        return {
          ...row,
          status: "stopped",
          archive: {
            at: Date.now(),
            by: "user",
            set_id: setId,
            last_place: places.get(id) as ArchiveMark["last_place"],
          },
        };
      });
      removeFromTree(set.agentIds);
      office.agents = office.agents.filter(
        (known) => !set.agentIds.includes(known.id),
      );
      office.archivedAgents.push(...archivedRows);
      clearGoneBoardLinks();
      pushEvent({
        type: "agent.archived",
        agent_ids: set.agentIds,
        archived_agents: structuredClone(archivedRows),
      });
      treeChanged("agent.archived");
      if (keptHolds.length > 0) pushHoldChanged();
      for (const id of set.agentIds) {
        const held = keptHolds.find((hold) => hold.agent_id === id);
        const team = teams.find((known) => known.lead?.id === id);
        record(
          id,
          "archive",
          "user",
          [
            `set: ${set.agentIds.length} agents`,
            ...(team === undefined ? [] : [`team: ${team.name}`]),
            ...(held === undefined ? [] : [`hold kept: ${held.reason}`]),
          ].join("; "),
        );
      }
      return {
        archived: set.agentIds,
        ended_temps: set.tempIds,
        teams: set.teamIds,
        kept_holds: keptHolds,
      };
    };
    /** The `reason.text` the server sends with each restore reason (0044). */
    const RESTORE_REASON_TEXT: Record<RestoreReason, string> = {
      lead_not_active: "its lead is not active",
      team_gone: "its team is gone",
      role_taken: "its role is taken",
    };
    /** Puts one archived agent back where FR-006 allows, else in No team. */
    const restoreOne = (id: string, restoredLeads: Map<string, string>) => {
      const tree = treeOf();
      const row = office.archivedAgents.find((known) => known.id === id);
      if (row === undefined) return refuse("not_found", "no such agent");
      const last = row.archive.last_place;
      let role = last.role;
      let parentId: string | null = null;
      let teamId: string | null = null;
      let reason: RestoreReason | null = null;
      if (role === "ceo") {
        tree.ceo = { id, role: "ceo" };
      } else if (role === "lead") {
        const team = archivedTeamOf(id);
        const isTaken =
          team !== undefined &&
          tree.teams.some(
            (known) =>
              known.id === team.id ||
              known.name.toLowerCase() === team.name.toLowerCase(),
          );
        if (team === undefined || isTaken) {
          reason = team === undefined ? "team_gone" : "role_taken";
          role = null;
        } else {
          tree.teams.push({
            id: team.id,
            name: team.name,
            project_id: team.project_id,
            created_at: team.created_at,
            lead: { id, role: "lead" },
            members: [],
          });
          office.archivedTeams = office.archivedTeams.filter(
            (known) => known !== team,
          );
          restoredLeads.set(id, team.id);
          parentId = tree.ceo?.id ?? null;
          teamId = team.id;
        }
      } else if (role === "member") {
        const leadId = last.parent_id ?? "";
        const isLeadActive =
          office.agents.some((known) => known.id === leadId) ||
          restoredLeads.has(leadId);
        // A member follows its team, whoever leads it now (0044/FR-006).
        const team = tree.teams.find((known) => known.id === last.team_id);
        if (team === undefined) {
          reason = isLeadActive ? "team_gone" : "lead_not_active";
          role = null;
        } else {
          team.members.push({ id, role: "member" });
          parentId = team.lead?.id ?? tree.ceo?.id ?? null;
          teamId = team.id;
        }
      }
      if (role === null) tree.unassigned.push({ id, role: null });
      const restored = { ...row } as Agent & { archive?: ArchiveMark };
      delete restored.archive;
      restored.status = "stopped";
      office.archivedAgents = office.archivedAgents.filter(
        (known) => known.id !== id,
      );
      office.agents.push(restored);
      return {
        agent: restored,
        answer: {
          agent_id: id,
          role,
          parent_id: parentId,
          team_id: teamId,
          reason:
            reason === null
              ? null
              : { code: reason, text: RESTORE_REASON_TEXT[reason] },
        },
        placeText:
          reason === null
            ? `place: ${last.team_name === null ? "no team" : `team ${last.team_name}`}`
            : `place: no team (${RESTORE_REASON_TEXT[reason]})`,
      };
    };
    const restoreAgent = (fields: Record<string, unknown>) => {
      const agentId = String(fields.agent_id);
      const row = office.archivedAgents.find((known) => known.id === agentId);
      if (row === undefined) {
        const active = office.agents.find((known) => known.id === agentId);
        if (active !== undefined) {
          refuse("conflict", `conflict: ${active.name} is not archived`);
        }
        return refuse("not_found", "no such agent");
      }
      const order = [agentId, ...archivedBelow(agentId)];
      const teamId = archivedTeamOf(agentId)?.id ?? null;
      const isStale =
        office.isArchiveStaleNext ||
        !sameIds(fields.expected_agent_ids, order) ||
        (fields.expected_team_id ?? null) !== teamId;
      office.isArchiveStaleNext = false;
      if (isStale) {
        staleSetRefusal({
          agent_ids: order,
          temp_ids: [],
          team_ids: teamId === null ? [] : [teamId],
        });
      }
      if (row.archive.last_place.role === "ceo" && treeOf().ceo !== null) {
        refuse("refused", "refused: ceo_exists: the office already has a CEO", {
          reason: "ceo_exists",
        });
      }
      const restoredLeads = new Map<string, string>();
      const done = order.map((id) => restoreOne(id, restoredLeads));
      pushEvent({
        type: "agent.restored",
        agents: structuredClone(done.map((one) => one.agent)),
      });
      treeChanged("agent.restored");
      for (const one of done) {
        record(one.agent.id, "restore", "user", one.placeText);
      }
      return {
        restored: done.map((one) => one.answer),
        team_id: teamId !== null && restoredLeads.has(agentId) ? teamId : null,
      };
    };

    /** The permanent delete of an archived agent and the archived agents of its
     * set below it, deepest first, with the archived team of each lead (FR-007). */
    const deleteArchivedAgent = (
      agentId: string,
      fields: Record<string, unknown>,
    ) => {
      refuseOtherMemoryCount(agentId, fields.expected_memory_entries);
      const below = archivedBelow(agentId);
      const settled = settleWorktrees(
        [...below].reverse().concat(agentId),
        fields,
      );
      if (below.length > 0) {
        const subject = below.length === 1 ? "descendant" : "descendants";
        if (fields.include_descendants !== true) {
          refuse(
            "conflict",
            `conflict: the agent still has ${below.length} ${subject}; delete them too by sending include_descendants=true and descendant_count ${below.length}`,
          );
        }
        if (Number(fields.descendant_count ?? -1) !== below.length) {
          refuse(
            "conflict",
            `conflict: the agent has ${below.length} ${subject} now; send descendant_count ${below.length} to confirm the delete`,
          );
        }
      }
      for (const id of [...below].reverse().concat(agentId)) {
        office.archivedAgents = office.archivedAgents.filter(
          (known) => known.id !== id,
        );
        office.archivedTeams = office.archivedTeams.filter(
          (team) => team.lead_id !== id,
        );
        pushEvent({ type: "agent.deleted", agent_id: id });
        record(id, "delete");
      }
      const doomed = new Set<unknown>([...below, agentId]);
      office.holds.agents = office.holds.agents.filter(
        (hold) => !doomed.has(hold.agent_id),
      );
      clearGoneBoardLinks();
      treeChanged("agent.deleted");
      return settled;
    };

    /** The repository a folder (or a project's folder) sits in, if any. */
    const repositoryOf = (fields: Record<string, unknown>) => {
      const project = office.projects.find(
        (known) => known.id === fields.project_id,
      );
      const folder = String(fields.folder || project?.folder || "");
      const key = Object.keys(mock.office?.repositories ?? {}).find(
        (root) => folder === root || folder.startsWith(`${root}/`),
      );
      return key === undefined || mock.office?.repositories === undefined
        ? undefined
        : { root: key, folder, ...mock.office.repositories[key] };
    };

    /** One entry of `agent.worktree_status`. */
    const worktreeStatusOf = (agent: Agent) => {
      const worktree = agent.worktree;
      if (!worktree) return undefined;
      const state = mock.office?.worktreeStates?.[agent.id] ?? {};
      const changedFiles = state.changedFiles ?? 0;
      return {
        agent_id: agent.id,
        name: agent.name,
        folder: worktree.folder,
        branch: worktree.branch,
        base: worktree.base,
        folder_exists: true,
        reachable: state.reachable ?? true,
        changed_files: changedFiles,
        status_hash: `hash-${agent.id}-${changedFiles}`,
        own_commits: state.ownCommits ?? 0,
        base_exists: true,
      };
    };

    /** What a delete does to the worktrees of the agents it removes, deepest
     * first, as the contract says. It refuses before anything is removed. */
    const settleWorktrees = (
      agentIds: string[],
      fields: Record<string, unknown>,
    ) => {
      const result = {
        deleted_branches: [] as string[],
        kept_branches: [] as string[],
        kept_folders: [] as string[],
      };
      const isRemove = fields.worktrees === "remove";
      const confirmed = (fields.confirmed_status ?? {}) as Record<
        string,
        string
      >;
      const statuses = agentIds.flatMap((id) => {
        const status = worktreeStatusOf(findAnyAgent(id));
        return status === undefined ? [] : [status];
      });
      for (const status of statuses) {
        if (isRemove && confirmed[status.agent_id] !== status.status_hash) {
          refuse(
            "conflict",
            `conflict: the worktree of ${status.name} changed; confirm again`,
          );
        }
      }
      for (const status of statuses) {
        const isRemoved = isRemove && status.reachable;
        if (!isRemoved) result.kept_folders.push(status.folder);
        if (isRemoved && status.own_commits === 0) {
          result.deleted_branches.push(status.branch);
        } else {
          result.kept_branches.push(status.branch);
        }
      }
      return result;
    };

    /** One new agent row, with its additions, as `agent.create` makes. */
    /** The temp mark of a create, or null; refuses as the contract does. */
    const temporaryMark = (fields: Record<string, unknown>) => {
      const objective = fields.objective;
      if (fields.temp !== true) {
        if (objective !== undefined) {
          refuse("invalid", "objective is only for a temp");
        }
        return null;
      }
      if (objective === undefined)
        refuse("invalid", "a temp needs an objective");
      if (typeof objective !== "string" || objective.trim() === "") {
        refuse("invalid", "a temp needs an objective");
      }
      if (String(objective).length > 8192) {
        refuse("invalid", "the objective has at most 8192 characters");
      }
      const cap = Number(
        office.settings.temp_cap ?? TEMP_SETTING_RULES.temp_cap.fallback,
      );
      if (office.agents.filter((known) => known.temp).length >= cap) {
        refuse(
          "refused",
          `the temp cap is ${cap}; end a temp or raise the cap`,
        );
      }
      return { objective: String(objective), creator: "user" };
    };
    // The persona rules of 0068 D6: a refusal names the rule, a blank text is no persona.
    const personaProblemOf = (text: string): string | null => {
      const read = text.replaceAll("\r\n", "\n");
      if (/(?!\n)\p{Cc}/u.test(read)) {
        return "A persona holds line breaks and no other control character";
      }
      return [...read].length > 2000
        ? "A persona has at most 2,000 characters"
        : null;
    };

    const personaOf = (text: unknown): string | null => {
      if (typeof text !== "string") return null;
      const problem = personaProblemOf(text);
      if (problem !== null) refuse("invalid", problem);
      return text.trim() === "" ? null : text.replaceAll("\r\n", "\n");
    };

    // The system prompt of 0079: the custom text of the agent, else the
    // default text of its role; a temp and an agent without a role get the
    // member text.
    const roleTextOf = (agent: Agent): string => {
      const tree = office.hierarchy;
      if (agent.temp) return mock.roleTexts.member;
      if (tree?.ceo?.id === agent.id) return mock.roleTexts.ceo;
      const isLead = tree?.teams.some((team) => team.lead?.id === agent.id);
      return isLead ? mock.roleTexts.lead : mock.roleTexts.member;
    };
    const systemPromptOf = (agent: Agent) => {
      const { customText = null, isExpertMode = false } =
        office.systemPrompts[agent.id] ?? {};
      const text = customText ?? roleTextOf(agent);
      return {
        agent_id: agent.id,
        text,
        source: customText === null ? "default" : "custom",
        length: [...text].length,
        max_length: 4000,
        is_expert_mode: isExpertMode,
        can_restore: customText !== null,
      };
    };
    const refuseSeededFailure = (kind: string): void => {
      const failure = office.systemPromptFailures[kind];
      if (failure !== undefined) refuse(failure.code, failure.message);
    };
    const changeSystemPrompt = (
      agentId: string,
      changes: SystemPromptSeed,
    ): void => {
      office.systemPrompts[agentId] = {
        ...office.systemPrompts[agentId],
        ...changes,
      };
      pushEvent({ type: "agent.system_prompt.changed", agent_id: agentId });
    };
    const systemPromptRule = (text: string): string | null => {
      if (/(?!\n)\p{Cc}/u.test(text)) {
        return "A system prompt holds line breaks and no other control character";
      }
      if ([...text].length > 4000) {
        return "A system prompt has at most 4,000 characters";
      }
      return text.trim() === ""
        ? "A system prompt must not be blank; restore the default instead"
        : null;
    };

    /** The system prompt shows in the text once the agent has its own (0079). */
    const briefingOf = (agent: Agent): BriefingView => ({
      state: "never_briefed",
      text: `${office.systemPrompts[agent.id]?.customText ? `${office.systemPrompts[agent.id].customText}\n` : ""}You are ${agent.name}.${agent.persona ? `\n${agent.persona}` : ""}`,
      way: null,
      given_at: null,
      reason: null,
      cut_parts: [],
      current_text: null,
      delivery: null,
      note_text: null,
      noted_at: null,
      ...office.briefings[agent.id],
    });

    const createAgentRow = (fields: Record<string, unknown>): Agent => {
      if (!fields.name) refuse("invalid", "name is required");
      const temp = temporaryMark(fields);
      const agent: Agent = {
        id: `agent-${office.nextId++}`,
        name: String(fields.name),
        command: String(fields.command),
        working_folder: (fields.working_folder as string) ?? null,
        project_id: (fields.project_id as string) ?? null,
        machine_id: "machine",
        status: "stopped",
        created_at: Date.now(),
        last_line: null,
        task: null,
        worktree: null,
        temp,
        persona: personaOf(fields.persona),
      };
      if (fields.own_worktree === true) {
        const repository = repositoryOf({
          folder: fields.working_folder,
          project_id: fields.project_id,
        });
        if (repository === undefined) {
          refuse("invalid", "own worktree needs a git repository");
        } else {
          agent.worktree = {
            repository: repository.root,
            base: String(fields.base ?? repository.base),
            branch: String(fields.branch_name ?? repository.branchName),
            folder: `/data/worktrees/${agent.id}`,
          };
        }
      }
      office.agents.push(agent);
      office.additions[agent.id] = {
        flags: [],
        env: [],
        startup_prompt: null,
        updated_at: Date.now(),
        applies_next_session: false,
      };
      return agent;
    };

    // The definition save of 0037, with the rules and the answers of the
    // server. The fields of an `invalid` or `refused` answer are named as the
    // contract names them.
    const DEFINITION_NAME_MAX = 64;
    const STATUS_LOCKED_MESSAGE =
      "an agent that is running or asleep keeps this field";
    const WORKTREE_LOCKED_MESSAGE =
      "an agent with its own worktree keeps its working folder and project";
    const DEFINITION_FIELDS = [
      "name",
      "command",
      "working_folder",
      "project_id",
    ];
    const STATUS_LOCKED_FIELDS = ["command", "working_folder", "project_id"];
    const LOCKING_STATUSES = [
      "starting",
      "working",
      "waiting_for_input",
      "asleep",
    ];
    type DefinitionFailure = { field: string; rule: string; message: string };
    const failure = (
      field: string,
      rule: string,
      message: string,
    ): DefinitionFailure => ({ field, rule, message });
    const failureText = (failures: DefinitionFailure[]) =>
      failures.map((one) => `${one.field}: ${one.message}`).join("; ");

    const nameFailure = (
      agent: Agent,
      text: string,
    ): DefinitionFailure | null => {
      const name = text.trim();
      if (name === "")
        return failure("name", "empty", "name must not be empty");
      if ([...name].length > DEFINITION_NAME_MAX) {
        return failure(
          "name",
          "too_long",
          `name must be at most ${DEFINITION_NAME_MAX} characters`,
        );
      }
      const isTaken = office.agents.some(
        (other) =>
          other.id !== agent.id &&
          other.name.toLowerCase() === name.toLowerCase(),
      );
      return isTaken
        ? failure("name", "taken", "another agent already has this name")
        : null;
    };
    const commandFailure = (text: string): DefinitionFailure | null => {
      const command = text.trim();
      if (command === "") {
        return failure("command", "empty", "command must not be empty");
      }
      const quotes = command.split('"').length - 1;
      return quotes % 2 === 0
        ? null
        : failure(
            "command",
            "unreadable",
            "command has a double quote that is never closed",
          );
    };
    const folderFailure = (folder: string): DefinitionFailure | null =>
      folder === "" || folder.startsWith("/") || /^[A-Za-z]:[\\/]/.test(folder)
        ? null
        : failure(
            "working_folder",
            "relative",
            "working folder must be an absolute path",
          );

    /** The rule failures of a save, each field once, or none. */
    const definitionFailures = (
      agent: Agent,
      fields: Record<string, unknown>,
    ): DefinitionFailure[] => {
      const failures: DefinitionFailure[] = [];
      const add = (one: DefinitionFailure | null) => {
        if (one !== null) failures.push(one);
      };
      if (typeof fields.name === "string") add(nameFailure(agent, fields.name));
      if (
        typeof fields.command === "string" &&
        fields.command.trim() !== agent.command
      ) {
        add(commandFailure(fields.command));
      }
      const folder =
        typeof fields.working_folder === "string"
          ? fields.working_folder.trim()
          : undefined;
      if (folder !== undefined && folder !== (agent.working_folder ?? "")) {
        add(folderFailure(folder));
      }
      const projectId = fields.project_id;
      const isNewProject =
        typeof projectId === "string" && projectId !== agent.project_id;
      if (
        isNewProject &&
        !office.projects.some((project) => project.id === projectId)
      ) {
        failures.push(
          failure(
            "project_id",
            "unknown_project",
            "the project does not exist",
          ),
        );
      }
      const nextFolder =
        folder === undefined ? agent.working_folder : folder || null;
      const nextProject =
        "project_id" in fields
          ? ((projectId as string | null) ?? null)
          : agent.project_id;
      const folderFailed = failures.some(
        (one) => one.field === "working_folder",
      );
      const hasNoPlace = nextFolder === null && nextProject === null;
      if (hasNoPlace && !folderFailed && !agent.worktree) {
        failures.push(
          failure(
            "working_folder",
            "no_folder_or_project",
            "an agent needs a working folder or a project",
          ),
        );
      }
      return failures;
    };

    /** The fields of the save that change the command, folder, or project. */
    const changedPlaceFields = (
      agent: Agent,
      fields: Record<string, unknown>,
    ): string[] =>
      STATUS_LOCKED_FIELDS.filter((field) => {
        if (!(field in fields)) return false;
        if (field === "command") {
          return String(fields.command).trim() !== agent.command;
        }
        if (field === "working_folder") {
          return (
            (String(fields.working_folder).trim() || null) !==
            agent.working_folder
          );
        }
        return (fields.project_id ?? null) !== agent.project_id;
      });

    const lockFailures = (
      agent: Agent,
      fields: Record<string, unknown>,
    ): DefinitionFailure[] =>
      changedPlaceFields(agent, fields).flatMap((field) => {
        const isByWorktree =
          agent.worktree !== null &&
          agent.worktree !== undefined &&
          field !== "command";
        if (isByWorktree) {
          return [failure(field, "locked", WORKTREE_LOCKED_MESSAGE)];
        }
        return LOCKING_STATUSES.includes(agent.status)
          ? [failure(field, "locked", STATUS_LOCKED_MESSAGE)]
          : [];
      });

    /** The agent as an event carries a definition change: no last line. */
    const definitionOf = (agent: Agent) =>
      Object.fromEntries(
        Object.entries(structuredClone(agent)).filter(
          ([key]) => key !== "last_line",
        ),
      );
    // Every window of the office sees a kept change; the mock reaches the
    // other pages of the browser through one channel.
    const otherWindows = new BroadcastChannel("mock-core-definition");
    otherWindows.onmessage = (message) => {
      const saved = message.data as Agent;
      const known = office.agents.find((agent) => agent.id === saved.id);
      if (known === undefined) return;
      Object.assign(known, saved);
      pushEvent({
        type: "agent.definition.changed",
        agent: definitionOf(known),
      });
    };

    const updateDefinition = (fields: Record<string, unknown>) => {
      if (!DEFINITION_FIELDS.some((field) => field in fields)) {
        refuse(
          "invalid",
          "name, command, working_folder, or project_id is required",
        );
      }
      const agent = findAgent(fields.agent_id);
      if (
        typeof fields.expected_name === "string" &&
        fields.expected_name !== agent.name
      ) {
        refuse("conflict", `the agent is now named ${agent.name}`);
      }
      const invalid = definitionFailures(agent, fields);
      if (invalid.length > 0) refuse("invalid", failureText(invalid), invalid);
      const locked = lockFailures(agent, fields);
      if (locked.length > 0) refuse("refused", failureText(locked), locked);
      const before = structuredClone(agent);
      const changed: string[] = [];
      if (
        typeof fields.name === "string" &&
        fields.name.trim() !== agent.name
      ) {
        agent.name = fields.name.trim();
        changed.push("name");
      }
      if (
        typeof fields.command === "string" &&
        fields.command.trim() !== agent.command
      ) {
        agent.command = fields.command.trim();
        changed.push("command");
      }
      if (changedPlaceFields(before, fields).includes("working_folder")) {
        agent.working_folder = String(fields.working_folder).trim() || null;
        changed.push("working folder");
      }
      if (changedPlaceFields(before, fields).includes("project_id")) {
        agent.project_id = (fields.project_id as string | null) ?? null;
        changed.push("project");
      }
      if (changed.length === 0) return structuredClone(agent);
      const detail = changed.includes("name")
        ? `fields: ${changed.join(", ")}; name: ${before.name} -> ${agent.name}`
        : `fields: ${changed.join(", ")}`;
      pushEvent({
        type: "agent.definition.changed",
        agent: definitionOf(agent),
      });
      otherWindows.postMessage(structuredClone(agent));
      record(agent.id, "definition_change", "user", detail);
      return structuredClone(agent);
    };

    /** Places one new agent by its `role` object, or refuses as the tree
     * rules refuse (FR-003). The refusal names the allowed roles. */
    const placeByRole = (
      agentId: string,
      role: Record<string, unknown> | undefined,
    ): void => {
      if (role === undefined) return;
      const kind = String(role.kind ?? "");
      const tree = treeOf();
      if (kind === "ceo") {
        if (tree.ceo !== null) {
          // Exact server shape: the application error's Display prefixes the
          // wire message with "invalid: ", and SecondCeo names the CEO by
          // its name, falling back to the id when the name is empty
          // (hierarchy_handlers.handler_error, tree_rules.check_ceo,
          // hierarchy_error.SecondCeo).
          const ceo = office.agents.find((agent) => agent.id === tree.ceo?.id);
          const named = ceo?.name || tree.ceo.id;
          refuse(
            "invalid",
            `invalid: the office already has a CEO: ${named}; allowed instead: lead, member`,
          );
        }
        tree.ceo = { id: agentId, role: "ceo" };
        return;
      }
      if (kind === "lead") {
        const team = tree.teams.find((known) => known.id === role.team_id);
        if (team === undefined) {
          return refuse(
            "invalid",
            "invalid: the parent is not an agent of the office",
          );
        }
        if (team.lead !== null) {
          return refuse(
            "conflict",
            `the team already has a lead: ${nameOfAgent(team.lead.id)}`,
          );
        }
        changePlaces("lead.placed", () => {
          team.lead = { id: agentId, role: "lead" };
        });
        return;
      }
      if (kind === "member" && role.team_id != null) {
        const team = tree.teams.find((known) => known.id === role.team_id);
        if (team === undefined) {
          return refuse("not_found", "not found: the team does not exist");
        }
        team.members.push({ id: agentId, role: "member" });
        return;
      }
      if (kind === "member") {
        const up = parentOf();
        const leadId = String(role.parent_agent_id ?? "");
        if (leadId === "") {
          return refuse("invalid", "invalid: a team needs its lead");
        }
        if (!up.has(leadId)) {
          return refuse(
            "invalid",
            "invalid: the parent is not an agent of the office",
          );
        }
        const team = tree.teams.find((known) => known.lead?.id === leadId);
        if (team === undefined) {
          // Exact server shape (tree_rules.role_not_allowed): the refusal
          // names the role the chosen parent holds and what it allows.
          const isCeo = tree.ceo?.id === leadId;
          const isMember = tree.teams.some((known) =>
            known.members.some((member) => member.id === leadId),
          );
          const parent = isCeo
            ? "a ceo"
            : isMember
              ? "a member"
              : "an agent without a role";
          return refuse(
            "invalid",
            `invalid: a member cannot sit under ${parent}; allowed under it: ${isCeo ? "lead" : "none"}`,
          );
        }
        team.members.push({ id: agentId, role: "member" });
        return;
      }
      refuse("invalid", `invalid: role is not a role of the company: ${kind}`);
    };

    // The template requests of 0009, in the shapes of the contract. Only the
    // rules that the suites reach are checked; the real server has the rest.
    type Body = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
    const TEAM_AGENT_LIMIT = 50;
    const pushTemplatesChanged = () => {
      pushEvent({
        type: "template.changed",
        templates: structuredClone(office.templates),
      });
    };
    const findTemplate = (templateId: unknown) =>
      office.templates.find((known) => known.id === templateId) ??
      refuse("not_found", `template ${templateId} does not exist`);
    const agentBodyReasons = (body: Body, where: string): string[] =>
      String(body.command ?? "").trim() === ""
        ? [`${where}: the CLI command is empty`]
        : [];
    /** The save rules that the suites reach (data-model.md, save rules). */
    const bodyReasons = (kind: string, body: Body): string[] => {
      if (kind === "agent") return agentBodyReasons(body, "body");
      const members: Body[] = body.members ?? [];
      const total =
        1 + members.reduce((sum, member) => sum + Number(member.count), 0);
      return [
        ...agentBodyReasons(body.lead ?? {}, "lead"),
        ...members.flatMap((member, index) =>
          agentBodyReasons(member.entry ?? {}, `members[${index}].entry`),
        ),
        ...(total > TEAM_AGENT_LIMIT
          ? [
              `the team would create ${total} agents; the limit is ${TEAM_AGENT_LIMIT}`,
            ]
          : []),
      ];
    };
    const isTemplateNameTaken = (name: string, planned: string[] = []) =>
      [...office.templates.map((known) => known.name), ...planned].some(
        (known) => known.toLowerCase() === name.toLowerCase(),
      );
    /** A copy of a body with every environment value set to null (D3). */
    const withoutEnvironmentValues = (body: Body): Body => {
      const clear = (agent: Body): Body => ({
        ...agent,
        additions: {
          ...agent.additions,
          env: (agent.additions?.env ?? []).map((entry: Body) => ({
            name: entry.name,
            value: null,
          })),
        },
      });
      if (body.lead === undefined) return clear(body);
      return {
        ...body,
        lead: clear(body.lead),
        members: body.members.map((member: Body) => ({
          ...member,
          entry: clear(member.entry),
        })),
      };
    };
    /** The templates of a file text, or the refusal of the whole file (FR-009). */
    const readTemplateFile = (text: string) => {
      let file: Body;
      try {
        file = JSON.parse(text);
      } catch {
        return refuse(
          "invalid",
          "the file is not a template file: it is not JSON",
        );
      }
      if (
        file?.format !== "office-harness-templates" ||
        !Array.isArray(file.templates)
      ) {
        return refuse(
          "invalid",
          "the file is not a template file: the format is missing",
        );
      }
      if (file.version !== 1) {
        return refuse(
          "invalid",
          `the file version ${file.version} is not supported; this build reads version 1`,
        );
      }
      const planned: string[] = [];
      return (file.templates as Body[]).map((entry, index) => {
        const name = String(entry.name ?? `template ${index}`);
        const reasons = bodyReasons(String(entry.kind), entry.body ?? {});
        if (reasons.length > 0) {
          return refuse("invalid", `template "${name}": ${reasons[0]}`);
        }
        let saveName = name;
        for (let n = 2; isTemplateNameTaken(saveName, planned); n++) {
          saveName = `${name} (${n})`;
        }
        planned.push(saveName);
        return {
          name,
          save_name: saveName,
          kind: entry.kind as "agent" | "team",
          body: withoutEnvironmentValues(entry.body),
        };
      });
    };
    /** The name of one planned agent: `{team}` filled, `{n}` the lowest free. */
    const expandName = (
      pattern: string,
      team: string | null,
      planned: string[],
    ) => {
      if (pattern.includes("{team}") && team === null) {
        return refuse("invalid", `the name pattern "${pattern}" needs a team`);
      }
      const base = pattern.replaceAll("{team}", team ?? "");
      const isTaken = (name: string) =>
        office.agents.some(
          (agent) => agent.name.toLowerCase() === name.toLowerCase(),
        ) ||
        planned.some((known) => known.toLowerCase() === name.toLowerCase());
      if (!base.includes("{n}") && !isTaken(base)) return base;
      const numbered = base.includes("{n}") ? base : `${base}-{n}`;
      let n = 1;
      while (isTaken(numbered.replaceAll("{n}", String(n)))) n++;
      return numbered.replaceAll("{n}", String(n));
    };
    /** One agent made from a body, with its additions, as the bridge makes it. */
    /** The pre-check of a creation: an entry with the choice needs its folder
     * in a git repository, or nothing is created (0010 FR-009). */
    const refuseOwnWorktreeOutsideRepository = (
      entries: Body[],
      projectId: unknown,
    ) => {
      const project = office.projects.find((known) => known.id === projectId);
      const isOutside = entries.some(
        (entry) =>
          entry.own_worktree === true &&
          repositoryOf({
            folder: entry.working_folder ?? project?.folder,
          }) === undefined,
      );
      if (isOutside) refuse("invalid", "own worktree needs a git repository");
    };
    const createFromBody = (body: Body, name: string, projectId: unknown) => {
      const project = office.projects.find((known) => known.id === projectId);
      const folder = body.working_folder ?? project?.folder ?? null;
      if (folder === null) refuse("invalid", "a working folder is needed");
      const agent = createAgentRow({
        name,
        command: body.command,
        working_folder: folder,
        project_id: projectId,
        own_worktree: body.own_worktree === true,
      });
      office.additions[agent.id] = {
        flags: structuredClone(body.additions?.flags ?? []),
        env: structuredClone(body.additions?.env ?? []),
        startup_prompt: body.additions?.startup_prompt ?? null,
        updated_at: Date.now(),
        applies_next_session: false,
      };
      return agent;
    };
    /** The agent's role as the tree holds it, or null. */
    const roleOfAgent = (agentId: string): string | null => {
      const tree = treeOf();
      if (tree.ceo?.id === agentId) return "ceo";
      for (const team of tree.teams) {
        if (team.lead?.id === agentId) return "lead";
        if (team.members.some((member) => member.id === agentId)) {
          return "member";
        }
      }
      return null;
    };

    // The six file view requests (0016). The folder is seeded; the agent
    // chooses between a repository, a folder outside one, and a clean one.
    const FILE_PAGE_SIZE = 50;
    const answerFileContent = (
      content: FixtureContent | undefined,
      fields: Record<string, unknown>,
      extra: Record<string, unknown>,
    ) => {
      if (content === undefined) refuse("not_found", "no such file");
      const shown = content as FixtureContent;
      const isHidden = shown.secret === true && fields.reveal !== true;
      return {
        ...extra,
        state: isHidden ? "secret" : shown.state,
        size: shown.size,
        content_base64: isHidden ? null : shown.content_base64,
      };
    };
    const comparisonOf = (agentId: string): Record<string, unknown> => {
      if (!findAgent(agentId).worktree) {
        refuse("invalid", "this agent has no own worktree");
      }
      const answer = mock.files.comparisons[agentId];
      if (answer === undefined) refuse("internal", "no comparison is seeded");
      if (typeof answer === "string") refuse("internal", answer);
      return answer as Record<string, unknown>;
    };
    const answerFileView = (
      kind: string,
      fields: Record<string, unknown>,
    ): unknown => {
      const files = mock.files;
      const agentId = fields.agent_id as string;
      const isRepository = agentId !== files.notRepositoryAgentId;
      const isClean = agentId === files.cleanAgentId;
      switch (kind) {
        case "agent.files.list": {
          const path = fields.path as string;
          const entries =
            !isRepository || isClean
              ? path === ""
                ? [
                    {
                      name: "readme.txt",
                      kind: "file",
                      size: 4,
                      secret: false,
                      target: null,
                    },
                  ]
                : undefined
              : files.folders[path];
          if (entries === undefined) {
            refuse("refused", "the path is outside the agent's working folder");
          }
          return {
            root: files.root,
            path,
            entries,
            more: files.folderMore[path] ?? 0,
            read_at: files.readAt,
          };
        }
        case "agent.files.read": {
          const path = fields.path as string;
          // The real office answers `internal` for a path that is gone.
          if (files.reads[path] === undefined)
            refuse("internal", "no such file");
          return answerFileContent(files.reads[path], fields, {
            path,
            read_at: files.readAt,
          });
        }
        case "agent.files.changes":
          return {
            repository: isRepository,
            files: isRepository && !isClean ? files.changes : [],
            more: 0,
            read_at: files.readAt,
            head:
              isRepository && !isClean ? (files.commits[0]?.id ?? null) : null,
          };
        case "agent.files.diff": {
          const path = fields.path as string;
          return answerFileContent(files.diffs[path], fields, { path });
        }
        case "agent.files.compare": {
          const comparison = comparisonOf(agentId);
          return comparison;
        }
        case "agent.files.compare_diff": {
          const comparison = comparisonOf(agentId);
          if (comparison.state !== "compared") {
            refuse("internal", "the comparison is not available");
          }
          const path = fields.path as string;
          const isListed = (comparison.files as { path: string }[]).some(
            (file) => file.path === path,
          );
          if (!isListed)
            return { path, state: "none", size: null, content_base64: null };
          return answerFileContent(files.diffs[path], fields, { path });
        }
        case "agent.files.history": {
          const skip = (fields.skip as number | undefined) ?? 0;
          const commits = isRepository && !isClean ? files.commits : [];
          return {
            repository: isRepository,
            commits: commits.slice(skip, skip + FILE_PAGE_SIZE),
            more: skip + FILE_PAGE_SIZE < commits.length,
          };
        }
        default: {
          const commit = files.commits.find(
            (candidate) => candidate.id === fields.commit,
          );
          if (commit === undefined) {
            refuse("invalid", "not a commit of the repository");
          }
          const found = commit as (typeof files.commits)[number];
          const isNewest = found.id === files.commits[0].id;
          return {
            id: found.id,
            parents: [],
            author: found.author,
            email: "ada@example.test",
            time: found.time,
            message: files.commitMessages[found.id] ?? found.subject,
            files: isNewest
              ? files.changes.filter((change) =>
                  ["notes.txt", "src/main.txt"].includes(change.path),
                )
              : files.changes.filter(
                  (change) => change.path === "src/main.txt",
                ),
            more: 0,
          };
        }
      }
    };

    // The board requests of 0027, with the server's text rules and as the
    // desktop core hands them on: its session reads `error.fields` only as an
    // array of `{field, rule, message}`, so the cap and a conflict reach the
    // webview with a code and a message and no fields.
    const BOARD_CARD_CAP = 200;
    const BOARD_TITLE_MAX = 200;
    const BOARD_NOTE_MAX = 8192;
    const BOARD_BODY_START_CHARACTERS = 300;
    const BOARD_STATUSES = ["todo", "doing", "blocked", "done"];
    const BOARD_CAP_REFUSAL = `the board already has ${BOARD_CARD_CAP} cards, the card cap`;
    const BOARD_CONFLICT_REFUSAL = "the card changed in another window";
    const BOARD_GONE_REFUSAL = "the card was deleted in another window";
    // The code point ranges of the kernel's format character check:
    // zero-width, bidi, and the blanks that show nothing.
    const BOARD_FORMAT_RANGES: [number, number][] = [
      [0xad, 0xad],
      [0x34f, 0x34f],
      [0x600, 0x605],
      [0x61c, 0x61c],
      [0x6dd, 0x6dd],
      [0x70f, 0x70f],
      [0x890, 0x891],
      [0x8e2, 0x8e2],
      [0x115f, 0x1160],
      [0x180e, 0x180e],
      [0x200b, 0x200f],
      [0x202a, 0x202e],
      [0x2060, 0x2064],
      [0x2066, 0x206f],
      [0x2800, 0x2800],
      [0x3164, 0x3164],
      [0xfeff, 0xfeff],
      [0xffa0, 0xffa0],
      [0xfff9, 0xfffb],
      [0x110bd, 0x110bd],
      [0x110cd, 0x110cd],
      [0x13430, 0x1343f],
      [0x1bca0, 0x1bca3],
      [0x1d173, 0x1d17a],
      [0xe0001, 0xe0001],
      [0xe0020, 0xe007f],
    ];
    const hasFormatCharacter = (text: string) =>
      [...text].some((character) => {
        const point = character.codePointAt(0) ?? 0;
        return BOARD_FORMAT_RANGES.some(
          ([first, last]) => point >= first && point <= last,
        );
      });
    const BOARD_CONTROL_CHARACTERS = /\p{Cc}/u;
    const BOARD_NOTE_CONTROL_CHARACTERS = /[^\P{Cc}\n\t]/u;
    const boardChanger = (row: BoardCardRow) =>
      row.changer_kind === "agent"
        ? { kind: "agent", name: row.changer_name }
        : { kind: row.changer_kind };
    const boardCard = (row: BoardCardRow) => ({
      id: row.id,
      title: row.title,
      status: row.status,
      project_id: row.project_id,
      assignee_id: row.assignee_id,
      changer: boardChanger(row),
      seq: row.seq,
      version: row.version,
      revision: row.revision,
      created_at: row.created_at ?? null,
      changed_at: row.changed_at ?? null,
      comment_count: row.comment_count ?? 0,
      attachment_count: row.attachment_count ?? 0,
    });
    /** A card as the list and the change event of a window carry it: with
     * the first characters of its note, as the server sends them
     * (0090 Deviation 4). */
    const listedBoardCard = (row: BoardCardRow) => ({
      ...boardCard(row),
      body_start: [...row.note].slice(0, BOARD_BODY_START_CHARACTERS).join(""),
    });
    /** One kept change: the version, the revision, and who made it. */
    const touchBoardCard = (
      row: BoardCardRow,
      by: { kind: BoardCardRow["changer_kind"]; name?: string } = {
        kind: "person",
      },
    ) => {
      row.version += 1;
      row.revision += 1;
      row.changer_kind = by.kind;
      row.changer_name = by.name ?? null;
      row.changed_at = Date.now();
    };
    const boardOrdered = () =>
      [...office.board].sort((first, second) => first.seq - second.seq);
    const nextBoardSeq = () =>
      Math.max(0, ...office.board.map((row) => row.seq)) + 1;
    const publishBoardCard = (row: BoardCardRow) => {
      if (office.isBoardEventLost) return;
      pushEvent({ type: "board.card_changed", card: listedBoardCard(row) });
    };
    const moveBoardCard = (
      row: BoardCardRow,
      status: string,
      by?: { kind: BoardCardRow["changer_kind"]; name?: string },
    ) => {
      recordBoardActivity(row.id, "status", row.status, status, by);
      row.status = status;
      row.seq = nextBoardSeq();
      touchBoardCard(row, by);
    };
    const boardConflict = (row: BoardCardRow): never =>
      refuse("conflict", BOARD_CONFLICT_REFUSAL, {
        current: boardCard(row),
      });
    const removeBoardCard = (
      row: BoardCardRow,
      by: { kind: BoardCardRow["changer_kind"]; name?: string },
    ) => {
      office.board = office.board.filter((card) => card.id !== row.id);
      office.boardComments = office.boardComments.filter(
        (comment) => comment.card_id !== row.id,
      );
      office.boardActivity = office.boardActivity.filter(
        (entry) => entry.card_id !== row.id,
      );
      for (const attachment of attachmentsOf(row.id)) {
        office.attachmentFiles.delete(attachment.id);
      }
      office.boardAttachments = office.boardAttachments.filter(
        (attachment) => attachment.card_id !== row.id,
      );
      if (office.isBoardEventLost) return;
      pushEvent({
        type: "board.card_deleted",
        card_id: row.id,
        title: row.title,
        changer:
          by.kind === "agent"
            ? { kind: "agent", name: by.name }
            : { kind: by.kind },
      });
    };
    /** The office clears a link to an agent or a project that is gone: the
     * version stays, the revision rises, and the office is the changer. */
    const clearGoneBoardLinks = () => {
      for (const row of office.board) {
        const agentGone =
          row.assignee_id !== null &&
          !office.agents.some((agent) => agent.id === row.assignee_id) &&
          !office.archivedAgents.some((agent) => agent.id === row.assignee_id);
        const projectGone =
          row.project_id !== null &&
          !office.projects.some((project) => project.id === row.project_id);
        if (!agentGone && !projectGone) continue;
        const officeActor = { kind: "office" as const };
        if (agentGone) {
          recordBoardActivity(
            row.id,
            "assignee",
            row.assignee_id,
            null,
            officeActor,
          );
          row.assignee_id = null;
        }
        if (projectGone) {
          recordBoardActivity(
            row.id,
            "project",
            row.project_id,
            null,
            officeActor,
          );
          row.project_id = null;
        }
        row.revision += 1;
        row.changer_kind = "office";
        row.changer_name = null;
        publishBoardCard(row);
      }
    };
    const linkRules = (
      fields: Record<string, unknown>,
    ): { field: string; rule: string; message: string }[] => [
      ...(typeof fields.project_id === "string" &&
      !office.projects.some((project) => project.id === fields.project_id)
        ? [
            {
              field: "project_id",
              rule: "exists",
              message: "does not exist in the office",
            },
          ]
        : []),
      ...(typeof fields.assignee_id === "string" &&
      !office.agents.some((agent) => agent.id === fields.assignee_id)
        ? [
            {
              field: "assignee_id",
              rule: "exists",
              message: "does not exist in the office",
            },
          ]
        : []),
    ];
    const findBoardCard = (cardId: unknown): BoardCardRow =>
      office.board.find((row) => row.id === cardId) ??
      refuse("not_found", BOARD_GONE_REFUSAL);
    const characterCount = (text: string) => [...text].length;
    const titleRule = (title: string): [string, string] | null => {
      if (title === "") return ["blank", "must not be blank"];
      if (characterCount(title) > BOARD_TITLE_MAX) {
        return ["too_long", `must have at most ${BOARD_TITLE_MAX} characters`];
      }
      if (BOARD_CONTROL_CHARACTERS.test(title)) {
        return ["control_character", "must not have control characters"];
      }
      if (hasFormatCharacter(title)) {
        return [
          "format_character",
          "must not have invisible or direction-changing characters",
        ];
      }
      return null;
    };
    const noteRule = (note: string): [string, string] | null => {
      if (characterCount(note) > BOARD_NOTE_MAX) {
        return ["too_long", `must have at most ${BOARD_NOTE_MAX} characters`];
      }
      if (BOARD_NOTE_CONTROL_CHARACTERS.test(note)) {
        return ["control_character", "must not have control characters"];
      }
      return null;
    };
    const checkBoardText = (
      title: string,
      note: string,
      linkFailures: { field: string; rule: string; message: string }[] = [],
    ) => {
      const failures = [
        ["title", titleRule(title)],
        ["note", noteRule(note)],
      ].flatMap(([field, rule]) =>
        rule === null ? [] : [{ field, rule: rule[0], message: rule[1] }],
      ) as { field: string; rule: string; message: string }[];
      failures.push(...linkFailures);
      if (failures.length === 0) return;
      refuse(
        "invalid",
        failures.map((item) => `${item.field} ${item.message}`).join("; "),
        failures,
      );
    };
    const BOARD_COMMENT_MAX = 4000;
    const BOARD_COMMENT_CAP = 500;
    const COMMENT_FIELDS: Record<string, string[]> = {
      "board.comment.add": ["card_id", "text"],
      "board.comment.edit": ["comment_id", "text"],
      "board.comment.delete": ["comment_id"],
    };
    type BoardActor = { kind: BoardCardRow["changer_kind"]; name?: string };
    const PERSON_ACTOR: BoardActor = { kind: "person" };
    /** One activity entry, kept as the server keeps it: the body entry holds
     * no text. */
    const recordBoardActivity = (
      cardId: string,
      kind: string,
      oldValue: string | null,
      newValue: string | null,
      by: BoardActor = PERSON_ACTOR,
    ): BoardActivityRow => {
      const entry: BoardActivityRow = {
        id: office.nextActivityId++,
        card_id: cardId,
        kind,
        old_value: oldValue,
        new_value: newValue,
        actor:
          by.kind === "agent"
            ? { kind: "agent", name: by.name }
            : { kind: by.kind },
        at: Date.now(),
      };
      office.boardActivity.push(entry);
      return entry;
    };
    const activityOf = (entry: BoardActivityRow) => ({
      id: entry.id,
      kind: entry.kind,
      old_value: entry.old_value,
      new_value: entry.new_value,
      actor: entry.actor,
      at: entry.at,
    });
    const commentsOf = (cardId: string) =>
      office.boardComments.filter((comment) => comment.card_id === cardId);
    const keepCommentCount = (row: BoardCardRow) => {
      row.comment_count = commentsOf(row.id).length;
    };
    const commentRule = (text: string): [string, string] | null => {
      if (text.trim() === "") return ["blank", "must not be blank"];
      if (characterCount(text) > BOARD_COMMENT_MAX) {
        return [
          "too_long",
          `must have at most ${BOARD_COMMENT_MAX} characters`,
        ];
      }
      if (BOARD_NOTE_CONTROL_CHARACTERS.test(text)) {
        return ["control_character", "must not have control characters"];
      }
      return null;
    };
    const checkCommentRequest = (
      kind: string,
      fields: Record<string, unknown>,
    ) => {
      const unknown = Object.keys(fields).find(
        (name) => !COMMENT_FIELDS[kind].includes(name),
      );
      if (unknown !== undefined) refuse("invalid", `unknown field ${unknown}`);
      if (!("text" in fields)) return;
      const rule = commentRule(String(fields.text));
      if (rule === null) return;
      refuse("invalid", `text ${rule[1]}`, [
        { field: "text", rule: rule[0], message: rule[1] },
      ]);
    };
    const publishBoardComment = (comment: BoardCommentRow) => {
      if (office.isBoardEventLost) return;
      pushEvent({
        type: "board.comment_changed",
        card_id: comment.card_id,
        comment,
      });
    };
    const addBoardComment = (
      cardId: string,
      text: string,
      author: BoardCommentRow["author"],
    ): BoardCommentRow => {
      const row = findBoardCard(cardId);
      if (commentsOf(row.id).length >= BOARD_COMMENT_CAP) {
        refuse(
          "invalid",
          `the card already has ${BOARD_COMMENT_CAP} comments, the comment cap`,
          [{ cap: BOARD_COMMENT_CAP }],
        );
      }
      const comment: BoardCommentRow = {
        id: `comment-${office.nextCommentId++}`,
        card_id: row.id,
        text,
        author,
        created_at: Date.now(),
        edited_at: null,
        mention_ids: mentionedAgentIds(text),
      };
      office.boardComments.push(comment);
      keepCommentCount(row);
      publishBoardComment(comment);
      return comment;
    };
    const findBoardComment = (commentId: unknown): BoardCommentRow =>
      office.boardComments.find((comment) => comment.id === commentId) ??
      refuse("not_found", "the comment is gone");
    const addCommentRequest = (fields: Record<string, unknown>) => {
      checkCommentRequest("board.comment.add", fields);
      return {
        comment: addBoardComment(String(fields.card_id), String(fields.text), {
          kind: "person",
        }),
      };
    };
    const editCommentRequest = (fields: Record<string, unknown>) => {
      checkCommentRequest("board.comment.edit", fields);
      const comment = findBoardComment(fields.comment_id);
      if (comment.author.kind !== "person") {
        refuse("refused", "only the person's own comment can be edited");
      }
      comment.text = String(fields.text);
      comment.edited_at = Date.now();
      comment.mention_ids = mentionedAgentIds(comment.text);
      publishBoardComment(comment);
      return { comment };
    };
    const deleteCommentRequest = (fields: Record<string, unknown>) => {
      checkCommentRequest("board.comment.delete", fields);
      const comment = findBoardComment(fields.comment_id);
      office.boardComments = office.boardComments.filter(
        (known) => known.id !== comment.id,
      );
      keepCommentCount(findBoardCard(comment.card_id));
      const entry = recordBoardActivity(
        comment.card_id,
        "comment_removed",
        comment.author.kind === "agent" ? comment.author.name : null,
        null,
      );
      if (!office.isBoardEventLost) {
        pushEvent({
          type: "board.comment_deleted",
          card_id: comment.card_id,
          comment_id: comment.id,
        });
        pushEvent({
          type: "board.activity_added",
          card_id: comment.card_id,
          entry: activityOf(entry),
        });
      }
      return { comment_id: comment.id };
    };
    const BOARD_ATTACHMENT_CAP = 20;
    const ATTACHMENT_MAX_BYTES = 10_485_760;
    const ATTACHMENT_PART_MAX = 524_288;
    const ATTACHMENT_OPEN_UPLOADS = 4;
    const ATTACHMENT_FIELDS: Record<string, string[]> = {
      "board.attachment.begin": ["card_id", "name", "size"],
      "board.attachment.part": ["upload_id", "index", "data"],
      "board.attachment.finish": ["upload_id"],
      "board.attachment.read": ["attachment_id", "offset"],
      "board.attachment.delete": ["attachment_id"],
    };
    const attachmentRefusal = (message: string): never =>
      refuse("invalid", message, [
        { field: "file", rule: "attachment", message },
      ]);
    const checkAttachmentRequest = (
      kind: string,
      fields: Record<string, unknown>,
    ) => {
      const unknown = Object.keys(fields).find(
        (name) => !ATTACHMENT_FIELDS[kind].includes(name),
      );
      if (unknown !== undefined) refuse("invalid", `unknown field ${unknown}`);
    };
    const attachmentsOf = (cardId: string) =>
      office.boardAttachments.filter(
        (attachment) => attachment.card_id === cardId,
      );
    const keepAttachmentCount = (row: BoardCardRow) => {
      row.attachment_count = attachmentsOf(row.id).length;
    };
    const decodedLength = (base64: string): number =>
      Math.floor((base64.length * 3) / 4) -
      (base64.endsWith("==") ? 2 : base64.endsWith("=") ? 1 : 0);
    const hasSignature = (kind: string, firstPart: string): boolean => {
      const signature = ATTACHMENT_SIGNATURES[kind];
      if (signature === undefined) return true;
      const head = atob(firstPart.slice(0, 16));
      if (kind === "webp") {
        return head.startsWith("RIFF") && head.slice(8, 12) === "WEBP";
      }
      return head.startsWith(signature);
    };
    const publishAttachmentChange = (
      attachment: BoardAttachmentRow,
      entry: BoardActivityRow,
    ) => {
      if (office.isBoardEventLost) return;
      pushEvent({
        type: "board.attachment_changed",
        card_id: attachment.card_id,
        attachment,
      });
      pushEvent({
        type: "board.activity_added",
        card_id: attachment.card_id,
        entry: activityOf(entry),
      });
    };
    const keepAttachment = (
      cardId: string,
      name: string,
      base64Parts: string[],
      author: BoardAttachmentRow["author"],
    ): BoardAttachmentRow => {
      const row = findBoardCard(cardId);
      const kind = attachmentKindOf(name) ?? "text";
      const attachment: BoardAttachmentRow = {
        id: `attachment-${office.nextAttachmentId++}`,
        card_id: row.id,
        name,
        kind,
        size: base64Parts.reduce((sum, part) => sum + decodedLength(part), 0),
        author,
        created_at: Date.now(),
        missing: false,
      };
      office.boardAttachments.push(attachment);
      office.attachmentFiles.set(attachment.id, base64Parts.join(""));
      keepAttachmentCount(row);
      const entry = recordBoardActivity(
        row.id,
        "attachment_added",
        null,
        name,
        author.kind === "agent"
          ? { kind: "agent", name: author.name }
          : undefined,
      );
      publishAttachmentChange(attachment, entry);
      return attachment;
    };
    const beginAttachmentRequest = (fields: Record<string, unknown>) => {
      checkAttachmentRequest("board.attachment.begin", fields);
      const row = findBoardCard(fields.card_id);
      const name = String(fields.name);
      const size = Number(fields.size);
      const kind = attachmentKindOf(name);
      if (kind === null)
        attachmentRefusal("the type of the file is not allowed");
      if (size > ATTACHMENT_MAX_BYTES) {
        attachmentRefusal("the file is larger than 10 MB");
      }
      if (attachmentsOf(row.id).length >= BOARD_ATTACHMENT_CAP) {
        attachmentRefusal(
          `the card already holds ${BOARD_ATTACHMENT_CAP} attachments`,
        );
      }
      if (office.attachmentUploads.size >= ATTACHMENT_OPEN_UPLOADS) {
        refuse("refused", "too many uploads are open on this connection");
      }
      const uploadId = `upload-${office.nextUploadId++}`;
      office.attachmentUploads.set(uploadId, {
        cardId: row.id,
        name,
        size,
        parts: [],
      });
      return { upload_id: uploadId };
    };
    const findUpload = (uploadId: unknown) =>
      office.attachmentUploads.get(String(uploadId)) ??
      refuse("not_found", "the upload is not open");
    const partAttachmentRequest = (fields: Record<string, unknown>) => {
      checkAttachmentRequest("board.attachment.part", fields);
      const upload = findUpload(fields.upload_id);
      const data = String(fields.data);
      if (Number(fields.index) !== upload.parts.length) {
        attachmentRefusal("the parts of the file are not in order");
      }
      if (decodedLength(data) > ATTACHMENT_PART_MAX) {
        attachmentRefusal("a part of the file is larger than 512 KiB");
      }
      upload.parts.push(data);
      return { received: upload.parts.length };
    };
    const finishAttachmentRequest = (fields: Record<string, unknown>) => {
      checkAttachmentRequest("board.attachment.finish", fields);
      const uploadId = String(fields.upload_id);
      const upload = findUpload(uploadId);
      office.attachmentUploads.delete(uploadId);
      const received = upload.parts.reduce(
        (sum, part) => sum + decodedLength(part),
        0,
      );
      if (received !== upload.size) {
        attachmentRefusal("the file is not as large as it said");
      }
      const kind = attachmentKindOf(upload.name) ?? "text";
      if (!hasSignature(kind, upload.parts[0] ?? "")) {
        attachmentRefusal(`the content of the file is not ${kind}`);
      }
      return {
        attachment: keepAttachment(upload.cardId, upload.name, upload.parts, {
          kind: "person",
        }),
      };
    };
    const readAttachmentRequest = (fields: Record<string, unknown>) => {
      checkAttachmentRequest("board.attachment.read", fields);
      const attachment =
        office.boardAttachments.find(
          (known) => known.id === fields.attachment_id,
        ) ?? refuse("not_found", "the attachment is gone");
      const file = office.attachmentFiles.get(attachment.id);
      if (file === undefined) {
        return { data: "", size: attachment.size, end: true, missing: true };
      }
      const bytes = Uint8Array.from(atob(file), (c) => c.charCodeAt(0));
      const offset = Number(fields.offset);
      const part = bytes.subarray(offset, offset + ATTACHMENT_PART_MAX);
      return {
        data: base64OfBytes(part),
        size: bytes.length,
        end: offset + part.length >= bytes.length,
        missing: false,
      };
    };
    const deleteAttachmentRequest = (fields: Record<string, unknown>) => {
      checkAttachmentRequest("board.attachment.delete", fields);
      const attachment =
        office.boardAttachments.find(
          (known) => known.id === fields.attachment_id,
        ) ?? refuse("not_found", "the attachment is gone");
      office.boardAttachments = office.boardAttachments.filter(
        (known) => known.id !== attachment.id,
      );
      office.attachmentFiles.delete(attachment.id);
      keepAttachmentCount(findBoardCard(attachment.card_id));
      const entry = recordBoardActivity(
        attachment.card_id,
        "attachment_removed",
        attachment.name,
        null,
      );
      if (!office.isBoardEventLost) {
        pushEvent({
          type: "board.attachment_removed",
          card_id: attachment.card_id,
          attachment_id: attachment.id,
        });
        pushEvent({
          type: "board.activity_added",
          card_id: attachment.card_id,
          entry: activityOf(entry),
        });
      }
      return { attachment_id: attachment.id };
    };
    const never = () => new Promise<never>(() => undefined);
    /** Runs one change with the outcome that is queued for it, if any. */
    const runBoardChange = async <Answer>(change: () => Answer) => {
      const outcome = office.boardOutcomes.shift();
      if (outcome?.kind === "fail") refuse(outcome.code, outcome.message);
      if (outcome?.kind === "hang") await never();
      if (outcome?.kind === "delay") {
        await new Promise((resolve) => setTimeout(resolve, outcome.ms));
      }
      if (outcome?.kind === "conflict") office.isConflictNext = true;
      office.isBoardEventLost = outcome?.kind === "lose_answer_and_event";
      const answer = change();
      office.isBoardEventLost = false;
      if (outcome?.kind === "delay_answer") {
        await new Promise((resolve) => setTimeout(resolve, outcome.ms));
      }
      if (outcome?.kind === "lose_answer") await never();
      if (outcome?.kind === "lose_answer_and_event") await never();
      return answer;
    };
    const createBoardCard = (fields: Record<string, unknown>) => {
      const key = String(fields.request_key);
      const stored = office.board.find((row) => row.request_key === key);
      if (stored !== undefined) {
        return { card: boardCard(stored), repeated: true };
      }
      const title = String(fields.title ?? "").trim();
      const note = String(fields.note ?? "")
        .replaceAll("\r\n", "\n")
        .replaceAll("\r", "\n");
      checkBoardText(title, note, linkRules(fields));
      if (office.board.length >= BOARD_CARD_CAP) {
        refuse("invalid", BOARD_CAP_REFUSAL, [{ cap: BOARD_CARD_CAP }]);
      }
      const status = String(fields.status);
      if (!BOARD_STATUSES.includes(status))
        refuse("invalid", "status is unknown");
      const row: BoardCardRow = {
        id: `card-${office.nextBoardId++}`,
        title,
        note,
        status,
        project_id:
          typeof fields.project_id === "string" ? fields.project_id : null,
        assignee_id:
          typeof fields.assignee_id === "string" ? fields.assignee_id : null,
        changer_kind: "person",
        changer_name: null,
        seq: nextBoardSeq(),
        version: 1,
        revision: 1,
        created_at: Date.now(),
        changed_at: Date.now(),
        request_key: key,
      };
      office.board.push(row);
      recordBoardActivity(row.id, "created", null, null);
      publishBoardCard(row);
      return { card: boardCard(row), repeated: false };
    };
    const moveBoardRequest = (fields: Record<string, unknown>) => {
      const row = findBoardCard(fields.card_id);
      const status = String(fields.status);
      if (!BOARD_STATUSES.includes(status)) {
        refuse("invalid", "status is unknown");
      }
      if (office.isConflictNext) {
        office.isConflictNext = false;
        const elsewhere = BOARD_STATUSES.find(
          (candidate) => candidate !== row.status && candidate !== status,
        );
        moveBoardCard(row, String(elsewhere));
      }
      if (row.status === status)
        return { card: boardCard(row), changed: false };
      if (row.version !== Number(fields.expected_version)) {
        boardConflict(row);
      }
      moveBoardCard(row, status);
      publishBoardCard(row);
      return { card: boardCard(row), changed: true };
    };
    const updateBoardRequest = (fields: Record<string, unknown>) => {
      const row = findBoardCard(fields.card_id);
      if (row.version !== Number(fields.expected_version)) boardConflict(row);
      const next = {
        title:
          typeof fields.title === "string" ? fields.title.trim() : row.title,
        note:
          typeof fields.note === "string"
            ? fields.note.replaceAll("\r\n", "\n").replaceAll("\r", "\n")
            : row.note,
      };
      const changesLink = (field: "project_id" | "assignee_id") =>
        field in fields && fields[field] !== row[field];
      checkBoardText(
        next.title,
        next.note,
        linkRules({
          project_id: changesLink("project_id") ? fields.project_id : null,
          assignee_id: changesLink("assignee_id") ? fields.assignee_id : null,
        }),
      );
      if (
        typeof fields.status === "string" &&
        !BOARD_STATUSES.includes(fields.status)
      ) {
        refuse("invalid", "status is unknown");
      }
      const isChanged =
        next.title !== row.title ||
        next.note !== row.note ||
        (typeof fields.status === "string" && fields.status !== row.status) ||
        changesLink("project_id") ||
        changesLink("assignee_id");
      if (!isChanged) return { card: boardCard(row), changed: false };
      if (next.title !== row.title) {
        recordBoardActivity(row.id, "title", row.title, next.title);
      }
      if (next.note !== row.note) {
        recordBoardActivity(row.id, "body", null, null);
      }
      row.title = next.title;
      row.note = next.note;
      if (changesLink("project_id")) {
        const project = (fields.project_id as string | null) ?? null;
        recordBoardActivity(row.id, "project", row.project_id, project);
        row.project_id = project;
      }
      if (changesLink("assignee_id")) {
        const assignee = (fields.assignee_id as string | null) ?? null;
        recordBoardActivity(row.id, "assignee", row.assignee_id, assignee);
        row.assignee_id = assignee;
      }
      if (typeof fields.status === "string" && fields.status !== row.status) {
        moveBoardCard(row, fields.status);
      } else {
        touchBoardCard(row);
      }
      publishBoardCard(row);
      return { card: boardCard(row), changed: true };
    };
    const deleteBoardRequest = (fields: Record<string, unknown>) => {
      const row = findBoardCard(fields.card_id);
      if (row.version !== Number(fields.expected_version)) boardConflict(row);
      removeBoardCard(row, { kind: "person" });
      return { card_id: row.id };
    };

    // The waiting lists of 0058: one queue per agent. The place and the wait
    // reason come from the queue, as the server derives them.
    interface WaitingRow {
      /** The quoted report's accept time of an answer row (0055). */
      quoted_at?: number | null;
      entry_id: string;
      version: number;
      kind: string;
      report_kind: string | null;
      task_id: string | null;
      task_name: string | null;
      sender: { kind: string; id: string | null; name: string };
      accepted_at: number;
      text: string;
      being_typed: boolean;
    }
    const WAITING_MAX_CHARACTERS = 8192;
    const WAITING_EDITABLE_KINDS = [
      "directive",
      "task_directive",
      "temp_objective",
      "scheduled_directive",
      "answer",
    ];
    const WAITING_KIND_LABELS: Record<string, string> = {
      answer: "answer",
      directive: "directive",
      temp_objective: "temp objective",
      end_notice: "end notice",
      scheduled_directive: "scheduled directive",
      briefing_update: "briefing update",
      references: "references",
      session_rename: "session name",
    };
    const WAITING_AGE_MS = 60_000;
    const SCHEDULE_SHORT_ID_LENGTH = 8;
    const waiting = {
      queues: {} as Record<string, WaitingRow[]>,
      headReasons: {} as Record<string, WaitingReason>,
      refusalsNext: [] as { request: string; code: string; message: string }[],
      nextEntry: 1,
    };
    const waitingQueue = (agentId: string): WaitingRow[] =>
      (waiting.queues[agentId] ??= []);
    const pushWaitingChanged = (agentId: string) =>
      pushEvent({ type: "directive.waiting.changed", agent_id: agentId });
    const waitingReason = (
      agentId: string,
      row: WaitingRow,
      place: number,
    ): WaitingReason => {
      if (row.being_typed) return { code: "being_typed" };
      if (place === 1) {
        return waiting.headReasons[agentId] ?? { code: "working_on_turn" };
      }
      return { code: "behind", count: place - 1 };
    };
    const waitingList = (agentId: string) => ({
      agent_id: agentId,
      entries: waitingQueue(agentId).map((row, index) => ({
        ...row,
        place: index + 1,
        editable: !row.being_typed && WAITING_EDITABLE_KINDS.includes(row.kind),
        reason: waitingReason(agentId, row, index + 1),
      })),
    });
    const waitingKindLabel = (row: WaitingRow): string => {
      if (row.kind === "task_directive") return `task directive ${row.task_id}`;
      if (row.kind === "report") return `report (${row.report_kind})`;
      return WAITING_KIND_LABELS[row.kind] ?? row.kind;
    };
    /** The detail frame of contracts section 5, around the texts. */
    const waitingDetail = (row: WaitingRow, middle: string): string => {
      const task = row.kind === "task_directive" ? `task ${row.task_id}: ` : "";
      const isScheduled = row.sender.kind === "schedule";
      const shortId = (row.sender.id ?? "").slice(0, SCHEDULE_SHORT_ID_LENGTH);
      const schedule = isScheduled
        ? ` of schedule ${row.sender.name} (${shortId})`
        : "";
      return `${task}${waitingKindLabel(row)}${schedule}${middle}`;
    };
    const recordWaitingChange = (
      agentId: string,
      row: WaitingRow,
      action: string,
      detail: string,
    ) => {
      const senderId = row.sender.kind === "agent" ? row.sender.id : null;
      if (senderId !== null && row.kind !== "end_notice") {
        record(senderId, action, "user", detail);
      }
      record(agentId, action, "user", detail);
    };
    /** The refusal that the first three checks of contracts section 4 give. */
    const waitingRefusal = (
      agentId: string,
      fields: Record<string, unknown>,
    ): { refusal: string; row: null } | { refusal: null; row: WaitingRow } => {
      const row = waitingQueue(agentId).find(
        (candidate) => candidate.entry_id === fields.entry_id,
      );
      if (row === undefined) return { refusal: "left_queue", row: null };
      if (row.being_typed) return { refusal: "typing_begun", row: null };
      if (row.version !== fields.version) {
        return { refusal: "changed", row: null };
      }
      return { refusal: null, row };
    };
    /** The rule that a new text breaks, or null. */
    const waitingTextRule = (text: string): string | null => {
      if (text.trim() === "") return "the text is blank";
      if (Array.from(text).length > WAITING_MAX_CHARACTERS) {
        return "the text is longer than 8,192 characters";
      }
      if (/\p{Cc}/u.test(text)) return "the text has a control character";
      return null;
    };
    const takeScriptedWaitingRefusal = (request: string) => {
      const index = waiting.refusalsNext.findIndex(
        (scripted) => scripted.request === request,
      );
      if (index < 0) return;
      const [scripted] = waiting.refusalsNext.splice(index, 1);
      refuse(scripted.code, scripted.message);
    };
    const waitingWithdraw = (fields: Record<string, unknown>) => {
      const agentId = findAgent(fields.agent_id).id;
      const outcome = waitingRefusal(agentId, fields);
      if (outcome.row === null) {
        return {
          withdrawn: false,
          refusal: outcome.refusal,
          list: waitingList(agentId),
        };
      }
      const queue = waitingQueue(agentId);
      queue.splice(queue.indexOf(outcome.row), 1);
      if (outcome.row.kind === "answer") {
        withdrawAnswer(agentId, outcome.row);
        return { withdrawn: true, list: waitingList(agentId) };
      }
      recordWaitingChange(
        agentId,
        outcome.row,
        "entry_withdrawn",
        `withdrawn by the person: ${waitingDetail(outcome.row, ` "${outcome.row.text}"`)}`,
      );
      pushWaitingChanged(agentId);
      if (outcome.row.kind === "references") {
        pushReferencesSettled(
          agentId,
          outcome.row.entry_id,
          "withdrawn",
          "withdrawn by the person",
        );
      }
      return { withdrawn: true, list: waitingList(agentId) };
    };
    const waitingEdit = (fields: Record<string, unknown>) => {
      const agentId = findAgent(fields.agent_id).id;
      const text = String(fields.text);
      const outcome = waitingRefusal(agentId, fields);
      const refused = (refusal: string, rule: string | null = null) => ({
        edited: false,
        refusal,
        rule,
        list: waitingList(agentId),
      });
      if (outcome.row === null) return refused(outcome.refusal);
      const row = outcome.row;
      if (!WAITING_EDITABLE_KINDS.includes(row.kind)) {
        return refused("not_editable");
      }
      const rule = waitingTextRule(text);
      if (rule !== null) return refused("invalid", rule);
      const oldText = row.text;
      row.text = text;
      row.version += 1;
      recordWaitingChange(
        agentId,
        row,
        "entry_edited",
        `edited by the person: ${waitingDetail(row, ` from "${oldText}" to "${text}"`)}`,
      );
      pushWaitingChanged(agentId);
      return { edited: true, version: row.version, list: waitingList(agentId) };
    };

    // The references message of 0091: one entry of kind `references` in the
    // queue, with the refusals of contract section 3 that a test can reach.
    const REFERENCES_LIMIT = 50;
    const REFERENCES_QUEUE_LIMIT = 20;
    const REFERENCES_BAD_START = /^\s*[!/#]/;
    const pushReferencesSettled = (
      agentId: string,
      entryId: string,
      outcome: string,
      reason: string | null,
    ) => {
      record(
        agentId,
        "references",
        "user",
        reason === null
          ? `${outcome} ${entryId}`
          : `${outcome} ${entryId}: ${reason}`,
      );
      pushEvent({
        type: "agent.references.settled",
        agent_id: agentId,
        entry_id: entryId,
        outcome,
        reason,
      });
    };
    const referencesRefusal = (
      agent: Agent,
      fields: Record<string, unknown>,
    ): { code: string; text: string } | null => {
      const count = (fields.references as unknown[]).length;
      if (count === 0) {
        return { code: "invalid", text: "The tray holds no reference." };
      }
      if (count > REFERENCES_LIMIT) {
        return {
          code: "invalid",
          text: `The tray holds ${REFERENCES_LIMIT} references`,
        };
      }
      if (UNANSWERABLE_STATUSES.includes(agent.status)) {
        return { code: "refused", text: "The agent does not run." };
      }
      if (REFERENCES_BAD_START.test(String(fields.message ?? ""))) {
        return {
          code: "invalid",
          text: "The message cannot start with !, / or #.",
        };
      }
      const excess =
        Array.from(String(fields.message ?? "")).length -
        WAITING_MAX_CHARACTERS;
      if (excess > 0) {
        return {
          code: "invalid",
          text: `The message is ${excess} characters too long.`,
        };
      }
      if (waitingQueue(agent.id).length >= REFERENCES_QUEUE_LIMIT) {
        return {
          code: "refused",
          text: `the queue of ${agent.name} is full: ${REFERENCES_QUEUE_LIMIT} directives wait`,
        };
      }
      return null;
    };
    let isNextReferencesAnswerLost = false;
    const sendReferences = (fields: Record<string, unknown>) => {
      const agent = findAgent(fields.agent_id);
      const refusal = referencesRefusal(agent, fields);
      if (refusal !== null) {
        record(agent.id, "references", "user", `refused: ${refusal.text}`);
        return refuse(refusal.code, refusal.text);
      }
      const queue = waitingQueue(agent.id);
      const waitsForWake = agent.status === "asleep";
      if (waitsForWake) beginDirectiveWake(agent, false);
      const count = (fields.references as unknown[]).length;
      const row: WaitingRow = {
        entry_id: `00000000-0000-4000-8000-${String(waiting.nextEntry++).padStart(12, "0")}`,
        version: 1,
        kind: "references",
        report_kind: null,
        task_id: null,
        task_name: null,
        sender: { kind: "person", id: null, name: "" },
        accepted_at: Date.now(),
        text: `References: ${count}`,
        being_typed: false,
      };
      queue.push(row);
      record(agent.id, "references", "user", `accepted ${row.entry_id}`);
      pushWaitingChanged(agent.id);
      return {
        entry_id: row.entry_id,
        position: queue.length,
        reason: waitingReason(agent.id, row, queue.length),
        waits_for_wake: waitsForWake,
      };
    };
    const settleReferences = (
      agentId: string,
      outcome: string,
      reason: string | null,
    ) => {
      const queue = waitingQueue(findAgent(agentId).id);
      const index = queue.findIndex((row) => row.kind === "references");
      const [row] = queue.splice(index, 1);
      pushWaitingChanged(agentId);
      pushReferencesSettled(agentId, row.entry_id, outcome, reason);
    };

    // The answer from Needs you (0055): one `answer` row in the agent's
    // queue, and its state on the item. The reasons are those of contracts
    // section 2; the two that need a server state the mock has no model of
    // (another session, a stopping server) come from `refusals`.
    const ANSWER_MAX_CHARACTERS = 8192;
    const ANSWERABLE_ITEM_KINDS = ["report", "waiting_for_input"];
    const UNANSWERABLE_STATUSES = [
      "interrupted",
      "stopped",
      "exited",
      "failed",
    ];
    const answerRowOf = (agentId: string) =>
      waitingQueue(agentId).find((row) => row.kind === "answer");
    const findNeedsYouItem = (agentId: string) =>
      office.needsYou.find((item) => item.agent_id === agentId);
    /** The `answer` object as the server sends it: the offer, place, and reason come from the item and the queue. */
    const shownAnswer = (item: NeedsYouItem): ItemAnswer => {
      const stored = item.answer ?? emptyAnswer();
      const row =
        stored.state === "waits" ? answerRowOf(item.agent_id) : undefined;
      const place =
        row === undefined
          ? stored.place
          : waitingQueue(item.agent_id).indexOf(row) + 1;
      return {
        ...stored,
        offered:
          ANSWERABLE_ITEM_KINDS.includes(item.kind) &&
          stored.state !== "typed_not_sent",
        place,
        wait_reason:
          row === undefined || place === null
            ? stored.wait_reason
            : {
                status: null,
                count: null,
                ...waitingReason(item.agent_id, row, place),
              },
      };
    };
    const answerReason = (fields: Record<string, unknown>): string | null => {
      const text = String(fields.text);
      if (text.trim() === "") return "the answer is blank";
      if (Array.from(text).length > ANSWER_MAX_CHARACTERS) {
        return "the answer has more than 8,192 characters";
      }
      if (/\p{Cc}/u.test(text)) {
        return "the answer holds a line break or another control character";
      }
      const agentId = String(fields.agent_id);
      const item = findNeedsYouItem(agentId);
      const agent = office.agents.find((known) => known.id === agentId);
      if (item === undefined || agent === undefined) return "the item is gone";
      if (UNANSWERABLE_STATUSES.includes(agent.status)) {
        return `the agent is ${agent.status}`;
      }
      if (!ANSWERABLE_ITEM_KINDS.includes(item.kind)) {
        return "the item is no longer answerable";
      }
      const isChanged =
        (item.report?.id ?? null) !== (fields.report_id ?? null) ||
        item.event_id !== fields.event_id;
      if (isChanged) return "the item changed";
      if (answerRowOf(agentId) !== undefined) {
        return "an answer waits for this agent; edit or withdraw it in the waiting list";
      }
      if (item.answer?.state === "typed_not_sent") {
        return "an answer was typed but not sent; open the terminal";
      }
      return null;
    };
    const answerFromNeedsYou = (fields: Record<string, unknown>) => {
      const agentId = String(fields.agent_id);
      const text = String(fields.text);
      const reason = answerReason(fields);
      const item = findNeedsYouItem(agentId);
      const agent = office.agents.find((known) => known.id === agentId);
      if (reason !== null || item === undefined || agent === undefined) {
        const refusal = reason ?? "the item is gone";
        record(
          agent?.id ?? null,
          "answer",
          "user",
          `answer refused: ${refusal}`,
        );
        return refuse("refused", refusal);
      }
      const quoted =
        item.report === null
          ? null
          : { kind: item.report.kind, at: item.report.at };
      const queue = waitingQueue(agentId);
      const row: WaitingRow = {
        entry_id: `00000000-0000-4000-8000-${String(waiting.nextEntry++).padStart(12, "0")}`,
        version: 1,
        kind: "answer",
        report_kind: quoted?.kind ?? null,
        quoted_at: quoted?.at ?? null,
        task_id: null,
        task_name: null,
        sender: { kind: "person", id: null, name: "" },
        accepted_at: Date.now(),
        text,
        being_typed: false,
      };
      queue.push(row);
      const place = queue.length;
      const waitsForWake = agent.status === "asleep";
      item.answer = {
        ...emptyAnswer(),
        state: "waits",
        quoted,
        waits_for_wake: waitsForWake,
        wake_result: waitsForWake ? "checking" : null,
      };
      // The server marks the agent's earlier notifications read (FR-005).
      readAgentRows(agentId);
      const quotedText =
        quoted === null
          ? ""
          : `, to the ${quoted.kind} report of ${new Date(quoted.at).toTimeString().slice(0, 5)}`;
      record(
        agentId,
        "answer",
        "user",
        `answer accepted at place ${place}${quotedText}: ${text}`,
      );
      pushWaitingChanged(agentId);
      pushNeedsYouChanged();
      return {
        result: "accepted",
        place,
        wait_reason: waitingReason(agentId, row, place),
        waits_for_wake: waitsForWake,
      };
    };
    /** A withdrawal in the waiting list: the item stays and shows the answer as not delivered (US3). */
    const withdrawAnswer = (agentId: string, row: WaitingRow) => {
      const item = findNeedsYouItem(agentId);
      const reason = "withdrawn by the person";
      if (item !== undefined) {
        item.answer = {
          ...emptyAnswer(),
          state: "not_delivered",
          reason,
          undelivered_text: row.text,
          quoted: item.answer?.quoted ?? null,
        };
      }
      record(
        agentId,
        "answer",
        "user",
        `answer withdrawn: ${reason}: ${row.text}`,
      );
      pushWaitingChanged(agentId);
      pushNeedsYouChanged();
    };

    // The requests that the real server answers, in the shapes of the
    // contract. Each change also sends the events that the server sends.
    const answer = async (
      kind: string,
      fields: Record<string, unknown>,
    ): Promise<unknown> => {
      const scripted = mock.office?.refusals?.[kind];
      if (scripted !== undefined) refuse(scripted.code, scripted.message);
      const setupRefusal = setupRefusals.get(kind);
      if (setupRefusal !== undefined) {
        setupRefusals.delete(kind);
        refuse("invalid", setupRefusal);
      }
      if (kind.startsWith("memory.meaning.")) {
        return (
          window.__mockMeaning?.answer(kind, fields) ?? {
            enabled: false,
            address: null,
            program: null,
            model: null,
            reach: null,
            state: "off",
            reason: null,
            prepared: 0,
            total: 0,
            failed: 0,
            unknown_secrets: [],
          }
        );
      }
      if (
        kind.startsWith("memory.") &&
        !kind.startsWith("memory.delete_question.")
      ) {
        return (
          window.__mockMemory?.answer(kind, fields) ??
          (kind === "memory.graph"
            ? { revision: "1", next: null, entries: [] }
            : { scopes: [] })
        );
      }
      switch (kind) {
        case "office.protection":
          return (
            mock.office?.protection ?? {
              state: "hidden_file_reads",
              reason: null,
            }
          );
        case "office.shared_service":
          return { runs: mock.office?.hasSharedService ?? false };
        case "token.regenerate":
          // The server answers, then closes every connection, this one too;
          // the core reconnects with the new token.
          setTimeout(() => {
            push({ status: "loading" });
            setTimeout(() => push({ status: "connected" }), 50);
          }, 0);
          return null;
        case "project.list":
          return office.projects;
        case "project.create": {
          const project = {
            id: `project-${office.nextId++}`,
            name: String(fields.name),
            folder: String(fields.folder),
          };
          office.projects.push(project);
          pushEvent({
            type: "project.changed",
            cause: "created",
            project_id: project.id,
          });
          return project;
        }
        case "project.rename": {
          const project = office.projects.find(
            (known) => known.id === fields.project_id,
          );
          if (project === undefined) {
            return refuse("not_found", "not found: the project does not exist");
          }
          const name = String(fields.name ?? "").trim();
          refuseTakenName(
            name,
            office.projects
              .filter((known) => known !== project)
              .map((known) => known.name),
            `project name ${name} is already used`,
          );
          if (project.name !== fields.expected_name) {
            refuse("conflict", `the project is now named ${project.name}`);
          }
          project.name = name;
          pushEvent({
            type: "project.changed",
            cause: "renamed",
            project_id: project.id,
          });
          return project;
        }
        case "project.folder_state":
          return {
            exists: !(mock.office?.missingFolders ?? []).includes(
              office.projects.find((known) => known.id === fields.project_id)
                ?.folder ?? "",
            ),
          };
        case "project.set_folder": {
          const project = office.projects.find(
            (known) => known.id === fields.project_id,
          );
          if (project === undefined) {
            return refuse("not_found", "not found: the project does not exist");
          }
          const folder = String(fields.folder);
          if (project.folder !== fields.expected_folder) {
            refuse(
              "conflict",
              `the folder of the project is now ${project.folder}`,
            );
          }
          if (folder === project.folder) return project;
          if (!folder.startsWith("/")) {
            refuse("invalid", "the folder must be an absolute path");
          }
          if (mock.office?.missingFolders?.includes(folder)) {
            refuse("invalid", "this folder does not exist on this machine");
          }
          project.folder = folder;
          pushEvent({
            type: "project.changed",
            cause: "folder_changed",
            project_id: project.id,
          });
          return { ...project };
        }
        case "project.delete": {
          const usingAgents = office.agents
            .filter((agent) => agent.project_id === fields.project_id)
            .map((agent) => agent.name);
          const usingTeams = treeOf()
            .teams.filter((team) => team.project_id === fields.project_id)
            .map((team) => team.name);
          if (usingAgents.length > 0 || usingTeams.length > 0) {
            const users = [
              ["agents", usingAgents],
              ["teams", usingTeams],
            ]
              .filter(([, names]) => names.length > 0)
              .map(
                ([kind, names]) =>
                  `the ${kind} ${(names as string[]).join(", ")}`,
              );
            const project = office.projects.find(
              (known) => known.id === fields.project_id,
            );
            refuse(
              "conflict",
              `project ${project?.name} is still used by ${users.join(" and ")}`,
            );
          }
          refuseOtherMemoryCount(
            String(fields.project_id),
            fields.expected_memory_entries,
          );
          office.projects = office.projects.filter(
            (project) => project.id !== fields.project_id,
          );
          pushEvent({
            type: "project.changed",
            cause: "deleted",
            project_id: fields.project_id,
          });
          clearGoneBoardLinks();
          return null;
        }
        case "agent.list":
          if (mock.office?.agentListDelayMs !== undefined) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.office?.agentListDelayMs),
            );
          }
          if (mock.office?.agentListFailure) {
            refuse(
              mock.office.agentListFailure.code,
              mock.office.agentListFailure.message,
            );
          }
          return office.agents;
        case "agent.list_archived":
          return office.archivedAgents;
        case "hierarchy.tree": {
          if (mock.hierarchyTreeFailure && !hierarchyTreeFailedOnce) {
            hierarchyTreeFailedOnce = true;
            refuse(
              mock.hierarchyTreeFailure.code,
              mock.hierarchyTreeFailure.message,
            );
          }
          return office.hierarchy ?? { ceo: null, teams: [], unassigned: [] };
        }
        case "hierarchy.descendants": {
          // An archived agent has the agents of its set below it by last
          // place, as the count of its permanent delete (0044/FR-007).
          if (
            office.archivedAgents.some((known) => known.id === fields.agent_id)
          ) {
            return { count: archivedBelow(String(fields.agent_id)).length };
          }
          findAgent(fields.agent_id);
          return { count: descendantsOf(String(fields.agent_id)).length };
        }
        case "team.create": {
          const name = String(fields.name ?? "");
          if (name.trim() === "")
            refuse("invalid", "invalid: team name must not be empty");
          const tree = treeOf();
          const clash = tree.teams.some(
            (team) => team.name.toLowerCase() === name.toLowerCase(),
          );
          if (clash)
            refuse("conflict", `conflict: a team named ${name} already exists`);
          const team: TreeTeamRow = {
            id: `team-${office.nextId++}`,
            name,
            project_id: (fields.project_id as string) ?? null,
            created_at: Date.now(),
            lead: null,
            members: [],
          };
          tree.teams.push(team);
          pushEvent({ type: "hierarchy.changed", cause: "team.created" });
          return { id: team.id, name: team.name, lead: null };
        }
        case "team.rename": {
          const tree = treeOf();
          const team = tree.teams.find((known) => known.id === fields.team_id);
          if (team === undefined) {
            return refuse("not_found", "not found: the team does not exist");
          }
          const name = String(fields.name ?? "").trim();
          refuseTakenName(
            name,
            tree.teams
              .filter((known) => known !== team)
              .map((known) => known.name),
            `a team named ${name} already exists`,
          );
          if (team.name !== fields.expected_name) {
            refuse("conflict", `the team is now named ${team.name}`);
          }
          team.name = name;
          pushEvent({ type: "hierarchy.changed", cause: "team.renamed" });
          return { id: team.id, name: team.name };
        }
        case "team.delete": {
          if (fields.confirm !== true) {
            return refuse("invalid", "invalid: confirm must not be empty");
          }
          const tree = treeOf();
          const team = tree.teams.find((known) => known.id === fields.team_id);
          if (team === undefined) {
            return refuse("not_found", "not found: the team does not exist");
          }
          refuseOtherMemoryCount(team.id, fields.expected_memory_entries);
          const answer = deleteTeamRow(team);
          if (team.lead !== null) record(team.lead.id, "team_delete");
          return answer;
        }
        case "memory.delete_question.open": {
          const id = String(
            fields.team_id ?? fields.project_id ?? fields.agent_id,
          );
          await new Promise((resolve) =>
            setTimeout(resolve, mock.office?.memoryCountDelayMs ?? 0),
          );
          if (mock.office?.memoryCountFailure !== undefined) {
            refuse("internal", mock.office.memoryCountFailure);
          }
          const questionId = `delete-question-${office.nextId++}`;
          office.deleteQuestions.set(questionId, id);
          return {
            question_id: questionId,
            entry_count: office.memoryEntryCounts[id] ?? 0,
          };
        }
        case "memory.delete_question.close":
          office.deleteQuestions.delete(String(fields.question_id));
          return {};
        case "agent.move": {
          const tree = treeOf();
          const agentId = String(fields.agent_id);
          const now = placeNow(agentId);
          if (
            now.teamId !== (fields.expected_team_id ?? null) ||
            now.role !== (fields.expected_role ?? null)
          ) {
            refuse("conflict", "the agent is no longer at that place");
          }
          if (now.role === "ceo" || now.role === "lead") {
            refuse("refused", `refused: is_${now.role}`);
          }
          const target =
            fields.team_id == null
              ? null
              : tree.teams.find((team) => team.id === fields.team_id);
          if (target === undefined) {
            refuse("not_found", "not found: the team does not exist");
          }
          return changePlaces("agent.moved", () => {
            removeFromPlace(agentId);
            if (target === null || target === undefined) {
              tree.unassigned.push({ id: agentId, role: null });
            } else {
              target.members.push({ id: agentId, role: "member" });
            }
          });
        }
        case "team.move": {
          const team = treeOf().teams.find(
            (known) => known.id === fields.team_id,
          );
          if (team === undefined) {
            return refuse("not_found", "not found: the team does not exist");
          }
          if (team.project_id !== (fields.expected_project_id ?? null)) {
            refuse("conflict", "the team is no longer in that project");
          }
          return changePlaces("team.moved", () => {
            team.project_id = (fields.project_id as string | null) ?? null;
          });
        }
        case "team.change_lead": {
          const team = treeOf().teams.find(
            (known) => known.id === fields.team_id,
          );
          if (team === undefined) {
            return refuse("not_found", "not found: the team does not exist");
          }
          const oldLead = team.lead;
          if ((oldLead?.id ?? null) !== fields.expected_lead_id) {
            refuse(
              "conflict",
              oldLead === null
                ? "the team has no lead now"
                : `the team's lead is now ${nameOfAgent(oldLead.id)}`,
            );
          }
          const newLeadId = String(fields.new_lead_id);
          const now = placeNow(newLeadId);
          const isCandidate =
            (now.role === "member" && now.teamId === team.id) ||
            now.role === null;
          if (!isCandidate) {
            refuse(
              "conflict",
              `${nameOfAgent(newLeadId)} can no longer take the lead`,
            );
          }
          return changePlaces("lead.changed", () => {
            removeFromPlace(newLeadId);
            team.lead = { id: newLeadId, role: "lead" };
            if (oldLead === null) return;
            if (fields.old_lead_stays === true) {
              team.members.unshift({ id: oldLead.id, role: "member" });
            } else {
              treeOf().unassigned.push({ id: oldLead.id, role: null });
            }
          });
        }
        case "agent.create": {
          // The agent-module refusal kinds (invalid, not_found, conflict) are
          // unreachable on this branch: the real core drops `role` until S5
          // slice 2 wires create_role_agent onto agent.create.
          const agent = createAgentRow(fields);
          try {
            placeByRole(
              agent.id,
              fields.role as Record<string, unknown> | undefined,
            );
          } catch (refusal) {
            // A refused place leaves no agent behind (0002/FR-003).
            office.agents = office.agents.filter((known) => known !== agent);
            throw refusal;
          }
          pushEvent({ type: "agent.changed", agent });
          if (agent.temp) pushEvent({ type: "temp.changed" });
          treeChanged("agent.placed");
          record(agent.id, "create");
          return agent;
        }
        case "template.list":
          return {
            templates: structuredClone(
              [...office.templates].sort((first, second) =>
                first.name
                  .toLowerCase()
                  .localeCompare(second.name.toLowerCase()),
              ),
            ),
          };
        case "template.save": {
          const name = String(fields.name ?? "").trim();
          const body = (fields.body ?? {}) as Body;
          const reasons = [
            ...(name === "" ? ["the template name is empty"] : []),
            ...bodyReasons(String(fields.kind), body),
          ];
          if (reasons.length > 0) refuse("invalid", reasons.join("\n"));
          const known =
            fields.template_id === undefined
              ? undefined
              : findTemplate(fields.template_id);
          const others = office.templates.filter((row) => row !== known);
          if (
            others.some((row) => row.name.toLowerCase() === name.toLowerCase())
          ) {
            refuse("conflict", `template name "${name}" is already used`);
          }
          const saved = {
            id: known?.id ?? `template-${office.nextId++}`,
            name,
            kind: fields.kind as "agent" | "team",
            body: structuredClone(body),
            updated_at: Date.now(),
          };
          office.templates = [...others, saved];
          pushTemplatesChanged();
          return { template: structuredClone(saved) };
        }
        case "template.delete": {
          const template = findTemplate(fields.template_id);
          office.templates = office.templates.filter((row) => row !== template);
          pushTemplatesChanged();
          return {};
        }
        case "template.from_agent": {
          const agent = findAgent(fields.agent_id);
          const additions = office.additions[agent.id];
          return {
            body: {
              body_version: 1,
              name_pattern: `${agent.name}-{n}`,
              command: agent.command,
              working_folder: agent.working_folder,
              additions: {
                flags: structuredClone(additions.flags),
                env: structuredClone(additions.env),
                startup_prompt: additions.startup_prompt,
              },
              role: roleOfAgent(agent.id),
              own_worktree: Boolean(agent.worktree),
            },
          };
        }
        case "template.create_agent": {
          const template = findTemplate(fields.template_id);
          const body = template.body as Body;
          const place = fields.place as Body | undefined;
          const team =
            place === undefined
              ? null
              : (treeOf().teams.find((known) => known.id === place.team_id) ??
                refuse("invalid", `team ${place.team_id} does not exist`));
          const name = expandName(
            String(body.name_pattern),
            team?.name ?? null,
            [],
          );
          const agent = createFromBody(body, name, fields.project_id ?? null);
          const role = body.role as string | null;
          placeByRole(
            agent.id,
            role === null || role === undefined
              ? undefined
              : {
                  kind: role,
                  parent_agent_id: place?.parent_agent_id,
                  team_id: place?.team_id,
                },
          );
          pushEvent({ type: "agent.changed", agent });
          if (role) treeChanged("agent.placed");
          record(agent.id, "create");
          return {
            agent: { ...agent, role: role ?? null, team: team?.name ?? null },
          };
        }
        case "template.create_team": {
          const template = findTemplate(fields.template_id);
          const body = template.body as Body;
          const teamName = String(fields.team_name ?? "").trim();
          const tree = treeOf();
          if (
            tree.teams.some(
              (known) => known.name.toLowerCase() === teamName.toLowerCase(),
            )
          ) {
            refuse("conflict", `team name "${teamName}" is already used`);
          }
          if (tree.ceo?.id !== fields.parent_agent_id) {
            refuse("refused", "a team lead sits under the CEO");
          }
          const planned: string[] = [];
          const planEntry = (entry: Body) => {
            const name = expandName(
              String(entry.name_pattern),
              teamName,
              planned,
            );
            planned.push(name);
            return { entry, name };
          };
          const leadPlan = planEntry(body.lead);
          const memberPlans = (body.members as Body[]).flatMap((member) =>
            Array.from({ length: Number(member.count) }, () =>
              planEntry(member.entry),
            ),
          );
          const projectId = fields.project_id ?? null;
          refuseOwnWorktreeOutsideRepository(
            [body.lead, ...(body.members as Body[]).map((m) => m.entry)],
            projectId,
          );
          const lead = createFromBody(leadPlan.entry, leadPlan.name, projectId);
          const members = memberPlans.map((plan) =>
            createFromBody(plan.entry, plan.name, projectId),
          );
          const team: TreeTeamRow = {
            id: `team-${office.nextId++}`,
            name: teamName,
            project_id: (projectId as string | null) ?? null,
            created_at: Date.now(),
            lead: { id: lead.id, role: "lead" },
            members: members.map((member) => ({
              id: member.id,
              role: "member",
            })),
          };
          tree.teams.push(team);
          const created = [lead, ...members];
          for (const agent of created) {
            pushEvent({ type: "agent.changed", agent });
            record(agent.id, "create");
          }
          pushEvent({ type: "hierarchy.changed", cause: "team.created" });
          return {
            team: {
              id: team.id,
              name: team.name,
              project_id: team.project_id,
              lead_agent_id: lead.id,
            },
            agents: created,
          };
        }
        case "template.export": {
          const text = JSON.stringify({
            format: "office-harness-templates",
            version: 1,
            templates: office.templates.map((row) => ({
              name: row.name,
              kind: row.kind,
              body: withoutEnvironmentValues(row.body as Body),
            })),
          });
          return { text };
        }
        case "template.import.preview":
          return { templates: readTemplateFile(String(fields.text ?? "")) };
        case "template.import.confirm": {
          const entries = readTemplateFile(String(fields.text ?? ""));
          for (const entry of entries) {
            office.templates.push({
              id: `template-${office.nextId++}`,
              name: entry.save_name,
              kind: entry.kind,
              body: entry.body,
              updated_at: Date.now(),
            });
          }
          pushTemplatesChanged();
          // As the real server: only the new ones; the event holds the whole list.
          return {
            templates: structuredClone(office.templates.slice(-entries.length)),
          };
        }
        case "agent.worktree_info": {
          const repository = repositoryOf(fields);
          if (repository === undefined) return { in_repository: false };
          return {
            in_repository: true,
            base: repository.base,
            base_is_branch: repository.baseIsBranch ?? true,
            branches: repository.branches,
            branch_name: repository.branchName,
            subfolder: repository.folder.slice(repository.root.length + 1),
            shares_dependencies:
              office.settings[DEPENDENCY_LINKS_KEY] !== "off",
          };
        }
        case "agent.worktree_status":
          return (fields.agent_ids as string[]).flatMap((id) => {
            const status = worktreeStatusOf(findAnyAgent(id));
            return status === undefined ? [] : [status];
          });
        case "agent.start":
        case "agent.new_task": {
          const agent = findAgent(fields.agent_id);
          const session = startSession(agent, null);
          if (kind === "agent.new_task") setTask(agent, null);
          record(agent.id, kind === "agent.start" ? "start" : "new_task");
          return session;
        }
        case "session.continue": {
          const agentId = Object.keys(office.sessions).find((id) =>
            office.sessions[id].some(
              (session) => session.id === fields.session_id,
            ),
          );
          const agent = findAgent(agentId);
          const picked = office.sessions[agent.id].find(
            (known) => known.id === fields.session_id,
          );
          const refusal =
            picked === undefined ? null : refusalOf(agent, picked);
          if (refusal !== null) refuse("refused", refusal);
          const session = startSession(agent, String(fields.session_id));
          record(agent.id, "continue");
          if (picked?.task_id !== undefined) {
            // The server lists one line per task session, built from its
            // latest run, and the agent's current task becomes that task (0052).
            const {
              session_name,
              task_id,
              task_name,
              name_in_cli,
              can_reopen,
            } = picked;
            Object.assign(session, {
              session_name,
              task_id,
              task_name,
              name_in_cli,
              can_reopen,
              started_at: picked.started_at,
              last_used_at: session.started_at,
            });
            office.sessions[agent.id] = office.sessions[agent.id].filter(
              (known) => known.id !== picked.id,
            );
            Object.assign(agent, { task_id, task_name });
            record(
              agent.id,
              "task_session_reopened",
              "user",
              `task ${task_id}`,
            );
          }
          return session;
        }
        case "agent.stop": {
          // include_descendants false stops only the agent itself; the real
          // server (subtree_handler.affected) never refuses a plain stop for
          // having descendants.
          const agentId = String(fields.agent_id);
          const agent = findAgent(agentId);
          const descendants = descendantsOf(agentId);
          if (fields.include_descendants === true) {
            for (const below of descendants) {
              const stopped = findAgent(below);
              endSessions(stopped.id);
              setStatus(stopped, "stopped");
            }
          }
          if (mock.stopDelayMs) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.stopDelayMs),
            );
          }
          endSessions(agent.id);
          setStatus(agent, "stopped");
          record(agentId, "stop");
          return null;
        }
        case "temp.list": {
          const rows = office.agents.flatMap((agent) =>
            agent.temp === null || agent.temp === undefined
              ? []
              : [
                  {
                    agent,
                    creator_name: "the person",
                    parent_name: null,
                    run_seconds: 0,
                    quiet_seconds: null,
                    ...mock.office?.tempRows?.[agent.id],
                  },
                ],
          );
          return {
            temps: structuredClone(rows),
            finished: structuredClone(office.finishedTemps),
          };
        }
        case "temp.end": {
          const agent = findAgent(fields.agent_id);
          if (!agent.temp) refuse("invalid", "the agent is not a temp");
          endTempRow(agent, "ended by the person");
          return {};
        }
        case "temp.dismiss": {
          const before = office.finishedTemps.length;
          office.finishedTemps = office.finishedTemps.filter(
            (entry) => entry.id !== fields.entry_id,
          );
          if (office.finishedTemps.length === before) {
            refuse("not_found", "no such finished temp");
          }
          pushEvent({ type: "temp.changed" });
          return {};
        }
        case "agent.archive":
          return archiveAgent(fields);
        case "agent.restore":
          return restoreAgent(fields);
        case "agent.delete": {
          const agentId = String(fields.agent_id);
          if (office.archivedAgents.some((known) => known.id === agentId)) {
            return deleteArchivedAgent(agentId, fields);
          }
          const target = findAgent(agentId);
          if (!isTempAgent(target)) {
            refuse("refused", `${target.name} is active; archive it first`, {
              reason: "not_archived",
            });
          }
          const descendants = descendantsOf(agentId);
          const settled = settleWorktrees(
            [...descendants].reverse().concat(agentId),
            fields,
          );
          if (descendants.length > 0) {
            const subject =
              descendants.length === 1 ? "descendant" : "descendants";
            if (fields.include_descendants !== true) {
              refuse(
                "conflict",
                `conflict: the agent still has ${descendants.length} ${subject}; delete them too by sending include_descendants=true and descendant_count ${descendants.length}`,
              );
            }
            const count = Number(fields.descendant_count ?? -1);
            if (count !== descendants.length) {
              refuse(
                "conflict",
                `conflict: the agent has ${descendants.length} ${subject} now; send descendant_count ${descendants.length} to confirm the delete`,
              );
            }
            for (const below of descendantsOf(agentId)) {
              office.agents = office.agents.filter(
                (known) => known.id !== below,
              );
              pushEvent({ type: "agent.deleted", agent_id: below });
            }
          }
          office.agents = office.agents.filter((known) => known.id !== agentId);
          clearNeedsYou((item) => item.agent_id === agentId);
          removeFromTree([...descendantsOf(agentId), agentId]);
          pushEvent({ type: "agent.deleted", agent_id: agentId });
          clearGoneBoardLinks();
          treeChanged("agent.deleted");
          record(agentId, "delete");
          return settled;
        }
        case "agent.additions.get": {
          const agent = findAnyAgent(fields.agent_id);
          return {
            ...office.additions[agent.id],
            applies_next_session: isActive(agent.status),
          };
        }
        case "agent.additions.set": {
          const agent = findAgent(fields.agent_id);
          const saved = {
            ...(fields.additions as AdditionsView),
            updated_at: Date.now(),
            applies_next_session: isActive(agent.status),
          };
          office.additions[agent.id] = saved;
          pushEvent({
            type: "agent.additions.changed",
            agent_id: agent.id,
            additions: saved,
          });
          return saved;
        }
        case "agent.task.set": {
          const agent = findAgent(fields.agent_id);
          const text = String(fields.text ?? "");
          if ([...text].length > TASK_TEXT_MAX_CHARACTERS) {
            refuse("invalid", "a task text has at most 8,192 characters");
          }
          const task =
            text.trim() === ""
              ? null
              : { text, set_at: Date.now(), source: "user" as const };
          setTask(agent, task);
          record(agent.id, "task_text");
          if (mock.office?.setTaskDelayMs) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.office?.setTaskDelayMs),
            );
          }
          return { ...agent, last_line: null };
        }
        case "agent.update":
          return updateDefinition(fields);
        case "agent.persona.set": {
          const agent = findAgent(fields.agent_id);
          const before = agent.persona ?? null;
          agent.persona = personaOf(
            typeof fields.persona === "string"
              ? withPlaceholders(fields.persona)
              : fields.persona,
          );
          if (agent.persona === before) return structuredClone(agent);
          pushEvent({
            type: "agent.definition.changed",
            agent: definitionOf(agent),
          });
          record(
            agent.id,
            "persona_change",
            "user",
            `old: ${before ?? "none"}; new: ${agent.persona ?? "none"}`,
          );
          return structuredClone(agent);
        }
        case "agent.briefing.get": {
          const agent = findAnyAgent(fields.agent_id);
          if (office.briefingFailuresLeft > 0) {
            office.briefingFailuresLeft -= 1;
            refuse("failed", "the office could not read the briefing");
          }
          return briefingOf(agent);
        }
        case "agent.system_prompt.get":
          refuseSeededFailure(kind);
          return systemPromptOf(findAnyAgent(fields.agent_id));
        case "agent.system_prompt.set": {
          refuseSeededFailure(kind);
          const agent = findAgent(fields.agent_id);
          if (!systemPromptOf(agent).is_expert_mode) {
            refuse("refused", "Expert mode is off for this agent");
          }
          const text = String(fields.text ?? "").replaceAll("\r\n", "\n");
          const rule = systemPromptRule(text);
          if (rule !== null) refuse("invalid", rule);
          changeSystemPrompt(agent.id, { customText: withPlaceholders(text) });
          return systemPromptOf(agent);
        }
        case "agent.system_prompt.restore": {
          refuseSeededFailure(kind);
          const agent = findAgent(fields.agent_id);
          if (systemPromptOf(agent).can_restore) {
            changeSystemPrompt(agent.id, { customText: null });
          }
          return systemPromptOf(agent);
        }
        case "agent.expert_mode.set": {
          refuseSeededFailure(kind);
          const agent = findAgent(fields.agent_id);
          changeSystemPrompt(agent.id, { isExpertMode: fields.is_on === true });
          return systemPromptOf(agent);
        }
        case "session.rename": {
          const agent = findAgent(fields.agent_id);
          const current = office.sessions[agent.id]?.[0];
          if (current === undefined) {
            return refuse("invalid", "the agent has no session yet");
          }
          const name =
            typeof fields.name === "string"
              ? withPlaceholders(fields.name)
              : null;
          if (name !== null && name !== name.trim()) {
            return refuse("invalid", "name must not start or end with a space");
          }
          const before = current.session_name;
          if (name === null) {
            delete current.session_name;
            delete current.name_in_cli;
          } else {
            current.session_name = name;
            current.name_in_cli = false;
          }
          record(
            agent.id,
            "session_rename",
            "user",
            `from ${before ?? "none"} to ${name ?? "none"}`,
          );
          return {
            agent_id: agent.id,
            session_name: name,
            cli: "office_only",
            reason: "the agent does not run",
          };
        }
        case "session.list":
          return sessionsWithOrigin(String(fields.agent_id));
        case "notification.list": {
          const unread = office.notifications.filter(
            (row) => row.read_at === null,
          );
          const read = office.notifications.filter(
            (row) => row.read_at !== null,
          );
          const byAge = (first: NotificationRow, second: NotificationRow) =>
            second.created_at - first.created_at;
          return [...unread.sort(byAge), ...read.sort(byAge)].slice(0, 500);
        }
        case "notification.read": {
          const row = office.notifications.find(
            (known) => known.id === fields.notification_id,
          );
          if (row === undefined) {
            return refuse("not_found", "not found: no such notification");
          }
          row.read_at ??= Date.now();
          clearNeedsYou(
            (item) =>
              item.origin_notification_id === row.id && !holdsQuestion(item),
          );
          return null;
        }
        case "notification.read_agent": {
          if (mock.office?.readAgentDelayMs) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.office?.readAgentDelayMs),
            );
          }
          readAgentRows(String(fields.agent_id));
          // 0107: a look from the detail keeps an item that holds a report,
          // and every open keeps a question.
          clearNeedsYou(
            (item) =>
              item.agent_id === fields.agent_id &&
              !holdsQuestion(item) &&
              !(fields.keep_item === true && item.report !== null),
          );
          return null;
        }
        case "needs_you.list":
          return { items: needsYouEntries() };
        case "needs_you.confirm": {
          const entry = office.confirmations.find(
            (known) => known.item_id === fields.item_id,
          );
          if (entry === undefined) {
            return refuse("conflict", "the item is gone");
          }
          if (entry.state !== "open") {
            return refuse("conflict", "the item is no longer waiting");
          }
          // The server lists only open items, so a decided one leaves the list.
          const outcome = office.confirmOutcomes[entry.item_id] ?? {
            state: fields.accept === true ? "accepted" : "declined",
            reason: null,
          };
          office.confirmations = office.confirmations.filter(
            (known) => known !== entry,
          );
          // The server sends the list at the claim, runs the action, and
          // sends the list again when the item ended.
          pushNeedsYouChanged();
          if (
            entry.action === "own_change" &&
            String(outcome.state) === "accepted"
          ) {
            office.pendingChanges[entry.asker_id] = {
              pending_command: entry.new_command ?? null,
              pending_folder: null,
            };
          }
          if (fields.accept === true) pushNeedsYouChanged();
          await decisionAnswers.gate;
          return outcome;
        }
        case "agent.pending_change":
          findAgent(fields.agent_id);
          return (
            office.pendingChanges[String(fields.agent_id)] ?? {
              pending_command: null,
              pending_folder: null,
            }
          );
        case "agent.cancel_pending_change":
          findAgent(fields.agent_id);
          delete office.pendingChanges[String(fields.agent_id)];
          return null;
        case "needs_you.answer":
          return answerFromNeedsYou(fields);
        case "needs_you.document.read": {
          const content =
            office.documents.get(String(fields.document_id)) ??
            refuse("not_found", "the document is missing");
          const bytes = new TextEncoder().encode(content);
          const offset = Number(fields.offset);
          const part = bytes.subarray(offset, offset + ATTACHMENT_PART_MAX);
          return {
            data: base64OfBytes(part),
            size: bytes.length,
            end: offset + part.length >= bytes.length,
            fingerprint: `${String(fields.document_id)}:${content.length}`,
          };
        }
        case "needs_you.dismiss": {
          const agentId = String(fields.agent_id);
          const held = office.needsYou.find(
            (item) => item.agent_id === agentId,
          );
          if (held === undefined) {
            return refuse("not_found", "no needs-you item for the agent");
          }
          if (
            fields.event_id !== undefined &&
            fields.event_id !== held.event_id
          ) {
            return refuse("conflict", "the item changed");
          }
          clearNeedsYou((item) => item.agent_id === agentId);
          return { items: orderedNeedsYou() };
        }
        case "agent.references.send":
          takeScriptedWaitingRefusal(kind);
          if (isNextReferencesAnswerLost) {
            isNextReferencesAnswerLost = false;
            sendReferences(fields);
            push({ status: "not_reachable" });
            return refuse("not_connected", "the server is not connected");
          }
          return sendReferences(fields);
        case "directive.waiting.list":
          takeScriptedWaitingRefusal(kind);
          return waitingList(findAgent(fields.agent_id).id);
        case "directive.waiting.withdraw":
          takeScriptedWaitingRefusal(kind);
          return waitingWithdraw(fields);
        case "directive.waiting.edit":
          takeScriptedWaitingRefusal(kind);
          return waitingEdit(fields);
        case "terminal.attach": {
          const agent = findAnyAgent(fields.agent_id);
          if (mock.office?.neverRunAgentIds?.includes(agent.id)) {
            return refuse(
              "not_found",
              `agent ${agent.id} has no running terminal and no saved output`,
            );
          }
          const text = mock.office?.snapshots?.[agent.id] ?? "";
          setTimeout(() => pushTerminalFrame(1, agent.id, text), 0);
          return null;
        }
        case "terminal.resize": {
          const agent = findAgent(fields.agent_id);
          if (agent.status === "stopped") {
            return refuse("not_found", `agent ${agent.id} is not running`);
          }
          return null;
        }
        case "terminal.input":
        case "terminal.detach":
          return null;
        case "board.list":
          if (office.isBoardListHungNext) {
            office.isBoardListHungNext = false;
            await new Promise<never>(() => undefined);
          }
          if (mock.office?.boardListDelayMs !== undefined) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.office?.boardListDelayMs),
            );
          }
          return { cards: boardOrdered().map(listedBoardCard) };
        case "board.get": {
          const row = findBoardCard(fields.card_id);
          const page = structuredClone({
            card: { ...boardCard(row), note: row.note },
            comments: commentsOf(row.id),
            attachments: attachmentsOf(row.id),
            activity: office.boardActivity
              .filter((entry) => entry.card_id === row.id)
              .sort((first, second) => second.id - first.id)
              .map(activityOf),
            activity_trimmed: office.activityTrimmedCardIds.includes(row.id),
          });
          const delayMs = office.boardGetDelayMs;
          office.boardGetDelayMs = 0;
          if (delayMs > 0) {
            await new Promise((resolve) => setTimeout(resolve, delayMs));
          }
          return page;
        }
        case "board.comment.add":
          return runBoardChange(() => addCommentRequest(fields));
        case "board.comment.edit":
          return runBoardChange(() => editCommentRequest(fields));
        case "board.comment.delete":
          return runBoardChange(() => deleteCommentRequest(fields));
        case "board.attachment.begin":
          return beginAttachmentRequest(fields);
        case "board.attachment.part":
          return partAttachmentRequest(fields);
        case "board.attachment.finish":
          return runBoardChange(() => finishAttachmentRequest(fields));
        case "board.attachment.read":
          return readAttachmentRequest(fields);
        case "board.attachment.delete":
          return runBoardChange(() => deleteAttachmentRequest(fields));
        case "board.create":
          return runBoardChange(() => createBoardCard(fields));
        case "board.move":
          return runBoardChange(() => moveBoardRequest(fields));
        case "board.update":
          return runBoardChange(() => updateBoardRequest(fields));
        case "board.delete":
          return runBoardChange(() => deleteBoardRequest(fields));
        case "schedule.list":
          return {
            schedules: structuredClone(office.schedules),
            zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
          };
        case "schedule.save":
          return saveSchedule(fields);
        case "schedule.switch": {
          const schedule = findSchedule(fields.schedule_id);
          const on = fields.on === true;
          requireScheduleVersion(schedule, fields);
          if (on && !schedule.on) {
            if (
              schedule.off_reason !== null &&
              schedule.off_reason in SWITCH_REFUSALS
            ) {
              refuse(
                "refused",
                `a switch on is refused: ${SWITCH_REFUSALS[schedule.off_reason]}`,
              );
            }
            if (nextDue(schedule.repeat, Date.now()) === null) {
              refuse("refused", `a switch on is refused: ${ONCE_PASSED}`);
            }
          }
          schedule.on = on;
          schedule.next_due = on ? nextDue(schedule.repeat, Date.now()) : null;
          // The person switching an agent-made schedule off keeps it off.
          schedule.off_reason =
            !on && schedule.maker?.kind === "agent"
              ? "switched_off_by_person"
              : null;
          recordScheduleChange(schedule, on ? "switched_on" : "switched_off", [
            "switched_on",
          ]);
          pushEvent({ type: "schedule.changed", schedule });
          return { schedule: structuredClone(schedule) };
        }
        case "schedule.run_now": {
          const schedule = findSchedule(fields.schedule_id);
          if (
            schedule.off_reason !== null &&
            schedule.off_reason !== "time_missed"
          ) {
            refuse(
              "refused",
              SWITCH_REFUSALS[schedule.off_reason] ??
                "the schedule is switched off by a policy",
            );
          }
          const runs = (office.scheduleRuns[schedule.id] ??= []);
          const now = Date.now();
          const temp = makeScheduledTemp(schedule);
          runs.unshift({
            id: office.nextId++,
            schedule_id: schedule.id,
            due: now,
            started: now,
            via: "now",
            result: "submitted",
            reason: null,
            temp,
          });
          if (temp !== null) schedule.last_temp = temp;
          pushEvent({ type: "schedule.changed", schedule });
          return { schedule_id: schedule.id };
        }
        case "schedule.delete": {
          const schedule = findSchedule(fields.schedule_id);
          requireScheduleVersion(schedule, fields);
          office.schedules = office.schedules.filter(
            (known) => known.id !== schedule.id,
          );
          delete office.scheduleRuns[schedule.id];
          pushEvent({ type: "schedule.removed", id: schedule.id });
          return { schedule_id: schedule.id };
        }
        case "schedule.history": {
          const schedule = findSchedule(fields.schedule_id);
          return {
            schedule_id: schedule.id,
            runs: structuredClone(
              (office.scheduleRuns[schedule.id] ?? []).slice(0, 20),
            ),
            changes: structuredClone(
              (office.scheduleChanges[schedule.id] ?? []).slice(0, 20),
            ),
          };
        }
        case "agent.cli_check":
          return {
            program: String(fields.command).split(" ")[0],
            ...(mock.cliCheck ?? { outcome: "signed_in" }),
          };
        case "agent.model_list": {
          const { isHeld, isOfficeGone, ...answer } = modelListOf(
            String(fields.preset),
          );
          if (isHeld)
            await new Promise<void>((resolve) => heldLists.push(resolve));
          if (isOfficeGone) refuse("not_connected", "not connected");
          return answer;
        }
        case "ceo_guide.get":
          if (mock.ceoGuide?.getFailure !== undefined) {
            throw mock.ceoGuide.getFailure;
          }
          return guideView();
        case "ceo_guide.save": {
          if (mock.ceoGuide?.saveFailure !== undefined) {
            throw mock.ceoGuide.saveFailure;
          }
          const text = String(fields.text ?? "").replaceAll("\r\n", "\n");
          const rule = mock.ceoGuide?.saveRefusal ?? guideRule(text);
          if (rule !== null) refuse("invalid", rule);
          guideCustom = withPlaceholders(text);
          guideHasNewerDefault = false;
          guideSavedAt = Date.now();
          return guideView();
        }
        case "ceo_guide.reset": {
          if (mock.ceoGuide?.resetFailure !== undefined) {
            throw mock.ceoGuide.resetFailure;
          }
          guideCustom = null;
          guideSavedAt = null;
          return guideView();
        }
        case "settings.get": {
          const answer = {
            key: fields.key,
            value:
              office.settings[String(fields.key)] ??
              SETTING_DEFAULTS[String(fields.key)] ??
              "",
          };
          if (
            fields.key === "last_view" &&
            mock.office?.lastViewDelayMs !== undefined
          ) {
            return new Promise((resolve) =>
              setTimeout(() => resolve(answer), mock.office?.lastViewDelayMs),
            );
          }
          return answer;
        }
        case "settings.set": {
          const key = String(fields.key);
          const value = String(fields.value ?? "");
          if (key === "last_view" && value.length > 1024) {
            refuse("invalid", "invalid: last_view is longer than 1 KiB");
          }
          const isLimit = key in LIMIT_DEFAULTS;
          if (isLimit && !/^[0-9]+$/.test(value))
            refuse("invalid", LIMIT_INVALID);
          if (isLimit && (Number(value) < 1 || Number(value) > 1000)) {
            refuse("invalid", LIMIT_INVALID);
          }
          const isIdleMinutes =
            /^[0-9]+$/.test(value) &&
            (value === "0" || (Number(value) >= 5 && Number(value) <= 1440));
          if (key === IDLE_SLEEP_KEY && !isIdleMinutes) {
            refuse("invalid", IDLE_SLEEP_INVALID);
          }
          const tempRule = TEMP_SETTING_RULES[key];
          if (
            tempRule !== undefined &&
            (!/^[0-9]+$/.test(value) ||
              Number(value) < tempRule.min ||
              Number(value) > tempRule.max)
          ) {
            refuse("invalid", tempRule.refusal);
          }
          if (key === DEPENDENCY_LINKS_KEY && !["on", "off"].includes(value)) {
            refuse("invalid", DEPENDENCY_LINKS_INVALID);
          }
          if (key === HOOK_STATUS_KEY && !["on", "off"].includes(value)) {
            refuse("invalid", HOOK_STATUS_INVALID);
          }
          if (
            key === AGENTS_MANAGE_SCHEDULES_KEY &&
            !["on", "off"].includes(value)
          ) {
            refuse("invalid", AGENTS_MANAGE_SCHEDULES_INVALID);
          }
          if (
            key === AGENTS_EDIT_DEFINITIONS_KEY &&
            !["on", "off"].includes(value)
          ) {
            refuse("invalid", AGENTS_EDIT_DEFINITIONS_INVALID);
          }
          if (
            key === AGENTS_CHANGE_STRUCTURE_KEY &&
            !["on", "off"].includes(value)
          ) {
            refuse("invalid", AGENTS_CHANGE_STRUCTURE_INVALID);
          }
          if (key === "setup_state") refuseUnknownSetupValues(value);
          const languageFailure = mock.office?.agentLanguageFailure;
          if (key === "agent_language" && languageFailure !== undefined) {
            refuse("internal", languageFailure);
          }
          office.settings[key] = value;
          settings.push({ key, value: fields.value });
          if (key === "setup_state") pushSetupChanged();
          return { key, value: fields.value };
        }
        case "secret.list":
          if (mock.office?.secrets?.listDelayMs !== undefined) {
            await new Promise((resolve) =>
              setTimeout(resolve, mock.office?.secrets?.listDelayMs),
            );
          }
          return {
            store: structuredClone(office.secretStore),
            secrets: structuredClone(office.secrets),
          };
        case "secret.set": {
          if (office.secretStore.state === "locked") {
            refuse(
              "refused",
              `the secret store is locked: ${String(office.secretStore.locked_reason)}`,
            );
          }
          const name = String(fields.name);
          const value = String(fields.value);
          if (!/^[A-Z][A-Z0-9_]{0,63}$/.test(name)) {
            refuse(
              "invalid",
              "the secret name must start with a letter A to Z",
            );
          }
          if (value.length < 8) {
            refuse("invalid", "the secret value is shorter than 8 bytes");
          }
          secretValues.set(name, value);
          if (guideCustom !== null) guideCustom = withPlaceholders(guideCustom);
          const known = office.secrets.find((secret) => secret.name === name);
          if (known === undefined) {
            office.secrets.push({
              name,
              version: 1,
              updated_at: Date.now(),
              created_at: Date.now(),
              unreadable: false,
              grants: [],
            });
          } else {
            known.version += 1;
            known.updated_at = Date.now();
            known.unreadable = false;
          }
          if (office.secretStore.state === "empty") {
            office.secretStore = { state: "ready", custody: "os_keyring" };
          }
          pushEvent({
            type: "secret.changed",
            cause: known === undefined ? "saved" : "replaced",
            name,
          });
          return {};
        }
        case "secret.delete": {
          const name = String(fields.name);
          if (office.secretStore.state === "locked") {
            refuse(
              "refused",
              `the secret store is locked: ${String(office.secretStore.locked_reason)}`,
            );
          }
          secretValues.delete(name);
          if (!office.secrets.some((secret) => secret.name === name)) {
            refuse("not_found", `no secret named ${name}`);
          }
          office.secrets = office.secrets.filter(
            (secret) => secret.name !== name,
          );
          pushEvent({ type: "secret.changed", cause: "deleted", name });
          return {};
        }
        case "secret.grant":
        case "secret.revoke": {
          const secret =
            office.secrets.find((known) => known.name === fields.name) ??
            refuse("not_found", `no secret named ${String(fields.name)}`);
          const held = secret.grants.some(
            (grant) => grant.agent_id === fields.agent_id,
          );
          if (kind === "secret.grant") {
            if (held) refuse("conflict", "the agent already holds this grant");
            secret.grants.push({
              agent_id: String(fields.agent_id),
              last_read_version: null,
              last_read_at: null,
            });
          } else {
            if (!held) refuse("conflict", "the agent holds no grant");
            secret.grants = secret.grants.filter(
              (grant) => grant.agent_id !== fields.agent_id,
            );
          }
          pushEvent({
            type: "secret.changed",
            cause: kind === "secret.grant" ? "granted" : "revoked",
            name: secret.name,
          });
          return {};
        }
        case "secret.reset": {
          if (fields.confirm_count !== office.secrets.length) {
            refuse(
              "conflict",
              `the store holds ${office.secrets.length} secrets, not ${String(fields.confirm_count)}`,
            );
          }
          const removed = office.secrets.length;
          office.secrets = [];
          office.secretStore = { state: "empty" };
          pushEvent({ type: "secret.changed", cause: "reset" });
          return office.secretsResetNote === null
            ? { removed }
            : { removed, note: office.secretsResetNote };
        }
        case "agent.keep_awake.set": {
          const agent = findAgent(fields.agent_id);
          if (roleOfAgent(agent.id) !== "ceo") {
            refuse("invalid", "only a CEO has the keep-awake switch");
          }
          agent.keep_awake = fields.on === true;
          agent.keep_awake_state = agent.keep_awake
            ? {
                state: "awake",
                short_runs: 0,
                next_start_at: null,
                hold_reason: null,
              }
            : null;
          pushEvent({
            type: "agent.definition.changed",
            agent: definitionOf(agent),
          });
          return definitionOf(agent);
        }
        case "hold.list":
          return structuredClone(visibleHolds());
        case "hold.set": {
          if (fields.agent_id === undefined) {
            if (office.holds.office !== null) {
              refuse("conflict", "the office is already on hold");
            }
            const hold: Hold = { set_by: "user", since: Date.now() };
            office.holds.office = hold;
            record(null, "hold");
            pushHoldChanged();
            return { hold };
          }
          const agent = findAgent(fields.agent_id);
          if (heldAgent(agent.id) !== undefined) {
            refuse("conflict", "the agent is already on hold");
          }
          const hold: Hold = {
            agent_id: agent.id,
            set_by: "user",
            since: Date.now(),
          };
          office.holds.agents.push(hold);
          record(agent.id, "hold");
          pushHoldChanged();
          return { hold };
        }
        case "hold.release": {
          if (fields.agent_id === undefined) {
            if (office.holds.office === null) {
              refuse("conflict", "the office is not on hold");
            }
            office.holds.office = null;
            record(null, "release");
            pushHoldChanged();
            return {};
          }
          const agent = findAgent(fields.agent_id);
          if (heldAgent(agent.id) === undefined) {
            refuse("conflict", "the agent is not on hold");
          }
          office.holds.agents = office.holds.agents.filter(
            (hold) => hold.agent_id !== agent.id,
          );
          record(agent.id, "release");
          pushHoldChanged();
          clearNeedsYou(
            (item) =>
              item.agent_id === agent.id &&
              ["auto_hold", "resume_hold"].includes(item.kind),
          );
          return {};
        }
        case "agent.files.list":
        case "agent.files.read":
        case "agent.files.changes":
        case "agent.files.diff":
        case "agent.files.history":
        case "agent.files.commit":
        case "agent.files.compare":
        case "agent.files.compare_diff":
          await new Promise((resolve) =>
            setTimeout(resolve, mock.office?.fileViewDelayMs ?? 0),
          );
          return answerFileView(kind, fields);
        case "sweep.state":
          return { state: office.sweep };
        case "resume.plan":
          return resumePlan();
        case "resume.start": {
          const ids = fields.agent_ids;
          if (!Array.isArray(ids) || ids.length === 0) {
            refuse("invalid", "agent_ids is empty");
          }
          startResume(ids as string[]);
          return { order: ids };
        }
        case "wake.start": {
          const agent = findAgent(fields.agent_id);
          if (agent.status !== "asleep") {
            refuse("conflict", NO_LONGER_ASLEEP);
          }
          return agent.id in directiveWakes
            ? joinDirectiveWake(agent)
            : startWake(agent);
        }
        case "office.export.prepare":
          return mock.officeBackup?.prepared ?? DEFAULT_PREPARED_EXPORT;
        case "office.export.done":
          return {
            counts: (mock.officeBackup?.prepared ?? DEFAULT_PREPARED_EXPORT)
              .counts,
            memory: (mock.officeBackup?.prepared ?? DEFAULT_PREPARED_EXPORT)
              .memory,
          };
        case "office.export.cancel":
        case "office.import.cancel":
          return {};
        case "office.actions":
          return office.actions
            .filter((entry) => entry.agent_id === null)
            .reverse();
        case "agent.actions":
          return office.actions.filter(
            (entry) => entry.agent_id === fields.agent_id,
          );
        default:
          return undefined;
      }
    };

    // The resume of 0013: the plan from the interrupted agents, and the
    // results as events after the answer, as the server sends them.
    const RESUME_ROLE_RANK: Record<string, number> = { lead: 1, ceo: 2 };
    const RESUME_REFUSED_REASON = "the CLI refused the session";
    const RESUME_FAILED_REASON =
      "the new session ended within its check period";
    const NO_CONTINUE_REASON = "the CLI cannot continue this session";
    const resumeSeedOf = (agentId: string) =>
      mock.office?.resume?.[agentId] ?? {};
    const resumePlan = () => {
      const interrupted = office.agents
        .filter((agent) => agent.status === "interrupted")
        .map((agent, index) => ({ agent, index }))
        .sort(
          (first, second) =>
            (RESUME_ROLE_RANK[first.agent.role ?? ""] ?? 0) -
              (RESUME_ROLE_RANK[second.agent.role ?? ""] ?? 0) ||
            first.index - second.index,
        );
      const isSweeping = office.sweep === "running";
      return {
        sweeping: isSweeping,
        agents: (isSweeping ? [] : interrupted).map(({ agent }) => {
          const seed = resumeSeedOf(agent.id);
          const canContinue = seed.canContinue !== false;
          const uncleanStop =
            seed.uncleanStop ??
            (seed.afterUncleanStop === true ? { may_run: "not swept" } : null);
          return {
            agent_id: agent.id,
            last_session: structuredClone(
              office.sessions[agent.id]?.[0] ?? {
                id: `session-of-${agent.id}`,
                agent_id: agent.id,
                started_at: agent.created_at,
              },
            ),
            can_continue: canContinue,
            ...(canContinue
              ? {}
              : { reason: seed.reason ?? NO_CONTINUE_REASON }),
            held: heldAgent(agent.id) !== undefined,
            unclean_stop: uncleanStop,
            after_unclean_stop:
              uncleanStop !== null && "may_run" in uncleanStop,
          };
        }),
      };
    };
    const pushResumeResult = (
      agentId: string,
      result: string,
      extra: { continued?: boolean; reason?: string },
      isFinal: boolean,
    ) => {
      pushEvent({
        type: "resume.result",
        agent_id: agentId,
        result,
        ...extra,
        is_final: isFinal,
      });
    };
    const finishResume = (agent: Agent) => {
      const seed = resumeSeedOf(agent.id);
      const canContinue = seed.canContinue !== false;
      if (seed.outcome === "fails") {
        const reason = RESUME_FAILED_REASON;
        setStatus(agent, "failed");
        office.holds.agents.push({
          agent_id: agent.id,
          set_by: "office",
          reason,
          since: Date.now(),
        });
        record(agent.id, "hold", "office");
        pushHoldChanged();
        recordAttention(agent, "resume_hold", reason, Date.now());
        pushResumeResult(agent.id, "held", { reason }, true);
        return;
      }
      if (seed.outcome === "refuses" && canContinue) {
        startSession(agent, null);
        record(agent.id, "start", "office", RESUME_REFUSED_REASON);
        setStatus(agent, "working");
        pushResumeResult(
          agent.id,
          "new_session",
          { reason: RESUME_REFUSED_REASON },
          true,
        );
        return;
      }
      setStatus(agent, "working");
      if (canContinue) {
        pushResumeResult(agent.id, "continued", {}, true);
        return;
      }
      pushResumeResult(
        agent.id,
        "new_session",
        { reason: seed.reason ?? NO_CONTINUE_REASON },
        true,
      );
    };
    const beginResume = (agent: Agent) => {
      const seed = resumeSeedOf(agent.id);
      const canContinue = seed.canContinue !== false;
      const lastSession = office.sessions[agent.id]?.[0];
      startSession(agent, canContinue ? (lastSession?.id ?? null) : null);
      if (!canContinue) {
        record(agent.id, "start", "user", seed.reason ?? NO_CONTINUE_REASON);
      }
      pushResumeResult(agent.id, "checking", { continued: canContinue }, false);
    };
    const startResume = (ids: string[]) => {
      const resumable = ids.filter(
        (id) =>
          office.agents.find((agent) => agent.id === id)?.status ===
          "interrupted",
      );
      for (const id of ids) {
        if (resumable.includes(id)) continue;
        pushResumeResult(
          id,
          "skipped",
          { reason: "the agent is no longer interrupted" },
          true,
        );
      }
      setTimeout(() => {
        resumable.forEach((id) => beginResume(findAgent(id)));
        setTimeout(
          () => resumable.forEach((id) => finishResume(findAgent(id))),
          mock.office?.resumeCheckMs ?? 0,
        );
      }, 0);
    };

    // The wake of 0018: it records the wake, starts a session, and reports the
    // check as `wake.result` events after the answer, as the server does.
    const wakeSeedOf = (agentId: string) => mock.office?.wake?.[agentId] ?? {};
    const pushWakeResult = (
      agentId: string,
      result: string,
      extra: { continued?: boolean; reason?: string },
      isFinal: boolean,
    ) => {
      pushEvent({
        type: "wake.result",
        agent_id: agentId,
        result,
        ...extra,
        is_final: isFinal,
      });
    };
    const finishWake = (agent: Agent) => {
      const seed = wakeSeedOf(agent.id);
      if (seed.outcome === "fails") {
        setStatus(agent, "failed");
        office.holds.agents.push({
          agent_id: agent.id,
          set_by: "office",
          reason: RESUME_FAILED_REASON,
          since: Date.now(),
        });
        record(agent.id, "hold", "office");
        pushHoldChanged();
        recordAttention(
          agent,
          "resume_hold",
          `the wake failed: ${RESUME_FAILED_REASON}`,
          Date.now(),
        );
        pushWakeResult(
          agent.id,
          "held",
          { reason: RESUME_FAILED_REASON },
          true,
        );
        return;
      }
      setStatus(agent, "working");
      if (seed.canContinue === false) {
        pushWakeResult(
          agent.id,
          "new_session",
          { reason: seed.reason ?? NO_CONTINUE_REASON },
          true,
        );
        return;
      }
      pushWakeResult(agent.id, "continued", {}, true);
    };
    const startWake = (agent: Agent) => {
      const seed = wakeSeedOf(agent.id);
      const canContinue = seed.canContinue !== false;
      const lastSession = office.sessions[agent.id]?.[0];
      const session = startSession(
        agent,
        canContinue ? (lastSession?.id ?? null) : null,
      );
      record(
        agent.id,
        "wake",
        "user",
        canContinue
          ? null
          : `new session: ${seed.reason ?? NO_CONTINUE_REASON}`,
      );
      setTimeout(() => {
        pushWakeResult(agent.id, "checking", { continued: canContinue }, false);
        setTimeout(() => finishWake(agent), mock.office?.wakeCheckMs ?? 0);
      }, 0);
      return { session, continued: canContinue };
    };

    // The wake on directive of 0059. Its stage is `waking` until the CLI
    // starts, then `checking`; the person's Wake can join it while it wakes.
    const ALREADY_BEING_WOKEN = "the agent is already being woken";
    const JOINED_WAKE_DETAIL = "joined the wake of a directive";
    const directiveWakes = {} as Record<
      string,
      { stage: "waking" | "checking"; isJoined: boolean }
    >;
    const showDirectiveWakeStage = (agent: Agent) => {
      const wake = directiveWakes[agent.id];
      waiting.headReasons[agent.id] = {
        code: "being_woken",
        stage: wake.stage,
      };
      pushWaitingChanged(agent.id);
      pushWakeResult(
        agent.id,
        wake.stage,
        wake.stage === "checking" ? { continued: true } : {},
        false,
      );
    };
    const beginDirectiveWake = (agent: Agent, isAnnounced: boolean) => {
      directiveWakes[agent.id] = { stage: "waking", isJoined: false };
      if (isAnnounced) showDirectiveWakeStage(agent);
      else {
        waiting.headReasons[agent.id] = {
          code: "being_woken",
          stage: "waking",
        };
      }
    };
    const checkDirectiveWake = (agent: Agent) => {
      directiveWakes[agent.id].stage = "checking";
      startSession(agent, office.sessions[agent.id]?.[0]?.id ?? null);
      setStatus(agent, "working");
      showDirectiveWakeStage(agent);
    };
    const endDirectiveWake = (
      agent: Agent,
      result: string,
      reason?: string,
    ) => {
      delete directiveWakes[agent.id];
      delete waiting.headReasons[agent.id];
      pushWaitingChanged(agent.id);
      pushWakeResult(
        agent.id,
        result,
        reason === undefined ? {} : { reason },
        true,
      );
    };
    // The person's Wake while a wake on directive waits for its start: the
    // first press makes it the person's wake and starts nothing; a second
    // press finds it already being woken. At `checking` the agent works, so
    // the status check of `wake.start` refuses before this runs.
    const joinDirectiveWake = (agent: Agent) => {
      const wake = directiveWakes[agent.id];
      if (wake.isJoined) refuse("conflict", ALREADY_BEING_WOKEN);
      wake.isJoined = true;
      record(agent.id, "wake", "user", JOINED_WAKE_DETAIL);
      showDirectiveWakeStage(agent);
      return { joined: true };
    };

    // The schedule requests of 0025, with the server's field rules.
    const SWITCH_REFUSALS: Record<string, string> = {
      target_deleted:
        "its target was deleted; edit the schedule to name another target",
      time_missed:
        "the office switched it off because its time was missed; edit it to name a new time",
      parent_removed:
        "its parent was deleted or removed; edit the schedule to name another parent",
    };
    const ONCE_PASSED =
      "its once time has passed; edit the schedule to name a future time";
    const WEEKDAY_INDEX = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    type ScheduleRepeat = Schedule["repeat"];
    type WeekdayCode = NonNullable<ScheduleRepeat["days"]>[number];
    type FieldFailure = { field: string; rule: string; message: string };
    const findSchedule = (id: unknown): Schedule => {
      const schedule = office.schedules.find((known) => known.id === id);
      if (schedule === undefined) refuse("not_found", `no schedule ${id}`);
      return schedule as Schedule;
    };
    const localTime = (date: Date, time: string): Date => {
      const [hours, minutes] = time.split(":").map(Number);
      const moved = new Date(date);
      moved.setHours(hours, minutes, 0, 0);
      return moved;
    };
    // The next due time after `now`, or null for a once time that passed.
    const nextDue = (repeat: ScheduleRepeat, now: number): number | null => {
      if (repeat.kind === "every_hours") {
        return now + (repeat.hours ?? 1) * 3_600_000;
      }
      if (repeat.kind === "once") {
        const [year, month, day] = (repeat.date ?? "").split("-").map(Number);
        const due = localTime(
          new Date(year, month - 1, day),
          repeat.time ?? "",
        );
        return due.getTime() > now ? due.getTime() : null;
      }
      for (let ahead = 0; ahead < 8; ahead++) {
        const day = new Date(now);
        day.setDate(day.getDate() + ahead);
        const due = localTime(day, repeat.time ?? "00:00");
        const isDay =
          repeat.kind === "daily" ||
          (repeat.days ?? []).includes(
            WEEKDAY_INDEX[day.getDay()] as WeekdayCode,
          );
        if (isDay && due.getTime() > now) return due.getTime();
      }
      return null;
    };
    const TIME_RULE = /^([01]\d|2[0-3]):[0-5]\d$/;
    const textFailure = (
      field: string,
      value: unknown,
      max: number,
    ): FieldFailure | null => {
      const text = typeof value === "string" ? value : "";
      if (text.trim() === "")
        return { field, rule: "blank", message: "must not be blank" };
      if ([...text].length > max) {
        return {
          field,
          rule: "too_long",
          message: `must have at most ${max} characters`,
        };
      }
      if (/\p{Cc}/u.test(text)) {
        return {
          field,
          rule: "control_character",
          message: "must not have control characters",
        };
      }
      return null;
    };
    const repeatFailure = (
      repeat: ScheduleRepeat,
      isOn: boolean,
    ): FieldFailure | null => {
      const fail = (rule: string, message: string) => ({
        field: "repeat",
        rule,
        message,
      });
      if (repeat.kind === "every_hours") {
        const hours = repeat.hours ?? 0;
        return Number.isInteger(hours) && hours >= 1 && hours <= 168
          ? null
          : fail(
              "hours_out_of_range",
              "hours must be a whole number from 1 to 168",
            );
      }
      if (repeat.kind === "once") {
        const date = new Date(`${repeat.date}T00:00:00Z`);
        if (
          !/^\d{4}-\d{2}-\d{2}$/.test(repeat.date ?? "") ||
          Number.isNaN(date.getTime()) ||
          date.toISOString().slice(0, 10) !== repeat.date
        ) {
          return fail(
            "bad_date",
            "a date must be a real calendar date, YYYY-MM-DD",
          );
        }
      }
      if (!TIME_RULE.test(repeat.time ?? "")) {
        return fail("bad_time", "a time must be hours and minutes, HH:MM");
      }
      if (repeat.kind === "weekly" && (repeat.days ?? []).length === 0) {
        return fail("no_day", "a weekly repeat needs at least one day");
      }
      if (
        repeat.kind === "once" &&
        isOn &&
        nextDue(repeat, Date.now()) === null
      ) {
        return fail(
          "not_in_future",
          "a once repeat must name a future local time",
        );
      }
      return null;
    };
    // The fields of a new-temp target, with the server's rule codes. A folder
    // that holds "missing" and a command that starts with "rm" are the
    // refusals that a test can trigger.
    const newTempFailures = (fields: Record<string, unknown>) => {
      const failure = (field: string, rule: string, message: string) => ({
        field,
        rule,
        message,
      });
      const leadIds = treeOf().teams.flatMap(({ lead }) =>
        lead === null ? [] : [lead.id],
      );
      const parentId = fields.parent_agent_id;
      const command = String(fields.cli_command ?? "").trim();
      const folder = String(fields.working_folder ?? "").trim();
      const parentFailure = !office.agents.some(
        (known) => known.id === parentId,
      )
        ? failure(
            "parent_agent_id",
            "parent_missing",
            "must name an agent that exists",
          )
        : !leadIds.includes(String(parentId))
          ? failure(
              "parent_agent_id",
              "parent_not_team_lead",
              "must be a team lead",
            )
          : null;
      const commandFailure =
        command === ""
          ? failure("cli_command", "blank", "must not be blank")
          : command.startsWith("rm")
            ? failure(
                "cli_command",
                "command_refused",
                "rm is not a CLI program of the office",
              )
            : null;
      const folderFailure =
        folder === ""
          ? failure("working_folder", "blank", "must not be blank")
          : folder.includes("missing")
            ? failure(
                "working_folder",
                "folder_missing",
                "must be a folder that exists",
              )
            : null;
      return [parentFailure, commandFailure, folderFailure];
    };
    const targetFailures = (fields: Record<string, unknown>) => {
      if (fields.target_kind === undefined || fields.target_kind === "agent") {
        return [
          office.agents.some((agent) => agent.id === fields.target_agent_id)
            ? null
            : {
                field: "target",
                rule: "target_missing",
                message: "must name an agent that exists",
              },
        ];
      }
      if (fields.target_kind === "new_temp") return newTempFailures(fields);
      return [
        {
          field: "target_kind",
          rule: "unknown",
          message: "must be agent or new_temp",
        },
      ];
    };
    // A run of a new-temp schedule makes a temp that the schedule created.
    const makeScheduledTemp = (schedule: Schedule) => {
      if (schedule.target_kind !== "new_temp") return null;
      const agent = createAgentRow({
        name: `${schedule.name}-${office.nextId}`,
        command: schedule.cli_command,
        working_folder: schedule.working_folder,
        temp: true,
        objective: schedule.text,
      });
      agent.temp = {
        objective: schedule.text,
        creator: `schedule:${schedule.id}`,
        creator_label: schedule.name,
        creator_maker:
          schedule.maker?.kind === "agent" ? schedule.maker.name : null,
      };
      pushEvent({ type: "agent.changed", agent });
      pushEvent({ type: "temp.changed" });
      return { id: agent.id, name: agent.name };
    };
    const scheduleTarget = (fields: Record<string, unknown>) =>
      fields.target_kind === "new_temp"
        ? {
            target_kind: "new_temp" as const,
            target_agent_id: null,
            parent_agent_id: String(fields.parent_agent_id),
            cli_command: String(fields.cli_command).trim(),
            working_folder: String(fields.working_folder).trim(),
            own_worktree: fields.own_worktree !== false,
          }
        : {
            target_kind: "agent" as const,
            target_agent_id: String(fields.target_agent_id),
          };
    // A request that names a version meets a newer schedule as a conflict.
    const requireScheduleVersion = (
      schedule: Schedule,
      fields: Record<string, unknown>,
    ) => {
      if (
        fields.expected_version !== undefined &&
        fields.expected_version !== (schedule.version ?? 1)
      ) {
        refuse("conflict", "the schedule changed since it was read");
      }
    };
    // A kept change by the person: the version rises, the list gains a line.
    const recordScheduleChange = (
      schedule: Schedule,
      kind: ChangeRecord["kind"],
      fields: string[],
    ) => {
      schedule.version = (schedule.version ?? 1) + 1;
      schedule.last_changer = { kind: "person" };
      (office.scheduleChanges[schedule.id] ??= []).unshift({
        at: Date.now(),
        changer: { kind: "person" },
        kind,
        fields,
      });
    };
    const saveSchedule = (fields: Record<string, unknown>) => {
      const repeat = fields.repeat as ScheduleRepeat;
      const isOn = fields.on === true;
      const failures = [
        textFailure("name", fields.name, 100),
        textFailure("text", fields.text, 8192),
        repeatFailure(repeat, isOn),
        ...targetFailures(fields),
      ].filter((failure): failure is FieldFailure => failure !== null);
      if (failures.length > 0) {
        refuse(
          "invalid",
          failures.map((item) => `${item.field} ${item.message}`).join("; "),
          failures,
        );
      }
      const existing = office.schedules.find(
        (known) => known.id === fields.schedule_id,
      );
      if (existing !== undefined) requireScheduleVersion(existing, fields);
      const name = String(fields.name).trim();
      if (
        office.schedules.some(
          (known) => known.name === name && known.id !== existing?.id,
        )
      ) {
        refuse("conflict", `schedule name "${name}" is already used`);
      }
      const cap = Number(
        office.settings.schedule_cap ??
          TEMP_SETTING_RULES.schedule_cap.fallback,
      );
      if (existing === undefined && office.schedules.length >= cap) {
        refuse(
          "refused",
          `the office already has ${cap} schedules, the schedule cap`,
        );
      }
      const schedule: Schedule = {
        id: existing?.id ?? `schedule-${office.nextId++}`,
        name,
        text: String(fields.text),
        ...scheduleTarget(fields),
        repeat,
        on: isOn,
        next_due: isOn ? nextDue(repeat, Date.now()) : null,
        last_handled_due: existing?.last_handled_due ?? null,
        last_missed: existing?.last_missed ?? null,
        off_reason: null,
        last_temp: existing?.last_temp ?? null,
        maker: existing?.maker ?? { kind: "person" },
        last_changer: { kind: "person" },
        version: existing?.version ?? 1,
        memory_scope: existing?.memory_scope ?? null,
      };
      if (existing === undefined) {
        office.scheduleChanges[schedule.id] = [
          {
            at: Date.now(),
            changer: { kind: "person" },
            kind: "made",
            fields: [],
          },
        ];
      } else {
        const names = ["name", "text", "repeat"] as const;
        const changed = names.filter(
          (field) =>
            JSON.stringify(existing[field]) !== JSON.stringify(schedule[field]),
        );
        recordScheduleChange(schedule, "edited", [...changed]);
      }
      office.schedules = [
        ...office.schedules.filter((known) => known.id !== schedule.id),
        schedule,
      ];
      pushEvent({ type: "schedule.changed", schedule });
      return { schedule: structuredClone(schedule) };
    };

    const internals = {
      transformCallback(callback: (message: unknown) => void) {
        const id = nextCallbackId++;
        callbacks.set(id, callback);
        return id;
      },
      unregisterCallback(id: number) {
        callbacks.delete(id);
      },
      async invoke(command: string, args: Record<string, unknown> = {}) {
        calls.push({ command, args });
        switch (command) {
          case "watch_connection": {
            const { id } = args.onState as { id: number };
            stateChannels.push(id);
            send(id, current);
            return undefined;
          }
          case "watch_events": {
            const { id } = args.onEvent as { id: number };
            eventChannels.push(id);
            return undefined;
          }
          case "plugin:window|theme":
            return mock.windowTheme ?? null;
          case "plugin:event|listen":
            if (args.event === "tauri://theme-changed") {
              themeHandlers.push(args.handler as number);
            }
            if (args.event === "office://close-requested") {
              closeHandlers.push(args.handler as number);
            }
            return themeHandlers.length;
          case "set_unsaved_text":
            appWindow.hasUnsavedText = args.hasUnsavedText as boolean;
            return undefined;
          case "has_drawing_note":
            return office.drawingNotes.has(args.documentId as string);
          case "set_drawing_note":
            if (args.isDrawing === true)
              office.drawingNotes.add(args.documentId as string);
            else office.drawingNotes.delete(args.documentId as string);
            return undefined;
          case "confirm_close_question":
            appWindow.confirmations += 1;
            return undefined;
          case "close_window":
            appWindow.closes += 1;
            return undefined;
          case "plugin:notification|is_permission_granted":
            return mock.osNotifications === true;
          case "plugin:notification|register_listener": {
            if (args.event === "actionPerformed") {
              const { id } = args.handler as { id: number };
              notificationActionChannels.push(id);
            }
            return undefined;
          }
          // The way of the Linux app (0111): one call shows a notification, and
          // a channel gives the agent of each click.
          case "show_click_notification":
            if (mock.notificationFailure != null)
              throw mock.notificationFailure;
            calls.push({ command: "plugin:notification|notify", args });
            return undefined;
          case "watch_notification_clicks": {
            const { id } = args.onClick as { id: number };
            notificationClickChannels.push(id);
            return undefined;
          }
          case "plugin:clipboard-manager|write_text":
            if (mock.clipboardRefused === true) throw "clipboard refused";
            clipboardText = args.text as string;
            return undefined;
          case "plugin:clipboard-manager|read_text":
            if (mock.clipboardRefused === true) throw "clipboard refused";
            return clipboardText;
          case "watch_terminal_frames": {
            const { id } = args.onFrame as { id: number };
            terminalChannels.push(id);
            return undefined;
          }
          case "send_request":
            return await answer(
              args.kind as string,
              (args.fields as Record<string, unknown>) ?? {},
            );
          case "start_server":
            if (mock.startDelayMs) {
              await new Promise((resolve) =>
                setTimeout(resolve, mock.startDelayMs),
              );
            }
            if (mock.startServer?.outcome === "fail") {
              throw {
                code: mock.startServer.code,
                message: mock.startServer.message,
              };
            }
            if (mock.startServer?.outcome === "ok") {
              push(mock.startServer.stateAfterStart);
            }
            return undefined;
          case "export_templates_file":
            if (mock.templateFiles?.exportFailure) {
              throw mock.templateFiles.exportFailure;
            }
            return mock.templateFiles?.exportOutcome ?? "saved";
          case "import_templates_file":
            if (mock.templateFiles?.importFailure) {
              throw mock.templateFiles.importFailure;
            }
            return mock.templateFiles?.importText ?? null;
          case "export_office_file":
            return mock.officeBackup?.savedName === undefined
              ? "office-backup.json"
              : mock.officeBackup.savedName;
          case "import_office_file":
            return mock.officeBackup?.uploadId === undefined
              ? "upload-1"
              : mock.officeBackup.uploadId;
          case "preview_office_import":
            if (mock.officeBackup?.previewFailure) {
              throw mock.officeBackup.previewFailure;
            }
            return {
              import_id: "import-1",
              preview: mock.officeBackup?.preview ?? {},
            };
          case "confirm_office_import": {
            if (mock.officeBackup?.confirmFailure) {
              throw mock.officeBackup.confirmFailure;
            }
            office.agents.push(...(mock.officeBackup?.importedAgents ?? []));
            Object.assign(
              office.settings,
              mock.officeBackup?.importedSettings ?? {},
            );
            // After the answer, as the server publishes after its commit.
            setTimeout(() => pushEvent({ type: "office.replaced" }), 0);
            return mock.officeBackup?.result ?? { counts: {} };
          }
          case "open_in_editor": {
            // As the core: the program comes from the office setting (0043).
            const program = office.settings.code_editor ?? "";
            if (program === "") {
              throw {
                code: "editor_not_set",
                message: "no code editor is set; choose one in Settings",
              };
            }
            if (program === mock.missingEditor) {
              throw {
                code: "editor_not_found",
                message:
                  "the code editor program was not found; check the Code editor setting",
              };
            }
            return undefined;
          }
          case "pick_folder": {
            const pick = folderPicks.shift() ?? null;
            if (pick !== null && typeof pick === "object") throw pick.failure;
            return pick;
          }
          case "export_memory_folder": {
            const written = mock.memoryExport ?? null;
            if (written !== null && "failure" in written) throw written.failure;
            return written;
          }
          case "open_attachment_copy":
            if (mock.attachmentCopyRefusal !== undefined) {
              throw mock.attachmentCopyRefusal;
            }
            return undefined;
          case "dropped_files":
            return {
              drop_number: 1,
              names: (mock.droppedFiles ?? []).map((file) => file.name),
            };
          case "read_dropped_file": {
            const file = mock.droppedFiles?.[Number(args.place)];
            if (file === undefined || file.text === null) {
              throw {
                code: "dropped_file_failed",
                message: "it is not a regular file",
              };
            }
            return new TextEncoder().encode(file.text).buffer;
          }
          case "save_attachment_copy":
            return args.fileName;
          case "set_app_icon":
            if (mock.appIconRefused === true) {
              throw { code: "app_icon_failed", message: "icon refused" };
            }
            return undefined;
          case "machine_name":
            return mock.machineName ?? "test-machine";
          case "system_info":
            return {
              operatingSystem: "Test Linux 1.0",
              architecture: "x86_64",
              displayServer: "Wayland",
              computerName: mock.machineName ?? "test-machine",
              accountName: "test-person",
              homeFolder: "/home/test-person",
            };
          case "plugin:app|version":
            if (mock.appVersionFailure) {
              throw { code: "internal", message: "The version is not known." };
            }
            return mock.appVersion;
          case "open_repository_link":
            if (mock.linkOpenFailure) throw mock.linkOpenFailure;
            return undefined;
          case "login_start_status":
            if (mock.loginStart?.statusFailure) {
              throw mock.loginStart.statusFailure;
            }
            return loginStartRegistered;
          case "register_login_start":
            if (mock.loginStart?.failure) throw mock.loginStart.failure;
            loginStartRegistered = true;
            return undefined;
          default:
            return undefined;
        }
      },
    };
    // The runtime's notification object, as the plugin script replaces it:
    // each notification that the webview creates is one `notify` call.
    if (mock.osNotifications === true) {
      class RecordedNotification {
        static permission = "default";
        constructor(title: string, options: object = {}) {
          calls.push({
            command: "plugin:notification|notify",
            args: { title, ...options },
          });
        }
      }
      Object.assign(window, { Notification: RecordedNotification });
    }
    Object.assign(window, {
      __TAURI_INTERNALS__: {
        ...internals,
        metadata: { currentWindow: { label: "main" } },
      },
      __mockCore: {
        push,
        pushEvent,
        writeFile: (path: string, text: string | null) => {
          if (text === null) {
            delete mock.files.reads[path];
            return;
          }
          const bytes = new TextEncoder().encode(text);
          mock.files.reads[path] = {
            state: "text",
            size: bytes.length,
            content_base64: btoa(String.fromCharCode(...bytes)),
          };
        },
        setSharedService: (isRunning: boolean) => {
          mock.office = { ...mock.office, hasSharedService: isRunning };
        },
        setFilesRoot: (root: string) => {
          mock.files.root = root;
        },
        delayFileView: (ms: number) => {
          mock.office = { ...mock.office, fileViewDelayMs: ms };
        },
        setChanges: (
          files: ChangedFile[],
          diffs: Record<string, string> = {},
        ) => {
          mock.files.changes = files;
          for (const [path, text] of Object.entries(diffs)) {
            const bytes = new TextEncoder().encode(text);
            mock.files.diffs[path] = {
              state: "text",
              size: bytes.length,
              content_base64: btoa(String.fromCharCode(...bytes)),
            };
          }
        },
        setComparedFiles: (agentId: string, files: ChangedFile[]) => {
          const answer = mock.files.comparisons[agentId];
          if (typeof answer !== "string") answer.files = files;
        },
        setHead: (commitId: string) => {
          mock.files.commits[0] = { ...mock.files.commits[0], id: commitId };
        },
        references: {
          settle: (
            agentId: string,
            outcome: string,
            reason: string | null = null,
          ) => settleReferences(agentId, outcome, reason),
          loseNextAnswer: () => {
            isNextReferencesAnswerLost = true;
          },
        },
        pushTerminalFrame,
        changeScheduleElsewhere: (scheduleId: string) => {
          const schedule = findSchedule(scheduleId);
          schedule.text = "edited in another window";
          recordScheduleChange(schedule, "edited", ["text"]);
          pushEvent({ type: "schedule.changed", schedule });
        },
        setMemoryEntryCount: (id: string, count: number) => {
          office.memoryEntryCounts[id] = count;
        },
        openDeleteQuestions: () => [...office.deleteQuestions.values()],
        deleteTeamElsewhere: (teamId: string) => {
          const team = treeOf().teams.find((known) => known.id === teamId);
          if (team !== undefined) deleteTeamRow(team);
        },
        moveAgentElsewhere: (agentId: string, teamId: string) => {
          const team = treeOf().teams.find((known) => known.id === teamId);
          if (team === undefined) return;
          changePlaces("agent.moved", () => {
            removeFromPlace(agentId);
            team.members.push({ id: agentId, role: "member" });
          });
        },
        renameTeamElsewhere: (teamId: string, name: string) => {
          const team = treeOf().teams.find((known) => known.id === teamId);
          if (team === undefined) return;
          team.name = name;
          pushEvent({ type: "hierarchy.changed", cause: "team.renamed" });
        },
        pushAgentLine,
        pushNotificationCreated,
        appWindow: {
          state: () => ({ ...appWindow }),
          /** A close of the window as the shell takes it: with unsaved text it
           * stops and tells the page. */
          requestClose: () => {
            if (!appWindow.hasUnsavedText) {
              appWindow.closes += 1;
              return;
            }
            closeHandlers.forEach((id) =>
              callbacks.get(id)?.({
                event: "office://close-requested",
                id,
                payload: null,
              }),
            );
          },
        },
        pushThemeChanged: (theme: "light" | "dark") =>
          themeHandlers.forEach((id) =>
            callbacks.get(id)?.({
              event: "tauri://theme-changed",
              id,
              payload: theme,
            }),
          ),
        setup: {
          kept: () =>
            structuredClone({
              setupState: office.settings.setup_state ?? "",
              agents: office.agents,
              projects: office.projects,
              hierarchy: treeOf() as HierarchyTree,
            }),
          storeElsewhere: (setupState: string) => {
            office.settings.setup_state = setupState;
            pushSetupChanged();
          },
          setCliCheck: (check: { outcome: string; reason?: string }) => {
            mock.cliCheck = check;
          },
          refuseNext: (kind: string, message: string) => {
            setupRefusals.set(kind, message);
          },
        },
        modelLists: {
          set: (preset: string, answer: ModelListSeed) => {
            modelLists[preset] = answer;
          },
          release: () => {
            for (const resolve of heldLists.splice(0)) resolve();
          },
        },
        setNotificationFailure: (reason: string | null) => {
          mock.notificationFailure = reason;
        },
        pushNotificationTap: (agentId: string) => {
          notificationClickChannels.forEach((id) => send(id, agentId));
          notificationActionChannels.forEach((id) =>
            send(id, {
              actionId: "tap",
              notification: { extra: { agent_id: agentId } },
            }),
          );
        },
        board: {
          cards: () => structuredClone(boardOrdered()),
          comments: (cardId: string) => structuredClone(commentsOf(cardId)),
          activity: (cardId: string) =>
            structuredClone(
              office.boardActivity
                .filter((entry) => entry.card_id === cardId)
                .sort((first, second) => second.id - first.id),
            ),
          attachments: (cardId: string) =>
            structuredClone(attachmentsOf(cardId)),
          attachAsAgent: (
            cardId: string,
            agentName: string,
            name: string,
            text: string,
          ) =>
            keepAttachment(
              cardId,
              name,
              [base64OfBytes(new TextEncoder().encode(text))],
              {
                kind: "agent",
                id: `agent-${agentName.toLowerCase()}`,
                name: agentName,
              },
            ).id,
          copyAsAgent: (cardId: string, agentName: string, name: string) => {
            const entry = recordBoardActivity(
              cardId,
              "attachment_copied",
              null,
              name,
              { kind: "agent", name: agentName },
            );
            pushEvent({
              type: "board.activity_added",
              card_id: cardId,
              entry: activityOf(entry),
            });
          },
          commentAsAgent: (cardId: string, agentName: string, text: string) => {
            const agent = office.agents.find(
              (candidate) => candidate.name === agentName,
            );
            return addBoardComment(cardId, text, {
              kind: "agent",
              id: agent?.id ?? `agent-${agentName.toLowerCase()}`,
              name: agentName,
            }).id;
          },
          commentElsewhere: (cardId: string, text: string) =>
            addBoardComment(cardId, text, { kind: "person" }).id,
          deleteCommentElsewhere: (commentId: string) => {
            deleteCommentRequest({ comment_id: commentId });
          },
          moveElsewhere: (cardId: string, status: string) => {
            const row = findBoardCard(cardId);
            moveBoardCard(row, status);
            publishBoardCard(row);
          },
          addElsewhere: (title: string, status: string) => {
            const row: BoardCardRow = {
              id: `card-${office.nextBoardId++}`,
              title,
              note: "",
              status,
              project_id: null,
              assignee_id: null,
              changer_kind: "person",
              changer_name: null,
              seq: nextBoardSeq(),
              version: 1,
              revision: 1,
              request_key: null,
            };
            office.board.push(row);
            recordBoardActivity(row.id, "created", null, null);
            publishBoardCard(row);
            return row.id;
          },
          changeAsAgent: (
            cardId: string,
            agentName: string,
            changes: {
              title?: string;
              note?: string;
              status?: string;
              projectId?: string | null;
              assigneeId?: string | null;
            },
          ) => {
            const row = findBoardCard(cardId);
            const by = { kind: "agent" as const, name: agentName };
            if (changes.title !== undefined && changes.title !== row.title) {
              recordBoardActivity(
                row.id,
                "title",
                row.title,
                changes.title,
                by,
              );
              row.title = changes.title;
            }
            if (changes.note !== undefined && changes.note !== row.note) {
              recordBoardActivity(row.id, "body", null, null, by);
              row.note = changes.note;
            }
            if (changes.projectId !== undefined) {
              recordBoardActivity(
                row.id,
                "project",
                row.project_id,
                changes.projectId,
                by,
              );
              row.project_id = changes.projectId;
            }
            if (changes.assigneeId !== undefined) {
              recordBoardActivity(
                row.id,
                "assignee",
                row.assignee_id,
                changes.assigneeId,
                by,
              );
              row.assignee_id = changes.assigneeId;
            }
            if (changes.status !== undefined && changes.status !== row.status) {
              moveBoardCard(row, changes.status, by);
            } else {
              touchBoardCard(row, by);
            }
            publishBoardCard(row);
          },
          deleteAsAgent: (cardId: string, agentName: string) => {
            const row = findBoardCard(cardId);
            removeBoardCard(row, { kind: "agent", name: agentName });
            // The server records an agent's delete of a card under the
            // agent, with the title as the detail (0001/FR-011).
            const agent = office.agents.find(
              (candidate) => candidate.name === agentName,
            );
            if (agent === undefined) return;
            record(
              agent.id,
              "board_card_delete",
              `agent:${agent.id}`,
              row.title,
            );
          },
          deleteElsewhere: (cardId: string) => {
            removeBoardCard(findBoardCard(cardId), { kind: "person" });
          },
          deleteUnseen: (cardId: string) => {
            findBoardCard(cardId);
            office.board = office.board.filter((card) => card.id !== cardId);
          },
          createAsAgent: (agentName: string, title: string, status: string) => {
            const row: BoardCardRow = {
              id: `card-${office.nextBoardId++}`,
              title,
              note: "",
              status,
              project_id: null,
              assignee_id: null,
              changer_kind: "agent",
              changer_name: agentName,
              seq: nextBoardSeq(),
              version: 1,
              revision: 1,
              request_key: null,
            };
            office.board.push(row);
            recordBoardActivity(row.id, "created", null, null, {
              kind: "agent",
              name: agentName,
            });
            publishBoardCard(row);
            return row.id;
          },
          receive: (row: BoardCardRow) => {
            const kept = structuredClone(row);
            office.board = [
              ...office.board.filter((card) => card.id !== kept.id),
              kept,
            ];
            publishBoardCard(kept);
          },
          // The office removes an active agent in two steps: the archive,
          // then the permanent delete (0044/FR-007).
          deleteAgentElsewhere: async (agentId: string) => {
            const set = archiveSetOf(agentId);
            await answer("agent.archive", {
              agent_id: agentId,
              expected_agent_ids: set.agentIds,
              expected_temp_ids: set.tempIds,
              expected_team_ids: set.teamIds,
            });
            await answer("agent.delete", { agent_id: agentId });
          },
          deleteProjectElsewhere: async (projectId: string) => {
            await answer("project.delete", { project_id: projectId });
          },
          renameProjectElsewhere: async (projectId: string, name: string) => {
            await answer("project.rename", {
              project_id: projectId,
              name,
              expected_name: office.projects.find(
                (known) => known.id === projectId,
              )?.name,
            });
          },
          moveProjectElsewhere: async (projectId: string, folder: string) => {
            await answer("project.set_folder", {
              project_id: projectId,
              folder,
              expected_folder: office.projects.find(
                (known) => known.id === projectId,
              )?.folder,
            });
          },
          endTempElsewhere: async (agentId: string) => {
            await answer("temp.end", { agent_id: agentId });
          },
          failNext: (code: string, message: string) => {
            office.boardOutcomes.push({ kind: "fail", code, message });
          },
          hangNext: () => {
            office.boardOutcomes.push({ kind: "hang" });
          },
          loseAnswerNext: () => {
            office.boardOutcomes.push({ kind: "lose_answer" });
          },
          hangListNext: () => {
            office.isBoardListHungNext = true;
          },
          loseAnswerAndEventNext: () => {
            office.boardOutcomes.push({ kind: "lose_answer_and_event" });
          },
          delayGetNext: (ms: number) => {
            office.boardGetDelayMs = ms;
          },
          delayNext: (ms: number) => {
            office.boardOutcomes.push({ kind: "delay", ms });
          },
          delayAnswerNext: (ms: number) => {
            office.boardOutcomes.push({ kind: "delay_answer", ms });
          },
          conflictNext: () => {
            office.boardOutcomes.push({ kind: "conflict" });
          },
        },
        archive: {
          failStopOf: (agentId: string) => {
            office.archiveStopFailures.add(agentId);
          },
          healStopOf: (agentId: string) => {
            office.archiveStopFailures.delete(agentId);
          },
          staleNext: () => {
            office.isArchiveStaleNext = true;
          },
          archiveElsewhere: async (agentId: string) => {
            const set = archiveSetOf(agentId);
            await answer("agent.archive", {
              agent_id: agentId,
              expected_agent_ids: set.agentIds,
              expected_temp_ids: set.tempIds,
              expected_team_ids: set.teamIds,
            });
          },
          restoreElsewhere: async (agentId: string) => {
            await answer("agent.restore", {
              agent_id: agentId,
              expected_agent_ids: [agentId, ...archivedBelow(agentId)],
              expected_team_id: archivedTeamOf(agentId)?.id ?? null,
            });
          },
          deleteElsewhere: async (agentId: string) => {
            const below = archivedBelow(agentId);
            await answer("agent.delete", {
              agent_id: agentId,
              include_descendants: below.length > 0,
              descendant_count: below.length,
            });
          },
        },
        directiveWake: {
          begin: (agentId: string, isAnnounced = true) =>
            beginDirectiveWake(findAgent(agentId), isAnnounced),
          check: (agentId: string) => checkDirectiveWake(findAgent(agentId)),
          end: (agentId: string, result: string, reason?: string) =>
            endDirectiveWake(findAgent(agentId), result, reason),
        },
        waiting: {
          add: (agentId: string, seed: WaitingSeed) => {
            const row: WaitingRow = {
              entry_id: `00000000-0000-4000-8000-${String(waiting.nextEntry++).padStart(12, "0")}`,
              version: 1,
              kind: seed.kind ?? "directive",
              report_kind: seed.reportKind ?? null,
              task_id: seed.taskId ?? null,
              task_name: seed.taskName ?? null,
              sender: seed.sender ?? { kind: "person", id: null, name: "" },
              accepted_at: seed.acceptedAt ?? Date.now() - WAITING_AGE_MS,
              text: seed.text,
              being_typed: false,
            };
            waitingQueue(findAgent(agentId).id).push(row);
            pushWaitingChanged(agentId);
            return row.entry_id;
          },
          beginTyping: (agentId: string) => {
            const [head] = waitingQueue(findAgent(agentId).id);
            head.being_typed = true;
            pushWaitingChanged(agentId);
          },
          take: (agentId: string) => {
            waitingQueue(findAgent(agentId).id).shift();
            pushWaitingChanged(agentId);
          },
          setHeadReason: (agentId: string, reason: WaitingReason) => {
            waiting.headReasons[agentId] = reason;
            pushWaitingChanged(agentId);
          },
          editElsewhere: (agentId: string, entryId: string, text: string) => {
            const row = waitingQueue(findAgent(agentId).id).find(
              (candidate) => candidate.entry_id === entryId,
            );
            if (row === undefined) return;
            row.text = text;
            row.version += 1;
            pushWaitingChanged(agentId);
          },
          refuseNext: (request: string, code: string, message: string) => {
            waiting.refusalsNext.push({ request, code, message });
          },
          texts: (agentId: string) =>
            waitingQueue(findAgent(agentId).id).map((row) => row.text),
          ids: (agentId: string) =>
            waitingQueue(findAgent(agentId).id).map((row) => row.entry_id),
        },
        answers: {
          set: (agentId: string, fields: Partial<ItemAnswer>) => {
            const item = findNeedsYouItem(agentId);
            if (item === undefined) return;
            item.answer = { ...(item.answer ?? emptyAnswer()), ...fields };
            pushNeedsYouChanged();
          },
          submit: (agentId: string) => {
            waiting.queues[agentId] = waitingQueue(agentId).filter(
              (row) => row.kind !== "answer",
            );
            record(agentId, "answer", "user", "answer submitted");
            pushWaitingChanged(agentId);
            clearNeedsYou((item) => item.agent_id === agentId);
          },
        },
        setHierarchy: (tree: HierarchyTree) => {
          office.hierarchy = structuredClone(tree);
        },
        confirmations: {
          add: (entry: ConfirmationSeed) => {
            office.confirmations.push(structuredClone(entry));
            pushNeedsYouChanged();
          },
          holdAnswers: () => {
            decisionAnswers.gate = new Promise((resolve) => {
              decisionAnswers.release = resolve;
            });
          },
          releaseAnswers: () => decisionAnswers.release(),
          remove: (itemId: string) => {
            office.confirmations = office.confirmations.filter(
              (known) => known.item_id !== itemId,
            );
            pushNeedsYouChanged();
          },
        },
        agentMade: {
          project: (name: string, folder: string) => {
            const project = {
              id: `project-${office.nextId++}`,
              name,
              folder,
            };
            office.projects.push(project);
            pushEvent({
              type: "project.changed",
              cause: "created",
              project_id: project.id,
            });
            return project.id;
          },
          team: (name: string, leadName: string | null) => {
            const lead =
              leadName === null
                ? null
                : createAgentRow({ name: leadName, command: "claude" });
            const team: TreeTeamRow = {
              id: `team-${office.nextId++}`,
              name,
              project_id: null,
              created_at: Date.now(),
              lead: lead === null ? null : { id: lead.id, role: "lead" },
              members: [],
            };
            treeOf().teams.push(team);
            if (lead !== null)
              pushEvent({ type: "agent.changed", agent: lead });
            pushEvent({ type: "hierarchy.changed", cause: "team.created" });
            return team.id;
          },
          lead: (teamId: string, name: string) => {
            const lead = createAgentRow({ name, command: "claude" });
            placeByRole(lead.id, { kind: "lead", team_id: teamId });
            pushEvent({ type: "agent.changed", agent: lead });
            return lead.id;
          },
          member: (teamId: string, name: string) => {
            const team = treeOf().teams.find((known) => known.id === teamId);
            if (team === undefined) throw new Error(`no team ${teamId}`);
            const member = createAgentRow({ name, command: "claude" });
            team.members.push({ id: member.id, role: "member" });
            pushEvent({ type: "agent.changed", agent: member });
            pushEvent({ type: "hierarchy.changed", cause: "agent.placed" });
            return member.id;
          },
        },
        setWindowFocus: (isFocused: boolean) => {
          document.hasFocus = () => isFocused;
        },
        notify: (
          agentName: string,
          agentId: string,
          event: string,
          detail?: string,
        ) => {
          createNotification(
            { id: agentId, name: agentName } as Agent,
            event as NotificationRow["event"],
            detail ?? null,
          );
        },
        attention: (
          agentId: string,
          kind: NeedsYouKind,
          detail?: string,
          firstEventAt?: number,
        ) => {
          recordAttention(
            findAgent(agentId),
            kind,
            detail ?? null,
            firstEventAt ?? Date.now(),
          );
        },
        report: (
          agentId: string,
          reportKind: string,
          text: string,
          firstEventAt?: number,
          attached?: ReportAttachments,
        ) => {
          recordReport(
            findAgent(agentId),
            reportKind,
            text,
            firstEventAt ?? Date.now(),
            attached,
          );
        },
        autoHold: (agentId: string, limitName: string) => {
          const agent = findAgent(agentId);
          office.holds.agents.push({
            agent_id: agent.id,
            set_by: "office",
            reason: `the limit "${limitName}"`,
            since: Date.now(),
          });
          record(agent.id, "hold", "office");
          pushHoldChanged();
          createNotification(agent, "auto_hold", limitName);
        },
        pushKeepAwakeState: (
          agentId: string,
          keepAwakeState: KeepAwakeState | null,
        ) => {
          findAgent(agentId).keep_awake_state = keepAwakeState;
          pushEvent({
            type: "keep_awake.changed",
            agent_id: agentId,
            keep_awake_state: keepAwakeState,
          });
        },
        setSweep: (state: "running" | "done") => {
          office.sweep = state;
          pushEvent({ type: "office.sweep", state });
        },
        setAgentStatus: (agentId: string, status: string) => {
          setStatus(findAgent(agentId), status);
        },
        recordAction: (
          agentId: string,
          action: string,
          actor: string,
          detail: string | null,
        ) => {
          record(agentId, action, actor, detail);
        },
        setBriefing: (agentId: string, changes: Partial<BriefingView>) => {
          office.briefings[agentId] = {
            ...office.briefings[agentId],
            ...changes,
          };
          pushEvent({ type: "agent.briefing.changed", agent_id: agentId });
        },
        setSystemPrompt: changeSystemPrompt,
        clearSystemPromptFailures: () => {
          office.systemPromptFailures = {};
        },
        readClipboard: () => clipboardText,
        writeClipboard: (text: string) => {
          clipboardText = text;
        },
        calls,
        settings,
      },
    });
  }, seeded);
}

/** How many requests of this kind the mock core received so far. */
export async function countRequests(page: Page, kind: string): Promise<number> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.filter(
    (call) => call.command === "send_request" && call.args.kind === kind,
  ).length;
}

/** How many `terminal.attach` requests the mock core received so far. */
export const attachRequests = (page: Page): Promise<number> =>
  countRequests(page, "terminal.attach");

/** The text of each `terminal.input` request that the mock core received. */
export async function sentTerminalInputs(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "terminal.input",
    )
    .map((call) => {
      const fields = call.args.fields as { data?: unknown } | undefined;
      return Buffer.from(String(fields?.data ?? ""), "base64").toString();
    });
}
