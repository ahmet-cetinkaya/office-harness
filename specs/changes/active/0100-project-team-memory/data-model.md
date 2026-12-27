# Data model of the memory (0100 and 0101)

The module `memory` owns every table with the prefix `memory_` in the office database and runs its own migrations (ledger `memory_schema_version`). `0001_memory.sql` comes with 0100, `0002_memory_checks.sql` with 0101. No table has a foreign key to a table of another module; the host removes the rows of a scope that is gone (PLAN D5).

A scope is the pair `scope_kind` (`project` or `team`) and `scope_id` (the id of that project or team). Times are milliseconds since 1970 in UTC.

## 0001 (0100)

| Table | Columns | Rules |
|---|---|---|
| `memory_entries` | `id` (UUID v4, key), `scope_kind`, `scope_id`, `state` (`active`, `proposed`, `rejected`, `archived`), `version`, `title`, `title_key` (lower case, for equal titles), `text`, `kind`, `source`, `author_kind` (`person`, `agent`, `temp`), `author_id`, `author_name`, `has_person_word` (the person wrote or approved the current version), `changed_at`, `state_changed_at`, `last_read_at`, `pinned_at`, `change_number` | Unique index on scope and `title_key` for `active` rows, so two equal adds cannot both be kept. `change_number` comes from one counter that only grows. |
| `memory_versions` | `entry_id`, `number`, `title`, `text`, `kind`, `source`, `author_kind`, `author_id`, `author_name`, `has_person_word`, `written_at` | Key: entry and number. It holds every kept version, the current one too. Rows go with their entry. |
| `memory_proposals` | `id` (UUID v4, key), `entry_id`, `action` (`change`; `removal` with 0101), `base_version`, `title`, `text`, `kind`, `source`, `reason`, `author_kind`, `author_id`, `author_name`, `made_at`, `state` (`waiting`, `rejected`), `change_number` | Only proposals about an active entry. A proposed new entry is a row of `memory_entries` in state `proposed`. |
| `memory_counters` | `last_change_number` | One row. |

The caps of 0100/FR-007 are applied in the transaction that adds the row over the cap: the 50 newest versions of an entry and the latest version with `has_person_word`; for a scope the 200 newest archived entries and, counted apart, the 200 newest rejected entries and proposals.

## 0002 (0101)

| Table or column | Content |
|---|---|
| `memory_entries.confirmed_at`, `imported_at` | For the reason "not read or confirmed for 90 days". |
| `memory_scopes` | One row for a scope that needs one: `scope_kind`, `scope_id`, `seen_change_number`, `daily_check` (default on), `last_check_at`, `sources_checked`, `review_schedule_id`. |
| `memory_flags` | `scope_kind`, `scope_id`, `entry_id` (null for a flag of the scope), `reason` (`similar_title`, `not_read`, `source_gone`, `near_cap`), `other_entry_id`, `found_at`. |
| `memory_reviews` | `id`, scope, `agent_id`, `agent_name`, `directive_entry_id`, `started_at`, `request_given_at`, `ended_at`, `end_reason`, `is_weekly`. Unique index on the scope for rows without `ended_at`. |
| `schedules.memory_scope_kind`, `memory_scope_id` | Migration of the module `schedule`. Set only for a weekly review; it marks the schedule as one that no agent changes and whose text nobody changes. |
