---
status: draft
spec: specs/changes/0054-usage-and-plan-limits/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Usage per agent (0054)

## Summary

For each `claude` session that runs with the office settings file, the office counts the tokens of its model calls from the session's own conversation record, read only and under strict file checks, and takes the context share from the CLI's status line data. The status line data reaches the office through a small helper mode of the server binary that the office settings file names as the status line command; the helper also runs the person's own user status line command, so the person sees the same status line as without the office. The counts go into an hourly usage history that lives 30 days and survives restarts and agent deletes. The Safety group of Settings gets a "Usage" section with a period choice and a table of agents; the Details tab of an agent gets a "Usage" section with the current session, the context share, and the days. Every other CLI, and every session without a source, shows "no reading" with the reason.

**What you get:**

- A new `usage` module (domain, application, infrastructure, presentation) with its own tables, a retention job, and one reading interface that 0056 and 0065 consume.
- A checked open of a conversation record (no symbolic link below the record location, no second hard link, regular file, checks on the opened file) and an incremental parser that keeps only token counts, call ids, and times.
- The `statusLine` entry in the office settings file, the `status-line` helper, and a status line route with the same guards as the status hooks.
- The person requests `usage.list` and `usage.agent`, the event `usage.changed`, and the two desktop sections.

**Why this approach:** the office settings file, its secret, the report route, the server binary as a helper program, and the `claude` configuration folder rule already exist (0024, 0052). The change adds one source (records), one input (status line data), and one store. A `statusLine` must be a command, so the helper is the smallest way to get the data to the office without a CLI file write.

**What it will not do:** the spec's Out of scope list: no plan readings (0065), no breaker (0056), no sub-agent tokens, no cost in money, no chart.

**Shape of the work:** 10 tasks, two PRs into `main`: PR 1 server (T1 to T8, branch `feat/0054-usage-per-agent`), PR 2 desktop and ship (T9, T10, branch `feat/0054-usage-per-agent-desktop`, opened after PR 1 merges). One commit per task. **Effort:** XL. T3, T4, and T6 get an independent review of their diff (file checks, counting, concurrency).

**Start gate:** implementation starts only after 0052 (task sessions) is merged to `main`, with every spec that 0052 waits for. 0054 ships before 0056 and 0065, which consume its reading interface and copy its MODIFIED 0024 texts.

## Goal

Every FR, SC, and PB of `specs/changes/0054-usage-and-plan-limits/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office with a scratch `claude` configuration folder, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `A/` = `src/modules/agent`, `U/` = `src/modules/usage` (new), `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`, `PF/` = `src/shared/private-fs`. Read on 2026-12-13 at base `c39ec45`, with 0052 at `c27247a` on `feat/0052-task-sessions`. Line numbers drift; tasks name the symbol.

- **Office settings file:** `H/bridges/status_hook_files.rs`: `StatusHookFiles::plan` (decides, at prepare time, from `StatusHooksRequest`, the `hook_status` setting, the listener port, and the version probe `MIN_HOOK_VERSION` 2.1.295) gives `HookPlan { arguments: ["--settings", <hooks folder>/<office session id>.json], note }`; `activate` (right before the spawn) issues the session secret (`HookSecretStore::issue`), writes the file with `private_fs::replace_private_file`, and returns `OFFICE_HARNESS_HOOK_SECRET` for the environment; `end` revokes and deletes; `end_all` and `sweep_stale` at stop and start. `settings_file_text` builds `{"hooks": {event: [{"hooks": [http hook]}]}}` for `HOOK_EVENTS`. Call sites: `H/bridges/terminal_host.rs` (`prepare` calls `plan` with `prepared.environment`; `activate_hooks`; `end` at lines near 207 and 223), `H/bridges/agent_status_bridge.rs` (`end` on exit), `H/bootstrap/interrupt_agents.rs` (`end_all`).
- **Report route:** `H/server/router.rs` `HOOK_ROUTE = "/v1/hook/{session}"`, `hook_report`, `take_hook_report` (loopback check, JSON type, bearer, `authorize`, `admit` 50 per second, body at most `MAX_HOOK_REPORT_BYTES` 64 KiB, `deliver`). `H/server/hook_requests.rs`: `HookEventKind`, `HookReport { agent_id, session, kind, from_helper, session_title }`, `read_report_body` (keeps the kind and the helper flag), `HookGateway`. `H/bridges/hook_status_bridge.rs` queues reports on one consumer under `StatusOrder`.
- **Helper program:** `H/cli/` has subcommands (`command.rs`: register, unregister, status; `agent_call.rs`: `office-harnessd agent-call`). `CallHelper.server_binary` in `terminal_host.rs` is the binary path given to sessions.
- **CLI ids and folders:** `A/infrastructure/src/services/cli_adapters/claude.rs` (`--session-id <proposed>` new, `--resume <id>` continue); `session_presence.rs` resolves the `claude` configuration folder (`CLAUDE_CONFIG_DIR`, else `HOME`/`USERPROFILE` plus `.claude`) and finds `projects/<folder>/<id>.jsonl` at depth 1.
- **Sessions:** office session id is `agent_sessions.id`; `cli_session_id` is separate; `started_at` set in `SessionLauncher::start` (`A/application/src/common/session_launcher.rs`).
- **Storage:** one `office.db` (`H/bootstrap/database.rs`, WAL, `secure_delete`, owner-only), one `SharedConnection`, per-module ledgers listed in `migrate_modules` (`H/bootstrap/services.rs`), forward-only scripts. Repository pattern: `A/infrastructure/.../repositories/task_repository.rs`. Agent delete: `DeleteAgentHandler::handle` then `DELETE FROM agent_agents` with cascades; no name survives.
- **Periodic jobs:** tokio tasks stopped by the `stopping` watch in `H/server/running_server.rs` (`process_scan.rs`, `idle_sleep_run.rs`).
- **Rules:** `scripts/check-boundaries.sh` (modules meet only through host ports; domain and application take no `rusqlite`, `tokio`, `axum`), workspace `unsafe_code = "forbid"` (`PF/` allows it per Windows file), clippy `-D warnings`, `cargo fmt`, new TEXT columns classified in `HT/agent_secrets_redaction.rs`, public text has no internal names, heavy builds one at a time.
- **Desktop:** no separate Safety view: `D/modules/panel/views/settings-view.svelte` group `safety` renders `D/modules/hold/components/safety-section.svelte` (office hold, schedules, definitions, `limits-section.svelte`). Details: `D/shell/agent-region/details-tab.svelte` renders `D/modules/agent/components/agent-details.svelte`. Module pattern: `D/modules/needs-you/` (`services/needs-you-service.ts`, `state/needs-you-controller.ts` with `client.watchEvents`, `client.sendRequest`, `client.resync`). Shared UI: `shared/ui/select-field.svelte`, `failure-message.svelte`, `announcer.svelte`; no table component (plain `<table>`). Wire types are hand-written per service. e2e: `E/support/mock-core.ts` (`answer` switch, `pushEvent`, `refusals`). Commands: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- **Design artifacts:** `research.md` (documented facts and the checks C1 to C12 of T1), `data-model.md` (tables, retention, redaction classes, memory-only state), `contracts/interfaces.md` (settings file builder, helper, reading interface for 0056 and 0065, route, reason codes, wire, texts).

## Decisions

- **D1 Start.** Rebase on `main` after 0052 is merged. Before T2, re-read the symbols in Context, mainly `status_hook_files.rs`, `terminal_host.rs`, `session_presence.rs`, and `hook_requests.rs`. Where they differ from what a task assumes, amend that task text in this plan before code.
- **D2 Facts first (A1, A8, Context table).** T1 checks research C1 to C12 on the installed `claude` in a scratch configuration folder, against a local stub of the Messages API (`ANTHROPIC_BASE_URL` plus a dummy key, as the 0057 plan did for its CLI), never in a person's real folder. Its findings update `research.md` and, where a fact differs, the names in `contracts/interfaces.md`, in the T1 commit. A fact that fails falls back as the research table says, so that number shows "no reading" and the rest still works (A1).
- **D3 Module.** A new module `usage` holds the domain (plan key, token kinds, counted tokens, reason codes, local hour and local day math with `jiff`), the application ports (`UsageStore`, `AgentNames`; `UsageReadings` and `UsageListener` follow in T6), the infrastructure (migration ledger `usage_schema_version`, repository, record reader, status line parser), and the presentation (wire mapping). Host bridges wire it. The module depends on no other module; the host gives it agent names through a port.
- **D4 Ids from reports (FR-001).** `read_report_body` and `read_status_line` keep the body's `session_id` only when it is a lowercase UUID in the 8-4-4-4-12 form, so it can be a file name with no separator; any other value is no id. Only main-session reports (helper flag false) give ids. Each office session keeps the set of ids it carried. A registry over running sessions knows which office sessions carried each id; an id carried by two running sessions is read for neither (both show `record_check_failed` for that record) until one of them ends (spec edge row on forged ids). A path in any body (`transcript_path`) is never read.
- **D5 Record location and checked open (FR-001, SC-006).** At `activate` the office resolves the configuration folder from the session's launch environment by the rule of `session_presence.rs` (moved into one shared function `claude_config_folder(environment)` in `A/infrastructure`, used by both), canonicalizes the configuration folder (a symbolic link above the record location is allowed, as a person may link `~/.claude`; the canonical form is the plan key, so one folder reached by two paths is one plan), and keeps it with the plan key. On Windows the home folder is `USERPROFILE` first, as the CLI uses it there (the shared function fixes the order for both callers). The record location `<folder>/projects` is pinned by identity: the first successful open of it (with `O_DIRECTORY`, `O_NOFOLLOW`, `O_CLOEXEC`) keeps its device and inode, every later open must give the same identity or reads nothing (`record_check_failed`), and while it does not exist the state is `not_yet`. A new `PF/` function `open_beneath(root, &[component], max_bytes)` opens the root as a directory, then each component with `openat` and `O_NOFOLLOW | O_CLOEXEC` (`nix`, no unsafe code), and the last one also with `O_NONBLOCK`; it then checks on the opened file, before any byte is read: regular file, link count 1. It returns the file, its identity (device and inode), and its length. On Windows, each component opens through std `OpenOptions` with `custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)` and `share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)`, so the CLI's appends and renames never fail while the office holds the file (FR-003); a reparse point is refused; the only unsafe call, in an allowed file of `PF/`, is `GetFileInformationByHandle` for `nNumberOfLinks == 1`, the directory attribute, and the volume serial and file index; the opened file's final path (`GetFinalPathNameByHandleW`, compared without case and without the `\\?\` prefix) must lie below the pinned location. Finding the record: the reader lists the project folders of the location through the opened root (skipping every entry that is not a plain directory) and opens `<folder>/<id>.jsonl`; a name found in no folder is "not yet"; found in two folders is read from the folder whose name matches the CLI's naming of the session's working folder (research C5), and is `record_check_failed` when neither or both match (OD-6). The found folder name is kept with the id while the session runs.
- **D6 Status line source (FR-002, MODIFIED 0024/FR-002, FR-003).** At `plan` time, for a session that gets the settings file, the office reads, read only, with a bounded open (`PF/` `open_regular_bounded`: `O_NONBLOCK | O_CLOEXEC`, a regular file checked on the opened handle, at most 1 MiB, so a FIFO, a device, or `/dev/zero` placed by an agent can never block or flood the start path, which runs under `StatusOrder`): the person's user settings `<config>/settings.json` (its `statusLine` object only), the project and local project settings files that research C9 names, and the managed settings files that research C10 names. Order of the outcome: a readable managed file with `statusLine` gives `managed_status_line`; else a project or local project file with `statusLine` gives `project_status_line`; else a project or local project file that exists and cannot be read, or that is not a JSON object, gives `project_settings_unreadable`; else the office adds the `statusLine` of contracts section 1, with the person's user command (if any) as the base64url argument of the helper. In the first three cases the office adds no `statusLine` and copies no command, and the session's context share keeps that reason for its life. A user settings file that cannot be read, is not a regular file, is larger than 1 MiB, or is not a JSON object, counts as no user status line (OD-7); a managed file of that kind counts as not found; a project or local project file of that kind gives `project_settings_unreadable`. The status line object goes into the session's office settings file through the builder of contracts section 1, which 0056 later extends. The person's change of a status line while the session runs does not apply until the next session (edge row), because the file is written once at `activate`.
- **D7 Helper and route (FR-002, FR-003, PB-3).** `office-harnessd status-line` and `POST /v1/status-line/{session}` as contracts sections 2 and 4. The helper posts and runs the person's command in parallel, so its own post adds at most 500 ms and never blocks the person's line; a failure is silent. The person's command gets the whole standard input; the post gets it only when it fits in 64 KiB. The child runs in its own process group and is ended with the helper, so a status line run that the CLI cancels leaves no process. The `command` text is built per OS by contracts section 1 (quoting of the binary path, the shell chosen by research C1), and the status line is switched on for an OS only after T10 shows SC-003 on that OS by hands-on run; until then that OS follows OD-5. The helper is a console run of the server binary: on Windows, where the binary is a GUI subsystem program, the command form must make the shell wait for it (T1 checks this on CI; if no form waits, OD-5). The route shares the secret, the rate limit, and the 64 KiB limit with the hook route; a status line body changes no status and opens or ends no turn (PB-4): it goes to the usage service, not to `HookStatusBridge`.
- **D8 Counting (FR-004, edge rows).** The record parser reads from the kept position at most 16 MiB per read, counts only whole lines, and on a line longer than 16 MiB skips to the next line feed without keeping any byte of it and notes `unknown_form`. Per line, it parses only `type`, `timestamp`, `message.id`, and `message.usage` with serde (every other field `IgnoredAny`, so no text is kept). A known line kind with a usage of the wrong shape, a negative count, or a line that is not a JSON object is `unknown_form`; lines of other kinds, and lines marked `isSidechain: true` (helper sub-agent lines, A4), are skipped. A call counts for the session only when its time is at or after the session start; the first time seen fixes its local hour; a later entry with the same id replaces its numbers, and only the difference goes to the history. When the file identity changes, or its length is below the kept position, the reader starts again at 0 and counts by id, so nothing counts twice. After a read that ends with more data left, the next read follows at once.
- **D9 Local hours and days (FR-004, FR-005).** A call's hour is the start of the local clock hour of its time in the system time zone at read time (`jiff::tz::TimeZone::system()`), stored as a UTC instant. Local days group hours by the local date of their start. Periods: "last 6 clock hours" = the current local hour and the 5 before it; "today" = from local midnight; "last 7 days" and "last 30 days" = the current local day and the 6 or 29 before it. The server computes every bound, so all windows agree.
- **D10a Reading states (FR-001, FR-003, edge rows).** A session with a source starts `Stale(not_yet)`. A read with only known lines gives `Counting`. A read with an unknown line counts the good lines and gives `Stale(unknown_form)`, which clears at the next read with no unknown line. A failed check gives `Stale(record_check_failed)` and a read error `Stale(record_unreadable)`, each clearing at the next good read. A record still not found 5 s after the first `Stop` stays `Stale(not_yet)`; numbers never show as a real 0 while the state is not `Counting` and nothing was read. Each `Stop` asks for one read at once and one more 2 s later, so a final entry written after the hook still counts (research C4). The session row stores `had_reading` (set at the first good read), so a session that had a source but never read anything counts as a session without a reading for FR-005 "some sessions had no reading".
- **D10 Usage service (FR-001, FR-003, FR-004, A2).** A host bridge `H/bridges/usage_service.rs` owns the per-session state of `data-model.md` (in memory) and one worker thread with an ordered queue. Inputs: session start (`activate` or a start without the settings file, with its reason), main reports (ids; `Stop`, `StopFailure`, and `PostCompact` ask for a read), status line bodies (ids, context share; ask for a read at most once per second per session), session end (one last read while the server runs, then drop, A2). Each read parses outside any transaction, then applies its calls to `usage_hours` and `usage_sessions.last_at` in one transaction, then updates the state, then calls the listeners, then publishes `usage.changed` (at most one per agent per second, trailing edge kept). The hook endpoint and the helper never wait for a read. Lock rule: every input (start, end, id, report, status line body) is a channel send and takes no lock of the service; the worker alone writes the usage tables; readers (`session_usage`, `counted_since`, the requests) read a snapshot behind a short read lock that is never held across a database call; the worker never takes `StatusOrder`. Ordering: the start of an agent's new session first queues the end of its earlier usage session (final read, then drop of its ids), as `activate` already ends the agent's earlier hook files; the start time is taken at `activate`, but the usage session is registered only after `spawn_prepared` succeeds, so a failed spawn leaves no row; an `Exited` event that `agent_status_bridge.rs` drops because a new run already started still ends nothing twice, since the start already ended the old usage session. After the first `Stop` of a session with a source, if no context share has arrived within 5 seconds, the context reason becomes `no_status_line_data` unless D6 named another one (FR-002 last clause; edge row on no answer yet).
- **D11 Lifecycle (FR-005, edge rows).** At server start, open `usage_sessions` rows get `ended_at = last_at` (sessions ended with the last server, 0001/FR-004). The retention job of `data-model.md` runs at start and every 10 minutes under the `stopping` watch. Agent delete: a new before-delete port in `DeleteAgentHandler` (its one choke point, used by the request handler, the team and subtree delete, and the create rollback) gives the agent's name to the host, which writes `usage_deleted_agents` after the delete succeeds; a delete while the session runs keeps the final read (the session end still comes from the exit path).
- **D12 Reading interface for 0056 and 0065.** `UsageReadings` and `UsageListener` of contracts section 3, implemented by the usage service and handed to the later changes at bootstrap. 0054 itself uses only `session_usage` (the Details request) and its own listener (the event). The interface is the only way into usage data for 0056 and 0065: no second reader of records or status line data, and no new field of `StatusLineData` outside 0065. The 2-hour call memory is kept per agent across its sessions (a continue, wake, or restart of the session does not reset it; a server restart does), so it covers the 60-minute token speed of 0056. Every `claude` session gets its plan key at start, with or without a source, and `agent_plans` gives the last plan of each existing agent, which 0065 needs for plans of agents that do not run. `StatusLineData` carries a validity per field, so 0065 can mark its plan fields as unknown form without touching the context share.
- **D13 Requests and event (FR-004, FR-005, PB-4, PB-5).** `H/server/usage_requests.rs` with a gateway for `usage.list` and `usage.agent`, under `ActorScope::enter(Actor::User)`, in the dispatch chain of `connection.rs`, kept out of `ALLOWED_REQUESTS`. No action record entry, no notification, no Needs you item. The list query does the FR-005 rules in one place: agents that ran in the period are those with a `usage_sessions` row overlapping it; an agent whose sessions all have a `no_source_reason` gets a row without a number (reason of its latest session); one with some gets its numbers and `partial`; order by counted tokens, then no-number rows, ties by name; share 0 while the total is 0; `uncounted_agents` counts no-number rows.
- **D14 Desktop.** New module `D/modules/usage/` (`models/usage.ts`, `services/usage-service.ts`, `state/usage-controller.ts`, `components/usage-section.svelte`, `components/agent-usage.svelte`). `safety-section.svelte` renders `UsageSection` after `LimitsSection`; `details-tab.svelte` renders `AgentUsage` under `AgentDetails`, outside its loading branch. Period choice with `select-field.svelte` (keyboard operable, 0001/FR-028); plain `<table>` with `<caption>` and `<th scope="col">`; numbers with `toLocaleString` plus the unit as text; times as `HH:MM` local. The controller reloads on `usage.changed` for the shown agent or any agent (list), and on `client.resync`. Loading keeps the last numbers with their times (states table).
- **D15 No CLI write (PB-2).** The only files the change writes are the office settings file (office storage, as 0024) and `office.db`. A test compares the tree (names, sizes, modification times) of a scratch configuration folder and of the project's `.claude/` folder before and after a session: equal.
- **D16 Constitution check.** Module boundaries: the new module meets the agent module only through host ports; domain and application take no `rusqlite` or `tokio`. Unsafe code only in `PF/` Windows file, as today. No new external dependency: `nix` (feature `fs`, already used), `jiff`, `serde`, `base64` 0.22 (already a workspace dependency). Public text has no internal names. `docs/ARCHITECTURE.md` gets the usage module and the status line flow (T10).
- **D17 Delivery and commits.** Two PRs, `per-task` commits: approval of this plan authorizes one local signed commit per task, nothing more; push and PRs need their own go-ahead. PR 1 is reviewable alone because the server keeps working with no desktop change (the requests are unused until PR 2).

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | A new module `usage` with its own ledger, not tables in the agent module. | The capability is new (`usage-limits`), 0065 adds to it, and its own ledger avoids a migration number race with other agent-module changes. |
| OD-2 | The status line command is the server binary in a `status-line` mode that posts the data and runs the person's command itself. | A `statusLine` cannot be an `http` hook; a pipe into the person's command breaks on command text precedence and on PowerShell pipelines; one Rust code path is testable on every OS. |
| OD-3 | The person's command travels base64url-encoded as a helper argument inside the owner-only settings file. | No quoting rule of any shell applies to it, and MODIFIED 0024/FR-002 puts the copy in that file. |
| OD-4 | A session's usage start is the moment of `activate`, right before the spawn. | No call of the new process can be earlier, and it needs no store read on the start path. |
| OD-5 | If T1 cannot find the status line shell rule of one OS, that OS adds no status line, and its context share says `no_status_line_data`; its tokens still count. | FR-002 forbids showing a line other than the person's own. |
| OD-6 | A record id found in two project folders is read from the folder that matches the CLI's naming of the working folder, else fails the check. | A resume from another folder can copy a record; reading both could count a forged copy. |
| OD-7 | A user settings file that cannot be read or has an unknown form counts as no user status line. | The CLI would show none from it; the spec's unreadable clause names only project files. |
| OD-8 | The hour of a call is fixed by the first entry seen for its id. | A later entry of the same call never moves tokens between hours. |
| OD-9 | Local hours are stored as UTC instants of their start; after a time zone change, old hours keep their instants. | Local days stay exact for every whole-hour and half-hour zone; a zone change is rare and shifts only the day split of old hours. |
| OD-10 | The reason text for a failed check is "the conversation record fails a check of the office", and "the conversation record cannot be read" is added for FR-003. | The states table names the case; a requirement id is not a text for the person. |
| OD-11 | The usage list and the Details section are person requests only; agents get no usage request. | The spec gives agents no reading; adding one later is a separate change. |
| OD-12 | Two PRs: server, then desktop and ship. | The server part is large and reviewable alone. |
| OD-13 | The 2-hour call memory of the reading interface is per agent and survives a session change, not a server restart. | 0056 counts an agent's last 60 minutes; a restart ends every session (0001/FR-004). |
| OD-14 | The status line is switched on per OS only after a hands-on SC-003 run on that OS. | A wrong shell form would hide the person's own line (FR-002). |

## Scope

In: D1 to D17, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to the status hooks' events or answers; the plan readings and tool hooks of 0065 and 0056 (they use D12 and the builder of contracts section 1).

## Tasks

### T1 Check the CLI facts (D2, research C1 to C12)

Files: `research.md` (results with the version and the method of each), `contracts/interfaces.md` (only where a fact differs), test fixtures under `U/infrastructure/tests/fixtures/` (synthetic record lines and status line bodies in the checked form, with made-up text only).
Method: scratch `HOME` and `CLAUDE_CONFIG_DIR` under the run folder, a local stub Messages API server, a pseudo-terminal driver; on Windows and macOS the facts that need a run go to CI jobs of T5 and T6 tests, and the shell rule comes from the CLI's own bundle text.
Depends on: start gate.
Done when: each of C1 to C12 has a result line with version and method, the fixtures exist, and no file of a real configuration folder was opened (the run folder is the only `HOME`).

### T2 Usage module and store (D3, D9, D11 store side, data-model.md)

Files: `U/{domain,application,infrastructure,presentation}` crates and their `Cargo.toml`, workspace members, `U/infrastructure/src/persistence/migrations/{mod.rs,0001_usage.sql}`, `UsageRepository` (plans, sessions, hours upsert by delta, period sums, days, deleted names, retention, close open sessions), `H/bootstrap/services.rs` `migrate_modules`, `HT/agent_secrets_redaction.rs`.
Tests: hour and day math across midnight, a DST change, and a half-hour zone (fixed zones in tests, never the machine's); upsert by delta; period sums per period code; retention removes an hour only after `hour_start + 1 h <= now - 30 days`, then orphan names and plans; open sessions closed at start; the redaction test passes.
Depends on: T1.
Done when: `cargo test -p usage-domain -p usage-application -p usage-infrastructure -p office-harnessd --test agent_secrets_redaction` and `scripts/check-boundaries.sh` pass.

### T3 Checked open beneath a folder (D5, FR-001, SC-006)

Files: `PF/src/lib.rs` (`open_beneath`, `OpenedBeneath { file, identity, len }`, `BeneathRefusal`), `PF/src/unix_beneath.rs` (`nix` `openat`), `PF/src/windows_beneath.rs` (allowed unsafe, `windows-sys` features as needed), `PF/Cargo.toml` (`nix` feature `fs` on Unix).
Files also: `open_regular_bounded` (D6). Tests (Unix in CI, Windows in CI): plain file opens; the pinned location swapped for a link after the first open is refused; a missing location opens later and is pinned then; a FIFO, a 2 MiB file, and a link to `/dev/zero` given to `open_regular_bounded` return at once with a refusal; on Windows a second writer appends to and renames the file while the office holds it open, and both succeed; a symbolic link as the file, as the project folder, and swapped in after the listing are refused; a second hard link is refused (also to a file outside the tree); a FIFO and a device are refused without blocking; a directory is refused; the read stops at `max_bytes`. On Windows: a symbolic link, a junction as the project folder, and a hard link are refused.
Depends on: T1.
Done when: `cargo test -p private-fs` passes on all three CI systems and an independent review of the diff finds no path that reads a byte before the checks.

### T4 Record reader and status line parser (D4, D8, FR-003, FR-004, PB-7)

Files: `U/infrastructure/src/record_reader.rs` (find the record through `open_beneath`, read from position, whole lines, 16 MiB cap, long-line skip, identity and shrink restart, per-id last numbers and first-seen hour, session-start filter), `U/infrastructure/src/status_line.rs` (`read_status_line`), `H/server/hook_requests.rs` (`read_report_body` keeps the D4 id for main reports, `HookReport.cli_session_id`), `A/infrastructure/src/services/cli_adapters/session_presence.rs` (use the shared `claude_config_folder`).
Tests: the T1 fixtures; a call written in three entries counts once with the last numbers; calls before the session start count nothing; a cut last line counts on the next read; a line of 16 MiB plus 1 byte is skipped and noted; a negative count, a non-object line, and a usage with a string count give `unknown_form` and keep the last good numbers; a file replaced by a new inode, or shrunk, recounts nothing twice; a marker text in a prompt line, an answer line, and a tool line appears in no returned value, no error text, and no log line (PB-7, SC-004 part); an id with a slash, dots, or upper case is no id.
Depends on: T2, T3.
Done when: `cargo test -p usage-infrastructure -p office-harnessd` passes and an independent review of the counting finds no double count path.

### T5 Status line source and helper (D6, D7, contracts sections 1, 2, 4)

Files: `H/bridges/status_hook_files.rs` (`OfficeSettingsFile` builder; `plan` resolves the status line outcome and keeps it with the plan; `activate` writes the `statusLine`), `H/bridges/status_line_settings.rs` (reads user, project, local project, managed files; outcome enum), `H/cli/status_line.rs` and `H/cli/command.rs` (`status-line` mode), `H/main.rs` (dispatch), `H/server/router.rs` (`/v1/status-line/{session}`), `H/server/hook_requests.rs` (shared checks).
Tests: a project settings FIFO, a 2 MiB file, and a `/dev/zero` link give `project_settings_unreadable` without blocking; the helper command with a binary path holding a space and a single quote runs through the real shell of research C1 on all three CI systems; each outcome of D6 in order, with fixture files in a scratch folder (managed, project, local project, unreadable project, project with invalid JSON, user with and without `statusLine`, user with bad optional field types); the settings file holds no project command (SC-003 part) and the copied optional fields only with valid types; the helper prints the person's command output exactly and nothing when none is set, exits with its code, posts within 500 ms, stays silent when the server is down, the variable is missing, or the input is over 64 KiB; the route refuses a wrong secret, a non-JSON type, an over-limit body, and the 51st body in one second with one empty `404`; the hook route answers as before (existing tests).
Depends on: T1, T4 (id rule).
Done when: `cargo test -p office-harnessd` passes on all three CI systems. The `OfficeSettingsFile` builder lives here (contracts section 1).

### T6 Usage service (D4, D10, D12, FR-001, FR-003, FR-004, A2)

Files: `H/bridges/usage_service.rs` (state, id registry, worker, triggers, final read, listeners, event throttle, context reason timer), `U/application/src/common/interfaces/usage_readings.rs` (ports of contracts section 3), `H/bridges/hook_status_bridge.rs` (pass main reports with ids to the service, off the status order lock), `H/bridges/terminal_host.rs` and `H/bridges/agent_status_bridge.rs` (start with plan key, location, start time, or reason; end), `H/bootstrap/services.rs` (wiring).
Tests (host, with a fake record folder and fake reports): new numbers within 5 s after a `Stop` (US2 scenario 1); an id carried by two running sessions is read for neither, and the other session counts again after the forger ends, with the calls of that time (edge row); a report naming a path is never opened (a spy on the folder); the final read at the end counts calls written after the last `Stop` (SC-007 part); a record failing a check keeps the last numbers and shows `record_check_failed`; status is unchanged by every reading (PB-4, existing status tests); a read never runs on the report path (the endpoint answers while a read is blocked); listeners get `Calls`, `State`, `StatusLine`, `SessionEnded` in order; `counted_since` over 60 minutes across a continue of the session; no `usage.changed` storm (one per second per agent); a new start that arrives before the old exit event, with a resumed id, ends the old usage session first and the new one counts (no id clash); a failed spawn leaves no session row; each step of D10a; a test that holds `StatusOrder` while a read and a `usage.agent` request run, with a 5 s timeout.
Depends on: T2, T4, T5.
Done when: `cargo test -p office-harnessd` passes and an independent review of the worker and registry finds no deadlock path.

### T7 Lifecycle: no-source sessions, restart, retention, delete (D11, FR-001 last clause, FR-005)

Files: `H/bridges/terminal_host.rs` (a session of any CLI without the settings file records its reason: `cli_unsupported`, `no_settings_file` with the 0024 note, `hook_status_off`), `H/server/running_server.rs` (retention job), `H/bootstrap/` start step (close open session rows), the agent delete request path in `H/server/` (name copy).
Tests: a `codex` session and a `claude` session with its own `--settings` get rows with their reasons; after a server restart, period totals and days are equal (SC-005 host part); an hour 30 days plus 1 hour old is gone after one job pass; a deleted agent keeps its rows under its last name with `deleted`, also when deleted while running, and also through a team delete, a subtree delete, and a create rollback.
Depends on: T6.
Done when: `cargo test -p office-harnessd` passes.

### T8 Requests and event (D13, contracts section 6)

Files: `H/server/usage_requests.rs`, `H/server/connection.rs` (dispatch), `U/presentation` (wire mapping), `HT/usage.rs` (host tests).
Tests: US1 scenarios 1 to 5 as host tests over the wire with a fake CLI that writes fixture records and reports; FR-005 order, ties, partial rows, `uncounted_agents`, share 0 with a zero total; `usage.agent` days newest first and only days with use; SC-002 for `codex`, `gemini`, `opencode`, hook status off, and own `--settings` (every number place says `no reading`); SC-006 (a) and (b) with real links, hard links, and forged reports (0 opens at a reported path through a spy, 0 bytes outside the location); an agent request of either kind is refused and recorded; no action record entry and no notification appear.
Depends on: T7.
Done when: `cargo test --workspace` passes (heavy run) and PR 1 is ready.

### T9 Desktop (D14, User experience, SC-008)

Files: `D/modules/usage/` (models, service, controller, two components, `index.ts`), `D/modules/hold/components/safety-section.svelte`, `D/shell/agent-region/details-tab.svelte`, `E/support/mock-core.ts` (usage seed, both requests, `usage.changed`), `E/usage.spec.ts`.
Tests: unit tests of the models (order, share text, units, "(deleted)", partial text, reason texts of contracts section 5); e2e: US1 scenarios 1 to 4, US2 scenarios 1 to 5 against the mock, each visible state (present, empty, loading with last numbers, no reading, error, unauthorized), keyboard-only path to the top agent of the last 6 clock hours from a middle view in under 30 seconds (SC-008), table headers read by role.
Depends on: T8 merged (PR 1).
Done when: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, and `bun run e2e` pass.

### T10 Hands-on QA, docs, and ship step

Files: `docs/ARCHITECTURE.md` (usage module, status line flow, reading interface), `specs/agent-status/SPEC.md` (MODIFIED 0024/FR-002, FR-003, FR-009 with "(modified by 0054)", the Term, entity rows, and Report attributes of the spec's Context), new living spec `specs/usage-limits/SPEC.md` (ADDED FR-001 to FR-005, PB, entities, edge rows), the spec's Deviations and checklist, the archive move of the change folder as earlier changes did.
QA: see QA and evidence.
Depends on: T9.
Done when: the living specs read as the spec says, a word diff of each MODIFIED entry shows only the 0054 words, no internal name or em dash is in the diff, and every QA item has its evidence.

## QA and evidence

- Hands-on run in a scratch office (own data folder, never the owner's real office database) and a scratch `claude` configuration folder (never a real one), with the built server and desktop, against the stub Messages API: 3 agents, 5 turns each; compare the shown numbers with sums of the fixture records (SC-001 method); a user status line that prints a marker and the session id, and a project status line that writes a marker file (SC-003); a prompt marker and a stored secret printed by a tool (SC-004, with a capture of outbound connections); restart of the server (SC-005); the SC-006 tampering list; a continued agent (SC-007). Screenshots of each visible state.
- The real-plan part of SC-001 and SC-003 (real signed-in `claude` agents) needs a scratch configuration folder that the owner signs in once: it is listed as owner-assisted evidence and is not claimed until that run is done.
- Keyboard and screen reader pass: Orca on Linux over the Usage section and the Details section.
- CI green on Linux, macOS, and Windows.

## Final verification

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- The Traceability table below has evidence for every row.
- Independent reviews of T3, T4, and T6 diffs before PR 1.

## Traceability

| Item | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T3, T4, T5, T6, T7, T8 | T3 refusal tests; T4 id form and PB-7 tests; T6 registry and spy tests; T7 no-source rows; T8 SC-002, SC-006 |
| FR-002 | T1, T5, T6, T8, T9 | T5 outcome order and helper tests; T6 no-data timer; T9 US2 scenarios 4, 5; QA SC-003 |
| FR-003 | T4, T6, T9 | T4 unknown form tests; T6 last numbers kept and report path not blocked; T9 US2 scenario 3 |
| FR-004 | T2, T4, T6, T8, T9 | T4 counting tests; T6 5-second test; T8 `usage.agent` days; T9 US2 scenarios 1, 2 |
| FR-005 | T2, T7, T8, T9 | T2 retention; T7 restart and delete; T8 order rules; T9 US1 scenarios 1 to 4 |
| MODIFIED 0024/FR-002 | T5, T10 | T5 settings file content test; living spec merge |
| MODIFIED 0024/FR-003 | T5, T10 | T5 helper output equals the person's command output; QA SC-003 |
| MODIFIED 0024/FR-009 | T4, T5, T6, T10 | T4 nothing but counts, ids, times kept; T5 64 KiB and rate; T6 memory dropped after the final read |
| SC-001 | T6, T8, T10 | host sums; QA with stub; owner-assisted real run |
| SC-002 | T7, T8, T9 | host test; e2e no-reading rows |
| SC-003 | T5, T10 | helper tests; QA |
| SC-004 | T4, T8, T10 | marker tests; QA with outbound capture |
| SC-005 | T2, T7, T10 | restart host test; QA |
| SC-006 | T3, T6, T8 | link and forged report host tests |
| SC-007 | T4, T6, T8 | continued session host test |
| SC-008 | T9 | keyboard e2e |
| PB-1 | T5, T10 | helper posts only to 127.0.0.1; QA outbound capture |
| PB-2 | T5, T8 | D15 tree check before and after |
| PB-3 | T5 | hook answers unchanged; the helper adds only the person's own line |
| PB-4 | T6, T8 | status tests unchanged; no record entry test |
| PB-5 | T8 | no notification and no Needs you item test |
| PB-6 | T7 | `codex`, `gemini`, `opencode` start arguments unchanged (existing launch tests) |
| PB-7 | T4, T8 | marker tests |

## Blockers

None for the plan. Owner-assisted evidence: the real signed-in part of SC-001 and SC-003 (QA). Every open choice is an OD above, which the owner may overturn.
