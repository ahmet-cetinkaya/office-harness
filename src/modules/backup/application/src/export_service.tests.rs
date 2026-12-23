// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;
use std::time::Duration;

use backup_domain::{
    Agent, AgentRole, Card, CardColumn, FORMAT_VERSION, Link, Maker, NewTemp, OfficeDocument,
    Project, Repeat, RepeatKind, Schedule, Target, Task, TaskSession, Team, Template, TemplateKind,
    read,
};
use serde_json::json;

use super::*;
use crate::ports::OfficeRead;
use crate::slots::SLOT_LIFETIME;
use crate::slots::tests::FakeClock;

struct FakeSnapshot {
    document: Mutex<OfficeDocument>,
    environment_values_emptied: usize,
}

impl OfficeSnapshot for FakeSnapshot {
    fn read(&self) -> Result<OfficeRead, BackupError> {
        Ok(OfficeRead {
            document: self.document.lock().unwrap().clone(),
            environment_values_emptied: self.environment_values_emptied,
        })
    }
}

#[derive(Default)]
struct CountingRecorder {
    recorded: Mutex<Vec<Counts>>,
}

impl BackupRecorder for CountingRecorder {
    fn record_export(&self, counts: &Counts) -> Result<(), BackupError> {
        self.recorded.lock().unwrap().push(counts.clone());
        Ok(())
    }

    fn record_import_refused(&self, _reason: &str) -> Result<(), BackupError> {
        unreachable!("an export never records a refused import")
    }
}

struct Fixture {
    service: ExportService,
    recorder: Arc<CountingRecorder>,
    clock: Arc<FakeClock>,
}

fn fixture(document: OfficeDocument, environment_values_emptied: usize) -> Fixture {
    let recorder = Arc::new(CountingRecorder::default());
    let clock = FakeClock::new();
    let snapshot = Arc::new(FakeSnapshot {
        document: Mutex::new(document),
        environment_values_emptied,
    });
    Fixture {
        service: ExportService::new(snapshot, recorder.clone(), clock.clone()),
        recorder,
        clock,
    }
}

fn agent(reference: &str, name: &str) -> Agent {
    Agent {
        reference: reference.to_owned(),
        name: name.to_owned(),
        command: "claude".to_owned(),
        working_folder: None,
        project: None,
        role: Some(AgentRole::Member),
        parent: Link::None,
        team: None,
        created_at: 1,
        flags: Vec::new(),
        startup_prompt: None,
        env_names: Vec::new(),
        holds: Vec::new(),
        archive: None,
        worktree_branch: None,
    }
}

fn schedule(name: &str, target: Target, maker: Maker) -> Schedule {
    Schedule {
        name: name.to_owned(),
        text: "go".to_owned(),
        target,
        repeat: Repeat {
            kind: RepeatKind::Daily,
            date: None,
            time: Some("09:00".to_owned()),
            days: None,
            hours: None,
        },
        maker,
    }
}

fn office_with_every_kind() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.projects.push(Project {
        reference: "p1".to_owned(),
        name: "Site".to_owned(),
        folder: "/work/site".to_owned(),
    });
    document.agents.push(agent("a1", "Lead"));
    document.agents.push(agent("a2", "Member"));
    document.teams.push(Team {
        reference: "t1".to_owned(),
        name: "Core".to_owned(),
        project: Some("p1".to_owned()),
        lead: Some("a1".to_owned()),
        members: vec!["a2".to_owned()],
        created_at: 2,
    });
    document.templates.push(Template {
        kind: TemplateKind::Agent,
        name: "Reviewer".to_owned(),
        body: json!({"command": "claude"}),
    });
    document.schedules.push(schedule(
        "Morning",
        Target::Agent(Link::Ref("a1".to_owned())),
        Maker::Person(true),
    ));
    document.cards.push(Card {
        title: "Fix".to_owned(),
        note: "later".to_owned(),
        column: CardColumn::Todo,
        order: 0,
        project: Some("p1".to_owned()),
        assignee: Link::Ref("a2".to_owned()),
    });
    document.tasks.push(Task {
        task_id: "task-1".to_owned(),
        name: "Release".to_owned(),
        first_sent_at: 3,
    });
    document.task_sessions.push(TaskSession {
        agent: Link::Ref("a1".to_owned()),
        task_id: "task-1".to_owned(),
        session_name: "one".to_owned(),
        name_in_cli: true,
        started_at: 4,
        last_used_at: 5,
        last_text: None,
    });
    document.refresh_counts();
    document
}

fn whole_text(service: &ExportService, export_id: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for index in 0.. {
        let chunk = service.chunk(export_id, index).unwrap();
        bytes.extend(chunk.data);
        if chunk.last {
            break;
        }
    }
    bytes
}

#[test]
fn the_file_holds_each_carried_kind_and_the_version() {
    let office = office_with_every_kind();
    let fixture = fixture(office.clone(), 0);
    let prepared = fixture.service.prepare().unwrap();
    let document = read(&whole_text(&fixture.service, &prepared.export_id)).unwrap();
    assert_eq!(document.version, FORMAT_VERSION);
    assert_eq!(document, office);
    assert_eq!(prepared.counts, office.counts);
}

#[test]
fn links_that_are_not_carried_stay_with_their_names() {
    let mut office = office_with_every_kind();
    let lost = |name: &str| Link::NotCarried(name.to_owned());
    office.cards[0].assignee = lost("a temp");
    office.task_sessions[0].agent = lost("a deleted agent");
    office.schedules.push(schedule(
        "Nightly",
        Target::NewTemp(NewTemp {
            parent: lost("a deleted agent"),
            command: "claude".to_owned(),
            working_folder: None,
            own_worktree: false,
        }),
        Maker::Agent(lost("a deleted agent")),
    ));
    office.agents[1].parent = lost("a deleted lead");
    office.refresh_counts();
    let fixture = fixture(office.clone(), 0);
    let prepared = fixture.service.prepare().unwrap();
    let document = read(&whole_text(&fixture.service, &prepared.export_id)).unwrap();
    assert_eq!(document, office);
}

#[test]
fn a_name_collision_after_the_nameless_pass_names_both_records() {
    let mut office = OfficeDocument::empty();
    office.agents.push(agent("a1", "Bot [secret ONE_KEY]"));
    office.agents.push(agent("a2", "bot [secret TWO_KEY]"));
    let fixture = fixture(office, 0);
    let error = fixture.service.prepare().unwrap_err();
    assert_eq!(
        error,
        BackupError::NameCollision {
            kind: "agents",
            first: "Bot [secret]".to_owned(),
            second: "bot [secret]".to_owned(),
        }
    );
    assert_eq!(
        fixture.service.chunk("export-1", 0),
        Err(BackupError::UnknownExport)
    );
}

#[test]
fn schedule_names_collide_after_unicode_composition() {
    let mut office = OfficeDocument::empty();
    let target = || Target::Agent(Link::None);
    office
        .schedules
        .push(schedule("Caf\u{e9}", target(), Maker::Person(true)));
    office
        .schedules
        .push(schedule("CAFE\u{301}", target(), Maker::Person(true)));
    let error = fixture(office, 0).service.prepare().unwrap_err();
    assert!(matches!(
        error,
        BackupError::NameCollision {
            kind: "schedules",
            ..
        }
    ));
}

#[test]
fn a_text_over_the_limit_fails_with_the_limit_and_the_size() {
    let mut office = OfficeDocument::empty();
    let mut big = agent("a1", "Big");
    big.startup_prompt = Some("x".repeat(MAX_FILE_BYTES));
    office.agents.push(big);
    let error = fixture(office, 0).service.prepare().unwrap_err();
    let BackupError::TooLarge {
        limit_bytes,
        size_bytes,
    } = error
    else {
        panic!("expected TooLarge, got {error:?}");
    };
    assert_eq!(limit_bytes, MAX_FILE_BYTES);
    assert!(size_bytes > MAX_FILE_BYTES, "the size must pass the limit");
}

#[test]
fn the_notice_counts_the_emptied_values_and_the_nameless_placeholders() {
    let mut office = OfficeDocument::empty();
    let mut holder = agent("a1", "Holder");
    holder.startup_prompt = Some("use [secret ONE_KEY] and [secret TWO_KEY]".to_owned());
    office.agents.push(holder);
    office.cards.push(Card {
        title: "Key".to_owned(),
        note: "see [secret THREE_KEY] and [secret]".to_owned(),
        column: CardColumn::Todo,
        order: 0,
        project: None,
        assignee: Link::None,
    });
    let prepared = fixture(office, 5).service.prepare().unwrap();
    assert_eq!(prepared.notice.environment_values_emptied, 5);
    assert_eq!(prepared.notice.placeholders_made_nameless, 3);
    assert!(
        prepared
            .notice
            .not_held
            .contains(&"secrets and their grants"),
        "the notice must name the secret store"
    );
    assert!(prepared.notice.written_as_is.contains(&"startup prompts"));
}

#[test]
fn the_text_never_holds_a_placeholder_name() {
    let mut office = OfficeDocument::empty();
    let mut holder = agent("a1", "Holder");
    holder.startup_prompt = Some("use [secret ONE_KEY]".to_owned());
    office.agents.push(holder);
    let fixture = fixture(office, 0);
    let prepared = fixture.service.prepare().unwrap();
    let text = String::from_utf8(whole_text(&fixture.service, &prepared.export_id)).unwrap();
    assert!(!text.contains("ONE_KEY"), "a secret name is in the file");
    assert!(text.contains("[secret]"));
}

#[test]
fn chunks_come_in_order_and_the_last_is_marked() {
    let mut office = OfficeDocument::empty();
    let mut big = agent("a1", "Big");
    big.startup_prompt = Some("y".repeat(CHUNK_BYTES * 2));
    office.agents.push(big);
    let fixture = fixture(office, 0);
    let prepared = fixture.service.prepare().unwrap();
    let first = fixture.service.chunk(&prepared.export_id, 0).unwrap();
    let second = fixture.service.chunk(&prepared.export_id, 1).unwrap();
    let third = fixture.service.chunk(&prepared.export_id, 2).unwrap();
    assert_eq!(first.data.len(), CHUNK_BYTES);
    assert_eq!(second.data.len(), CHUNK_BYTES);
    assert!(!first.last && !second.last && third.last);
    assert_eq!(
        first.data.len() + second.data.len() + third.data.len(),
        prepared.size_bytes
    );
    assert_eq!(
        fixture.service.chunk(&prepared.export_id, 3),
        Err(BackupError::ChunkOutOfRange)
    );
}

#[test]
fn done_records_once_with_counts_only() {
    let fixture = fixture(office_with_every_kind(), 0);
    let prepared = fixture.service.prepare().unwrap();
    let counts = fixture.service.done(&prepared.export_id).unwrap();
    assert_eq!(counts, prepared.counts);
    assert_eq!(
        fixture.service.done(&prepared.export_id),
        Err(BackupError::UnknownExport)
    );
    assert_eq!(*fixture.recorder.recorded.lock().unwrap(), vec![counts]);
}

#[test]
fn cancel_records_nothing_and_ends_the_slot() {
    let fixture = fixture(office_with_every_kind(), 0);
    let prepared = fixture.service.prepare().unwrap();
    fixture.service.cancel(&prepared.export_id);
    assert_eq!(
        fixture.service.done(&prepared.export_id),
        Err(BackupError::UnknownExport)
    );
    assert!(fixture.recorder.recorded.lock().unwrap().is_empty());
}

#[test]
fn a_next_prepare_replaces_the_slot() {
    let fixture = fixture(office_with_every_kind(), 0);
    let first = fixture.service.prepare().unwrap();
    let second = fixture.service.prepare().unwrap();
    assert_eq!(
        fixture.service.chunk(&first.export_id, 0),
        Err(BackupError::UnknownExport)
    );
    assert!(fixture.service.chunk(&second.export_id, 0).is_ok());
}

#[test]
fn the_slot_ends_after_the_lifetime() {
    let fixture = fixture(office_with_every_kind(), 0);
    let prepared = fixture.service.prepare().unwrap();
    fixture
        .clock
        .advance(SLOT_LIFETIME + Duration::from_secs(1));
    assert_eq!(
        fixture.service.chunk(&prepared.export_id, 0),
        Err(BackupError::UnknownExport)
    );
}

#[test]
fn done_has_a_full_lifetime_after_the_last_chunk_is_served() {
    let fixture = fixture(office_with_every_kind(), 0);
    let prepared = fixture.service.prepare().unwrap();
    fixture
        .clock
        .advance(SLOT_LIFETIME.saturating_sub(Duration::from_secs(1)));
    assert!(fixture.service.chunk(&prepared.export_id, 0).unwrap().last);
    fixture
        .clock
        .advance(SLOT_LIFETIME.saturating_sub(Duration::from_secs(1)));

    assert!(fixture.service.done(&prepared.export_id).is_ok());
    assert_eq!(fixture.recorder.recorded.lock().unwrap().len(), 1);
}

#[test]
fn two_exports_of_one_office_are_equal_byte_for_byte() {
    let fixture = fixture(office_with_every_kind(), 2);
    let first = fixture.service.prepare().unwrap();
    let first_bytes = whole_text(&fixture.service, &first.export_id);
    let second = fixture.service.prepare().unwrap();
    assert_eq!(first_bytes, whole_text(&fixture.service, &second.export_id));
}
