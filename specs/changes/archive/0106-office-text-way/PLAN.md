---
status: completed
spec: specs/changes/archive/0106-office-text-way/SPEC.md
commits: per-task
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
---

# Plan: A quiet start, and only the change typed (0106)

## Summary

Five steps, each usable on its own. First, a change types a short note instead of the whole text. Then `claude` takes the new text when a session continues. Then `pi` and `opencode` get the text as a setting. Last, the app says only what it knows, and the documents follow.

**Effort:** large; one pull request for each step. **Main risks:** a server of its own costs `opencode` one process for each agent (spec A3), and the change of the Linux confinement that keeps each instructions file to its own session. **Decided for the owner:** those two, whole parts in a note, and lowest checked versions.

## Goal

The person reads in the terminal only what changed, every program with a setting starts quietly, and the app never says that a refused text arrived.

## Context

Paths are under `src/`; names are those of `main` with 0099 and may move with 0102 and 0103, so each task searches for the name.

- **Program kind and way:** `BriefingKind`, `briefing_kind`, `choose_way`, and `briefing_arguments` in `modules/agent/domain/src/services/briefing/kind.rs`.
- **Text:** `build_briefing` in `briefing/text.rs` makes one string from `BriefingParts`; `fit.rs` cuts it.
- **Start and continue:** `plan_briefing`, `unchanged_since_given`, `continued_start_instructions` in `modules/agent/application/src/common/briefing_start.rs`; `keep_briefing` in `session_launcher.rs`.
- **Given briefing:** table `agent_given_briefings` (one row for each agent), `given_briefing_repository.rs`, `briefing_service.rs` (`view` compares whole texts).
- **Running change:** `apps/office-harnessd/src/bridges/briefing_watch.rs` pushes the update; `directive_bridges.rs` types it and records it (`record_given`).
- **Refused option:** `bridges/options_retry.rs` blames the screen text `developer_instructions`; `briefing_option.rs` keeps the mark in memory.
- **Version probe:** `version_at_least` in `bridges/status_hook_files.rs`.
- **OpenCode:** `cli_adapters/opencode.rs`, `opencode_model.rs` (0103: `run_variables`, inline configuration), `opencode_server.rs` (`needs_own_server`, `works_outside_session`), `session_titler.rs`.
- **Private folder:** `bootstrap/private_folder.rs`, `config/server_config.rs` (`hooks_folder_path`), `bridges/session_confinement.rs`.
- **Details tab:** `apps/desktop/src/modules/agent/models/briefing.ts`, `components/briefing-section.svelte`; wire mapping in `modules/agent/presentation/src/mappings/entities.rs`.
- **Probe facts:** the spec's Context table. No real program runs outside a closed box without network, with a stand-in model.

## Decisions

- **D0, gate:** 0098 and 0099 are on `main`; code starts when 0102, 0103, and the change that hides office data from the office's own helper programs are there too. Each touches the start of a program. A branch starts from that `main`.
- **D1, parts:** `build_briefing` also answers the text of each part, after the cut. A note holds the parts whose text differs. Comparing parts, not lines: a part is what the agent can replace as a whole.
- **D2, what the agent holds:** the given row gets the parts of the last text that reached the agent (new column `parts`, JSON), the last note with its time (`note_text`, `noted_at`), and whether the session also holds a typed text of the office (`has_typed_text`, T2; it replaces the planned `is_session_frozen`, because each start knows by itself whether the session keeps its earlier instructions, and only a typed text has to be remembered). One new migration with the next free number at that time, and one more for T2. An old row has no parts, so its next change gives the whole text once. The row's text stays "what holds now", so the change detection of `briefing_service.rs` and the watch do not change. A note rewrites text and parts and keeps the way and time of the last whole text; the check at a continue (`given_at` against the start of the session) takes the later of `given_at` and `noted_at`.
- **D3, note or whole:** the note is built in the domain (`briefing/note.rs`, pure). Its first line: `The office changed what you were told (<part names>). What follows replaces what you were told before about these.` A removed part reads `<name>: none any more.` The whole briefing is given instead when the note is not shorter, or there are no stored parts. What the running session holds is kept in memory beside the queue from its start on, and becomes the given briefing only when a text was submitted: the row of an earlier session never makes a note for a session that did not get the text.
- **D4, claude:** the office adds `--system-prompt-snapshot off` to every start that passes the briefing, for 2.1.257 or later, unless the command passes that option. With it the continued session takes the new text, so no note is typed unless a note was typed into that session before.
- **D5, pi:** `BriefingKind::Pi` with `--append-system-prompt <text>` as one argument. On a Windows batch start the text is typed, as for the others. `pi.rs` already strips briefing arguments when the command refuses its own session.
- **D6, opencode:** file `instructions/<session id>.md` beside the hook settings folder, outside the private folder, written with `replace_private_file` right before the spawn, removed when the session ends and swept at server start. The path is added to the `instructions` list of the inline configuration that 0103 already edits (`run_variables`); the person's entries stay. The run already has a server of its own (0080/FR-002); where `works_outside_session` says that it has none, or the command starts a subcommand, the briefing takes the next way. The title command reaches the session as it does today.
- **D7, file and confinement:** `prepare_folders` in `bootstrap/private_folder.rs` creates `instructions/` with mode 0700 before the first session. The Linux shim covers it on every path to it with an empty file system and binds into the cover the one file of this session, read-only. The cover of `private/` cannot be reused as it is (`nr_inodes=1`, read-only at once): this one needs a mount point for the file and becomes read-only after the bind. The file is opened without following a link (`confine/linux/mounts.rs`; the file is opened before the cover; `confine/arguments.rs` and `bridges/session_confinement.rs` pass its name). The macOS profile (`confine/seatbelt.rs`) denies the folder and allows that one file.
- **D8, check for each version:** a table of lowest versions (`claude` option 2.1.257, `opencode` 2.5.1, `pi` 1.10.0) beside the existing probe, which is generalised to them. A version that cannot be read counts as too old. The retry of `options_retry.rs` blames the option's own name on the last screen for each program (`developer_instructions`, `system-prompt-snapshot`, `append-system-prompt`), and for `opencode` the file name of this run, because the word `instructions` can stand in any error. The reason is recorded.
- **D9, when "given" is written:** for a start that passes a setting, the row and the record entry are written when the run is older than the retry window of 5 seconds, or ends before it without naming the setting; they carry the time of the spawn. A refused start writes neither, because the record cannot take an entry back. Until then the watch and the change note compare with the pending text, kept in memory, so no update is typed for it. A server stop inside the window loses the row, and the next start gives the text again.
- **D10, wire:** `get_briefing` answers two new optional fields, `note_text` and `noted_at`. No new request.
- **Commits:** per task, one pull request for each task, in order. Each is complete and testable alone.
- **Constitution check:** the note and the parts are pure domain code; files and versions stay in infrastructure and the host; no new dependency; one migration.

## Scope

In: the requirements of the spec. Out: its Out of scope list.

## Tasks

### T1: A change types only what changed (D1, D2, D3, D10; FR-001, 0068/FR-004, 0068/FR-005)

Files: `briefing/text.rs`, `briefing/fit.rs`, `briefing/note.rs` (new), `models/given_briefing.rs`, the new migration, `given_briefing_repository.rs`, `briefing_start.rs` (continued sessions of `claude`, `codex`, `first prompt`, `typed`), `directive_bridges.rs`, `briefing_watch.rs`, `entities.rs`, `briefing.ts`, `briefing-section.svelte`, their tests.
**Acceptance:** SC-002 with the programs of `main`; the persona removed reads as none; a note longer than the text, or an old row, gives the whole text with the replace sentence; a change taken back types nothing; the Details tab shows the whole current text and the note.

### T2: A continued claude session takes the new text (D4, D8, D9; FR-003 for claude and codex, 0068/FR-002)

Files: `kind.rs`, `briefing_start.rs`, `session_launcher.rs`, `status_hook_files.rs` (version table), `options_retry.rs`, `briefing_option.rs`.
**Acceptance:** SC-004 for `claude` with a stand-in that answers 2.1.354 and 2.1.250; a refused option runs again without it, types the text, and leaves no row and no record entry of the refused one, also for `codex` (US3/S1); a refused task run is not started again; after an earlier note, a continue types a note.

### T3: pi gets the text (D5, D8, D9; FR-003 for pi, 0068/A1)

Files: `kind.rs`, `briefing_start.rs`, `briefing_watch.rs`, `options_retry.rs`, `docs/using-the-app.md` (the known kinds), `docs/supported-clis.md`, `CHANGELOG.md`.
**Acceptance:** SC-001 for `pi`; 1.9.0 and a refusing stand-in end as SC-005 says; a `pi` whose command refuses its own session starts without the option; a running `pi` gets the note of T1.

### T4: opencode gets the text as a setting (D6, D7, D8; FR-002, 0080/FR-001, 0080/FR-002)

Files: `opencode.rs`, `opencode_model.rs`, a new instructions-file service beside `status_hook_files.rs`, `server_config.rs`, `private_folder.rs`, `confine/linux/mounts.rs`, `confine/seatbelt.rs`, `confine/arguments.rs`, `session_confinement.rs`, `docs/supported-clis.md`, `docs/operations.md`, `session_launcher.rs`, `session_titler.rs`, and the step of 0096 that replaces values in the briefing texts.
**Acceptance:** a start with a stand-in gets the path in the inline configuration, the person's own keys and entries, and `--standalone` once; with a model of 0103 both are in one configuration; each refusal case of FR-002 goes to `typed` with its reason (SPEC, Deviations); the file is owner-only, gone after the session ends and after a server start; on Linux a hidden session reads its own file, cannot change it, and can neither read nor list another's; a saved secret is gone from the running files before the secret changes; a run with the office's `--standalone` and one with the person's each get their title; no file of OpenCode or of the project changes.
Also: the text is built and the file written under the same hold as the step of 0096, so that no secret saved in between stays in it; a running file that cannot be rewritten makes the change of the secret fail and say so, as for a stored text; and the title command runs without the inline configuration of the run, because it needs none of it and the text of an agent stays with its own run. Each of the three has a test.

### T5: Documents and the real programs (FR-001 to FR-003; SC-003, SC-006)

Files: `docs/using-the-app.md`, `docs/agent-api.md`, `docs/ARCHITECTURE.md` (the briefing ways, the new folder, the check due at each new release of a program with a setting), the spec's ship step.
**Acceptance:** SC-003 and SC-006 run in the closed box with the installed programs and their rows are in the QA report; `docs/ARCHITECTURE.md` names the four settings, their lowest versions, and the box check.

## Dependencies

T1 first. T2 and T3 need T1 and are independent of each other. T4 needs T1 and the merged 0103. T5 last. T2, T3, and T4 touch `kind.rs` and `briefing_start.rs`, so they run one after the other.

## Per-task acceptance criteria

Each task's Acceptance line, with a test seen red before the change and green after it.

## QA and evidence

For each task: the touched test files of the domain, application, adapter, and server crates; desktop `bun` tests and the touched browser files for T1; `cargo fmt`, `cargo clippy -- -D warnings`, `scripts/check-boundaries.sh`; CI runs the full suite. T1 and T4 get an independent review of rights and of what a session can read. Heavy runs keep to the limits of the machine. Rollback: each step is one pull request; the migration only adds columns.

## Follow-up

- A `gemini` or `agy` session that is continued a second time without a change gets the whole text again. It is known and is not part of these tasks.

## Final verification

1. Every FR, SC, scenario, and PB row below has evidence.
2. Full CI green on each pull request.
3. A run of the built app with stand-ins for the six programs: start, one change, Details tab.
4. The owner looks at one change of a real agent.
5. Ship step: spec `shipped`, deltas into the living specs of agent briefing and agent confinement, change directory archived, in the last pull request.

## Commit strategy

| Commit | Task | Message                                                                 |
| ------ | ---- | ----------------------------------------------------------------------- |
| 1      | T1   | `feat(agent): type only what changed in a briefing (0106)`              |
| 2      | T2   | `feat(agent): let a continued claude session take the new text (0106)`  |
| 3      | T3   | `feat(agent): give pi its briefing as a setting (0106)`                 |
| 4      | T4   | `feat(agent): give opencode its briefing from a file of its own (0106)` |
| 5      | T5   | `docs: describe how each program gets the office text (0106)`           |

## Traceability

| Criterion                          | Task           | Evidence                                               |
| ---------------------------------- | -------------- | ------------------------------------------------------ |
| FR-001                             | T1             | domain tests of the note; server test of a lead change |
| FR-002                             | T4             | adapter tests; server test with a stand-in             |
| FR-003                             | T2, T3, T4     | version and refusal tests                              |
| 0068/FR-002                        | T1, T2         | `briefing_start` tests                                 |
| 0068/FR-004                        | T1             | watch and writer tests                                 |
| 0068/FR-005                        | T1             | query test; component test                             |
| 0068/A1                            | T3, T4         | way tests of `kind.rs`                                 |
| 0068/SC-004                        | T5             | box run                                                |
| 0080/FR-001, 0080/FR-002           | T4             | confinement tests                                      |
| 0103/FR-009, 0103/SC-010, 0103/A13 | none           | moved: done on the main line by 0080                   |
| SC-007                             | T4             | Linux confinement test with two sessions               |
| SC-008                             | T4             | server test of a secret save                           |
| US1/S1, US1/S2, US1/S3             | T1             | server and component tests                             |
| US2/S1, US2/S2                     | T4             | stand-in test; box run                                 |
| US2/S3                             | T3             | server test                                            |
| US3/S1                             | T2, T3, T4     | refusal tests                                          |
| US3/S2                             | T4             | version test                                           |
| SC-001                             | T3, T4         | way and start tests                                    |
| SC-002                             | T1, T3         | server test for each program                           |
| SC-003                             | T5             | box run                                                |
| SC-004                             | T1, T2, T3, T4 | continue tests                                         |
| SC-005                             | T2, T3, T4     | refusal and version tests                              |
| SC-006                             | T5             | box run                                                |
| PB-1                               | T4             | file check in the start test                           |
| PB-2                               | T1             | existing way tests                                     |
| PB-3                               | T1             | existing queue tests                                   |
| PB-4                               | T4             | 0103 tests plus the combined case                      |
| PB-5                               | T1             | existing `whoami` and cut tests                        |
