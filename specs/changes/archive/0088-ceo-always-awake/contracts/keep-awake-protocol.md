# Protocol: keep-awake, sleep and wake by agents, startup report (0088)

Every request and event below uses the existing wire frame. Field names are exact.

## User client

### `agent.keep_awake.set`

Fields: `agent_id`, `on` (`true` or `false`).

- Refused with `invalid` when the agent is not a CEO of the tree: "only a CEO has the keep-awake switch".
- Refused with `invalid` for any other field.
- Writes `keep_awake`. Turning it on makes the keep-awake start of FR-002 within 10 seconds when the CEO is `interrupted`, `asleep`, `exited`, or `failed`; it does not clear `gave_up`, which only a hold release or the person's start, continue, or wake clears (FR-003). Turning it off drops a waiting keep-awake start.
- Records one action record entry `keep_awake_change` with the person as actor and the detail `on` or `off`.
- Answer: the agent JSON. Event: `agent.definition.changed` with the agent JSON.

### Agent JSON

Each agent object of `agent.list`, of the other answers that carry the agent JSON, and of the agent events (`agent.changed`, `agent.definition.changed`) gets:

- `keep_awake`: `true` or `false` (the stored switch).
- `keep_awake_state`: `null` unless the agent is a CEO with the switch on; else an object:
  - `state`: `awake`, `starting`, `retry_wait`, `stopped_by_person`, `held`, `office_held`, `gave_up`, or `may_still_run`.
  - `short_runs`: 0 to 3.
  - `next_start_at`: Unix milliseconds for `retry_wait`, else `null`.
  - `hold_reason`: the reason of the hold for `held` and `office_held`, else `null`.

### Event `keep_awake.changed`

Fields: `agent_id`, `keep_awake_state` (as above). Sent within 2 seconds of each change of the state.

## Agent connection

### `agent.keep_awake.set`, and `keep_awake` in `agent.update` or `agent.persona.set`

Refused for every caller and recorded with the caller as actor: "only the person changes the keep-awake switch".

### `agent.sleep`

Fields: `agent_id`.

Rules in order: smuggled field, role (CEO, or team lead for its own team), target is not the caller, target active (not archived), target in the caller's subtree (a CEO never is, so this rule also refuses a kept-awake CEO; DV-5), holds and the lifecycle limit, then the use case. The use case refuses with `conflict` when the target does not show `waiting for input`, or names the blocking condition of 0018/FR-002 (b) to (g). Answer: `{"agent_id": "<id>", "status": "asleep"}`. Record: `sleep` with the caller as actor and the detail "put to sleep by <caller name>".

### `agent.wake`

Fields: `agent_id`.

Rules in order: smuggled field, role, target is not the caller, target active, target in the subtree, holds and the lifecycle limit, target is `asleep` (else refused: "the agent is not asleep"). The office then wakes it as the person's wake does. Answer, after the wake ended: `{"agent_id": "<id>", "result": "<result>", "text": "<result text of 0018/FR-008>"}`. Record: the wake's start with the caller as actor.

### Limit

The lifecycle limit's name becomes "starts, stops, new tasks, sleeps, and wakes by one agent". Its key and default (10 per 60 seconds) do not change.

## Startup report

Queue entry with origin `startup_report`, typed into the CEO's terminal by the delivery loop. Not kept across a server restart. Text, one line per agent:

```
[office] startup report: the server started; the office continues none of these agents by itself. Continue one with agent.resume, wake one with agent.wake.
- <name> (<role>), <status>, task: <task name | no task>, last session started <ISO-8601 UTC>, can continue: <yes | no>, on hold: <yes | no>, waiting directives and reports: <n>
...
- and <k> more
```

Every name and task name passes the secret redactor. The text holds no terminal line.
