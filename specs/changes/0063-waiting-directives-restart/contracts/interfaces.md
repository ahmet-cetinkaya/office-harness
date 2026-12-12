# 0063 interfaces

The ports, record texts, run result reasons, the notification, and the desktop texts of the plan. Every text that the person reads is fixed here, so the server tests, the desktop tests, and the e2e tests check the same words. Field names of the 0058 entry (entry id, version, accepted wall time, sender name, typing begun) are as in `specs/changes/0058-waiting-directives/contracts/interfaces.md` section 1.

## 1. Entry changes (hierarchy module, in memory)

`WaitingDirective`:

| Field | Change |
|---|---|
| `accepted_at` (steady) | Removed. The 10-minute limit uses the two fields below. |
| `counted` | `Duration` counted toward the limit before `count_from`; 0 at push. |
| `count_from` | `Option<Timestamp>` (steady): when the count last started; `None` while the count is paused. `Some(now)` at push. |
| `kept_since` | `Option<Timestamp>` (wall): the first server start since the target last ran; `None` while the target runs. |

`waited(now) = counted + (now - count_from)` when `count_from` is set, else `counted`. An entry expires when `waited(now) >= WAIT_LIMIT`. A replaced report is a new entry with its own count, as today.

## 2. Ports

### `KeptEntryStore` (new, `HI/application/src/common/ports/kept_entry_ports.rs`)

Called only by `DirectiveQueue` under its lock, and by the start step before delivery begins. It never calls back into the queue. Lock order: queue lock, then the connection lock; never the reverse.

| Method | Purpose |
|---|---|
| `insert(&WaitingDirective) -> Result<(), String>` | Add at the end of the target's order. |
| `replace(old: EntryId, new: &WaitingDirective) -> Result<(), String>` | One transaction; the new row takes the old `seq`. |
| `mark_typing(EntryId, begun: bool) -> Result<(), String>` | Set or clear `typing_begun`. |
| `update_body(&WaitingDirective) -> Result<(), String>` | Edit of 0058. |
| `remove(EntryId) -> Result<(), String>` | Row leaves with the entry. |
| `remove_all(&[EntryId]) -> Result<(), String>` | One transaction (drain, start). |
| `save_counts(&[(EntryId, Duration)]) -> Result<(), String>` | Checkpoint and normal stop. |
| `runs_again(target: AgentId) -> Result<(), String>` | `kept_since = null` for the target's rows. |
| `load() -> Result<KeptLoad, String>` | Every row in `(target_id, seq)` order. `KeptLoad { readable: Vec<KeptRow>, unreadable: Vec<LostRow> }`; `KeptRow { entry: WaitingDirective, typing_begun: bool, counted: Duration, kept_since: Option<Timestamp> }`; `LostRow { entry_id: Option<String>, target: Option<AgentId>, run_id: Option<i64> }`. |
| `stamp_kept_since(now: Timestamp) -> Result<(), String>` | `kept_since = now` where null. |
| `clear() -> Result<(), String>` | Delete every row (the table could not be read at all). |

The in-memory fake (`HI/application` test support) records every call in order, and can fail a named call, so the queue tests prove each write point.

### `DirectiveTarget` additions (`directive_ports.rs`)

| Method | Answer |
|---|---|
| `keeps_entries(target) -> Result<bool, String>` | True while the target shows `interrupted`, or is in the bulk resume guard of plan D4 (the check period of a continue, the fallback start of 0013/FR-004, and the check period of that start). `Err` makes the round skip the target. |
| `runs(target) -> Result<bool, String>` | True when the stored status is `working` or `waiting for input` and `keeps_entries` is false. |

### 0058 additions

- `WaitCause::ResumeCheck`, code `resume_check`, after `not_running` in the order of 0058 contracts section 3: the target runs but a bulk resume still checks it (plan D5). Text: "a resume checks the agent".
- Refusal code `not_kept` for `directive.waiting.withdraw` and `.edit`, checked last: the store write failed and the entry is unchanged. Text: "The office could not save the change."
- 0058 contracts section 1 "`typing_begun` never back to false" gains: "except at a normal stop, for a task directive between its steps (0063 plan D8)".

### `ScheduleBridge` addition (host)

`adopt_waiting(run_id, target) -> bool`: loads the run and its schedule; when the run is `waiting`, calls `register_waiting` and remembers the schedule's label, and answers true.

### `TaskRegistry` addition (`task_ports.rs`)

`cut_off(delivery_id)`: ends an open delivery with `DeliveryEnd::CutOff` and writes no record (the start step writes the one record, plan D9).

### `ScheduledOutcome` addition

`LostAtStart`: run result `withdrawn` with the reason of section 4; `ScheduleBridge::notifies` returns false for it.

### Notification port (host)

`NotificationBridge::entries_lost(count: Option<usize>, schedules: &[String])`: one notification with no agent (as the missed-runs notice of 0025 D14), event `waiting_entries_lost`.

## 3. Action record entries

New `AgentAction` variants in `M/application`, mapped in `H/bridges/action_recorder.rs` to new audit kinds (the audit `action` column is free text, no audit migration). Actor `Actor::Office`.

| Variant | Audit kind | Where | Detail text |
|---|---|---|---|
| `EntriesKept { count }` | `entries_kept` | the target | `kept across the server restart: <n> waiting entries` (`1 waiting entry` for one) |
| `EntriesLost { count }` | `entries_lost` | the target, or the office record when the target is unknown | `lost at the server start: <n> waiting entries could not be read` (`1 waiting entry`); an unknown count says `an unknown number of waiting entries` |

The office record is the list of office-level action entries (`audit_actions.target_agent_id` null, read by `list_office_level`), which the office hold bar already shows. 0058 uses the term without a definition; this plan fixes it (OD-4).

Cut off and the start withdrawals use the existing failure records of each kind (`record_failure`), which already write to the action records that 0058/FR-003 names (contracts of 0058 section 5) and put `task <id>: ` in front for a task directive:

| Case | Failure text |
|---|---|
| Cut off | `cut off: the background server ended during typing` |
| Withdrawn at start, tree | `withdrawn before typing: <the 0012 tree reason>` (unchanged text) |
| Withdrawn at start, hold | `withdrawn before typing: <the hold reason>` (unchanged text) |
| Withdrawn after 24 hours | `withdrawn before typing: the target did not run again within 24 hours` |
| Withdrawn because the target was deleted | `withdrawn before typing: the target was deleted` |

## 4. Run results (0025)

| Case | Result | Reason | Notification |
|---|---|---|---|
| Cut off | `unsubmitted` | `the background server ended during typing` | per schedule, as 0025/FR-011 |
| Lost at start | `withdrawn` | `the entry could not be read at the server start` | none per schedule; the one notification of section 5 |
| 24 hours | `withdrawn` | `the target did not run again within 24 hours` | per schedule, as 0025/FR-011 |
| Start withdrawal (tree, hold) | `withdrawn` | the reason | as today |
| Waiting run with no kept row at start | `failed` | `the server stopped` (unchanged) | none, as today |

## 5. Notification `waiting_entries_lost`

| Field | Value |
|---|---|
| `agent_id` | null |
| `agent_name` | empty |
| `event` | `waiting_entries_lost` |
| `detail` | `<n> waiting entries could not be read at the server start.` then, when runs were lost, ` Lost schedule runs: <name>, <name>.` (names sorted, each once) |

## 6. Desktop texts

| Place | Text |
|---|---|
| Notification title of `waiting_entries_lost` | Waiting entries lost at the start |
| Notification body | the `detail` text as sent |
| Action kind label `entries_kept` | Kept across restart |
| Action kind label `entries_lost` | Lost at start |
| Wait reason `resume_check` | a resume checks the agent |
| Refusal `not_kept` (announced) | Not done: The office could not save the change. |

The waiting list needs no new text: a kept head shows the 0058 reason `not_running` with the status `interrupted` ("the agent does not run: interrupted").
