---
status: completed
spec: specs/changes/archive/0078-first-run-setup-wizard/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: First-run welcome and setup wizard (0078)

## Summary

On the first start of an empty office the window shows a welcome and a five-step setup above the Office view: the agent CLI and its sign-in check, the first CEO, an optional first project and team, the look of the app, and a summary. The person can skip it, leave and come back to it, and open it again from a "Setup guide" card in Settings.

**What you get:**

- A setup state kept in the office as one new setting, `setup_state` (not started, in progress with the step and the values, skipped, done), with an event `setup.changed` so that a second window closes its wizard within 2 seconds.
- One new request, `agent.cli_check {command}`, that answers the CLI check of FR-003 with the status commands, the 5-second timeout, the quoting, and the process rules of the sign-in check (0019), for a command and no agent.
- A desktop module `setup-wizard` with a pure model (steps, show rule, gating, texts), a service and controller (state saved while the person types, creates that never run twice), the wizard panel with its six screens, and the Setup guide card.
- The Look step reuses the Theme choice and the App icon color cards as they are, so their storage and rules do not change (PB-4).
- e2e tests for SC-001 to SC-011, host tests on the real server for the check and the creates, a hands-on run on a fresh scratch office, and the living specs merge.

**Why this approach:** every capability the wizard needs already exists as a request: `agent.create` with a `role` (the CEO), `project.create`, `team.create` with a `lead`, `agent.start`, `settings.get` and `settings.set`. The only server work is the part that has no request today: a place to keep the setup state, an agent-less sign-in check, and one event. The wizard calls the same requests as the dialogs, so FR-004 and FR-005 get the same checks and refusal texts for free. A setting is the existing way the office keeps one small value per office (the terminal appearance, the code editor), it is person-only on the agent channel already, and it needs no migration.

**What it will not do:** the spec's Out of scope list. No tour, no sample data, no CLI install or sign-in, no switch for the structure setting, no second CEO, project, or team, no setup for another office.

**Shape of the work:** 12 tasks, two PRs in order (A: T1 to T3 server, B: T4 to T12 desktop, docs, ship). **Effort:** Large.

**Main risk:** a create that succeeds while the state write fails (crash between the two), which would make a second CEO, project, or team at the next start. D4 answers it: every create is preceded by a read of the office and adopts what is already there, and the ids made are written right after each create.

**Waits on other changes:** the ship step (T12) waits until 0073 has shipped (spec Context). The CEO guide line of the Done step and the custom-guide sentence need the guide source of 0073 (T10). Everything else builds on `main` as it is today. See Dependencies on other changes.

**Decisions taken for the owner:** D4 adopt-before-create, D5 the show rule (the one place where FR-001 and FR-009 need a reading), D6 done before start, D13 e2e default state "done". The owner-proxy decisions are listed once, under Decided on the owner's behalf.

## Goal

Every FR, SC, and PB of `specs/changes/active/0078-first-run-setup-wizard/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run on a fresh scratch office, with CI green on Linux, macOS, and Windows, and the change merged into its living specs once 0073 has shipped.

## Context

Abbreviations: `AD/` = `src/modules/agent/domain/src`, `AA/` = `src/modules/agent/application/src`, `AI/` = `src/modules/agent/infrastructure/src`, `AP/` = `src/modules/agent/presentation/src`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-20 at `7872a24` (`origin/main`, which holds the 0078 spec and the 0068 server part).

- **Settings as the office's small values:** `SettingKey` (`AD/value_objects/settings.rs:246`, `ALL: [Self; 27]` at `:277`) lists each key with `as_str`, `value_of`, `set_from_text`, and a default in `impl Default for Settings`. Structured keys store text that a `parse_*` function checks (`app_shortcuts`, `code_editor`, `terminal_appearance`; error variants `InvalidShortcuts`, `InvalidEditorCommand`, `InvalidTerminalAppearance`, and `TooLarge` in `AD/errors/agent_error.rs`). The values are stored by `settings_repository.rs` (`AI/persistence/repositories/`). `settings.get` and `settings.set` are in `AP/handlers/agent_handlers.rs:267-268`; `set_setting` (`:682-691`) returns the stored value and no event. The desktop reads and writes such a key as `appearance-store.ts` does (`D/modules/terminal/services/`: `settings.get {key}` then `value`; `settings.set {key, value}`).
- **Agent channel:** `settings.` is in `PERSON_ONLY_PREFIXES` (`H/server/agent_call.rs:80`), so an agent can neither read nor write a setting through the helper. The backup export reads only `CARRIED_SETTING_KEYS` (`backup_store.rs:16`), so `setup_state` is left out with no code change; the manifest that the coverage test checks is `SETTINGS` in `H/bridges/backup_rules/coverage.rs:317`, and a key that is not carried needs a `NotCarried` entry there.
- **Sign-in check (0019):** `SignInChecker` (`AA/common/sign_in_checker.rs`) plans a check from an `Agent` (`planned`, `:91-120`: the adapter's `sign_in().status`, `split_command`, own arguments or flags or a key variable of the additions give no check), runs it through the port `StatusCommandRunner` (`AA/common/interfaces/status_command_runner.rs`), and reads the end with `answer` (`AA/common/sign_in_check.rs`: `SIGN_IN_TIMEOUT` 5 s, `quoted_line`, `not_signed_in_reason`, `no_answer_note`). The runner is `H/bridges/status_command_bridge.rs` over `run_status_command` (`AI/services/status_command.rs`: no shell, null input, exact environment, whole process tree ended at the deadline, output kept in memory only). `find_program` (`AI/services/program_lookup.rs:16`) finds a program on the `PATH` of the login environment. Host tests: `HT/sign_in_check.rs` with `HT/support/fake_cli.rs`.
- **Creates:** `agent.create` with a `role` object creates and places in one step (`D/modules/hierarchy/services/hierarchy-service.ts:82-95`: `createCeo` sends `role.kind` "ceo"); `team.create` takes `name`, `project_id`, and either a `lead` object (team and lead in one change) or `lead_agent_id` (`src/modules/hierarchy/presentation/src/handlers/hierarchy_handlers.rs:121-155`); `project.create`, `project.list`, `hierarchy.tree` (its `ceo` field names the CEO), `agent.list`, `agent.list_archived`, `agent.start`. The refusals (empty name, a name that exists ignoring case, over 64 characters, a folder that is not absolute) come from these requests, as for the dialogs.
- **Events:** the desktop gets server events through `watchEvents` (`D/core/api/core-client.ts`); events are built in `AP/mappings/events.rs` (`agent.briefing.changed`, `project.changed`, ...) and attached with `Success::with_event`. No setting has an event today.
- **Desktop shell:** `D/app.svelte` mounts the connection states, then the window with the middle views and the agent region; Settings is `D/modules/panel/views/settings-view.svelte` (groups at `:21-52`, the Agents group snippet renders `IdleSleepSection`, `HookStatusSection`, `WorktreeDependenciesSection`, and the Appearance group renders `ThemeChoiceSection` and `IconColorSection`). `SettingsCard` is `D/shared/ui/settings-card.svelte`. The Theme card is `D/modules/theme-choice/` (native radios, `pickThemeChoice`); the icon palettes are `D/modules/icon-color/` (`IconColorSection` takes `onannounce`). Dialogs: `D/shared/ui/dialog.svelte`, `dialog-footer.svelte` (0045), `folder-field.svelte` with `pickFolder` from `D/core/api`, `text-field.svelte`, `failure-message.svelte`. The command presets and the arguments box are `D/modules/agent/components/command-field.svelte` over `models/command-preset.ts`. The CEO is made in the Organization view and the floor menu through `hierarchy-service.createCeo`.
- **e2e:** Playwright with a mock core: `E/support/window-fixtures.ts` `openWindow` calls `installMockCore` (`E/support/mock-core.ts`), which implements the requests the tests use. Many existing specs open an empty office, so a wizard that shows on an empty office would cover their screens unless the mock starts in a done state (D13).
- **Docs and specs:** `docs/ARCHITECTURE.md` lists the desktop modules (the tree near `:520-560`); `specs/living/settings-and-about/SPEC.md` holds 0049/FR-001 (last restated by 0071, 0083); `specs/living/cli-sign-in-check/SPEC.md` holds 0019.
- **Gates:** Rust: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test` of the touched crates, `scripts/check-boundaries.sh`. Desktop, in `src/apps/desktop`: `bun test src scripts`, `bun run check`, `bun run lint`, prettier, `bun run e2e`. Commit text: `scripts/check-commit-msg.sh` when it is on the base (it is not at `7872a24`), else by hand: conventional prefix, no em dash, no trailer. Heavy runs one at a time.

No design artifact is written: the change adds one setting and one request, both described in Decisions; the spec's own Key entities hold the data model.

## Decisions

- **D1 Setup state.** One new setting, `setup_state` (`SettingKey::SetupState`, `ALL` grows to 28), whose stored text is empty for "not started" and otherwise one JSON object:
  `{"state": "in_progress" | "skipped" | "done", "step": "welcome" | "cli" | "ceo" | "project" | "look" | "done", "values": {"command": "", "ceoName": "", "folder": "", "startCeo": true, "projectName": "", "projectFolder": "", "teamName": "", "leadName": ""}, "made": {"ceoId": null, "projectId": null, "teamId": null, "leadId": null}}`.
  `parse_setup_state` in `AD/value_objects/` refuses an unknown state or step word, an unknown field, a value of the wrong type (`startCeo` must be a boolean; every other `values` field a string; each `made` id a string or null), a value over 4,096 characters, and a whole text over 8 KiB (`InvalidSetupState`, `TooLarge`), and stores the text as given. A setting and not a table: it needs no migration, the office keeps it (A2), another office has its own, and an older build ignores it. The state "not started" is the empty text; "in progress at step n" is `state` plus `step`. The CLI check result is not stored (Key entities).
- **D2 Event.** `settings.set` for the key `setup_state` returns `Success::with_event(setup.changed {state, step})` (`AP/mappings/events.rs`); no other key gets an event. Each window reads the state on connect and on `setup.changed`. The event goes to every connection, the window that wrote it included, so a window that gets it closes the wizard when the state is done or skipped, adopts a new step or new `made` ids, and never replaces the values it holds (the keys typed between a debounce write and its own echo would be lost); a second window learns of a finish or a skip as soon as the event arrives (FR-009, 2 seconds). A connection that drops reads again on the next connect, so a missed event costs nothing.
- **D3 CLI check request.** `agent.cli_check {command}` answers `{outcome, program, reason?}` with `outcome` one of `signed_in`, `not_signed_in`, `cannot_check`, `not_found`. A new `CliCheck` in `AA/common/` takes the command text and does, in this order: split the command (an unparsable command is refused as `agent.create` refuses it); look the program up with the same lookup that a start uses (`find_program` on the login environment); `not_found` with the program name when there is none; `cannot_check` with the reason `no_known_check` when the adapter has no status command, `own_arguments` when the command has arguments of its own (0019/FR-010); else run the status command through the existing `StatusCommandRunner` and read it with the existing `answer`, which gives `signed_in`, `not_signed_in` with `quoted_line` and the reason of `not_signed_in_reason`, or `cannot_check` with `timed_out`, `could_not_run`, or `unclear`. So the timeout (5 s), the null input, the exact environment, the process-tree end, and the quoted line are the code a start runs, and no rule of a start changes (PB-3). The check runs in the home folder of the OS user, because no working folder exists at this step; a status command reads no folder. No session starts and no file of the CLI's configuration is written (0001/FR-021), proven by the host test of T2. The reason "a sign-in key variable is set" of FR-003 cannot arise here, because the wizard has no office additions at this step (the 0019 key variables are read from the additions of an agent); the other reasons of FR-003 stay, and the code path of 0019 for a start is unchanged. The request is not on the agent channel's allow list (`ALLOWED_REQUESTS` is explicit), so only the person's client can call it.
- **D4 Creates never run twice (FR-009).** The controller keeps `made` ids in the state and writes the state right after each create returns. Before each create it reads the office and adopts what is already there: the CEO step adopts the CEO that `hierarchy.tree` names (FR-004 already says the step shows an existing CEO and offers no second); the project step adopts a project of the same name and folder from `project.list`; the team step adopts a team of the same name under that project and its lead. A team and its lead are one request (`team.create` with a `lead` object), so there is no state with a team and no lead. The one window where a create can succeed and its state write be lost (a crash between the two) is then closed by the adopt, not by a transaction. A person who typed the same project name and folder by hand in the meantime gets that project adopted, which is the same project in every way that the office tells apart.
- **D5 When the wizard shows (FR-001 and FR-009 read together).** The wizard shows when the window is connected and: the state is in progress (any office, whatever it holds, so that an office with the CEO that the wizard made still shows it at the Look step), or the state is not started and the office is empty (no agent, active or archived, read from `agent.list` and `agent.list_archived`). It never shows for a state done or skipped, and never for a not-started state in an office that has an agent (an office that upgrades, an imported office, A1). FR-001 as written says "empty" without this in-progress case, while FR-009 and the edge case "The CEO is created, then the app closes" need it; the plan takes the reading above and the spec sentence of FR-001 already says "or whose setup is in progress".
- **D6 End of setup (FR-004, FR-007, PB-5).** "Open the Office view" writes the state `done` first and then, when the choice is on, sends `agent.start` for the CEO. If the app closes between the two, the setup is done and the CEO is stopped, which PB-5 allows; if the start fails, the agent shows as failed with its reason in the Office view, as any failed start does, and the setup stays done. "Skip setup" writes `skipped` and starts nothing.
- **D7 Progress is saved while the person types (FR-009).** The controller writes the state on every step change and, for a text field, 400 ms after the last key (a debounce, flushed on Next, Back, and Skip). A refused or failed write shows "Your setup progress could not be saved. The setup goes on." as text and does not block the step. The values of a step are kept in the controller, so a dropped connection loses nothing the person typed; the write is retried on the next change and on reconnect.
- **D8 Module and placement.** A new desktop module `D/modules/setup-wizard/` (`models/`, `services/`, `state/`, `components/`, `index.ts`); `app.svelte` mounts `SetupWizard` once the window is shown, and `settings-view.svelte` renders `SetupGuideCard` from the module's `index.ts` (ARCHITECTURE rule 1, imports only through `index.ts`). The panel is built on `Dialog` with `DialogFooter` (the pattern of 0045), made non-dismissable by Escape through one new optional prop on `Dialog` (T6); the focus goes to the step heading when a step opens and back to the control that opened the wizard when it closes. The wizard is a layer over the Office view and does not replace it (PB-1).
- **D9 Reuse of the existing controls.** The CLI step embeds `CommandField` (presets and arguments box), the CEO and project steps embed `FolderField` with `pickFolder` and `TextField`, and the Look step embeds `ThemeChoiceSection` and `IconColorSection` unchanged, so the saved values, the defaults, and the fallback are the ones of Settings (PB-4, FR-006). The modules export what the wizard needs through their `index.ts` (`CommandField` is exported from the agent module if it is not yet). If a section's heading level clashes with the step heading (step heading is level 2, the cards' own headings level 3), T6 adjusts the level through the card's existing prop and does not fork the card.
- **D10 Setup guide card.** `SetupGuideCard` is the first card of the Agents group, before the CEO guide card of 0073, with the state as text (Not started, In progress at step n, Skipped, Done) and one action by state ("Start setup", "Continue setup", "Run setup again"). "Continue setup" opens the wizard at the first step that is not finished: the step in the state, or the first step whose entry is not made yet. "Run setup again" writes `in_progress` at `welcome` with `values` and `made` empty and opens at the welcome; it makes nothing until the person goes on in a step, and the CEO step adopts the existing CEO (D4). The card reads the state with the same store as the wizard, so the two never disagree.
- **D11 Structure setting line (FR-004, FR-007, SC-011).** The CEO step and the Done step read `agents_change_structure` through `settings.get` when they open and show its state as text with the sentence of the spec. The wizard offers no switch (A9).
- **D12 Texts.** The step names are the headings Welcome, Command line (the CLI step), CEO, Project and team, Look, Done; the count "Step n of 5" shows from the CLI step on. The six check results use the exact words of FR-003. Every status, result, created, and failed text goes through the one live region of the window (`onannounce`), politely. The exact words of the welcome purpose line and the creating text are fixed in `models/setup-texts.ts` and quoted in the e2e test, so a later change of a word is one place.
- **D13 e2e default state "done".** `installMockCore` gets `setupState?: "done" | "skipped" | "in_progress" | null`, default `"done"`, so that the existing specs that open an empty office keep their screens. The wizard specs pass `null` (not started) or a state. The mock also implements `agent.cli_check` and the `setup.changed` event.
- **D14 Backup.** The setup state belongs to this office and this machine's first run, not to a copy of the office's data, so `setup_state` is left out of the backup file (`CARRIED_SETTING_KEYS` does not list it, so `export_settings` needs no edit, and `backup_rules/coverage.rs` `SETTINGS` names it with a `NotCarried` entry). An imported office is not new anyway (it has agents, D5). T1 checks what the coverage test demands and pins the choice in a test.
- **D15 Two PRs.** PR A (T1 to T3) adds the setting, the event, the request, and their host tests, with no desktop change; it is safe alone (nothing reads the setting). PR B (T4 to T12) is the desktop, the docs, and the ship step. PR B opens only after PR A is merged, as 0068 did.
- **D16 Commits per task**, as the repository's other plans; the messages are in Commit strategy.
- **Constitution Check.** No conflict with the project instructions: no new dependency, no agent starts without an action of the person (PB-5), the agent channel gets no new request (the check is for the person's client; the setting is person-only already), no office data leaves the machine, modules import through `index.ts`, tokens stay the one source of colors, no em dash and no ticket keys in commit text.
- **Deferred lines of the spec:** none.

### Decided on the owner's behalf (the owner may overturn any)

1. D5 and FR-001: the wizard shows for an in-progress setup in a non-empty office. Accepted. FR-009 cannot hold after the CEO step without it; FR-001 of the spec now says "or whose setup is in progress".
2. D3 the check runs in the home folder of the OS user. Accepted: no working folder exists yet, a status command reads none, and the login environment is the same as for a start.
3. D14 the setup state stays out of the backup file. Accepted: it is first-run state of this machine, the allow-list already leaves it out, and a copied "done" would hide the wizard on a new machine.
4. D6 done is written before the CEO start. Accepted: the failure case leaves a stopped CEO (PB-5 allows it), not a running CEO and a wizard that shows again.
5. 0088 (CEO always awake, in progress) turns its keep-awake switch on for every CEO that is created. Accepted: no line in the wizard now; the change that ships 0088 adds one sentence to the CEO step if 0078 is on `main` by then.
6. The reason "a sign-in key variable is set" cannot arise in the wizard (D3). Accepted: FR-003 keeps it in its list (it reads "per 0019"); T4 tests the four reasons that can arise.

## Dependencies on other changes

| Change | State | What 0078 needs or shares | Handling |
| --- | --- | --- | --- |
| 0073 CEO guide (draft, on `main`) | not built | The CEO's briefing holds the CEO guide (SC-001), the Done step names it, Settings has the CEO guide card in the same group as the Setup guide card, and both change 0049/FR-001. | No code of 0078 calls the guide. T3 asserts the guide in the briefing once its server part is on `main`; until then it asserts the 0068 facts and records "guide not on main" as the evidence gap. T10 reads the guide source (default or custom) for the Done-step sentence. T12 waits until 0073 has shipped and restates 0049/FR-001 on the text of that day (spec Context). Card order in the group: Setup guide, CEO guide, Idle sleep, Status from CLI hooks, Worktree dependencies. |
| 0068 briefing | server part on `main` (#333), desktop part not built | The briefing of the CEO is built by the server part, which 0078 relies on and does not change. The desktop part touches `agent-form-dialog.svelte`, `settings-tab.svelte`, and `E/support/mock-core.ts`. | No dependency. The wizard has its own fields and does not use the agent form (PB-2). The shared file is `mock-core.ts`: T8 adds its code in a block of its own and rebases on whichever change merges first. |
| 0079 system prompt per agent (draft, on `main`) | not built | A team lead made by the wizard gets the default text of its role once 0079 ships (spec Context). | No dependency, no task. If 0079 ships first, the lead gets that text with no change here. |
| 0088 CEO always awake | draft, own branch | A CEO that the wizard made has keep-awake on by default and only an `interrupted` or `asleep` CEO is started by the office (0088/A1), so a CEO the wizard left stopped stays stopped (PB-5). | No dependency. See Decided on the owner's behalf, 5. |
| 0090 task page | draft, own branch | None in files: it changes the board. | None. Both add mock-core code; T8 rebases. |
| 0091 workspace references | draft, own branch | It changes the agent region tabs and the file view, not the Office view or Settings. | None. |
| 0092 day and night | plan on `spec/0092-office-day-night` | It adds the "Office light" card to Appearance and rewrites the Appearance description in 0049/FR-001; 0078 adds the Setup guide card to Agents in the same requirement. Its e2e default `officeLight: "day"` sits in `installMockCore` beside D13. | No code conflict (different cards, different group). The text conflict is the one 0049/FR-001 sentence: the change that ships second restates it on the living text of that day, and T12 says so. Both add one default to `installMockCore`; the second to merge rebases. The wizard's Look step does not offer the Office light (the spec lists only Theme and icon color, A4). |
| 0073, 0078, 0079 among each other | all drafts on `main` | 0073 and 0078 both modify 0049/FR-001 and both add a card to the Agents group; 0079 reuses the CEO guide of 0073 as the default system prompt of a CEO. | Ship order 0073, then 0078 (spec Context). 0079 may ship before or after 0078. |

## Scope

**In:** the `setup_state` setting and its parser and event, the `agent.cli_check` request and `CliCheck`, host tests, the `setup-wizard` module (model, service, controller, components), `app.svelte` mount, `settings-view.svelte` card, the one `Dialog` prop, exports of existing controls through module `index.ts` files, the e2e default and wizard specs, `docs/ARCHITECTURE.md`, the docs that name the first start, the request list in the README, the living specs merge.

**Out:** the spec's Out of scope list; any change to the agent form, the new agent behavior, the sign-in check of a start, the theme or icon color storage, the structure setting, the briefing text, and the backup file format; a second place for the setup state in the webview storage.

## Tasks

### Phase 1 Server (T1 to T3), PR A

### T1 Setup state and its event (D1, D2, D14; FR-009, FR-010 state side)

Files: `AD/value_objects/settings.rs` (`SettingKey::SetupState`, `ALL`, `as_str`, `value_of`, `set_from_text`, default empty), `AD/value_objects/setup_state.rs` (+ `setup_state.tests.rs`: `parse_setup_state`), `AD/errors/agent_error.rs` (`InvalidSetupState`), `AI/persistence/repositories/settings_repository.rs` only if the key list is closed there, `AP/handlers/agent_handlers.rs` (`set_setting` attaches the event for this key), `AP/mappings/events.rs` (`setup.changed`), `H/bridges/backup_rules/coverage.rs` (`SETTINGS`: a `NotCarried` entry for `setup_state`, for example a `MACHINE_SETTING` reason; D14), `settings.tests.rs` and `agent_handlers.tests.rs`, README setting list. Depends on: none.

- `parse_setup_state` as D1; empty text reads as not started; `value_of` returns what was stored.
- If another change adds a `SettingKey` first (0092 or another), the second to merge bumps `ALL` and the coverage list; T1 rebases on that.
- `settings.set` of this key sends the event `setup.changed` with `state` and `step`; no other key does.

Acceptance:

- Parser tests: empty is accepted; each valid state and step word is accepted; an unknown state, step, or field, a number where a string is meant, a value of 4,097 characters, and a text over 8 KiB are refused with the error that names the setting, and the stored value stays the earlier one.
- A host test sets the key, reads it back byte for byte, restarts the server, and reads it again.
- An agent connection that sends `settings.get` or `settings.set` for this key is refused (`PERSON_ONLY_PREFIXES`), recorded as any refusal is.
- The backup export holds no `setup_state`, and the backup coverage test passes with the key listed as `NotCarried`.
- `cargo test` of the agent crates and the host test pass; `SettingKey::ALL` has 28 entries and the parse and name tests of every key still pass.

### T2 The CLI check request (D3; FR-003, SC-002, SC-003, PB-3)

Files: `AA/common/cli_check.rs` (+ `cli_check.tests.rs`), `AA/common/mod.rs`, the program-lookup port or method that `CliCheck` needs (read `H/bridges/status_command_bridge.rs` first and use the narrowest seam: a `lookup` beside `run`), `AP/handlers/agent_handlers.rs` (`"agent.cli_check"` and its JSON), `H/bootstrap/agent_services.rs` (wiring), `HT/cli_setup_check.rs` (new, using `HT/support/fake_cli.rs`). Depends on: none (parallel to T1).

- `CliCheck::check(command) -> CliCheckResult` as D3 with the outcomes and reasons listed there; `answer` and `quoted_line` are called, not copied.

Acceptance:

- Unit tests with a fake runner: signed in (exit 0), not signed in (non-zero with a word, the reason quotes one line of at most 200 characters in visible form), timed out, could not run, unclear, no known check (`agy`, `opencode`, `pi`, custom), own arguments (`claude --model x`), program missing, an unparsable command.
- Host tests with test CLIs for the 4 results of SC-002: `signed_in`, `not_signed_in`, `cannot_check`, `not_found`; 0 CLI sessions start (the session table is unchanged); a CLI that records every file it is asked to write finds none; the check sets no environment variable of the office's agent channel.
- SC-003: a status command that never ends gives `cannot_check` with `timed_out` within 6 seconds in 3 of 3 runs, and its process (and its child) is gone 1 second later.
- A host test: an agent connection that sends `agent.cli_check` gets the refusal (the request is not in `ALLOWED_REQUESTS`; the test pins it).
- Two calls at once run two checks and answer both (the desktop sends one at a time, FR-003 edge case "Check twice").
- A start of an agent is unchanged: `HT/sign_in_check.rs` and the 0019 unit tests pass with no edit of their expected values.

### T3 Host scenario of the wizard's creates (D4, D6; FR-004, FR-005, FR-008, SC-001 server side, SC-005, SC-008, SC-009)

Files: `HT/setup_wizard.rs` (new), `HT/support/` helpers only if needed. Depends on: T1, T2.

- On a fresh server with a scratch data folder and test CLIs, run the wizard's request sequence as the desktop will send it: `settings.get` (empty), `settings.set` in progress at `cli`, `agent.cli_check`, `agent.create` with `role` "ceo", `settings.set` with `made.ceoId`, `project.create`, `team.create` with a `lead`, `settings.set` done, `agent.start`.

Acceptance:

- SC-008: `agent.create` for the CEO is refused for an empty name, a name that exists ignoring case, a name of 65 characters, and a relative folder (4 of 4), each with its reason, and creates nothing.
- SC-005 (server side): the sequence is repeated from each cut point (after the CEO, after the project, after the team) with the state as left; the adopt reads find the CEO, the project, and the team, so the office ends with 1 CEO, 1 project, 1 team, 1 lead in 3 of 3 cuts.
- SC-009: the tree holds the project, the team, and the lead under the CEO; a run that skips the step makes none.
- FR-008: after a skip at the CEO step the CEO stays `stopped`, no session starts (6 of 6 cut points leave no running agent); after `done` and `agent.start` the CEO runs.
- SC-001 server side: the CEO's briefing holds the facts of 0068. The assertion that it holds the CEO guide of 0073 is added when 0073's server part is on `main`; until then the test records "guide not on main" and the gap is named in the PR text, not counted as a pass.
- The scenario covers a start that fails (a CLI that exits at once): the state is done, the agent is `failed` with a reason.

### Phase 2 Desktop, docs, and ship (T4 to T12), PR B

### T4 Models (D1, D5, D10, D11, D12; FR-001, FR-002, FR-003 gating, FR-010)

Files: `D/modules/setup-wizard/models/setup-state.ts` (+ `.spec.ts`: read and write the stored text, defaults, a text that does not parse reads as not started), `models/setup-steps.ts` (+ spec: order, step count text, first unfinished step, Back and Next targets), `models/show-rule.ts` (+ spec: D5), `models/cli-result.ts` (+ spec: the four results to text and to the Next gate), `models/setup-texts.ts` (+ spec: the structure line on and off, the guide line, the card texts). Depends on: none.

Acceptance:

- The show rule gives the table of D5 for all 12 combinations of state (4) and office (empty, not empty, no connection).
- "Step n of 5" shows from the CLI step on (CLI is step 1, Done is "Step 5 of 5") and not on the Welcome.
- The Next gate is on for "Found and signed in" and "Found, sign-in cannot be checked" for the chosen command only, and off again after a change of preset or arguments.
- Texts: each of the 4 results, each reason of FR-003 that the check can give (4 of the 5; D3), the structure line with the setting on and off, and the 4 card states; no text holds a CLI's output beyond the one quoted line.
- `bun test src` passes.

### T5 Service and controller (D2, D4, D6, D7, D11; FR-004, FR-005, FR-008, FR-009, SC-005, SC-006)

Files: `D/modules/setup-wizard/services/setup-service.ts` (requests: `settings.get`/`set` of `setup_state`, `agent.cli_check`, `agent.create`, `project.list`/`create`, `team.create`, `agent.start`, `settings.get` of `agents_change_structure`), `state/setup-controller.ts` (+ `setup-controller.spec.ts`), `index.ts`. Depends on: T4, PR A merged.

- The controller holds the state, the step, and the values; saves them as D7; reads the office before each create and adopts (D4); starts the CEO after `done` (D6); listens to `setup.changed` and reads the state again, then closes on done or skipped, adopts a new step or `made` ids, and never replaces the values it holds (D2); handles a refused request by keeping the step and showing the reason.

Acceptance:

- With a fake client: the sequence of T3 is sent in order; a refused CEO create keeps the step with the reason and writes no `made.ceoId`; a project refused after the CEO was made keeps the CEO and does not make it again on the next Next (FR-005 edge case).
- Adopt: a second Next at the project step after a lost state write finds the project and the team and makes neither again.
- Skip at each of the 6 screens writes `skipped`, closes, and sends no `agent.start` (6 of 6); the state of the values stays for a later "Continue setup" (A3).
- `setup.changed` from another window with `done` closes the wizard in the controller within one tick; a dropped connection keeps the values and writes again on reconnect.
- Typing through a debounce write and its own `setup.changed` echo loses no key: with a fake client that echoes each write, keys typed after the write and before the echo are all still in the field (3 of 3 runs); an echo from another window with the same step and other values changes no value in this window.
- A write failure shows the progress text of D7 and does not block Next.

### T6 Wizard components and mount (D8, D9, D12; FR-001, FR-002, FR-003, FR-004, FR-005, FR-006, FR-007, FR-008)

Files: `D/modules/setup-wizard/components/` (`setup-wizard.svelte`, `welcome-step.svelte`, `cli-step.svelte`, `ceo-step.svelte`, `project-step.svelte`, `look-step.svelte`, `done-step.svelte`, `wizard-footer.svelte`), `D/shared/ui/dialog.svelte` (one optional prop so that Escape does not close it), `D/modules/agent/index.ts` and `D/modules/theme-choice/index.ts`, `D/modules/icon-color/index.ts` exports if needed, `D/app.svelte` (mount above the Office view, hidden while not connected). Depends on: T5.

Acceptance:

- Each screen shows its heading, `Back` on every step after the Welcome, `Next` on every step before Done, and `Skip setup` in all 6; the CLI result is a text under "Check"; the CEO step shows the name field (default "CEO"), the folder field with the picker, the command as fixed text, and the start choice on by default; the project and team step shows "Skip this step" and enables the team part only after a project name; the Done step shows what was made, the guide line, the structure line, and "Open the Office view".
- Focus goes to the step heading when a step opens and back to the control that opened the wizard when it closes; Escape closes only an open list or picker; Tab order follows the visual order; a result or a created or failed text is announced politely.
- The Look step shows the Theme choice first and the 14 palettes under it, with the current ones selected, and the sentence that Match system follows the system; a pick applies at once and writes the same storage as Settings (PB-4).
- Not connected: no wizard (checked by the existing connection states).
- `bun run check`, `bun run lint`, prettier pass.

### T7 Setup guide card (D10; FR-010, SC-007)

Files: `D/modules/setup-wizard/components/setup-guide-card.svelte`, `D/modules/panel/views/settings-view.svelte` (the card first in the Agents group; the group description is unchanged), `D/modules/setup-wizard/index.ts`. Depends on: T5.

Acceptance:

- The card shows Not started, In progress at step n, Skipped, or Done as text, with "Start setup" (Not started), "Continue setup" (In progress, Skipped), or "Run setup again" (Done): 4 of 4 states.
- "Continue setup" opens the wizard at the first step that is not finished; "Run setup again" opens at the welcome with empty values and makes nothing until the person goes on (0 agents made before the first Next).
- Not connected: no card, as for Settings today.

### T8 e2e tests (D13; SC-001 to SC-011 except the hand checks)

Files: `E/support/mock-core.ts` (`setupState` option default `"done"`, `agent.cli_check`, the `setup.changed` event, the settings of `setup_state` and `agents_change_structure`), `E/setup-wizard.spec.ts` (new), `E/setup-guide.spec.ts` (new, or one file), `E/support/` helpers if reused. Depends on: T6, T7.

- Fixtures: `setupState: null` for the wizard specs; test CLIs are mock answers of `agent.cli_check`.

Acceptance:

- SC-001 (UI side): from a not-started empty office, Start setup, Claude Code, Check shows "Found and signed in", name and folder, Next, Next (skip project), Next (look), Finish; the Office view shows the CEO running; at most 5 steps after the Welcome.
- SC-002 (UI side): the 4 results show their texts; Next is on for 2 of 4; changing the preset turns it off.
- SC-004: shows by itself in 1 of 1 not-started empty office, and in 0 of 4 (an office with an agent, done, skipped, no connection).
- SC-005 (UI side): close the page and open again at the CEO step: the wizard is at the CEO step with the values, and no duplicate exists after the end (3 of 3 cuts: close, reload, dropped connection).
- SC-006: Skip on each of the 6 screens (6 of 6): state skipped, what was made stays, no `agent.start`, the wizard is gone after a reload.
- SC-007, SC-008 (the refusal texts shown as text under the field), SC-009 (the Organization view shows the project, team, and lead under the CEO), SC-011 (the structure line with the setting on and off, in both steps).
- US2: a theme pick of Dark and the palette Plum apply at once and persist.
- FR-009 second window: a second page that finishes the wizard closes the first within 2 seconds.
- The accessibility snapshot of each screen names its heading and its controls; keyboard-only run through the steps; Escape does not skip.
- The whole existing e2e suite passes with the D13 default; the new specs pass 3 runs in a row.

### T9 Layout, zoom, and accessibility measures (SC-010 automatable part)

Files: `E/setup-wizard-layout.spec.ts` (new), using the helpers of `E/layout-measure.spec.ts`. Depends on: T8.

Acceptance:

- At 360 CSS px width and at 200 percent zoom, for the Welcome and the 5 steps (6 of 6), no horizontal scroll of the panel, no clipped heading, label, or button text, and the footer buttons stay reachable.
- Text contrast and the focus mark of the new controls meet 0033/FR-007 and 0033/FR-008 in both themes (the existing contrast pair test lists the wizard's text and surface tokens, no new token).

### T10 The CEO guide in the Done step (A5; FR-007, SC-001 guide part)

Files: `D/modules/setup-wizard/components/done-step.svelte`, `models/setup-texts.ts`, `E/setup-wizard.spec.ts`. Depends on: T8 and 0073's desktop part on `main` (the read of the guide's source and length).

- The Done step shows the one line that the CEO starts with the CEO guide that applies, with "default guide" or "custom guide" by the source that 0073 shows in its card, and the words of the edge case when the person saved a custom guide earlier.

Acceptance:

- With the default guide the line says so; with a custom guide in the mock the line names it (2 of 2).
- T3's guide assertion is on in the host test, and the evidence gap of T3 is closed. If 0073 is still not on `main` when T9 ends, this task waits and PR B does not leave draft (the ship step needs 0073 anyway).

### T11 Hands-on run and owner checks (SC-001, SC-010, A3)

Files: none in product code; evidence in the PR text and `specs/changes/active/0078-first-run-setup-wizard/qa-report.md`. Depends on: T8, T10.

- On Linux, in the desktop app with a scratch data folder and a scratch `HOME` (never the owner's office data or CLI configuration): a fresh office shows the welcome; the CLI step with test CLIs for each of the four results; the CEO step with a real folder picker; close the app at the CEO step and start again; Skip setup and the Setup guide card; "Run setup again" in an office that has a CEO; the wizard at 360 px width and 200 percent zoom (SC-010); keyboard only.
- The owner's signed-in check: with a real signed-in `claude` and a real signed-out one, the CLI step shows "Found and signed in" and "Found, not signed in" with the CLI's own line; recorded as not run if the owner is away, never as a pass.

Acceptance: each step recorded with a screenshot or a log line; a step that could not run is recorded as not run with the reason.

### T12 Docs, living specs, ship (ship step of the spec contract)

Files: `docs/ARCHITECTURE.md` (the desktop `modules/` list gains `setup-wizard/`, with "the first-run welcome and setup of the office"), the getting-started docs that describe the first start (`docs/getting-started-linux.md` and its siblings: one paragraph that the app shows a setup on the first start and where to find it again), `README.md` (`agent.cli_check` and the setting `setup_state` where the requests and settings are listed), `CHANGELOG.md` (one line under Added), `specs/living/settings-and-about/SPEC.md` (ADDED 0078 entries and the restated 0049/FR-001, with History), `specs/living/cli-sign-in-check/SPEC.md` (a pointer line that the wizard's check reuses 0019), `specs/changes/active/0078-first-run-setup-wizard/` (SPEC `status: shipped`, the folder moves to `specs/changes/archive/`). Depends on: T1 to T11, and 0073 shipped.

- Ship step: restate 0049/FR-001 on the living text of the day it ships (after 0073, and after 0092 or 0083-era text, whichever merged), with "(modified by 0071, 0083, 0073, 0092 if shipped, 0078)"; add the words of Open decision 1 to FR-001 if the owner agreed.

Acceptance:

- The living specs hold the new text of each entry and only the noted parts changed (word diff); the legacy check and the link check find 0 items and 0 new broken links.
- `docs/ARCHITECTURE.md` names `setup-wizard/`; no other section of it changes.
- `scripts/check-boundaries.sh` and its self-test pass.

## Commit strategy

`commits: per-task`: one commit per task, staged by name. A task that a review sends back gets a new commit, not an amend of a pushed one. T11 commits only `qa-report.md`.

| Task | Staged files | Message |
| --- | --- | --- |
| T1 | the T1 files (settings value, setup state parser, error, handler event, mapping, backup coverage, tests, README setting line) | `feat(agent): keep the setup state of the office as a setting (0078)` |
| T2 | `AA/common/cli_check.rs` (+ tests), handler, bootstrap wiring, lookup seam, `HT/cli_setup_check.rs` | `feat(agent): check a CLI before the first agent exists (0078)` |
| T3 | `HT/setup_wizard.rs`, support helpers | `test(office): prove the creates of the first-run setup (0078)` |
| T4 | `D/modules/setup-wizard/models/**` | `feat(desktop): model the first-run setup steps and texts (0078)` |
| T5 | `D/modules/setup-wizard/services/**`, `state/**`, `index.ts` | `feat(desktop): run the first-run setup without making anything twice (0078)` |
| T6 | `D/modules/setup-wizard/components/**`, `dialog.svelte`, module `index.ts` exports, `app.svelte` | `feat(desktop): show the welcome and the setup wizard (0078)` |
| T7 | `setup-guide-card.svelte`, `settings-view.svelte`, `setup-wizard/index.ts` | `feat(desktop): add the Setup guide card to Settings (0078)` |
| T8 | `E/support/mock-core.ts`, `E/setup-wizard.spec.ts`, `E/setup-guide.spec.ts` | `test(setup): check the first-run setup end to end (0078)` |
| T9 | `E/setup-wizard-layout.spec.ts` | `test(setup): check the wizard at 360 px and 200 percent zoom (0078)` |
| T10 | `done-step.svelte`, `setup-texts.ts`, specs | `feat(desktop): name the CEO guide in the last setup step (0078)` |
| T11 | `specs/changes/active/0078-first-run-setup-wizard/qa-report.md` | `docs(spec): record the hands-on run of the first-run setup (0078)` |
| T12 | `docs/ARCHITECTURE.md`, getting-started docs, `README.md`, `CHANGELOG.md`, `specs/living/**`, `specs/changes/**` | `docs(specs): ship the first-run setup wizard into the living specs (0078)` |

Commits are GPG signed, as every commit of this repository.

## Dependencies

T1 and T2 in parallel; T3 after both. PR A (T1 to T3) merges before T5. T4 has no dependency and may start at once. T5 after T4 and PR A; T6 and T7 after T5 (T6 and T7 may run in parallel; both edit different files); T8 after T6 and T7; T9 after T8; T10 after T8 and 0073's desktop part on `main`; T11 after T8 and T10; T12 last, after 0073 has shipped. External: 0073 (see Dependencies on other changes).

## QA and evidence

- Unit: `cargo test` of the touched crates and `bun test src scripts` green; the new specs `setup_state`, `cli_check`, `setup-state`, `setup-steps`, `show-rule`, `cli-result`, `setup-texts`, `setup-controller` cover the acceptance lists above.
- Host: `HT/cli_setup_check.rs` and `HT/setup_wizard.rs` against a scratch server with test CLIs; never the owner's office database, `.env`, or CLI configuration.
- Static: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/check-boundaries.sh`, `bun run check`, `bun run lint`, prettier on touched files.
- e2e: `bun run e2e` full suite once, and the new specs 3 runs in a row.
- Real surface: T11.
- Rollback: revert PR B (nothing reads the setting any more) or both PRs; the stored `setup_state` entry is ignored by an older build, so no cleanup is needed. An office with a half-done setup shows no wizard on the older build, and the CEO that the wizard made stays.

## Final verification

1. Plan and spec compliance: every row of Traceability has its evidence, or is recorded as not run with a reason (the guide assertion of T3 and the owner's signed-in check of T11 are the two known candidates).
2. Code quality: the diff reread with the clean code lens; no debug output; boundaries rule 1 holds (`scripts/check-boundaries.sh`, `boundaries.spec.ts`).
3. Real-surface QA: T11 evidence present.
4. Scope fidelity: nothing outside Scope In; the sign-in check of a start, the agent form, the theme and icon color storage, and the empty-office actions behave as before (their existing tests pass with no change of their expected values).
5. Commit text: `bash scripts/check-commit-msg.sh --range <base> HEAD` when the script is on the base, else the hand check of Context, Gates.
6. Ship step (T12), after 0073 has shipped.

## Traceability

| Item | Tasks | Evidence |
| --- | --- | --- |
| FR-001 | T4, T6, T8 | `show-rule.spec.ts`; e2e SC-004 |
| FR-002 | T4, T6, T8 | `setup-steps.spec.ts`; e2e step names and count text |
| FR-003 | T2, T4, T6, T8 | `cli_check.tests.rs`; `HT/cli_setup_check.rs`; `cli-result.spec.ts`; e2e SC-002 |
| FR-004 | T3, T5, T6, T8 | `HT/setup_wizard.rs`; `setup-controller.spec.ts`; e2e SC-001, SC-008, SC-011 |
| FR-005 | T3, T5, T6, T8 | `HT/setup_wizard.rs` SC-009; controller spec; e2e |
| FR-006 | T6, T8 | e2e look step; the Settings cards' own tests |
| FR-007 | T5, T6, T10 | e2e done step; guide line test |
| FR-008 | T3, T5, T8 | `HT/setup_wizard.rs`; e2e SC-006 |
| FR-009 | T1, T3, T5, T8 | `setup_state.tests.rs`; host cuts; controller spec; e2e SC-005 and second window |
| FR-010 | T4, T7, T8 | card texts spec; e2e SC-007 |
| 0049/FR-001 (MODIFIED) | T7, T12 | card order in e2e; living spec word diff |
| PB-1 | T6, T8 | e2e: the Office view shows under and after the wizard |
| PB-2 | T6, T8 | existing agent form and empty-office e2e unchanged |
| PB-3 | T2 | `HT/sign_in_check.rs` and 0019 tests unchanged |
| PB-4 | T6, T8 | the Look step embeds the existing cards; storage tests unchanged |
| PB-5 | T3, T5, T8 | no `agent.start` before "Open the Office view" |
| PB-6 | T3 | the CEO is made by the CEO request of 0002; same role, place, and briefing |
| SC-001 | T3, T8, T10, T11 | host sequence; e2e; guide assertion; hands-on |
| SC-002 | T2, T8 | host test CLIs, 4 of 4; e2e texts |
| SC-003 | T2 | host timeout test, 3 of 3 |
| SC-004 | T4, T8 | show-rule table; e2e 1 of 1 and 0 of 4 |
| SC-005 | T3, T5, T8 | host cuts; e2e close, reload, dropped connection |
| SC-006 | T5, T8 | controller spec; e2e skip on 6 screens |
| SC-007 | T7, T8 | e2e 4 of 4 states, 0 agents made |
| SC-008 | T3, T8 | host refusals 4 of 4; e2e texts |
| SC-009 | T3, T8 | host tree; e2e Organization view |
| SC-010 | T9, T11 | layout spec; hand check on Linux |
| SC-011 | T4, T8 | `setup-texts.spec.ts`; e2e setting on and off |
| US1 scenarios 1 to 4 | T6, T8 | e2e |
| US2 scenarios 1 to 4 | T3, T6, T8 | host and e2e |
| US3 scenarios 1 to 3 | T5, T8 | controller spec and e2e |
| US4 scenarios 1, 2 | T7, T8 | e2e |

T9 and T11 have no criterion of their own beyond SC-010: T9 is its automatable part, T11 its hand check and the real-surface gate. T12 is the ship step of the spec contract.

## Risks

- **Create then lost state write** (T5): closed by the adopt-before-create of D4; the host test of T3 cuts the sequence at three points to prove it.
- **The existing e2e specs** (T8): a wizard on every empty office would break them; D13 starts the mock in a done state, and the full suite runs once with it.
- **Two changes edit the same requirement** (T12): 0073, 0092, and 0078 each restate 0049/FR-001. The one that ships last rebases on the living text of that day; the plan does not copy a text now.
- **`mock-core.ts` conflicts** (T8): 0068 desktop, 0090, and 0092 add code there; T8 keeps its code in one block and rebases on the merge order.
- **Real signed-in check** (T11): the wizard's check uses the status commands that need a real, signed-in CLI to give `signed_in`; the host tests use test CLIs, so the real half waits for the owner and is recorded as not run until then.
