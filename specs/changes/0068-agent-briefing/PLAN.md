---
status: draft
spec: specs/changes/0068-agent-briefing/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Agent briefing and the office channel (0068)

## Summary

At each session start, the office gives each agent of a known kind a short briefing: its name, role, team, project, persona, lead, direct members, and how to use the office channel. The briefing reaches the CLI through the first way that the kind takes (start instructions, first prompt, or typed), keeps the CLI's own messaging between sessions out of the way, and follows the tree while the agent runs through one briefing update in its queue. The person writes a persona per agent, reads the briefing that an agent got in its Details tab, and a definition agent sets the personas of its own subtree.

**What you get:**

- A persona attribute on the agent (one column, one value object, one request for the person and the same request on the agent connection under the 0037 rules), recorded with its old and new text.
- A pure briefing builder in the agent domain: the text of FR-001, the cut order of FR-009, the kind and way choice of FR-002, and the messaging switch of FR-003.
- A given-briefing table, a briefing service, and one host bridge that reads the tree, the persona, and the secret values for it.
- The ways wired into the session start (argument, queue head) for a new and a continued session, a new waiting entry kind `briefing_update` with its text built when the typing begins, and a 500 ms watch that keeps at most one update per running agent.
- A wider `agent.whoami` answer (FR-008), a request `agent.briefing.get` and an event `agent.briefing.changed` for the desktop, and three action kinds.
- In the desktop: the Persona field in the new agent form and the Settings tab, and the Briefing section in the Details tab, with Copy.

**Why this approach:** the agent module already owns the agent row, the session start, the CLI adapters, and the definition rules, so the persona, the builder, and the given briefing live there and no new module or boundary rule is needed. The tree facts come through one port that a host bridge fills, as the definition-agent settings do today. A watch that rebuilds the briefing of each running agent and compares it with the given one covers every cause of FR-004 (rename, move, archive, restore, delete, role, persona, lead) without a subscriber per event, and a status change can never trigger it because the status is not in the text.

**What it will not do:** the spec's Out of scope list. No `pi` kind, no persona in templates or in the Organization view, no history of briefings, no wake for an update, no per-agent messaging setting.

**Shape of the work:** 12 tasks in two phases, two PRs in order. **Effort:** XL. T6, T7, and T8 get an independent review of their diff (session start arguments, the queue entry and the watch, the agent connection rules).

**Start gate:** implementation starts only after 0044 (archive and restore) is merged to `main` (spec Context). T1 re-reads its final script and the words "archived" and "restored" in the tree code. A9: T1 records whether 0069 is on `main`; T12 restates 0031/FR-005 on whichever text shipped first.

**Open owner decisions:** none block the plan. The decisions that the plan takes for the owner are listed under Decisions; the three that depart from the spec text are Deviations that T1 writes into the spec before code.

## Goal

Every FR, SC, and PB of `specs/changes/0068-agent-briefing/SPEC.md`, proven by unit, host, and e2e tests, by a hands-on run in a scratch office with stub CLIs, and by the owner's signed-in checks of A1 and SC-002, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `AD/` = `src/modules/agent/domain/src`, `AA/` = `src/modules/agent/application/src`, `AI/` = `src/modules/agent/infrastructure/src`, `AP/` = `src/modules/agent/presentation/src`, `HA/` = `src/modules/hierarchy/application/src`, `AU/` = `src/modules/audit/domain/src`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-14 at base `1d0e428`; `main` at `abf2d3c` adds only #281 and #282 (dialog footer, Aider preset removal), which touch none of these files. 0044 is read from `origin/feat/0044-agent-archive`.

- **CLI kinds:** there is no kind enum. `CliAdapterRegistry::for_program` (`AI/services/cli_adapters/registry.rs:40-50`) matches the stem of the program (`program_stem`, `AD/services/command_line.rs:97`) against `claude`, `codex`, `gemini`, `opencode`; every other program, `agy` included, gets the generic adapter. `agy` exists only as a desktop preset (`D/modules/agent/models/command-preset.ts:21`). PB-7 keeps that: `agy` gets a briefing kind, not an adapter.
- **Session start:** `AA/common/session_launcher.rs:405-440` splits the command into fixed arguments and builds a `SessionPlan`; `LaunchKind` at `:34-54`; `session_command` at `:796-809` picks `new_session` for a new task and a task session (0052) and `continue_session` for a continue. Continue is reached from resume, wake, and a picked session (`AA/commands/resume_agent/resume_agent_handler.rs:84,100,110,124`; a refused continue falls back to a new task at `:176`) and from task sessions (`start_task_session_handler.rs:250,427`). Arguments are assembled in `AI/services/cli_adapters/command_builder.rs:40-52`: fixed arguments, the user's flags, the adapter's own arguments, then the text after `--`. The startup prompt of the office additions is typed after the first output, for a new session only (`command_builder.rs:18,28-29`; `H/bridges/terminal_host.rs:238-246`).
- **Option already passed:** `passes_settings_option` (`session_launcher.rs:772-793`) already checks the fixed arguments and the user's flags for `--settings` and `--settings=`. The same shape serves FR-002 and FR-003.
- **Process start:** never through a shell. `pty_host.rs:41-44` builds an argument vector; on Windows a real batch file goes through `cmd.exe` (`is_batch_interpreter`, `pty_host.rs:85`; `validate_arguments`, `H/bridges/terminal_host.rs:172-190`), and a resolved npm shim starts as itself.
- **Office environment:** `OFFICE_HARNESS_CLI` (the helper program), `OFFICE_HARNESS_SERVER_FILE`, `OFFICE_HARNESS_AGENT_TOKEN` (`H/bridges/terminal_host.rs:73-75,135-142,288-292`), and `OFFICE_HARNESS_HOOK_SECRET` (`H/bridges/status_hook_files.rs:21`). The helper is `office-harnessd agent-call <type> [<json fields>]` and reads the token and the server file (`H/cli/agent_call.rs:13-17`). The `claude` settings file holds no secret (`status_hook_files.rs:385-390`).
- **Temp objective:** typed through the queue after the start (`H/server/agent_requests.rs:584-611`, `queue_objective` at `:605-609`), so an argument (first prompt) always comes before it, and a typed briefing must go to the queue head.
- **Agent channel:** `ALLOWED_REQUESTS` (`H/server/agent_call.rs:36-47`, 10 entries). `agent.whoami` answers `{"agent_id"}` inline at `:147-151`. `agent.update` goes to `answer_definition_request` (`:166-167`, `H/server/agent_definitions.rs`): agent switch `SettingKey::AgentsEditDefinitions` (`AD/value_objects/settings.rs:255,314`) at `agent_definitions.rs:62`, role check `:79`, own subtree `:88-90`, hold and limit `reserve_definition_change` `:108-109`, run as the agent `:116-117`, notification `record_definition_changed` `:157-170`. `redacted()` (`agent_call.rs:199-217`) replaces secret values in every string field of an agent request; the redactor is `SecretRedactor` (`src/modules/secret/application/src/redactor.rs:34,64`) behind the kernel trait `TextRedactor` (`src/kernel/src/text_redactor.rs:9`), refreshed by `refresh_redactor` (`H/server/secret_requests.rs:184-188`). Visible form is `visible_text` (`src/kernel/src/visible_text.rs:28`). README `:464-554` documents the helper and `agent.whoami`.
- **Queue (0012, 0058):** in memory only (`HA/commands/send_directive/directive_queue.rs:380-381`). `Origin` `:40-58` (`Directive`, `Report`, `Objective`, `EndNotice`, `Scheduled`, `TaskDirective`), `WaitingDirective` `:126-138` with `version` and `typing_begun`, `QUEUE_LIMIT = 20` `:11`, `is_editable` `:143-145`, withdraw `:571-584`, edit `:596-621`. `EntryKind` and its wire word in `waiting_list.rs:17-54`. Exhaustive `Origin` matches: `directive_queue.rs:73-100`, `waiting_list.rs:70-82`, `send_directive_handler.rs:783,1138-1144`, `H/bridges/directive_bridges.rs:561-574,657-659`. Delivery: `H/bootstrap/directive_delivery.rs:27-38` (250 ms) to `deliver_next` and `deliver_head` (`send_directive_handler.rs:1005-1061`; `recheck` then `take_head` then `type_claimed`). Readiness `wait_cause` (`H/bridges/directive_bridges.rs:181-217`). The waiting list is pushed every 500 ms (`H/bridges/waiting_list_watch.rs:20-22`).
- **Agent data:** `Agent` (`AD/entities/agent.rs:19-39`), table `agent_agents`, latest script on `main` `0014_task_sessions.sql`, 0044 adds `0015_agent_archive.sql` (`AI/persistence/migrations/mod.rs:21-38`). `write_definition` (`AI/persistence/agent_repository.rs:416-427`) writes only the four definition fields; `DefinitionField` (`AD/entities/definition.rs:18-23`). `AgentStatus` (`AD/enums/agent_status.rs:13-39`; `RUNNING` = starting, working, waiting for input; `Asleep` separate).
- **Events:** `EventHub` (`H/server/event_hub.rs:16-34`) carries encoded frames. A rename emits `agent.definition.changed`, a tree change `hierarchy.changed`, a status `agent.status`. The watch of D9 needs none of them.
- **Action record:** `ActionKind` and `ALL` (33) in `AU/action_kind.rs:9-141`; `PlaceChange` names old and new; mapping in `H/bridges/action_recorder.rs:90`. `Actor` has `User`, `Agent`, `Office`, `Schedule` (`src/kernel/src/actor.rs:12-17`).
- **Desktop:** tabs `D/shell/agent-region/agent-region-model.ts:19-22`; Details `details-tab.svelte:77-108` renders `D/modules/agent/components/agent-details.svelte` then the waiting list; Settings `settings-tab.svelte:34-41` renders `definition-editor.svelte` (save through `office-controller.ts:607-626`); new agent form `agent-form-dialog.svelte:53-148`; multi-line `D/shared/ui/text-field.svelte` (`isMultiline`, `hint`, `errorId`, no counter); `Agent` and `NewAgent` (`D/modules/agent/models/agent.ts:72-152`); `agent-service.ts:35-36,85-86` passes unknown keys through; visible form `D/modules/agent/models/task-text.ts:25-58`; clipboard `writeText` from `@tauri-apps/plugin-clipboard-manager` (`D/modules/terminal/views/terminal-view.svelte:3,241`). e2e mock core `E/support/mock-core.ts` (`agent.create` `:2778`, `agent.update` `:3224`); specs `agent-form.spec.ts`, `agent-definition.spec.ts`, `agent-region.spec.ts`, `waiting-list.spec.ts`. Unit tests `*.spec.ts` with `bun:test`.
- **CLI facts (checked offline on 2026-12-13 and 2026-12-14, `--help` of the installed program, no sign-in):** `claude` 2.1.341 takes `--append-system-prompt <text>` (adds to its own prompt and the project files) and `--disallowedTools <tools...>`; on `--resume` its system-prompt snapshot keeps the text of the first start. `codex` 0.166 takes `-c developer_instructions=<toml value>` and a positional `[PROMPT]`. `gemini` 0.70 takes `-i <prompt>` (prompt, then interactive). `opencode` 2.2.5 takes `--prompt <text>`. `agy` 1.4.8 takes `-i <prompt>`. No documented start option turns off the cross-session messaging of `claude`; `--disallowedTools` with its tool names is the candidate that T2 checks.
- **Living specs:** flat `specs/<capability>/SPEC.md`; 0031/FR-005 lives in `specs/agent-panel/SPEC.md:207`. The hierarchy protocol contract is `specs/changes/archive/0002-agent-hierarchy/contracts/hierarchy-protocol.md:61` (stale); README is the live contract of the helper.
- **Gates:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` on touched crates (Rust 1.100 lints: a message on `assert!(x.is_empty())`, box large futures), touched-crate tests, `scripts/check-boundaries.sh`, `scripts/check-commit-msg.sh`; in `src/apps/desktop`: `bun test src`, `svelte-check`, eslint, prettier, Playwright. Heavy runs one at a time through the floor's lock. QA uses a scratch data folder, a scratch `HOME`, and stub programs; never the owner's office database, `.env`, or CLI configuration.

## Decisions

- **D1 Start.** Rebase on `main` after 0044 is merged. T1 re-reads the final 0044 script and tree code. The one script this plan adds is `0016_agent_persona_briefing.sql`, provisional in number (the next free number after 0044 at the start).
- **D2 Kinds and ways (FR-002, A1).** A new pure function `briefing_kind(program) -> Option<BriefingKind>` in `AD/services/briefing/kind.rs`, on the same `program_stem`: `claude`, `codex`, `gemini`, `opencode`, `agy`; every other program is `None` (way `none`, reason "The program is not a CLI that the office knows"). Each kind lists its ways in the order of FR-002 with the option it uses:

  | Kind       | Start instructions                        | First prompt                  | Typed | Messaging switch (FR-003)                  |
  | ---------- | ----------------------------------------- | ----------------------------- | ----- | ------------------------------------------ |
  | `claude`   | `--append-system-prompt <briefing>`       | not used (start instructions) | yes   | `--disallowedTools <names>` if T2 confirms |
  | `codex`    | `-c developer_instructions=<toml string>` | positional `<briefing>`       | yes   | none unless T2 finds one                   |
  | `gemini`   | none (a system file replaces, not adds)   | `-i <briefing>`               | yes   | none unless T2 finds one                   |
  | `opencode` | none                                      | `--prompt <briefing>`         | yes   | none unless T2 finds one                   |
  | `agy`      | none                                      | `-i <briefing>`               | yes   | none unless T2 finds one                   |

  The `codex` value is written as a TOML basic string (quote, backslash, and line feed escaped), so no briefing text can parse as another TOML value. A way is skipped, with its reason kept, when the user's fixed arguments or flags already pass its option (any of `--append-system-prompt`, `--append-system-prompt-file`, `--system-prompt`, `--system-prompt-file` for `claude`; a `-c` or `--config` whose key is `developer_instructions`, or any positional prompt, for `codex`; `-i`, `--prompt-interactive`, `-p`, `--prompt` for `gemini` and `agy`; `--prompt` for `opencode`), or when the launch goes through the Windows batch route (D4). The option check generalizes `passes_settings_option` into one `passes_option(arguments, names)` that both use.

- **D3 Continued sessions (FR-002 last clause).** At a continued session the way `start instructions` adds no argument, because `claude` keeps the first system-prompt text on resume (Context) and no kind is known to refresh it. When the given briefing differs from the current one, the start puts one briefing update into the queue (D8), which types the new text when the agent first waits for input. For `first prompt` and `typed`, the start passes or queues the briefing only when the given briefing differs from the current one. This is Deviation 1.
- **D4 Windows batch route.** When the launch resolves to a real batch file (`is_batch_interpreter`), the office passes no briefing argument, because a multi-line argument cannot pass `cmd.exe` unchanged and FR-002 forbids a shell; the way is `typed`, reason "The CLI starts through a batch file on this machine". A resolved npm shim starts as itself and keeps the argument ways. This is Deviation 2.
- **D5 Briefing text (FR-001, FR-009).** Built in `AD/services/briefing/text.rs` from a plain `BriefingFacts` struct (names, roles, team, project, persona, lead, direct members in tree order, `may_direct`, helper variable names, the kind's messaging line). Fixed English text, lines in this order:
  1. `You are <name>, <role> in this office. Team: <team or "no team">. Project: <project>.` Roles: `CEO`, `team lead`, `member`, `temp`, `no role`.
  2. When a persona exists: `Your persona:` then the persona lines.
  3. `Your lead is <name> (<role>). Your reports go to it.` or `Your lead is the person. Your reports go to the person.`
  4. `Your direct members (<n>): <name> (<role>, id <id>); ...` with at most 20, then `and <k> more.`; or `You have no members and cannot send directives.`
  5. `Use only the office channel to reach other agents of this office. Do not use the CLI's own messaging between sessions.` (both sentences in every briefing; this is the rule FR-003 needs where no switch exists, and FR-009 never cuts it).
  6. `Office channel: run "$OFFICE_HARNESS_CLI" agent-call <request> [<json fields>]. It reads OFFICE_HARNESS_AGENT_TOKEN and OFFICE_HARNESS_SERVER_FILE.`
  7. Four request lines, each `- <request>: <what>. Example: <command>`: `agent.whoami` (who you are and who you can reach), `agent.subtree` (the state of your subtree), `directive.send` (a directive to a descendant, with `{"target_agent_id":"<id>","text":"<text>"}`), `report.send` (a report to your lead, or with `"for_person":true` to the person, with `{"kind":"done","text":"<text>"}`).
     Member ids are added so that a lead can send a directive without a second request (decided for the owner). Each name and each persona line goes through `visible_text`; the persona keeps its line feeds. Every stored secret value in a part is replaced through `TextRedactor` before the visible form and before the length check. FR-009 is a pure function `fit(parts) -> (text, cut_parts)` that removes member names from the end (each counted in "and <k> more"), then the request examples, then persona characters from the end (by `char`, never inside a `[secret NAME]` placeholder: a cut that would split one removes the whole placeholder), and appends `This briefing was shortened (<cut parts>). Ask the office who you are for the rest.` The length unit is Unicode scalar values (`chars().count()`), as every other text limit of the server.
- **D6 Persona (FR-006, FR-007, PB-6).** `Persona` value object in `AD/value_objects/persona.rs`: CRLF becomes LF; a lone CR, any other C0, DEL, or C1 is refused with the rule "A persona holds line breaks and no other control character"; more than 2,000 characters after that is refused with "A persona has at most 2,000 characters"; a text that is blank after trimming is no persona. Column `agent_agents.persona TEXT NULL`. Not a `DefinitionField`: no status lock, no `definition_version` bump. One request `agent.persona.set {agent_id, persona}` (null or blank clears), and an optional `persona` field on `agent.create`. On the agent connection both pass the 0037 gate of `answer_definition_request` (switch, role, own subtree, hold and limit, run as the agent, notification with no persona text) and the existing `redacted()` replaces secret values before the store (FR-007). An agent on itself is refused by the own-subtree check (US6 scenario 3). The person's text is stored as typed (A4).
- **D7 Given briefing (FR-005).** Table `agent_given_briefings(agent_id TEXT PRIMARY KEY REFERENCES agent_agents(id) ON DELETE CASCADE, text TEXT NOT NULL, given_at INTEGER NOT NULL, way TEXT NOT NULL CHECK (way IN ('start_instructions','first_prompt','typed','none')), source TEXT NOT NULL CHECK (source IN ('session_start','briefing_update')), reason TEXT, cut_parts TEXT)` in the script of D1. For `none`, the row keeps the way and reason with an empty text, so the section can say why. A row is written when the briefing reaches the agent: at a successful spawn for an argument way, when the writer confirms the paste for `typed` and for an update. A failed build writes no row and the section shows "The briefing could not be given" with the reason, kept in memory until the next try.
- **D8 Briefing update entry (FR-004, PB-2).** `Origin::BriefingUpdate` and `EntryKind::BriefingUpdate` (wire word `briefing_update`), sender "the office", not editable, withdrawable (recorded in the agent's own action record as 0058 does). A port `BriefingTexts` (`HA/common/ports/directive_ports.rs`) gives `current(agent) -> Option<String>` and `given(agent)`. In `deliver_head`, for this origin only, the text is rebuilt under the queue lock, the entry's text and version are replaced in the same step as `replace_text_by_person` does, and an entry whose text equals the given briefing is dropped without typing. A typed briefing at a start (D2 `typed`) is the same origin pushed to the head of the queue, so it comes before a temp's objective, which is queued after the start; when the queue already holds 20 entries it waits for room under 0012 as any entry does (PB-2). "At most one waits" is a check in the push: an existing waiting (not typing) briefing update stays.
- **D9 Watch (FR-004).** `H/bridges/briefing_watch.rs`, a task on the 500 ms pass of `waiting_list_watch`: for each agent whose status is in `RUNNING`, not asleep, with a given briefing whose way is not `none`, build the current briefing; when it differs from the given one and no briefing update waits, push one. When an agent's state for the section changes (given replaced, or differs flips), publish `agent.briefing.changed {agent_id}`. The 2-second bound of FR-004 holds with one pass of 500 ms plus the build.
- **D10 Facts bridge.** `H/bridges/briefing_facts.rs` implements the agent-application port `BriefingFactsSource` from the hierarchy queries (role, team, lead, direct members not archived, in tree order) and the agent store (names, persona, project, temp), as `definition_agent_settings_source.rs` does. One read per build; the watch builds only for running agents.
- **D11 Who am I (FR-008, A6).** `agent.whoami` answers `{agent_id, name, role, team, project, persona, lead: {agent_id, name, role} | "person", members: [{agent_id, name, role, status}], may_direct, briefing}` with all members, built from the same facts as the briefing plus member statuses. It takes no target. The old id-only answer goes; the id stays. README and a contract file beside this plan record it.
- **D12 Messaging switch (FR-003).** The switch is added to every office session of a kind that has one, at a new and at a continued session, after the user's flags, with no setting. When the user already passes `--disallowedTools`, the office passes its own flag beside it if T2 shows that `claude` merges repeated flags; otherwise it adds its names to the user's list. Nothing changes outside office sessions, because only the launcher adds it.
- **D13 Action kinds.** `BriefingGiven` (detail: way, and the reason for a later way or `none`), `BriefingUpdateGiven`, `PersonaChange` (detail: old and new persona in visible form). Actor: `Office` for the first two, `User` or `Agent` for the third. `ALL` grows by three.
- **D14 Desktop.** `PersonaField` component (`D/modules/agent/components/persona-field.svelte`) with a multi-line `TextField`, a count "n of 2,000" in the hint, an `aria-live="polite"` count that speaks once the text passes 1,900, and a visible-form line under the field when the text holds a bidi format character (`visibleText` of `task-text.ts`). Used in `agent-form-dialog.svelte` and in a separate Persona block of `settings-tab.svelte` with its own Save, so the definition editor and its locks stay as they are (PB-6). `BriefingSection` (`D/modules/agent/components/briefing-section.svelte`) after `agent-details.svelte` and the waiting list in the Details tab: heading, one line with the way and the time read before the text, the text in a read-only `pre` in visible form, a Copy button through `writeText`, and the states of the spec's User experience. Data from `agent.briefing.get`, refreshed on `agent.briefing.changed` and on Retry.

### Decisions taken for the owner (the owner may overturn any)

- Member ids appear in the briefing beside names (D5).
- On Windows, a CLI that starts through a real batch file gets the way `typed` (D4, Deviation 2).
- A continued session gets a changed briefing as a briefing update, not as start instructions (D3, Deviation 1).
- The count of characters is Unicode scalar values, and CRLF counts as one line break (D5, D6).
- The `claude` messaging switch is `--disallowedTools` with the tool names that T2 confirms. If T2 finds that no start option removes the messaging, the office falls back to the briefing rule alone (FR-003 second clause) and records Deviation 3; it does not write a permission into the office settings file without raising MODIFIED 0024/FR-002 first (A2).

## Scope

In: the agent module (domain, application, infrastructure, presentation), the hierarchy queue and waiting list, the host bridges and agent connection, the audit kinds, the desktop agent module and agent region, e2e, README, the living specs. Out: the spec's Out of scope list; the terminal module; templates; the Organization view; the `claude` settings file of 0024.

## Phases

### Phase 1 Server (T1 to T9), PR A

The persona, the builder, the given briefing, the ways at start, the update entry and watch, the agent connection, and the host scenarios. Ships with the desktop untouched except a type for the new waiting kind.

### Phase 2 Desktop and ship (T10 to T12), PR B

The Persona field, the Briefing section, e2e and accessibility, docs, living specs, and the owner's signed-in checks.

## Tasks

### T1 Baseline, start re-read, and spec Deviations (D1)

Files: `specs/changes/0068-agent-briefing/SPEC.md` (front matter `supersedes: 0031/FR-005`, a new Deviations section), this plan if the re-read changes a path.
Steps: confirm 0044 is on `main` and rebase; record the next free agent script number and rename D1's script if needed; record whether 0069 is on `main` (A9); run the gates on a clean `main` and record them green; record the length of `ActionKind::ALL`; check that an older build opens a database that holds the new script (rollback note) by running the previous release binary against a scratch folder migrated by the new one.
Deviation lines that T1 writes into the spec before code:

- "Deviation 1 (FR-002): at a continued session, the way `start instructions` adds no new text, because the CLI keeps the instructions of the first start of the session. When the briefing changed, the office puts one briefing update into the queue at the continued start instead. Accepted with the approval of the plan."
- "Deviation 2 (FR-002): on Windows, when a CLI starts through a batch file, the office uses the way `typed`, because a multi-line argument cannot pass the command interpreter unchanged and FR-002 forbids a shell. The briefing section names this reason. Accepted with the approval of the plan."
- "Deviation 3 (FR-003), only if T2 finds that no start option turns off the CLI's own messaging of `claude`: the briefing says not to use it, and nothing turns it off. Recorded by T2, accepted by the owner before PR A merges."

Depends on: start gate.
Done when: the gates are green on the rebased base and the spec holds Deviations 1 and 2.

### T2 CLI check (A1, D2, D12)

Files: `specs/changes/0068-agent-briefing/research.md` (new: program, version, option, observed result, date for each row of D2, and the messaging row of each kind).
Steps: in a scratch `HOME` and scratch project, with `--help` and a dry start where the program allows one, confirm each option of D2 and whether each of `codex`, `gemini`, `opencode`, `agy` has messaging between its sessions; for `claude`, find the names of its cross-session messaging tools in 2.1.341 and confirm that `--disallowedTools <names>` removes them in an interactive session, and whether two `--disallowedTools` flags merge. A check that needs a signed-in program is written as an owner step in T12 with the exact command, never run with the owner's configuration by the implementer. If no option removes the `claude` messaging, record Deviation 3 in the spec and tell the owner before T6.
Depends on: T1.
Done when: `research.md` has a row with a result or an owner step for every cell of the D2 table.

### T3 Persona: value, storage, request, record (D6, D13, FR-006, SC-005)

Files: `AD/value_objects/persona.rs` (+ `persona.tests.rs`), `AD/entities/agent.rs` (`persona: Option<Persona>`), `AI/persistence/migrations/0016_agent_persona_briefing.sql` (persona column and the D7 table), `migrations/mod.rs`, `agent_repository.rs` (read, insert, `write_persona`), `AA/common/interfaces/agent_store.rs`, `AI/persistence/port_adapters.rs`, `AA/commands/set_persona/` (new handler), `AA/commands/create_agent` (optional persona), `AP/handlers/agent_handlers.rs` (`agent.persona.set`, `agent.create` field, `agent.definition.changed` also on a persona change), `AU/action_kind.rs` (three kinds), `H/bridges/action_recorder.rs`, `HT/migrations.rs`.
Tests: 2,000 kept; 2,001, a C0, DEL, a C1, and a lone CR refused with the rule named and the old persona unchanged (SC-005, 5 of 5); CRLF kept as LF; blank clears; a change in each status is kept; the record holds old and new.
Depends on: T1.
Done when: `cargo test -p agent-domain -p agent-application -p agent-infrastructure -p agent-presentation` and `cargo test -p office-harnessd --test migrations` pass.

### T4 Briefing builder (D2, D5, FR-001, FR-009, SC-009, A7)

Files: `AD/services/briefing/mod.rs`, `kind.rs`, `text.rs`, `fit.rs` (+ `.tests.rs` each), `AD/services/command_line.rs` (`passes_option`), `AA/common/session_launcher.rs` (`passes_settings_option` calls `passes_option`).
Tests: the five kinds and a script; each option of D2 already passed moves to the next way with its reason; the batch route gives `typed`; each role, no persona, no lead, no members, 50 members ("and 30 more"); a secret value in the persona and in a name shows as `[secret NAME]`; no credential or hook secret can enter (the facts struct has no field for them); the four stops of FR-009 and one briefing under the limit (SC-009, 5 of 5); a cut never splits a placeholder; every never-cut part at the longest names fits in 8,192 (A7).
Depends on: T1.
Done when: `cargo test -p agent-domain` passes with the SC-009 table.

### T5 Briefing service, given store, facts bridge (D7, D10)

Files: `AA/common/interfaces/briefing.rs` (ports `BriefingFactsSource`, `GivenBriefingStore`), `AA/services/briefing_service.rs` (`current`, `given`, `record_given`, `view` for the desktop), `AI/persistence/given_briefing_repository.rs`, `H/bridges/briefing_facts.rs`, `H/bootstrap/services.rs`.
Tests: a given briefing survives a server restart (host test); the view gives each state of the section (never briefed, briefed, changed with "with the next briefing update" or "at its next start", none with reason, shortened with cut parts, could not be given); the facts skip archived members and keep tree order.
Depends on: T3, T4.
Done when: unit tests and `cargo test -p office-harnessd --test briefing_view` pass.

### T6 Ways at session start and the messaging switch (D2, D3, D4, D12, FR-002, FR-003)

Files: `AA/common/session_launcher.rs` (`SessionPlan` gains the briefing way and arguments), `AI/services/cli_adapters/command_builder.rs` (briefing and switch arguments after the user's flags and before `--`), `AA/commands/resume_agent/resume_agent_handler.rs` and `start_task_session_handler.rs` (continue rules), `H/bridges/terminal_host.rs` (record given and `BriefingGiven` after a successful spawn; batch route check), `H/server/agent_requests.rs` (typed briefing at the queue head before `queue_objective`).
Tests: argument vectors for each kind at a new and a continued session; the briefing is one argument, never split; a continued session with an equal briefing adds nothing; a changed one queues one update; the switch is present in every `claude` office session and absent from the user's own (the launcher is the only adder); a temp's objective follows the briefing; a build failure starts the session without a briefing and the view says so.
Depends on: T2, T5.
Done when: unit tests pass and `cargo test -p office-harnessd --test agent_briefing_start` with stub programs named after each kind (each writes its argument vector and its typed input to a file in the scratch folder) shows 10 of 10 known-kind starts in the right way and 2 of 2 script starts with `none` (SC-001 first half). Independent review of the diff.

### T7 Briefing update entry and watch (D8, D9, FR-004, PB-2)

Files: `HA/commands/send_directive/directive_queue.rs`, `waiting_list.rs`, `send_directive_handler.rs`, `HA/common/ports/directive_ports.rs` (`BriefingTexts`), `H/bridges/directive_bridges.rs` (labels, port impl), `H/bridges/briefing_watch.rs`, `H/bootstrap/directive_delivery.rs`, `D/modules/waiting/models/waiting-entry.ts` (the new kind word and label, so the list shows it in PR A).
Tests: each of 7 changes gives one update within 2 s (SC-003 first part, host test with a stub that waits for input); 5 changes in 10 s while working give one typed update holding all five; 10 status changes give 0; a stopped, asleep, or `none` agent gets 0; an update whose text equals the given briefing is dropped untyped; a change while an update types queues one after it; a withdraw is recorded and the next change queues a new one; the cap of 20 holds the update until room; the update is not editable.
Depends on: T5.
Done when: `cargo test -p hierarchy-application` and `cargo test -p office-harnessd --test briefing_update` pass. Independent review of the diff.

### T8 Agent connection: who am I and persona (D6, D11, FR-007, FR-008, SC-006, SC-007)

Files: `H/server/agent_call.rs` (`ALLOWED_REQUESTS` gains `agent.persona.set`, `agent.whoami` answer), `H/server/agent_definitions.rs` (persona through the 0037 gate), `H/bridges/briefing_facts.rs` (member statuses), `README.md` (`agent.whoami` answer, `agent.persona.set`), `specs/changes/0068-agent-briefing/contracts/agent-channel.md` (new: both requests, fields, refusals).
Tests: SC-006 (5 kept with the agent as actor, 5 refused and recorded: outside subtree, switch off, on itself, and two more), a secret value in an agent's persona is stored as `[secret NAME]`, one notification with no persona text; SC-007 for a CEO, a team lead, a member, a temp, and an agent without a role, and 0 agents outside lead, self, and subtree.
Depends on: T3, T5.
Done when: `cargo test -p office-harnessd --test agent_definitions --test agent_whoami` pass. Independent review of the diff.

### T9 Desktop request, event, and host scenarios (phase 1 close)

Files: `AP/handlers/agent_handlers.rs` (`agent.briefing.get`), `AP/mappings/events.rs` (`agent.briefing.changed`), `HT/agent_briefing_secrets.rs`.
Tests: SC-001 second half (a search of the 12 stub sessions' argument vectors, typed input, given briefings, and section answers for the call credential, the hook secret, and 3 stored secret values finds 0); SC-004 with stubs (10 of 10 equal text, right way, time within 2 s).
Depends on: T6, T7, T8.
Done when: all Phase 1 gates pass on the touched crates and `scripts/check-boundaries.sh` is green; PR A is ready.

### T10 Desktop models, service, controller (D14)

Files: `D/modules/agent/models/agent.ts` (`persona`, `NewAgent.persona`), `D/modules/agent/models/persona.ts` (+ `.spec.ts`: the same rules as D6, count, near-limit), `D/modules/agent/models/briefing.ts` (+ `.spec.ts`: view states to text), `D/modules/agent/services/agent-service.ts` (`setPersona`, `briefing`), `D/modules/agent/state/office-controller.ts` (`savePersona`, briefing load and event).
Depends on: PR A merged.
Done when: `bun test src`, `svelte-check`, eslint, prettier pass.

### T11 Desktop components, e2e, accessibility (D14, FR-005, FR-006, SC-008)

Files: `persona-field.svelte`, `briefing-section.svelte`, `agent-form-dialog.svelte`, `settings-tab.svelte`, `details-tab.svelte`, `E/support/mock-core.ts` (persona, `agent.persona.set`, `agent.briefing.get`, the event), `E/agent-briefing.spec.ts`, `E/agent-form.spec.ts`.
Tests: every state of the spec's User experience; refused persona keeps the field text and names the rule; keyboard only: write a persona, edit it, read and copy 3 briefings with 0 pointer actions; the way and time sit before the text in the accessibility tree for 3 of 3 sections; a bidi character shows a visible sign in the field and the section.
Depends on: T10.
Done when: the new and touched Playwright specs pass with the rest of `bun run e2e`.

### T12 Docs, living specs, owner checks, ship

Files: `specs/agent-briefing/SPEC.md` (new living capability), `specs/agent-panel/SPEC.md` (0031/FR-005 restated: on the 0069 text if 0069 shipped first, with "(modified by 0068 and 0069)", per A9), `specs/changes/0068-agent-briefing/qa-report.md`, README.
Steps: hands-on run in a scratch office with stub programs (each US scenario once); owner steps with the signed-in programs, scratch project, written as exact commands: A1 rows that T2 left to the owner, SC-002 (10 runs of the owner test: 10 of 10 hellos as directives, 0 through the CLI's messaging), SC-001 and SC-004 on the real programs. Results go into `qa-report.md`; a failing owner step blocks the ship.
Depends on: T11.
Done when: Final verification passes and the Traceability table has evidence in every row.

## Dependencies

T1 then T2, T3, T4 (T3 and T4 in parallel); T5 after T3 and T4; T6 after T2 and T5; T7 after T5; T8 after T3 and T5; T9 after T6, T7, T8. PR A merges before T10. T10, T11, T12 in order. External: 0044 on `main` (start gate); 0069 only changes how T12 words 0031/FR-005.

## QA and evidence

- Scratch data folder, scratch `HOME`, stub programs named `claude`, `codex`, `gemini`, `opencode`, `agy`, and a script, each writing its argument vector and typed input to a file. Never the owner's office database, `.env`, or CLI configuration.
- Each SC gets a host test or e2e test (Traceability), plus the owner steps of T12 for SC-002 and the real-program halves of SC-001 and SC-004.
- Screenshots of each Briefing section state and of the Persona field near the limit in `qa-report.md`.

## Final verification

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` on every touched crate (`agent-*`, `hierarchy-application`, `audit-domain`, `office-harnessd`), `scripts/check-boundaries.sh`, `scripts/check-commit-msg.sh` on each commit (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- CI green on Linux, macOS, and Windows for both PRs.
- The Traceability table has evidence in every row; the owner steps of T12 are recorded.
- An independent review of the T6, T7, and T8 diffs before PR A.

## Rollback

Each PR reverts on its own; PR B first. Script 0016 adds one nullable column and one table that an older build does not read; T1 records whether an older build opens such a database. If it refuses, the rollback restores the data folder from a copy made before the upgrade (0061 backup when shipped). The messaging switch and the briefing arguments go with the revert of PR A; nothing is written outside office sessions, so nothing remains in a CLI's files.

## Traceability

| Item        | Tasks        | Evidence                                                     |
| ----------- | ------------ | ------------------------------------------------------------ |
| FR-001      | T4, T5       | builder tests (roles, members, secrets, visible form)        |
| FR-002      | T4, T6       | `agent_briefing_start`, way tests                            |
| FR-003      | T2, T6       | `research.md`, switch tests, owner SC-002                    |
| FR-004      | T7           | `briefing_update`                                            |
| FR-005      | T5, T9, T11  | `briefing_view`, e2e `agent-briefing.spec.ts`                |
| FR-006      | T3, T10, T11 | persona tests, e2e                                           |
| FR-007      | T8           | `agent_definitions`                                          |
| FR-008      | T8           | `agent_whoami`                                               |
| FR-009      | T4           | SC-009 table                                                 |
| 0031/FR-005 | T11, T12     | e2e, `specs/agent-panel/SPEC.md`                             |
| SC-001      | T6, T9, T12  | stub host tests, owner step                                  |
| SC-002      | T12          | owner step, 10 runs                                          |
| SC-003      | T7           | `briefing_update`                                            |
| SC-004      | T9, T12      | stub host test, owner step                                   |
| SC-005      | T3           | persona tests                                                |
| SC-006      | T8           | `agent_definitions`                                          |
| SC-007      | T8           | `agent_whoami`                                               |
| SC-008      | T11          | e2e keyboard and accessibility tree                          |
| SC-009      | T4           | builder fit tests                                            |
| PB-1        | T6           | no write outside the session (stub run, file list of `HOME`) |
| PB-2        | T7           | cap, withdraw, no edit, no wake tests                        |
| PB-3        | T8           | refusals unchanged                                           |
| PB-4        | T7           | update is queue text; no event on the agent connection       |
| PB-5        | T6           | settings file text unchanged (existing test)                 |
| PB-6        | T3, T11      | definition editor unchanged, persona separate                |
| PB-7        | T6           | `agy` keeps the generic adapter                              |

## Deviations

Deviations 1 and 2 (T1), and Deviation 3 only if T2 records it. The run adds any other here and in the spec.

## Risks

- **`claude` messaging:** no documented switch; if `--disallowedTools` does not remove it, FR-003 falls back to the briefing rule (Deviation 3) and SC-002 depends on the model following it. T2 finds out before T6.
- **Real CLI behavior:** the ways of `codex`, `gemini`, `opencode`, and `agy` are confirmed offline only; a program that ignores its first prompt on a continued session shows in the owner step of T12. The fallback is the next way, a one-line change in the D2 table.
- **Turn cost (A3):** `first prompt` and `typed` cost one model turn per new session and per changed briefing; the section shows the way.
- **Process list (A8):** an argument briefing shows in the local process list; it holds no secret (T9 search).
- **Watch load:** one build per running agent every 500 ms; at a large office this is the first place to add an event trigger.
