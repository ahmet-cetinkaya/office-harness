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

Called only by `DirectiveQueue` under its lock, by the start step before delivery begins, and for `save_counts` and `checkpoint_log` by the delivery thread's 30-second tick and the normal stop (plan D6, D8). It never calls back into the queue. Lock order: queue lock, then the connection lock; never the reverse.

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
| `load() -> Result<KeptLoad, String>` | Every row in `(target_id, seq)` order. `KeptLoad { readable: Vec<KeptRow>, unreadable: Vec<LostRow> }`; `KeptRow { entry: WaitingDirective, typing_begun: bool, counted: Duration, kept_since: Option<Timestamp> }`; `LostRow { entry_id: Option<String>, target: Option<AgentId>, run_id: Option<i64>, delivery_id: Option<String> }`. |
| `stamp_kept_since(now: Timestamp) -> Result<(), String>` | `kept_since = now` where null. |
| `clear() -> Result<(), String>` | Delete every row (the table could not be read at all, plan D9 step 1). |
| `checkpoint_log() -> Result<(), String>` | `PRAGMA wal_checkpoint(TRUNCATE)` after a delete (plan D6). |

Every method of a queue change runs before memory changes; on `Err` the queue leaves memory as it was (plan D3). A store message never reaches a client: a refused push answers `Storage` with "the office could not keep the entry" (wire `Internal`), and the message goes to the log and to `KeptStoreAlerts`.

### `KeptStoreAlerts` (new, same file)

`store_failed(message: &str)`: one storage alert. The host adapter calls `StorageAlerts::report_disk_failure`.

The in-memory fake (`HI/application` test support) records every call in order, and can fail a named call, so the queue tests prove each write point.

### `DirectiveTarget` additions (`directive_ports.rs`)

| Method | Answer |
|---|---|
| `keeps_entries(target) -> Result<bool, String>` | True while the target shows `interrupted`, or is in the bulk resume guard of plan D4 (the check period of a continue, the fallback start of 0013/FR-004, and the check period of that start). `Ok(false)` for a missing agent. `Err` makes the round skip the target. |
| `runs(target) -> Result<bool, String>` | True when the stored status is `working` or `waiting for input` and `keeps_entries` is false. |

### 0058 additions

- While `keeps_entries` is true, a target that does not run gives `WaitCause::NotRunning { status_word, drains: false }` (wire `{ "code": "not_running", "status": "interrupted" }`), so the map back gives `Busy` and never drains a kept queue.
- `WaitCause::ResumeCheck`, code `resume_check` with no extra field, after `not_running` in the order of 0058 contracts section 3: the target runs but a bulk resume still checks it (plan D5). It maps to `Busy`. Text: "a resume checks the agent".
- Refusal code `not_kept` for `directive.waiting.withdraw` and `.edit`, checked last: the store write failed and the entry is unchanged. Text: "The office could not save the change."
- The 0058 rule "`typing_begun` never back to false" has one exception: at a normal stop, a task directive between its steps (plan D8). The 0058 change folder is archived by then, so `docs/ARCHITECTURE.md` states it (plan T8).
- `typed_settled(target, entry_id)` (0058) also removes the row of `entry_id` under the lock, whether or not `typing` still holds that entry, lowers the target's `unsettled` count, and notifies the `work` condvar (plan D3, D7, D8).

### `DirectiveJournal` addition

`record_kept(entry: &WaitingDirective, change: KeptChange)` with `KeptChange { CutOff, Withdrawn(reason), Typed }`: the text of section 3 under `Actor::Office` at each target of 0058's `entry_record_targets`; for a scheduled directive and a schedule run's temp objective, once at the target with the schedule as actor, as `record_scheduled` does. `Typed` is only for a submitted scheduled entry whose run was `Missing` at the start (`orphan_runs`, plan D10): the `directive` entry at the target with the schedule as actor, which `ScheduleBridge::settled` writes for every other submitted run. A kind with its own outcome port (0055 `Origin::Answer`, 0060 `Origin::Compaction`) never reaches `record_kept`: its change routes it to that port inside `withdrawn_kept` and the cut-off (plan D11).

### `ScheduleBridge` addition (host)

`adopt_waiting(run_id, target: Option<AgentId>) -> RunAdoption` with `RunAdoption { Adopted, Ended, Missing }`: loads the run and its schedule; when the run is `waiting`, calls `register_waiting` with `target` (the row's `target_id`: the schedule's target for a directive, the temp for a 0034 objective), or with `None` with the run's stored `temp_id` when it has one and else `lasting_agent(schedule)` (only a run that settles `LostAtStart`, which writes no record entry), remembers the schedule's label, and answers `Adopted`. A run that exists and is no longer `waiting` answers `Ended`; a run or schedule that no longer exists, or a read error, answers `Missing`. The start step calls it for the run id of every readable row and every `LostRow`, and after a whole-table read failure for every `waiting` run (plan D9 steps 1, 2).

### `RunBook` addition (schedule module)

`waiting_run_ids() -> Result<Vec<RunId>, ScheduleApplicationError>`: every run that is `waiting` (plan D9 step 1). On `Err` the start logs, raises a storage alert, and fails every `waiting` run in step 3 as today.

### `TaskRegistry` addition (`task_ports.rs`)

`cut_off(delivery_id)`: ends an open delivery with `DeliveryEnd::CutOff` and writes no record (the start step writes the one record, plan D9).
`is_open(delivery_id) -> Result<bool, String>`: whether the delivery is still open (plan D9 steps 4 and 5).

### `ScheduledOutcome` addition

`LostAtStart`: run result `withdrawn` with the reason of section 4; `ScheduleBridge::notifies` returns false for it. `settled` returns `true` when it stored the result (0058); the start step names a schedule in the notification only then.

### Notification port (host)

`NotificationBridge::entries_lost(count: Option<usize>, schedules: &[String])`: one notification with no agent (as the missed-runs notice of 0025 D14), event `NotificationEvent::WaitingEntriesLost` with the word `waiting_entries_lost`. `NotificationEvent` is a closed enum: `ALL` grows from 12 to 13 and `FromStr` reads the word (plan Rollback for an older binary).

## 3. Action record entries

New `AgentAction` variants in `M/application`, mapped in `H/bridges/action_recorder.rs` to two new `ActionKind` variants in `A/domain/src/action_kind.rs` with the words `entries_kept` and `entries_lost`. The `action` column is text, so no audit migration, but `ActionKind` is closed: `ALL` grows by 2 beyond the 2 of 0058, `FromStr` reads both words, and an older binary cannot read these rows (plan Rollback). Actor `Actor::Office`.

| Variant | Audit kind | Where | Detail text |
|---|---|---|---|
| `EntriesKept { count }` | `entries_kept` | the target | `kept across the server restart: <n> waiting entries` (`1 waiting entry` for one) |
| `EntriesLost { count }` | `entries_lost` | the target, or the office record when the target is unknown | `lost at the server start: <n> waiting entries could not be read` (`1 waiting entry`); an unknown count says `an unknown number of waiting entries` |

The office record is the list of office-level action entries (`audit_actions.target_agent_id` null, read by `list_office_level`), which the office hold bar already shows, as 0007 Terms "Office record" and A11 define it (OD-4, a Correction of the 0063 Terms row). An office-level `EntriesLost` is written by `KeptEntryJournal::lost_in_office` through `RecordActionHandler` with `target_agent_id: None`, because `ActionRecorderBridge` always writes a target.

Cut off and every restart withdrawal (at the start, while kept, after 24 hours, deleted target) go through `record_kept`, which writes at the targets of 0058's `entry_record_targets` (0058 contracts section 5) and puts `task <id>: ` in front for a task directive:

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
| Waiting run after a whole-table read failure (plan D9 step 1) | `withdrawn` | `the entry could not be read at the server start` | none per schedule; the one notification of section 5 |

## 5. Notification `waiting_entries_lost`

| Field | Value |
|---|---|
| `agent_id` | null |
| `agent_name` | empty |
| `event` | `waiting_entries_lost` |
| `detail` | `<n> waiting entries could not be read at the server start.`, `1 waiting entry could not be read at the server start.` for one, or `An unknown number of waiting entries could not be read at the server start.` when the table could not be read at all; then, when runs were lost, ` Lost schedule runs: <name>, <name>.` (names sorted, each once) |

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
