# Structure protocol for agents (0074)

Requests on the agent connection (`office-harnessd agent-call <type> [<json fields>]`), and the new requests of a user client. The agent connection routes these exact types and no prefix: `project.list`, `secret.set`, `secret.delete`, `secret.reset`, `secret.list`, `needs_you.*`, and every other `team.*`, `hierarchy.*`, or `project.*` type stay refused as before. Every agent request below:

- is refused with `refused` and the reason "the person switched off agent changes of the office structure" while the setting `agents_change_structure` is `off` (FR-006), except `agent.update` of a descendant, which keeps the 0037 switch alone;
- is refused when it names the field `actor` or `caller` (FR-007);
- passes the holds of 0007 and counts as one action toward the limit `limit_structure_changes_per_agent` ("structure changes by one agent", default 20 per 60 seconds), except the two reads, which count as none (0007/FR-007 as modified);
- adds one action record entry with the agent as actor for each kept change and each refusal.

Refusals answer `refused` (rule), `invalid` (bad field, with `fields`), `not_found`, or `conflict` (name in use, stale expected value), as the person's request of the same kind does.

## Reads (FR-001, FR-009)

| Type | Fields | Answer | Callers |
|---|---|---|---|
| `structure.read` | none | `{projects:[{id,name}], teams:[{id,name,project_id,lead_agent_id}], agents:[{id,name,role,team_id,parent_agent_id, status?, command?, working_folder?, project_id?}]}`. The optional fields are present only for agents of the caller's own subtree; `command` and `working_folder` have secret values replaced and pass the visible-text filter; for an agent that holds a grant or an environment variable they are left out, as 0037 keeps its definition from agents (deviation DV-2); no environment value. A team lead gets only its own team, its project, and its own subtree. Archived agents and teams are never listed. | CEO, team lead |
| `session.list` | `agent_id` | `{sessions:[{started_at, ended_at, task_id, task_name, can_continue, reason?, can_reopen}]}`; never terminal text. | CEO, team lead, for a descendant |
| `confirmation.list` | none | `{items:[{item_id, action, target_id, state, reason?}]}` for the caller's own items of the last 7 days. | any role that may ask (CEO, team lead) |

## Structure changes (FR-002, FR-003), CEO only unless noted

| Type | Fields | Rules |
|---|---|---|
| `project.create` | `name`, `folder` | As the person's request. |
| `project.rename` | `project_id`, `name`, `expected_name` | As the person's request. |
| `team.create` | `name`, `project_id?`, `lead:{name, command, working_folder?}` | The team and its new lead under the caller in one change. `lead_agent_id` is refused: an existing agent becomes a lead through `team.change_lead`. |
| `team.rename` | `team_id`, `name`, `expected_name` | The team's lead is in the caller's subtree. |
| `team.move` | `team_id`, `project_id` (or `null`), `expected_project_id` | The team's lead is in the caller's subtree. |
| `team.change_lead` | `team_id`, `new_lead_id`, `old_lead_stays`, `expected_lead_id` | The team and `new_lead_id` are in the caller's subtree; `old_lead_stays` is required; `new_lead_id` equal to the caller is refused. Holds of the old and the new lead apply. |
| `agent.move` | `agent_id`, `team_id`, `expected_team_id`, `expected_role` | The agent and the team's lead are in the caller's subtree; `team_id` `null` is refused (it would take the agent out of the subtree). Holds of the agent and of the destination lead apply. |

For `team.rename`, `team.move`, and `team.delete`, the hold target is the team's lead.

A team lead may create members (`agent.create`, unchanged) and rename members of its own team (`agent.update`, unchanged, 0037). Every type above from a team lead is refused with the role reason.

## Confirmed actions (FR-004, FR-005, FR-010)

Each request below changes nothing. It answers `{item_id, state:"open"}` and puts one confirmation item in Needs you.

| Type | Fields | Who | Target rule |
|---|---|---|---|
| `agent.archive` | `agent_id` | CEO, team lead | An active agent of the caller's subtree, not the caller. |
| `agent.restore` | `agent_id` | CEO, team lead | An archived agent whose last place was in the caller's subtree. |
| `agent.delete` | `agent_id` | CEO, team lead | An archived agent whose last place was in the caller's subtree. Any agent that is not archived, an active temp included, is refused at once with "only an archived agent is deleted permanently" and no item. |
| `team.delete` | `team_id` | CEO | A team whose lead is in the caller's subtree. |
| `project.delete` | `project_id` | CEO | A project that no agent and no team uses (the person's rule; a used project is refused at once with the person's reason). |
| `secret.grant` | `name`, `agent_id` | CEO, team lead | An agent of the caller's subtree. |
| `agent.update` | `agent_id` equal to the caller, `command` and/or `working_folder` | CEO, team lead | Both switches on; the caller is not a secret holder. One item per request; its fields apply together. |
| `secret.revoke` | `name`, `agent_id` | CEO, team lead | An agent of the caller's subtree. Runs at once, no item. |

A request to archive a project or a team is refused with "a project or a team has no archive; ask to archive the team's lead" (deviation DV-1): the person has no such action either, and archiving a lead already archives its team.

A running asker learns each outcome as one office notice typed into its terminal, `[office] request <item_id> <action>: <accepted | declined | stale | refused>`, with no name and no free text, queued like the end notice of a temp. Every asker, a stopped one included, reads the outcome and its reason with `confirmation.list`.

## Continue (FR-009)

| Type | Fields | Rules |
|---|---|---|
| `agent.resume` | `agent_id` | An interrupted descendant (DV-3); a stopped one is started with `agent.start`. Runs through the person's resume path with its fallback, its resume hold, and its sweep gate (0013/FR-003, 0018/FR-007), plus the lifecycle holds and limit of the caller; a running agent is refused as already running. |

## User client: deciding an item

| Type | Fields | Answer |
|---|---|---|
| `needs_you.confirm` | `item_id`, `accept` (bool) | `{state, reason?}`. On accept the server claims the item, checks it again, and runs exactly the stored action as the person's confirmed action with the stored expected sets; the record holds the person's entry and one `confirmation_decided` entry that names the asker. |
| `agent.cancel_pending_change` | `agent_id` | Clears the pending own change. Person only. |
| `team.delete` (person, extended) | adds optional `expected_agent_ids` | When present, a moved set answers `conflict` with the current set; without it the person's flow is unchanged. |

Event `needs_you.changed` carries confirmation items as entries with `kind: "confirmation"`, keyed by `item_id` (an agent may have several) and with no Dismiss, and the fields of the data model, never a secret value; the notification text carries no command value (SC-009).
