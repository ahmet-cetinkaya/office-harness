---
status: in_progress
spec: specs/changes/archive/0052-task-sessions/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (on the owner's behalf; the plan passed an independent review at 899fc14 on 2026-12-12; the owner may overturn it)
approved_at: 2026-12-12
---

# Plan: A new, named CLI session for each delegated task (0052)

## Summary

A parent agent sends a directive as a task, with a task name, a task id, or both. The office starts the member's CLI again with a new CLI session whose id the office chooses or finds, gives the session its name where the CLI can take one, and then submits the startup prompt and the task text as one input. The office keeps each task session with its CLI session id, so the lead and the person can reopen it later, with its history. A task directive with the id of a task that already has a session on the member reopens that session.

**What you get:**

- `directive.send` with `task_name` and `task_id`, the `T-<number>` ids, and the refusals of FR-001.
- One way to open a task session for every CLI: a new run (0001/FR-024) with the CLI's own start options. No command is typed to open or to name a session.
- The name in the CLI's own list for `claude` (start option `--name`) and, if the check of T1 passes, for `opencode` (its own `opencode api` command). `codex`, `gemini`, and any other CLI keep the name in the office.
- Task sessions that survive restarts, one line each in the session list, the task id and name before the task line, and new action record entries.
- A test that an office start of `gemini` keeps the administrator's and the person's own settings in effect.

**Why this approach:** a new run gives the office the session id and the name through start options that the documentation and the installed help confirm. The paths inside a running CLI need either typed name commands that the office cannot confirm, or a hook or a server that changes how the person's CLI runs (D1). A run then holds one task session, so continue, resume, wake, and the session list keep their code and only learn the task.

**What it will not do:** the spec's Out of scope list. No session opens inside a running CLI, so no run holds two task sessions.

**Shape of the work:** 10 tasks, one PR (`feat/0052-task-sessions`), one commit per task. **Effort:** L. T3, T5, and T6 get an independent review of their diff (launch arguments, the delivery steps, the hook data).

## Goal

Every FR, SC, and PB of `specs/changes/archive/0052-task-sessions/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run with the four installed CLIs, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `M/` = `src/modules/agent`, `Hi/` = `src/modules/hierarchy`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read at 77e3710 on 2026-12-12. Line numbers drift; tasks name the symbol.

- **Directive send and queue:** `Hi/application/src/commands/send_directive/send_directive_handler.rs` (`SendDirectiveHandler::handle`, `accept`, `deliver_next`, `deliver_head`, `recheck`, `DirectiveOutcome`, `withdrawn`), `directive_queue.rs` (in-memory `DirectiveQueue`, `WaitingDirective`, `HeadClaim`, `WAIT_LIMIT` 10 minutes, `SETTLE_AFTER_TYPING` 2 seconds, `QUEUE_LIMIT`). Reports, end notices, and scheduled directives use the same queue (`send_report`, `push_end_notice`, `queue_scheduled`).
- **Delivery conditions and typing:** `H/bridges/directive_bridges.rs` (`DirectiveTargetBridge::readiness`, `screen_is_clear`, `DirectiveWriterBridge::deliver`: paste, wait for the text, Enter; `DirectiveReceiptBridge::received` sets the task text of 0011; `DirectiveJournalBridge`), `H/bridges/person_input.rs` (`PERSON_TYPING_PAUSE` 30 seconds, `holds_text`, `pending_office_text`, `office_text_left`, `has_waiting_text`).
- **Agent calls:** `H/server/agent_call.rs` (`ALLOWED_REQUESTS`, `DIRECTIVE_FIELDS` = target and text, `FORBIDDEN_FIELDS`, `answer_directive`, `delivery_json`, `parse_directive`, `journal_refusal`). Agents call through `office-harnessd agent-call <kind> '<json>'` (README "Calling the office from an agent").
- **Sessions and launch:** `M/application/src/common/session_launcher.rs` (`LaunchKind {NewTask, Continue}`, `prepare`, `prepare_replacing`, `start`, `build_launch`, `begin_session`, `follow`, `status_hooks_request`), `start_new_task_handler.rs` (`prepare_replacing`, `ender.stop_for_restart`, `start(NewTask)`, `update_task(None)`), `continuation.rs` (`continuation_of`), `list_sessions_handler.rs`, `continue_session_handler.rs`, `resume_agent_handler.rs` (`continue_or_start_new`). Store: migrations `0001` to `0013` (`0003` creates `agent_sessions` with `cli_session_id`, `continued_from`), `session_repository.rs` (`latest_for_agent`, `set_cli_session_id`, `mark_running_as_interrupted`).
- **Adapters:** `M/application/src/common/interfaces/cli_adapter.rs` (`CliAdapter`: `supports_continue`, `new_session`, `continue_session`, `track_new_session`, `status_hooks`), `M/application/src/common/models/session_command.rs` (`SessionPlan`, `SessionCommand.arguments` is an argument list, `typed_input` is the startup prompt typed after the first output), `M/infrastructure/src/services/cli_adapters/` (`claude.rs` and `gemini.rs` pass `--session-id`, `opencode.rs` builds a `ses_` id and passes `--session`, `codex.rs` and `codex_sessions.rs` find the id in the CLI's session files within 15 seconds, `generic.rs` cannot continue, `command_builder.rs`).
- **Hooks (0024):** `H/bridges/status_hook_files.rs` (`--settings` file with `http` hooks for six events, `MIN_HOOK_VERSION` 2.1.295, `probe_version` per program), `H/server/router.rs` (`/v1/hook/{session}`), `H/server/hook_requests.rs` (`HookReport`; only `hook_event_name` is read from the body).
- **Record:** `M/application/src/common/models/agent_action.rs` (`AgentAction`), `action_journal.rs`, `H/bridges/action_recorder.rs`, `src/modules/audit/domain/src/action_kind.rs`, `D/modules/audit/models/action-entry.ts` (`ACTION_TEXT`, `DETAIL_ACTIONS`).
- **Restart:** `H/bootstrap/services.rs` marks running agents and sessions as interrupted at start (`ExitResult::Lost`); `H/server/unclean_stop.rs`.
- **Desktop:** `D/modules/panel/components/agent-row.svelte` and `D/modules/agent/components/agent-details.svelte` (task line), `D/modules/agent/models/task-text.ts`, `D/modules/agent/components/session-list.svelte`, `D/modules/agent/state/office-controller.ts` (`continueSession`, session list loads), `D/modules/agent/services/agent-service.ts`, `E/support/mock-core.ts` (`session.list`, `session.continue`; no `directive.send` case).
- **Tests to copy:** `HT/agent_directive.rs` (helper calls, startup prompt hold), `HT/task_text.rs`, `HT/sessions.rs`, `HT/server_crash.rs`, `HT/hook_reports.rs`, `HT/temps.rs`, `HT/hands_on_claude.rs` (ignored real-CLI test), `HT/support/fake_cli.rs`.
- **Rules:** `scripts/check-boundaries.sh` (no module-to-module dependency; host wires modules through ports); clippy `-D warnings`; `cargo fmt`; desktop `svelte-check`, eslint, prettier; public text has no vendor, agent, or internal names; archived specs are not edited; heavy builds and tests run one at a time through the floor build slot.

### CLI facts (checked 2026-12-12)

Installed: `claude` 2.1.341, `codex` 0.166.0, `gemini` 0.70.0, `opencode` 2.2.5.

| CLI | Fact | Evidence |
|---|---|---|
| `claude` | `-n, --name <name>` "Set a display name for this session"; added in 2.1.76. `--session-id <uuid>`, `--resume <id>`. | installed `claude --help`; [CLI reference](https://code.claude.com/docs/en/cli-reference); [release 2.1.76](https://github.com/anthropics/claude-code/releases/tag/v2.1.76) |
| `claude` | Hook input carries `session_title` "when one is set, for example with `--name`"; `SessionStart` fires after `/clear` with source `clear`. | [hooks](https://code.claude.com/docs/en/hooks) |
| `claude` | `/clear` with no argument: "the new session keeps a name you set with `--name` or `/rename`". | [sessions](https://code.claude.com/docs/en/sessions) |
| `codex` | No start option for a name (installed `codex --help`); `/rename` exists; `codex resume <uuid or name>`. Hooks need a config file and a trust review; `notify` comes only from the user's config or `-c`. The binary still writes `rollout-` files with `session_meta`. | installed help and binary; [slash commands](https://developers.openai.com/codex/cli/slash-commands), [hooks](https://developers.openai.com/codex/hooks), [config](https://developers.openai.com/codex/config-advanced) |
| `gemini` | `GEMINI_CLI_SYSTEM_SETTINGS_PATH` replaces the path of the system settings file, which overrides every other file. The default system defaults path is derived from it (`getSystemDefaultsPath` returns `system-defaults.json` next to `getSystemSettingsPath()`). Merge order: schema defaults, system defaults, user, workspace (trusted only), system. | installed 0.70.0 bundle (`Storage.getSystemSettingsPath`, `getSystemDefaultsPath`, `mergeSettings`); [configuration](https://geminicli.com/docs/reference/configuration/) |
| `gemini` | Hook event arrays merge with `concat` across layers. Settings hooks run only in a trusted folder ("Project hooks disabled because the folder is not trusted"). Hooks are `command` hooks only; the environment of a hook is redacted when the person turns redaction on. No command names a session. | installed 0.70.0 bundle (`settingsSchema` `mergeStrategy`, `processHooksFromConfig`, `HookType`, `sanitizeEnvironment`); [hooks](https://geminicli.com/docs/hooks/reference/) |
| `opencode` | `--session` "Session ID to continue, or to create if it does not exist"; the TUI uses a shared background service unless `--standalone` or `--server <url>`; `opencode session list --format json`; `opencode api <method path>` "Make a request to the running server"; the server has `PATCH /api/session/{id}` with a title. No documented `/rename`. | installed `opencode --help`, `opencode session list --help`, `opencode api --help`; [server](https://opencode.ai/docs/server/), [TUI](https://opencode.ai/docs/tui/) |

Reopen with an id that the CLI no longer has (a session deleted outside the office):

| CLI | Fact | Evidence |
|---|---|---|
| `claude` | `--resume <session-id>` with no stored session reports "No conversation found with session ID: <session-id>"; an id held by two projects also reports not found. `--resume <name>` with an ambiguous name opens the picker with the name as a search term. Transcripts are `~/.claude/projects/<project>/<session-id>.jsonl` (`CLAUDE_CONFIG_DIR` moves them) and are cleaned up after 30 days by default (`cleanupPeriodDays`). The installed help has no command that lists ordinary sessions (`claude agents --json` lists background sessions). | installed `claude --help`; [sessions](https://code.claude.com/docs/en/sessions), [CLI reference](https://code.claude.com/docs/en/cli-reference) |
| `codex` | `codex resume <uuid or name>`, `codex delete`, and `codex archive` take an id or a name, the id first. What `codex resume` does with an unknown id is not documented. | installed `codex resume --help`; [CLI reference](https://developers.openai.com/codex/cli/reference) |
| `gemini` | `--resume <full uuid>` is documented. When no chat file holds the id, the installed CLI throws "Invalid session identifier ... Searched for sessions in <chats folder>". `--list-sessions` prints each session of the folder with its full id in brackets, after it summarizes the previous session. `--delete-session` takes an index or an id. | [session management](https://geminicli.com/docs/cli/session-management/); installed 0.70.0 bundle (`SessionSelector.resolveSessionById`, `listSessions`, `deleteSession`) |
| `opencode` | A continue with `--session <id>` creates a missing id, so it never fails. `opencode session export <id>` with an unknown id prints "Session not found: <id>" and exits 1. `opencode session list` shows at most 100 sessions unless `--max-count` is given. | installed 2.2.5 `opencode session --help`, `opencode session export --help`, and a run with `--standalone` on empty scratch data |

## Decisions

- **D1 One path: every new task session is a new run.** The office opens a task session by the steps of 0001/FR-024 (stop the CLI, start it again) with the CLI's own start options, for every CLI. Paths inside a running CLI, checked and not taken:
  - `claude`: `/clear` keeps the earlier name on the new session, so a typed `/rename` would be needed, and the office would have to read the new id from a `SessionStart` hook that the office's settings file does not ask for today. A run would then hold more than one CLI session, so continue, resume, wake, and the session list would all change.
  - `gemini`: a hook needs a settings file (D3), runs only in a trusted folder, and can only be a command, so the office would need a relay program and a secret that redaction can remove.
  - `opencode`: to see which TUI made a `/new` session, the office would have to run the server that the TUI uses (`--server`), which changes where the person's sessions run; a shared service cannot tell two agents in one folder apart; when `/new` creates the session is not documented.
  - `codex`: hooks need a config file and a trust review; `-c notify=...` replaces the person's own `notify`.
  The new run costs a CLI start (a few seconds) for each new or reopened task session. Spec Context line 30 leaves this choice to the plan. With D1, no CLI command for a new session is typed, so the in-CLI branch of FR-006 (wait 10 seconds, "reached as input") never runs (D9).
- **D2 Per-CLI table.**

  | CLI | New task session | CLI session id | Name in the CLI | Reopen |
  |---|---|---|---|---|
  | `claude` | new run | chosen: `--session-id` (today) | yes: `--name <session name>` when the probed version is 2.1.76 or later; else office only | `--resume <id>` |
  | `codex` | new run | found in its session files (today, `CodexTracking`) | office only (OD-3) | `codex resume <id>` |
  | `gemini` | new run | chosen: `--session-id` (today) | office only (spec Q6) | `--resume <id>` |
  | `opencode` | new run | chosen: `--session <ses_ id>` (today) | `opencode api` sets the title, when T1 (e) passes; else office only (D11) | `--session <id>` |
  | any other | new run | none | office only | none |

  `CliAdapter` gets `session_naming() -> SessionNaming { StartOption, ServerTitle, OfficeOnly }`. The name is always one element of the argument list, never typed text and never a shell string (SC-007).
- **D3 `gemini` settings.** The office never sets `GEMINI_CLI_SYSTEM_SETTINGS_PATH` or `GEMINI_CLI_SYSTEM_DEFAULTS_PATH`, and passes the person's own values of both unchanged. Reason: the first replaces the administrator's system file, which overrides all others, and also moves the default system defaults file, so both administrator files would stop applying. The second would keep them (lowest layer, hooks concatenated), but D1 needs no hook. Tests: a unit test of the `gemini` launch environment for a new task run and a continue, and the ignored real-CLI test `HT/hands_on_gemini_settings.rs` (T3).
- **D4 Data model** (`M/infrastructure/.../migrations/0014_task_sessions.sql`):
  - `tasks`: `task_id TEXT PRIMARY KEY COLLATE NOCASE` (the case of the first send is kept; `T-1` and `t-1` are the same id), `name`, `first_sent_at`. Rows are never deleted, so a `T-<n>` id is never given twice.
  - `task_sessions`: `id`, `agent_id TEXT NOT NULL REFERENCES agent_agents (id) ON DELETE CASCADE`, `task_id TEXT NOT NULL COLLATE NOCASE REFERENCES tasks (task_id)`, `session_name`, `name_in_cli` (0 or 1), `cli_session_id` (null for a CLI without one), `can_reopen` (0 or 1), `started_at`, `last_used_at`, `last_text` (the text of the last task directive submitted into it), `submitted_at` (null until the task text is first submitted). A partial unique index on `(agent_id, task_id) WHERE can_reopen = 1` keeps the entity rule "at most one task session for each task that can be reopened".
  - `task_deliveries`: `id`, `task_id TEXT NOT NULL COLLATE NOCASE REFERENCES tasks (task_id)`, `sender_agent_id` and `target_agent_id` (each `TEXT NOT NULL REFERENCES agent_agents (id) ON DELETE CASCADE`), `task_session_id` (null until opened; `REFERENCES task_sessions (id) ON DELETE CASCADE`), `accepted_at`, `ended_at`, `end_reason`. A row is written at accept and ended at submit or withdrawal (D13).
  - `agent_sessions.task_session_id TEXT REFERENCES task_sessions (id) ON DELETE SET NULL` (null for a run that is not a task session; SQLite allows a `REFERENCES` column in `ALTER TABLE ADD COLUMN` only with a null default, which it has). Each run of a task session (the first and every reopen) points to it, so the agent's current task session is the task session of its latest run.
  - Task id case: both `task_id` columns are `COLLATE NOCASE`, so the partial unique index and every lookup compare as `tasks` does, and the store always writes the stored id that `TaskRegistry` returns, never the sender's spelling.
  - Delete: an agent delete removes its task sessions and its deliveries as sender or target, as it removes its `agent_sessions` today (0001/FR-012); `tasks` rows stay. Foreign keys are on (`H/bootstrap/database.rs`). An archive of 0044 keeps every row.
  - Both tables live in the agent module, because task sessions are agent sessions; the hierarchy module reaches them through ports that the host implements (`TaskRegistry`, `TaskSessionOpener`).
- **D5 A run with no input (US1 scenario 6).** A run "has had no input" when no person key reached it and the office submitted nothing in it since it started (tracked per run in `person_input.rs`). A run is used only when it continues no earlier session, holds no task session, and its CLI session id is known (spec Deviations 5 and 6); for any other run, and for `codex` (no id before the first submit), the office starts a task run. For `gemini` and any other CLI with a known id that takes no name, the office uses that run's session: it records the task session on the run and submits the task after the startup prompt that already waits in the input line (it pastes an empty line and the task text after it, then Enter). `opencode` names a session by a title command that needs the launch of the run, so the office starts the run again; `opencode` cannot start with a given id, so that run gets a new CLI session id (A9, spec Deviation 8). For `claude` the name can only be given at start, and a typed `/rename` would land after the waiting prompt. So the office starts the run again with the same `--session-id` and `--name` (T1 (b) showed that `claude` accepts the id of a session with no message); the task session then keeps that run's CLI session id, as FR-002 says.
- **D6 Task directive (FR-001).** `directive.send` takes optional `task_name` and `task_id` (`DIRECTIVE_FIELDS` grows). Hierarchy domain value objects `TaskName` (1 to 80 characters, no Unicode `Cc` or `Cf`, no white space at either end) and `TaskId` (`^[A-Za-z0-9._-]{1,32}$`) check the input. Resolution through the `TaskRegistry` port: an existing id without a name uses the stored name; an unknown id without a name, and an id stored with another name (exact compare), are refused with the spec's texts and recorded as refusals (0002/FR-009); a name without an id gets `T-<n>`, where n is one more than the largest number of an id of that form, in one transaction with the insert. The answer adds `task_id` to today's delivery answer. A task directive is one directive for holds, rate limits, and the queue cap (PB-5). A plain directive is unchanged (PB-1).
- **D7 Startup prompt in a task run.** `LaunchKind::TaskSession { task_session_id, session_name }` builds the new run like `NewTask`, adds the naming option of D2, and leaves `typed_input` empty, so nothing is typed at the first output. The submit step pastes the startup prompt, one empty line, and the task text, then Enter, as one input (FR-002). Every other start still types the startup prompt without submitting it (PB-6).
- **D8 Delivery steps (FR-002, PB-2).** A queued task directive goes through two steps, and each starts only when `readiness` is `Ready` (the delivery conditions of MODIFIED 0012/FR-002):
  1. **Open:** one of: reopen the existing task session (FR-005), use the run (D5), or start a task run (D7). For a run that will hold the task, the startup prompt that the office typed in that run does not count as pending office text.
  2. **Submit:** when the new run waits for input and, for `codex`, its id is found, the office runs the name step of D11 if any, then types the input of D7.
  Between the steps the directive keeps its head claim, so no other office input reaches the target (FR-002). Before each step the office checks that the target's current run is still the one that the task session expects; if a person started or continued another session meanwhile, the office withdraws the directive (US4 scenario 5 and 6) and keeps the task session. The 10 minutes of 0012/FR-005 count from accept until the submit. Because opening takes seconds, the answer for a task directive whose session is not open yet is `waits` with place 1 or later, never `submitted` (0012/FR-004 values are kept).
- **D9 FR-006 under D1.** "New session shown" for a new run is "the run has started" (spec Terms). FR-006 then applies as: a task run that fails to start, or a `codex` run whose id is not found in the 15 seconds of `CodexTracking` (the id that FR-004 needs before the submit), counts as no new session shown; the office starts one more task run, whose open entry says "retry after a failed start" with the reason and goes into both action records (D12), and if that run also fails, the office withdraws with the reason in both action records. Both entries say that the command reached the earlier session as input: "no", because no command is typed. If the `codex` sessions folder does not exist at the start, `codex` is treated like a CLI that cannot reopen (no retry, "cannot be reopened").
- **D10 Reopen (FR-005, FR-008, 0011/PB-2).** A task directive for a task whose task session exists on the target goes into the current run when that run belongs to the task session; otherwise the office checks that the CLI still has the session (presence check below), then continues the task session's latest run (`LaunchKind::Continue`) under the delivery conditions and types the text. A reopen fails when the presence check does not find the session, or when the continued run ends before it first waits for input (a second guard, for example a `claude` id that two projects hold). Then the office sets `can_reopen = 0`, opens a new task session by D8, and records "the earlier history could not be reopened", with the reason, in the sender's and the target's action records (the answer was already sent at accept; T10 records this as a deviation).
  - Presence check: a `SessionPresence` port in the agent application gives `Present` or `Missing(reason)` for a CLI session id, per CLI, with the agent's folder and launch environment, in at most 10 seconds. A check that fails or times out gives `Missing` with its error, so the office never types a task into a session that it could not confirm; the CLI's own data is not touched, so the person can still find the session in the CLI.
    - `claude`: a transcript file `<id>.jsonl` exists in a folder under `projects/` of `CLAUDE_CONFIG_DIR` (default `~/.claude`). The installed CLI has no command that lists ordinary sessions.
    - `codex`: a `rollout-` file with that id exists in its sessions folder, read as `CodexTracking` reads it (`codex_sessions.rs`).
    - `gemini`: `gemini --list-sessions` prints the id in brackets.
    - `opencode`: `opencode session export <id>` exits 0, with the agent's own `--server <url>` or `--standalone` as in D11; its output is discarded. Without this check a deleted `opencode` session would reopen empty, because `--session` creates a missing id.
    - Each check is a file read or a separate process with an argument list; none types into the terminal. T1 (f) confirms each one.
  - The person's pick in the session list runs the same check first: a missing session gets `can_reopen = 0`, and the continue is refused with "cannot be reopened". Otherwise it calls `session.continue` on the line's latest run, as today; the office then sets the agent's task text to the task session's `last_text` and records a reopen with the person as actor. Resume (0013) and wake (0018) already continue the latest run, which is the current task session, so their code does not change; their tests prove it (US2 scenario 6). Nothing reopens by a name (FR-008).
- **D11 Name and its check (FR-003, FR-007).** `SessionName::form(project, task_name, task_id, cli_limit)` in the agent domain: project characters that FR-001 forbids become spaces, the ends are trimmed, an empty project is left out, parts are joined by one space, and only the task name is shortened, to `min(cli_limit, 100)` characters (claude limit 200). Per CLI:
  - `claude`: the name goes in at start (D2). When 0024 hooks are on, the office reads `session_title` from the body of the `UserPromptSubmit` hook of the task submit; if it differs or is missing, the office sets `name_in_cli = 0` and records "name kept in the office". With hooks off, a start with `--name` on a version that has it counts as shown.
  - `opencode` (only if T1 (e) passes): after the run waits for input and before the submit, the office runs `opencode api` with the `PATCH /api/session/{id}` request and the title, with the agent's own `--server <url>` when its command has one, and skips naming when its command has `--standalone`. It then reads `opencode session list --format json` until the title shows, for at most 10 seconds; on failure or time out it records "name kept in the office" and submits (FR-007). Both are separate processes with argument lists, under the delivery conditions; neither types into the terminal.
  - All others: no name command; `name_in_cli = 0`; recorded once as "name kept in the office" (FR-003).
- **D12 Record (FR-010).** New `AgentAction` variants and wire kinds: `TaskSessionOpened` (`task_session_opened`, detail: task id, session name, and "new run" or "the run's own session"; for the second run of FR-006 (D9) also "retry after a failed start", the reason, and "the command reached the earlier session as input: no", and that entry also goes into the sender's record, as FR-006 asks), `TaskSessionNamed` (`task_session_named`), `TaskNameInOffice` (`task_name_in_office`), `TaskSessionReopened` (`task_session_reopened`), `TaskCutOff` (`task_cut_off`). A withdrawal uses today's directive withdrawal entry, with the task id in its detail, in both records. The actor is the sender, or the person for a reopen that the person picks. A separate "new run" kind is not added: every task session opens with a new run or the run's own session, and the open entry says which and whether it is the retry of FR-006.
- **D13 Cut-off (FR-010, US4 scenario 7).** At start, after `mark_running_as_interrupted`, each `task_deliveries` row with no `ended_at` is ended with reason `cut_off`, and a `TaskCutOff` entry with the task id goes into the sender's and the target's records. A normal stop withdraws waiting directives first (`withdraw_all`), which ends their rows, so only a crash leaves rows open. The task session of such a row stays listed.
- **D14 Session list (FR-009, US2 scenario 5, US3).** `session.list` returns, per task session, one line built from its latest run: session name, task id, start time (task session `started_at`), last use, `name_in_cli`, `can_reopen` (and today's `can_continue` with its reason from `continuation_of`). Runs without a task session stay one line each, as today. The agent wire gets `task_id` and `task_name` of the current task session next to its task text.
- **D15 Desktop.** The task line shows "T-2 add search" as text before the task text (FR-009) in `agent-row.svelte` and `agent-details.svelte`. `session-list.svelte` shows the session name as the line's label, the task id, start and last use, "name not in the CLI", and "cannot be reopened", all as text; the continue button is not rendered for a line that cannot be reopened; each line has an accessible name with the session name and both states. `action-entry.ts` gets texts for the five kinds of D12. No new control, so no design file (spec UX).
- **D16 Constitution check.** Module boundaries: hierarchy and agent modules meet only through ports that the host implements (`H/bridges/task_bridges.rs`); no new dependency. Public text: program names in code style only, no vendor or internal names. The CLI facts above are recorded with sources; a CLI whose fact fails T1 takes the stated fallback. Builds and tests run one at a time.
- **D17 Commits.** `per-task`, as for earlier multi-task changes: approval of this plan authorizes one local signed commit per task on `feat/0052-task-sessions`, nothing more. Push and PR need their own go-ahead. One PR, as in 0037; if the owner wants two, T1 to T7 (server) and T8 to T10 (desktop and docs) split cleanly.

## Amendments after T1

Accepted on the owner's behalf on 2026-12-12 (the owner may overturn them), from the T1 findings in the spec's Deviations:

- **A1 `codex` (D8, D9, FR-004).** `codex` writes its session id only at the first submit. Step 2 does not wait for the id: the office submits, then finds the id with `CodexTracking` within 15 seconds after the submit. If the id is not found, the task session is stored with `can_reopen = 0` ("cannot be reopened") and the reason goes into the sender's and the target's action records. The FR-006 retry of D9 covers only a run that fails to start; a `codex` id not found is not retried, because the task is already submitted.
- **A2 `opencode` (D11, FR-002 order).** The session exists only after the first input. The office submits first, waits until the session shows in `opencode session list --format json`, then sets the title with `opencode api` and checks it, all within 10 seconds; on failure or time out it records "name kept in the office".
- **A3 `gemini` (D5, D10).** A `gemini` run that never had a submit has no session that can be reopened, so it is used only by D5 (the task is submitted right away). The presence check reads the chats folder (`<GEMINI_CLI_HOME or home>/.gemini/tmp/*/chats/session-*.jsonl`, first line `sessionId`) and never runs `gemini --list-sessions`, which sends a model request and deletes empty sessions.
- **A4 `codex` archived sessions (D10).** A `rollout-` file only in `archived_sessions/` counts as Missing, because `codex resume` on it stops at a confirm prompt.
- **A5 T3 hands-on `gemini` test.** The installed `gemini` 0.70.0 reads a system settings or system defaults file only when root owns the file and every folder above it, so a fake administrator file in a scratch folder is skipped with a warning that names its path. The test therefore checks the user and workspace markers, that the person's two path variables reach the CLI process unchanged, and that the office adds only its own variables and the terminal's `TERM`, `COLORTERM`, and `SHELL` to a fixed login environment; it prints the two administrator markers instead of asserting them.
- **A6 T3 name option.** The session name travels in `SessionPlan.session_name` to `new_session` instead of a separate task variant of `new_session`; only an adapter whose `session_naming()` is `StartOption` reads it.
- **A7 T3 `codex` tracking of a task run.** The launcher holds the tracking of a task run and starts it at the submit (`follow_after_submit`), so the 15 seconds of A1 count from the submit.
- **A8 Reopened run that ends early (D10, spec Deviation 7).** The second guard of D10 is not built. A reopened run that ends before it first waits for input is not detected as "cannot be reopened": the delivery sees the target gone and withdraws the waiting directives with "is no longer running". The task session keeps `can_reopen`, and a later directive for the task tries the reopen again. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it). Planned as follow-up work. Other choice: build the guard (needs a change of the delivery's readiness handling).
- **A9 `opencode` restart with no input (D5, spec Deviation 8).** `opencode` cannot start with a given session id, so the D5 restart of a run with no input gets a new CLI session id, not the id of the run. It is harmless: `opencode` stores a session only at its first input. `claude` keeps its id. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it).
- **A10 Resume and wake (spec Deviation 9).** Resume (0013) and wake (0018) do not apply the task text and the record entries of FR-009 and FR-010: a resumed or woken run is not a task session reopen. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it). Other choice: apply them.
- **A11 One commit for T5, T6, and T7.** T5, T6, and T7 landed as one commit, because they share the bootstrap, the test support, the opener, and the continue handler. D17 says one commit per task. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it).
- **A12 Presence check under the status order (D10).** The presence check of a reopen runs while the open holds the status order, as `session.continue` does, so a slow check delays the status events of other agents. Each check has the 10-second limit of D10, the file walks included. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it). Other choice: check before the order is taken and check the run again after.
- **A13 A record that fails after a start.** When the CLI started but a later write of the task text or a record entry fails, the request answers the storage error, as every start in the agent module does after `record_start`. The run keeps running and the storage alert shows. Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it).

## Scope

In: D1 to D17, the tests named per task, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any session opened inside a running CLI; any change to the person's New task, task text, or scheduled directives; any write to a CLI's configuration.

## Tasks

### T1 Check the installed CLIs (no product code)

Hands-on, with scratch folders and the owner's signed-in CLIs, results in `.agents/work/0052-task-sessions/evidence/t1-cli-check.md`:
(a) `claude --session-id <uuid> --name "web fix login T-1"` shows the name in `/resume`, and the `UserPromptSubmit` hook body of the office's `http` hook carries `session_title` with it.
(b) a `claude` run with a typed but unsubmitted text, stopped and started again with the same `--session-id` and `--name`, starts without an error, and the session list has one entry for that id.
(c) `codex`: a new run creates a `rollout-` file that `CodexTracking` attributes within 15 seconds, before any input; `codex resume <id>` reopens it.
(d) `gemini`: `--resume <full uuid>` reopens a session started with `--session-id`.
(e) `opencode`: `--session <new ses_ id>` starts a session that `opencode session list --format json` shows before the first input; `opencode api` with the `PATCH` of the title sets it in that list; the title stays after the first answer.
(f) reopen with an unknown id, for each CLI: `claude --resume <random uuid>`, `codex resume <random uuid>`, `gemini --resume <random uuid>`, `opencode --session <unknown ses_ id>`; for each, record whether it exits with an error, opens a picker, or starts a new session, and how long it takes. Then delete a real session in the CLI's own way (`claude`: remove its transcript file, as `cleanupPeriodDays` does; `codex delete --force <uuid>`; `gemini --delete-session <uuid>`; `opencode session delete <id>`) and run the presence check of D10: it gives `Missing` for the deleted session and `Present` for a live one, each within 10 seconds. Also record for `codex` what the check gives for an archived session (`codex archive`) and whether `codex resume` reopens it, and for `gemini` whether `--list-sessions` sends a model request.
Depends on: none.
Done when: each of (a) to (f) has pass or fail with the command output; D5 and D11 take their branch from (b) and (e); a failing (a), (c), (d), or (f) stops the plan with a note to the owner.

### T2 Domain and store (D4, D6 value objects, D11 `SessionName`)

Files: `Hi/domain` (`TaskName`, `TaskId`), `M/domain` (`Task`, `TaskSession`, `SessionName::form`), `M/application` (`TaskStore` interface: insert or resolve a task, allocate `T-<n>`, insert and update task sessions, deliveries), `M/infrastructure` (`0014_task_sessions.sql`, repositories, `agent_sessions.task_session_id`).
Tests first: every FR-001 rule alone (empty, 81 characters, line break, `Cc`, `Cf`, leading and trailing space; id with space, `/`, non-ASCII, 33 characters); `T-<n>` after `T-1`, `T-9`, `issue-318`; same id in other case is the same task; session name for "web", "fix login", "T-1", for no project, for a project with a forbidden character, for an empty cleaned project, and shortening of only the task name to the CLI limit and 100; the partial unique index; a task first sent as `T-1` and later named `t-1` is written as `T-1` in `task_sessions` and `task_deliveries`, and a second session that can be reopened for `t-1` on the same agent is refused by the index; a row with an unknown task id is refused; a delete of an agent removes its task sessions and its deliveries as sender and as target, and keeps the `tasks` rows and every row of other agents; migration test on a database with rows of every existing kind.
Depends on: none.
Done when: `cargo test -p hierarchy-domain -p agent-domain -p agent-application -p agent-infrastructure` and `scripts/check-boundaries.sh` pass.
Migration rules (this change and 0044 (agent archive) both add a migration 0014):
- (a) Migration 0014 is provisional. Of 0044 and 0052, the one that merges to `main` second renames its migration to 0015, adds it to the end of `SCRIPTS`, and its migration test starts from a version 14 database that holds the rows of the first change.
- (b) No hands-on or QA run uses the owner's real office database. Until this change is on `main`, each such run uses a scratch data folder, and any database that ran a branch script 14 is thrown away.

### T3 Launch of a task run (D2, D3, D5 `claude` restart, D7)

Files: `session_launcher.rs` (`LaunchKind::TaskSession`, no `typed_input`, link the run to its task session in `begin_session`), `cli_adapter.rs` (`session_naming`, a task variant of `new_session` that takes the session name), the adapters, `status_hook_files.rs` (reuse `probe_version` for the 2.1.76 check of `claude`), new `HT/hands_on_gemini_settings.rs`.
Tests: the argument list of each adapter for a task run (claude has `--session-id` and `--name` with the name as one element; a name with `/`, quotes, `--resume`, or `; rm -rf` stays one element: SC-007); no typed input in a task run; `claude` below 2.1.76 gets no `--name`; the `gemini` environment of a task run and of a continue has neither `GEMINI_CLI_SYSTEM_SETTINGS_PATH` nor `GEMINI_CLI_SYSTEM_DEFAULTS_PATH` when the person set none, and the person's own values unchanged when set. `hands_on_gemini_settings.rs` (ignored, run by hand like `hands_on_claude.rs`) starts the real `gemini` through the office's launcher with `GEMINI_CLI_HOME` in a scratch folder, a fake administrator system file and a system defaults file given through the person's own two variables, a user settings file (which also selects the API key sign-in), and a trusted workspace settings file, each with a `SessionStart` command hook that writes its own marker file, and a dummy `GEMINI_API_KEY`; it asserts that all four markers exist after the start and that the office added no settings variable. It runs once more with no person variables and asserts that the office's environment for the CLI is the person's environment plus only the office's own variables.
Depends on: T1, T2.
Done when: `cargo test -p agent-application -p agent-infrastructure -p office-harnessd launch`, the hands-on gemini test passes on Linux with `gemini` 0.70.0 (output in evidence), and an independent review of the diff has no open blocking finding.

### T4 Task directive acceptance (D6)

Files: `Hi/application` (`send_directive` request with `task`, `TaskRegistry` port, refusal texts, `WaitingDirective.task`), `H/server/agent_call.rs` (`DIRECTIVE_FIELDS`, `parse_directive`, `delivery_json` with `task_id`), `H/bridges/task_bridges.rs` (`TaskRegistry` over the agent module's store), the `task_deliveries` row at accept.
Tests (unit and `HT/agent_directive.rs` style): name only gets `T-1`, then `T-2`; id and name new; id only for an existing task uses its name; id only for an unknown task refused; id with another name refused without naming it; each invalid input refused, recorded, nothing typed; a member sender and a sender outside its subtree refused as today; held target and rate limit refused (PB-5); a task directive counts once toward the queue cap; a plain directive answer and queue unchanged (PB-1).
Depends on: T2.
Done when: `cargo test -p hierarchy-application -p office-harnessd agent_directive` pass.

### T5 Delivery steps, reopen, and withdrawal (D5, D8, D9, D10)

Files: `send_directive_handler.rs` and `directive_queue.rs` (task entries with the two steps, head claim kept between them, current-run check, clock until submit), `H/bridges/task_bridges.rs` (`TaskSessionOpener`: open, use the run, reopen, fail), `H/bridges/directive_bridges.rs` (readiness ignores the startup prompt of the run that will hold the task; submit input of D7; `last_text`, `last_used_at`, `submitted_at`, delivery row end), `H/bridges/person_input.rs` (per-run "no input" flag), a new `start_task_session` command in `M/application/src/commands/` built from `start_new_task_handler.rs`, the `SessionPresence` port in `M/application` and its implementation per CLI in `M/infrastructure/.../cli_adapters/session_presence.rs` (D10), `HT/support/fake_cli.rs` (a session store per fake CLI; in the `opencode` shape a continue of an unknown id creates it, as the real CLI does).
Unit tests of the presence check: `claude` transcript found and missing, with and without `CLAUDE_CONFIG_DIR`; `codex` rollout file found and missing; `gemini` list output with and without the id; `opencode` export exit 0 and exit 1 "Session not found"; an error and a time out give `Missing` with the reason; each process gets an argument list.
Tests (host, fake CLI in the shape of each of the four adapters): US1 scenarios 1, 2, 4, 6 (first submitted input of the new session is the startup prompt, an empty line, and the task; no input typed before the delivery conditions hold: SC-005 with a working target, an open question, and person typing); US2 scenarios 2 and 3; FR-005 reopen failure opens a new task session and lists the earlier one as "cannot be reopened"; FR-005 with a task session deleted from the fake CLI's store, per adapter shape: the office starts no continue, opens a new task session, lists the earlier one as "cannot be reopened", and records it with the reason for the sender and the target (for the `opencode` shape this proves that the check, not an exit, catches it); FR-006 as built (start failure twice withdraws; a start failure once retries with one more task run, and the sender's and the target's records each have one `task_session_opened` entry with the task id, "retry after a failed start", the reason, and "no"; a first start that works has no retry detail), and the `codex` id found after the submit within 15 seconds, or, when it is not found, the task session listed as "cannot be reopened" with both records saying why (amendment A1); US4 scenarios 5 and 6 (person types between steps; target stops; 10 minutes pass) keep the opened task session; a report and an end notice wait until the submit; a plain directive queued behind a task directive goes into the new task session; a temp gets two task directives and is not ended (PB-4).
Depends on: T3, T4.
Done when: `cargo test -p hierarchy-application -p agent-application -p agent-infrastructure -p office-harnessd` passes, and an independent review of the diff has no open blocking finding.

### T6 Name check and records (D11, D12)

Files: `H/server/hook_requests.rs` (read `session_title` from the `UserPromptSubmit` body), the hook bridge that compares it with the expected name, `opencode` naming in `M/infrastructure/.../cli_adapters/opencode.rs` behind a port (only if T1 (e) passed), `agent_action.rs`, `action_recorder.rs`, `action_kind.rs`.
Tests: a `claude` hook body with the expected title keeps `name_in_cli = 1`; a different or missing title sets 0 and records "name kept in the office" (SC-006 second half); `opencode` title shown within 10 seconds; `opencode api` failure, no title after 10 seconds, and `--standalone` keep the name in the office and still submit; one record entry of each kind with the task id and the right actor; withdrawal entries in both records with the task id.
Depends on: T5.
Done when: `cargo test -p agent-application -p agent-infrastructure -p office-harnessd` passes (no name filter: `cargo test` takes one filter, and these tests span the hook, naming, and record files), and an independent review of the diff has no open blocking finding.

### T7 Session list, reopen by the person, and cut-off (D10, D13, D14)

Files: `list_sessions_handler.rs` (one line per task session), the `session.list` wire and agent wire (`task_id`, `task_name`), `continue_session_handler.rs` (task text from `last_text`, reopen record), `H/bootstrap/services.rs` (cut-off pass after `mark_running_as_interrupted`).
Tests: a member with T-1 and T-2, each reopened once, lists two task session lines with their fields; the person's pick of T-1 continues it by its CLI session id and sets the task text to T-1's last text (US2 scenario 1, MODIFIED 0011/PB-2); the person's pick of a task session deleted from the fake CLI's store starts no run, is refused with "cannot be reopened", and the line then shows that state; two `claude` agents in one folder with the same session name each reopen their own id (US2 scenario 4); resume (0013) and wake (0018) of an agent whose current task session is T-2 continue T-2 (US2 scenario 6, FR-008); after a crash during the steps (`HT/server_crash.rs` style) the list shows the task session and both records have `task_cut_off` with the task id (US4 scenario 7); after a normal restart every task session shows with its name and id, and those of CLIs that can reopen can be reopened (US2 scenario 5, SC-003).
Depends on: T5, T6.
Done when: `cargo test --workspace --exclude office-harness-desktop`, `cargo clippy --workspace -- -D warnings`, and `cargo fmt --check` pass.

### T8 Desktop (D15)

Files: `D/modules/agent/models/agent.ts` (task id and name), `task-text.ts` (prefix text), `agent-row.svelte`, `agent-details.svelte`, `session-list.svelte`, `D/modules/agent/models/session.ts` or the session type in use, `D/modules/audit/models/action-entry.ts`, `E/support/mock-core.ts` (task fields on agents and sessions, the new action kinds).
Tests: unit tests for the task line text, the session line text and accessible name, the action texts, and the hidden continue button for "cannot be reopened".
Depends on: T7 (wire shape).
Done when: `bun test src`, `svelte-check` (0 errors), eslint, and prettier pass.

### T9 e2e (SC-002 office side, US3, accessibility)

Files: a new `E/task-sessions.spec.ts`.
Tests: three members with two tasks each: the task line shows id and name and each session line shows name, id, times, and states (US3 independent test) with the keyboard alone; a line "name not in the CLI"; a line "cannot be reopened" has no continue button; reopen from the list with the keyboard; axe on the session list in these states; the action record shows the new entries.
Depends on: T8.
Done when: the new spec, `E/office.spec.ts`, and `E/task-line.spec.ts` pass locally, and the full Playwright suite passes in CI.

### T10 Docs and ship step

Files: `README.md` (`directive.send` with `task_name` and `task_id`, the answer's `task_id`, what a task directive does per CLI, and that the name stays in the office for `codex`, `gemini`, and other CLIs), `specs/living/agent-hierarchy/SPEC.md` (a `## Change 0052` section from the ADDED entries, User experience, Key entities, Success criteria, Edge cases, Assumptions, and Out of scope; replace 0012/FR-002 with the MODIFIED text; History line `- 0052-task-sessions - <date>`), `specs/living/cli-sign-in-check/SPEC.md` (MODIFIED 0019/PB-3, History), `specs/living/agent-panel/SPEC.md` (MODIFIED 0011/PB-2, History), the spec's Deviations (D1, D9, D10: FR-005 says to answer the sender that the earlier history could not be reopened, but the answer goes at accept, before the reopen, so the sender learns it from the entry in its action record; and D5 if T1 (b) failed), and every Deviation of the spec, numbers 1 to 9, which the living specs carry (the `codex` id after the submit, the `opencode` name after the submit, the `T-<number>` ids given by the office only, the shortened project, the `codex` run with no input, the run that continued an earlier session, the reopened run that ends before it first waits for input, the new `opencode` id at a restart, and resume and wake without the task text and records of a reopen), `status: shipped`, move to `specs/changes/archive/`, `qa-report.md`.
Depends on: T1 to T9 and the final verification.
Done when: the living specs hold the entries, no PRESERVED line is carried over, `git grep -n "changes/0052"` shows no broken path, and the public-text scan (no em dash, no vendor or internal names) is clean.

## QA and evidence

- Each task records its commands and output under `.agents/work/0052-task-sessions/evidence/`.
- Hands-on run on Linux with the installed CLIs, one member of each of `claude`, `codex`, `gemini`, and `opencode` under one lead: five task directives each after an earlier task (SC-001: 20 of 20 as the first input of a new session, after the startup prompt, no person action); the CLI's own session list for `claude` (and `opencode` if named) shows each name, the office list shows the rest with "name not in the CLI" (SC-002); restart the server and reopen ten earlier task sessions (SC-003); delete one task session of each CLI in the CLI's own way and send a task directive with its id (a new task session opens, the earlier line shows "cannot be reopened", and no empty session is reopened); five directives with an existing id (SC-004); names with `/`, quotes, and `/clear` (SC-007: nothing typed but the task input, the CLI shows no command result). Screenshots and session lists in the evidence folder.
- Heavy runs go through the floor build slot one at a time.

## Final verification

1. `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `scripts/check-boundaries.sh`, `cargo test --workspace --exclude office-harness-desktop`.
2. `cargo test -p office-harnessd --test hands_on_gemini_settings -- --ignored` on Linux with `gemini` 0.70.0.
3. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the Playwright files of T9 locally; the full suite in CI on Linux, macOS, and Windows.
4. Every row of the Traceability table has its evidence.
5. The hands-on run above.
6. The ship step (T10), then `/ac:verify`.

## Traceability

| ID | Tasks | Evidence |
|---|---|---|
| FR-001 | T2, T4 | value object tests; acceptance and refusal tests |
| FR-002 | T3, T5 | task run without typed prompt; first input is prompt, empty line, task; head claim between steps; run-with-no-input case |
| FR-003 | T2, T3, T6 | `SessionName::form` tests; `--name` argument; office-only record for other CLIs |
| FR-004 | T2, T5, T7 | store tests; id known before submit (codex: found after the submit within 15 seconds, else "cannot be reopened" with both records saying why); list after restart |
| FR-005 | T1, T5, T7 | reopen into the task session; presence check per CLI finds a deleted session (T1 (f), unit and host tests per adapter shape); reopen failure opens a new one, lists "cannot be reopened", and records it for the sender |
| FR-006 | T5 | D9: start failure twice withdraws; a failed start is retried with one more task run; retry entry in both records says "no" |
| FR-007 | T6 | claude `session_title` mismatch; opencode failure and time out |
| FR-008 | T7 | person pick by id; resume and wake continue the current task session; same-name agents |
| FR-009 | T7, T8, T9 | task text set on reopen; task line prefix; session list fields |
| FR-010 | T5, T6, T7 | one entry per action with task id and actor; the retry of FR-006 shows as "retry after a failed start"; withdrawal and cut-off in both records |
| 0012/FR-002 (MODIFIED) | T5, T10 | readiness ignores the startup prompt of the run that holds the task; living spec |
| 0019/PB-3 (MODIFIED) | T3, T5, T10 | prompt submitted only with a task; living spec |
| 0011/PB-2 (MODIFIED) | T7, T10 | task text after reopen; living spec |
| SC-001 | T5, QA | host tests for four adapter shapes; hands-on 20 of 20 |
| SC-002 | T6, T9, QA | names in the CLI for claude (and opencode); office list states |
| SC-003 | T5, T7, QA | reopen after restart; a deleted session is never reopened empty |
| SC-004 | T5, QA | ten directives with an existing id, no new session |
| SC-005 | T5 | nothing typed before the delivery conditions hold |
| SC-006 | T5, T6 | start failure and its one more task run (first half under D9); name refused marks "name not in the CLI" |
| SC-007 | T3, QA | name is one argument; nothing typed but the task input |
| PB-1 | T4, T5 | plain directive unchanged; queued plain directive goes into the new task session |
| PB-2 | T5 | delivery conditions before each step; withdrawal after 10 minutes |
| PB-3 | T3, T6 | `gemini` environment test and hands-on test; no file of a CLI written (existing FR-021 tests pass) |
| PB-4 | T5, T7 | temp not ended by task sessions; person New task and continue unchanged |
| PB-5 | T4 | holds, rate limits, queue cap |
| PB-6 | T3 | every other start types the prompt without submitting |

## Owner decisions

- **OD-1 Spec approval.** The spec passed its quality gate at 77e3710 and was approved on the owner's behalf on 2026-12-12; the owner may overturn it.
- **OD-2 `claude` run with no input (US1 scenario 6).** Decided by T1 (b): the restart with the same session id keeps FR-002 and FR-003 as written. If T1 (b) fails, the default is a restart with a new id and the name (FR-003 kept, the last clause of FR-002 recorded as a deviation); the other choice is to keep the run and its session and keep the name in the office only (FR-002 kept, FR-003 not met for this case).
- **OD-3 `codex` name.** Decided on the owner's behalf on 2026-12-12: kept in the office; the owner may overturn it. `codex` has `/rename`, but no start option, and no documented way for the office to see that the name took, so FR-007 could never confirm it. The other choice: type `/rename` after the start and read the name from the CLI's undocumented thread-name store, as the office already reads its undocumented session files.
- **OD-4 Sessions inside a running CLI.** Not in this change (D1). A later change can add them for `gemini` through `GEMINI_CLI_SYSTEM_DEFAULTS_PATH` (never `GEMINI_CLI_SYSTEM_SETTINGS_PATH`), and for `claude` through a `SessionStart` hook, to save a CLI start per task.
