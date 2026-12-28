# Supported CLIs

| CLI             | Command     | Continue a session |
| --------------- | ----------- | ------------------ |
| Claude Code     | `claude`    | Yes                |
| Codex           | `codex`     | Yes                |
| Gemini CLI      | `gemini`    | Yes                |
| Antigravity CLI | `agy`       | Yes                |
| OpenCode        | `opencode`  | Yes                |
| Pi              | `pi`        | Yes                |
| Other           | any command | No                 |

You can run any other command as an agent. It starts as a generic command and cannot continue a session.

**A shell as an agent.** The office types a directive into the terminal as plain text and then presses Enter. In an AI CLI that is a message. In a plain shell such as `bash` it runs as a command, with the rights of that shell, also when the sender meant it as a sentence: "Check that 2 > 1" makes a file with the name `1`. Give a shell to an agent only when its parent agents may run commands there.

**Who can use Gemini CLI.** Since 2026-06-18, Google does not serve Gemini CLI for personal accounts: the free tier, Google AI Pro, and Google AI Ultra. Its sign-in then says that the client is no longer supported. Use Antigravity CLI (`agy`) with such an account. `gemini` still works with a Gemini Code Assist Standard or Enterprise license of an organization, or with a paid API key. Google ends these licenses step by step. See [the notice of Google](https://developers.google.com/gemini-code-assist/resources/faqs) and [the dates for licenses](https://docs.cloud.google.com/gemini/docs/codeassist/sunset).

Antigravity CLI (`agy`) follows Gemini CLI. `agy` makes a conversation at the first input that you submit; the office reads its id from the conversation files of `agy` and continues that conversation with `--conversation <id>`. A session that ended before its first input cannot be continued. The sign-in screen of `agy` ends the session as not signed in. An `agy` agent takes its status from its terminal, because `agy` reads its hooks only from its own settings files. It shows the same character as a `gemini` agent. Agents that run `gemini` keep working as before; the form shows them under Custom.

office-harness starts each CLI with your home folder, your login environment, and your CLI configuration. It adds only the flags, environment variables, and startup prompt that you set for that agent. It never creates, changes, or deletes a file in a CLI's configuration. It reads some session files of a CLI to tell its sessions apart.

Claude Code asks two questions of its own before a new team can work: see [Questions of Claude Code](#questions-of-claude-code).

The startup prompt is pasted into the terminal after the first output of the CLI. office-harness never presses Enter for you. If the CLI shows a question first, for example a trust question, you answer it and press Enter to submit the prompt. A change to the additions of a running agent applies at the next session start.

## Questions of Claude Code

**May the agent call the office?** An agent sends its reports, directives, cards, and other requests to the office with the command `office-harnessd agent-call`. Claude Code asks you before it runs this command. The question stands in the terminal of the agent, and the agent shows "asks permission". The office never sets a rule that answers it: you decide.

- **For one project:** choose "Yes, and don't ask again for: office-harnessd agent-call \*". Claude Code then keeps the rule in `.claude/settings.local.json` of the project. The rule also holds for an agent in its own worktree of that project.
- **For all projects:** add the rule to `~/.claude/settings.json`:

  ```json
  { "permissions": { "allow": ["Bash(office-harnessd agent-call *)"] } }
  ```

- **To take it back:** delete the rule from that file, or use `/permissions` in Claude Code.

With this rule an agent sends every request of its role without a question of Claude Code. Know what that includes:

- A CEO or a team lead can create and start agents with any command, for example a shell, or `claude` with its permission checks off. The office does not ask you for this.
- An agent can read each secret that you granted to it.

The rule gives no new rights in the office. The office checks each request as before, and an archive, a permanent delete, a grant of a secret, and the other "Confirmed actions" in [Running the office structure](agent-api.md#running-the-office-structure) still wait for you. Claude Code still asks for other commands.

In its auto mode, Claude Code decides about each command itself and may not ask you.

Claude Code can still ask in these cases:

- One command joins the call with something else, for example another program, a command inside the arguments, or a file for the answer. In the mode "accept edits", Claude Code writes such a file in the project without a question, as it does with other files.
- A system prompt that you wrote names `"$OFFICE_HARNESS_CLI"`. Claude Code cannot check a variable, so it asks each time. Write `office-harnessd` in its place. In the CEO guide the office does this for you, also after you changed the guide.

The name leads to the running office only in a session that the office started. With the rule for all projects, a `claude` that you start yourself runs another program of that name without a question, if your `PATH` has one.

Where the office cannot hide its files from the sessions (macOS, Windows, and a Linux system that does not allow user namespaces), an agent can also change the program behind this name. With the rule, that program runs without a question. The office makes the name right again before each start of a `claude` agent.

**Do you trust the folder?** Claude Code asks this at the first start in a new folder. The first answer, "No, exit", is selected and ends the session. To work there, choose "Yes, I trust this folder".

This was checked with Claude Code 2.1.358 on Linux.

## Model and thinking level

The model and the thinking level of an agent are options in its command, so each start and each continue passes them to the CLI again.

| CLI             | Model            | Thinking level                                             |
| --------------- | ---------------- | ---------------------------------------------------------- |
| Claude Code     | `--model <name>` | `--effort <level>`                                         |
| Codex           | `-m <name>`      | `-c model_reasoning_effort=<level>`                        |
| Antigravity CLI | `--model <name>` | `--effort <level>`                                         |
| OpenCode        | `--model <name>` | after the name, as in `--model provider/name#high`         |
| Pi              | `--model <name>` | `--thinking <level>`, or after the name, as in `name:high` |

The interactive program of OpenCode has no option for the model. The office takes `--model` out of the command line and passes the model in the environment variable `OPENCODE_CONFIG_CONTENT` for that run.

- When you set `OPENCODE_CONFIG_CONTENT` yourself, the office changes only its model for the run. When the value is not a JSON object, the agent does not start, and the reason names the variable.
- A continued session of OpenCode keeps the model and the level that it began with. An agent of OpenCode's own configuration that has a model keeps that model.
- With `--server` in the command or the additions, that server can ignore the model.
- The office never passes the briefing with `--prompt`. OpenCode 2.5.1 can submit the prompt of its start before it has read the chosen model, and then sends it to a model of another provider that you have a key for. This also happens to a `--prompt` that you put into the command yourself, so give such a text to the agent after its start.

## OpenCode runs on a server of its own

The office adds `--standalone` to every start and continue of an OpenCode agent, on all systems. The agent then works on a server of its own inside its session, not on the background service of OpenCode that you may run yourself. A session that you began through that service continues the same way.

- The name of a task session and the new name of a renamed session still reach OpenCode. The open screen of a running agent can show the old name until you open the session again.
- With `--server`, `--no-standalone`, or `--standalone=false` in the command or the additions, the office leaves your choice as it is. The work of that agent can then happen outside its session, so the office does not call the session hidden from agent file reads. The same holds for a command that starts a subcommand other than `run` or `mini`.
- OpenCode must take `--standalone`: version 2.2.5 or newer (checked with 2.2.5 and 2.5.1). Older versions were not checked; when such an agent ends at its start, its terminal shows what OpenCode answered.
- A `--` in the command puts the office's option where OpenCode reads no option, so such an agent is not called hidden.
- The office knows OpenCode by the name of the program. A wrapper script, or the program under another name, gets no `--standalone`, and the office cannot tell where its work happens.
- After an update of the office, restart the server once. Agents that started before keep running as they did until then.

**The briefing of an OpenCode agent.** From OpenCode 2.5.1 on, the office writes the briefing of each session to a file of its own and names that file in `OPENCODE_CONFIG_CONTENT` for that run, after the `instructions` that you set there yourself. Nothing of it shows in the chat. The file is in the `instructions/` folder of the data folder, only your OS user can open it, and it goes when the session ends. A session that is hidden from the private files can read its own file, cannot change it, and does not see the files of other sessions. When you save, replace, or delete a secret, the office replaces the old and the new value in these files too; if it cannot, the secret does not change and the office says why.

The office types the briefing after the start instead, once the start screen shows the model, and the Details tab says why, when OpenCode is older or gives no version, when the command names a server, switches the own server off, holds `--`, or starts a subcommand, when your `OPENCODE_CONFIG_CONTENT` is not a JSON object or its `instructions` are not a list, and when the file cannot be written.

## Model lists

A window can ask Codex, Antigravity CLI, OpenCode, and Pi which models they offer. The office runs one fixed command of the program: `codex debug models`, `agy models`, `opencode models --standalone`, or `pi --list-models`. Claude Code has no such command.

- The command runs only when you open a list or refresh it, for at most 10 seconds, in your home folder. It never runs in the folder of a project or an agent, because some programs run code from the folder that they start in. Models that only a project folder sets up are therefore not in the list.
- The program gets your login environment. In the settings of an agent, it also gets the environment variables that you saved for that agent. It gets no secret of the office and no token, and the private files are hidden from it as from a session. If the hiding fails, the program does not run and the list says so. On a system that never allows the hiding, the program runs as a session does there.
- The office keeps the names, labels, and thinking levels in memory until the server ends, and shows a list again for 5 minutes without a new run. It keeps nothing else of the output.
- After the command ends, the office ends its process group. On Windows, and where the office cannot hide the private files, a process that left the group can stay.

## Sign-in check

Before a session of `claude` or `codex` starts, the office asks the CLI whether it is signed in, with its own read-only command (`claude auth status --text`, `codex login status`). The command gets the agent's folder, login environment, and additions, never the office's agent credential, and runs for at most 5 seconds. Other requests do not wait for it.

- When the CLI says it is not signed in, the agent shows `failed`, and the reason says so and tells you to sign in to the CLI in your own terminal. On a running agent, a new task or a continue is refused with that reason, and the running session goes on.
- When the command times out, cannot run, or gives an answer the office does not know, the start goes on as before, with a note in the action record.
- No check runs when the agent's command has its own arguments, the additions hold flags, or a sign-in key variable is set (for example `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`), because the status command cannot see what those change.
- A thinking level and a model of the CLI's own service are no own arguments, so the check still runs. For `claude`, these models are `default`, `best`, `fable`, `opus`, `sonnet`, `haiku`, `opusplan`, and names that start with `claude-`; for `codex`, names that start with `gpt-` or `codex-`. Another name can belong to a gateway, so no check runs for it.
- The answer of the CLI can be wrong when it takes its provider or its key from its own settings. When the office refuses such an agent, add another argument to its command, such as `-c model_provider=<name>` for `codex` or `--settings <file>` for `claude`. The office then does not ask.
- For the first 20 seconds of a `claude`, `codex`, `gemini`, or `agy` session, the office reads the bottom of the screen for the CLI's sign-in screen. When it shows and nobody typed into the terminal, the office ends the CLI, the session ends as not signed in, and you get one notification. A startup prompt that holds the sign-in words turns this watch off. A continued `claude` or `codex` session is not watched, because its old chat can hold these words. The check before the start stays the same.

The office shows at most one line of what the CLI printed, at most 200 characters, with control characters made visible. It never shows or keeps the output of a signed-in answer.

## Status from CLI hooks

For an agent whose CLI is `claude`, the office takes the status from the hooks of the CLI, not from a guess on the output. The office starts the session with its own settings file, which holds report-only hooks. It keeps the file in the `hooks/` folder of the data folder, never in the configuration of the CLI, and your own hooks and settings stay in effect. The status shows within about a second when a turn ends, and a request for permission shows as "asks permission". The details of the agent show the status source, `exact`, `estimated`, or `late`. `codex` reports through one option that the office adds to its command line (see [Status hooks for codex](#status-hooks-for-codex)). `pi` reports its status in its own terminal output (see [Pi](#pi)). The other CLIs use the quiet period.

**A question on the screen.** For every session without an exact status, the office also reads the last lines of the screen. When a question stands there for the quiet period, the agent shows `waiting for input` with "asks permission", also while the CLI moves a sign beside it. The office knows a question by a marked numbered choice, a row of answers such as "Allow once" and "Reject", a key hint that gives Enter and Esc an action each, or a line that ends with "[y/N]". It does not know a command that only prints "Password:" or "Continue?". Text that looks the same, such as a quoted dialog in an answer, can show "asks permission" until it leaves the last lines. The office types no text into any of these questions.

The setting is on by default. To turn it off, open "Status from CLI hooks" in the "Settings" view. A client can use `settings.set` and the key `hook_status` (`on` or `off`). A change applies from the next session start of each agent. When an agent's command or additions already pass a settings option to `claude`, the office adds no file and the session stays estimated.

## Status hooks for codex

An agent whose command runs `codex` gets the same exact status. It needs `codex` 0.166.0 or later, up to the newest version that the office has checked (0.177.4 in this release). A newer version runs as before, estimated, until a later office release has checked it. A version inside that range that the office did not check itself is trusted.

What the office adds to a `codex` start:

- One `-c` option at the end of the command line. It holds seven report-only status hooks, and the trust of exactly those hooks, for that run only. Each hook runs `office-harnessd hook-report <event>`, found through `OFFICE_HARNESS_CLI`.
- Two environment values, `OFFICE_HARNESS_HOOK_SECRET` and `OFFICE_HARNESS_HOOK_URL`, so the report program can send the report to the office. The secret is on no command line.
- No file. The office writes nothing in the folders of `codex`, and reads nothing from them to find the status.

The office never skips hook trust: it passes no `--dangerously-bypass-hook-trust`, and the trust of its own hooks travels in the option. Your own hooks, their trust, and your settings stay as they are. The report program always ends within 2 seconds and has no effect on `codex`, also when the office does not answer.

Before it adds the option, the office checks the version of `codex` and asks `codex` itself to load the option, offline and within 5 seconds. The answer is kept for the life of the server for that program and version.

`codex` starts a session that has a `-c` option without the shared background server. The session shows and works in its terminal as before.

The session stays `estimated`, with the reason in the details, when:

- the hook status setting is off;
- the `codex` version is older than 0.166.0, newer than the checked range, or not known;
- `codex` did not accept the options, or did not answer the check within 5 seconds;
- the command, or the additions, already set `codex` hook options (`-c hooks...`, `--enable hooks`, `--dangerously-bypass-hook-trust`);
- the command runs `codex` without its interactive screen (`exec`, `review`, `--remote`, and similar);
- the command holds `--`, so the office adds no option;
- the command is a batch script that cannot take the option safely;
- your login shell is PowerShell on Linux or macOS;
- the system is Windows. The office does not use the hooks there until the hook shell of `codex` has been checked on a real Windows machine;
- a turn starts and no report arrives within one second (work without a report). The next report makes the session exact again;
- the first start ended early with a non-zero exit code. The office then starts the session once more without the options and says so in the details. This restart is only for a start that ends in its first seconds with no report and no input. A task session that ends this way is not restarted; its directive is withdrawn with the reason.

The setting and the way to turn it off are the same as for `claude` (see above).

Known limits:

- A `codex` that you start from an npm `codex.cmd` shim on Windows follows the Windows rule. When a later release enables the Windows hooks, the office can still refuse the option for a `.cmd` shim as an unsafe batch start, so that agent stays estimated.
- A `codex` tool or a `!` command of yours can read the session secret from the environment. It authorizes only the status reports of its own session.
- `codex` reports no failed turn. After a turn that ends with an error, the session turns `late` after the quiet period.
- Output that the start files of your shell print can reach a hook before its command runs. The office cannot silence it.

## Pi

An agent whose command runs `pi` (the program name, with no folder, extension, or case) is a Pi agent. It needs Pi 1.6.1 or later. At each start the office runs `pi --version` for at most 5 seconds. When Pi is older, gives no version, or does not answer, the agent runs as a general command and the details say why. It keeps the Pi preset and the Pi character.

What the office adds to a Pi start:

- A new session starts with `--session-id <id>`, where the office chooses the id. A continue starts with the same option and the recorded id, never by name and never as "the latest session".
- A new task session also gets `--name <name>` as a start option, so that Pi's own `/resume` list shows the task name. A later rename uses a command (see [Session names](#session-names)).
- From Pi 1.10.0 on, `--append-system-prompt <text>` with the briefing of the agent, at a new session and at a continue. The office types the briefing instead, and the Details tab says why, when Pi is older, when the command already passes that option or `--system-prompt`, chooses its own session, or holds `--`, and when the project (`.pi/APPEND_SYSTEM.md`) or Pi's configuration folder holds an `APPEND_SYSTEM.md`. Pi reads that file only when nothing passes the option, so the office leaves the option out to keep your file in use.
- One environment value, `PI_PROGRAM_STATUS=1`. Pi then writes its status reports into its terminal output, and the office reads only the state of each report (`working`, `blocked`, `done`, `error`, or `idle`). It drops the message of a report and keeps nothing of it. The status is `exact` from the first report, and a Pi question shows as `asks permission`. The session has no settings file and no secret.

The office never passes `--approve` or any other option that trusts the project, answers a question, or turns off a tool, extension, skill, or context file. Pi asks its own questions (project trust, first-time setup, sign-in, the dialogs of extensions). While one shows, the office types nothing into the terminal: the startup prompt and the directives wait until you answer it. The startup prompt is pasted only after Pi turns bracketed paste on. When Pi does not do that within 30 seconds, the office types nothing, and the session note says so. Then you type the prompt yourself.

The session stays `estimated`, with the reason in the details, when:

- the hook status setting is off;
- the command, the additions, or your login environment set `PI_PROGRAM_STATUS` to a value other than `1` (the office keeps your value);
- the command runs Pi without its terminal interface (`-p`, `--print`, `--mode json`, `--mode rpc`);
- no report arrives (see Windows below).

When the command already chooses its own session (`--session`, `--session-id`, `--fork`, `--continue`, `-c`, `--resume`, `-r`, `--no-session`), or holds `--`, the office adds no session option and cannot continue the session. The details show a "Session note" with the reason. Pi's own `/new`, `/resume`, `/fork`, and `/clone` change the session inside the terminal; the office keeps the id that it chose.

**What the presence check reads.** Before a continue, the office checks that Pi still stores the session. It looks where Pi looks, in Pi's order: `--session-dir`, then `PI_CODING_AGENT_SESSION_DIR`, then the `sessionDir` setting of `.pi/settings.json` in the agent's folder (also when Pi does not trust the project), then the same setting of `settings.json` in Pi's configuration folder, else the default folder `sessions/` in that configuration folder (`~/.pi/agent`, or the folder that `--agent-dir` or `PI_CODING_AGENT_DIR` names). It reads only that setting, the names of the files in the session folder, and the id and the working folder in the first line of each stored session. It never reads the messages of a session, never changes a file, and never reads a Pi file to find the status. Pi reads `--session-dir <folder>` and `--agent-dir <folder>` as two words and does not accept the `--option=<folder>` form, so the office reads only the two-word form.

- When Pi stores no such session, a pick in the session list shows "Cannot continue: " with the reason, and nothing starts. A bulk resume or a wake starts a new session and says so in the details and the action record. A task session shows "cannot be reopened".
- When the office cannot tell within 10 seconds (a file cannot be read), it continues on the recorded id and says in the details that it could not check. A task session shows "cannot be reopened".
- A Pi session gets a file only after its first message, so a session with no input cannot be continued.

**Windows.** Whether the Windows terminal layer passes Pi's status reports through depends on the Windows build, so the office decides at run time. On Windows a Pi run starts with the reports on. When no report arrives within one quiet period after the first output, the run stays `estimated` with the reason "no status report from pi arrived, so the status is estimated (on Windows the terminal layer may not pass them)", and the next start tries again. This README states no Windows test result yet.

## Session names

You, a CEO, or a team lead can rename the current session of an agent. The office has the new name at once and also gives it to the CLI:

| CLI                                  | How the CLI gets the name                                                         | When                                           |
| ------------------------------------ | --------------------------------------------------------------------------------- | ---------------------------------------------- |
| `claude`, a name that you give       | the office types `/rename <name>`                                                 | when the agent waits for input                 |
| `claude`, a name that an agent gives | in the answer to its status hook, or as a start option when the session continues | with the next message, or at the next continue |
| `codex`                              | the office types `/rename <name>`                                                 | when the agent waits for input                 |
| `pi`                                 | the office types `/name <name>`                                                   | when the agent waits for input                 |
| `opencode`                           | a command of its own, outside the terminal                                        | at once                                        |
| `gemini`, `agy`, any other command   | not at all                                                                        | the name stays in the office                   |

- The typed command follows the rules of a directive: it waits while the agent works, while a question is open, and while you type. It is no task: the task line stays, and no notification follows.
- The office types it only while the CLI has its paste mode on, and presses Enter only when the input line shows the whole command. If the line does not show it, the office removes the text and tries once more. If you type or click in that moment, the office leaves the line to you, and directives wait until you send or clear it.
- The office then reads the name back from the session data of the CLI. Only the exact name counts. A session that the CLI has not stored yet, which is one without a first message, keeps its name in the office.
- After `/rename`, `claude` tells its model with the next message that the user named the session. So the office types it only for a name that you give. When it cannot type your name, `claude` gets it in the background, as a name of an agent.
- `claude` gets a name in the background only while the session runs with the settings file of the office, which the hook status setting adds.
- While the CLI does not show the name, the line of the current session says when the CLI gets it, for example "the CLI gets this name when the agent is free".
