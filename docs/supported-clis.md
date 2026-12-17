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

Antigravity CLI (`agy`) follows Gemini CLI. `agy` makes a conversation at the first input that you submit; the office reads its id from the conversation files of `agy` and continues that conversation with `--conversation <id>`. A session that ended before its first input cannot be continued. The sign-in screen of `agy` ends the session as not signed in. An `agy` agent takes its status from its terminal, because `agy` reads its hooks only from its own settings files. It shows the same character as a `gemini` agent. Agents that run `gemini` keep working as before; the form shows them under Custom.

office-harness starts each CLI with your home folder, your login environment, and your CLI configuration. It adds only the flags, environment variables, and startup prompt that you set for that agent. It never creates, changes, or deletes a file in a CLI's configuration. It reads some session files of a CLI to tell its sessions apart.

The startup prompt is pasted into the terminal after the first output of the CLI. office-harness never presses Enter for you. If the CLI shows a question first, for example a trust question, you answer it and press Enter to submit the prompt. A change to the additions of a running agent applies at the next session start.

## Sign-in check

Before a session of `claude` or `codex` starts, the office asks the CLI whether it is signed in, with its own read-only command (`claude auth status --text`, `codex login status`). The command gets the agent's folder, login environment, and additions, never the office's agent credential, and runs for at most 5 seconds. Other requests do not wait for it.

- When the CLI says it is not signed in, the agent shows `failed`, and the reason says so and tells you to sign in to the CLI in your own terminal. On a running agent, a new task or a continue is refused with that reason, and the running session goes on.
- When the command times out, cannot run, or gives an answer the office does not know, the start goes on as before, with a note in the action record.
- No check runs when the agent's command has its own arguments, the additions hold flags, or a sign-in key variable is set (for example `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`), because the status command cannot see what those change.
- For the first 20 seconds of a `claude`, `codex`, `gemini`, or `agy` session, the office reads the bottom of the screen for the CLI's sign-in screen. When it shows and nobody typed into the terminal, the office ends the CLI, the session ends as not signed in, and you get one notification. A startup prompt that holds the sign-in words turns this watch off.

The office shows at most one line of what the CLI printed, at most 200 characters, with control characters made visible. It never shows or keeps the output of a signed-in answer.

## Status from CLI hooks

For an agent whose CLI is `claude`, the office takes the status from the hooks of the CLI, not from a guess on the output. The office starts the session with its own settings file, which holds report-only hooks. It keeps the file in the `hooks/` folder of the data folder, never in the configuration of the CLI, and your own hooks and settings stay in effect. The status shows within about a second when a turn ends, and a request for permission shows as "asks permission". The details of the agent show the status source, `exact`, `estimated`, or `late`. `pi` reports its status in its own terminal output (see [Pi](#pi)). The other CLIs use the quiet period.

The setting is on by default. To turn it off, open "Status from CLI hooks" in the "Settings" view. A client can use `settings.set` and the key `hook_status` (`on` or `off`). A change applies from the next session start of each agent. When an agent's command or additions already pass a settings option to `claude`, the office adds no file and the session stays estimated.

## Pi

An agent whose command runs `pi` (the program name, with no folder, extension, or case) is a Pi agent. It needs Pi 1.6.1 or later. At each start the office runs `pi --version` for at most 5 seconds. When Pi is older, gives no version, or does not answer, the agent runs as a general command and the details say why. It keeps the Pi preset and the Pi character.

What the office adds to a Pi start:

- A new session starts with `--session-id <id>`, where the office chooses the id. A continue starts with the same option and the recorded id, never by name and never as "the latest session".
- A new task session also gets `--name <name>` as a start option, so that Pi's own `/resume` list shows the task name. The office never types the name into the terminal.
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
