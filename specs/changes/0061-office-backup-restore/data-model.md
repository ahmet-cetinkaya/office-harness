# 0061 data model

What the export file holds, how its records refer to each other, and which stored data each record comes from. The file is one JSON document in one format version (A2 of the spec). The values are the "Carried" rows of the table of Context in `SPEC.md`; this file adds the shape.

Read on 2026-12-13 at base `c39ec45`. The agent archive (0044, `feat/0044-agent-archive`) and the task sessions (0052, `feat/0052-task-sessions`) are read from their branches. Both are not on `main`, so T1 of the plan re-reads their final scripts before any code.

## Document

```text
{
  "format": "office-harness-office",
  "version": 1,
  "counts": { "projects": n, "agents": n, "teams": n, "templates": n, "schedules": n,
              "cards": n, "tasks": n, "task_sessions": n },
  "settings": { "<key>": <value>, ... },
  "projects": [ ... ], "agents": [ ... ], "teams": [ ... ], "templates": [ ... ],
  "schedules": [ ... ], "cards": [ ... ], "tasks": [ ... ], "task_sessions": [ ... ]
}
```

- Unknown top-level keys and unknown keys inside any record are refused (FR-004). The check is the parser's own: every record type denies unknown fields.
- `counts` is a convenience for the person and for a cut-file check; an import compares each count with the records it read and refuses a difference.
- The `format` and `version` keys come first in the document, and an import reads that header alone before the strict parse, so a newer version is refused as such.
- `teams[].members` is derived from `agents[].team` and the file is refused when the two disagree.
- Key order is fixed (the order above) and records are in rowid order (the order that the office shows the tree in), so two exports of one office are equal byte for byte.

## Links

A record refers to another record of the file by `ref`, a short text that is local to the file (`p1`, `a7`, `t2`). A new identity is made at import (FR-006), except a task id.

A link to something that the file does not carry is the object `{ "not_carried": "<name that the office shows>" }`. A link field holds one of: `null` (no link), `{ "ref": "<ref>" }`, or `{ "not_carried": "<name>" }`. A `ref` that no record of the file holds is refused (FR-004), and so is a `not_carried` link in a field that is not a link field.

## Records

| Record | Fields | Source (table, column) |
|---|---|---|
| `projects[]` | `ref`, `name`, `folder` | `agent_projects` (`name`, `folder`) |
| `agents[]` | `ref`, `name`, `command`, `working_folder`, `project` (ref or null), `role` (`ceo`, `lead`, `member`, or null), `parent` (link), `team` (ref or null), `created_at`, `flags` (list of text), `startup_prompt` (text or null), `env_names` (list of text; each is written with no value, `null`, never as an empty text, which the office reads as a value set on purpose), `holds` (list), `archive` (object or null), `worktree_branch` (text or null) | `agent_agents`, `agent_office_additions.additions` JSON (`flags`, `startup_prompt`, `env` names only), `hierarchy_holds`, archive columns of 0044, worktree columns of script 0007 |
| `agents[].holds[]` | `set_by` (`person` or `office`), `reason` (text or null), `since` | `hierarchy_holds` rows whose scope is the agent (`set_by` `user` or `office`) |
| `agents[].archive` | `archived_at`, `archived_by`, `archive_set` (a group label local to the file, not a link; each label becomes one new id) | `archived_at`, `archived_by`, `archive_set_id` of 0044; the last place is the agent's own `role`, `parent`, `team` (0044 keeps them) |
| `teams[]` | `ref`, `name`, `project` (ref or null), `lead` (link), `members` (list of refs), `created_at` | `hierarchy_teams`, `hierarchy_team_members` |
| `templates[]` | `kind` (`agent` or `team`), `name`, `body` | `template_templates` (`body` JSON, every env value `null`, as 0009 writes it) |
| `schedules[]` | `name`, `text`, `target`, `repeat`, `maker` | `schedule_schedules` |
| `schedules[].target` | `{ "agent": link }` or `{ "new_temp": { "parent": link, "command", "working_folder", "own_worktree" } }` | `target_kind`, `target_agent_id`, `temp_*` columns |
| `schedules[].repeat` | the repeat rule as `schedule` stores it: kind, time, date, days, hours | `repeat_*` columns |
| `schedules[].maker` | `{ "person": true }` or `{ "agent": link }` | `maker_kind`, `maker_agent_id`, `maker_agent_name` |
| `cards[]` | `title`, `note`, `column` (`todo`, `doing`, `blocked`, `done`), `order` (position in the column), `project` (ref or null), `assignee` (link) | `board_cards` (`title`, `note`, `status`, `seq`, `project_id`, `assignee_id`) |
| `tasks[]` | `task_id`, `name`, `first_sent_at` | `agent_tasks` |
| `task_sessions[]` | `agent` (link), `task_id`, `session_name`, `name_in_cli`, `started_at`, `last_used_at`, `last_text` (text or null) | `agent_task_sessions` without `cli_session_id` and `submitted_at` |

Notes that decide the shape:

- **Environment.** Only the names are written (`env_names`), never a value. A value would need a field that the format does not define, so a hand-edited file with a value is refused as an unknown field (FR-004); a template body keeps the 0009 shape with `null` values, and a non-null value there is refused.
- **Own worktree.** An agent with an own worktree is written with the repository folder and the subfolder that `definition_of` gives, as 0010 writes a template made from an agent, and with `worktree_branch` as plain text. The import never reads `worktree_branch` back into a column (A8).
- **Creation order.** `created_at` is written as it is, and agents and teams are listed in rowid order. An import writes the same `created_at` and inserts in file order, so the tree keeps its order (SC-001).
- **Holds.** `since` is kept. `set_by` `office` keeps its reason text. The office hold (scope `office`) is not written.
- **Machine.** No machine field: an import gives every agent the one machine row of this office.
- **Settings.** `settings` holds the carried keys that `agent_settings` stores, with the wire value of each key (T1 fixes the list from `SettingKey::ALL`): `quiet_period_ms`, `output_line_limit`, `stop_grace_ms`, `idle_sleep_minutes`, `hook_status`, `worktree_dependency_links`, `temp_cap`, `temp_idle_minutes`, `schedule_cap`, `limit_schedules_per_agent`, `agents_manage_schedules`, `agents_edit_definitions`, and the eight `limit_*_per_agent` and `limit_directives_per_target` rate limits. Not carried: `focus_shortcut`, `last_view`, `app_shortcuts`, `code_editor`, `terminal_appearance`.
- **Secret placeholders.** Every string of every record (and each key's text value) is scanned. `[secret NAME]` becomes `[secret]`; the count is the number of replacements.

## Not carried, with the stored data it covers

| Stored data | Why |
|---|---|
| `agent_machines`, `agent_sessions`, `agent_session_processes`, `agent_finished_temps`, `agent_maintenance`, `agent_task_deliveries` | machine, session, temp, and upkeep state |
| `agent_agents`: `status`, `task_text`, `task_set_at`, `task_source`, `machine_id`, `definition_version`, `temp_*`, worktree `base` and `folder` | runtime state, machine, temps, counters, files |
| `schedule_runs`, `schedule_changes`, `schedule_schedules`: `next_due`, `last_handled_due`, `last_missed`, `off_reason`, `version`, `changer_*`, `last_temp_*` | history and counters; the import sets `off_reason` |
| `board_cards`: `version`, `request_key`, `changed_by*`, `revision` | counters and history |
| `secret_secrets`, `secret_grants`, `secret_store` | 0026/FR-014 |
| `notification_*`, `audit_actions` | history |
| `hierarchy_holds` scope `office` | state of a running office |
| Directive queue | in memory only |

The coverage check of T1 holds this table as data: every table and column of the office database, after all scripts ran, and every setting key, is `Carried` or `NotCarried` with its reason. A table, column, or key in neither fails the check (SC-009).

## Import order

One transaction, parents before children, so that every foreign key holds (`PRAGMA foreign_keys = ON`):

1. Check the office is empty (Terms).
2. `agent_projects`, then `agent_agents` with `status` stopped and the one machine row, `agent_office_additions`.
3. `hierarchy_teams`, `hierarchy_team_members`, then the place columns of the agents (role, parent, team), `hierarchy_holds`.
4. Archive columns of 0044.
5. `template_templates`, `board_cards`.
6. `agent_tasks`, then `agent_task_sessions` with `can_reopen = 0` and `cli_session_id` NULL.
7. `schedule_schedules` with `switched_on = 0` and the off reason of FR-007.
8. `agent_settings`.

The new agent ids, team ids, and schedule ids come from the one map `ref -> new id` that the import builds before the first write.
