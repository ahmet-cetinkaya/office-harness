# Interfaces: Usage per agent (0054)

Names are the target names; T1 may rename a field only where research C1 to C13 finds a different fact, and then updates this file in the same commit.

## 1 Office settings file

Today `settings_file_text(port, session_id)` builds `{"hooks": {...}}`. T5 replaces it with one builder that later changes extend instead of rewriting the text:

```rust
pub struct OfficeSettingsFile {
    /// One entry per CLI hook event: the event name and its hook objects.
    pub hooks: Vec<(String, Vec<serde_json::Value>)>,
    /// The `statusLine` object, when FR-002 adds one.
    pub status_line: Option<serde_json::Value>,
}
impl OfficeSettingsFile {
    pub fn text(&self) -> String;
}
```

- 0024 fills `hooks` with its six status events. 0056 appends its tool hook events to the same vector (its MODIFIED 0024/FR-002). `text` merges entries with the same event name into one array, so an appended event never makes a duplicate JSON key. Nothing else may be added without a change that modifies 0024/FR-002.
- `status_line` is `{"type": "command", "command": <helper command>, "padding": <copied>, "refreshInterval": <copied>, "hideVimModeIndicator": <copied>}`. Each optional field is copied from the person's user `statusLine` only when it has the documented type (number, number at least 1, boolean); otherwise it is left out. With no user status line, the object has only `type` and `command`, and the helper prints nothing.
- The `command` text per OS: on Linux and macOS the binary path in POSIX single quotes (each `'` inside written as `'\''`), then the arguments, which are only digits, a UUID, and base64url; on Windows the form for the shell that research C1 finds the CLI uses, which is Git Bash (bundle text, hands-on pending CI): single-quoted path with forward slashes. A PowerShell form (`& '<path>'` with `''` for a quote inside, in a form that waits for the program) is unproven by T1 and stays unused until CI proves it. An OS whose form T1 cannot prove, and every OS that the switch of D7 has not turned on, gets no `statusLine` (OD-5, OD-14, OD-18).

## 2 Status line helper

```
office-harnessd status-line <port> <office session id> [<person command, base64url without padding>]
```

- Reads the whole standard input (at most 1 MiB, then it stops reading and passes what it has). When it fits in 64 KiB, posts it to `http://127.0.0.1:<port>/v1/status-line/<office session id>` with `Content-Type: application/json` and `Authorization: Bearer <OFFICE_HARNESS_HOOK_SECRET>`, with a total budget of 500 ms. A larger input, a missing variable, or a failed post is silent: nothing on standard output or standard error, and the person's command still runs.
- When the third argument is present, decodes it and runs it with the shell rule of research C1 (on Linux `/bin/sh -c <command>`, as the CLI does, in its own process group; on Windows Git Bash with `CREATE_NO_WINDOW`), with the same standard input bytes, the CLI's environment, and the CLI's working folder, at the same time as the post. Its standard output goes to the helper's standard output unchanged, its standard error is dropped, the helper closes its standard output when the child's ends (on Unix; on Windows when the helper exits), waits for the post at most until its 500 ms budget, and exits with the child's exit code. With no third argument the helper prints nothing and exits 0.
- The CLI ends a status line run that is still running by sending `SIGTERM` to the run's process group when the next run starts, and at its own exit (research C3). The helper is that run, so the next bullet is what keeps its child from outliving it.
- Child cleanup (D7, OD-15): on Unix, `SIGTERM`, `SIGINT`, or `SIGHUP` to the helper goes on to the child's process group as the same signal (`killpg`), with the handlers installed before the child starts; on every OS a failed write to the helper's standard output closes the child's pipe, so the child's next write fails with `EPIPE`. In both cases the helper waits for the child and never ends it with `SIGKILL` or `taskkill`, so the child ends as under the CLI alone. A forced end of the helper leaves the child to end by itself.
- The helper never writes a file and never logs the input.
- base64url keeps the command text out of every shell's quoting rules; the settings file is owner-only (0024/FR-002).

## 3 Reading interface for 0056 and 0065

Host port in `src/modules/usage/application/src/common/interfaces/usage_readings.rs`. 0054 implements it in the host; 0056 and 0065 only consume it and add no second reader of records or status line data.

```rust
/// One plan: the CLI and its configuration folder (Terms, Plan).
pub struct PlanKey { pub cli: String, pub folder: PathBuf }

/// The reading state of one running session.
pub enum ReadingState {
    /// The session has a source and its last read was good.
    Counting,
    /// The last good numbers stay; the reason says why newer ones are missing (FR-003).
    Stale { reason: NoReading },
    /// The session has no source of usage readings (FR-001 last clause).
    NoSource { reason: NoReading },
}

/// The reasons of contracts section 5, as codes. A later code adds a variant.
pub enum NoReading { /* one variant per code */ }

pub struct SessionUsage {
    pub agent_id: AgentId,
    pub session_id: String,            // office session id as text: the module does not know the agent module's id type
    pub plan: Option<PlanKey>,
    pub started_at: Timestamp,
    pub counted: u64,
    pub cache_read: u64,
    pub state: ReadingState,
    pub read_at: Option<Timestamp>,    // time of the last good read
    pub context: ContextReading,
    /// Set when the newest status line answer had a form the office does not
    /// know, so `context` still shows the last good share.
    pub context_reason: Option<NoReading>,
}

pub enum ContextReading {
    Share { percent: f64, at: Timestamp },
    None { reason: NoReading },
}

/// One counted model call, or the change of an already counted call by its later entry.
pub struct CountedCall { pub at: Timestamp, pub counted_delta: i64, pub cache_read_delta: i64 }

/// The parsed status line data of one session. 0054 reads `context_share`;
/// 0065 adds its plan window fields to this struct and to its parser,
/// `read_status_line`, and to nothing else. 0054 ignores `UnknownForm` in
/// every field that it does not own, so a bad 0065 field never changes the
/// context share, the reading state, or `counted_since`.
pub struct StatusLineData {
    pub cli_session_id: Option<String>,
    /// Absent, present, or present in a form the office does not know,
    /// per field, so one bad field never hides another.
    pub context_share: Field<f64>,
}
pub enum Field<T> { Absent, Value(T), UnknownForm }

pub enum UsageChange {
    Calls { agent_id: AgentId, session_id: String, calls: Vec<CountedCall> },
    State { agent_id: AgentId, session_id: String, state: ReadingState },
    StatusLine { agent_id: AgentId, session_id: String, plan: Option<PlanKey>, data: StatusLineData, received_at: Timestamp },
    SessionEnded { agent_id: AgentId, session_id: String },
}

pub trait UsageListener: Send + Sync {
    /// Called on the usage worker thread, in order, after the change is stored.
    /// Must not block: a listener queues its own work.
    fn usage_changed(&self, change: &UsageChange);
}

pub trait UsageReadings: Send + Sync {
    /// The current session of the agent, or `None` when it has no running session.
    fn session_usage(&self, agent_id: AgentId) -> Option<SessionUsage>;
    /// The counted tokens of the agent timed in `[since, now]`, over all its
    /// sessions since the server started, from the in-memory calls of the last
    /// 2 hours; `Ok(0)` when it ran no session in that time; `Err` with the
    /// reason only while its current session runs and is not `Counting`.
    /// `since` older than 2 hours is clamped.
    fn counted_since(&self, agent_id: AgentId, since: Timestamp) -> Result<u64, NoReading>;
    /// The plan of each running `claude` session, with or without a source.
    fn session_plans(&self) -> Vec<(AgentId, PlanKey)>;
    /// The plan of the last `claude` session of each existing agent, running or not
    /// (from `usage_agent_plans`, kept in memory; retention keeps it, an agent delete removes it).
    fn agent_plans(&self) -> Vec<(AgentId, PlanKey)>;
    /// Adds a listener; listeners are added at bootstrap only.
    fn subscribe(&self, listener: Arc<dyn UsageListener>);
}
```

Use by the later changes, for their plans to check against:

- 0056 token speed: `counted_since(agent, now - 60 min)` on its own tick, and `UsageChange::State` for "token speed not counted: <reason>" (its FR-001 and edge row). The 2-hour memory covers its 60-minute window.
- 0065 plan readings: `UsageChange::StatusLine` with `plan` and its added `Field` values of `StatusLineData`; `session_plans`, `agent_plans`, and `SessionUsage.context` (`None { reason }`) for its FR-001 and FR-005. Its plan window rows go into its own `usage_` table in the same ledger, referencing `usage_plans` with `ON DELETE RESTRICT`.
- Both modify 0024 requirements that 0054 modifies: the living spec merge of 0054 lands first and they copy its text, as their specs already do.

## 4 Status line route

`POST /v1/status-line/{session}`: the same checks and order as `/v1/hook/{session}` (`take_hook_report`: loopback host header, JSON content type, bearer secret through `HookSecretStore::authorize`, the shared 50 per second window of the session with a cap of 5 status line bodies per second inside it (OD-16), body at most 64 KiB), the same answers (empty `200` taken, empty `404` refused) and the same log line. The body goes to `read_status_line`, which keeps `session_id` (only in the form of D4) and `context_window.used_percentage` (absent or `null` is `Absent`; a number from 0 to 100 is `Value`; anything else is `UnknownForm`), and drops every other field.

The status hook route keeps its answers. `read_report_body` also keeps `session_id` of the body in the form of D4, for main-session reports only (`agent_id` absent or null).

## 5 Reason codes and texts

Server code, then the text after "no reading: " that the desktop shows.

| Code | Text | Spec |
|---|---|---|
| `cli_unsupported` | the office reads no usage data from this CLI yet | FR-001 |
| `no_settings_file` | the session runs without the office settings file (`<0024/FR-019 reason>`) | FR-001, US1 sc. 4 |
| `hook_status_off` | the hook status is off | FR-001 |
| `not_yet` | no reading yet | Edge row |
| `unknown_form` | the usage data has a form the office does not know | FR-003 |
| `record_check_failed` | the conversation record fails a check of the office | FR-001 |
| `record_unreadable` | the conversation record cannot be read | FR-003 |
| `managed_status_line` | the status line is set by managed settings | FR-002 |
| `project_status_line` | the status line is set by the project settings | FR-002 |
| `project_settings_unreadable` | the project settings cannot be read | FR-002 |
| `no_status_line_data` | the CLI sends no status line data to the office, for example because managed settings set the status line | FR-002 |
| `status_line_off_on_system` | the office takes no status line data on this system yet | OD-18, Deviation recorded by T10 |
| `usage_not_stored` | the office cannot store the usage of this session | FR-003, D10a |

`no_settings_file` carries the 0024 note text (`HookPlan.note`) as `detail`. No reason carries any content of a CLI file, and no parse error text.

## 6 Wire

Person requests (not in `ALLOWED_REQUESTS`, so an agent request is refused and recorded by the existing path):

- `usage.list { period: "hours6" | "today" | "days7" | "days30" }` answers `{ period_start, total: { counted, cache_read }, uncounted_agents, rows: [ { agent_id, name, deleted, plan: { cli, folder } | null, counted, cache_read, share_percent, partial, reason: { code, detail } | null } ] }`, rows already in FR-005 order. `share_percent` is a number with one decimal, 0 while the total is 0.
- `usage.agent { agent_id }` answers `{ session: { started_at, counted, cache_read, read_at, state: "counting" | "stale" | "no_source", reason, context: { percent, at } | null, context_reason } | null, days: [ { date: "YYYY-MM-DD", counted, cache_read } ] }`, days newest first, only days with use, last 30 local days.

Event: `usage.changed { agent_id }`, at most one per agent per second, after a change is stored. A window re-reads the request it shows.

## 7 Desktop texts

- Safety group, section heading "Usage". Period select label "Period", options "Last 6 clock hours", "Today", "Last 7 days", "Last 30 days".
- Table caption "Tokens per agent"; columns "Agent", "Plan", "Counted tokens", "Cache reads", "Share". First row "Office total". Under the table: "<n> agents without a reading are not counted." (when n > 0) and "Tokens of the CLI's helper sub-agents are not counted."
- A deleted agent: "<name> (deleted)". A partial row: "some sessions had no reading". Empty: "No usage in this period."
- Details tab, section heading "Usage": "This session: <n> counted tokens, <n> cache reads (read at HH:MM)", "Context: <n> % (at HH:MM)", then the days list "<date>: <n> counted tokens, <n> cache reads". Empty: "No usage yet."
- Every number has its unit as text; "no reading: <text>" is text.
