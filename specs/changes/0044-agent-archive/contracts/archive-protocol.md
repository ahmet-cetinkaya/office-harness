# 0044 archive protocol

The requests and events that the archive adds or changes on the desktop connection. None of `agent.archive`, `agent.restore`, or `agent.delete` is in the agent allow list (`ALLOWED_REQUESTS` in `agent_call.rs`), so an agent session cannot archive, restore, or delete (FR-004).

## Stale checks

The window sends the agents and the team that its question named. IF the office computes a different set, THEN it changes nothing and answers `conflict` with the current set, and the window asks again (FR-001, FR-006, MODIFIED 0040/FR-007).

## Requests

| Request                  | Fields                                                                              | Answer                                                                                                            |
| ------------------------ | ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `agent.archive`          | `agent_id`, `expected_agent_ids`, `expected_temp_ids`, `expected_team_ids`          | `{ archived: [agent_id], ended_temps: [agent_id], teams: [team_id], kept_holds: [{ agent_id, set_by, reason }] }` |
| `agent.restore`          | `agent_id`, `expected_agent_ids`, `expected_team_id` (null when no team comes back) | `{ restored: [{ agent_id, role, parent_id, team_id, reason }], team_id }`                                         |
| `agent.list_archived`    | none                                                                                | the archived agents, each with its `archive` object as the snapshot shows it                                      |
| `agent.delete` (changed) | as today: `agent_id`, `include_descendants`, `descendant_count`, worktree choice    | as today                                                                                                          |

- `expected_agent_ids` of an archive: the agent and every active descendant that is not a temp. `expected_temp_ids`: every temp below them. `expected_team_ids`: the team of each lead in the set.
- `expected_agent_ids` of a restore: the agent and the agents of its archive set that are still archived and below it by last place.
- `reason` of a restored agent is null at its last place, else `{ code, text }`: `code` is one of `lead_not_active`, `team_gone`, `role_taken`, and `text` is what the window shows (US2 scenario 6).

## Refusals

| Code        | When                                                                                                                                                                                                                                                                   |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `not_found` | The agent is gone.                                                                                                                                                                                                                                                     |
| `conflict`  | A stale set (with the current `agent_ids`, `temp_ids`, `team_ids`); an archive of an archived agent; a restore of an active one.                                                                                                                                       |
| `refused`   | `is_temp` (archive of a temp, PB-2); `stop_failed` with `agent_ids` (FR-001); `ceo_exists` (FR-006); `not_archived` (a delete of an active agent that is not a temp, FR-007); `archived` (any start, wake, continue, new task, or input on an archived agent, FR-002). |

The person's `agent.update`, `agent.task.set`, `agent.additions.set`, and `agent.files.commit` on an archived agent are refused with `archived` too: the person restores the agent first. An agent's `agent.update` or `schedule.save` on an archived agent in its subtree gets the same reason.

`agent.delete` of an archived agent counts its archived descendants of the same set by last place for `descendant_count` (0002/FR-006) and removes its archived team with it (FR-007). A temp still ends through `temp.end`.

## Snapshot and events

- The person's office snapshot splits `agents` (active only) and `archived_agents`. An archived agent carries `archive: { at, by, set_id, last_place: { role, parent_id, parent_name, team_id, team_name, project_id } }` and status `stopped`.
- `agent.archived` `{ agent_ids, archived_agents }` and `agent.restored` `{ agents }` move agents between the two lists in every window. `agent.deleted` stays for the permanent delete.
- `hierarchy.changed` gets the causes `agent.archived` and `agent.restored`.
- `hold.changed` when `kept_holds` is not empty.

## Agent connection

- A request whose caller is archived is refused with the reason that the agent is archived and recorded; `secret.get` answers as 0026/FR-007 does.
- A request on an archived agent or team: the reason `archived` where 0002/FR-008 would allow it on an active one, else the reason of 0002/FR-009; recorded as `refused`.
- Lists, state answers, and tree answers leave archived agents and teams out.

## Action record

| Kind (wire) | When                         | Detail                                                                              |
| ----------- | ---------------------------- | ----------------------------------------------------------------------------------- |
| `archive`   | each agent of an archive set | `set: <n> agents`, the team when a lead, and `hold kept: <reason>` where it applies |
| `restore`   | each restored agent          | `place: <last place>` or `place: no team (<reason>)`                                |

Schedules switched off by the archive get the off reason `agent_archived`. A save or switch-on of a schedule whose target or parent is archived is refused with that reason.
