// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A secret value that an agent prints, runs in a command line, sends in a
//! report or a directive, or names in a field never reaches what the office
//! stores (0026/FR-012): the stored output, the stored process identities, the
//! action record, and Needs you.

mod support;

use rusqlite::Connection;
use serde_json::{Value, json};
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::{
    FIRST_VALUE, HELPER, actions_of, call, caller_of, contains, data_folder_bytes, grant, save,
};

const PLACEHOLDER: &str = "[secret API_KEY]";

/// The CLI's own start: its environment goes to `<records>/<name>.env`.
fn handing_over_the_environment(office: &Office, name: &str) -> String {
    let folder = office.records_path().display();
    format!("env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n")
}

/// Reads the value inside the CLI, as the dialog tells an agent to.
fn reading_the_value() -> String {
    format!("VALUE=$({HELPER} agent-call secret.get '{{\"name\":\"API_KEY\"}}' --value-only)\n")
}

/// Saves `API_KEY`, creates an agent with the CLI `body`, grants the secret,
/// and starts it, so that its first read finds the grant.
async fn agent_that_runs(office: &Office, client: &mut Client, name: &str, body: &str) -> String {
    let script = format!(
        "{}{}{body}",
        handing_over_the_environment(office, name),
        reading_the_value()
    );
    office.clis.add(name, &script);
    save(client, "API_KEY", FIRST_VALUE).await;
    let agent_id = client.create_agent(office, name, name, None).await;
    grant(client, "API_KEY", &agent_id).await;
    client.start(&agent_id).await;
    agent_id
}

fn data_folder(office: &Office) -> std::path::PathBuf {
    office
        .serving
        .office
        .config
        .database_path()
        .parent()
        .expect("data folder")
        .to_path_buf()
}

#[tokio::test]
async fn a_value_an_agent_prints_whole_or_in_two_parts_is_stored_as_a_placeholder() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let body = "printf 'before %s after\\n' \"$VALUE\"\n\
                HEAD=$(printf %s \"$VALUE\" | cut -c1-9)\n\
                REST=$(printf %s \"$VALUE\" | cut -c10-)\n\
                printf 'half %s' \"$HEAD\"\nprintf '%s end\\n' \"$REST\"\nsleep 30\n";
    agent_that_runs(&office, &mut client, "printer", body).await;
    let folder = data_folder(&office);

    let stored = wait_for("the printed output in the store", || {
        let bytes = data_folder_bytes(&folder);
        contains(&bytes, &format!("{PLACEHOLDER} end")).then_some(bytes)
    })
    .await;

    assert!(contains(&stored, &format!("before {PLACEHOLDER} after")));
    assert!(contains(&stored, &format!("half {PLACEHOLDER} end")));
    assert!(!contains(&stored, FIRST_VALUE));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_helper_that_carries_the_value_in_its_command_line_is_stored_with_the_placeholder() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let body = "sh -c 'sleep 40; true' \"$VALUE\" &\nsleep 40\n";
    agent_that_runs(&office, &mut client, "runner", body).await;
    let database = office.serving.office.config.database_path();

    let rows = wait_for("a stored helper with the placeholder", || {
        let connection = Connection::open(&database).expect("database");
        let mut statement = connection
            .prepare("SELECT command_display FROM agent_session_processes")
            .expect("prepare");
        let rows: Vec<String> = statement
            .query_map([], |row| row.get(0))
            .expect("query")
            .map(|row| row.expect("row"))
            .collect();
        rows.iter()
            .any(|row| row.contains(PLACEHOLDER))
            .then_some(rows)
    })
    .await;

    assert!(
        rows.iter().all(|row| !row.contains(FIRST_VALUE)),
        "{rows:?}"
    );
    let folder = data_folder(&office);
    let _running = office.serving.stop().await;
    assert!(!contains(&data_folder_bytes(&folder), FIRST_VALUE));
}

#[tokio::test]
async fn a_report_a_refused_directive_and_a_field_name_carry_the_placeholder() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = agent_that_runs(&office, &mut client, "talker", "sleep 60\n").await;
    let caller = caller_of(office.records_path(), "talker").await;
    let stranger = "00000000-0000-4000-8000-000000000001";

    let report = call(
        &caller,
        "report.send",
        &json!({"kind": "info", "text": format!("the key is {FIRST_VALUE}"), "for_person": true}),
    )
    .await;
    let directive = call(
        &caller,
        "directive.send",
        &json!({"target_agent_id": stranger, "text": format!("use {FIRST_VALUE} now")}),
    )
    .await;
    let named = call(&caller, "report.send", &json!({FIRST_VALUE: 1})).await;

    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(directive["ok"], false, "{directive}");
    assert_eq!(named["error"]["code"], "invalid", "{named}");
    let items = client.ask("needs_you.list", json!({})).await;
    let item = items["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["agent_id"] == agent_id)
        .expect("the item");
    assert_eq!(
        item["report"]["text"],
        format!("the key is {PLACEHOLDER}"),
        "{item}"
    );
    let entries = actions_of(&mut client, &agent_id).await;
    let record: Value = json!(entries);
    assert!(!record.to_string().contains(FIRST_VALUE), "{record}");
    assert!(record.to_string().contains(PLACEHOLDER), "{record}");
    let notifications = client.ask("notification.list", json!({})).await;
    assert!(!notifications.to_string().contains(FIRST_VALUE));
    let folder = data_folder(&office);
    let _running = office.serving.stop().await;
    assert!(!contains(&data_folder_bytes(&folder), FIRST_VALUE));
}

/// Columns that can hold text an agent or its processes produced. Each says
/// where the value is replaced before the column is written (0026/FR-012):
/// `frame` is the agent-call frame, `store` a decorator of the store, `net` the
/// action record net, `derived` a text built from a replaced one.
const AGENT_TEXT_COLUMNS: &[(&str, &str)] = &[
    ("agent_agents.name", "frame"),
    ("agent_agents.name_key", "frame"),
    ("agent_agents.command", "frame"),
    ("agent_agents.task_text", "frame"),
    // The persona is a field of `agent.create` and `agent.persona.set`
    // (0068/FR-007); the briefing that is given is built from it and from
    // names and fixed words that were replaced (0068).
    ("agent_agents.persona", "frame"),
    ("agent_given_briefings.text", "derived"),
    ("agent_given_briefings.compared_text", "derived"),
    ("agent_given_briefings.parts", "derived"),
    ("agent_given_briefings.note_text", "derived"),
    ("agent_agents.temp_objective", "frame"),
    ("agent_office_additions.additions", "frame"),
    ("agent_finished_temps.name", "derived"),
    ("agent_finished_temps.objective", "derived"),
    ("agent_finished_temps.parent_name", "derived"),
    ("agent_finished_temps.report_text", "derived"),
    ("agent_finished_temps.reason", "derived"),
    ("agent_session_processes.command_display", "store"),
    ("audit_actions.detail", "net"),
    ("audit_actions.result", "net"),
    // A comment and an activity value hold the text of a card change or of a
    // comment, which the frame replaced; the names are copied from stored
    // names (derived).
    ("board_attachments.author_name", "derived"),
    // The name of an attachment that an agent adds is taken from the last part
    // of its path and cleaned before it is kept; the frame leaves that one
    // path as sent, because it names a file on disk (0090/FR-012).
    ("board_attachments.name", "frame"),
    ("board_activity.actor_name", "derived"),
    ("board_activity.new_value", "frame"),
    ("board_activity.old_value", "frame"),
    ("board_cards.changed_by_name", "derived"),
    ("board_cards.note", "frame"),
    ("board_cards.title", "frame"),
    ("board_comments.author_name", "derived"),
    ("board_comments.text", "frame"),
    ("notification_notifications.agent_name", "derived"),
    ("notification_notifications.detail", "derived"),
    ("notification_needs_you.report_text", "derived"),
    ("notification_needs_you.latest_detail", "derived"),
    // The choices of a report are a field of `report.send`; the name of a
    // document is made of the path in it and passes the redactor again (0107).
    ("notification_needs_you.report_choices", "frame"),
    ("notification_needs_you.document_name", "derived"),
    ("notification_confirmations.document_name", "derived"),
    ("notification_needs_you.report_kind", "derived"),
    ("notification_needs_you.answer_quoted_kind", "derived"),
    // A hold or wake reason in it is built from replaced names.
    ("notification_needs_you.answer_reason", "derived"),
    ("hierarchy_holds.reason", "derived"),
    // Every agent text of a kept entry was replaced at the agent call frame
    // before it reached the queue; the person's edit text is typed as is
    // (0063/A5).
    ("hierarchy_kept_entries.body", "frame"),
    ("hierarchy_teams.name", "frame"),
    // The refusal, skip, and failure texts of a run: hold reasons, the wake
    // texts, and the queue answers, built from replaced names and fixed words
    // (0025).
    ("schedule_runs.reason", "derived"),
    // The task name, the task id, and the text of a task directive are
    // fields of `directive.send`; the copies of the id and the session name
    // are built from them and the project name (0052).
    ("agent_tasks.name", "frame"),
    ("agent_tasks.task_id", "frame"),
    ("agent_task_sessions.last_text", "frame"),
    ("agent_task_sessions.session_name", "derived"),
    ("agent_task_sessions.task_id", "derived"),
    ("agent_task_deliveries.task_id", "derived"),
    // The name in a `session.rename` of an agent. The handler replaces the
    // values again, also for the person, and each change of a secret does it
    // in the stored name (0102).
    ("agent_sessions.name", "frame"),
    // An own change of an agent arrives in the fields of `agent.update`; the
    // pending and the raw item values are the replaced frame values, and the
    // approved values are copies of a stored command or folder (0074).
    ("agent_agents.pending_command", "frame"),
    ("agent_agents.pending_folder", "frame"),
    ("agent_agents.approved_command", "derived"),
    ("agent_agents.approved_folder", "derived"),
    ("notification_confirmations.raw_new_command", "frame"),
    ("notification_confirmations.raw_new_folder", "frame"),
    ("notification_confirmations.secret_name", "frame"),
    // The shown values of an item pass the redactor again, and its names and
    // reasons are built from replaced names and fixed words (0074).
    ("notification_confirmations.current_command", "derived"),
    ("notification_confirmations.current_folder", "derived"),
    ("notification_confirmations.new_command", "derived"),
    ("notification_confirmations.new_folder", "derived"),
    ("notification_confirmations.shown_command", "derived"),
    ("notification_confirmations.shown_folder", "derived"),
    ("notification_confirmations.asker_name", "derived"),
    ("notification_confirmations.target_name", "derived"),
    ("notification_confirmations.mark_detail", "derived"),
    ("notification_confirmations.reason", "derived"),
    // The title, the text, and the source are fields of `memory.add` and
    // `memory.replace` (0100/FR-004); the key of a title is built from it.
    ("memory_entries.title", "frame"),
    ("memory_entries.title_key", "derived"),
    ("memory_entries.text", "frame"),
    ("memory_entries.source", "frame"),
    ("memory_entries.author_name", "derived"),
    ("memory_versions.title", "frame"),
    ("memory_versions.text", "frame"),
    ("memory_versions.source", "frame"),
    ("memory_versions.author_name", "derived"),
    ("memory_proposals.title", "frame"),
    ("memory_proposals.reason", "frame"),
    ("memory_proposals.text", "frame"),
    ("memory_proposals.source", "frame"),
    ("memory_proposals.author_name", "derived"),
];

/// Columns that hold ids, fixed words, paths, numbers as text, settings, and
/// what the person typed: no agent-supplied text.
const OTHER_TEXT_COLUMNS: &[&str] = &[
    // The guide that the person wrote for the CEOs. A stored value in it is
    // replaced at the save and at each change of a secret (0096), and again
    // wherever the text leaves the store (0073).
    "agent_ceo_guide.text",
    // The id of the agent, the way and the source that the office chose from
    // fixed words, the fixed reason text, and the numbers of the cut parts of
    // a given briefing (0068/D7).
    // The custom system prompt is what the person typed in the Settings tab
    // (0079). A stored value in it is replaced as in the guide (0096), and
    // again in every text built from it.
    "agent_agents.system_prompt",
    "agent_given_briefings.agent_id",
    "agent_given_briefings.cut_parts",
    "agent_given_briefings.reason",
    "agent_given_briefings.source",
    "agent_given_briefings.way",
    // The id of the CEO that a keep-awake state belongs to (0088).
    "agent_keep_awake.agent_id",
    // The ids, session keys, and fixed words of an item, and the text that
    // the person typed in an answer that was not delivered (0055/OD-6).
    "notification_needs_you.latest_id",
    "notification_needs_you.latest_session",
    "notification_needs_you.report_id",
    "notification_needs_you.report_session",
    "notification_needs_you.answer_entry",
    "notification_needs_you.answer_state",
    "notification_needs_you.answer_report_id",
    "notification_needs_you.answer_text",
    // The id, the fixed word, and the hash of a kept document (0107).
    "notification_needs_you.document_id",
    "notification_needs_you.document_format",
    "notification_needs_you.document_fingerprint",
    "notification_confirmations.document_id",
    "notification_confirmations.document_format",
    "notification_confirmations.document_fingerprint",
    // The ids of a task session, its runs and deliveries, the CLI's own
    // session id, and the fixed words of a delivery end (0052).
    "agent_sessions.task_session_id",
    "agent_task_deliveries.end_reason",
    "agent_task_deliveries.id",
    "agent_task_deliveries.sender_agent_id",
    "agent_task_deliveries.target_agent_id",
    "agent_task_deliveries.task_session_id",
    "agent_task_sessions.agent_id",
    "agent_task_sessions.cli_session_id",
    "agent_task_sessions.id",
    // What the person typed or set in a schedule, and its fixed words and ids (0025).
    "audit_actions.actor_label",
    // The ids, fixed words, and hash of a confirmation item, and the agent
    // ids and the item id that mark an agent change of a definition (0074).
    "agent_agents.agent_command_by",
    "agent_agents.agent_folder_by",
    "agent_agents.pending_item_id",
    "notification_confirmations.action",
    "notification_confirmations.asker_id",
    "notification_confirmations.command_mark",
    "notification_confirmations.expected_agent_ids",
    "notification_confirmations.expected_team_id",
    "notification_confirmations.expected_team_ids",
    "notification_confirmations.expected_temp_ids",
    "notification_confirmations.folder_mark",
    "notification_confirmations.id",
    "notification_confirmations.state",
    "notification_confirmations.target_fingerprint",
    "notification_confirmations.target_id",
    "notification_confirmations.target_kind",
    "schedule_runs.queue_entry",
    "schedule_runs.result",
    "schedule_runs.schedule_id",
    // A temp's id and its name, made of the schedule's name and a number (0034).
    "schedule_runs.temp_id",
    "schedule_runs.temp_name",
    "schedule_runs.via",
    // The ids, the kinds, and the field names of a change are fixed words and
    // identifiers. The names of a maker and a changer are copies of an agent's
    // name read from the tree, which `agent_agents.name` already replaces at
    // its own store (0035).
    "schedule_changes.changer_agent_id",
    "schedule_changes.changer_kind",
    "schedule_changes.changer_name",
    "schedule_changes.fields",
    "schedule_changes.kind",
    "schedule_changes.schedule_id",
    "schedule_schedules.changer_agent_id",
    // The kind and the id of the project or the team whose memory it reviews (0101).
    "schedule_schedules.reviewed_id",
    "schedule_schedules.reviewed_kind",
    "schedule_schedules.changer_kind",
    "schedule_schedules.changer_name",
    "schedule_schedules.maker_agent_id",
    "schedule_schedules.maker_kind",
    "schedule_schedules.maker_name",
    "schedule_schedules.id",
    "schedule_schedules.last_temp_id",
    "schedule_schedules.last_temp_name",
    "schedule_schedules.name",
    "schedule_schedules.name_key",
    "schedule_schedules.off_reason",
    "schedule_schedules.repeat_date",
    "schedule_schedules.repeat_days",
    "schedule_schedules.repeat_kind",
    "schedule_schedules.repeat_time",
    "schedule_schedules.target_agent_id",
    "schedule_schedules.target_kind",
    "schedule_schedules.temp_cli_command",
    "schedule_schedules.temp_parent_id",
    "schedule_schedules.temp_working_folder",
    "schedule_schedules.text",
    "agent_agents.archive_set_id",
    // The actor that archived the agent: `user`, never a typed text (0044).
    "agent_agents.archived_by",
    "agent_agents.id",
    "agent_agents.machine_id",
    "agent_agents.parent_agent_id",
    "agent_agents.project_id",
    "agent_agents.role",
    "agent_agents.status",
    "agent_agents.task_source",
    "agent_agents.team_id",
    "agent_agents.temp_creator",
    "agent_agents.temp_creator_label",
    "agent_agents.temp_creator_maker",
    "agent_agents.working_folder",
    "agent_agents.worktree_base",
    "agent_agents.worktree_branch",
    "agent_agents.worktree_folder",
    "agent_agents.worktree_repository",
    "agent_finished_temps.agent_id",
    "agent_finished_temps.creator",
    "agent_finished_temps.creator_label",
    "agent_finished_temps.creator_maker",
    "agent_finished_temps.id",
    "agent_finished_temps.kept_branch",
    "agent_finished_temps.kept_folder",
    "agent_finished_temps.removal_failure",
    "agent_finished_temps.report_kind",
    "agent_machines.id",
    "agent_machines.name",
    "agent_maintenance.task",
    "agent_office_additions.agent_id",
    "agent_projects.folder",
    "agent_projects.id",
    "agent_projects.name",
    "agent_projects.name_key",
    "agent_session_processes.boot",
    "agent_session_processes.kind",
    "agent_session_processes.session_id",
    "agent_session_processes.state",
    "agent_session_processes.sweep_outcome",
    "agent_sessions.additions_snapshot",
    "agent_sessions.agent_id",
    "agent_sessions.cli_session_id",
    "agent_sessions.continued_from",
    "agent_sessions.exit_result",
    // The folder the session started in, like `agent_agents.working_folder`,
    // and the lower-cased file stem of the command's first word (0037).
    "agent_sessions.folder",
    "agent_sessions.id",
    "agent_sessions.program",
    "agent_settings.key",
    "agent_settings.value",
    "audit_actions.action",
    "audit_actions.actor",
    "audit_actions.target_agent_id",
    // The person and the CEO and team lead agents write a card (0030); the
    // title and the note are listed with the agent text, as frame. The
    // project and the assignee are ids that the office checks against its
    // projects and agents, the changer kind is one of three constants, and the
    // changer name is copied from the stored name of an agent (derived).
    "board_cards.assignee_id",
    "board_cards.changed_by",
    "board_cards.id",
    "board_cards.project_id",
    "board_cards.request_key",
    "board_cards.status",
    // The card of an entry or a comment, the kind and the actor kind (one of
    // a few constants), the author kind, the id of the author agent (checked
    // against the office), and the ids that a comment mentions (kept only
    // when they name an agent of the office).
    "board_activity.actor",
    "board_activity.card_id",
    "board_activity.kind",
    // The card and the id of the author agent (checked against the office), the
    // kind of file (one of a few constants), and the author kind.
    "board_attachments.author",
    "board_attachments.author_agent_id",
    "board_attachments.card_id",
    "board_attachments.id",
    "board_attachments.kind",
    "board_comments.author",
    "board_comments.author_agent_id",
    "board_comments.card_id",
    "board_comments.id",
    "board_comments.mention_ids",
    "board_comments.request_key",
    "hierarchy_kept_entries.delivery_id",
    "hierarchy_kept_entries.entry_id",
    "hierarchy_kept_entries.target_id",
    "hierarchy_holds.scope",
    "hierarchy_holds.set_by",
    "hierarchy_team_members.agent_id",
    "hierarchy_team_members.team_id",
    "hierarchy_teams.id",
    "hierarchy_teams.lead_agent_id",
    "hierarchy_teams.name_key",
    "hierarchy_teams.project_id",
    // The ids and the fixed words of a memory entry (0100).
    "memory_entries.id",
    "memory_entries.scope_kind",
    "memory_entries.scope_id",
    "memory_entries.state",
    "memory_entries.kind",
    "memory_entries.author_kind",
    "memory_entries.author_id",
    "memory_versions.entry_id",
    "memory_versions.kind",
    "memory_versions.author_kind",
    "memory_versions.author_id",
    "memory_proposals.id",
    "memory_proposals.entry_id",
    "memory_proposals.action",
    "memory_proposals.kind",
    "memory_proposals.author_kind",
    "memory_proposals.author_id",
    "memory_proposals.state",
    "memory_flags.entry_id",
    "memory_flags.reason",
    "memory_flags.other_entry_id",
    // The address and the model that the person picked for the search by
    // meaning (0120); no agent writes them.
    "memory_meaning.address",
    "memory_meaning.digest",
    "memory_meaning.model",
    "memory_meaning.program",
    "memory_meaning.reach",
    "memory_scopes.scope_kind",
    "memory_scopes.scope_id",
    "memory_vectors.entry_id",
    "notification_needs_you.agent_id",
    "notification_needs_you.latest_kind",
    "notification_needs_you.origin",
    "notification_notifications.agent_id",
    "notification_notifications.event",
    "notification_notifications.id",
    "secret_grants.agent_id",
    "secret_grants.secret_id",
    "secret_secrets.id",
    "secret_secrets.name",
    "secret_store.custody",
    "template_templates.body",
    "template_templates.id",
    "template_templates.kind",
    "template_templates.name",
    "template_templates.name_key",
];

/// Every TEXT column of the office database.
fn text_columns(database: &std::path::Path) -> std::collections::BTreeSet<String> {
    let connection = Connection::open(database).expect("database");
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .expect("tables")
        .query_map([], |row| row.get(0))
        .expect("query")
        .map(|row| row.expect("row"))
        .collect();
    let mut columns = std::collections::BTreeSet::new();
    for table in tables {
        let mut info = connection
            .prepare(&format!("PRAGMA table_info({table})"))
            .expect("info");
        let found: Vec<(String, String)> = info
            .query_map([], |row| Ok((row.get(1)?, row.get(2)?)))
            .expect("query")
            .map(|row| row.expect("row"))
            .collect();
        for (column, kind) in found {
            if kind.eq_ignore_ascii_case("TEXT") {
                columns.insert(format!("{table}.{column}"));
            }
        }
    }
    columns
}

/// A column that is added later fails this test until someone decides whether
/// it can hold agent-supplied text, and if it can, where the value is replaced
/// before it is written (0026/FR-012, the enumeration of the storing points).
#[tokio::test]
async fn every_text_column_is_decided_to_hold_agent_text_or_not() {
    let office = Office::open().await;
    let found = text_columns(&office.serving.office.config.database_path());
    let decided: std::collections::BTreeSet<String> = AGENT_TEXT_COLUMNS
        .iter()
        .map(|(column, _)| (*column).to_owned())
        .chain(OTHER_TEXT_COLUMNS.iter().map(|column| (*column).to_owned()))
        .collect();

    let undecided: Vec<&String> = found.difference(&decided).collect();
    let gone: Vec<&String> = decided.difference(&found).collect();

    assert!(
        undecided.is_empty(),
        "decide whether these hold agent-supplied text (0026/FR-012): {undecided:?}"
    );
    assert!(gone.is_empty(), "these columns no longer exist: {gone:?}");
    office.serving.stop().await;
}

#[tokio::test]
async fn output_that_ends_with_the_first_byte_of_a_value_is_not_held_back() {
    // The CLI outlives the wait below, so only the release after a pause, not
    // the end of the output, can store the last byte.
    let office = Office::open().await;
    let mut client = office.client().await;
    let body = "FIRST=$(printf %s \"$VALUE\" | cut -c1-1)\n\
                printf 'last byte %s' \"$FIRST\"\nsleep 120\n";
    agent_that_runs(&office, &mut client, "pauser", body).await;
    let folder = data_folder(&office);

    let stored = wait_for("the last byte in the stored output", || {
        let bytes = data_folder_bytes(&folder);
        contains(&bytes, &format!("last byte {}", &FIRST_VALUE[..1])).then_some(bytes)
    })
    .await;

    assert!(!contains(&stored, FIRST_VALUE));
    office.serving.stop().await;
}

/// A board agent writes a card, and the value it names in the title and the
/// note is replaced at the frame before the card is stored (0030).
#[tokio::test]
async fn a_card_that_an_agent_writes_carries_the_placeholder_in_its_title_and_note() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = agent_that_runs(&office, &mut client, "writer", "sleep 60\n").await;
    hierarchy_application::CreateTeamHandler::new(
        team_store(&office),
        std::sync::Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: "The Team".to_owned(),
            project_id: None,
            lead_agent_id: agent_id.parse().expect("agent id"),
        },
    )
    .expect("team");
    let caller = caller_of(office.records_path(), "writer").await;

    let made = call(
        &caller,
        "board.create",
        &json!({
            "title": format!("rotate {FIRST_VALUE}"),
            "note": format!("the key is {FIRST_VALUE}"),
            "status": "todo",
            "request_key": "key-a",
        }),
    )
    .await;

    assert_eq!(made["ok"], true, "{made}");
    assert_eq!(
        made["result"]["card"]["title"],
        format!("rotate {PLACEHOLDER}"),
        "{made}"
    );
    let got = client
        .ask(
            "board.get",
            json!({"card_id": made["result"]["card"]["id"]}),
        )
        .await;
    assert_eq!(
        got["result"]["card"]["note"],
        format!("the key is {PLACEHOLDER}"),
        "{got}"
    );
    let folder = data_folder(&office);
    let _running = office.serving.stop().await;
    assert!(!contains(&data_folder_bytes(&folder), FIRST_VALUE));
}

/// A board agent adds a file whose name holds the value: the row, the answer,
/// and the activity keep the placeholder, and the file is still found by its
/// real name (0090/FR-012).
#[tokio::test]
async fn a_file_that_an_agent_adds_carries_the_placeholder_in_its_name() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = agent_that_runs(&office, &mut client, "attacher", "sleep 60\n").await;
    hierarchy_application::CreateTeamHandler::new(
        team_store(&office),
        std::sync::Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: "The Team".to_owned(),
            project_id: None,
            lead_agent_id: agent_id.parse().expect("agent id"),
        },
    )
    .expect("team");
    let caller = caller_of(office.records_path(), "attacher").await;
    let card = client
        .ask(
            "board.create",
            json!({"title": "Task", "note": "", "status": "todo", "request_key": "task"}),
        )
        .await;
    let file_name = format!("key-{FIRST_VALUE}.txt");
    std::fs::write(
        std::path::Path::new(office.work_path()).join(&file_name),
        b"text",
    )
    .expect("file");

    let added = call(
        &caller,
        "board.attachment.add",
        &json!({"card_id": card["result"]["card"]["id"], "path": file_name}),
    )
    .await;

    assert_eq!(added["ok"], true, "{added}");
    assert_eq!(
        added["result"]["attachment"]["name"],
        format!("key-{PLACEHOLDER}.txt"),
        "{added}"
    );
    let folder = data_folder(&office);
    let _running = office.serving.stop().await;
    assert!(!contains(&data_folder_bytes(&folder), FIRST_VALUE));
}

fn team_store(
    office: &Office,
) -> std::sync::Arc<dyn hierarchy_application::common::interfaces::HierarchyStore> {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    std::sync::Arc::new(
        hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository::new(
            agent_infrastructure::persistence::SharedConnection::new(connection).handle(),
            hierarchy_infrastructure::services::agent_places::AgentPlaces::new(),
        ),
    )
}
