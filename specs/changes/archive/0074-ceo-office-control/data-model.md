# Data model: CEO runs the whole organization (0074)

Storage is SQLite, one owner per table (`docs/ARCHITECTURE.md`). Two modules get one new migration each.

## Confirmation item (FR-005, FR-004, FR-010)

Owner: the notification module, table `notification_confirmations` (migration `0008_confirmations.sql`). It is a Needs you item of its own kind and does not use the one-item-per-agent row of `notification_needs_you` (spec A7).

| Field | Meaning and constraints |
|---|---|
| `id` | UUID v4 text, primary key. The wire names it `item_id`. |
| `asker_id` | The asking agent. Not null. |
| `action` | One of `archive_agent`, `restore_agent`, `delete_agent`, `delete_team`, `delete_project`, `grant_secret`, `own_change`. |
| `target_kind`, `target_id` | `agent`, `team`, or `project`, and its id. For `own_change` the target is the asker. |
| `target_name` | The name shown, read at request time. |
| `expected_agent_ids`, `expected_temp_ids`, `expected_team_ids`, `expected_team_id` | The sets that the person's own request of the same action takes as its expected values, read at request time and shown in the item: the agents, temps, and teams that an archive also ends, the agents and the team that a restore brings back, the agents that a team delete takes out of the team (0044/FR-001, FR-006, FR-007). They are passed unchanged as the `expected_*` fields at accept and never computed again there, so the person's service judges a moved set as stale under its own lock. Empty where the action has none. |
| `target_fingerprint` | SHA-256 of the target's raw command, working folder, and project at request time, for `grant_secret` and `own_change`. At accept a different value makes the item stale: the person never accepts a grant or an own change for values other than the shown ones. |
| `secret_name` | For `grant_secret` only. Never a value. |
| `asker_name` | The asker's name at request time, for the window only. The line typed into the asker's terminal never carries a name. |
| `current_command`, `new_command`, `current_folder`, `new_folder` | For `own_change` only: one item per request holds every field that the request changes, so both apply together or not at all. Shown values have every secret value replaced (0026/FR-012) and pass `visible_text`; the raw new values are kept in `raw_new_command` and `raw_new_folder`, which no answer, event, notification, or record entry ever carries. |
| `shown_command`, `shown_folder`, `command_mark`, `folder_mark` | For `grant_secret` only: the target's values with secrets replaced, and the mark of FR-010 (`none`, `changed_by_agent`, `never_approved`), with the agent name and time of the last agent change in `mark_detail`. |
| `state` | `open`, `deciding`, `accepted`, `declined`, `stale`, `refused`. |
| `reason` | Why an item is `stale` or `refused`. Null otherwise. |
| `created_at`, `decided_at` | Unix milliseconds. |

**Identity.** One open item per `(asker_id, action, target_kind, target_id, secret_name)`: a new request for the same key makes the open one `stale` with the reason "a newer request replaced it" in the same transaction (FR-005).

**Validation.**

- At most 10 `open` items per `asker_id`. The 11th request is refused with the reason "10 requests wait for the person; wait until the person answers one" (FR-005, SC-004).
- Only a user client decides an item. An agent request for a decision is refused (FR-008).
- No column holds a secret value. `new_value` and `current_value` pass the redactor before the insert (SC-009).

**State transitions.**

| From | Event | Guard | To |
|---|---|---|---|
| (none) | an agent request | role, subtree, switches, holds, limit, cap | `open` |
| `open` | the person accepts | a conditional update `WHERE state = 'open'` claims the row; a second accept or a replacing request finds no open row | `deciding` |
| `deciding` | checks pass and the person's request succeeds | the asker still exists, is not archived, keeps its role and the target in its subtree; switches, holds, and the secret-holder rule pass; `target_fingerprint` matches | `accepted` |
| `deciding` | a check fails or the person's request is refused | target gone, switch off, hold, secret gone, role or subtree lost | `refused` with the reason |
| `deciding` | the fingerprint differs, or the person's service answers a moved expected set | none | `stale` |
| `open` | the person declines | none | `declined` |
| `open` | a newer request for the same key | none | `stale` |
| `open` | the asker or the target is deleted or archived | none | `stale` |
| `open` | an agent changes the target's command, folder, or project (0037) while a grant item for it is open | none | `stale` |

Each move out of `open` tells the asker (FR-005, US3/S6). Rows that left `open` are kept for 7 days for the agent's status read, then deleted at server start.

## Person-approved settings and pending own change (FR-004, FR-010)

Owner: the agent module, columns on `agent_agents` (migration `0016_agent_approved_settings.sql`; renumbered to `0017` when the agent briefing migration `0016` lands first, see the plan).

| Column | Meaning |
|---|---|
| `approved_command`, `approved_folder` | The values that the person last saved in the window or accepted in an item. Null means never approved. The migration copies the current values for every existing agent (spec A10). An agent that an agent creates gets null. |
| `agent_command_by`, `agent_command_at` | The agent that last changed the command, and when. Null when the last change was the person's. |
| `agent_folder_by`, `agent_folder_at` | The same for the working folder. |
| `pending_command`, `pending_folder` | An accepted own change that waits for the agent to stop. Null when none. |
| `pending_item_id` | The confirmation item that accepted the pending change, for the record and the drop message. |

**Rules.**

- Approved values are written only when the caller passes an explicit approve flag. Only the user-client `agent.update` and the confirm handler set it; the thread's default actor is never taken as approval. Every create under an agent actor, the lead that `team.create` makes included, leaves them null. An accepted grant item saves the shown command and folder as approved (FR-010).
- A person's save of the command or the folder (`agent.update` with the person as actor) sets the approved value to the saved value, clears the agent-change columns of that field, and drops a pending change of that field with the record note "the person changed the field" (edge case "pending change and the person changes the command").
- An agent's kept change of a descendant's command or folder (0037) sets `agent_*_by` and `agent_*_at`.
- An accepted own change while the asker is stopped writes the value and the approved value at once. While the asker runs, it writes `pending_*`; a newer accepted change of the same field replaces it.
- A pending value applies when the agent's status leaves the locked set (0037 `locks_definition`), after the checks of FR-004 pass again; a failed check clears it and records the reason.

## Structure change (FR-002, FR-003, FR-007)

No new table. Each kept change is one action record entry (audit module) with the agent as actor and the kind `structure_change`, whose detail names the change and the old and new names, never a command value.
