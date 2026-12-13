# 0060 interfaces

The queue changes, the ports, the protocol messages, the record texts, the run reasons, and the desktop texts of the plan. Every text that the person reads is fixed here, so the server tests, the desktop tests, and the e2e tests check the same words. Abbreviations as in the PLAN Context.

## 1. Queue changes (hierarchy module)

`directive_queue.rs`:

| Item | Change |
|---|---|
| `Sender::Office` | New. The sender of a compaction run. It has no place in the tree and no action record of its own. |
| `Origin::Compaction { run_id: i64, by: Actor }` | New. `by` is `Actor::Office` for a rule run and `Actor::User` for Compact now. `report_text()` and `task()` answer `None`. |
| `DirectiveQueue::position_of(target, pred) -> Option<usize>` | New. The place, counted from 1, of the first entry that matches. |
| `DirectiveQueue::take_matching(target, pred) -> Vec<WaitingDirective>` | New. Takes every matching entry that is not the claimed head out of the queue. A claimed head is left; its delivery round re-checks it (section 2). |

`send_directive_handler.rs` (`SendDirectiveHandler`):

| Method | Behavior |
|---|---|
| `queue_compaction(target, run_id, by) -> CompactionPush` | Checks that the target runs (else `NotRunning`), that the queue has room (else `Full`, 0012/FR-004), and, for `by = Office`, the hold rule with the text of `HoldService::scheduled_cover` (else `Held(text)`, PLAN D4). Pushes the entry with the command text of section 5 and notifies the delivery thread. It never types at once and counts in no window or rate limit (the office is not an agent). Answers `Waiting { position }`, `Full`, `NotRunning`, `Held(reason)`, or `Closed`. |
| `compaction_place(target, run_id) -> Option<usize>` | `position_of` for the entry of that run. |
| `withdraw_compaction(target, reason) -> usize` | `take_matching` for every compaction entry of the target; settles each as `withdrawn` with the reason (no hierarchy record). |

Delivery of an `Origin::Compaction` head (`deliver_head`, `recheck`, `settle_typed`, `withdrawn`, `record_failure`):

- `recheck`: no tree rule and no owner rule; for `by = Office` the hold rule is `scheduled_cover` (PLAN D4); for `by = User` no hold rule (0007/PB-1). Then, last, `CompactionGate::before_typing(run_id)`: `Type` goes on, `Skip(reason)` takes the head out without typing and settles it `Skipped(reason)`, `Withdraw(reason)` maps to `Recheck::Refused` and `withdraw_head`, settled `Withdrawn(reason)`.
- Typing passes no task text to `type_claimed` (an origin check replaces the `report_text().is_none()` expression in `deliver_head`), so the receipt (0011/FR-002, task line, 0052 last submitted text) is not touched (MODIFIED 0011/FR-002, PB-6).
- `record_failure` writes nothing for a compaction entry: the compaction module writes the one entry (MODIFIED 0012/FR-003, 0012/FR-005, SC-006).
- Every end of the entry calls `CompactionOutcomes::settled(run_id, outcome)` with `Submitted`, `Unsubmitted(reason)`, `Withdrawn(reason)`, or `Skipped(reason)`.
- `Readiness::Gone` drains with the existing reason (stopped running or asleep), settled as `Withdrawn`. No retry of a failed start and no wake applies to a compaction entry (PB-4).
- `withdraw_all(SERVER_STOPPED)` at a normal stop settles a compaction entry `Withdrawn` with "background server ended" in place of the server-stopped text (FR-005). With 0063 on `main`, `stop_for_server_end` does it with `take_matching` and the kept-target recheck answers the gate (PLAN D14).
- With 0058 on `main`: the waiting list shows kind `compaction_run`, `editable` false, `sender.kind` `office`; `withdraw_by_person` settles `WithdrawnByPerson` and never calls `record_by_person`; `entry_record_targets` names no target for `Origin::Compaction` (PLAN D14).
- With 0063 on `main`: no `KeptEntryStore` call for a compaction entry; `withdrawn_kept` and every other kept-path removal of a compaction entry call only `CompactionOutcomes::settled` and never `record_kept` (PLAN D14).
- With 0059 on `main`: `deliver_next` withdraws the compaction entries of an asleep or sleeping target with the 0018 asleep text, and a compaction entry never wants a wake (PLAN D14).

## 2. Ports

### Hierarchy side (`HI/application/src/common/ports/directive_ports.rs`)

| Port | Methods | Host adapter |
|---|---|---|
| `CompactionOutcomes` | `settled(run_id, CompactionOutcome)` | `H/bridges/compaction_bridges.rs`, calls `CompactionService::queue_outcome`. |
| `CompactionGate` | `before_typing(run_id) -> GateAnswer { Type, Skip(String), Withdraw(String) }` | Same bridge, calls `CompactionService::before_typing`. |

`CompactionOutcome { Submitted, Unsubmitted(String), Withdrawn(String), WithdrawnByPerson, Skipped(String) }`. `WithdrawnByPerson` ends the run `withdrawn` with "withdrawn by the person" and writes its entry with `Actor::User` (PLAN D14, OD-21). Both ports are optional on the handler (`with_compaction(...)`), as `with_scheduled_outcomes` is.

### Compaction side (`C/application/src/common/interfaces/`)

| Port | Methods |
|---|---|
| `CompactionStore` | `rule(agent)`, `save_rule(agent, ShareLevel?, DailyTime?)`, `set_share_blocked(agent, Option<&str>)`, `insert_run(&NewRun) -> i64`, `submit_run(id, at, session_reports)`, `end_run(id, result, reason, at)`, `set_share_after(id, share)`, `runs(agent, limit)`, `open_runs() -> Vec<Run>`, `prune(agent, keep)`, `remove_agent(agent)`. |
| `CompactionQueue` | `push(agent, run_id, by) -> PushAnswer { Waiting(usize), Full, NotRunning, Held(String), Closed }`, `place(agent, run_id) -> Option<usize>`, `withdraw(agent, reason)`. |
| `AgentFacts` | `is_running(agent)`, `is_asleep(agent)`, `status(agent) -> Option<AgentStatus>` (`working`, `waiting for input`, other), `compaction_command(agent) -> Option<&'static str>`, `sends_compaction_reports(agent) -> bool` (exact session now and the CLI kind sends compaction events), `last_prompted_wait(agent) -> Option<Instant>`, `holds_office_text(agent) -> bool` (from `PersonInput::holds_text`, PLAN D11a), `session_run(agent) -> Option<String>`, `name(agent)`. |
| `HoldFacts` | `rule_run_delay(agent) -> Option<String>`: `paused by the breaker: <sign>` while 0056 pauses the agent, else `HoldService::scheduled_cover` (the office hold, or an agent hold on the agent or an ancestor, with its reason), PLAN D4. |
| `ShareSource` | `share_offer(agent) -> Result<(), String>`: `Err` with the 0054 reason when the agent's sessions have no source of the context share (0054/FR-001), read from `session_usage` while a session runs; while none runs, from the stored `share_blocked` and the 0054/FR-001 source rule for the agent's CLI kind and hook status (`cli_unsupported`, `hook_status_off`). |
| `DailyDue` | `next_due_after(DailyTime, after: Timestamp) -> Option<Timestamp>`: the host answers it with `schedule_domain::due::next_due_after(&Repeat::Daily{..})`, so 0025/FR-004 is computed by one function. |
| `ActionRecorder` | `record(agent, actor: Actor, kind: CompactionAction, detail: &str)`. |
| `CompactionEvents` | `changed(agent)`: publishes `compaction.changed`. |
| `CompactingNote` | `set(agent, bool)`: the office-sent `compacting` of MODIFIED 0024/FR-020 for a session that did not send compaction reports at the submit. The host sets `HookState::office_compacting` in `HookSessions` and sends `hook.changed`; `hook_json` reports `compacting` as `compacting \|\| office_compacting`. It changes no status and does not block typing. |
| `Clock` | wall `Timestamp` and steady `Instant`. |

### `CompactionService` inputs (host calls)

| Method | Caller |
|---|---|
| `reading(agent, share: f64)`, `share_blocked(agent, code)` | the round, from the 0054 listener inbox and `session_usage` (PLAN D5a); `session_started` also reads `session_usage` once. Never called on the usage worker. |
| `report(agent, CompactionReport { Started, Ended, TurnFailed })` | `HookStatusBridge::apply` after `HookSessions::apply_report`, for those three event kinds. |
| `status_changed(agent, AgentStatus)` | the status frame fan-out next to `NotificationBridge` (each change of the stored status). |
| `session_started(agent)`, `session_ended(agent)` | where `HookSessions::session_started` and `session_ended` are called. |
| `task_session_opened(agent)` | `H/bridges/task_session_opener.rs` after a task session of 0052 opened or was reopened. |
| `round(now)` | the compaction round of the host, every second (PLAN D6). |
| `queue_outcome(run_id, CompactionOutcome)`, `before_typing(run_id)` | the hierarchy ports above. |
| `start(now)` | once at server start, before the first round: closes open runs of a crash (FR-005). |
| `server_stopping()` | at a normal stop, after `withdraw_all` (`stop_delivery` with 0063) and before the agents are interrupted (PLAN D12): ends submitted runs `failed` with "background server ended". |
| `agent_removed(agent)` | the agent removal fan-out, as `schedule_agent_changes.rs` uses. |

## 3. Action record entries

The compaction module writes through its own `ActionRecorder` port; `H/bridges/action_recorder.rs` maps the kinds to new audit kinds (free text column, no audit migration).

| Kind | Audit kind | Actor | Detail text |
|---|---|---|---|
| `CompactionRun` | `compaction_run` | `Actor::Office` (rule run) or `Actor::User` (Compact now, and any run that the person withdrew in the waiting list, 0058/FR-003) | `<trigger text>: <result>` then `: <reason>` when there is one, then ` (context <n>% before)` when known |
| `CompactionRule` | `compaction_rule` | `Actor::User` | `compaction rule: <rule text>` |

Trigger texts: `share level <n>%`, `daily time HH:MM`, `compact now`. Rule texts: `off`, `compact at <n>% context`, `daily at HH:MM`, `compact at <n>% context, and daily at HH:MM` (User experience flow 1).

An agent-made `compaction.*` request is not in `ALLOWED_REQUESTS` of `H/server/agent_call.rs`, so the gateway refuses and records it as every other request that is not allowed (FR-001, 0002/FR-009).

## 4. Run results and reasons

| Case | Result | Reason text |
|---|---|---|
| Done | `done` | none |
| Sent | `sent` | none |
| Turn failed report | `failed` | `the CLI reported a failed turn` |
| Session ended after the submit | `failed` | `session ended` while the agent still runs; otherwise the 0012 stopped text or the 0018 asleep text (PLAN D11) |
| 10 minutes after the submit | `failed` | `no end within 10 minutes` |
| Server ended, submitted | `failed` | `background server ended` |
| Server ended, waiting | `withdrawn` | `background server ended` |
| Typed, not submitted | `unsubmitted` | the 0012 unsubmitted text |
| 10 minutes in the queue | `withdrawn` | the 0012 expiry text |
| Hold or pause (rule run) | `withdrawn` | the hold text of PLAN D4 (`scheduled_cover`) |
| Target stopped, asleep | `withdrawn` | the 0012 text (`<name> is no longer running`) or the asleep text of 0018 |
| Session ended while the agent still runs, or task session opened, while waiting | `withdrawn` | `session ended` |
| Person withdrew it (0058, when shipped) | `withdrawn` | `withdrawn by the person` (the 0058 text) |
| Re-check | `skipped` | `already compacted` |
| One already open | `skipped` | `a compaction already waits` |
| Queue full | `skipped` | `the queue is full` |
| Push refused by a hold (rule run) | `skipped` | the hold text of PLAN D4 |
| Daily time, not running | `skipped` | `not running` |
| Daily time, asleep | `skipped` | `asleep` |
| Daily time, no work | `skipped` | `no work since the last compaction` |
| Daily time, hold or pause | `skipped` | the `rule_run_delay` text: `paused by the breaker: <sign>`, or the hold text (PLAN OD-17) |

## 5. Command text

The text typed is the adapter's `compaction_command()` alone, with no other text (A2). Values come from T1 (research section 5); a CLI kind without a confirmed value answers `None`.

## 6. Protocol (presentation crate `compaction-presentation`, prefix `compaction.`)

Desktop only. Every request needs the desktop connection; the agent gateway refuses them (section 3).

| Request | Fields | Answer |
|---|---|---|
| `compaction.get` | `agent_id` | `CompactionView` |
| `compaction.set_rule` | `agent_id`, `share_level` (integer or null), `daily_time` (`"HH:MM"` or null) | `CompactionView`; refusal `Invalid` with the rule text of section 7 |
| `compaction.compact_now` | `agent_id` | `{ run_id, outcome: "waiting" \| "skipped", reason, view: CompactionView }`; refusal `Invalid` when not offered |

`CompactionView`:

| Field | Value |
|---|---|
| `rule` | `{ share_level: number \| null, daily_time: "HH:MM" \| null }` |
| `rule_text` | the rule text of section 3 |
| `command_offered` | bool; `command_reason` text when false |
| `share_offered` | bool; `share_reason` text when false (the 0054 reason) |
| `level_state` | `off`, `not_offered`, `armed`, `due`, `waits` |
| `due_delay` | the `rule_run_delay` text while a hold or pause delays a due level, else null |
| `waits_result` | the last run result (or `reported` for a compaction ended report) while `waits`, else null |
| `waiting_place` | place in the queue of the open run while it waits, else null |
| `runs` | the last 20 runs, newest first: `{ id, asked_at, trigger, actor, result \| null, reason \| null, share_before \| null, share_after \| null }` |

Event `compaction.changed { agent_id }` after each rule change, state change, and run change; the desktop reads `compaction.get` again.

## 7. Desktop texts

| Place | Text |
|---|---|
| Settings group title | Compaction rule |
| Share level field | Compact at context share (%) |
| Daily time field | Compact daily at |
| Rule off | Compaction rule: off |
| Share level out of range | The share level must be a whole number from 50 to 95. |
| Daily time invalid | The daily time must be a time of day, HH:MM. |
| Share level not offered at save | The share level is not offered for this agent: `<reason>` |
| No command | No compaction command known for this CLI |
| Share not offered (Details and Settings) | `<0054 reason>`; a daily time is possible |
| Details section title | Compaction |
| State armed | armed |
| State due | compaction due: asked for at the next change to waiting for input |
| State due, delayed | compaction due: asked for at the next change to waiting for input, delayed while `<due_delay>` |
| State waits | rule waits: last compaction `<waits_result>`, armed again at a reading below `<level>`% |
| Waiting run | compaction waits, place `<n>` in the queue |
| Compact now button | Compact now (accessible name: Compact `<agent name>` now) |
| Compact now, one waits | A compaction already waits. |
| Empty runs | No compaction runs yet. |
| Run row | `<time>` `<trigger text>` `<result>` `<reason>` context `<before>`% before, `<after>`% after (parts that are unknown are left out) |
| Action kind label `compaction_run` | Compaction |
| Action kind label `compaction_rule` | Compaction rule |

`compacting` next to the status keeps the 0024 text (`COMPACTING_TEXT`).
