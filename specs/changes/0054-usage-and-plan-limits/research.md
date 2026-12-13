# Research: Usage per agent (0054)

Read on 2026-12-13. Installed `claude` on the planning machine: 2.1.341. Sources: the `claude` documentation pages that the spec's Context table names, and the repository at `feat/0052-task-sessions` (`c27247a`). Every row marked "check" is a fact that T1 confirms on the installed version, in a scratch configuration folder, before any task relies on it. No row was checked on a person's real configuration folder.

## R1 Status line data (documented)

- The CLI runs the `statusLine` command once when a session starts or resumes, then after each new assistant message, after `/compact`, on a permission mode change, on a vim mode toggle, on a change of the `command`, every `refreshInterval` seconds if set, and when a plan window in the last data reaches its reset time.
- The command gets one JSON object on standard input. Fields used by this change: `session_id`, `context_window.used_percentage` (may be `null` early in a session). Fields used by 0065 only: `rate_limits.five_hour` and `rate_limits.seven_day`, each with `used_percentage` (0 to 100) and `resets_at` (Unix seconds); `rate_limits` appears only for subscription plans and only after the first answer, and each window may be absent.
- `statusLine` is an object: `type` (`"command"`), `command` (text), optional `padding` (number), `refreshInterval` (seconds, at least 1), `hideVimModeIndicator` (boolean).
- When `allowManagedHooksOnly` is on, or `disableAllHooks` is set outside managed settings, only the managed `statusLine` runs.
- Until the person accepts the workspace trust dialog, the status line stays blank; the status line follows the trust rule of hooks in settings files.
- On Windows the CLI runs a status line command through Git Bash when it is installed, else through PowerShell.

## R2 Facts that T1 checks on the installed version

| Id | Question | Why it matters | Fallback when the answer differs |
|---|---|---|---|
| C1 | Which shell, flags, working folder, and environment the CLI uses for the `statusLine` command on Linux and macOS (hands-on) and on Windows (from the CLI's own bundle text, and hands-on on CI when a Windows runner is available); on Windows, a command form that makes that shell wait for the server binary, which is a GUI subsystem program. | The helper of D6 runs the person's command the same way. | The helper uses the rule that T1 records; if the rule cannot be found for one platform, that platform adds no status line and shows "no reading: the CLI sends no status line data to the office" (OD-5). |
| C2 | Whether the status line command inherits `OFFICE_HARNESS_HOOK_SECRET` from the CLI's environment. | The helper proves the session with it (0024 D3). | No status line on that version; context share "no reading". |
| C3 | Whether an empty standard output shows no status line row and changes no other part of the CLI's footer; whether the CLI cancels a status line run that is still running when the next one starts. | SC-003 "0 sessions show one"; the helper's child process cleanup. | The helper prints nothing; the result is recorded as the CLI's own rendering. |
| C4 | Whether the record holds the final entry of the turn's last call when the `Stop` hook fires. The line form of the conversation record: an `assistant` line with `timestamp` (RFC 3339), `message.id`, `message.usage` with `input_tokens`, `output_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`; whether one call writes several lines with one `message.id`, and whether the last holds the final numbers. | FR-004 counting. | The parser names the fields that T1 finds; if no call id exists, the record shows "no reading: the usage data has a form the office does not know". |
| C5 | The record path: `<configuration folder>/projects/<project folder>/<session id>.jsonl`, with the configuration folder from `CLAUDE_CONFIG_DIR` or `<home>/.claude` (as `session_presence.rs` already finds it for 0052). | FR-001 location. | Same as C4. |
| C6 | A continued (`--resume`) session: whether it appends to the same record, and keeps the original times of earlier lines (A1). | FR-004, SC-007. | Calls before the session start never count, so a copy with old times counts nothing twice. |
| C7 | After `/clear`, the new session id in reports, and its new record file. | Edge row "new conversation record". | Totals add a record only when a report names its id. |
| C8 | Where helper sub-agent records sit, that their hook reports carry `agent_id`, and whether any helper line is written into the main record (`isSidechain`). | A4: they are not read. | None needed: only main-session ids are taken (D4). |
| C9 | Which project settings files the CLI reads for `statusLine`: `<working folder>/.claude/settings.json` and `settings.local.json` only, or also parent folders up to the repository root. | FR-002 project check. | The office checks the same set of files that T1 finds. |
| C10 | The managed settings files that the CLI reads on each OS (file and drop-in folder, if any). | FR-002 managed check. | The office checks the files that T1 finds; others fall to the "sends no status line data" reason. |
| C11 | Whether a `statusLine` given by `--settings` runs before the person trusts the folder (A8). | Recorded only; FR-002 copies no project command either way. | None. |
| C12 | Whether `context_window.used_percentage` is a share of the full window or of the auto-compact amount. | Recorded in the Details tab help text of the context share. | The text says "as the CLI gives it". |

## R3 Repository facts that shape the design

- The status hooks are `http` hooks in an office settings file per office session (`status_hook_files.rs`), posted to `/v1/hook/<office session id>` with the bearer secret from `OFFICE_HARNESS_HOOK_SECRET` (`router.rs` `take_hook_report`). The secret store maps the office session to its agent. A `statusLine` cannot be an `http` hook, so it needs a program: the server binary already serves as a helper program (`office-harnessd agent-call`, path in `CallHelper.server_binary`).
- `read_report_body` keeps the kind and the helper flag only; the CLI session id in each body (`session_id`) is dropped today.
- The office session id and the CLI session id differ: the CLI id is `--session-id <proposed id>` for a new session and `--resume <id>` for a continued one (`claude.rs`).
- `unsafe_code` is forbidden in the workspace. `nix` 0.28 (feature `fs`) gives safe `openat` and `fstat`. On Windows, the link count needs `GetFileInformationByHandle`; the only crate with an allowed unsafe Windows file is `private-fs` (`windows_access_list.rs`, `windows-sys` pinned per crate).
- `jiff` (workspace, used by the schedule module and the host) gives the system time zone for local clock hours and local days.
- No periodic retention job exists yet; periodic tasks run as tokio tasks stopped by the `stopping` watch in `running_server.rs` (`process_scan.rs`, `idle_sleep_run.rs`).
- Agent delete runs `DELETE FROM agent_agents` with cascades; `audit_actions` has no foreign key, and no table keeps an agent name after delete.
