# Desktop requests and events (0068)

The requests and the event that the desktop uses for the Briefing section (FR-005, D14). `agent.persona.set` and the `persona` field of `agent.create` on the person connection are the requests of [the agent channel](agent-channel.md) without the gate: the person is not held, not limited, and not recorded as an agent.

## `agent.briefing.get`

Request: `{ "agent_id" }`. An unknown agent is `not_found`; a missing or malformed `agent_id` is `invalid`. The request changes nothing and sends no event.

Answer:

| Field          | Type                   | Meaning                                                                                                               |
| -------------- | ---------------------- | --------------------------------------------------------------------------------------------------------------------- |
| `state`        | word                   | `never_briefed`, `briefed`, `changed`, `no_briefing`, or `could_not_be_given`.                                        |
| `text`         | text                   | The briefing the agent got; for `never_briefed`, the one it will get; empty for `could_not_be_given` with none given. |
| `way`          | word or `null`         | `start_instructions`, `first_prompt`, `typed`, or `none`; `null` when no briefing was given.                          |
| `given_at`     | milliseconds or `null` | When the briefing was given.                                                                                          |
| `reason`       | text or `null`         | Why the agent gets none (`no_briefing`) or why the build failed (`could_not_be_given`).                               |
| `cut_parts`    | list of words          | The parts cut from `text` to keep it within the limit: `member_names`, `request_examples`, `persona`.                 |
| `current_text` | text or `null`         | For `changed`: the briefing the office would give now.                                                                |
| `delivery`     | word or `null`         | For `changed`: `next_update` when the agent runs, `next_start` when it is stopped or asleep.                          |

An agent runs when its status is `starting`, `working`, or `waiting_for_input`. A secret value in the persona or in a name shows as `[secret NAME]`, because the office builds the briefing with the secret redactor.

## `agent.briefing.changed`

`{ "agent_id" }`, sent to every window when the briefing of the agent was given or the briefing that the office would give now changed. It carries no text: the window asks `agent.briefing.get` again.
