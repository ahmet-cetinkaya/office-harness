# 0040 organization protocol

The requests and events that the Organization view adds or changes on the desktop connection. Every request is for the person only: none is in the agent allow list (`ALLOWED_REQUESTS`), so a request from an agent session is refused and recorded as today (PB-3). Names follow the existing `team.*`, `project.*`, and `agent.*` prefixes.

## Stale checks

Each request that changes a name or a place carries the value that the window showed when the field or the choice opened (`expected_*`). IF the stored value differs, THEN the server changes nothing and answers `conflict` with the current value, so that the window shows the newer name, place, or targets (FR-005, FR-006).

## Names

| Request               | Fields                                                        | Answer        | Event                                         |
| --------------------- | ------------------------------------------------------------- | ------------- | --------------------------------------------- |
| `project.rename`      | `project_id`, `name`, `expected_name`                         | `{ project }` | `project.changed` with cause `renamed`        |
| `team.rename`         | `team_id`, `name`, `expected_name`                            | `{ team }`    | `hierarchy.changed` with cause `team.renamed` |
| `agent.update` (0037) | `agent_id`, `name`, `expected_name` (added by 0040, optional) | as 0037       | `agent.definition.changed` (0037)             |

Name rule for the three: trim the ends, then 1 to 64 characters, unique among projects, teams, or agents without regard to case. Refusal: `invalid` with `fields: [{ field: "name", rule: "empty" | "too_long" | "taken", message }]`.

## Places

| Request                 | Fields                                                                        | Effect                                                                                                                                                                                                                                          |
| ----------------------- | ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `agent.move`            | `agent_id`, `team_id` (null for No team), `expected_team_id`, `expected_role` | A member or an agent without a role becomes a member of `team_id` with its lead as parent, or an agent without a role. Its temps move with it.                                                                                                  |
| `team.move`             | `team_id`, `project_id` (null for No project), `expected_project_id`          | The team, its lead, and its members show under the new place. Each agent keeps its own project.                                                                                                                                                 |
| `team.change_lead`      | `team_id`, `new_lead_id`, `old_lead_stays` (bool), `expected_lead_id`         | The new lead is the one lead with the CEO as parent (none while no CEO). Every other member, and the old lead when it stays, is a member under the new lead. An old lead that leaves is an agent without a role. Temps stay under their parent. |
| `team.delete` (changed) | `team_id`, `confirm`                                                          | As today, and each temp stays under its parent (A-13); holds as below.                                                                                                                                                                          |

Refusals: `not_found` (agent, team, or project gone), `conflict` (stale `expected_*`, with the current value), `refused` with the tree rule of 0002/FR-001 (for example `leads_another_team`, `is_ceo`, `is_temp`, `is_lead` for `agent.move`).

Answer of a place change: `{ changed: [{ agent_id, old_team_id, new_team_id, old_role, new_role, old_parent_id, new_parent_id }], kept_holds: [{ agent_id, set_by, reason }], covered_by: [{ agent_id, holder_id }] }`. The window names the holds from `kept_holds` and `covered_by` in the result (US4 scenarios 8 and 9).

Event: `hierarchy.changed` with cause `agent.moved`, `team.moved`, or `lead.changed`; `hold.changed` when `kept_holds` is not empty.

## Holds on a change of place

Before the write, the server finds every agent that a hold covers (its own or an ancestor's, 0007/FR-004; the office hold does not count). After the new tree is known, each of them that no held ancestor covers and that has no own hold gets an own hold with the `set_by` and reason of the nearest hold that covered it, and the reason gets the suffix "kept on a change of place". The new holds and the places are written in one transaction. Each new hold is recorded as `hold` (0007/FR-010) and named in the agent's place-change entry.

## Action record

| Kind (wire)                | When                                                                                         | Detail                                                                                    |
| -------------------------- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `definition_change` (0037) | agent rename                                                                                 | `name: old -> new`                                                                        |
| `place_change` (new)       | `agent.move`, `team.change_lead`, `team.delete`, and the lead of a team moved by `team.move` | `team: a -> b; role: x -> y; parent: p -> q`, plus `hold kept: <reason>` where it applies |

Project and team renames have no agent record entry; FR-005 records only an agent's rename.

## Project delete

`project.delete` refuses with `conflict`, and the message names the agents and the teams that use the project (FR-007).

## Shortcuts

`app_shortcuts` drops the ids `agent_1` to `agent_9` when it reads a stored value, and keeps the other changes (MODIFIED 0036/FR-001). A save that names them is refused as an unknown action, as any unknown id is.
