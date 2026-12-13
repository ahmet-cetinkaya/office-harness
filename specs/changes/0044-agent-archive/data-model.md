# 0044 data model

What the archive stores, where it lives, and which reads see it. Every table stays in the module that owns it today (docs/ARCHITECTURE.md, "One database file, one owner per table").

## Agent row (agent module, migration 0015)

New script `src/modules/agent/infrastructure/src/persistence/migrations/0015_agent_archive.sql`, added at the end of `SCRIPTS`. The script 0014 is `0014_task_sessions.sql` of 0052, which merged first (PLAN.md T2).

| Column           | Type         | Meaning                                                                    |
| ---------------- | ------------ | -------------------------------------------------------------------------- |
| `archived_at`    | INTEGER NULL | Unix milliseconds of the archive. NULL for an active agent.                |
| `archived_by`    | TEXT NULL    | The actor label of the archive (the person). NULL for an active agent.     |
| `archive_set_id` | TEXT NULL    | A UUID shared by every agent of one archive set. NULL for an active agent. |

Index: `agent_agents_archive_set` on `archive_set_id`. No foreign key, like the hierarchy columns of script 0005.

The last place is the place columns that the row already has (`role`, `parent_agent_id`, `team_id`, script 0005). The archive does not clear them, and nothing that runs on the active tree writes them while the agent is archived. A team delete of 0040 unplaces the active rows of its team (`write_place_change_held` with `deleted_team`) and leaves an archived row as it was, so its last place may name a team that is gone. A restore then sends it to No team with the reason that its team is gone (spec edge case).

Rows stay in `agent_agents`, so `name_key` keeps the name taken (FR-003) and `agent_names_using` still finds an archived agent that uses a project (FR-007).

## Archived team (hierarchy module, derived)

No new column. A team is archived while its lead (`hierarchy_teams.lead_agent_id`) is archived. `hierarchy_teams.name_key` keeps the name taken. The tree snapshot leaves out archived teams; a separate read returns them for the restore and the permanent delete.

## Holds (hierarchy module, unchanged schema)

`hierarchy_holds` keeps the row of an archived agent. The prune after a delete keys on existing rows, and archived rows exist, so the hold stays. A covering hold of an ancestor becomes an own hold at the archive (FR-001), written in the same transaction as the archive marks.

## Reads

| Read                                              | Sees archived agents?          |
| ------------------------------------------------- | ------------------------------ |
| `AgentPlaces::read_tree` (tree rules, tree query) | No (`AND archived_at IS NULL`) |
| `AgentPlaces::read_archived` (new)                | Only archived, with last place |
| Agent repository `list` (host bridges, prunes)    | Yes, with the archive mark     |
| Person snapshot `agents`                          | No                             |
| Person snapshot `archived_agents` (new)           | Only archived                  |
| Agent connection answers (lists, state, tree)     | No                             |
| Name checks (agents, teams)                       | Yes                            |
| Project delete refusal                            | Yes, marked as archived        |
| `hold.list`, `resume.plan`, Needs you, schedules  | No                             |

## Action record (audit module)

Two new kinds, wire names `archive` and `restore`, after the `place_change` kind of 0040. A permanent delete records `delete` as today. The `kind` column takes any text, so no audit migration is needed (checked in T2).
