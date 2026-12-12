---
status: draft
spec: specs/changes/0053-pi-agent-kind/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Pi as an agent CLI (0053)

## Summary

An agent whose program is `pi` becomes a known kind. The office starts each Pi session with an id that it chooses (`--session-id`), continues it with the same option after it checks that Pi still stores that session, names task sessions with `--name`, and reads Pi's own status reports (OSC 7501) from the terminal output to get the exact status. A Pi question (project trust, first-time setup, sign-in, extension dialogs) holds all office typing until the person answers it. The new agent form gets a Pi preset, the Flat style a Pi character, and the Isometric style a Pi mascot built from simple blocks in the shape of the Pi logo.

**What you get:**

- A `pi` adapter: session ids, continue, names, a version gate at 1.6.1 with a general fallback, and notes in the agent details that say why when the office cannot do one of these.
- A check of Pi's stored sessions that reads only what PB-2 allows, in Pi's own order of session folders.
- Exact status for Pi from its terminal output, with no settings file, no hook route, and no secret.
- A typing hold for Pi questions that only a person input followed by a report that is not blocked ends, Pi markers for the screen check, and a startup prompt that waits for both.
- The Pi preset, the Pi character, the Pi mascot, and a fix so that the desktop picks the kind from the program name, not from the whole command.

**Why this approach:** every behavior uses an option, an environment value, or a terminal sequence that Pi documents and that the installed 1.9.1 confirms (research.md). The office writes nothing into Pi's folders and loads nothing into Pi.

**What it will not do:** the spec's Out of scope list. No `--approve`, no extension, no settings write, no reading of session content.

**Shape of the work:** 12 tasks, one PR (`feat/0053-pi-agent-kind`), one commit per task. **Effort:** L. T4, T5, T6, and T7 get an independent review of their diff (Pi folders, continue, status input, and the typing hold).

**Start gate:** implementation starts only after 0047, 0051, and 0052 are all merged to `main` (spec Context: this change modifies 0047/FR-001 and 0051/FR-009 and builds on 0052's task sessions).

## Goal

Every FR, SC, and PB of `specs/changes/0053-pi-agent-kind/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run with the installed Pi, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `M/` = `src/modules/agent`, `T/` = `src/modules/terminal`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-13 at `716af8c` (base `c39ec45`), with 0052 at `7ab8971` on `feat/0052-task-sessions` and 0051 at `209dd4c` on `feat/0051-office-isometric`. Line numbers drift; tasks name the symbol.

- **Kind on the server:** `M/domain/src/services/command_line.rs` (`program_stem`: file stem, ASCII lower case, so `pi.cmd` and `/usr/bin/PI` are `pi`; `command_program_stem`). `M/infrastructure/src/services/cli_adapters/registry.rs` (`CliAdapterRegistry::for_program`, exact match on four stems, else generic), `cli_adapters/mod.rs`, `H/bootstrap/agent_services.rs` (registry built).
- **Adapter interface:** `M/application/src/common/interfaces/cli_adapter.rs` (`supports_continue`, `new_session`, `continue_session`, `track_new_session`, `status_hooks`, `sign_in`; 0052 adds `session_naming`), `M/application/src/common/models/session_command.rs` (`SessionPlan`, `SessionCommand`; 0052 adds `SessionPlan.session_name` and `SessionNaming { StartOption { max_chars }, ServerTitle, OfficeOnly }`), `cli_adapters/command_builder.rs` (`base_arguments`: person arguments, then additions' flags, then the adapter's own arguments; the startup prompt is typed, never an argument), `cli_adapters/claude.rs` and `gemini.rs` (`--session-id`), `generic.rs` (no id, no continue). No adapter checks the person's arguments for session options today.
- **Launch:** `M/application/src/common/session_launcher.rs` (`prepare`, `build_launch`, `begin_session`, `status_hooks_request`), `H/bridges/terminal_host.rs` (`prepare`: office environment values; hook arguments; 0052: name option check and the batch-script rule), `T/infrastructure/src/services/pty_host.rs` (`env_clear` then exactly the request's environment; Windows: npm shim resolution, else `cmd.exe /d /c` for a batch script), `H/bridges/batch_script_rules.rs`.
- **Bounded child (0019):** `M/infrastructure/src/services/status_command.rs` (`run_status_command`: no shell, no terminal, null input, exact environment, deadline that ends the process tree) and `bounded_child.rs` (`own_process_group`, `end_tree`). The `claude` hook probe `H/bridges/status_hook_files.rs` (`probe_version`, 5 s, kills only the direct child) stays as is.
- **Continue:** `M/application/src/common/continuation.rs` (`continuation_of` and its reasons), `continue_session_handler.rs` (person pick), `resume_agent_handler.rs` (`continue_or_start_new`, `fall_back`, `refusal_reason`; bulk resume and wake), `M/application/src/queries/list_sessions/` (`cannot_continue_reason`), `H/server/resume_requests.rs` (`can_continue` on the wire). `agent_sessions` has `cli_session_id`, `program`, `folder` (migrations `0003`, `0013`).
- **Presence (0052):** `M/application/src/common/interfaces/session_presence.rs` (`SessionPresence::check(&PresenceQuery) -> Presence { Present, Missing(String) }`; `PresenceQuery { program, fixed_arguments, cli_session_id, working_folder, environment }`), `M/infrastructure/src/services/cli_adapters/session_presence.rs` (10 s; match on the stem; unknown stem gives `Missing`), `start_task_session_handler.rs` (`open_new`: `StartOption` restarts a run with no input on the same id with the name).
- **Status (0024):** `H/server/router.rs` and `hook_requests.rs` (`HookEventKind`, `RateLimiter` 50 per second), `src/shared/wire/src/protocol.rs` (`MAX_HOOK_REPORT_BYTES` 64 KiB), `H/bridges/hook_sessions.rs` (`HookSessions`, `HookState { source, reason, turn_open, ask_open, compacting }`, `apply_locked`, `input_ends_ask`, `blocks_typing`), `H/bridges/hook_status_bridge.rs`, `H/server/hook_events.rs` (`hook.changed`), `M/domain/src/value_objects/settings.rs` (`hook_status`, default on).
- **Terminal output:** `T/infrastructure/src/services/terminal_session.rs` (`run_reader`, 8 KiB reads; `handle_output`: redaction, emulator, broadcast), `T/infrastructure/src/services/screen_emulator.rs` (`vt100` 0.18.1, which drops unknown OSC), `T/domain/src/services/query_scanner.rs` (stateful CSI scanner, the model for a split-read scanner), `T/domain/src/events/terminal_event.rs` (`TerminalEvent`). No OSC is read from output today.
- **Typing:** `T/domain/src/services/open_question.rs` (`shows_open_question`: yes or no choices, permission phrases, a marked numbered choice, a choice list that ends the screen with at most 1 row below), `H/bridges/directive_bridges.rs` (`readiness`, `screen_is_clear`), `H/bridges/typed_input.rs` (`type_after_first_output`: pastes at the first output, no screen check), `H/bridges/person_input.rs`.
- **Desktop:** `D/modules/agent/models/command-preset.ts` (`COMMAND_PRESETS`, `presetOfCommand`) and its spec, `D/shell/assets/characters/character-kind.ts` (`CHARACTER_KINDS`, `characterKindOf`, which today reads the whole command, so `claude --model x` draws the general character), `character.svelte`, `eye-anchors.ts` (`Record<ArtKind, ...>`), `character-kind.spec.ts` (one SVG per kind, under 20 KB, no text or image), `D/modules/hook-status/models/hook-status.ts` (`HOOK_STATUS_HELP_TEXT`, `SWITCH_ON_TEXT`), `hook-status-section.svelte` (`SUMMARY`), `D/modules/agent/models/agent.ts` (`AgentHook`, `readHook`, `statusSourceText`), `agent-details.svelte`, `session-list.svelte`, `E/support/mock-core.ts`, `E/office-building.spec.ts` (`CLI_COMMANDS`), `E/agent-form.spec.ts`. Flat body colors in use: lilac, ochre, red, grey, brown.
- **Isometric (0051):** `D/.../isometric/mascots.ts` (`CHOSEN_MASCOTS`, `featureOf` exhaustive switch, `mascotGeometry`, `eyeInkOf`, `isSeeThroughWhenFaded`; no guard around a failed build), `isometric/art/mascot-colors.ts` (`Record<ArtKind, { body, feature }>`), `mascots.spec.ts` (`SHOWN_KINDS`, `DARK_FACED_KINDS`), `character-atlas.spec.ts`, `E/office-isometric.spec.ts`.
- **Pi facts:** research.md (checked on 1.9.1, with sources). The interfaces the office reads and writes: contracts/interfaces.md.
- **Rules:** `scripts/check-boundaries.sh` (modules meet only through host ports), clippy `-D warnings`, `cargo fmt`, `svelte-check`, eslint, prettier; public text has no internal names; archived specs are not edited; heavy builds run one at a time.

## Decisions

- **D1 Start.** Rebase on `main` after 0047, 0051, and 0052 are merged. Before T2, re-read the symbols in Context; if 0052's `SessionPresence`, `SessionNaming`, or naming step, or 0051's `mascotGeometry` changed shape, adapt the task text in an amendment to this plan before code.
- **D2 Server kind.** `PiAdapter` in `M/infrastructure/src/services/cli_adapters/pi.rs`, registered for the stem `pi`. New trait methods with defaults that keep the other adapters unchanged: `minimum_version() -> Option<CliVersion>` (Pi: 1.6.1), `reports_program_status() -> bool` (Pi: true), `checks_presence_before_continue() -> bool` (Pi: true). Pi also has `supports_continue` true, `session_naming` `StartOption { max_chars: 100 }` (A8), `status_hooks` false, `sign_in` default (A6), and no `track_new_session`.
- **D3 Version gate (FR-001).** Port `CliVersionProbe` in `M/application` with `fn version(&self, program, folder, environment) -> ProbedVersion { Found(CliVersion), NoVersion(String), TimedOut }`; the implementation `cli_adapters/cli_version.rs` runs `<program> --version` with `run_status_command` (5 s, process tree ended) and takes the first `N.N.N` of the output, the program resolved as the sign-in check resolves it. It is called at every start of an adapter with a minimum version (new, continue, task session) and never cached.
  - Where it runs: before the start takes the status order (`H/server/agent_requests.rs` `ORDERED_REQUESTS`), as 0019 D13 runs the sign-in check: `CliVersionGate::check_ahead` returns a thread scope that holds the one answer for that start, and `prepare` takes it. A start with no scope (a task run, a `claim_starting` retry) probes in place. So a slow probe never holds the status of other agents.
  - Below the minimum, no version, or time out: the start uses the general adapter (no id, no name, estimated), the agent keeps kind `pi` for the preset, the art, and D9, and the status reason is one of:
    - R1 "pi `<version>` is older than 1.6.1, so it runs as a general command"
    - R2 "pi gave no version, so it runs as a general command"
    - R3 "pi did not answer the version check within 5 seconds, so it runs as a general command"
  - On a continue the probe runs before the check of D5, and a fallback acts as follows: a person's pick is refused with "cannot be continued: `<R1 to R3>`" and nothing starts; a bulk resume or a wake starts a new general session with that reason in the details and the action record; a task reopen takes 0052's "cannot be reopened" branch. A new task session after a fallback is a general run (0052's `OfficeOnly` path).
- **D4 Session arguments (FR-002, FR-004, FR-006).** As in contracts/interfaces.md section 3:
  - New session: `--session-id <id>`. The id is the launcher's new UUID v4; the launcher draws again while any stored session of any agent has that `cli_session_id`. It is recorded in `begin_session`, before the first office input.
  - Own session option: if the person's arguments or the additions' flags hold `--session`, `--session-id`, `--fork`, `--continue`, `-c`, `--resume`, `-r`, or `--no-session` (also as `--option=value`), the office adds no session option and no name, records no `cli_session_id` (so `continuation_of` refuses the continue), and the adapter returns note N1.
  - `--`: if the person's arguments or the flags hold `--`, the office adds no option at all, records no `cli_session_id`, and the adapter returns note N2. Spec Edge cases allow this branch; it avoids misplacing an option when `--` is the value of another option (OD-2).
  - The same two rules hold on a continue: `continue_session` returns `None` when the current command or flags hold an own session option or `--`, and the refusal reason is N1 or N2. This covers an agent whose command was edited to `pi --continue` after its sessions were recorded.
  - The adapter returns a note in a new `SessionCommand.note: Option<String>`; the launcher hands it to `HookSessions` as the session's note (D12).
  - Without the terminal interface (`-p`, `--print`, `--mode json`, `--mode rpc`, also `=` forms): options as for a new session, status channel off with reason R5.
  - The office adds only the options and the one environment value of the contract; a test checks the whole difference against the person's command and environment.
- **D5 Continue (FR-003).** The continue command is `--session-id <recorded id>`, never `--session`, `--continue`, `--resume`, or a name: it opens the stored session of the working folder and asks nothing (OD-1). Before every continue of an adapter that checks presence, the office runs the check of D6:
  - Present: continue.
  - Missing(reason): a person's pick is refused with "cannot be continued: `<reason>`" and nothing starts; a bulk resume (0013) or a wake (0018) starts a new session by FR-002 through `fall_back`, with note N4 and the action record entry with the reason; a task session follows 0052's "cannot be reopened" branch.
  - Unchecked(reason): a pick, a bulk resume, or a wake continues on the id with note N5; a task session takes the "cannot be reopened" branch.
  The gate sits in `continue_session_handler.rs` and `resume_agent_handler.rs` (`continue_or_start_new`); T5 searches for every other call of `continue_session` and puts it behind the gate or proves with a test that it passes through one of these.
- **D6 Presence check for Pi (FR-003, PB-2).** `cli_adapters/pi_sessions.rs` behind 0052's port, with the arm `Some("pi")` in `session_presence.rs`. `Presence` gains `Unchecked(String)`; 0052's call sites treat it as `Missing`, the D5 gate as "continue with a note". `PresenceQuery` gains the additions' flags if it does not carry them. Pi's working folder is the physical path (`process.cwd()`), so the check first canonicalizes the agent's working folder (symbolic links resolved, the Windows `\\?\` prefix removed) and uses that path for the folder name and every compare; a folder that cannot be canonicalized gives Unchecked. Steps, all within 10 s, else Unchecked:
  1. Configuration folder: `--agent-dir` in the arguments or flags, else `PI_CODING_AGENT_DIR` of the launch environment, else `<home>/.pi/agent`; a leading `~` is the home folder of the launch environment.
  2. Session folder: `--session-dir`, else `PI_CODING_AGENT_SESSION_DIR`, else `sessionDir` of `<working folder>/.pi/settings.json`, else of `<configuration folder>/settings.json`, else the default `<configuration folder>/sessions/--<encoded working folder>--` (research.md). A relative value resolves against the working folder. Only the `sessionDir` key is read; a missing file means no setting; a file that cannot be read or parsed gives Unchecked.
  3. A missing session folder gives Missing("pi stores no session for this folder"); one that cannot be listed gives Unchecked.
  4. For each `*.jsonl` file, files whose name ends in `_<id>.jsonl` first: read the first line only, at most 1 MiB, and compare `type` `session` and `id`. In the default folder of the working folder, a matching id is Present. In any other folder, the header's `cwd` must also equal the working folder (resolved, case-folded on Windows). No match gives Missing("pi no longer stores session `<id>` for this folder"); no match and a first line that could not be read gives Unchecked.
  The check opens files read-only and never creates, changes, locks, or deletes anything.
- **D7 Status channel (FR-005, 0001/FR-020, 0024/FR-021).**
  - Launch: `H/bridges/program_status_plan.rs` decides for each start of an adapter that reports program status and passed D3. Hook status off: estimated with today's "hook status is off". The login environment or the additions set `PI_PROGRAM_STATUS`: the office keeps the value; `1` turns the channel on; any other value gives R4 "the command or the login environment turns pi's status reports off" (OD-5). D4 mode without the interface: R5 "pi runs without its terminal interface, so it reports no status". Windows on the fail branch of D8: R6 "the Windows terminal layer does not pass pi's status reports". Otherwise the office adds `PI_PROGRAM_STATUS=1` to the child environment and asks the terminal to scan the run. R1 to R6 are status reasons (the status is estimated); N1 to N5 are notes (D12).
  - Terminal: `T/domain/src/services/program_status_scanner.rs`, a stateful scanner by contracts/interfaces.md section 1, and `TerminalEvent::ProgramStatus { state: ProgramState, at: Instant }` with `ProgramState { Working, Blocked, Done, Error, Idle }` and the monotonic instant at which `handle_output` read the bytes. The terminal start request gets `scan_program_status`; `handle_output` feeds the raw bytes to the scanner before the emulator and changes no byte. The scanner never decodes or keeps `msg`, `kind`, or `app`. The rate limit (50 per second per run) is applied in the terminal session, before the event enters the shared broadcast, so a flood of reports cannot push other events out of it (`terminal_events.rs` holds 256 events for all agents).
  - Host: the terminal event bridge passes the event of the agent's current run to the hook status bridge as a report of that session: Working as turn started, Done and Idle as turn stopped, Error as turn failed, Blocked as permission asked. `HookSessions` keeps a channel per run (`None`, `Hooks`, `ProgramStatus`) and drops an event for a run whose channel is not `ProgramStatus`. The first report makes the session exact; everything after is today's machine. When the bridge's receiver lags (events dropped) while an agent has a `ProgramStatus` run, the bridge opens that agent's question hold (D9), because a dropped blocked report must never let office text through.
- **D8 Windows (A1).** T6 builds both branches: a Windows-only constant `WINDOWS_PASSES_PROGRAM_STATUS`, set to `false` (R6) until proven, and a pass-through test that runs a child printing OSC 7501 through the office's own pseudo terminal and asserts the branch that the constant names. Local runs cover Linux (and macOS where a machine is at hand); the Windows result comes from CI, which runs only after the owner authorizes the push (D16). If CI shows the reports arrive, a follow-up commit in the PR sets the constant to `true`, and Windows then works as Linux. While it is `false`: R6 on Windows only, SC-003 and the `asks permission` part of SC-004 apply only where reports arrive, and T12 records it in Deviations. No bundled pseudo console (OD-9).
- **D9 Pi question hold and typing (FR-006, Terms).**
  - Hold: for a `ProgramStatus` run, `HookSessions` keeps `QuestionHold { Closed, Open { opened_at } }` and the instant of the agent's last person input. A blocked report opens the hold and sets `opened_at` to the report's `at` (a new blocked report while open moves it). A report that is not blocked closes the hold only when the last person input is after `opened_at` and the report's `at` is after that input; the order is decided by the instants, never by the order in which the host applies events. Person input is what the person types or pastes into the terminal (`person_input.rs`), an arrow key included; terminal replies (focus reports, mode and color answers, cursor position reports, the same set that `viewer_reports.rs` already tells apart) are not person input. The end of the run clears the hold. `blocks_typing` returns true while it is open, so `readiness` waits too.
  - Screen check: `open_question.rs` gets `shows_open_question_with(screen, QuestionMarkers::Pi)`: today's rules, plus the dialog key hint of Pi's select and input dialogs and the trust title as T1 (f) records them, and rows of box-drawing characters only do not count as rows below a choice list. T1 (f) also records Pi's idle editor, a working screen, and a finished answer, and none of them may match. `readiness` and the startup gate use the Pi markers for an agent of kind `pi` (by program stem, D3 fallback included); every other agent uses today's function unchanged (OD-3).
  - Startup prompt: for kind `pi`, `typed_input.rs` waits after the first output until: no open hold, the Pi screen check finds no question, and either, with the channel on, the first report that is not blocked has arrived, or one quiet period has passed after the first output (with the channel on and no report, and always with the channel off, so a question that Pi draws after its first output is on the screen before the check). It re-checks on each terminal event and every 500 ms, checks once more right before the paste, pastes only while the child has bracketed paste on (else it keeps waiting, so a line break of the prompt can never act as Enter in a list), never submits, and stops when the run ends. Other kinds keep `type_after_first_output`.
- **D10 Task sessions (FR-004, 0052).** Pi gets `SessionNaming::StartOptionChecked { max_chars: 100 }`, a new variant that follows 0052's start option path (`--name` and the name as two argument elements, the restart of a run with no input on the same id of 0052 D5, the batch-script rule: a launch through `cmd.exe` with a character that the command host reads starts without the name, 0052/FR-007; the npm shim path runs `node` directly and needs no rule) but records nothing at start and keeps `name_in_cli` 0 until its check. Name check: on 0052's after-submit path (the place `codex` tracking uses), the office runs D6 every 500 ms for up to 10 s; Present sets `name_in_cli` 1 and records "named in the CLI"; anything else keeps 0 and records 0052's "name kept in the office". Every match on `SessionNaming` and every list of CLIs that name a session in 0052's code and texts gets the variant or Pi.
- **D11 Test data.** Hands-on runs and the ignored real-Pi test use a scratch working folder, a scratch Pi folder (`PI_CODING_AGENT_DIR`), a scratch office data folder, and a local stub model server on 127.0.0.1 (OpenAI-compatible, fixed answers, an error on demand) declared as a custom provider in the scratch `models.json`. Never the person's Pi folder, a credential, a network provider, or the owner's real office database (OD-10).
- **D12 Texts and notes (UX).** `HookState` gains `note`, sent as `note` on `hook.changed` (contracts/interfaces.md section 2). A note says why the office cannot continue or did not continue a session as expected; why the status is not exact stays a reason (R1 to R6). Notes: N1 "the command chooses its own pi session, so the office cannot continue it"; N2 "the command holds --, so the office adds no pi option and cannot continue it"; N4 "pi no longer stores the earlier session, so a new session started"; N5 "the office could not check that pi still stores this session: `<reason>`". Agent details show "Session note: `<note>`" under the status source. The session list shows a refused pick as "cannot be continued: `<reason>`" on that line, as text. Settings texts: `HOOK_STATUS_HELP_TEXT` "claude and pi agents report their turns, questions, and permission requests to the office, so the status is exact. Off: the office guesses the status from the quiet period. The change applies from the next session start of each agent."; `SWITCH_ON_TEXT` "On: claude and pi sessions report their status."; `SUMMARY` "claude and pi agents report their status to the office." The card title stays.
- **D13 Desktop kind and art (FR-001, 0047/FR-001, 0051/FR-009 modified).**
  - Preset `{ program: "pi", label: "Pi" }` between OpenCode and Aider.
  - `characterKindOf` reads the program name of the command's first word: folder (`/` or `\`) removed, one extension removed, lower case, as the server's `program_stem` does. This also fixes the kind of every command with arguments (OD-4). `pi` joins `CHARACTER_KINDS` before `general`.
  - Flat `pi.svg`: original art in the style of the five others, body sage green `#7fae8f` with shade `#5b8a6c`, feature a round leaf on top of the head, standard eye anchors; no Pi logo color.
  - Isometric `piBlocks`: unit boxes, one unit deep, on the 4 by 4 grid of A7: coral row 0 columns 0 to 2 and row 1 column 2; blue column 0 rows 1 to 3 and row 2 column 1; yellow column 3 rows 2 and 3. Eyes on the front of the top bar, dark eye ink, see-through when faded like the others. Colors sampled from the owner's reference image, which stays outside the repository.
  - Fallback guard: `mascotGeometry` builds the chosen mascot inside a guard; a failure draws the kind mascot (body and `featureOf`), and its failure the general mascot; the plate does not change. It applies to every kind, as 0051/FR-009 states (OD-7).
- **D14 No migration.** The kind is not stored, Pi ids use `agent_sessions.cli_session_id`, and notes live in memory. If a task finds that it needs one: its number is provisional, the change that merges to `main` last renames its migration to the next free number and tests from a database of the previous version, and no hands-on or QA run uses the owner's real office database before `main`.
- **D15 Constitution check.** Module boundaries hold: the scanner is in the terminal module, the adapter, presence, and version probe in the agent module, and the host wires them through ports; no new dependency. Public text: program names in code style; "Pi" is the CLI's own name, as "Claude Code" is in the presets. The Pi facts carry sources (research.md); a fact that fails T1 takes the stated fallback. `docs/ARCHITECTURE.md` gets the new status channel (T12).
- **D16 Delivery and commits.** One PR, `per-task` commits: approval of this plan authorizes one local signed commit per task on `feat/0053-pi-agent-kind`, nothing more; push and PR need their own go-ahead. If the owner wants two PRs: T1 to T8 (server) and T9 to T11 (desktop), with T12 in the second.

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | Continue with `--session-id`, not `--session`. | It never asks the fork question; a session gone between check and start opens empty under its id, as the spec already accepts for a check that cannot tell. |
| OD-2 | A command with `--` gets no office option. | The spec allows it; placing options before `--` can break an option whose value is `--`. |
| OD-3 | Pi screen markers apply only to `pi` agents. | PB-1: other CLIs keep today's check. |
| OD-4 | The desktop picks the kind from the program name. | Spec Terms; today `pi --x` would draw the general character. It also fixes `claude --model x`. |
| OD-5 | A person's `PI_PROGRAM_STATUS` other than `1` counts as off. | Pi then waits for a terminal answer that the office does not give. |
| OD-6 | A "Session note" line in the agent details. | The status reason shows only for a session that is not exact; a cannot-continue note must also show for an exact one. |
| OD-7 | The mascot build guard covers every kind. | 0051/FR-009 as modified states it for every mascot; 0051 has no guard today. |
| OD-8 | One PR. | Same shape as 0052; a clean split point exists. |
| OD-9 | No bundled Windows pseudo console. | A new shipped binary is out of scope; A1 gives the fallback. |
| OD-10 | A local stub model for every real-Pi run. | No credentials, no network, repeatable answers. |
| OD-11 | Pi on Windows stays estimated (R6) until CI shows that the reports pass the pseudo console. | Safe default; the push that runs CI needs the owner's go-ahead. |
| OD-12 | The startup prompt for Pi waits for bracketed paste and, without status reports, one quiet period. | A raw line break could act as Enter in a Pi question; the cost is a short delay before the prompt shows. |

## Scope

In: D1 to D16, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to `claude`, `codex`, `gemini`, `opencode`, or general sessions beyond D13's desktop kind fix; answering Pi's OSC 7501 support query; reading any Pi file beyond D6.

## Tasks

### T1 Check Pi hands-on (no product code)

With D11's scratch setup on Linux, results in `.agents/work/0053-pi-agent-kind/evidence/t1-pi-check.md` with the command output:
(a) `pi --version` of the installed Pi and of 1.6.0 and 1.6.1 installed into a scratch npm prefix: version line, exit code, time, no file created.
(b) a first message through the stub: the session file name, and the header `id` and `cwd`.
(c) a continue with `--session-id <id>` shows the earlier conversation and asks nothing; the same with `--session-dir`, `PI_CODING_AGENT_SESSION_DIR`, a global and a project `sessionDir` (the project's wins), and `--agent-dir`; and in a working folder reached through a symbolic link: the folder name and the header `cwd` use the physical path.
(d) `--name` with `web fix login T-1`, `-x`, `/quit`, and `a "b" c`: each shows in `/resume` and in the stored file.
(e) through the office's own pseudo terminal (a small test binary over `portable-pty`) with `PI_PROGRAM_STATUS=1`: working at a submit, done at the end, error on a stub error, idle on Escape, blocked for trust, first-time setup, an extension select, confirm, and input dialog (a scratch test extension), and sign-in; a custom dialog with no blocked report; `clear` at exit; no report with `PI_PROGRAM_STATUS=0`.
(f) the screen text of each Pi question: trust, first-time setup, missing session folder, the fork offer of `--session`, the three extension dialogs, a custom dialog built with Pi's own select list, and sign-in; and, as screens that must not match, Pi's idle editor, a working screen, and a finished answer. Also record which terminal replies (focus, mode, color, cursor position) the attached terminal sends to Pi at start.
(g) repeat (e) on macOS if a machine is at hand; else mark it open.
Depends on: start gate.
Done when: each item has pass or fail with output; a fail in (b), (c), or (e) stops the plan with a note to the owner; (f) is saved as text for T7.

### T2 Kind, version gate, and general fallback (D2, D3)

Files: `cli_adapters/pi.rs` (skeleton), `registry.rs`, `cli_adapters/mod.rs`, `cli_adapter.rs` (the three defaulted methods), `M/application` `CliVersionProbe` port, `CliVersion`, and `CliVersionGate` (`check_ahead` scope), `cli_adapters/cli_version.rs`, `session_launcher.rs` (gate before `build_launch`), `H/server/agent_requests.rs` (scope taken before the status order, as for the sign-in check), `continue_session_handler.rs` and `resume_agent_handler.rs` (fallback on a continue), `H/bootstrap/agent_services.rs` (wiring).
Tests: stems `pi`, `PI.cmd`, `/usr/bin/pi`, `pi.exe` give the Pi adapter; `pip`, `pi-agent`, `npx`, `python` give the general one (PB-6); 1.6.1 and 1.9.1 pass; 1.6.0, empty output, and `pi` without a number give R1 or R2 and a general start; a fake program that sleeps 30 s with a child process gives R3 within 6 s and leaves no process of its tree; two starts probe twice; a fallback start keeps kind `pi` for D9; while a Pi start waits on a slow probe, a status change of another agent is applied without waiting (host test); a fallback on a continue: a pick is refused with "cannot be continued" and the reason, a bulk resume and a wake start a new general session with the reason, a task reopen takes "cannot be reopened".
Depends on: T1.
Done when: `cargo test -p agent-application -p agent-infrastructure` and `scripts/check-boundaries.sh` pass.

### T3 Session arguments and the fake Pi (D4)

Files: `pi.rs` (`new_session`, `continue_session`, own option scan, `--` rule, interface mode), `session_command.rs` (`SessionCommand.note`), `session_launcher.rs` (id draw against the store), `session_repository.rs` (`cli_session_id_exists`), `HT/support/fake_cli.rs` (`CliShape::Pi`: takes `--session-id` and `--name`, keeps sessions in Pi's layout under a scratch `PI_CODING_AGENT_DIR`, writes the file at the first submitted input, prints scripted OSC 7501 reports, can show a scripted trust question, drawn at a chosen delay after its first output, with bracketed paste on or off).
Tests (adapter level): the exact argument list for a new session, a task session (names `-x`, `/quit`, `a "b" c`, `; rm -rf /`, `$(x)`, each one element), and a continue; each own option in both forms gives no office option and the note value N1, and `continue_session` gives `None`; `--` gives none and N2, and `continue_session` gives `None`; `-p` and `--mode=rpc` mark the start as one without the interface; for 200 generated person commands, the office's additions to the arguments are exactly those of contracts/interfaces.md section 3 (the environment half is in T6); 10 starts give 10 ids, and a stored id is drawn again.
Depends on: T2.
Done when: `cargo test -p agent-application -p agent-infrastructure` passes.

### T4 Presence check (D6)

Files: `cli_adapters/pi_sessions.rs`, `session_presence.rs` (arm, `Unchecked`), `session_presence.rs` port (`Unchecked`, flags in the query), 0052 call sites (treat `Unchecked` as `Missing`).
Tests in scratch folders: default folder found and missing; a working folder reached through a symbolic link finds the session that Pi stored under the physical path; folder encoding for `/home/a/b c` and `C:\Users\a\b` (pure function); `--session-dir` in both forms, the variable with `~`, `--agent-dir`, `PI_CODING_AGENT_DIR`, project over global `sessionDir`, a relative `sessionDir`; another folder with the same and with another `cwd`; case-folded compare on Windows (pure function, plus a Windows-only test); a file named for another id with a matching header; a second line that is not JSON still gives Present; unreadable settings, folder, or first line give Unchecked; a missing folder gives Missing; a 10 s deadline (injected clock) gives Unchecked; a listing of names, sizes, and modification times (not access times, which a read changes) of the whole scratch Pi tree is the same before and after 100 checks (PB-2).
Depends on: T3.
Done when: `cargo test -p agent-application -p agent-infrastructure` passes, and an independent review of the diff has no open blocking finding.

### T5 Continue gate and name check (D5, D10)

Files: `continue_session_handler.rs`, `resume_agent_handler.rs` (`continue_or_start_new`, `fall_back` with the Pi reason), any other `continue_session` call site, the `session.continue` refusal, 0052's naming step (Pi branch), `HookState.note` (N1, N2, N4, N5).
Tests with the fake Pi: US1 scenarios 1 to 4 (a pick continues the recorded id and the fake shows its history; a deleted session is refused with "cannot be continued" and starts no run; a bulk resume and a wake of a missing session start a new session with N4 and an action record entry; an unchecked session continues with N5); a task session that is missing or unchecked takes "cannot be reopened"; a name counts as shown when the fake stores the file within 10 s, else "name kept in the office"; after a working folder change (0037) the office never starts Pi in the old folder; SC-002 shape: 10 new sessions with 10 ids, 10 continues (5 picks, 3 bulk, 2 wakes) on their own ids, and no start argument list holds `--session`, `--continue`, `--resume`, or a name.
Depends on: T4.
Done when: `cargo test -p agent-application -p agent-infrastructure -p office-harnessd` passes, and an independent review of the diff has no open blocking finding.

### T6 Status channel (D7, D8)

Files: `T/domain/src/services/program_status_scanner.rs`, `terminal_event.rs`, the terminal start request, `terminal_session.rs` (`handle_output`), `H/bridges/program_status_plan.rs`, the terminal event bridge, `hook_sessions.rs` (channel per run), `hook_status_bridge.rs`, `hook_events.rs` (`note`), `T/infrastructure/tests/terminal_runtime.rs` (pass-through test).
Tests: every row of contracts/interfaces.md section 1; a report split at every byte counts once; 64 KiB plus 1 gives none and the next report counts; a `BEL` end counts; 51 reports in one second publish 50, and 10 000 reports in one second leave the `Exited` and `QuietPeriod` events of another agent intact; a lagged receiver opens the question hold of a program-status run; `clear` and unknown states give none; the environment of a Pi start differs from the login environment and additions only by `PI_PROGRAM_STATUS=1` (FR-006 first clause, 0001/FR-020); the scanner has no field for the message and the server log of a test run holds no report text; the first report makes the session exact; working shows `working`, done and error `waiting for input` with their detail, blocked `asks permission` and holds idle sleep (0024 tests repeated for the Pi channel); hook status off, `PI_PROGRAM_STATUS=0` in the additions, `PI_PROGRAM_STATUS=0` in the login environment (kept, not overridden), and a version below the minimum give estimated with their reason (SC-005); a report in the output of a `claude`, `codex`, `gemini`, `opencode`, or general session changes nothing (PB-1); a report printed in one agent's terminal changes no other agent (SC-009); the pass-through test asserts the branch that D8's constant names.
Depends on: T2.
Done when: `cargo test -p terminal-domain -p terminal-infrastructure -p office-harnessd` passes locally, and an independent review of the diff has no open blocking finding. The Windows result is read from CI in the final verification (D8).

### T7 Question hold, Pi screen markers, and the startup prompt (D9)

Files: `hook_sessions.rs` (`QuestionHold`), `person_input.rs` (signal), `T/domain/src/services/open_question.rs` (`QuestionMarkers::Pi`), `directive_bridges.rs` (`readiness` by kind), `typed_input.rs` (Pi gate), the start wiring.
Tests: each T1 (f) question screen is found with the Pi markers, and the idle editor, working, and finished screens are not; today's function gives the same result as before on a set of `claude`, `codex`, `gemini`, and `opencode` screens from existing tests (PB-1); blocked, then input, then a report that is not blocked closes the hold; blocked, then idle or done with no input keeps it (a false report by a tool); a new blocked report after input moves `opened_at`, so that input no longer counts; a false idle report read before a key but applied after it does not close the hold; focus, mode, color, and cursor replies do not count as input; an arrow key counts as input; with the channel off, a fake trust question drawn 300 ms after the first output and a prompt of three lines: 0 bytes typed until the question is answered; with bracketed paste off, the prompt is not pasted; the startup prompt is not pasted while the fake shows the trust question, is pasted after the answer and the idle report, and is never submitted; with no report within one quiet period the paste follows the screen check alone; a custom dialog with no blocked report that the screen check finds gets no paste and no directive; 50 directives during a question type 0 characters and wait in the queue (US3 scenario 3); a question that closes with no input keeps directives waiting until the 10 minute withdrawal.
Depends on: T6.
Done when: `cargo test -p terminal-domain -p office-harnessd` passes, and an independent review of the diff has no open blocking finding.

### T8 Host scenarios and the real-Pi test

Files: `HT/pi_agent.rs` (fake Pi, runs in CI on all three systems), `HT/hands_on_pi.rs` (ignored; real `pi` with the stub, D11).
Tests: the independent test of each user story US1 to US4; SC-004 counts with the fake (trust, setup, extension dialog, 10 false idle reports, 10 custom dialogs); SC-006 (10 task directives, each the first submitted input of a new session, each name in the fake's store); SC-010 (20 names with `&`, `|`, `%`, `^`, `"`, `;`, `$(...)`, a leading `-` or `/`: nothing runs, nothing is read as an option; on Windows a `.cmd` fake starts without the name and is marked "name not in the CLI"). `hands_on_pi.rs`: SC-002, SC-003 (20 turns), SC-004 (trust and an extension dialog), SC-006 (names in `/resume`).
Depends on: T5, T7.
Done when: `cargo test --workspace --exclude office-harness-desktop`, `cargo clippy --workspace -- -D warnings`, and `cargo fmt --check` pass, and `hands_on_pi.rs` passes on Linux with its output in the evidence.

### T9 Desktop (D12, D13 except the mascot)

Files: `command-preset.ts` and spec, `character-kind.ts` and spec, `pi.svg`, `eye-anchors.ts`, `hook-status.ts`, `hook-status-section.svelte`, `agent.ts` (`note`), `agent-details.svelte`, `session-list.svelte`, `E/support/mock-core.ts` (Pi agents, `note`, the refusal).
Tests: preset order `claude`, `codex`, `gemini`, `opencode`, `pi`, `aider`, Custom; `pi --x`, `/usr/bin/pi`, `C:\tools\pi.cmd --x`, and `PI` give `pi`; `pip`, `pi-agent`, and `npx pi` give general; `claude --model x` gives `claude`; six body colors differ (fills read from the SVG files); `pi.svg` under 20 KB with no text or image; the note line and the refusal show as text; the three settings texts.
Depends on: T6 (wire `note`).
Done when: `bun test src`, `svelte-check` (0 errors), eslint, and prettier pass.

### T10 Isometric Pi mascot (D13)

Files: `isometric/art/mascot-colors.ts`, `isometric/mascots.ts` (`piBlocks`, `CHOSEN_MASCOTS.pi`, `featureOf`, the guard), `mascots.spec.ts`, `character-atlas.spec.ts`.
Tests: the cells of each color match D13's grid; `SHOWN_KINDS` has six kinds that all differ; Pi is in `DARK_FACED_KINDS`; the eight eye forms show on the Pi mascot (existing tests over all kinds); a chosen builder that throws draws the kind mascot, a kind builder that throws draws the general mascot, and the plate is unchanged; the repository holds no file of the Pi project (SC-007).
Depends on: start gate. Runs in parallel with T2 to T8 (disjoint files).
Done when: `bun test src`, `svelte-check`, eslint, and prettier pass, and a render next to the owner's reference image is in the evidence.

### T11 e2e

Files: `E/agent-form.spec.ts` (Pi preset place; create with `--x` and with empty arguments, 10 times each: SC-008), `E/office-building.spec.ts` (`CLI_COMMANDS` with `pi`: six kinds), `E/office-isometric.spec.ts` (six mascots, the canvas is not blank), `E/hook-status.spec.ts` (R1 and R4 reasons, the note line), a session list refusal; axe on the agent details and the session list in these states.
Depends on: T9, T10.
Done when: these specs pass locally, and the full Playwright suite passes in CI.

### T12 Docs and ship step

Files: `README.md` (the Pi kind: what the office adds, `PI_PROGRAM_STATUS`, that it never passes `--approve`, what the presence check reads, the Windows result of D8), `docs/ARCHITECTURE.md` (a "Status from terminal output" part beside "Status Hook Route"), the living specs: `specs/server-and-terminal/SPEC.md` (a `## Change 0053` section from the ADDED entries, Terms, User experience, Key entities, Success criteria, Edge cases, Assumptions, and Out of scope; 0001/FR-020 replaced), `specs/agent-status/SPEC.md` (0024/FR-021 replaced), `specs/agent-panel/SPEC.md` (0047/FR-001 replaced), `specs/office-scene/SPEC.md` (0051/FR-009 replaced; the term Character kind adds `pi`), a History line in each; the spec's Deviations (the D8 branch, any T1 fallback); `status: shipped`; move to `specs/changes/archive/`; `qa-report.md`.
Depends on: T1 to T11 and the final verification.
Done when: the living specs hold the entries, no PRESERVED line is carried over, `git grep -n "changes/0053"` shows no broken path, and the public-text scan (no em dash, no internal names) is clean.

## QA and evidence

- Each task records its commands and output in `.agents/work/0053-pi-agent-kind/evidence/`.
- Hands-on on Linux with the installed Pi, D11's setup, and a scratch office data folder: SC-001 (start, prompt, Escape, Ctrl+C, continue, in the attached terminal), SC-002, SC-003 (20 turns), SC-004 (trust, setup, an extension dialog that reports blocked, idle sleep on for 3 times the idle time), SC-005 (three cases), SC-006, SC-008 in the app, SC-009 (a listing of names, sizes, and modification times of the scratch Pi tree and the project `.pi` folder before and after an office run differs only by the paths that the same steps create in a control run of Pi by hand, without the office; both lists in the evidence; 100 bad reports), SC-010.
- macOS and Windows: the fake-Pi host tests in CI; SC-001, SC-003, and SC-004 by hand on each system where a machine is at hand. A check that does not run is listed as open in `qa-report.md`, never as passed.
- Known limit to record in `qa-report.md`: a custom extension dialog that shows neither a choice list nor question words and sends no blocked report is not found by any check (FR-006); T1 (f) and T7 cover dialogs built with Pi's own components.

## Final verification

1. `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `scripts/check-boundaries.sh`, `cargo test --workspace --exclude office-harness-desktop`.
2. `cargo test -p office-harnessd --test hands_on_pi -- --ignored` on Linux.
3. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the T11 specs locally; the full suite in CI on Linux, macOS, and Windows, once the owner authorizes the push.
4. Read the Windows pass-through result from CI and settle D8's constant (a follow-up commit if the reports arrive).
5. Every row of the Traceability table has its evidence.
6. The hands-on run above.
7. The ship step (T12), then `/ac:verify`.

## Traceability

| ID | Tasks | Evidence |
|---|---|---|
| FR-001 | T2, T9, T10 | stem tests; version gate R1 to R3 and process tree end; kind kept on fallback; preset, character, mascot |
| FR-002 | T3, T5 | `--session-id` argument; id draw; own option and `--` rules with N1 and N2 |
| FR-003 | T4, T5 | presence check in Pi's folder order; pick refused; bulk resume and wake start new with N4; unchecked continues with N5; task branch |
| FR-004 | T3, T5, T8 | `--name` as one element; restart on the same id; batch rule on Windows; name shown check |
| FR-005 | T6 | scanner contract rows; mapping; rate and size limits; exact at first report; reasons when off |
| FR-006 | T3, T7, T8 | no trust or off option or value; hold rule; Pi markers; startup gate; directives wait |
| 0001/FR-020 (MODIFIED) | T3, T6, T12 | environment difference is only `PI_PROGRAM_STATUS=1`; living spec |
| 0024/FR-021 (MODIFIED) | T6, T12 | Pi channel follows the exact machine; others unchanged; living spec |
| 0047/FR-001 (MODIFIED) | T9, T11, T12 | preset order unit and e2e; living spec |
| 0051/FR-009 (MODIFIED) | T10, T11, T12 | Pi blocks look; fallback guard; six mascots; living spec |
| SC-001 | QA | hands-on Linux; macOS and Windows by hand or open |
| SC-002 | T5, T8, QA | 10 ids, 10 continues on their own ids, no start by name or latest |
| SC-003 | T6, T8, QA | status within 1 s, source exact, 20 turns; Windows by D8 |
| SC-004 | T7, T8, QA | asks permission within 1 s; 0 characters typed; no sleep; false reports; custom dialogs |
| SC-005 | T2, T6 | estimated with reason for hook off, `PI_PROGRAM_STATUS=0`, old version |
| SC-006 | T5, T8, QA | first input of a new session; names in `/resume` |
| SC-007 | T9, T10, T11 | six kinds and six mascots differ; no vendor art in Flat; eight eye forms; no Pi project file |
| SC-008 | T11 | `pi --x` and `pi`, 10 of 10 |
| SC-009 | T4, T6, QA | Pi tree unchanged; bad reports change nothing; other agents unchanged |
| SC-010 | T3, T8 | hostile names stay one element; Windows `.cmd` without the name |
| PB-1 | T2, T6, T7 | other adapters unchanged; reports in other sessions ignored; today's screen check unchanged |
| PB-2 | T4, QA | read-only check; tree listing equal |
| PB-3 | T6, T9 | eight statuses; texts, not only art |
| PB-4 | T9, T10 | other kinds' art unchanged (snapshot of their SVG and mascot parts) |
| PB-5 | T7 | queue, holds, and screen checks unchanged; reports only add holds |
| PB-6 | T2, T9 | `pip`, `pi-agent`, `npx` keep their kind |
