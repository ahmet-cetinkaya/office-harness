// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
#[cfg(unix)]
use std::time::{Duration, Instant};

use backup_application::{
    BackupError, CheckedImport, ImportService, OfficeRules, OfficeWriter, WriteOutcome,
};
use backup_domain::{
    Agent, AgentRole, Archive, Card, CardColumn, FORMAT_VERSION, Hold, HoldSetter, Link,
    MAX_FILE_BYTES, Maker, MemoryScope, NewTemp, OfficeDocument, Project, Refusal, Repeat,
    RepeatKind, Schedule, Settings, Target, Task, TaskSession, Team, Template, TemplateKind, read,
    write,
};
use memory_domain::{ACTIVE_ENTRY_CAP, WAITING_PROPOSAL_CAP_PER_SCOPE};
use serde_json::{Value, json};

use super::check_document;
use crate::bridges::office_backup_fixtures::{ManualClock, memory_document, work_folder};

const NOW_MS: i64 = 1_800_000_000_000;
const CREATED_AT_MS: i64 = 1_700_000_000_000;
const FIXTURE: &str =
    include_str!("../../../../../modules/backup/domain/tests/fixtures/office-v1.json");
const CANARY: &str = "canary-value-7f3a";
const TWO_DAYS_MS: i64 = 2 * 24 * 60 * 60 * 1000;
const MAX_NAME_CHARS: usize = 64;
const MAX_TEAM_TEMPLATE_AGENTS: u32 = 51;
const SCHEDULE_CAP_TOP: usize = 200;
const CARD_CAP: usize = 200;
const MAKER_CAP: usize = 50;
#[cfg(unix)]
const PREVIEW_DEADLINE: Duration = Duration::from_secs(2);

struct HostRules;

impl OfficeRules for HostRules {
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError> {
        Ok(Vec::new())
    }

    fn check(&self, document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
        check_document(document, now_ms)
    }

    fn current_settings(&self) -> Result<Settings, BackupError> {
        Ok(Settings::default())
    }
}

/// A preview writes nothing, so the writer is never called.
struct NoWriter;

impl OfficeWriter for NoWriter {
    fn write(&self, _document: &OfficeDocument, _now_ms: i64) -> Result<WriteOutcome, BackupError> {
        Err(BackupError::Storage("a preview wrote".to_owned()))
    }
}

fn preview(bytes: &[u8]) -> Result<CheckedImport, BackupError> {
    ImportService::new(
        Arc::new(HostRules),
        Arc::new(NoWriter),
        Arc::new(ManualClock::default()),
    )
    .preview(bytes, NOW_MS)
}

fn refusal_of(bytes: &[u8]) -> Refusal {
    match preview(bytes) {
        Err(BackupError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn text_of(mut document: OfficeDocument) -> String {
    document.refresh_counts();
    write(&document).expect("the document is written")
}

fn refused(document: OfficeDocument) -> Refusal {
    refusal_of(text_of(document).as_bytes())
}

fn accepted(document: OfficeDocument) -> CheckedImport {
    preview(text_of(document).as_bytes()).expect("the file is accepted")
}

fn assert_names(refusal: &Refusal, record: &str, field: &str) {
    assert_eq!(
        (refusal.record(), refusal.field()),
        (record, field),
        "refused as: {refusal}"
    );
    assert!(!refusal.reason().is_empty(), "no reason in {refusal:?}");
    assert!(
        !refusal.to_string().to_lowercase().contains(CANARY),
        "the refusal holds a value of the file: {refusal}"
    );
}

fn agent(reference: &str, name: &str, role: Option<AgentRole>, parent: Link) -> Agent {
    Agent {
        reference: reference.to_owned(),
        name: name.to_owned(),
        command: "claude".to_owned(),
        working_folder: Some(work_folder("site")),
        project: Some("p1".to_owned()),
        role,
        parent,
        team: None,
        created_at: CREATED_AT_MS,
        flags: Vec::new(),
        startup_prompt: None,
        env_names: Vec::new(),
        holds: Vec::new(),
        archive: None,
        worktree_branch: None,
    }
}

fn reference(name: &str) -> Link {
    Link::Ref(name.to_owned())
}

fn daily_schedule(name: &str, target: Target, maker: Maker) -> Schedule {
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
        reviewed_scope: None,
    }
}

fn agent_entry_body() -> Value {
    json!({
        "name_pattern": "worker-{n}",
        "command": "claude",
        "working_folder": work_folder("site"),
        "additions": {"env": [{"name": "API_KEY", "value": null}], "flags": [], "startup_prompt": null},
        "role": "member",
        "own_worktree": false
    })
}

fn agent_template_body() -> Value {
    let mut body = agent_entry_body();
    body["body_version"] = json!(1);
    body
}

/// A CEO, a team lead with a team, a member, and one record of every other
/// kind, all of which the office accepts.
fn valid_document() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.projects.push(Project {
        reference: "p1".to_owned(),
        name: "Site".to_owned(),
        folder: work_folder("site"),
    });
    let ceo = agent("a1", "Ada", Some(AgentRole::Ceo), Link::None);
    let mut lead = agent("a2", "Lin", Some(AgentRole::Lead), reference("a1"));
    lead.team = Some("t1".to_owned());
    let mut member = agent("a3", "Max", Some(AgentRole::Member), reference("a2"));
    member.team = Some("t1".to_owned());
    document.agents = vec![ceo, lead, member];
    document.teams.push(Team {
        reference: "t1".to_owned(),
        name: "Core".to_owned(),
        project: Some("p1".to_owned()),
        lead: Some("a2".to_owned()),
        members: vec!["a2".to_owned(), "a3".to_owned()],
        created_at: 1,
    });
    document.templates.push(Template {
        kind: TemplateKind::Agent,
        name: "Reviewer".to_owned(),
        body: agent_template_body(),
    });
    document.schedules.push(daily_schedule(
        "Morning",
        Target::Agent(reference("a3")),
        Maker::Person(true),
    ));
    document.cards.push(Card {
        title: "Fix".to_owned(),
        note: "later".to_owned(),
        column: CardColumn::Todo,
        order: 0,
        project: Some("p1".to_owned()),
        assignee: reference("a3"),
    });
    document.tasks.push(Task {
        task_id: "T-1".to_owned(),
        name: "Release".to_owned(),
        first_sent_at: CREATED_AT_MS,
    });
    document.task_sessions.push(TaskSession {
        agent: reference("a3"),
        task_id: "t-1".to_owned(),
        session_name: "Site Release T-1".to_owned(),
        name_in_cli: true,
        started_at: CREATED_AT_MS,
        last_used_at: CREATED_AT_MS,
        last_text: None,
    });
    document.settings.temp_cap = Some("10".to_owned());
    document
}

fn archive() -> Archive {
    Archive {
        archived_at: CREATED_AT_MS,
        archived_by: "person".to_owned(),
        archive_set: "set-1".to_owned(),
    }
}

/// The text of a document after `edit` changed its JSON tree, for the
/// refusals that no typed record can express (an unknown field).
fn edited_json(document: OfficeDocument, edit: impl FnOnce(&mut Value)) -> String {
    let mut tree: Value = serde_json::from_str(&text_of(document)).expect("the text is JSON");
    edit(&mut tree);
    tree.to_string()
}

#[test]
fn a_valid_office_is_accepted() {
    let checked = accepted(valid_document());

    assert_eq!(checked.document.agents.len(), 3);
}

/// Every later build must accept the version 1 fixture as written (plan D3).
#[test]
fn the_golden_fixture_is_accepted() {
    let document = read(FIXTURE.as_bytes()).expect("the fixture reads");

    accepted(document);
}

#[test]
fn a_new_temp_schedule_without_a_folder_is_refused() {
    let mut document = valid_document();
    document.schedules.push(daily_schedule(
        "Sweep",
        Target::NewTemp(NewTemp {
            parent: reference("a2"),
            command: "claude".to_owned(),
            working_folder: None,
            own_worktree: false,
        }),
        Maker::Person(true),
    ));

    assert_names(
        &refused(document),
        "schedules[1]",
        "target.new_temp.working_folder",
    );
}

#[test]
fn a_version_four_file_is_refused_as_not_read_by_this_build() {
    let text = text_of(valid_document()).replace("\"version\": 1", "\"version\": 4");

    let refusal = refusal_of(text.as_bytes());

    assert_eq!(
        refusal.reason(),
        "format version 4; this build reads 1, 2, and 3"
    );
}

#[derive(Clone)]
struct InvalidFile {
    label: &'static str,
    bytes: Vec<u8>,
    record: &'static str,
    field: &'static str,
}

fn invalid(
    label: &'static str,
    bytes: Vec<u8>,
    record: &'static str,
    field: &'static str,
) -> InvalidFile {
    InvalidFile {
        label,
        bytes,
        record,
        field,
    }
}

fn invalid_document(
    label: &'static str,
    document: OfficeDocument,
    record: &'static str,
    field: &'static str,
) -> InvalidFile {
    invalid(label, text_of(document).into_bytes(), record, field)
}

/// The files that the file-level and the format-level checks refuse.
fn invalid_files_of_the_format() -> Vec<InvalidFile> {
    let whole = text_of(valid_document());
    vec![
        invalid(
            "unknown version",
            whole
                .replace("\"version\": 1", "\"version\": 9")
                .into_bytes(),
            "document",
            "version",
        ),
        invalid(
            "cut file",
            whole.as_bytes()[..whole.len() / 2].to_vec(),
            "document",
            "-",
        ),
        invalid(
            "over 32 MiB",
            vec![b'a'; MAX_FILE_BYTES + 1],
            "file",
            "size",
        ),
        invalid("not text", vec![0xff, 0xfe, 0x00], "file", "content"),
        invalid(
            "undefined field",
            edited_json(valid_document(), |tree| {
                tree["agents"][0]["extra"] = json!(1);
            })
            .into_bytes(),
            "agents[0]",
            "extra",
        ),
    ]
}

/// The files that break a rule of one record or one link.
fn invalid_files_of_the_records() -> Vec<InvalidFile> {
    let mut names = valid_document();
    names.agents[0].name = CANARY.to_owned();
    names.agents[2].name = CANARY.to_uppercase();
    let mut member_under_member = valid_document();
    member_under_member
        .agents
        .push(agent("a4", "Nia", Some(AgentRole::Member), reference("a3")));
    let mut lacking_target = valid_document();
    lacking_target.schedules[0].target = Target::Agent(reference("zz"));
    let mut lacking_assignee = valid_document();
    lacking_assignee.cards[0].assignee = reference("zz");
    let mut long_name = valid_document();
    long_name.agents[0].name = format!("{CANARY}{}", "x".repeat(MAX_NAME_CHARS));
    let mut control_name = valid_document();
    control_name.schedules[0].name = format!("{CANARY}\u{1}");
    let mut env_value = valid_document();
    env_value.templates[0].body["additions"]["env"][0]["value"] = json!(CANARY);
    let mut named_secret = valid_document();
    named_secret.agents[0].startup_prompt = Some("use [secret CANARY_NAME] here".to_owned());
    vec![
        invalid_document("names differ in case", names, "agents[2]", "name"),
        invalid_document(
            "member under member",
            member_under_member,
            "agents[3]",
            "role",
        ),
        invalid_document(
            "target the file lacks",
            lacking_target,
            "schedules[0]",
            "target",
        ),
        invalid_document(
            "assignee the file lacks",
            lacking_assignee,
            "cards[0]",
            "assignee",
        ),
        invalid_document("name over its limit", long_name, "agents[0]", "name"),
        invalid_document(
            "control character in a schedule name",
            control_name,
            "schedules[0]",
            "name",
        ),
        invalid_document("environment value", env_value, "templates[0]", "body.env"),
        invalid_document(
            "named secret placeholder",
            named_secret,
            "agents[0]",
            "startup_prompt",
        ),
    ]
}

/// The files that go over a count that the file itself fixes.
fn invalid_files_over_a_cap() -> Vec<InvalidFile> {
    let mut big_team = valid_document();
    big_team.templates[0] = Template {
        kind: TemplateKind::Team,
        name: "Big".to_owned(),
        body: json!({
            "body_version": 1,
            "lead": agent_entry_body(),
            "members": [{"entry": agent_entry_body(), "count": MAX_TEAM_TEMPLATE_AGENTS}]
        }),
    };
    let mut many_cards = valid_document();
    many_cards.cards = (0..=CARD_CAP).map(card).collect();
    let mut many_schedules = valid_document();
    many_schedules.schedules = (0..=SCHEDULE_CAP_TOP)
        .map(|number| schedule_of(number, Maker::Person(true)))
        .collect();
    let mut one_maker = valid_document();
    one_maker.schedules = (0..=MAKER_CAP)
        .map(|number| schedule_of(number, Maker::Agent(reference("a3"))))
        .collect();
    vec![
        invalid_document(
            "team template of 51 agents",
            big_team,
            "templates[0]",
            "body.members",
        ),
        invalid_document("201 cards", many_cards, "document", "cards"),
        invalid_document("201 schedules", many_schedules, "document", "schedules"),
        invalid_document(
            "51 schedules of one maker",
            one_maker,
            "schedules[50]",
            "maker",
        ),
    ]
}

#[test]
fn the_seventeen_invalid_files_of_the_spec_are_each_refused_with_record_and_field() {
    let files: Vec<InvalidFile> = [
        invalid_files_of_the_format(),
        invalid_files_of_the_records(),
        invalid_files_over_a_cap(),
    ]
    .concat();

    assert_eq!(files.len(), 17);
    for file in files {
        let refusal = refusal_of(&file.bytes);
        assert_eq!(
            (refusal.record(), refusal.field()),
            (file.record, file.field),
            "{}: refused as {refusal}",
            file.label
        );
        assert!(!refusal.reason().is_empty(), "{}: no reason", file.label);
        assert!(
            !refusal.to_string().to_lowercase().contains(CANARY),
            "{}: the refusal holds a value of the file",
            file.label
        );
    }
}

type UndefinedField = (&'static str, fn(&mut Value), &'static str, &'static str);

fn card(number: usize) -> Card {
    Card {
        title: format!("Card {number}"),
        note: String::new(),
        column: CardColumn::Todo,
        order: i64::try_from(number).expect("a small number"),
        project: None,
        assignee: Link::None,
    }
}

fn schedule_of(number: usize, maker: Maker) -> Schedule {
    daily_schedule(
        &format!("Schedule {number}"),
        Target::Agent(reference("a3")),
        maker,
    )
}

#[test]
fn a_setting_outside_its_range_is_refused() {
    let mut document = valid_document();
    document.settings.temp_cap = Some("0".to_owned());

    assert_names(&refused(document), "settings", "temp_cap");
}

#[test]
fn a_task_id_of_a_bad_shape_is_refused() {
    let mut document = valid_document();
    document.tasks[0].task_id = "no spaces".to_owned();

    assert_names(&refused(document), "tasks[0]", "task_id");
}

#[test]
fn two_task_ids_that_differ_only_in_case_are_refused() {
    let mut document = valid_document();
    document.tasks.push(Task {
        task_id: "t-1".to_owned(),
        name: "Again".to_owned(),
        first_sent_at: CREATED_AT_MS,
    });

    assert_names(&refused(document), "tasks[1]", "task_id");
}

#[test]
fn a_task_session_of_an_unknown_task_is_refused() {
    let mut document = valid_document();
    document.task_sessions[0].task_id = "T-99".to_owned();

    assert_names(&refused(document), "task_sessions[0]", "task_id");
}

#[test]
fn fields_that_the_format_does_not_define_are_refused() {
    let cases: [UndefinedField; 4] = [
        (
            "code editor",
            |tree| tree["settings"]["code_editor"] = json!("vim"),
            "settings",
            "code_editor",
        ),
        (
            "environment value",
            |tree| tree["agents"][0]["env"] = json!({"KEY": "v"}),
            "agents[0]",
            "env",
        ),
        (
            "switched-on schedule",
            |tree| tree["schedules"][0]["switched_on"] = json!(true),
            "schedules[0]",
            "switched_on",
        ),
        (
            "CLI session id",
            |tree| tree["task_sessions"][0]["cli_session_id"] = json!("abc"),
            "task_sessions[0]",
            "cli_session_id",
        ),
    ];
    for (label, edit, record, field) in cases {
        let text = edited_json(valid_document(), edit);

        let refusal = refusal_of(text.as_bytes());

        assert_eq!(
            (refusal.record(), refusal.field()),
            (record, field),
            "{label}: {refusal}"
        );
        assert_eq!(refusal.reason(), "unknown field", "{label}: {refusal}");
    }
}

#[test]
fn a_not_carried_team_lead_is_refused() {
    let text = edited_json(valid_document(), |tree| {
        tree["teams"][0]["lead"] = json!({"not_carried": "Gone"});
    });

    assert_names(
        &refusal_of(text.as_bytes()),
        "teams[0]",
        "(a field of the record)",
    );
}

#[test]
fn a_team_of_two_leads_is_refused() {
    let mut document = valid_document();
    let mut second_lead = agent("a4", "Lou", Some(AgentRole::Lead), reference("a1"));
    second_lead.team = Some("t1".to_owned());
    document.agents.push(second_lead);
    document.teams[0].members.push("a4".to_owned());

    assert_names(&refused(document), "agents[3]", "role");
}

#[test]
fn an_archived_lead_with_its_archived_member_is_accepted() {
    let mut document = valid_document();
    document.agents[1].archive = Some(archive());
    document.agents[2].archive = Some(archive());

    accepted(document);
}

#[test]
fn an_archived_lead_whose_member_is_active_is_refused() {
    let mut document = valid_document();
    document.agents[1].archive = Some(archive());

    assert_names(&refused(document), "agents[2]", "parent");
}

#[test]
fn an_archive_by_another_actor_than_the_person_is_refused() {
    let mut document = valid_document();
    let mut by_agent = archive();
    by_agent.archived_by = "agent".to_owned();
    document.agents[2].archive = Some(by_agent);

    assert_names(&refused(document), "agents[2]", "archive.archived_by");
}

/// The office leaves an archived CEO out of its tree, so a second CEO may be
/// active beside it.
#[test]
fn an_archived_ceo_beside_an_active_ceo_is_accepted() {
    let mut document = valid_document();
    let mut archived_ceo = agent("a4", "Old", Some(AgentRole::Ceo), Link::None);
    archived_ceo.archive = Some(archive());
    document.agents.push(archived_ceo);

    accepted(document);
}

#[test]
fn two_leads_of_one_team_are_refused_even_when_one_is_archived() {
    let mut document = valid_document();
    let mut second_lead = agent("a4", "Lou", Some(AgentRole::Lead), reference("a1"));
    second_lead.team = Some("t1".to_owned());
    second_lead.archive = Some(archive());
    document.agents.push(second_lead);
    document.teams[0].members.push("a4".to_owned());

    assert_names(&refused(document), "agents[3]", "role");
}

#[test]
fn a_repeat_field_of_another_kind_is_refused_at_the_preview() {
    let mut document = valid_document();
    document.schedules[0].repeat.days = Some("mon".to_owned());

    assert_names(&refused(document), "schedules[0]", "repeat");
}

#[test]
fn a_review_that_no_person_could_have_set_is_refused() {
    let review = || {
        let member = Target::Agent(reference("a3"));
        let mut review = daily_schedule("Review", member, Maker::Person(true));
        review.repeat.kind = RepeatKind::Weekly;
        review.repeat.days = Some("mon".to_owned());
        review.reviewed_scope = Some(MemoryScope::Team("t1".to_owned()));
        review
    };
    let with = |reviews: Vec<Schedule>| {
        let mut document = valid_document();
        document.schedules = reviews;
        document.refresh_version();
        document
    };
    let mut two_days = review();
    two_days.repeat.days = Some("mon,tue".to_owned());
    let mut by_agent = review();
    by_agent.maker = Maker::Agent(reference("a2"));
    let mut second = review();
    second.name = "Second".to_owned();
    let mut unknown = review();
    unknown.reviewed_scope = Some(MemoryScope::Team("t7".to_owned()));

    for (document, place) in [
        (with(vec![two_days]), "schedules[0]"),
        (with(vec![by_agent]), "schedules[0]"),
        (with(vec![review(), second]), "schedules[1]"),
        (with(vec![unknown]), "schedules[0]"),
    ] {
        assert_names(&refused(document), place, "reviewed_scope");
    }
    let mut old = with(vec![review()]);
    old.version = FORMAT_VERSION;
    assert_names(&refused(old), "schedules[0]", "reviewed_scope");
}

#[test]
fn two_holds_of_one_agent_are_refused() {
    let mut document = valid_document();
    let hold = Hold {
        set_by: HoldSetter::Person,
        reason: None,
        since: CREATED_AT_MS,
    };
    document.agents[2].holds = vec![hold.clone(), hold];

    assert_names(&refused(document), "agents[2]", "holds");
}

#[test]
fn a_control_character_in_a_name_a_flag_and_a_command_is_accepted() {
    let mut document = valid_document();
    document.agents[2].name = "Max\u{1b}[1m".to_owned();
    document.agents[2].flags = vec!["--note=\u{7}".to_owned()];
    document.agents[2].command = "claude\u{1b}".to_owned();
    document.teams[0].name = "Core\u{1b}".to_owned();

    accepted(document);
}

#[test]
fn a_startup_prompt_with_a_control_character_other_than_tab_and_line_feed_is_refused() {
    let mut document = valid_document();
    document.agents[0].startup_prompt = Some(format!("{CANARY}\u{1b}[2J"));

    assert_names(&refused(document), "agents[0]", "startup_prompt");
}

#[test]
fn a_tab_and_a_line_feed_in_a_startup_prompt_are_accepted() {
    let mut document = valid_document();
    document.agents[0].startup_prompt = Some("a\tb\nc".to_owned());

    accepted(document);
}

#[test]
fn times_before_2000_or_more_than_a_day_ahead_are_refused() {
    let mut old = valid_document();
    old.agents[0].created_at = 915_148_800_000;
    let mut ahead = valid_document();
    ahead.task_sessions[0].last_used_at = NOW_MS + TWO_DAYS_MS;

    assert_names(&refused(old), "agents[0]", "created_at");
    assert_names(&refused(ahead), "task_sessions[0]", "last_used_at");
}

#[test]
fn an_old_team_created_at_is_not_judged() {
    let mut document = valid_document();
    document.teams[0].created_at = 3;

    accepted(document);
}

#[test]
fn a_missing_folder_is_no_reason() {
    let mut document = valid_document();
    document.projects[0].folder = work_folder("no-such-place");
    document.agents[0].working_folder = Some(work_folder("no-such-agent-folder"));

    accepted(document);
}

#[test]
fn a_relative_folder_is_refused() {
    let mut document = valid_document();
    document.projects[0].folder = "relative/folder".to_owned();

    assert_names(&refused(document), "projects[0]", "folder");
}

#[test]
fn a_relative_working_folder_is_refused() {
    let mut document = valid_document();
    document.agents[0].working_folder = Some("relative/folder".to_owned());

    assert_names(&refused(document), "agents[0]", "working_folder");
}

/// A file exported on another system holds folders of that system: they are
/// absolute there, so the file is accepted, and the preview warns.
#[test]
fn a_folder_of_another_system_is_accepted() {
    let elsewhere = if cfg!(windows) {
        "/work/site"
    } else {
        "C:\\work\\site"
    };
    let mut document = valid_document();
    document.projects[0].folder = elsewhere.to_owned();
    document.agents[0].working_folder = Some(elsewhere.to_owned());

    accepted(document);
}

#[test]
fn a_not_carried_link_is_accepted_in_every_link_field() {
    let mut document = valid_document();
    let gone = || Link::NotCarried("Gone".to_owned());
    document
        .agents
        .push(agent("a4", "Nia", Some(AgentRole::Member), gone()));
    document.schedules = vec![
        daily_schedule("Agent target", Target::Agent(gone()), Maker::Agent(gone())),
        daily_schedule(
            "Temp parent",
            Target::NewTemp(NewTemp {
                parent: gone(),
                command: "claude".to_owned(),
                working_folder: Some(work_folder("site")),
                own_worktree: false,
            }),
            Maker::Person(true),
        ),
    ];
    document.cards[0].assignee = gone();
    document.task_sessions[0].agent = gone();

    accepted(document);
}

/// The name of a `not_carried` maker is stored with the schedule, so a name
/// that the office would refuse as an agent name is refused.
#[test]
fn a_not_carried_name_longer_than_an_agent_name_is_refused() {
    let long = || Link::NotCarried("n".repeat(2 << 20));
    let mut document = valid_document();
    document.schedules = vec![daily_schedule(
        "Agent target",
        Target::Agent(reference("a1")),
        Maker::Agent(long()),
    )];

    assert_names(&refused(document), "schedules[0]", "maker");
}

#[test]
fn archived_and_active_members_whose_lead_is_not_carried_come_in_with_no_place() {
    let mut document = valid_document();
    let gone = || Link::NotCarried("Gone lead".to_owned());
    let mut archived = agent("a4", "Old", Some(AgentRole::Member), gone());
    archived.archive = Some(archive());
    document.agents.push(archived);
    document
        .agents
        .push(agent("a5", "New", Some(AgentRole::Member), gone()));

    accepted(document);
}

#[test]
fn a_count_above_a_lowered_cap_is_no_reason() {
    let mut document = valid_document();
    document.settings.schedule_cap = Some("3".to_owned());
    document.settings.limit_schedules_per_agent = Some("1".to_owned());
    document.schedules = (0..5)
        .map(|number| schedule_of(number, Maker::Agent(reference("a3"))))
        .collect();

    accepted(document);
}

#[test]
fn a_schedule_name_that_differs_only_after_normalization_is_refused() {
    let mut document = valid_document();
    document.schedules.push(daily_schedule(
        "morning ",
        Target::Agent(reference("a3")),
        Maker::Person(true),
    ));

    assert_names(&refused(document), "schedules[1]", "name");
}

#[cfg(unix)]
#[test]
fn paths_that_do_not_exist_and_a_fifo_path_preview_within_two_seconds() {
    let folder = tempfile::tempdir().expect("scratch folder");
    let fifo = folder.path().join("pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo failed");
    let mut document = valid_document();
    document.projects[0].folder = fifo.to_string_lossy().into_owned();
    document.agents[0].working_folder = Some(work_folder("no-such-path"));
    document.agents[1].working_folder = Some(fifo.to_string_lossy().into_owned());

    let started = Instant::now();
    accepted(document);

    assert!(
        started.elapsed() < PREVIEW_DEADLINE,
        "the preview waited on a path"
    );
}

/// The valid office with its team left without a lead: the lead agent is
/// gone and the member sits under the CEO (0098).
fn office_with_a_team_without_a_lead() -> OfficeDocument {
    let mut document = valid_document();
    document.agents.remove(1);
    document.agents[1].parent = reference("a1");
    document.teams[0].lead = None;
    document.teams[0].members = vec!["a3".to_owned()];
    document.schedules.clear();
    document.refresh_version();
    document
}

#[test]
fn a_team_without_a_lead_is_accepted_with_its_member_under_the_ceo() {
    accepted(office_with_a_team_without_a_lead());
}

#[test]
fn a_member_without_a_parent_is_accepted_in_an_office_without_a_ceo() {
    let mut document = office_with_a_team_without_a_lead();
    document.agents.remove(0);
    document.agents[0].parent = Link::None;

    accepted(document);
}

#[test]
fn an_archived_member_of_a_team_without_a_lead_is_accepted() {
    let mut document = office_with_a_team_without_a_lead();
    document.agents[1].archive = Some(archive());

    accepted(document);
}

#[test]
fn a_member_without_a_lead_in_a_team_that_has_one_is_refused() {
    let mut document = valid_document();
    document.agents[2].parent = reference("a1");

    assert_names(&refused(document), "agents[2]", "parent");
}

#[test]
fn a_team_that_says_it_has_no_lead_but_has_a_lead_agent_is_refused() {
    let mut document = valid_document();
    document.teams[0].lead = None;
    document.refresh_version();

    assert_names(&refused(document), "teams[0]", "lead");
}

/// 0100/FR-008: each broken rule of an entry refuses the whole file.
#[test]
fn a_memory_entry_that_the_office_would_refuse_refuses_the_file() {
    type Change = Box<dyn Fn(&mut Vec<backup_domain::MemoryEntry>)>;
    let copies = |count: usize, state: backup_domain::MemoryState| -> Change {
        Box::new(move |entries| {
            let mut entry = entries[2].clone();
            entry.state = state;
            entries.extend((0..count).map(|index| backup_domain::MemoryEntry {
                title: format!("Copy {index}"),
                ..entry.clone()
            }));
        })
    };
    let broken: Vec<(&str, Change)> = vec![
        (
            "title",
            Box::new(|entries| entries[0].title = "t".repeat(121)),
        ),
        (
            "title",
            Box::new(|entries| entries[0].title = "two\nlines".to_owned()),
        ),
        (
            "text",
            Box::new(|entries| entries[0].text = "x".repeat(2_001)),
        ),
        (
            "text",
            Box::new(|entries| entries[0].text = "a\u{200b}b".to_owned()),
        ),
        (
            "source",
            Box::new(|entries| entries[0].source = Some("s".repeat(301))),
        ),
        (
            "author.name",
            Box::new(|entries| entries[0].author.name = " ".to_owned()),
        ),
        (
            "changes.text",
            Box::new(|entries| entries[0].changes[0].text = String::new()),
        ),
        (
            "changes.author.name",
            Box::new(|entries| {
                entries[0].changes[0].author.name = "n".repeat(65);
            }),
        ),
        (
            "pinned_at",
            Box::new(|entries| entries[3].pinned_at = Some(CREATED_AT_MS)),
        ),
        (
            "changes",
            Box::new(|entries| {
                entries[4].changes = entries[0].changes.clone();
            }),
        ),
        (
            "title",
            Box::new(|entries| {
                let mut twin = entries[0].clone();
                twin.title = twin.title.to_uppercase();
                entries.push(twin);
            }),
        ),
        (
            "scope",
            copies(ACTIVE_ENTRY_CAP + 1, backup_domain::MemoryState::Active),
        ),
        (
            "scope",
            copies(
                WAITING_PROPOSAL_CAP_PER_SCOPE,
                backup_domain::MemoryState::Proposed,
            ),
        ),
    ];
    check_document(&memory_document(), NOW_MS).expect("the fixture is a valid file");
    for (index, (field, change)) in broken.iter().enumerate() {
        let mut document = memory_document();
        change(&mut document.memory_entries);

        let refusal = check_document(&document, NOW_MS).expect_err("refused");

        assert_eq!(refusal.field(), *field, "case {index}: {refusal}");
        assert!(refusal.record().starts_with("memory_entries["), "{refusal}");
    }
}

#[test]
fn titles_that_are_equal_because_a_secret_lost_its_name_pass() {
    let mut document = memory_document();
    let mut twin = document.memory_entries[0].clone();
    twin.title = "The key is [secret]".to_owned();
    document.memory_entries.extend([twin.clone(), twin]);

    check_document(&document, NOW_MS).expect("the import numbers them");
}
