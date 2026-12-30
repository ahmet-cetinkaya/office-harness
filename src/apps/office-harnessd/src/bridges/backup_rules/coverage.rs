// SPDX-License-Identifier: AGPL-3.0-or-later

//! What an office backup carries and what it leaves out, as data (0061 D13,
//! data-model.md). A test migrates a new database, starts a scratch server,
//! and fails when a table, a column, a setting key, or an entry of the data
//! folder is in neither list, so a later change cannot add stored data
//! without saying what the backup does with it. The format snapshot takes its
//! lines from `carried_lines`.

use backup_domain::MEMORY_VERSION;

/// What the backup does with one column, one setting key, or one entry of the
/// data folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    Carried,
    /// Only a file of this format version or a later one holds it.
    CarriedSince(u32),
    NotCarried(&'static str),
}

/// What the backup does with one table. A table that is not carried covers
/// all its columns; a table that is carried lists each of its columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableCoverage {
    NotCarried(&'static str),
    Columns(&'static [(&'static str, Coverage)]),
}

const CARRIED: Coverage = Coverage::Carried;
const CARRIED_WITH_MEMORY: Coverage = Coverage::CarriedSince(MEMORY_VERSION);
const NEW_IDENTITY: Coverage = Coverage::NotCarried("a new identity is made at import");
const DERIVED: Coverage = Coverage::NotCarried("derived from a carried column at import");
const RUNTIME_STATE: Coverage = Coverage::NotCarried("state of a running office");
const COUNTER: Coverage = Coverage::NotCarried("counter or history, restarted at import");
const SETTING_KEY: Coverage = Coverage::NotCarried("carried by key, see the setting lines");
const MIGRATION_LEDGER: TableCoverage = TableCoverage::NotCarried("migration ledger");
const HISTORY: TableCoverage = TableCoverage::NotCarried("history");
const RUNTIME_TABLE: TableCoverage =
    TableCoverage::NotCarried("machine, session, temp, and upkeep state");
const SECRET_TABLE: TableCoverage =
    TableCoverage::NotCarried("a secret, its name, and its grants never leave the office");

/// Every table of the migrated office database (the bookkeeping tables that
/// SQLite keeps itself are not stored data and are left out by the check).
pub const TABLES: &[(&str, TableCoverage)] = &[
    (
        "agent_projects",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("name", CARRIED),
            ("name_key", DERIVED),
            ("folder", CARRIED),
        ]),
    ),
    (
        "agent_agents",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("name", CARRIED),
            ("name_key", DERIVED),
            ("command", CARRIED),
            ("working_folder", CARRIED),
            ("project_id", CARRIED),
            (
                "machine_id",
                Coverage::NotCarried("the import gives the one machine of this office"),
            ),
            ("status", RUNTIME_STATE),
            ("created_at", CARRIED),
            ("role", CARRIED),
            ("parent_agent_id", CARRIED),
            ("team_id", CARRIED),
            ("task_text", RUNTIME_STATE),
            ("task_set_at", RUNTIME_STATE),
            ("task_source", RUNTIME_STATE),
            (
                "worktree_repository",
                Coverage::NotCarried(
                    "a folder of this machine; the file holds the definition the agent has",
                ),
            ),
            (
                "worktree_base",
                Coverage::NotCarried("a file of this machine"),
            ),
            ("worktree_branch", CARRIED),
            (
                "worktree_folder",
                Coverage::NotCarried("a file of this machine"),
            ),
            (
                "temp_objective",
                Coverage::NotCarried("temps are not carried"),
            ),
            (
                "temp_creator",
                Coverage::NotCarried("temps are not carried"),
            ),
            (
                "temp_creator_label",
                Coverage::NotCarried("temps are not carried"),
            ),
            (
                "temp_creator_maker",
                Coverage::NotCarried("temps are not carried"),
            ),
            ("definition_version", COUNTER),
            ("archived_at", CARRIED),
            ("archived_by", CARRIED),
            // Carried as a label local to the file; each label is a new set.
            ("archive_set_id", CARRIED),
            // An imported agent starts as never approved, so an agent's grant
            // request for it shows both values as not approved (0074 FR-010).
            (
                "approved_command",
                Coverage::NotCarried("an approval of the person on this office"),
            ),
            (
                "approved_folder",
                Coverage::NotCarried("an approval of the person on this office"),
            ),
            ("agent_command_by", RUNTIME_STATE),
            ("agent_command_at", RUNTIME_STATE),
            ("agent_folder_by", RUNTIME_STATE),
            ("agent_folder_at", RUNTIME_STATE),
            ("pending_command", RUNTIME_STATE),
            ("pending_folder", RUNTIME_STATE),
            ("pending_item_id", RUNTIME_STATE),
            (
                "persona",
                Coverage::NotCarried(
                    "added after format version 1; a later format version carries it",
                ),
            ),
            (
                "system_prompt",
                Coverage::NotCarried(
                    "added after format version 1; a later format version carries it",
                ),
            ),
            (
                "is_expert_mode",
                Coverage::NotCarried(
                    "added after format version 1; a later format version carries it",
                ),
            ),
            (
                "keep_awake",
                Coverage::NotCarried("backup format v1 stays unchanged; a restored CEO has it off"),
            ),
        ]),
    ),
    (
        "agent_office_additions",
        TableCoverage::Columns(&[
            ("agent_id", NEW_IDENTITY),
            ("additions", CARRIED),
            ("updated_at", COUNTER),
        ]),
    ),
    (
        "agent_settings",
        TableCoverage::Columns(&[("key", SETTING_KEY), ("value", SETTING_KEY)]),
    ),
    (
        "agent_tasks",
        TableCoverage::Columns(&[
            ("task_id", CARRIED),
            ("name", CARRIED),
            ("first_sent_at", CARRIED),
        ]),
    ),
    (
        "agent_task_sessions",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("agent_id", CARRIED),
            ("task_id", CARRIED),
            ("session_name", CARRIED),
            ("name_in_cli", CARRIED),
            (
                "cli_session_id",
                Coverage::NotCarried("a session of the CLI on this machine"),
            ),
            (
                "can_reopen",
                Coverage::NotCarried("no CLI session comes in, so none reopens"),
            ),
            ("started_at", CARRIED),
            ("last_used_at", CARRIED),
            ("last_text", CARRIED),
            ("submitted_at", COUNTER),
            (
                "named_by_person",
                Coverage::NotCarried("a name that came in is open to agents again"),
            ),
        ]),
    ),
    ("agent_machines", RUNTIME_TABLE),
    ("agent_sessions", RUNTIME_TABLE),
    ("agent_session_processes", RUNTIME_TABLE),
    ("agent_finished_temps", RUNTIME_TABLE),
    ("agent_maintenance", RUNTIME_TABLE),
    ("agent_task_deliveries", RUNTIME_TABLE),
    ("agent_keep_awake", RUNTIME_TABLE),
    (
        "agent_given_briefings",
        TableCoverage::NotCarried("the briefing of a session; the next start gives a new one"),
    ),
    (
        "agent_ceo_guide",
        TableCoverage::NotCarried(
            "an office-wide text of this app; a restored office starts with the default guide",
        ),
    ),
    ("hierarchy_kept_entries", RUNTIME_TABLE),
    (
        "hierarchy_teams",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("name", CARRIED),
            ("name_key", DERIVED),
            ("project_id", CARRIED),
            ("lead_agent_id", CARRIED),
            ("created_at", CARRIED),
        ]),
    ),
    (
        "hierarchy_team_members",
        TableCoverage::Columns(&[
            ("agent_id", CARRIED),
            ("team_id", CARRIED),
            (
                "joined_at",
                Coverage::NotCarried("the tree shows the agents' order, not the join time"),
            ),
        ]),
    ),
    (
        "hierarchy_holds",
        TableCoverage::Columns(&[
            ("scope", CARRIED),
            ("set_by", CARRIED),
            ("reason", CARRIED),
            ("since", CARRIED),
        ]),
    ),
    (
        "template_templates",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("name", CARRIED),
            ("name_key", DERIVED),
            ("kind", CARRIED),
            ("body", CARRIED),
            ("updated_at", COUNTER),
        ]),
    ),
    (
        "schedule_schedules",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("name", CARRIED),
            ("name_key", DERIVED),
            ("text", CARRIED),
            ("target_kind", CARRIED),
            ("target_agent_id", CARRIED),
            ("temp_parent_id", CARRIED),
            ("temp_cli_command", CARRIED),
            ("temp_working_folder", CARRIED),
            ("temp_own_worktree", CARRIED),
            ("last_temp_id", COUNTER),
            ("last_temp_name", COUNTER),
            ("repeat_kind", CARRIED),
            ("repeat_date", CARRIED),
            ("repeat_time", CARRIED),
            ("repeat_days", CARRIED),
            ("repeat_hours", CARRIED),
            (
                "switched_on",
                Coverage::NotCarried("every imported schedule is off"),
            ),
            ("anchor", COUNTER),
            ("next_due", COUNTER),
            ("last_handled_due", COUNTER),
            ("last_missed", COUNTER),
            (
                "off_reason",
                Coverage::NotCarried("the import sets the reason"),
            ),
            ("notified_since_success", COUNTER),
            ("maker_kind", CARRIED),
            ("maker_agent_id", CARRIED),
            ("maker_name", CARRIED),
            ("reviewed_kind", CARRIED_WITH_MEMORY),
            ("reviewed_id", CARRIED_WITH_MEMORY),
            ("changer_kind", COUNTER),
            ("changer_agent_id", COUNTER),
            ("changer_name", COUNTER),
            ("version", COUNTER),
        ]),
    ),
    ("schedule_runs", HISTORY),
    ("schedule_changes", HISTORY),
    (
        "board_cards",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("title", CARRIED),
            ("note", CARRIED),
            ("status", CARRIED),
            ("seq", CARRIED),
            ("version", COUNTER),
            ("request_key", COUNTER),
            ("project_id", CARRIED),
            ("assignee_id", CARRIED),
            ("changed_by", COUNTER),
            ("changed_by_name", COUNTER),
            ("revision", COUNTER),
            (
                "created_at",
                Coverage::NotCarried(
                    "an imported card shows its time as not known; a later format version carries it",
                ),
            ),
            (
                "changed_at",
                Coverage::NotCarried(
                    "an imported card shows its time as not known; a later format version carries it",
                ),
            ),
        ]),
    ),
    // The comments and the activity of a card stay with this office; an
    // imported card starts with none, and its activity says that its history
    // was not kept.
    ("board_comments", HISTORY),
    ("board_activity", HISTORY),
    // The files are not in the backup either, so the rows stay with them.
    (
        "board_attachments",
        TableCoverage::NotCarried(
            "the attached files stay with this office; no row or file is exported",
        ),
    ),
    (
        "memory_entries",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("scope_kind", CARRIED_WITH_MEMORY),
            ("scope_id", CARRIED_WITH_MEMORY),
            ("state", CARRIED_WITH_MEMORY),
            ("version", COUNTER),
            ("title", CARRIED_WITH_MEMORY),
            ("title_key", DERIVED),
            ("text", CARRIED_WITH_MEMORY),
            ("kind", CARRIED_WITH_MEMORY),
            ("source", CARRIED_WITH_MEMORY),
            ("author_kind", CARRIED_WITH_MEMORY),
            ("author_id", NEW_IDENTITY),
            ("author_name", CARRIED_WITH_MEMORY),
            ("has_person_word", CARRIED_WITH_MEMORY),
            ("changed_at", CARRIED_WITH_MEMORY),
            // The entries stand in this order in the file.
            ("state_changed_at", COUNTER),
            ("last_read_at", COUNTER),
            ("pinned_at", CARRIED_WITH_MEMORY),
            ("added_change_number", COUNTER),
            ("change_number", COUNTER),
            ("confirmed_at", COUNTER),
            ("source_was_file", COUNTER),
        ]),
    ),
    ("memory_versions", HISTORY),
    (
        "memory_proposals",
        TableCoverage::Columns(&[
            ("id", NEW_IDENTITY),
            ("entry_id", DERIVED),
            ("action", CARRIED_WITH_MEMORY),
            ("base_version", CARRIED_WITH_MEMORY),
            ("title", CARRIED_WITH_MEMORY),
            ("text", CARRIED_WITH_MEMORY),
            ("kind", CARRIED_WITH_MEMORY),
            ("source", CARRIED_WITH_MEMORY),
            ("reason", CARRIED_WITH_MEMORY),
            ("author_kind", CARRIED_WITH_MEMORY),
            ("author_id", NEW_IDENTITY),
            ("author_name", CARRIED_WITH_MEMORY),
            ("made_at", CARRIED_WITH_MEMORY),
            ("state", DERIVED),
            ("state_changed_at", COUNTER),
            ("change_number", COUNTER),
        ]),
    ),
    (
        "memory_counters",
        TableCoverage::NotCarried("a counter, restarted at import"),
    ),
    (
        "memory_scopes",
        TableCoverage::NotCarried("what the person has seen, a counter, and the daily check"),
    ),
    (
        "memory_flags",
        TableCoverage::NotCarried("the daily check finds them again"),
    ),
    (
        "memory_meaning",
        TableCoverage::NotCarried("a model program of this computer or its network"),
    ),
    (
        "memory_vectors",
        TableCoverage::NotCarried("the model gives them again"),
    ),
    ("secret_secrets", SECRET_TABLE),
    ("secret_grants", SECRET_TABLE),
    ("secret_store", SECRET_TABLE),
    ("notification_notifications", HISTORY),
    ("notification_needs_you", HISTORY),
    // A confirmation item names agents by the ids of this office (0074).
    ("notification_confirmations", HISTORY),
    ("audit_actions", HISTORY),
    ("agent_schema_version", MIGRATION_LEDGER),
    ("audit_schema_version", MIGRATION_LEDGER),
    ("memory_schema_version", MIGRATION_LEDGER),
    ("notification_schema_version", MIGRATION_LEDGER),
    ("template_schema_version", MIGRATION_LEDGER),
    ("schedule_schema_version", MIGRATION_LEDGER),
    ("secret_schema_version", MIGRATION_LEDGER),
    ("board_schema_version", MIGRATION_LEDGER),
    ("hierarchy_schema_version", MIGRATION_LEDGER),
];

const MACHINE_SETTING: Coverage =
    Coverage::NotCarried("a choice of this machine or this desktop app");

/// A setting of 0074 that the export format of version 1 has no line for; an
/// import keeps its default. Carrying it needs a format change of its own.
const NOT_YET_CARRIED: Coverage =
    Coverage::NotCarried("the export format has no line for it yet; the default applies");

/// As `NOT_YET_CARRIED`, for a switch whose default is the riskier choice.
const SET_TO_OFF: Coverage =
    Coverage::NotCarried("the export format has no line for it yet; an import sets it to off");

/// Every key of `SettingKey::ALL`, by its stored name. The office limits are
/// carried; what belongs to the machine or the desktop app is not (OD-17).
pub const SETTINGS: &[(&str, Coverage)] = &[
    ("quiet_period_ms", CARRIED),
    ("output_line_limit", CARRIED),
    ("focus_shortcut", MACHINE_SETTING),
    ("stop_grace_ms", CARRIED),
    ("last_view", MACHINE_SETTING),
    ("limit_directives_per_agent", CARRIED),
    ("limit_directives_per_target", CARRIED),
    ("limit_creates_per_agent", CARRIED),
    ("limit_lifecycle_per_agent", CARRIED),
    ("limit_reports_per_agent", CARRIED),
    ("limit_secret_reads_per_agent", CARRIED),
    ("limit_board_changes_per_agent", CARRIED),
    ("limit_schedule_changes_per_agent", CARRIED),
    ("idle_sleep_minutes", CARRIED),
    ("temp_cap", CARRIED),
    ("temp_idle_minutes", CARRIED),
    ("worktree_dependency_links", CARRIED),
    ("hook_status", CARRIED),
    ("schedule_cap", CARRIED),
    ("agents_manage_schedules", CARRIED),
    ("agents_edit_definitions", CARRIED),
    ("limit_schedules_per_agent", CARRIED),
    ("app_shortcuts", MACHINE_SETTING),
    ("code_editor", MACHINE_SETTING),
    ("terminal_appearance", MACHINE_SETTING),
    ("agents_change_structure", SET_TO_OFF),
    ("limit_structure_changes_per_agent", NOT_YET_CARRIED),
    ("limit_memory_writes_per_agent", NOT_YET_CARRIED),
    ("setup_state", MACHINE_SETTING),
    ("agent_language", NOT_YET_CARRIED),
    ("system_language", MACHINE_SETTING),
];

const OFFICE_FILE: Coverage = Coverage::NotCarried("a file of this office on this machine");
const SECRET_FILE: Coverage =
    Coverage::NotCarried("keeps the store key of the secrets, which never leave");

/// Every entry that a start of the server makes in a new data folder, by its
/// name in the folder. The database is carried through its tables; no file is
/// copied.
pub const DATA_FOLDER: &[(&str, Coverage)] = &[
    (
        "office.db",
        Coverage::NotCarried("carried through its tables, not as a file"),
    ),
    (
        "office.db-wal",
        Coverage::NotCarried("the write log of the database"),
    ),
    (
        "office.db-shm",
        Coverage::NotCarried("the shared memory of the database"),
    ),
    ("server.lock", OFFICE_FILE),
    ("server.log", OFFICE_FILE),
    ("server.json", OFFICE_FILE),
    (
        "token",
        Coverage::NotCarried("the token of this office, never leaves it"),
    ),
    ("secret-office-id", SECRET_FILE),
    ("secrets.key", SECRET_FILE),
    ("output", OFFICE_FILE),
    ("documents", OFFICE_FILE),
    (
        "private",
        Coverage::NotCarried(
            "holds the database, the token, the keys, the log, the output, and the documents",
        ),
    ),
    (
        "MOVED-private-files.txt",
        Coverage::NotCarried("a note that names the private folder"),
    ),
    (
        "attachments",
        Coverage::NotCarried("the files that are attached to cards stay with this office"),
    ),
    ("hooks", OFFICE_FILE),
    (
        "instructions",
        Coverage::NotCarried("the start instructions that the office writes again at each start"),
    ),
    ("bin", OFFICE_FILE),
    (
        "call",
        Coverage::NotCarried("leads to the program of this server, which makes it at each start"),
    ),
    ("worktrees", OFFICE_FILE),
];

/// The part of the manifest that a file of `version` carries, as sorted lines:
/// `column <table>.<column>` and `setting <key>`. The snapshot of a format
/// version holds these lines.
#[must_use]
pub fn carried_lines(version: u32) -> Vec<String> {
    let is_carried = |coverage: Coverage| match coverage {
        Coverage::Carried => true,
        Coverage::CarriedSince(first) => version >= first,
        Coverage::NotCarried(_) => false,
    };
    let columns = TABLES.iter().flat_map(|(table, coverage)| match coverage {
        TableCoverage::Columns(columns) => columns
            .iter()
            .filter(|(_, coverage)| is_carried(*coverage))
            .map(|(column, _)| format!("column {table}.{column}"))
            .collect(),
        TableCoverage::NotCarried(_) => Vec::new(),
    });
    let settings = SETTINGS
        .iter()
        .filter(|(_, coverage)| is_carried(*coverage))
        .map(|(key, _)| format!("setting {key}"));
    let mut lines: Vec<String> = columns.chain(settings).collect();
    lines.sort();
    lines
}
