# Agent API

## Calling the office from an agent

While an agent's session runs, office-harness gives that session three environment variables. A `claude` session with the status hooks on gets a fourth, `OFFICE_HARNESS_HOOK_SECRET`, which only authorizes its own status reports. A `codex` session with the status hooks on gets that one and a fifth, `OFFICE_HARNESS_HOOK_URL`, the address that the reports go to. They are additions to the session environment only; office-harness writes nothing to the configuration of the CLI.

| Variable                     | Value                                                                                                                                                      |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `OFFICE_HARNESS_AGENT_TOKEN` | The call credential of this session, as `<agent id>:<secret>`. A new session of the same agent gets a new one, and it stops working when the session ends. |
| `OFFICE_HARNESS_CLI`         | The absolute path of the running `office-harnessd` program.                                                                                                |
| `OFFICE_HARNESS_SERVER_FILE` | The path of the `server.json` file in the data folder, from which the helper reads the port.                                                               |

The office token is not in any agent environment. An agent connection proves its own credential, reaches only the local server, and gets no events and no terminals. On Linux an agent session cannot read the private files of the office (the token, the database, the stored output, and the key file); on Windows, on macOS in this version, and on a Linux system that does not allow it, it can. The reaches that stay open on every system are in [Private files and agent sessions](operations.md#private-files-and-agent-sessions).

In a session of `claude`, the plain name `office-harnessd` leads to the running program: the office puts its folder `call/` first on the `PATH` of that session. In every other session, use the variable: `"$OFFICE_HARNESS_CLI" agent-call`.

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

`briefing` is the whole text that holds now, also when the agent got the last change as a short note. The request takes no target: it answers only about the agent that asks. `role` is `ceo`, `lead`, `member`, `temp`, or `none`; `team` and `persona` are `null` when the agent has none; `lead` is the word `person` when the person is the lead; `members` lists all direct members that are not archived, with the status of each. The answer to a CEO has one more field, `teams`: all teams of the office that are not archived, each as `{ "name": "Web", "project": "Storefront", "lead": { "agent_id": "<lead id>", "name": "Ivy" } }`, with `null` for a team without a project or a lead. Every text in the answer holds `[secret NAME]` in place of a saved secret value and shows a control character as a visible symbol. The answer names no agent outside the lead, the agent itself, and its own subtree. The shapes and the refusals are in `specs/changes/archive/0068-agent-briefing/contracts/agent-channel.md`.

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

The office types the report into the parent's terminal as one line, `[report from <name> (<agent id>): <kind>] <text>`, with the same checks as a directive: it waits while the parent works, shows a question, or a person types there. The parent answers with `directive.send` to the id in the line. A report from the CEO, from an agent without a parent, or with `"for_person":true` goes to you instead: it joins Needs you and notifies you once. Control characters, line breaks, and bidirectional characters in the text show as visible symbols. A newer `info` report replaces the waiting `info` report of the same sender, and the answer then holds `"replaced":true`. A `done`, `question`, or `blocked` report is never replaced: at most 3 of them from one sender wait, and the next one is refused at once. Reports take at most 10 of the queue's 20 places; only the `done` report of a temp and the office's line about an ended temp may pass these two numbers. A report or a directive that was not typed within 24 hours is withdrawn. Holds and the reports limit apply. The shapes are in `specs/changes/archive/0015-upward-reports/contracts/report-protocol.md`.

A report to the person may name one document and offer short answers:

```sh
office-harnessd agent-call report.send '{"kind":"question","text":"Which plan?","for_person":true,"document":"plan.md","choices":["The first","The second"]}'
```

`document` is one `.md` or `.html` file, relative to the agent's folder or absolute inside it, UTF-8 text of at most 1 MiB. The office copies it at that moment, so a later change of the file does not change what you read, and the answer adds `"document":{"name":"plan.md","copied_at":<unix ms>}`. `choices` are at most 4 different texts of 1 to 80 characters. A choice fills your answer field, and nothing is sent until you choose Send. A report to a parent takes neither, and the `done` report of a temp takes no document. A refused document or choice keeps nothing and names the rule; after 10 refused documents in 60 seconds the office reads no other file of that agent for a while. The kept copy has stored secret values replaced, lives in the owner-only `private/documents/` folder of the data folder, and goes when its item leaves Needs you. All copies together hold at most 100 MB.

An agent creates a temp below it with `agent.create` and the fields `"temp": true` and `"objective"`; `"own_worktree": false` turns off its own worktree:

```sh
office-harnessd agent-call agent.create '{"name":"docs","command":"claude","role":{"kind":"member"},"temp":true,"objective":"update the changelog and report done"}'
```

An agent also creates, starts, and stops agents below it, starts new tasks on them, and sends them directives. `agent.start`, `agent.stop`, and `agent.new_task` take the field `agent_id`; the protocol contract lists the other request shapes. Every other request type is refused, and the refusal names the rule: an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants, send reports to its parent or the person, and read the secrets that you granted to it. A CEO or a team lead agent may also read and change the board (see [The board for agents](#the-board-for-agents)) and the schedules of its own subtree (see [Schedules made by agents](#schedules-made-by-agents)). It may also read the office structure, continue an interrupted descendant, and ask you to confirm deletes, archives, restores, and grants, and a CEO may also change the office structure (see [Running the office structure](#running-the-office-structure)). No agent changes the system prompt or the Expert mode of any agent, and none reads those of another agent: the requests `agent.system_prompt.*` and `agent.expert_mode.*` are yours, an agent that sends one is refused with "only the person does this", the refusal is recorded, and no field of `agent.update`, `agent.create`, or `agent.persona.set` takes either value. An agent still reads its own briefing, which starts with its system prompt, with `agent.whoami`.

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

| Message                                        | Meaning                                                                                                                                                                                                                                                                                                                                                                    |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `the office is on hold`                        | You hold the office.                                                                                                                                                                                                                                                                                                                                                       |
| `the agent <id> is on hold`                    | The asking agent, the target, or one of their ancestors is on hold.                                                                                                                                                                                                                                                                                                        |
| `the limit "<name>" allows <n> per 60 seconds` | The agent is over a limit. `<name>` is `directives sent by one agent`, `directives sent to one target agent`, `agents created by one agent`, `starts, stops, new tasks, sleeps, and wakes by one agent`, `reports sent by one agent`, `reads of secrets by one agent`, `board changes by one agent`, `schedule changes by one agent`, `structure changes by one agent`, or `memory writes by one agent`. |

The agent decides whether to try again. See [Holding the office and limiting agents](organizing-agents.md#holding-the-office-and-limiting-agents).

An agent acts only within its own descendants: the agents under it in the tree. When the actions of that list arrive, a request about an agent that is not the asking agent's descendant will be refused and recorded.

## The CEO guide

An agent whose role is CEO gets a guide to the office as its system prompt, the first part of its briefing, before the facts and the request lines. The guide says what a project, a team, and a role are here, which requests a CEO may send, what it does on its own, what it asks you to confirm, and what only you do. It comes with the app. You read it in the "CEO guide" card of the "Agents" group in the "Settings" view, change it only after a confirmation, and restore the default at any time. A CEO with a custom system prompt of its own gets that text in place of the guide. A team lead, a member, a temp, and an agent with no role get no guide: a team lead gets the team lead text as its system prompt, and the others get the member text.

The guide is yours to change. The requests `ceo_guide.get`, `ceo_guide.save`, and `ceo_guide.reset` are refused for an agent with "only the person does this", and the refusal is recorded. A CEO reads the guide only as a part of its briefing, in its start instructions, in a briefing update, and in the `briefing` field of the answer of `agent.whoami`. Each secret value in the guide is replaced by `[secret NAME]`. A change adds one `guide_change` entry to the action record, with the old and the new text, and reaches a running CEO as a briefing update within two seconds. The guide counts in the 8,192 characters of the briefing. As the system prompt it is cut last, from its end, after the pinned titles of the memory, the member names, the request examples, and the persona.

## Secrets for agents

Open the **Secrets** section of the **Settings** view to save an API key once and let running agents read it without a restart. You give a secret a name such as `OPENAI_API_KEY` and a value of at least 8 bytes, and grant it to each agent that may read it. A grant belongs to one agent: it passes to no parent, child, or later agent. The value is write-only. The section never shows it again; to change it, save a new value under the same name, and every agent reads the new value at its next read. For each grant the section shows the version the agent read last, so you see which agents are behind after a rotation. Deleting a secret removes it and its grants at once; revoking a grant applies at the agent's next read.

The office keeps every value sealed (an authenticated cipher, a fresh nonce for each save, bound to the secret's name and version). The key that seals them is kept outside `office.db`:

| OS      | Where the key lives                                                                                                                                          |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| macOS   | The Keychain of your login.                                                                                                                                  |
| Windows | The Credential Manager of your login.                                                                                                                        |
| Linux   | The Secret Service of your login session (GNOME Keyring, KWallet), when one answers.                                                                         |
| Any     | `secrets.key` in the private folder of the data folder, readable only by your OS user, when no keyring takes the key (for example a headless Linux machine). |

The choice is made once, when you save the first secret, and the section says which one it is (`Stored with: OS keyring` or `Stored with: key file`). If a keyring is locked or its entry is gone, the section says `Locked` with the reason, reads and saves are refused, and nothing is overwritten; it works again when the keyring returns. On Linux this also holds for a keyring program that restarts, or that starts only after the office server: the office server connects to it again at the next request. **Reset** removes every secret and the key, after a confirmation. It is only for a key that is lost for good.

An agent asks for what it may read with `secret.available` and reads one value with `secret.get`:

```sh
office-harnessd agent-call secret.available
office-harnessd agent-call secret.get '{"name":"OPENAI_API_KEY"}' --value-only | tool --password-stdin
```

`--value-only` prints the value alone, with no line break, and prints nothing to standard output on an error. Hand the value to a tool through standard input or a file descriptor, never as an argument: a command line is stored for the sweep of leftover processes and shown in the CLI's own transcript. Every read, and every refusal, is in the agent's action record with the name and the version, never the value. A hold refuses a read, and the limit `reads of secrets by one agent` (default 20 per 60 seconds) applies.

What the office does with a value besides sealing it: it replaces each exact occurrence of a saved value by `[secret NAME]` in the output it stores and replays, in the stored command lines of processes, in the action record, in notifications and Needs you items, and in the text agents send in directives, reports, task texts, the names and objectives of new agents, and the name and command of an `agent.update`; template exports never hold a secret. It does not change the live terminal you watch, a value that an agent changed (for example base64), or what a CLI keeps in its own transcript. A value that an agent has read is in the agent's hands: revoke the grant and save a new value. The server asks the OS not to write a memory dump of itself (Linux and macOS); Windows has no per-process switch for that. A program that runs as you can read the keyring and the key file, as it can read the office token; an agent session on Linux cannot read the key file or the token (see [Private files and agent sessions](operations.md#private-files-and-agent-sessions)). The full threat model is in `specs/changes/archive/0026-agent-secrets/SPEC.md`.

## The board for agents

An agent whose role is CEO or team lead reads and changes the task board with the helper. A member agent, and an agent with no role, cannot, except for the cards assigned to it (see Comments below): the answer is `refused`, its message says that the board is for CEO and team lead agents, and the action record keeps the refusal.

```sh
office-harnessd agent-call board.list
office-harnessd agent-call board.get '{"card_id":"<card id>"}'
office-harnessd agent-call board.create '{"title":"Fix the login test","note":"","status":"todo","request_key":"<a new key for each card>"}'
office-harnessd agent-call board.update '{"card_id":"<card id>","expected_version":3,"title":"New title","assignee_id":"<agent id>","project_id":null}'
office-harnessd agent-call board.move '{"card_id":"<card id>","status":"doing","expected_version":3}'
office-harnessd agent-call board.delete '{"card_id":"<card id>","expected_version":3}'
office-harnessd agent-call board.comment.add '{"card_id":"<card id>","text":"Tests pass on my branch.","request_key":"<a new key for each comment>"}'
office-harnessd agent-call board.attachment.list '{"card_id":"<card id>"}'
office-harnessd agent-call board.attachment.add '{"card_id":"<card id>","path":"reports/result.txt"}'
office-harnessd agent-call board.attachment.get '{"attachment_id":"<attachment id>"}'
office-harnessd agent-call board.mine
```

`board.list` answers every card with its `version`, its project and assignee, who changed it last, and the times `created_at` and `changed_at`, but without the note; `board.get` answers one card with its note. The two times are milliseconds since the epoch; a card made before the office kept them has `null` for both. The note is markdown: the card page shows headings, lists, task lists, code, tables, and links formatted. It shows raw HTML as text, an image as its text and address, and makes a link only of an `http`, `https`, or `mailto` address. A change names the `version` that the agent read. If anyone changed the card after that, the answer is `conflict` with the card as it is now; if the card was deleted, the answer is `not_found`. `board.update` sends only the fields it changes, and `null` clears the project or the assignee. A new card carries a `request_key`, so a repeated request keeps one card. The assignee and the project must exist in the office.

Comments. A CEO or team lead agent, and the agent that a card is assigned to whatever its role, read that card with `board.get` and add a comment to it with `board.comment.add`. `board.get` then also answers the card's `comments`, oldest first, each with its author (`person`, or `agent` with the agent's id and the name it had), its times, and `mention_ids`, the ids of the agents that the text mentions. A mention is a markdown link with the agent's id: `[@Reviewer](mention:<agent id>)`. The office keeps the id only when the agent exists, sends nothing to that agent, and gives it no access to the card. The assignee agent lists the cards that are assigned to it with `board.mine`, which answers each card as `board.list` does, but only its own cards. Any other agent that asks for a card, a comment on it, or a list is refused and the action record keeps the refusal. An agent cannot edit or delete a comment, its own included; that request is refused and recorded. A comment may carry a `request_key`, up to 128 characters, so a repeated request keeps one comment: the same key on the same card answers the earlier comment with `"repeated": true`, keeps nothing again, and does not count as a board change; the same key on another card keeps its own comment. A comment holds 1 to 4,000 characters that are not only blank, and a card holds at most 500 comments; a comment that breaks a rule is answered with `invalid` and the rule. A comment does not change the card: its `version` stays, so a change that names the version still succeeds. A comment adds no Needs you item and no notification, types nothing into any terminal, and sends nothing to a mentioned agent. Each kept comment counts as one board change for the limit below. As with every text that an agent sends, every saved secret value is replaced by `[secret NAME]` in a comment, a title, and a note before the office keeps it.

Attachments. The access is the one of comments: a CEO or team lead agent, and the agent that holds the card. Any other agent is refused and the action record keeps the refusal. A hold on the agent or on the office refuses all three requests, and an archived agent has no credential. `board.attachment.list` with `card_id` answers `attachments`, oldest first, each with `id`, `card_id`, `name`, `kind`, `size`, `author`, `created_at`, and `missing` (`true` when the file is gone from the office). `board.attachment.add` with `card_id` and `path` keeps a file of the folder you work in as an attachment and answers `attachment` (the same fields). `board.attachment.get` with `attachment_id` copies an attachment into the folder you work in and answers `path`, the absolute path of the copy, and `attachment`.

Working folder rules. The working folder here is the folder that you work in now: your own working folder or worktree when you have one, else the folder of your project. When the project gets another folder while your session runs, the folder of your session counts until your next start. An agent with none of these has the requests refused. For `add`, `path` is relative to the working folder or absolute, and must name a regular file inside it. The office resolves the path, refuses one that leaves the folder, a folder, a named pipe, and a device, opens the file without following a link, checks that the opened file is the one it checked, and reads only through that handle. A link inside the folder to a file inside the folder is read; a link to anything outside is refused. A path that does not exist and a path outside the folder get the same refusal, so the answer says nothing about files outside. The refusal never repeats the path. On Windows the office opens only a relative path or one from the root of a drive (`C:\` or `C:/`); it gives a network path (`\\host\share`), a device or pipe path (`\\.\`), and a `\\?\` path the same refusal, and opens none of them. On Windows it also reads each link on the path as text before it opens anything, so a link to a share is refused with no contact to the host; give the path inside the working folder, not through another name of that folder. The rules of every attachment apply: 10 MB per file (10,485,760 bytes), 20 per card, 1 GiB (1,073,741,824 bytes) for the office, a name with one of these extensions: `png`, `jpg`, `jpeg`, `gif`, `webp`, `pdf`, `txt`, `md`, `log`, `csv`, `json`, `yaml`, `yml`, `toml`, `diff`, `patch`, `zip`, and, for an image or a PDF, the first bytes of the file must be of that type. The name of the attachment is the last part of `path`, cleaned like every agent text: a saved secret value in it is replaced by `[secret NAME]` before the office keeps it, so the row, every answer, the name of the copy, and the activity hold only the cleaned name. The path itself is the one text that the office does not clean, because it names a file on disk.

The copy. `get` writes the copy to `<working folder>/.office-attachments/<attachment id>-<name>`, where each `/`, `\`, and leading `.` of the attachment's name is replaced by `_`, so the copy is one file name with no folder part and no hidden start. The office makes the folder `.office-attachments` when it is not there, with a `.gitignore` in it that keeps git from listing the copies. A folder of that name that is there already stays as it is, with or without a `.gitignore`. When the office cannot make the folder, the request is refused; make the folder yourself and ask again. Agents that work in one project folder share the copy folder, so a second request for the same attachment is refused while the first copy is there. It never overwrites: a file of that name already there, a link in the place of the copy folder or of the copy, and a copy folder that is not a folder refuse the request, write nothing, and are recorded. Delete a copy yourself when you no longer need it; it stays when the attachment or the card is deleted. Each copy adds the activity entry `attachment_copied` to the card, with the name of the copy as its value. The office writes nothing else there: no other file, and no change to a file that was there.

The activity of the card records `attachment_added` for each kept attachment, `attachment_removed` for each removal by the person, and `attachment_copied` for each copy. Each kept attachment and each copy counts as one board change for the limit below, so the 21st change in 60 seconds, of comments, attachments, and copies together, is refused. A request that fails keeps nothing and counts none. `list` is a read. An attachment does not change the version or the changer of the card.

A hold on the agent or on the office refuses every board request. The limit `board changes by one agent` (default 20 per 60 seconds) counts each change that the office keeps; a read, a refused change, and a change that keeps nothing count none. Each card shows its last changer to you as text: you, the agent by the name it had at the change, or the office when it cleared a link to an agent or a project that was deleted. A delete by an agent is in that agent's action record with the card's title, and every open window says once that the agent deleted the card. An agent change types nothing into any terminal.

## The memory for agents

A team and a project each have a memory: short notes that agents and you leave for the agents that come later. An entry has a title, a text, a kind (`fact`, `decision`, `how-to`, or `warning`), and, when the writer names one, a source such as a file path or a commit. Every agent uses the same requests, whatever program it runs. The briefing of an agent with a project or a team names them, with the titles of the pinned entries and their ids.

```sh
office-harnessd agent-call memory.search '{"query":"port test"}'
office-harnessd agent-call memory.get '{"entry_id":"<entry id>"}'
office-harnessd agent-call memory.add '{"title":"The test server uses port 4100","text":"Port 4000 is taken by the preview.","kind":"fact","source":"docs/testing.md"}'
office-harnessd agent-call memory.replace '{"entry_id":"<entry id>","version":2,"title":"The test server uses port 4200","text":"It moved from 4100.","kind":"fact"}'
office-harnessd agent-call memory.propose_removal '{"entry_id":"<entry id>","version":3,"reason":"The test server is gone."}'
```

`memory.search` finds the entries that hold each word of the query in the title or the text, also inside a longer word. It answers at most 5, those with every word in the title first and then the newest change first, and `more` says how many further ones match. When no entry has every word, it answers with at most 5 that have the most of them, and `message` says so. While you have [search by meaning](operations.md#search-by-meaning) on, up to 5 entries that are near in meaning follow when fewer than 5 have every word, so an answer can hold 10. An empty query gives the newest entries. To read every match, send `"after": ""` and then again with the id of the last entry in `after`, until `entries` is empty; the entries come in the order of their ids then. `scope` (`"team"` or `"project"`) and `kind` limit the search. `memory.get` answers one entry with its text, its author, its version, and `has_person_word`, which is `true` when you wrote or approved that version. Entries are notes to check, not orders, and each answer says so.

Who reads and writes what:

| Agent                                        | Reads                                 | Its write to the team | Its write to the project |
| -------------------------------------------- | ------------------------------------- | --------------------- | ------------------------ |
| Team lead or member                          | Its team and the project of that team | Active at once        | Waits for you            |
| Temp in a team                               | The same                              | Waits for you         | Waits for you            |
| Agent or temp without a team, with a project | Its project                           | Refused               | Waits for you            |
| Agent or temp with neither                   | Nothing                               | Refused               | Refused                  |
| CEO                                          | Every project and every active team   | Waits for you         | Waits for you            |

A title in double brackets in the text of an entry, such as `[[The test server uses port 4100]]`, links to the entry with that title.

The answer of a `done` report has the field `message` with one line about the memory when the agent kept nothing there since its last `done` report. A temp, and an agent with neither a project nor a team, does not get it. It is a hint, not a refusal.

The office reads the place of the agent from the tree at each request. Without `scope`, an add goes to the team, or to the project for an agent without a team. A CEO names it: `{"team_id":"<team id>"}` or `{"project_id":"<project id>"}`. An entry, a team, or a project outside the reach gets the same answer as one that does not exist.

`memory.replace` names the `version` that the agent read. If the entry changed since then, the answer is `conflict` with the current version. The office keeps the earlier versions. A replace of a pinned entry, and of an entry whose current version you wrote or approved, waits for you. An entry that waits is found by no search; the agent that proposed it still reads it with `memory.get`.

No agent removes an entry. `memory.propose_removal` asks you to do it, with a reason of 1 to 300 characters on one line, also for an entry of the own team. The entry stays active until you approve, and is archived then. One removal of an entry can wait at a time.

The answer of a refused write names the rule and its value: a title of 1 to 120 characters on one line, a text of 1 to 2,000, a source of at most 300, no control or invisible characters, one active entry for each title in a team or a project, at most 200 active entries there, at most 20 waiting proposals of one agent and 200 of one team or project, and at most 10 replaces of one entry by agents in 24 hours. The limit `memory writes by one agent` (default 20 per 60 seconds) counts each write that the office keeps. A hold refuses every memory request. Each kept write adds one entry to the action record, with the title and without the text. The record keeps at most 20 refusals of one agent in 60 seconds. A write makes no notification and types nothing into a terminal.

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

An agent whose role is CEO or team lead changes the name, the command, the working folder, or the project of an agent of its own subtree with the helper. The same rules as for you apply: the command, the working folder, and the project change only while the target is not running, and every broken rule is listed with its field. On Windows, every request of an agent that names a folder (this one, a create, a schedule, a project, or a new team lead) is refused and recorded when the folder is not relative or on a drive, or when its drive letter or a link on it leads to anything but a disk of this computer, so an agent cannot name a network folder; only you can.

```sh
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","name":"reviewer"}'
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","command":"claude --model opus"}'
```

The answer holds only the agent id, its name, and the names of the fields that changed, never the command or the folder. A member agent, an agent with no role, an agent that names itself or an agent outside its subtree is refused, and the action record keeps the refusal. The one exception is a change of the agent's own command or working folder, which waits for your confirmation (see [Running the office structure](#running-the-office-structure)). An agent may not change the command, the working folder, or the project of an agent that holds a secret grant or has an environment variable in its office additions: the whole request is refused with a reason that does not say which of the two it is, and the agent may still rename it. You are not limited. Each kept change counts as one create toward the limit of creates by one agent, adds one action record entry with the agent as actor, and adds one notification that names the agent, the target, and the changed fields, with no Needs you item. A grant that you add after a change does not undo it.

Turn the "Agents may edit agent definitions" switch of the "Safety" group in the "Settings" view off, or set `agents_edit_definitions` to `off`, to refuse all of this; it is on by default. A hold refuses these requests like any agent-made action.

The same agents change the persona of an agent of their own subtree, and give a persona to an agent that they create, under the same switch, role rule, subtree rule, hold, and limit:

```sh
office-harnessd agent-call agent.persona.set '{"agent_id":"<agent id>","persona":"Review every change twice."}'
office-harnessd agent-call agent.create '{"name":"docs","command":"claude","persona":"Write short release notes."}'
```

A blank or `null` persona clears it. A persona has at most 2,000 characters and no control character other than a line break. Each secret value in it is replaced by `[secret NAME]` before the office stores it. The answer of `agent.persona.set` is like the answer of `agent.update`, with the field `persona` in `changed` when the persona changed and an empty list when it did not. A kept change adds one action record entry with the agent as actor and one notification that names no persona text. A create that holds a persona is refused, and the refusal recorded, while the switch is off.

## Running the office structure

An agent whose role is CEO or team lead reads the office structure, continues an interrupted descendant, puts an idle descendant to sleep, wakes an asleep descendant, and asks you to confirm the actions that remove or restore agents or give out secrets. A CEO also changes the structure within its own subtree. A member agent and an agent with no role are refused with the role reason. The request shapes are in [the structure protocol](../specs/changes/archive/0074-ceo-office-control/contracts/structure-protocol.md).

**Reads.** These count toward no limit.

```sh
office-harnessd agent-call structure.read
office-harnessd agent-call session.list '{"agent_id":"<agent id>"}'
office-harnessd agent-call confirmation.list
```

`structure.read` answers the projects, the teams, and the agents. A CEO also reads the folder of each project. For an agent of the caller's own subtree it adds the status, the command, the working folder, and the project, with every secret value replaced; for an agent that holds a secret grant or an environment variable it leaves out the command and the folder. For any other agent it gives only the id, the name, the role, and the place. A team lead gets only its own team, its project, and its own subtree. Archived agents and teams are never listed. `session.list` answers the sessions of a descendant with their times, session names, task names, whether the CLI shows the name, and whether each can be continued or reopened, never terminal text. `confirmation.list` answers the caller's own confirmation requests of the last 7 days with their state and reason.

**Structure changes.** Only a CEO makes these:

```sh
office-harnessd agent-call project.create '{"name":"web","folder":"/home/me/web"}'
office-harnessd agent-call project.rename '{"project_id":"<project id>","name":"site","expected_name":"web"}'
office-harnessd agent-call team.create '{"name":"frontend","project_id":"<project id>","lead":{"name":"front lead","command":"claude"}}'
office-harnessd agent-call team.rename '{"team_id":"<team id>","name":"ui","expected_name":"frontend"}'
office-harnessd agent-call team.move '{"team_id":"<team id>","project_id":"<project id>","expected_project_id":null}'
office-harnessd agent-call team.change_lead '{"team_id":"<team id>","new_lead_id":"<agent id>","old_lead_stays":true,"expected_lead_id":"<agent id>"}'
office-harnessd agent-call agent.move '{"agent_id":"<agent id>","team_id":"<team id>","expected_team_id":"<team id>","expected_role":"member"}'
```

The same rules as for you apply, and each change works only on teams and agents of the caller's own subtree. A change names the value that the agent read (`expected_*`); if the value changed since then, the answer is `conflict` with the value as it is now. `team.create` makes the team and its new lead under the caller in one change; without `lead` it makes a team without a lead, and its answer has `lead_agent_id: null`. A CEO adds the lead of such a team with `agent.create` and the role `{"kind":"lead","team_id":"<team id>"}`, and a member of any team with `{"kind":"member","team_id":"<team id>"}`; a second lead is refused with the name of the first. A lead that arrives, also through `team.change_lead`, takes the members of the team over and no session restarts; a lead that a CEO creates over members is one structure change, so it counts under the structure limit and the person is told once. For a team without a lead, `team.change_lead` sends `"expected_lead_id": null` and may leave out `old_lead_stays`, and no temp can join it. An `agent.create` whose role names a `team_id` changes the structure, so it is refused while the switch is off. `team.change_lead` refuses the caller as the new lead, and `agent.move` refuses `null` as the team, because either would take an agent out of the subtree. A team lead creates members and renames members of its own team with `agent.create` and `agent.update`, as before.

**Continue.** `agent.resume` continues the last session of an interrupted descendant the same way as your Resume does: when the CLI cannot continue the session, the office starts a new session and says why, and the resume hold applies. A running agent is refused with "the agent is already running". The lifecycle holds and the limit of starts, stops, new tasks, sleeps, and wakes of the caller apply. The answer names the agent; the outcome follows as for your Resume.

```sh
office-harnessd agent-call agent.resume '{"agent_id":"<agent id>"}'
```

**Rename a session.** `session.rename` names the current session of a descendant. The agent can be at work: the rename starts, stops, and interrupts nothing. A name is 1 to 80 characters on one line, with no control character and no space at either end. The office replaces each stored secret value in it.

```sh
office-harnessd agent-call session.rename '{"agent_id":"<agent id>","name":"Fix the login"}'
```

The answer holds `agent_id`, `session_name`, and `cli`, and it can take up to 10 seconds:

| `cli`         | Meaning                                                                                             |
| ------------- | --------------------------------------------------------------------------------------------------- |
| `shown`       | The session list of the CLI shows the name.                                                         |
| `waiting`     | The CLI gets the name when the agent is free, or for `claude` with the next message of the agent.   |
| `office_only` | Only the office has the name. `reason` says why. [Supported CLIs](supported-clis.md#session-names) says what each CLI does. |

A hold on the office, on the caller, or on the target refuses the request, and a rename counts for the limit of structure changes of the caller. A session that you named yourself keeps your name: the request is refused with "the person named this session".

**Sleep and wake.** `agent.sleep` puts an idle descendant to sleep. `agent.wake` wakes an asleep descendant. Both take only `agent_id`. A CEO or a team lead asks for them, within its own subtree, and a team lead only for its own team. The caller cannot name itself. The target must be active, not archived. A CEO is never in the subtree of an agent, so no agent can put a CEO to sleep, a kept-awake CEO included.

```sh
office-harnessd agent-call agent.sleep '{"agent_id":"<agent id>"}'
office-harnessd agent-call agent.wake '{"agent_id":"<agent id>"}'
```

- **Sleep.** The target must show `waiting for input`. The office checks the blocking conditions of [idle sleep](agent-lifecycle.md#idle-sleep) (an item in Needs you, a hold, a waiting directive or report, text at the input line, a running child, an open permission ask), but it does not wait for the idle time and it does not need idle sleep to be on. It checks them again right before it ends the CLI. When the target does not show `waiting for input` or a condition holds, the answer is `conflict` with the reason, and nothing changes. The answer to a sleep is `{"agent_id":"<agent id>","status":"asleep"}`. The action record has a `sleep` entry with the caller as actor and the reason "put to sleep by <caller name>".
- **Wake.** The office wakes the target as your wake does: it continues the last session, starts a new session when the CLI cannot continue it, applies the resume hold, and checks the sign-in. The answer comes after the wake ended: `{"agent_id":"<agent id>","result":"<result>","text":"<result text>"}`. A target that is not asleep is refused with "the agent is not asleep" and nothing starts. The action record has the wake with the caller as actor.
- **Holds and limit.** The office hold, a hold on the caller or the target, and the limit `starts, stops, new tasks, sleeps, and wakes by one agent` (default 10 per 60 seconds, key `limit_lifecycle_per_agent`) refuse a sleep or a wake. Unlike your own wake, an agent's wake does not run under a hold. A request that names the field `actor` or `caller` is refused. Each refusal is in the action record.

**Keep-awake switch.** `agent.keep_awake.set`, and the field `keep_awake` in `agent.update` or `agent.persona.set`, are refused for every agent with "only the person changes the keep-awake switch". The refusal is in the action record with the agent as actor.

**Startup report.** After a server start, a CEO that is kept awake gets one startup report in its queue, as office text, when its first session after the start has run for the check period of 20 seconds. The office does not keep an unsent report across a server restart. The report has this shape, with one line for each of at most 50 agents of the CEO's subtree that are `interrupted` or `asleep`:

```
[office] startup report: the server started; the office continues none of these agents by itself. Continue one with agent.resume, wake one with agent.wake.
- <name> (<role>), <status>, task: <task name | no task>, last session started <ISO-8601 UTC>, can continue: <yes | no>, on hold: <yes | no>, waiting directives and reports: <n>
- and <k> more
```

Each name and task name passes the secret redaction. The report holds no terminal text. The office starts none of the listed agents.

**Confirmed actions.** These requests change nothing at once. Each takes an optional `document`, as a report to the person does, and no `choices`. Each answers `{"item_id":"<item id>","state":"open"}`, with `document` when one was kept, and puts one confirmation item in Needs you:

| Request          | Fields                                                         | Who            | Target                                                          |
| ---------------- | -------------------------------------------------------------- | -------------- | --------------------------------------------------------------- |
| `agent.archive`  | `agent_id`                                                     | CEO, team lead | An active agent of the caller's subtree, not the caller.        |
| `agent.restore`  | `agent_id`                                                     | CEO, team lead | An archived agent whose last place was in the caller's subtree. |
| `agent.delete`   | `agent_id`                                                     | CEO, team lead | An archived agent whose last place was in the caller's subtree. |
| `team.delete`    | `team_id`                                                      | CEO            | A team whose lead is in the caller's subtree, or a team without a lead. |
| `project.delete` | `project_id`                                                   | CEO            | A project that no agent and no team uses.                       |
| `project.set_folder` | `project_id`, `folder`, `expected_folder` | CEO | A project. `folder` is an absolute path of an existing folder of this machine, and `expected_folder` is the folder that `structure.read` gave. |
| `secret.grant`   | `name`, `agent_id`                                             | CEO, team lead | An agent of the caller's subtree.                               |
| `agent.update`   | `agent_id` of the caller, `command`, `working_folder`, or both | CEO, team lead | The caller itself.                                              |

The item shows who asks, the action, the target, the agents, temps, and teams that the action also ends or restores, the secret name, and for an own change or another folder of a project the current and the new value with every secret value replaced. The item of a project folder names every agent that starts in it; if the folder or these agents differ at Accept, the item becomes stale. A grant item marks a command or folder that an agent changed and that you never approved. Choose Accept or Decline. On Accept the office checks the request again and runs exactly the action that the item shows, as if you asked for it; if the office changed in between, the item becomes stale and nothing happens. An accepted own change applies at once while the agent is stopped. While it runs, the agent's Settings tab shows the pending change with "Cancel change", and the change applies after the agent stops and before its next start, if the rules still hold then. A request to delete permanently an agent that is not archived is refused at once with "only an archived agent is deleted permanently". A request to archive a project or a team is refused with "a project or a team has no archive; ask to archive the team's lead". `secret.revoke` with `name` and `agent_id` takes back a grant of an agent of the caller's subtree at once, with no item. One agent has at most 10 open items.

A running agent learns each outcome as one line in its terminal, `[office] request <item id> <action>: <accepted | declined | stale | refused>`. Any asking agent, a stopped one included, reads the outcome and its reason with `confirmation.list`. A user client reads the document of an item in parts with `needs_you.document.read` and the fields `document_id` and `offset`; the answer holds `data` (base64, at most 512 KiB of content), `end`, `size`, and the `fingerprint` of the shown content. It may name the shown event with `event_id` in `needs_you.dismiss`, and `keep_item` in `notification.read_agent` keeps an item that holds a report. It decides an item with `needs_you.confirm` and the fields `item_id` and `accept` (`true` or `false`), which answers `the item changed` or `the item is gone` when the item is no longer open, reads a pending own change with `agent.pending_change` and the field `agent_id` (the answer holds `pending_command` and `pending_folder`, each `null` when none waits), and cancels it with `agent.cancel_pending_change` and the field `agent_id`.

**Switch, holds, and limit.** Turn the "Agents may change the office structure" switch of the "Safety" group in the "Settings" view off, or set `agents_change_structure` to `off`, to refuse every request of this section with "the person switched off agent changes of the office structure"; it is on by default. A change of a descendant's definition with `agent.update` keeps only the "Agents may edit agent definitions" switch. A request of this section that names the field `actor` or `caller` is refused. Every request passes the holds. Each structure change, each confirmed-action request, and each `secret.revoke` counts toward the limit `structure changes by one agent` (default 20 per 60 seconds, 1 to 100); a continue, a sleep, and a wake count toward the limit of starts, stops, new tasks, sleeps, and wakes instead, and a read counts toward none. Each kept change and each refusal adds one action record entry with the agent as actor, and each kept change and each confirmation request adds one notification.
