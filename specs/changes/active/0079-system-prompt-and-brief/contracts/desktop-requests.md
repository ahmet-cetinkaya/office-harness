# Desktop requests and event (0079)

The requests and the event that the desktop uses for the system prompt field group in the Settings tab (FR-004, FR-005, D9). All four are served on the person connection only. They are not in the set of requests that an agent may send: an agent that sends one is told that the request is for the person, and the refusal is recorded (FR-008, D11).

## The answer

Each of the four requests answers with the same object:

| Field            | Type    | Meaning                                                                                                                             |
| ---------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `agent_id`       | text    | The agent.                                                                                                                          |
| `text`           | text    | The text in use, with each stored secret value replaced by `[secret NAME]`. Empty for a CEO that has no default and no custom text. |
| `source`         | word    | `default` when the agent has no custom text, else `custom`.                                                                         |
| `length`         | number  | The number of characters of `text`.                                                                                                 |
| `max_length`     | number  | The limit of a custom text, 4,000.                                                                                                  |
| `is_expert_mode` | boolean | Whether Expert mode is on for the agent.                                                                                            |
| `can_restore`    | boolean | True while a custom text exists, whatever Expert mode says.                                                                         |

## `agent.system_prompt.get`

Request: `{ "agent_id" }`. It changes nothing and sends no event. An unknown agent is `not_found`; a missing or malformed `agent_id` or any other field is `invalid`. An archived agent answers like any other; its text and flag are read only.

## `agent.system_prompt.set`

Request: `{ "agent_id", "text" }`. CRLF becomes LF. The text is refused, with the rule named and the earlier text kept, when it has more than 4,000 characters, holds a control character other than a line break (a lone CR, any other C0, DEL, or C1 character), or is blank (`invalid`). While Expert mode is off the save is `refused` with the reason `Expert mode is off for this agent`, and nothing is stored or recorded. An archived agent is `refused`. A kept save records one `system_prompt_change` entry and sends `agent.system_prompt.changed`.

## `agent.system_prompt.restore`

Request: `{ "agent_id" }`. It gives the agent the default text of its role back and needs no Expert mode. An agent with no custom text answers as it is, records nothing, and sends no event. A kept restore records one `system_prompt_restore` entry and sends the event. An archived agent is `refused`.

## `agent.expert_mode.set`

Request: `{ "agent_id", "is_on" }`, `is_on` true or false. Turning Expert mode off keeps the custom text. A call that changes nothing records nothing and sends no event; a change records one `expert_mode_on` or `expert_mode_off` entry with no text and sends the event. An archived agent is `refused`.

## `agent.system_prompt.changed`

`{ "agent_id" }`, sent to every window after a kept change of the system prompt, its source, or Expert mode. It carries no text: the window asks `agent.system_prompt.get` again. The window also asks again on `agent.briefing.changed`, because a new default text (an app version, or the CEO guide) reaches it only through the briefing watch.

## The Briefing section

The `cut_parts` of `agent.briefing.get` gain the word `system_prompt`, after `persona`. The text of the Briefing section shows the system prompt first, then the office facts, then the persona.
