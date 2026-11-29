---
status: draft
spec: specs/changes/0029-card-editing/SPEC.md
also_spec: specs/changes/0030-board-agent-access/SPEC.md
commits: per-task
---

# Plan: Card editing and board agent access (0029 and 0030)

## Summary

The board of 0027 and 0028 gets two card fields (a project and one assignee agent), a `changer` that says who made the last change, an edit request, and a delete request. Two senders use them: a window (the person) and an agent whose role is CEO or team lead. A member agent, or an agent with no role, is refused with the reason and the refusal is recorded.

The server gets `board.update` and `board.delete`; `board.create` takes a project and an assignee; `board.card_changed` carries the project, the assignee, and the changer; a new event `board.card_deleted` carries the id, the title, and the changer. A change sends only the fields that the person changed (a patch), so a project or an assignee that went away while a form was open never blocks a save of other fields (0029/FR-002). When an agent is deleted (also a temp that ends) or a project is deleted, one host hook asks the board to clear the links that no longer exist; the clear keeps every other field, the place, and the version, and sets the changer to the office.

The agent connection gets a board branch in `agent_call.rs`: role check, hold check, a new rate limit `limit_board_changes_per_agent` (20 per rolling 60 seconds, one per kept change, reads count none), the same handlers as a window, an action record entry for every delete, and a refusal record for every refusal. The desktop app shows project, assignee, and changer as text; has an edit form, a confirmation for delete, a project choice shared with the panel, and the announcements of both specs. The desktop core stops dropping `error.fields`, so a Conflict carries the stored card (and so the changer) and a cap refusal carries the cap to the window.

**What you get:**
- Table columns `project_id`, `assignee_id`, `changed_by`, `changed_by_name` (script `0002_board_links.sql`), requests `board.update` and `board.delete`, the event `board.card_deleted`, the settings key `limit_board_changes_per_agent`, the action kind `board_card_delete`.
- A board path in the agent connection with a role check, a hold check, a rate limit, and a record of every refusal.
- Edit form, delete confirmation, project choice, changer text, and the announcements, all on the plain template.
- Tests: Rust unit, persistence, host integration (two window connections, agent connections, restart, upgrade of a 0027 database), webview unit, Playwright e2e on the mock core, and a real run on Linux.

**Why this approach:**
- A patch with the version rule keeps one conflict rule for windows and agents (0030/A11) and makes "the person did not change that field" a plain fact of the request.
- The board never imports the agent or project modules. The host answers "does this agent or project exist" and "which ones are gone" through one port, as the schedule bridge does today.
- The office's clear raises no version (0030 Terms), so a stale view cannot make a later change fail only because a link went away.

**What it will not do:** Undo, order inside a column, a history of changes, board access for a member, a record of agent edits and moves (only deletes are recorded), a tree rule for the board.

**Decisions made for the owner:** see Owner decisions: one umbrella branch released together (recommended), and an agent `board.list` without notes.

**Main risk:** the changes cross four layers (board server, agent connection and limits, desktop core, desktop view) and edit four living requirements of other capabilities (0002, 0007, 0001). The traceability table and the host tests of phase 2 are the guard.

**Shape of the work:** 15 tasks in 3 phases, each a PR into one umbrella branch (see Delivery). **Effort:** Large.

## Goal

Ship specs 0029 and 0030: a person edits a card, gives it a project and an assignee, deletes it after a confirmation, and filters the board by the shared project choice; a CEO or team lead agent reads and changes the board under the same rules, every card shows who changed it last, and the person learns of an agent's delete; every refusal (role, hold, limit, stale version) is said to the sender and recorded.

## Context

Abbreviations: `M/` = `src/modules`, `H/` = `src/apps/office-harnessd/src`, `D/` = `src/apps/desktop/src`, `C/` = `src/apps/desktop/src-tauri/src`. Read on `feat/0027-board` at 6888348 on 2026-11-29. The board code is the one of the open umbrella PR; this plan is written against it and its first phase branch starts from the umbrella when `feat/0027-board` is still not in `main`.

- **Board server today.** Crates `M/board/{domain,application,infrastructure,presentation}`. Port `BoardStore` (`application/src/common/interfaces/board_store.rs`: `list`, `get`, `find_by_key`, `insert`, `update_status`, `count`; no text update, no delete, no links). Handlers `ListBoard`, `GetCard`, `CreateCard`, `MoveCard` (`application/src/services/`), all changes under one `BoardLock` (`board_lock.rs`). The move checks `card.version > expected_version` (`move_card.rs:59`). Requests and the known fields are in `presentation/src/contracts/board_requests.rs`; routing in `handlers/board_handlers.rs:82-92`; the card JSON without the note in `mappings/board_json.rs` (`card_summary_json`); errors in `handlers/handler_error.rs:43-71` (`Invalid` with `[{field, rule, message}]`, `CapReached` with `[{cap}]`, `Conflict` with `fields = {current}`).
- **Schema and migrations.** `0001_board.sql` and `SCRIPTS` in `infrastructure/src/persistence/migrations/mod.rs:9` (shipped scripts never change); ledger `board_schema_version`; registered in `H/bootstrap/services.rs:109`; runner `H/bootstrap/migrations.rs:21`.
- **Host.** `H/server/board_requests.rs` (`BoardGateway`: `accepts` by prefix, `run` checks unknown fields, publishes events, reports a disk failure); `H/bootstrap/board_services.rs` builds the handlers and hands the one `BoardLock`; the gateway field is in `server_state.rs:86`; the router arm is `connection.rs:318-325`. The doc comment `board_requests.rs:15-16` says the agent gateway refuses the whole prefix; the code takes the generic `NotAllowed` branch.
- **Agent connection.** `H/server/agent_call.rs`: `answer_request` (`:105`) redacts every string, then allows 10 request types (`ALLOWED_REQUESTS`, `:31-42`) and refuses the rest with `Refusal` (`:71-80`); `schedule.` has its own refusal; every refusal goes to `journal_refusal` (`:184`) and the answer is `ErrorCode::Refused` with the reason. The role is a tree fact: `Role {Ceo, Lead, Member}` (`M/hierarchy/domain/src/value_objects/role.rs:11`), read from the tree rows (`agent_call.rs:913`). `guard_office_request` (`:706`) calls `HoldService::guard` (`M/hierarchy/application/src/commands/hold/hold_service.rs:216`): holds first (`hold_refusal`, `M/hierarchy/domain/src/services/hold.rs:58`, which takes an optional target), then the rate window (`RateWindows::try_take`, `rate_windows.rs:92`), and a third limit refusal in a window holds the agent. An action takes the caller from the grant, never from the frame; `smuggled_field` refuses `actor` and `caller`. The actor of an action is set by `ActorScope::enter` (`M/agent/application/src/common/actor_scope.rs`).
- **Limits and settings.** `LimitKind`, `RateLimits`, `DEFAULT_SECRET_READ_LIMIT` in `M/hierarchy/domain/src/services/rate_limits.rs`; `AgentAction` in `rate_windows.rs:14`; the source `H/bridges/rate_limit_source.rs:30`; settings keys, defaults, and the parse in `M/agent/domain/src/value_objects/settings.rs` (`ALL: [Self; 17]` at `:173`, `DEFAULT_LIMIT_SECRET_READS_PER_AGENT = 20` at `:18`); the settings UI list in `D/modules/hold/models/limits.ts:16-47` (`LIMIT_MIN` 1, `LIMIT_MAX` 1000).
- **Action record.** `ActionKind` (22 variants, `ALL`, wire names) in `M/audit/domain/src/action_kind.rs`; `ActionRecord {actor, target_agent_id, action, result, detail, actor_label, at}`; the port `ActionLog` lists by target agent (`M/audit/application/.../action_log.rs`); the redacting wrapper `H/bridges/redacting_stores.rs:83`; the journal that the agent path already uses is `state.directive_journal` (`H/bridges/directive_bridges.rs:324`), wrapped in `recorded_and_published`; desktop labels in `D/modules/audit/models/action-entry.ts:37`. Agent details read `agent.actions {agent_id}`.
- **Deletes.** `agent.delete` (person, subtree, and a temp that ends, which the ender runs as the office through the same gateway, `H/bridges/temp_ender.rs:284`) all pass `H/server/agent_requests.rs:295-311`, where holds, Needs you items, schedules, and secrets already prune what a deleted agent leaves behind. `project.delete` is `M/agent/presentation/.../agent_handlers.rs:200` and answers a `project.changed` event with cause `deleted`; it is refused while agents use the project. There is no hook for a project delete and no board hook.
- **Boundaries.** `scripts/check-boundaries.sh`: no module depends on another module crate; domain and application use no framework crate; no module depends on an app. The link between the board and the agent or project modules goes through the host, as `H/bridges/schedule_bridge.rs` does.
- **Desktop board.** `D/modules/board/` (`models/board.ts`, `services/board-service.ts` with the 1.5 s race, `state/board-controller.ts`, `views/board-view.svelte`, `components/{board-card,board-column,card-form,card-details,board-announcer}.svelte`, `models/card-focus.ts`). The controller keeps a card unless a stored one has a higher version (`keep`, `board-controller.ts:164`), so an event with an equal version replaces the card. It announces through one count-gated live region.
- **Project choice.** `panel-store.svelte.ts:87,152` (`projectChoice`, `setProjectChoice`; `null` is All projects); filtering `D/modules/panel/models/panel.ts:13-43` (`visibleAgents`, `effectiveChoice`, which falls back to All when the project is gone); the switcher `D/modules/panel/components/project-switcher.svelte` (sentinel `""` for All). The scene passes the choice in `app.svelte:264-268`; the board gets none. The last view is written by `D/modules/office-scene/state/last-view.ts` from `app.svelte:64-79`, which returns early when the open view is the board (0027/PB-7), so a pick made in the board would not be kept. Boundary rule: a module imports only `$shared` and other modules through `index.ts`, with no cycles; the panel module imports the board module, so the board cannot import the panel.
- **Lists and confirmation.** Agents and projects of the form: `office.snapshot.agents` and `office.snapshot.projects` (already passed to the hierarchy view in `app.svelte:255`). `ConfirmDialog` and `confirmationText` are exported by `D/modules/agent/index.ts:11,29`; the template and schedule views use them. The office controller reloads its own lists on `agent.deleted` and `project.changed`; the board controller ignores both events today.
- **Core error path.** `C/connection/session.rs:60-76` reads `error.fields` only as a list of `{field, rule, message}` and drops anything else without a trace; the board's `Conflict` (`fields = {current}`) and cap (`[{cap}]`) never reach the webview. `C/api_error.rs:14-35` (`FieldFailure`, `ApiError.fields: Option<Vec<FieldFailure>>`, ts-rs export to `D/core/api/generated/`); webview `D/core/api/core-request-error.ts` and its two readers (`board-controller.ts:384`, `card-form.svelte:87`).
- **Mock core.** `e2e/support/mock-core.ts`: board rows, `board.*` handlers, test controls (`failNext`, `hangNext`, `loseAnswerNext`, `delayNext`, `conflictNext`, `moveElsewhere`, `addElsewhere`), `project.delete` (refuses when agents use it), `agent.delete` (emits `agent.deleted`).
- **Frame limit.** `MAX_FRAME_BYTES` is 1 MiB on every socket. An agent read of 200 notes of 8,192 characters cannot pass in one frame; D12 keeps notes out of the list for agents too.
- **Docs.** `docs/ARCHITECTURE.md` lists modules, request prefixes, tables, and settings; `README.md` documents the agent helper (`office-harnessd agent-call ...`, secret section at `:442`). Living specs: `specs/task-board/SPEC.md` (0027 and 0028), and the files that hold 0002/FR-008, 0007/FR-007, 0007/FR-009, and 0001/FR-011 (T15 finds them by id).
- **Design artifacts.** D2 and D6 to D8 are the data model and the contract; no separate `data-model.md` or `contracts/` file is written.

## Decisions

- **D1 Module and ports.** No new crate. The board application gets one port `OfficeDirectory` (`agent_exists`, `project_exists`, `agent_name`, `live_agent_ids`, `live_project_ids`, ids as text). The host implements it in `H/bridges/board_directory.rs` from the agent module's stores, as `schedule_bridge.rs` reads agents. The board keeps ids as text and never imports an agent or project type.
- **D2 Data.** Script `0002_board_links.sql` adds `project_id TEXT`, `assignee_id TEXT`, `changed_by TEXT NOT NULL DEFAULT 'person' CHECK(changed_by IN ('person','agent','office'))`, and `changed_by_name TEXT` (set only for `agent`). No foreign keys (the tables belong to other modules; D8 clears links). A card made before the script shows the person (0030/A4). The card cap stays 200 for the whole board (0029/FR-009).
- **D3 Version rules.** A kept change by a window or an agent raises `version` by 1: new card (starts at 1), edit, move, status change. The office's clear (D8) raises no version and keeps `seq`. A status change in an edit takes the next `seq` (last place of the new column, 0029/A4); an edit that keeps the status keeps the place.
- **D4 `board.update` is a patch.** Fields: `card_id`, `expected_version`, and any of `title`, `note`, `status`, `project_id`, `assignee_id` (`null` clears a link). Order: card exists (`NotFound`), then `card.version > expected_version` (`Conflict`, the stored card in `fields.current`), then fields equal to the stored value are dropped, then the rest are validated (D7 text rules, four statuses, a changed link must exist: `Invalid` with `{field: "project_id" or "assignee_id", rule: "exists", message}`), then stored with `version + 1` and the changer. When nothing is left, the answer is `{card, changed: false}` and nothing is stored. The window sends only the fields that the person touched and that differ from what the form opened with, so an untouched link that is gone is never sent (0029/FR-002 last clause).
- **D5 `board.delete {card_id, expected_version}`.** Missing card: `NotFound` ("the card was deleted"). Stale version: `Conflict`. Kept: the row is removed and the answer is `{card_id}`. The event `board.card_deleted {card_id, title, changer}` goes to every connection. A window and an agent use the same request (0030/FR-001); the confirmation is only in the window.
- **D6 Wire changes.** `board.create` gains optional `project_id` and `assignee_id` (checked with D4's existence rule). Card objects (list, get, create, move, update, event, `fields.current`) gain `project_id` (text or null), `assignee_id` (text or null), and `changer {kind: person|agent|office, name?}`. The list stays without notes. Error messages depend on the sender: a window gets "the card changed in another window" and "the card was deleted in another window"; an agent gets "the card changed after you read it" and "the card was deleted". Both carry `fields.current` for a Conflict.
- **D7 Text rules** stay as 0027/D7 for title and note on create and update.
- **D8 Gone links.** `ClearGoneLinks` in the board application takes the live agent ids and live project ids, clears the assignee and the project of every card that names an id not in them, sets the changer to the office, keeps `seq` and `version`, and returns the changed cards, all under the one `BoardLock` in one transaction. The host calls it (a) after every `agent.delete` in the block of `agent_requests.rs:295-311` (covers a person's delete, a subtree delete, and a temp that ends, which the ender runs through the same gateway), (b) after a `project.delete` that succeeded, and (c) once at start, so a crash between a delete and its clear leaves nothing behind. One `board.card_changed` event is published per cleared card.
- **D9 Changer.** The window path sets `Person`. The agent path sets `Agent` with the agent's current name read through the port at the change. The clear sets `Office`. A rename or delete of the agent later changes nothing on the card (no agent rename exists today; the stored name is what proves 0030/SC-005).
- **D10 Agent access.** In `answer_request`, a request that starts with `board.` leaves the allowlist path and goes to `answer_board_request`: (1) a smuggled field is refused as for the other types; (2) a kind other than `board.list`, `board.get`, `board.create`, `board.update`, `board.move`, `board.delete` is refused as `NotAllowed` is today; (3) the role of the caller is read from the tree rows: a member or no role is refused with "the board is for CEO and team lead agents; this agent is a member" (or "has no role"); (4) a read takes only the hold check (`HoldService::read_refusal`, the office hold and a hold on the caller or an ancestor, counting nothing); (5) a change takes `HoldService::reserve_board_change`, which checks the holds, then the window of the new limit, takes a slot, and feeds the automatic hold on a full window exactly as `guard` does (a third limit refusal in 60 seconds holds the agent, 0007/FR-008); (6) the gateway runs the request with the agent as the actor and the redacted fields; (7) a change that is not kept (`Invalid`, `Conflict`, `NotFound`, a disk failure) releases its slot, so the limit counts kept changes only (0007/FR-007 as modified); (8) every refusal in (1) to (5) is written with `journal_refusal` with the request type and the reason, and the answer is `Refused` with the reason alone; (9) a kept delete is written with the delete journal entry of D11. `ALLOWED_REQUESTS` keeps its 10 entries.
- **D11 Rate limit and the delete record.** The settings key `limit_board_changes_per_agent` (default 20, range 1 to 1000 like the others) feeds `RateLimits.board_change`, `LimitKind::BoardChange` (the refusal text names the limit and its value), `AgentAction::BoardChange`, and a window `board_changes` in `RateWindows` with a `release` that removes the newest entry. The audit kind `board_card_delete` (a new `ActionKind`, wire name and desktop label) is written with the agent as actor, the agent as the target (so it shows in the details of that agent, 0001/FR-011), `detail` holding the card's title, and the time; it passes the redacting wrapper and is published as `action.recorded`.
- **D12 Agent list.** An agent's `board.list` answers the same list as a window (cards without notes, with version, project, assignee, changer, `seq`), and the agent reads a note with `board.get`. Reason: the frame limit (Context). This reads "every card with its fields" of 0030 US1/scenario 1 as the card fields and needs the owner's confirmation (Owner decisions).
- **D13 Gateway actor.** `BoardGateway::handle(request, actor)` takes who asks (`Window` or `Agent {id}`); the router passes `Window`, the agent path passes `Agent`. The gateway reads the agent name through the port, builds the changer, and picks the message set of D6. The audience is not read from the frame.
- **D14 Core pass-through.** `ApiError.fields` becomes `Option<serde_json::Value>` carrying whatever the office sent, unchanged; the ts-rs type is `unknown`. `core-request-error.ts` keeps `fields: unknown` and gains three readers: `fieldFailures(error)` (an array of entries with three text keys), `conflictCurrent(error)` (the `current` object), and `capLimit(error)` (the number in a `[{cap}]` entry). Every reader of `error.fields` moves to them. The old rule "a list that does not read as field failures is left out" is replaced by "the webview checks the shape it needs".
- **D15 Desktop state.** `Card` gets `projectId`, `assigneeId`, `changer`; `readCard` drops a card with a malformed new field as it does for the old ones. The controller gets `update(cardId, patch)` and `remove(cardId)` with the 1.5 s race, the queue per card, and the rules of 0027/D8 to D10; a refusal with `current` applies the stored card through `keep` and shows the reason, with the changer when it is an agent ("The card was changed by NAME, so your change was not kept."). The view passes the project choice and the lists (agents, projects) in as props; `app.svelte` computes the effective choice with `effectiveChoice`, so the board does not import the panel. A pure `visibleCards(cards, choice)` filters; counts and "n of m" use the visible cards only.
- **D16 Kept but not visible.** After each change the controller compares the visible ids before and after under the choice. A card that left the visible set but still exists sets a text "TITLE is kept and is not visible under PROJECT" in the board status area. It is announced only when this window made the change (it joins the keep announcement); for an event it is text only (0029/FR-010).
- **D17 Form.** One `card-form.svelte` for a new card and an edit (a `mode` prop): Title, Note, Column, Project (`No project` plus the projects), and Assignee (`No assignee` plus the agents; a temp is an agent). A new card starts with the choice as its project. The edit form records its opening values and a `touched` flag per field; the request carries the touched fields that differ. A refusal shows each failing field (existing list); the text stays. The cap text names all projects: "The board holds 200 cards in all projects, not only in PROJECT." (0029/FR-009), with the number from `capLimit`.
- **D18 Entry points and keys.** The Actions list gains Edit and Delete; the details dialog gains an Edit button and a Delete button; on a focused card F2 opens the edit form and Delete asks to confirm. T10 checks these keys against the panel shortcuts (Ctrl+Shift+F-keys are inactive in the board view) and records the result. The confirmation is `ConfirmDialog` with the card's title; Cancel has the initial focus; two fast presses open one confirmation.
- **D19 Focus after a delete.** A pure `focusAfterDelete(columnCardIdsBefore, deletedId)` in `card-focus.ts`: the next card of the column, else the previous, else the column's "Add a card" button. It runs after a delete by this window (confirmed), and when the focused card is removed by an event (another window or an agent) the view applies it too.
- **D20 Announcements.** Own edit: "TITLE, saved" (with the changed fields named); own delete: "TITLE, deleted"; refusals and not-confirmed as 0028. From an event: an agent's delete is announced once in every window ("NAME deleted TITLE", 0030/FR-006); a person's delete in another window is announced only when the focused card was deleted ("TITLE was deleted in another window", 0029/FR-006); every other event stays silent. A cleared link and an agent's edit or move are text only.
- **D21 Project choice and the last view.** The board header holds a project select that reads and writes `panel.projectChoice` through `onProjectChoice`; the panel's switcher is the same state (PB-5). The select is the panel's `project-switcher.svelte` moved to `D/shared/ui/` (it only maps the All sentinel to `null`); the panel and the board both import it. While the board is open the last-view writer writes the view that was open before the board together with the current choice, so the board is never stored as the last view (0027/PB-7) and a pick made in the board is kept (0029/FR-007).
- **D22 Changer text.** The card face and the details show "Changed by you" (person), "Changed by NAME" (agent), or "Changed by the office"; the same text is in the card's accessible description. The project and the assignee show as "Project: NAME" and "Assigned to: NAME" with the current names from the office lists; an id not in the lists shows nothing until the lists arrive.
- **D23 Settings and audit UI.** `limits.ts` gains the entry "Board changes by one agent" (default 20). `action-entry.ts` gains the label for `board_card_delete`. The agent details already list the entries of the agent.
- **D24 Mock core.** `mock-core.ts` gains `board.update`, `board.delete`, project and assignee on rows, the changer, `board.card_deleted`, the patch and version rules, `fields.current` and the cap entry on refusals, and the clear on its own `agent.delete` and `project.delete`; test controls `changeAsAgent(...)`, `deleteAsAgent(...)`, and `deleteElsewhere(...)` publish the events that an agent or a second window would.
- **D25 Windows and Linux.** The Rust code is OS-neutral. Linux and CI are enough for proof (owner decision of 2026-11-28; the macOS and Windows hand proof stays waived). The Linux live-region residual of 0027 (A13) applies.

## Delivery

Phased delivery into one umbrella branch `feat/0029-board-editing` (recommended; Owner decisions). The three phases fail in different ways and each is a full review: the board server, the agent connection with its limit and its record, and the desktop with its QA. The umbrella merges to `main` only after phase 3, so 0029 and 0030 release together (the changer, the delete event, and the agent delete announcement are shared). The final umbrella PR repeats a diff that the three phase PRs already reviewed, so it may get a lighter review; the phase PRs carry the review.

**Phase 1: board server (0029).**
- Outcome: the board server keeps project, assignee, and changer, answers `board.update` and `board.delete`, clears gone links, and passes its host tests; the desktop does not call the new requests yet.
- Scope: T1 to T4. Exclusions: any webview or `C/` file; any change to `agent_call.rs`, the limits, or the audit kinds.
- Dependencies and order: T1, T2, T3, T4 in this order.
- Acceptance and evidence: each task's acceptance; `just test-rust`, `just lint-rust`, `just boundaries` green; host tests (a) to (h) of T4.
- Branch: `feat/0029-p1-server`, created with `git branch --no-track` from the umbrella; PR base: `feat/0029-board-editing`. The umbrella is created from `feat/0027-board` while it is not in `main`, and from `main` after it is.

**Phase 2: agent access (0030).**
- Outcome: a CEO or team lead agent reads and changes the board through the agent connection; member and no-role agents, holds, and the limit refuse with the reason and a record; a delete by an agent is in the action record.
- Scope: T5 to T7. Exclusions: any webview file; any change to the board handlers except the gateway actor of D13 (which phase 1 already shaped).
- Dependencies and order: starts once phase 1 is in the umbrella; T5, T6, T7 in this order.
- Acceptance and evidence: each task's acceptance; `just test-rust`, `just lint-rust`, `just boundaries` green; host tests (i) to (p) of T7.
- Branch: `feat/0029-p2-agents`, from the umbrella after phase 1; PR base: the umbrella.

**Phase 3: desktop, QA, and ship.**
- Outcome: the person edits, deletes, and filters on the plain template; the changer and agent delete show; the e2e and the real run pass; the QA report is written and the specs ship.
- Scope: T8 to T15. Exclusions: any server change except a fix that phase 1 or 2 missed (then it goes to a new commit on that phase's branch first).
- Dependencies and order: starts once phase 2 is in the umbrella; T8, T9, T10, T11, T12, T13, T14, T15.
- Acceptance and evidence: each task's acceptance; `just test-web`, `just e2e`, `just lint-web`, `just check` green; the QA report and its evidence folder.
- Branch: `feat/0029-p3-desktop`, from the umbrella after phase 2; PR base: the umbrella.

**Final PR:** `feat/0029-board-editing` into `main`, after phase 3, with `just check` green on its head. Two umbrellas (0029 first, 0030 after) is the alternative if the owner wants 0029 earlier: phase 3 then splits into the 0029 part (T8 to T10 without the agent parts, T11, T12) and the 0030 part, at the cost of a second final PR and a second full check.

## Commit strategy

`commits: per-task`. One commit per task, each with a Conventional Commit title and no tracker or process words, signed.

| Task | Files | Proposed message |
|---|---|---|
| T1 | `M/board/domain/**` | `feat(board): add project, assignee, and changer to the card` |
| T2 | `M/board/application/**` | `feat(board): add edit, delete, and the clear of gone links` |
| T3 | `M/board/infrastructure/**` | `feat(board): keep project, assignee, and changer` |
| T4 | `M/board/presentation/**`, `H/server/board_requests.rs`, `H/server/agent_requests.rs`, `H/bridges/board_directory.rs`, `H/bootstrap/board_services.rs`, `H/../tests/board.rs`, `H/../tests/migrations.rs` | `feat(board): serve board.update and board.delete and clear gone links` |
| T5 | `M/hierarchy/**` (limits, windows, hold service), `M/agent/domain/src/value_objects/settings.rs`, `H/bridges/rate_limit_source.rs` | `feat(hierarchy): add the limit of board changes by one agent` |
| T6 | `M/audit/**`, `H/bridges/directive_bridges.rs` | `feat(audit): record a board card delete by an agent` |
| T7 | `H/server/agent_call.rs`, `H/server/board_requests.rs`, `H/../tests/board_agent.rs`, `README.md` | `feat(board): let CEO and team lead agents read and change the board` |
| T8 | `C/api_error.rs`, `C/connection/session.rs` (and its tests), `D/core/api/**` | `fix(desktop): pass the whole error fields from the office to the window` |
| T9 | `D/modules/board/{models,services,state}/**`, `D/modules/board/index.ts` | `feat(desktop): add card editing, delete, and the project choice to the board state` |
| T10 | `D/modules/board/{views,components}/**`, `D/shared/ui/project-switcher.svelte`, `D/modules/panel/components/**` | `feat(desktop): add the edit form, the delete confirmation, and the project choice` |
| T11 | `D/app.svelte`, `D/modules/panel/**`, `D/modules/office-scene/state/last-view.ts`, `D/modules/hold/models/limits.ts`, `D/modules/audit/models/action-entry.ts`, `D/../e2e/support/mock-core.ts` | `feat(desktop): wire the board to the shared project choice and the new limit` |
| T12 | `D/../e2e/board-editing.spec.ts`, `D/../e2e/board-agents.spec.ts` | `test(desktop): cover card editing and agent changes in the browser` |
| T13 | `specs/changes/0029-card-editing/qa-report.md` | `docs(specs): add the card editing and agent access QA report` |
| T14 | `docs/ARCHITECTURE.md` | `docs(architecture): add board editing, agent access, and the new limit` |
| T15 | `specs/**` (living specs, archive moves) | `docs(specs): ship card editing and board agent access` |

## Scope

In: specs 0029 and 0030 as approved, including the four MODIFIED requirements of 0030. Out: everything in their Out of scope lists (Undo, order inside a column, a history of changes, a record of agent edits and moves, board access for a member, a tree rule for the board, labels and due dates), and the `project_id` of teams (no hook clears it today; it is not part of these specs).

## Tasks

### Phase 1

**T1 Domain** (deps: none). In `M/board/domain`: `Changer {Person, Agent{name}, Office}`, links on `Card` (`project_id`, `assignee_id`, optional text ids), `CardPatch` (optional title, note, status, project, assignee, each a change or a clear), and the validation of a patch that reuses the D7 title and note rules. Tests first: a patch with one failing field names that field; an empty patch; a clear of a link; a status in the four values.
- Acceptance: unit tests pass; the 0027 domain tests pass unchanged; no panic path; `just lint-rust` clean on the crate.

**T2 Application** (deps: T1). In `M/board/application`: the port `OfficeDirectory` (D1); store methods `update_fields`, `delete`, `clear_links`, and `insert` with links and changer (all returning `BoardApplicationError`); handlers `UpdateCard`, `DeleteCard`, `ClearGoneLinks`; `CreateCard` and `MoveCard` take the changer and the links; all changes under the one `BoardLock`. The order of D4 and D5; `ClearGoneLinks` per D8; the existence check only for a link that differs from the stored one.
- Acceptance: unit tests with a fake store and a fake directory cover: edit of every field; a status change takes the last place and a title edit keeps it; two invalid fields both named; a missing project or assignee refused with the field; a stale version refused with the current card; a patch that equals the stored card answers no change; a link that is untouched and gone does not block the save; delete of a missing card answers `NotFound`; a stale delete answers `Conflict`; the clear keeps `seq` and `version` and sets the office; the clear of nothing returns nothing; a repeated `request_key` still returns the stored card.

**T3 Infrastructure** (deps: T2). `0002_board_links.sql` (D2), the entry in `SCRIPTS`, the store methods on `SqliteBoardStore` (the clear in one transaction), `storage_failure` as before.
- Acceptance: persistence tests: reopen the database and read 200 cards with links, changer, and 8,192-character notes with the same fields and order; a database at script 1 with cards upgrades with changer `person` and no links; the delete removes the row and keeps `seq` unique; the ledger shows two scripts; `H/../tests/migrations.rs` updated and green; `just boundaries` clean.

**T4 Presentation, gateway, host hooks** (deps: T3). In `M/board/presentation`: the contracts (`board.update`, `board.delete`, the event `board.card_deleted`, known fields), the mapping of the new card fields and the changer, the handlers with the error mapping and the two message sets of D6, and the actor of D13. In the host: `BoardGateway::handle(request, actor)` and the router passing `Window`; `board_directory.rs` (D1); the calls of D8 (after `agent.delete`, after a successful `project.delete`, and at start); the correction of the doc comment at `board_requests.rs:15-16`.
- Acceptance: wire and handler tests; host tests in `H/../tests/board.rs` with real sockets: (a) an edit in one connection reaches another as `board.card_changed` within 2 s with project, assignee, and changer; (b) 10 trials of a stale edit are refused 10 of 10 with the current card, and an edit of a deleted card is refused as deleted; (c) a title, a note, a project, and an assignee that break a rule are each refused with the field and the rule, and the card is unchanged (5 of 5); (d) an agent that is the assignee of 3 cards is deleted by the person, by a subtree delete, and as a temp that the office ends: within 2 s 3 events arrive, the 3 cards have no assignee, and their other fields, `seq`, and `version` are the same, the changer is the office; the same for a deleted project; and a card with a stale link at start is cleared; (e) a delete removes the card, publishes `board.card_deleted`, a second delete answers `NotFound`, a stale delete answers `Conflict`; (f) five restarts keep every field, and the upgrade of a 0027 database keeps its cards with changer `person`; (g) the cap refusal carries `[{cap}]` and the `Conflict` carries `fields.current` with the changer; (h) the existing host tests (a) to (j) of 0027 pass unchanged (the agent refusal test (g) of 0027 is replaced in T7).

### Phase 2

**T5 Limit** (deps: phase 1 in the umbrella). The key `limit_board_changes_per_agent` in `settings.rs` (default 20; `ALL` becomes 18; parse and range), `RateLimits.board_change`, `LimitKind::BoardChange`, `AgentAction::BoardChange`, the window `board_changes` and `RateWindows::release`, `HoldService::reserve_board_change` and `HoldService::read_refusal` (D10, D11), and the read of the setting in `rate_limit_source.rs` at each call.
- Acceptance: unit tests: 20 changes pass and the 21st is refused with a reason that names the limit and its value 20; a reserved slot released leaves the window as before; a read counts none; a hold (agent, ancestor, office) refuses first and feeds no window; a third limit refusal inside 60 s holds the agent; a changed setting applies to the next call; the other limits and their tests pass unchanged.

**T6 Audit** (deps: T5). `ActionKind::BoardCardDelete` (the `ALL` count, the wire name `board_card_delete`), the journal entry for a delete (actor agent, target agent, `detail` = title, time) through the redacting wrapper and `recorded_and_published`, and the list for the agent returns it.
- Acceptance: unit and persistence tests: an entry with the title round-trips; a title with a secret value is redacted in `detail`; the entry survives the agent's delete in the record while the details are gone (0030/A10); the other action kinds and their tests pass unchanged.

**T7 Agent path** (deps: T6). `answer_board_request` and its `Refusal` texts in `H/server/agent_call.rs` (D10), the gateway call with the agent actor (D13), the delete journal call, and `README.md` (the board requests an agent may use, with the role rule, the limit, and the version).
- Acceptance: host tests in `H/../tests/board_agent.rs` with real agent grants: (i) a team lead reads, makes, edits, moves, and deletes 1 card each: 5 of 5 are kept, the window connection gets each event within 2 s with the agent as changer, there are 0 Needs you items and 0 terminal inputs; (j) 5 member requests and 2 no-role requests to read or change are refused with the reason, 7 refusals are recorded, 0 cards change; (k) the same lead is refused while on hold, while the office is on hold, and at the 21st change in 60 s, 3 refusals are recorded, 0 cards change; reads do not count; an `Invalid` or `Conflict` change frees its slot; a setting changed to 5 applies to the next change; a third limit refusal holds the agent; (l) 20 changes with an old version are refused 20 of 20 and 5 with the current version are kept, no card is lost or doubled; (m) the changer of 5 cards is the agent; after the agent is deleted the 5 cards keep its name; a card made before the script shows the person; a cleared link shows the office; (n) 5 deletes are in the record with agent, title, and time, in the details of the agent (`agent.actions`), and a window gets 5 `board.card_deleted` events with the agent as changer; (o) an agent still cannot call `schedule.*`, `agent.actions`, or `board.unknown` (refused and recorded); a frame with `actor` is refused; a title with a secret value is stored with the placeholder; (p) the 0027 host test (g) is replaced by this table; the tests of 0002 and 0007 pass with the new limit.

### Phase 3

**T8 Core pass-through** (deps: phase 2 in the umbrella). D14: `ApiError.fields` as `Option<serde_json::Value>`, the parser in `session.rs` keeps the value, regenerate the ts-rs export, update `core-request-error.ts` with the three readers, and move every reader of `error.fields` to them (the board controller and the card form; T8 greps for others).
- Acceptance: Rust tests in `session.tests.rs`: a list of field failures, an object with `current`, an entry `[{cap: 200}]`, and a missing `fields` each reach the caller as sent; the existing parser test that expected a non-matching list to be dropped is rewritten to the new rule; webview specs for the three readers (a wrong shape gives none); `svelte-check` and the generated file match the Rust type; `just lint-rust` clean on the desktop crate.

**T9 Webview model, service, controller** (deps: T8). D15, D16, D19 (pure part), D20: the card fields and the changer in `models/board.ts`, `board.update` and `board.delete` in `board-service.ts`, `update` and `remove` in the controller with the race and the queue, handling of `board.card_deleted` and of a card event for a changer, `visibleCards` and counts over visible cards, the hidden text, the conflict text with the changer, the cap text, `focusCard(id)` from the view, and `focusAfterDelete`.
- Acceptance: `bun test` specs: an edit sends only touched changed fields; a patch that equals the card sends nothing; an edit and a move of one card queue and never conflict; a refusal with `current` shows the stored card and keeps the typed text; a delete is shown after the answer and a refused delete leaves the card; counts and "n of m" count visible cards for 3 projects and 30 cards (SC-007); a card that leaves the choice sets the text and announces it only for an own change; an agent's delete announces once and an agent's edit announces nothing; a person's delete elsewhere announces only when the focused card goes; an equal-version event with a cleared link replaces the card; `focusAfterDelete` picks next, previous, or the add button; `svelte-check` and eslint clean.

**T10 Components and views** (deps: T9). `card-form.svelte` for new and edit (D17), `card-details.svelte` with project, assignee, changer, Edit, and Delete, the card face text (D22), the Actions entries and the keys (D18), the delete confirmation, the focus move (D19), the header project select (D21) with `project-switcher.svelte` moved to `D/shared/ui/` and the panel updated to import it, and the empty text for a project with no cards.
- Acceptance: component specs for the form (touched fields, a gone link, the cap text), the confirmation (Cancel first, Escape changes nothing, two fast presses open one), and the focus rule; no new visual style; axe clean on the view, the form, and the confirmation; the panel's existing specs pass unchanged.

**T11 Wiring and mock core** (deps: T10). `app.svelte` passes `projectChoice`, `onProjectChoice`, and the lists, using `effectiveChoice`; the panel store keeps the view before the board and the last-view writer uses it while the board is open (D21); the limit entry (D23); the audit label (D23); the mock core of D24.
- Acceptance: the existing panel, scene, and board e2e specs pass unchanged; a new spec proves a pick made in the board is stored and the board is never stored as the view (0029/FR-007, 0027/PB-7).

**T12 e2e** (deps: T11). `D/../e2e/board-editing.spec.ts`: keyboard-only edit of title, note, project, assignee, and status, each shown in a second page within 2 s (0029/SC-001); 5 refusals with field and rule (SC-002); an assignee, a project, and a temp that ends clear 3 cards with the other fields unchanged (SC-003); delete with Escape in 5 of 5 and a confirmed delete that leaves both pages within 2 s with the focus rule (SC-004); 10 stale or deleted edits refused with the reason (SC-005); 10 edits and deletes in the live region within 1 s, 0 terminal inputs (SC-006); 3 projects and 30 cards, 3 picks, All, a card with no project, and 5 cards saved under another project (SC-007); the form refusal when a link is deleted while the form is open; the cap text; the shared choice with the panel and from the scene; the not-confirmed edit and delete. `D/../e2e/board-agents.spec.ts`: an agent's create, edit, move, and delete shown with the changer, silent except the delete (0030/SC-001, SC-006); the changer texts for person, agent, and office (SC-005); the conflict text that names the agent; the limit entry in the settings and the delete label in the agent details. Axe, 360 px, and 200% zoom on the new elements.
- Acceptance: all green on the plain Linux run; flaky-free in 10 repeats with the usual worker count.

**T13 Real run and QA report** (deps: T12 and phase 2 in the umbrella). On Linux with the real server and the app: edit, delete, project choice, and restart; a delete of an agent, of a temp that ends, and of a project, each clearing the cards; two real clients for the stale edit and the 2 s live update; a real lead agent and a real member agent session using the agent helper (the role rule, a hold, the limit of 20, a stale version, a delete and its record and announcement); the stop of the real server with an edit in flight; the keys F2 and Delete; the 5-card real run of 0030/SC-005. Write `specs/changes/0029-card-editing/qa-report.md` (it covers 0030 too) with one row per SC and PB of both specs, the commands, the evidence folder, the Linux live-region residual, and the waived macOS and Windows rows.
- Acceptance: every SC has a PASS with evidence or a stated GAP; none is marked PASS unrun.

**T14 Architecture doc** (deps: T13). `docs/ARCHITECTURE.md`: the two new requests, the event, the table columns and the script, the agent board path, the new setting, the new action kind, and the module hook list of D8.
- Acceptance: link check clean; every claim matches the code on the branch.

**T15 Verify and ship the specs** (deps: T14). `/ac:verify` against both specs; then set both specs `shipped`, merge their requirements into `specs/task-board/SPEC.md` (ids with the change number as prefix), apply the four MODIFIED requirements and the new row of the 0007 limit table in the living files that hold them, change 0027/PB-4 and 0029/PB-3 as 0030 says, and move both change folders to `specs/changes/archive/`.
- Acceptance: the verify verdict is READY; the living specs hold every requirement; link check clean.

## Traceability

| Requirement | Task(s) | Evidence |
|---|---|---|
| 0029/FR-001 edit, rules, last place | T1, T2, T4, T9, T10 | unit tables, host test (a), (c), e2e SC-001, SC-002 |
| 0029/FR-002 project and assignee, exist check, untouched gone link, names as text | T2, T4, T9, T10 | unit, host test (c), bun specs, e2e (link deleted while the form is open) |
| 0029/FR-003 clear a gone assignee or project | T2, T4, T11 | unit, host test (d), e2e SC-003, T13 |
| 0029/FR-004 delete with confirmation and focus | T2, T4, T9, T10 | unit, host test (e), component spec, e2e SC-004 |
| 0029/FR-005 stale or deleted change refused | T2, T4, T9 | unit, host test (b), e2e SC-005 |
| 0029/FR-006 announce own edit and delete; focused card deleted elsewhere | T9, T12 | bun, e2e SC-006 |
| 0029/FR-007 shared project choice and last view | T10, T11 | component spec, e2e |
| 0029/FR-008 filter and visible counts | T9, T10 | bun, e2e SC-007 |
| 0029/FR-009 project field in the new form, cap text | T8, T9, T10 | bun, component spec, e2e |
| 0029/FR-010 kept but not visible text, not announced for others | T9, T12 | bun, e2e SC-007 |
| 0029/SC-001 to SC-007 | T4, T12, T13 | host tests, e2e rows, real run |
| 0029/PB-1, PB-2, PB-5 | T4, T11, T12 | the 0027, 0028, panel, needs-you, and schedule specs pass unchanged; no terminal input in e2e |
| 0029/PB-3 agent request refused until 0030 | T7 | superseded by 0030/FR-001 and FR-002; host test (j), (o) |
| 0029/PB-4 keyboard, text for project and assignee | T10, T12 | e2e |
| 0030/FR-001 board agent reads and changes | T7, T12 | host test (i), e2e |
| 0030/FR-002 refuse member, no role, hold, limit, record | T5, T7 | host tests (j), (k) |
| 0030/FR-003 show agent change within 2 s, silent except delete | T4, T9, T12 | host test (i), bun, e2e |
| 0030/FR-004 stale version or deleted card refused | T2, T7 | host test (l) |
| 0030/FR-005 changer recorded and shown | T1 to T4, T7, T10 | host test (m), e2e SC-005 |
| 0030/FR-006 delete recorded, shown in details, announced once, focus | T6, T7, T9, T10 | host test (n), e2e |
| 0002/FR-008 (modified) | T7, T15 | host tests (i), (j), (o); living spec |
| 0007/FR-007 (modified) | T5, T7, T15 | host test (k); the row of the limit table |
| 0007/FR-009 (modified) | T5, T11, T15 | unit, e2e settings entry |
| 0001/FR-011 (modified) | T6, T7, T15 | host test (n); living spec |
| 0030/SC-001 to SC-006 | T7, T12, T13 | host tests (i) to (n), e2e, real run |
| 0030/SC-007 | T7, T15 | the tests of 0027 to 0029, 0002, and 0007 pass |
| 0030/PB-1 | T4, T12 | the board tests of 0027 to 0029 pass unchanged |
| 0030/PB-2 | T5, T7 | host test (k) (third refusal holds); existing specs |
| 0030/PB-3 other agent requests still refused, no terminal input, no task text | T7 | host test (o), (i) |
| 0030/PB-4 no data off the machine | T7 | no new network code; checked in review |

## QA and evidence

- Evidence for the real run goes in `qa/evidence/b-0029-board-editing/` (outside the repo) and is quoted in the QA report.
- Rows that cannot run on Linux (macOS and Windows hand proof) are marked WAIVED by the owner decision, not PASS. The screen reader check on Linux is a stated residual (D25).
- A real agent session is used for the role, hold, and limit rows; a row done with a socket client and a stored grant instead is marked as such.

## Final verification

1. `just check` (sidecar, lint, tests, boundaries, web lint and tests, e2e, build) passes on the delivered umbrella tree.
2. The real run of T13 is done and its rows are in the QA report.
3. `/ac:verify` reports READY with a criterion table for every FR, SC, and PB of both specs and for the four modified requirements.
4. Public-repo hygiene: Conventional Commit titles and PR bodies, no office words, no em dash or zero-width character in added text; every commit signed.
5. The specs ship (T15): both set to `shipped`, merged into the living specs, and moved to the archive.

## Risks

- **A clear that raises no version.** The window keeps a card when the stored version is not higher, so an event with an equal version replaces it. T9 tests this with an equal-version event; a mistake would show a card with a gone assignee until the next change.
- **Reserve and release of a slot.** A change counts only when kept. Two requests of one agent on two connections can both pass the check when one slot is left; the reservation takes the slot before the change, so this cannot over-count, and the release removes the newest entry. T5 tests the full window and the release.
- **The core type change.** `ApiError.fields` is read by the whole webview. T8 greps every reader; a missed one would see `unknown` and fail type checking, not at run time.
- **No agent rename exists.** The stored changer name is what keeps the card text stable; 0030/SC-005 proves it by delete only, and the report says so.
- **Agent reads without notes (D12).** An agent that needs a note calls `board.get` per card; with 200 cards that is at most 200 calls, and reads count against no limit.
- **A lead that deletes many cards.** One announcement per card in each window (0030/A9), bounded by 20 changes per 60 seconds; a window that lags is closed and resyncs.
- **Last view while the board is open.** The writer now writes during the board view. T11 proves the board is never stored as the view and the panel and scene restore as before.
- **Moving the project switcher.** It is the one shared change to the panel; the existing panel e2e specs are the guard (0029/PB-5).

## Owner decisions

1. **Delivery shape (recommended: one umbrella, released together).** The changer, the delete event, and the agent delete announcement are shared by both specs, and one final check is cheaper. The alternative is two umbrellas so 0029 ships first; see Delivery for what it costs.
2. **Agent `board.list` without notes (D12).** The frame limit of 1 MiB cannot hold 200 notes of 8,192 characters, so an agent reads a note with `board.get`. The other choice is a paged list with notes, which needs a new page request for agents only. The plan uses the first unless the owner says otherwise.

No other owner decision is open.
