# Agent API

## Calling the office from an agent

While an agent's session runs, office-harness gives that session three environment variables. A `claude` session with the status hooks on gets a fourth, `OFFICE_HARNESS_HOOK_SECRET`, which only authorizes its own status reports. A `codex` session with the status hooks on gets that one and a fifth, `OFFICE_HARNESS_HOOK_URL`, the address that the reports go to. They are additions to the session environment only; office-harness writes nothing to the configuration of the CLI.

| Variable                     | Value                                                                                                                                                      |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `OFFICE_HARNESS_AGENT_TOKEN` | The call credential of this session, as `<agent id>:<secret>`. A new session of the same agent gets a new one, and it stops working when the session ends. |
| `OFFICE_HARNESS_CLI`         | The absolute path of the running `office-harnessd` program.                                                                                                |
| `OFFICE_HARNESS_SERVER_FILE` | The path of the `server.json` file in the data folder, from which the helper reads the port.                                                               |

The office token is not in any agent environment. An agent connection proves its own credential, reaches only the local server, and gets no events and no terminals. On Linux an agent session cannot read the private files of the office (the token, the database, the stored output, and the key file); on Windows, on macOS in this version, and on a Linux system that does not allow it, it can. The reaches that stay open on every system are in [Private files and agent sessions](operations.md#private-files-and-agent-sessions).

An agent asks the office with the helper:

```sh
office-harnessd agent-call <request type> [<json fields>]
```

The helper reads the credential and the server file from the environment, connects to the server, sends one request, and prints the answer as JSON. It exits with code 0 when the answer is a success, code 2 when the command is used wrong or runs outside an agent session, and code 1 when anything else fails, for example when the server refuses the request or cannot be reached.

The office answers `agent.whoami` with who the agent is, from the same facts as its briefing:

```sh
office-harnessd agent-call agent.whoami
```

```json
{
  "id": 1,
  "ok": true,
  "result": {
    "agent_id": "<agent id>",
    "name": "Ana",
    "role": "lead",
    "team": "Platform",
    "project": "Office",
    "persona": "Be brief.",
    "lead": { "agent_id": "<lead id>", "name": "Boss", "role": "ceo" },
    "members": [
      {
        "agent_id": "<member id>",
        "name": "Bo",
        "role": "member",
        "status": "working"
      }
    ],
    "may_direct": true,
    "briefing": "You are Ana, team lead in this office. ..."
  }
}
```

The request takes no target: it answers only about the agent that asks. `role` is `ceo`, `lead`, `member`, `temp`, or `none`; `team` and `persona` are `null` when the agent has none; `lead` is the word `person` when the person is the lead; `members` lists all direct members that are not archived, with the status of each. Every text in the answer holds `[secret NAME]` in place of a saved secret value and shows a control character as a visible symbol. The answer names no agent outside the lead, the agent itself, and its own subtree. The shapes and the refusals are in `specs/changes/0068-agent-briefing/contracts/agent-channel.md`.

The command works the same in every supported CLI, because it is an ordinary program and the credential lives in the session environment, which the CLI and everything that it starts share. An agent runs it as a shell command in its session, in the way that its CLI runs shell commands. Outside a session the environment has no credential, so the command exits with code 2.

An agent reads the state of the agents below it with `agent.subtree`, which takes no fields:

```sh
office-harnessd agent-call agent.subtree
```

The answer lists each descendant after its parent, with its name, role, status, the time its terminal last showed output, whether it waits in Needs you, whether a hold covers it, and its task line. It never carries terminal output, and it lists no agent outside the caller's own subtree. A hold does not refuse the read, the read counts toward no rate limit, and an answered read is not in the action record. The shapes are in `specs/changes/archive/0014-subtree-status/contracts/subtree-protocol.md`.

An agent reports to its parent with `report.send`, with a kind (`done`, `question`, `blocked`, or `info`) and a text of up to 1,000 characters:

```sh
office-harnessd agent-call report.send '{"kind":"done","text":"tests pass"}'
```

The office types the report into the parent's terminal as one line, `[report from <name> (<agent id>): <kind>] <text>`, with the same checks as a directive: it waits while the parent works, shows a question, or a person types there. The parent answers with `directive.send` to the id in the line. A report from the CEO, from an agent without a parent, or with `"for_person":true` goes to you instead: it joins Needs you and notifies you once. Control characters, line breaks, and bidirectional characters in the text show as visible symbols. One sender has at most one report waiting in its parent's queue (a newer one replaces it), and reports take at most 10 of the queue's 20 places. Holds and the reports limit apply. The shapes are in `specs/changes/archive/0015-upward-reports/contracts/report-protocol.md`.

An agent creates a temp below it with `agent.create` and the fields `"temp": true` and `"objective"`; `"own_worktree": false` turns off its own worktree:

```sh
office-harnessd agent-call agent.create '{"name":"docs","command":"claude","role":{"kind":"member"},"temp":true,"objective":"update the changelog and report done"}'
```

An agent also creates, starts, and stops agents below it, starts new tasks on them, and sends them directives; the protocol contract lists the request shapes. Every other request type is refused, and the refusal names the rule: an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants, send reports to its parent or the person, and read the secrets that you granted to it. A CEO or a team lead agent may also read and change the board (see [The board for agents](#the-board-for-agents)) and the schedules of its own subtree (see [Schedules made by agents](#schedules-made-by-agents)).

A parent agent sends a directive with `directive.send` and the fields `target_agent_id` and `text`. With `task_name`, `task_id`, or both, the directive is a task directive: the target's CLI starts a new session for the task, and the office types the task there. The task name has 1 to 80 printable characters on one line, with no leading or trailing space. The task id has 1 to 32 letters, digits, `.`, `_`, or `-`. With no task id, the office gives the next free `T-<number>`. With the id of an existing task and no task name, the office uses that task's name and reopens that task's session. A new task needs a task name, and the office alone makes a new task with an id of the form `T-<number>`. The answer adds the field `task_id` to the delivery answer:

```sh
office-harnessd agent-call directive.send '{"target_agent_id":"<agent id>","text":"fix the login test","task_name":"fix login"}'
```

```json
{ "delivery": "submitted", "task_id": "T-1" }
```

The office opens the new session only when the checks of a directive hold, and then types the startup prompt of the agent and the task text as one input. A directive with no task fields goes into the session that the CLI shows, as before. Each CLI treats a task directive in its own way:

- `claude` starts the session with the name `<project> <task name> <task id>` in the CLI. The CLI's own session list shows it.
- `opencode` shows the session in its list after the first input, and the office then sets the name in the CLI.
- `codex`, `gemini`, and any other CLI get no name from the office. The name stays in the office, and the session list of the agent shows "name not in the CLI". The new session is still a new session of the CLI. A CLI other than the four above cannot reopen a session, so its task session is listed as "cannot be reopened".

A task session can be reopened with its CLI session id, never with its name. A later task directive with the same task id types into that session. If the CLI can no longer reopen it, the office opens a new session for the task and lists the earlier one as "cannot be reopened". If the run for the task does not start, the office tries once more with a new run. If that fails too, the office withdraws the directive. The action records of the sender and of the target show each of these steps.

A hold or a limit can refuse these requests as well. The answer is `refused`, and its message is one of these, checked after the rules above in this order:

| Message                                        | Meaning                                                                                                                                                                                                                                                                                  |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `the office is on hold`                        | You hold the office.                                                                                                                                                                                                                                                                     |
| `the agent <id> is on hold`                    | The asking agent, the target, or one of their ancestors is on hold.                                                                                                                                                                                                                      |
| `the limit "<name>" allows <n> per 60 seconds` | The agent is over a limit. `<name>` is `directives sent by one agent`, `directives sent to one target agent`, `agents created by one agent`, `starts, stops, and new tasks by one agent`, `reports sent by one agent`, `reads of secrets by one agent`, or `board changes by one agent`. |

The agent decides whether to try again. See [Holding the office and limiting agents](organizing-agents.md#holding-the-office-and-limiting-agents).

An agent acts only within its own descendants: the agents under it in the tree. When the actions of that list arrive, a request about an agent that is not the asking agent's descendant will be refused and recorded.

## Secrets for agents

Open the **Secrets** section of the **Settings** view to save an API key once and let running agents read it without a restart. You give a secret a name such as `OPENAI_API_KEY` and a value of at least 8 bytes, and grant it to each agent that may read it. A grant belongs to one agent: it passes to no parent, child, or later agent. The value is write-only. The section never shows it again; to change it, save a new value under the same name, and every agent reads the new value at its next read. For each grant the section shows the version the agent read last, so you see which agents are behind after a rotation. Deleting a secret removes it and its grants at once; revoking a grant applies at the agent's next read.

The office keeps every value sealed (an authenticated cipher, a fresh nonce for each save, bound to the secret's name and version). The key that seals them is kept outside `office.db`:

| OS      | Where the key lives                                                                                                                                          |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| macOS   | The Keychain of your login.                                                                                                                                  |
| Windows | The Credential Manager of your login.                                                                                                                        |
| Linux   | The Secret Service of your login session (GNOME Keyring, KWallet), when one answers.                                                                         |
| Any     | `secrets.key` in the private folder of the data folder, readable only by your OS user, when no keyring takes the key (for example a headless Linux machine). |

The choice is made once, when you save the first secret, and the section says which one it is (`Stored with: OS keyring` or `Stored with: key file`). If a keyring is locked or its entry is gone, the section says `Locked` with the reason, reads and saves are refused, and nothing is overwritten; it works again when the keyring returns. **Reset** removes every secret and the key, after a confirmation, for a key that is lost for good.

An agent asks for what it may read with `secret.available` and reads one value with `secret.get`:

```sh
office-harnessd agent-call secret.available
office-harnessd agent-call secret.get '{"name":"OPENAI_API_KEY"}' --value-only | tool --password-stdin
```

`--value-only` prints the value alone, with no line break, and prints nothing to standard output on an error. Hand the value to a tool through standard input or a file descriptor, never as an argument: a command line is stored for the sweep of leftover processes and shown in the CLI's own transcript. Every read, and every refusal, is in the agent's action record with the name and the version, never the value. A hold refuses a read, and the limit `reads of secrets by one agent` (default 20 per 60 seconds) applies.

What the office does with a value besides sealing it: it replaces each exact occurrence of a saved value by `[secret NAME]` in the output it stores and replays, in the stored command lines of processes, in the action record, in notifications and Needs you items, and in the text agents send in directives, reports, task texts, the names and objectives of new agents, and the name and command of an `agent.update`; template exports never hold a secret. It does not change the live terminal you watch, a value that an agent changed (for example base64), or what a CLI keeps in its own transcript. A value that an agent has read is in the agent's hands: revoke the grant and save a new value. The server asks the OS not to write a memory dump of itself (Linux and macOS); Windows has no per-process switch for that. A program that runs as you can read the keyring and the key file, as it can read the office token; an agent session on Linux cannot read the key file or the token (see [Private files and agent sessions](operations.md#private-files-and-agent-sessions)). The full threat model is in `specs/changes/archive/0026-agent-secrets/SPEC.md`.

## The board for agents

An agent whose role is CEO or team lead reads and changes the task board with the helper. A member agent, and an agent with no role, cannot: the answer is `refused`, its message says that the board is for CEO and team lead agents, and the action record keeps the refusal.

```sh
office-harnessd agent-call board.list
office-harnessd agent-call board.get '{"card_id":"<card id>"}'
office-harnessd agent-call board.create '{"title":"Fix the login test","note":"","status":"todo","request_key":"<a new key for each card>"}'
office-harnessd agent-call board.update '{"card_id":"<card id>","expected_version":3,"title":"New title","assignee_id":"<agent id>","project_id":null}'
office-harnessd agent-call board.move '{"card_id":"<card id>","status":"doing","expected_version":3}'
office-harnessd agent-call board.delete '{"card_id":"<card id>","expected_version":3}'
```

`board.list` answers every card with its `version`, its project and assignee, and who changed it last, but without the note; `board.get` answers one card with its note. A change names the `version` that the agent read. If anyone changed the card after that, the answer is `conflict` with the card as it is now; if the card was deleted, the answer is `not_found`. `board.update` sends only the fields it changes, and `null` clears the project or the assignee. A new card carries a `request_key`, so a repeated request keeps one card. The assignee and the project must exist in the office.

A hold on the agent or on the office refuses every board request. The limit `board changes by one agent` (default 20 per 60 seconds) counts each change that the office keeps; a read, a refused change, and a change that keeps nothing count none. Each card shows its last changer to you as text: you, the agent by the name it had at the change, or the office when it cleared a link to an agent or a project that was deleted. A delete by an agent is in that agent's action record with the card's title, and every open window says once that the agent deleted the card. An agent change types nothing into any terminal.

## Schedules made by agents

An agent whose role is CEO or team lead reads schedules and makes, edits, switches, and deletes schedules of its own subtree with the helper. A member agent, an agent with no role, `schedule.run_now`, and `schedule.history` stay refused, and the action record keeps the refusal.

```sh
office-harnessd agent-call schedule.list
office-harnessd agent-call schedule.save '{"name":"nightly","text":"run the tests","target_agent_id":"<agent id>","repeat":{"kind":"daily","time":"09:00"},"on":true}'
office-harnessd agent-call schedule.switch '{"schedule_id":"<schedule id>","on":false,"expected_version":2}'
office-harnessd agent-call schedule.delete '{"schedule_id":"<schedule id>","expected_version":2}'
```

The target of such a schedule, or the parent of its new temp, must be the agent or one of its descendants. A change that names an older version than the stored one is refused. An agent switches on only a schedule that an agent made. If an agent changes the target, parent, or text of one of your schedules, the schedule switches off. Before each run the office checks the maker again: when the maker is gone, is no longer a CEO or team lead, or the target left its subtree, the office switches the schedule off, says why, and notifies you. Each change adds one action record entry and one notification, and no Needs you item.

Turn the "Schedules made by agents" switch of the "Safety" group in the "Settings" view off, or set `agents_manage_schedules` to `off`, to refuse all of this. The office then switches off every schedule that an agent made, and only you switch them on again. Two more settings limit it: `limit_schedule_changes_per_agent` (10 per 60 seconds by default) and `limit_schedules_per_agent` (10 by default, 1 to 50). A hold refuses these requests like any agent-made action.

## Definition changes by agents

An agent whose role is CEO or team lead changes the name, the command, the working folder, or the project of an agent of its own subtree with the helper. The same rules as for you apply: the command, the working folder, and the project change only while the target is not running, and every broken rule is listed with its field.

```sh
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","name":"reviewer"}'
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","command":"claude --model opus"}'
```

The answer holds only the agent id, its name, and the names of the fields that changed, never the command or the folder. A member agent, an agent with no role, an agent that names itself or an agent outside its subtree is refused, and the action record keeps the refusal. An agent may not change the command, the working folder, or the project of an agent that holds a secret grant or has an environment variable in its office additions: the whole request is refused with a reason that does not say which of the two it is, and the agent may still rename it. You are not limited. Each kept change counts as one create toward the limit of creates by one agent, adds one action record entry with the agent as actor, and adds one notification that names the agent, the target, and the changed fields, with no Needs you item. A grant that you add after a change does not undo it.

Turn the "Agents may edit agent definitions" switch of the "Safety" group in the "Settings" view off, or set `agents_edit_definitions` to `off`, to refuse all of this; it is on by default. A hold refuses these requests like any agent-made action.

The same agents change the persona of an agent of their own subtree, and give a persona to an agent that they create, under the same switch, role rule, subtree rule, hold, and limit:

```sh
office-harnessd agent-call agent.persona.set '{"agent_id":"<agent id>","persona":"Review every change twice."}'
office-harnessd agent-call agent.create '{"name":"docs","command":"claude","persona":"Write short release notes."}'
```

A blank or `null` persona clears it. A persona has at most 2,000 characters and no control character other than a line break. Each secret value in it is replaced by `[secret NAME]` before the office stores it. The answer of `agent.persona.set` is like the answer of `agent.update`, with the field `persona` in `changed` when the persona changed and an empty list when it did not. A kept change adds one action record entry with the agent as actor and one notification that names no persona text. A create that holds a persona is refused, and the refusal recorded, while the switch is off.
