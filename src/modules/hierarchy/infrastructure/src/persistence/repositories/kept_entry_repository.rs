// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, Origin, QueuedRename, QueuedTask, QuotedAnswer, Sender,
    WaitingDirective,
};
use hierarchy_application::common::ports::{
    KeptEntryStore, KeptLoad, KeptRow, KeptRowKey, LostRow,
};
use hierarchy_domain::{EntryId, ReportKind, validate_directive_text};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};
use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Deserializer, Serialize};

/// The format version of the `body` column. A row of another version is
/// unreadable (0063 data model).
const BODY_VERSION: u32 = 1;

const ACTOR_USER: &str = "user";
const ACTOR_OFFICE: &str = "office";
const ACTOR_AGENT_PREFIX: &str = "agent:";
const ACTOR_SCHEDULE_PREFIX: &str = "schedule:";

/// The next place of the office-wide order of entries.
const NEXT_SEQ: &str = "(SELECT COALESCE(MAX(seq), 0) + 1 FROM hierarchy_kept_entries)";

/// `PRAGMA wal_checkpoint` answers `busy = 1` when a reader kept it from
/// finishing.
const CHECKPOINT_BUSY: i64 = 1;

/// SQLite storage of the waiting entries that outlive a restart (0063), in
/// the one database the host opened.
pub struct KeptEntryRepository {
    connection: Arc<Mutex<Connection>>,
}

impl KeptEntryRepository {
    #[must_use]
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }

    fn locked<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, String> {
        // A panic in another call leaves SQLite itself consistent, so a
        // poisoned lock is safe to reuse.
        let mut connection = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        work(&mut connection).map_err(|error| error.to_string())
    }
}

#[derive(Serialize, Deserialize)]
struct Body {
    v: u32,
    version: u32,
    sender: SenderBody,
    sender_name: String,
    text: String,
    accepted_wall: i64,
    from_temp: bool,
    origin: OriginBody,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SenderBody {
    Agent { id: String },
    Schedule { id: String },
    Person,
    Office,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum OriginBody {
    Directive,
    Report {
        text: String,
        report_kind: String,
    },
    Objective {
        by: String,
    },
    EndNotice {
        text: String,
    },
    OfficeNotice {
        text: String,
    },
    StartupReport {
        text: String,
    },
    Scheduled {
        run_id: i64,
        objective: bool,
    },
    TaskDirective {
        task_id: String,
        name: String,
        delivery_id: String,
    },
    Answer(Box<AnswerBody>),
    References,
    MemoryReview,
    BriefingUpdate,
    SessionRename {
        run_id: String,
        is_second_try: bool,
    },
}

#[derive(Serialize, Deserialize)]
struct AnswerBody {
    #[serde(deserialize_with = "required_option")]
    quoted: Option<QuotedBody>,
    session: String,
    item_state: ItemStateBody,
}

#[derive(Serialize, Deserialize)]
struct QuotedBody {
    report_id: String,
    kind: String,
    at: i64,
    quote: String,
}

#[derive(Serialize, Deserialize)]
struct ItemStateBody {
    #[serde(deserialize_with = "required_option")]
    report_id: Option<String>,
    event_id: String,
}

/// Reads a field that may be null but may not be missing: serde alone reads
/// a missing optional field as none, and the row must then be unreadable.
fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

impl SenderBody {
    fn from_sender(sender: Sender) -> Self {
        match sender {
            Sender::Agent(agent) => Self::Agent {
                id: agent.as_uuid_text(),
            },
            Sender::Schedule(schedule) => Self::Schedule {
                id: schedule.as_uuid_text(),
            },
            Sender::Person => Self::Person,
            Sender::Office => Self::Office,
        }
    }

    fn to_sender(&self) -> Option<Sender> {
        match self {
            Self::Agent { id } => AgentId::from_uuid_text(id).map(Sender::Agent),
            Self::Schedule { id } => ScheduleId::from_uuid_text(id).map(Sender::Schedule),
            Self::Person => Some(Sender::Person),
            Self::Office => Some(Sender::Office),
        }
    }
}

impl OriginBody {
    fn from_origin(origin: &Origin) -> Self {
        match origin {
            Origin::Directive => Self::Directive,
            Origin::Report { text, kind } => Self::Report {
                text: text.clone(),
                report_kind: kind.as_str().to_owned(),
            },
            Origin::Objective { by } => Self::Objective {
                by: actor_text(*by),
            },
            Origin::EndNotice { text } => Self::EndNotice { text: text.clone() },
            Origin::OfficeNotice { text } => Self::OfficeNotice { text: text.clone() },
            Origin::StartupReport { text } => Self::StartupReport { text: text.clone() },
            Origin::Scheduled { run_id, objective } => Self::Scheduled {
                run_id: *run_id,
                objective: *objective,
            },
            Origin::TaskDirective(task) => Self::TaskDirective {
                task_id: task.task_id.clone(),
                name: task.name.clone(),
                delivery_id: task.delivery_id.clone(),
            },
            Origin::Answer(answer) => Self::Answer(Box::new(AnswerBody {
                quoted: answer.quoted.as_ref().map(|quoted| QuotedBody {
                    report_id: quoted.report_id.clone(),
                    kind: quoted.kind.as_str().to_owned(),
                    at: quoted.at.as_unix_millis(),
                    quote: quoted.quote.clone(),
                }),
                session: answer.session.clone(),
                item_state: ItemStateBody {
                    report_id: answer.item_state.report_id.clone(),
                    event_id: answer.item_state.event_id.clone(),
                },
            })),
            Origin::References => Self::References,
            Origin::MemoryReview => Self::MemoryReview,
            Origin::BriefingUpdate => Self::BriefingUpdate,
            Origin::SessionRename(rename) => Self::SessionRename {
                run_id: rename.run_id.clone(),
                is_second_try: rename.is_second_try,
            },
        }
    }

    fn to_origin(&self) -> Option<Origin> {
        Some(match self {
            Self::Directive => Origin::Directive,
            Self::Report { text, report_kind } => Origin::Report {
                text: text.clone(),
                kind: ReportKind::from_wire(report_kind).ok()?,
            },
            Self::Objective { by } => Origin::Objective {
                by: parse_actor(by)?,
            },
            Self::EndNotice { text } => Origin::EndNotice { text: text.clone() },
            Self::OfficeNotice { text } => Origin::OfficeNotice { text: text.clone() },
            Self::StartupReport { text } => Origin::StartupReport { text: text.clone() },
            Self::Scheduled { run_id, objective } => Origin::Scheduled {
                run_id: *run_id,
                objective: *objective,
            },
            Self::TaskDirective {
                task_id,
                name,
                delivery_id,
            } => Origin::TaskDirective(QueuedTask {
                task_id: task_id.clone(),
                name: name.clone(),
                delivery_id: delivery_id.clone(),
            }),
            Self::Answer(answer) => Origin::Answer(AnswerEntry {
                quoted: match &answer.quoted {
                    Some(body) => Some(body.to_quoted()?),
                    None => None,
                },
                session: answer.session.clone(),
                item_state: AnswerItemState {
                    report_id: answer.item_state.report_id.clone(),
                    event_id: answer.item_state.event_id.clone(),
                },
            }),
            Self::References => Origin::References,
            Self::MemoryReview => Origin::MemoryReview,
            Self::BriefingUpdate => Origin::BriefingUpdate,
            Self::SessionRename {
                run_id,
                is_second_try,
            } => Origin::SessionRename(QueuedRename {
                run_id: run_id.clone(),
                is_second_try: *is_second_try,
            }),
        })
    }
}

impl QuotedBody {
    fn to_quoted(&self) -> Option<QuotedAnswer> {
        Some(QuotedAnswer {
            report_id: self.report_id.clone(),
            kind: ReportKind::from_wire(&self.kind).ok()?,
            at: Timestamp::from_unix_millis(self.at),
            quote: self.quote.clone(),
        })
    }
}

fn actor_text(actor: Actor) -> String {
    match actor {
        Actor::User => ACTOR_USER.to_owned(),
        Actor::Office => ACTOR_OFFICE.to_owned(),
        Actor::Agent(agent) => format!("{ACTOR_AGENT_PREFIX}{}", agent.as_uuid_text()),
        Actor::Schedule(schedule) => {
            format!("{ACTOR_SCHEDULE_PREFIX}{}", schedule.as_uuid_text())
        }
    }
}

fn parse_actor(text: &str) -> Option<Actor> {
    match text {
        ACTOR_USER => return Some(Actor::User),
        ACTOR_OFFICE => return Some(Actor::Office),
        _ => {}
    }
    if let Some(agent) = text.strip_prefix(ACTOR_AGENT_PREFIX) {
        return AgentId::from_uuid_text(agent).map(Actor::Agent);
    }
    let schedule = text.strip_prefix(ACTOR_SCHEDULE_PREFIX)?;
    ScheduleId::from_uuid_text(schedule).map(Actor::Schedule)
}

/// The run and the delivery that an origin keeps in columns of their own.
fn origin_links(origin: &Origin) -> (Option<i64>, Option<&str>) {
    match origin {
        Origin::Scheduled { run_id, .. } => (Some(*run_id), None),
        Origin::TaskDirective(task) => (None, Some(task.delivery_id.as_str())),
        Origin::Directive
        | Origin::Report { .. }
        | Origin::Objective { .. }
        | Origin::EndNotice { .. }
        | Origin::OfficeNotice { .. }
        | Origin::StartupReport { .. }
        | Origin::Answer(_)
        | Origin::References
        | Origin::MemoryReview
        | Origin::BriefingUpdate
        | Origin::SessionRename(_) => (None, None),
    }
}

/// The origins that a server restart drops: the startup report is made again
/// by each start (0088/D7), and a restart ends every review (0101/D8).
const fn is_not_kept(origin: &Origin) -> bool {
    matches!(origin, Origin::StartupReport { .. } | Origin::MemoryReview)
}

fn encode_body(entry: &WaitingDirective) -> Result<String, String> {
    let body = Body {
        v: BODY_VERSION,
        version: entry.version,
        sender: SenderBody::from_sender(entry.sender),
        sender_name: entry.sender_name.clone(),
        text: entry.text.clone(),
        accepted_wall: entry.accepted_wall.as_unix_millis(),
        from_temp: entry.from_temp,
        origin: OriginBody::from_origin(&entry.origin),
    };
    serde_json::to_string(&body).map_err(|error| error.to_string())
}

/// What one stored row reads as.
#[allow(
    clippy::large_enum_variant,
    reason = "a row is read once per start and moved on; boxing it would only add an allocation"
)]
enum StoredRow {
    Readable(KeptRow),
    Lost(LostRow),
}

fn read_stored_row(row: &Row<'_>) -> StoredRow {
    match parse_row(row) {
        Some(kept) => StoredRow::Readable(kept),
        None => StoredRow::Lost(read_lost_row(row)),
    }
}

/// Every rule of 0063 data-model "unreadable": `None` for a row that breaks
/// one. It never panics on a row.
fn parse_row(row: &Row<'_>) -> Option<KeptRow> {
    let entry_id = EntryId::from_uuid_text(&row.get::<_, String>("entry_id").ok()?)?;
    let target = AgentId::from_uuid_text(&row.get::<_, String>("target_id").ok()?)?;
    let run_id: Option<i64> = row.get("run_id").ok()?;
    let delivery_id: Option<String> = row.get("delivery_id").ok()?;
    let typing_begun = row.get::<_, i64>("typing_begun").ok()? != 0;
    let counted_ms = u64::try_from(row.get::<_, i64>("counted_ms").ok()?).ok()?;
    let kept_since: Option<i64> = row.get("kept_since").ok()?;
    let body: Body = serde_json::from_str(&row.get::<_, String>("body").ok()?).ok()?;

    if body.v != BODY_VERSION || validate_directive_text(&body.text).is_err() {
        return None;
    }
    let origin = body.origin.to_origin()?;
    let sender = body.sender.to_sender()?;
    // The person sends an answer or a references message and the office sends
    // its notice, nothing else, and no agent sends any of them, so a row
    // cannot get their exemptions (0055 and 0091 data models, 0074 D4).
    let is_person_origin = matches!(
        origin,
        Origin::Answer(_) | Origin::References | Origin::MemoryReview | Origin::OfficeNotice { .. }
    );
    // The person and an agent both rename a session (0102/FR-001).
    let is_person_allowed = is_person_origin || origin.rename().is_some();
    let is_person = sender == Sender::Person;
    if (is_person && !is_person_allowed) || (!is_person && is_person_origin) {
        return None;
    }
    if origin_links(&origin) != (run_id, delivery_id.as_deref()) {
        return None;
    }
    let accepted_wall = Timestamp::from_unix_millis(body.accepted_wall);
    Some(KeptRow {
        entry: WaitingDirective {
            entry_id,
            version: body.version,
            sender,
            sender_name: body.sender_name,
            target,
            text: body.text,
            // The steady clock does not survive a restart, so the count
            // starts paused; the start step lets it run (0063/D5).
            counted: Duration::from_millis(counted_ms),
            count_from: None,
            kept_since: kept_since.map(Timestamp::from_unix_millis),
            accepted_wall,
            origin,
            from_temp: body.from_temp,
            typing_begun,
        },
        typing_begun,
        counted: Duration::from_millis(counted_ms),
        kept_since: kept_since.map(Timestamp::from_unix_millis),
    })
}

/// The columns of an unreadable row that still read, so the start can settle
/// its run and its delivery.
fn read_lost_row(row: &Row<'_>) -> LostRow {
    LostRow {
        rowid: row.get("rowid").unwrap_or(0),
        entry_id: row.get("entry_id").ok(),
        target: row
            .get::<_, String>("target_id")
            .ok()
            .and_then(|text| AgentId::from_uuid_text(&text)),
        run_id: row.get::<_, Option<i64>>("run_id").ok().flatten(),
        delivery_id: row.get::<_, Option<String>>("delivery_id").ok().flatten(),
    }
}

fn expect_one_row(changed: usize) -> rusqlite::Result<()> {
    if changed == 1 {
        return Ok(());
    }
    Err(rusqlite::Error::StatementChangedRows(changed))
}

fn duration_millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

fn insert_row(
    connection: &Connection,
    entry: &WaitingDirective,
    body: &str,
    seq: Option<i64>,
) -> rusqlite::Result<()> {
    let (run_id, delivery_id) = origin_links(&entry.origin);
    connection
        .execute(
            &format!(
                "INSERT INTO hierarchy_kept_entries \
                 (entry_id, target_id, seq, run_id, delivery_id, body) \
                 VALUES (?1, ?2, COALESCE(?3, {NEXT_SEQ}), ?4, ?5, ?6)"
            ),
            params![
                entry.entry_id.as_uuid_text(),
                entry.target.as_uuid_text(),
                seq,
                run_id,
                delivery_id,
                body
            ],
        )
        .map(|_| ())
}

impl KeptEntryStore for KeptEntryRepository {
    fn insert(&self, entry: &WaitingDirective) -> Result<(), String> {
        let body = encode_body(entry)?;
        self.locked(|connection| insert_row(connection, entry, &body, None))
    }

    fn insert_at_head(&self, entry: &WaitingDirective) -> Result<(), String> {
        let body = encode_body(entry)?;
        self.locked(|connection| {
            let transaction = connection.transaction()?;
            let first_waiting: Option<i64> = transaction.query_row(
                "SELECT MIN(seq) FROM hierarchy_kept_entries \
                 WHERE target_id = ?1 AND typing_begun = 0",
                params![entry.target.as_uuid_text()],
                |row| row.get(0),
            )?;
            // The order has no gap to put a row in, so the rows from the
            // first waiting one on move up by one.
            if let Some(seq) = first_waiting {
                transaction.execute(
                    "UPDATE hierarchy_kept_entries SET seq = seq + 1 WHERE seq >= ?1",
                    params![seq],
                )?;
            }
            insert_row(&transaction, entry, &body, first_waiting)?;
            transaction.commit()
        })
    }

    fn replace(&self, old: EntryId, new: &WaitingDirective) -> Result<(), String> {
        let body = encode_body(new)?;
        self.locked(|connection| {
            let transaction = connection.transaction()?;
            let seq: i64 = transaction.query_row(
                "SELECT seq FROM hierarchy_kept_entries WHERE entry_id = ?1",
                params![old.as_uuid_text()],
                |row| row.get(0),
            )?;
            transaction.execute(
                "DELETE FROM hierarchy_kept_entries WHERE entry_id = ?1",
                params![old.as_uuid_text()],
            )?;
            insert_row(&transaction, new, &body, Some(seq))?;
            transaction.commit()
        })
    }

    fn mark_typing(&self, entry_id: EntryId, begun: bool) -> Result<(), String> {
        self.locked(|connection| {
            connection
                .execute(
                    "UPDATE hierarchy_kept_entries SET typing_begun = ?2 WHERE entry_id = ?1",
                    params![entry_id.as_uuid_text(), i64::from(begun)],
                )
                .and_then(expect_one_row)
        })
    }

    fn update_body(&self, entry: &WaitingDirective) -> Result<(), String> {
        let body = encode_body(entry)?;
        self.locked(|connection| {
            connection
                .execute(
                    "UPDATE hierarchy_kept_entries SET body = ?2 WHERE entry_id = ?1",
                    params![entry.entry_id.as_uuid_text(), body],
                )
                .and_then(expect_one_row)
        })
    }

    fn remove(&self, entry_id: EntryId) -> Result<(), String> {
        self.locked(|connection| {
            connection
                .execute(
                    "DELETE FROM hierarchy_kept_entries WHERE entry_id = ?1",
                    params![entry_id.as_uuid_text()],
                )
                .map(|_| ())
        })
    }

    fn remove_all(&self, entry_ids: &[EntryId]) -> Result<(), String> {
        let keys: Vec<KeptRowKey> = entry_ids
            .iter()
            .map(|entry_id| KeptRowKey::EntryId(entry_id.as_uuid_text()))
            .collect();
        self.remove_raw(&keys)
    }

    fn remove_raw(&self, keys: &[KeptRowKey]) -> Result<(), String> {
        self.locked(|connection| {
            let transaction = connection.transaction()?;
            for key in keys {
                match key {
                    KeptRowKey::EntryId(entry_id) => transaction.execute(
                        "DELETE FROM hierarchy_kept_entries WHERE entry_id = ?1",
                        params![entry_id],
                    )?,
                    KeptRowKey::RowId(rowid) => transaction.execute(
                        "DELETE FROM hierarchy_kept_entries WHERE rowid = ?1",
                        params![rowid],
                    )?,
                };
            }
            transaction.commit()
        })
    }

    fn save_counts(&self, counts: &[(EntryId, Duration)]) -> Result<(), String> {
        self.locked(|connection| {
            let transaction = connection.transaction()?;
            for (entry_id, counted) in counts {
                transaction.execute(
                    "UPDATE hierarchy_kept_entries SET counted_ms = ?2 WHERE entry_id = ?1",
                    params![entry_id.as_uuid_text(), duration_millis(*counted)],
                )?;
            }
            transaction.commit()
        })
    }

    fn runs_again(&self, target: AgentId) -> Result<(), String> {
        self.locked(|connection| {
            connection
                .execute(
                    "UPDATE hierarchy_kept_entries SET kept_since = NULL WHERE target_id = ?1",
                    params![target.as_uuid_text()],
                )
                .map(|_| ())
        })
    }

    fn load(&self) -> Result<KeptLoad, String> {
        self.locked(|connection| {
            let mut statement = connection.prepare(
                "SELECT rowid, entry_id, target_id, run_id, delivery_id, typing_begun, \
                 counted_ms, kept_since, body \
                 FROM hierarchy_kept_entries ORDER BY target_id, seq",
            )?;
            let mut rows = statement.query([])?;
            let mut load = KeptLoad {
                readable: Vec::new(),
                unreadable: Vec::new(),
            };
            let mut not_kept = Vec::new();
            while let Some(row) = rows.next()? {
                match read_stored_row(row) {
                    StoredRow::Readable(kept) if is_not_kept(&kept.entry.origin) => {
                        not_kept.push(kept.entry.entry_id.as_uuid_text());
                    }
                    StoredRow::Readable(kept) => load.readable.push(kept),
                    StoredRow::Lost(lost) => load.unreadable.push(lost),
                }
            }
            drop(rows);
            drop(statement);
            for entry_id in not_kept {
                connection.execute(
                    "DELETE FROM hierarchy_kept_entries WHERE entry_id = ?1",
                    params![entry_id],
                )?;
            }
            Ok(load)
        })
    }

    fn stamp_kept_since(&self, now: Timestamp) -> Result<(), String> {
        self.locked(|connection| {
            connection
                .execute(
                    "UPDATE hierarchy_kept_entries SET kept_since = ?1 WHERE kept_since IS NULL",
                    params![now.as_unix_millis()],
                )
                .map(|_| ())
        })
    }

    fn clear(&self) -> Result<(), String> {
        self.locked(|connection| {
            let transaction = connection.transaction()?;
            transaction.execute("DELETE FROM hierarchy_kept_entries", [])?;
            transaction.commit()
        })
    }

    fn checkpoint_log(&self) -> Result<(), String> {
        let busy: i64 = self.locked(|connection| {
            connection.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        })?;
        if busy == CHECKPOINT_BUSY {
            return Err("a reader kept the write log from truncating".to_owned());
        }
        Ok(())
    }
}
