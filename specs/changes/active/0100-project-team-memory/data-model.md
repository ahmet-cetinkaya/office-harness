# Data model of the memory (0100 and 0101)

The module `memory` owns every table with the prefix `memory_` in the office database and runs its own migrations (ledger `memory_schema_version`). `0001_memory.sql` and `0002_pinned_entries.sql` (an index) come with 0100, the later ones with 0101: `0003_memory_scopes.sql` with the list, the rest with the daily check. An open review has no table: a stop of the server ends every review, so it lives with the lock of the memory. No table has a foreign key to a table of another module; the host removes the rows of a scope that is gone (PLAN D5).

A scope is the pair `scope_kind` (`project` or `team`) and `scope_id` (the id of that project or team). Times are milliseconds since 1970 in UTC.

## 0001 (0100)

| Table | Columns | Rules |
|---|---|---|
| `memory_entries` | `id` (UUID v4, key), `scope_kind`, `scope_id`, `state` (`active`, `proposed`, `rejected`, `archived`), `version`, `title`, `title_key` (lower case, for equal titles), `text`, `kind`, `source`, `author_kind` (`person`, `agent`, `temp`), `author_id`, `author_name`, `has_person_word` (the person wrote or approved the current version), `changed_at`, `state_changed_at`, `last_read_at`, `pinned_at`, `added_change_number`, `change_number` | Unique index on scope and `title_key` for `active` rows, so two equal adds cannot both be kept. Both change numbers come from one counter that only grows and count writes of agents: the first for the version that added the entry, the second for the latest one. `title_key` is always worked out from the title. |
| `memory_versions` | `entry_id`, `number`, `title`, `text`, `kind`, `source`, `author_kind`, `author_id`, `author_name`, `has_person_word`, `written_at` | Key: entry and number. It holds every kept version, the current one too. Rows go with their entry. |
| `memory_proposals` | `id` (UUID v4, key), `entry_id`, `action` (`change`; `removal` with 0101), `base_version`, `title`, `text`, `kind`, `source`, `reason`, `author_kind`, `author_id`, `author_name`, `made_at`, `state` (`waiting`, `rejected`), `state_changed_at` (orders the rejected ones for their cap), `change_number` | Only proposals about an active entry. A proposed new entry is a row of `memory_entries` in state `proposed`. |
| `memory_counters` | `last_change_number` | One row. It counts the writes of agents. |

The caps of 0100/FR-007 are applied in the transaction that adds the row over the cap: the 50 newest versions of an entry and the latest version with `has_person_word`; for a scope the 200 newest archived entries and, counted apart, the 200 newest rejected entries and proposals.

## 0003 and later (0101)

| Table or column | Content |
|---|---|
| `memory_versions.is_undo` | Whether an undo brought the version back. It is no write of its author then: a later undo leaves it, and it does not count for the limit of replaces. |
| `memory_entries.confirmed_at` | For the reason "not read or confirmed for 90 days". The time of an import is `state_changed_at`. |
| `memory_entries.source_was_file` | Whether the office found the source as a file, after a save or at a check. Null until it looked; another source makes it null again. |
| `memory_scopes` | One row for a scope that needs one: `scope_kind`, `scope_id`, `seen_change_number`, `daily_check` (default on), `last_check_at`, `sources_checked`, `revision`. Each write in the scope, a removal included, adds 1 to `revision` in its transaction and makes the row when there is none. The columns of the check come with the check. |
| `memory_flags` | `entry_id`, `reason` (`similar_title`, `not_read`, `source_gone`), `other_entry_id` (of a similar title), `found_at`. Near the cap is no row: the answer counts the active entries. |
| `schedule_schedules.reviewed_kind`, `reviewed_id` | Migration of the module `schedule`. Set only for a weekly review; it marks the schedule as one that no agent changes and whose text nobody changes. It is the only link between the two. |

## Outside the module (0100)

The given-briefing table of the module `agent` gets the column `compared_text` (PLAN D7), empty for rows of an older build.
