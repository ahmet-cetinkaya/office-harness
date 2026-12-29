# Agent channel contract (0068)

What an agent session asks of the office for its briefing and its persona, on the agent connection of `office-harnessd agent-call`. The envelope, the credential, and the refusals that every agent request shares are in the [hierarchy protocol](../../../archive/0002-agent-hierarchy/contracts/hierarchy-protocol.md). A request here is refused with the code `refused` and recorded with the agent as actor, as 0002/FR-009 says, unless this file names another code.

## `agent.whoami` (FR-008, D11)

Fields: none. The request names no target, so it answers only about the caller. A field that names an agent is ignored; a field `actor` or `caller` is refused as for every agent request.

Answer:

| Field        | Type                                    | Meaning                                                                                         |
| ------------ | --------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `agent_id`   | text                                    | The id of the caller.                                                                           |
| `name`       | text                                    | Its name.                                                                                       |
| `role`       | `ceo`, `lead`, `member`, `temp`, `none` | A temp is `temp` whatever its place in the tree; an agent with no place is `none`.              |
| `team`       | text or `null`                          | The name of its team.                                                                           |
| `project`    | text                                    | The name of its project, or `no project`.                                                       |
| `persona`    | text or `null`                          | Its persona, with its line breaks.                                                              |
| `lead`       | `person` or object                      | `person`, or `{agent_id, name, role}` of its lead; `role` takes the same words as above.        |
| `members`    | list                                    | All direct members that are not archived, in tree order, each `{agent_id, name, role, status}`. |
| `teams`      | list, for a CEO only                    | All teams of the office that are not archived, each `{name, project, lead}` (0117).             |
| `may_direct` | boolean                                 | Whether the caller may send directives: whether it has at least one member.                     |
| `briefing`   | text                                    | The briefing that the office would give the caller now, as it is built, cut to its limit.       |

In `teams`, `project` is the name of the project, or `null`, and `lead` is `{agent_id, name}`, or `null`; an answer to any other agent has no `teams` field.

Every text of the answer has each stored secret value replaced by `[secret NAME]` and each control character shown as a visible symbol, the persona one line at a time so that its line breaks stay. The answer holds no agent outside the caller's lead, the caller, and its own subtree.

Failures: `internal` when the facts cannot be read.

## `agent.persona.set` (FR-007, D6)

Fields: `agent_id` (text, required) and `persona` (text or `null`). A `null`, empty, or blank persona clears it.

The request passes the gate of 0037/FR-008 in this order: the switch `agents_edit_definitions` (refused with "agents may not edit agent definitions; the person switched this off in the office settings"), a field `actor` or `caller`, the caller's role (CEO or team lead), the target (`invalid` when missing or not an id), an archived target, and the caller's own subtree (the caller itself is outside it), then the hold and the limit of creates. A persona with a control character other than a line break, or with more than 2,000 characters, is `invalid` with the rule that it breaks, and nothing is stored. Each secret value in the persona is replaced by `[secret NAME]` before it is stored.

Answer: `{ "agent_id", "name", "changed": ["persona"] }`, with `changed` empty when the persona that the request names is the one the target has. A kept change gives back no slot, adds one entry of the kind `persona_change` with the caller as actor and with the old and the new persona in visible form, sends `agent.definition.changed` to every window, and adds one notification that names the caller and the target and no persona text. A request that kept nothing gives its create slot back and adds no entry and no notification.

## `agent.create` with `persona` (FR-007, D6)

`agent.create` on the agent connection takes the optional field `persona`, with the rules above. While the switch `agents_edit_definitions` is off, a create that holds a persona is refused with the same reason as `agent.persona.set` and the refusal is recorded; a create with no persona is not affected. A create that holds a persona sends no notification for the persona: the creation is itself the visible event (FR-007).
