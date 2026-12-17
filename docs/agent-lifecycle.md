# Agent lifecycle

## Resume interrupted agents

When the background server stops while agents run (a crash, a logout, a restart of the machine), those agents show `interrupted` at the next start, and none starts by itself. The "Organization" view then offers **Resume interrupted (N)** beside "New agent".

- The dialog lists the interrupted agents in start order: members first, then leads, then the CEO, so a resumed lead finds its members running. Each row says what will happen: continue the session that started at a given time, or start a new session, with the reason (for example, the CLI cannot continue a session, or the session started under another command or folder than the agent has now). Agents on hold are listed unchecked.
- After an unclean stop (for example a SIGKILL of the server, a crash, or a power loss), the agents whose last session was still open are marked. A warning says that their CLI processes from before may still run, and Confirm waits until you tick that you understand that a second copy may start. The session list shows such a session as `lost`. Before this warning, the server ends the leftover processes that it can prove are its own (see below).
- After Confirm, each agent's result shows live: checking, continued, new session (with the reason), on hold (with the reason), or skipped (with the reason). You can close the dialog; the server finishes the checks.
- The office watches each start for 20 seconds. When a continued session ends by itself in that time, the office starts the agent once in a new session. That start is in the agent's action record with the office as actor and the reason, because the CLI's earlier context was not carried over. When that new session also ends within 20 seconds, the office does not start the agent again: it puts the agent on hold with the reason and notifies you once.
- Any end of the CLI within the 20 seconds counts, whatever its exit code. A command that ends quickly by design is started twice and then held; uncheck such agents.

The shapes of the requests are in [the resume protocol](../specs/changes/archive/0013-bulk-resume/contracts/resume-protocol.md).

### Leftover processes after an unclean stop

While a session runs, the server stores the identity of its CLI process and of the helper processes that descend from it. After an unclean stop, the server ends those processes before any agent can start again. The panel shows "Ending processes left from the last run" until this is done, and your start requests wait.

- The server ends a process only when its start time, its command line, and the machine run all match what it stored. It asks the process to stop, and ends it by force after the stop grace period. On Windows it ends it by force at once.
- A process that the server cannot prove is its own is left alone. On Windows and on Linux 5.3 and later, the server ends a process through a handle that it checked, so a process that gets the same process id later is never ended. macOS and a Linux kernel before 5.3 have no such handle: there the server checks the process and then ends it by its process id, so a process that exits and whose id is reused in that short time can be ended by mistake.
- Each result is in the action record as `end_leftover`. When a process cannot be ended, you get a `leftover_kept` notification for the agent.
- After the sweep, the resume warning names only the agents for which the server cannot rule out a running process.

The shapes are in [the sweep protocol](../specs/changes/archive/0017-orphan-sweep/contracts/sweep-protocol.md).

## Idle sleep

Idle sleep is off by default. When you turn it on, the office puts an agent to sleep after it stays idle for a set time. A sleeping agent uses no memory for its CLI or for the helper servers that the CLI started.

Open the "Idle sleep" section of the "Settings" view. Turn the switch on and set the idle time in minutes, a whole number from 5 to 1440. The field shows 30 when you first turn it on. A change applies at once, and the count starts again from that moment, so no agent that was idle for hours sleeps before the idle time has passed. The background server keeps the setting and applies it while the desktop app is closed.

- An agent is idle when its status is `waiting for input` without a break. The idle time counts from the latest of three moments: the agent changed to `waiting for input`, your last key reached its terminal, and you last turned idle sleep on or changed the idle time.
- An idle agent stays awake when it has an item in Needs you, when a hold covers it, when a directive or a report waits in its queue, when pending office text or unsent text of yours waits at its input line, or when one of its children runs. The office checks these again right before it ends the CLI.
- A sleep ends the CLI as your stop does. The agent shows `asleep`. The terminal view keeps the last output, with the lines that the CLI printed while it ended. The office keeps the session so that a wake can continue it. The action record gets one `sleep` entry with the office as actor and the reason "idle for N minutes". A sleep sends no notification and adds no Needs you item.
- **Warning:** a sleep also ends every program that the CLI started and that still runs, such as a background task or a development server. The office does not detect these programs, and their work is lost.
- An asleep agent stays asleep when the server restarts and when you turn idle sleep off. It is not listed in **Resume interrupted**. Nothing starts it except your action.

To wake an agent, give its terminal view keyboard focus and press Enter, or press **Wake** in the terminal view or in the agent's Details tab. No other key reaches the CLI while the agent is asleep. The office continues the last session. When the CLI cannot continue it, the office starts one new session with the reason. When a continued session ends within 20 seconds, the office starts one new session. When that session also ends within 20 seconds, the office puts the agent on hold with the reason and notifies you once, as it does for a resume. The result shows as text in the details and in the terminal view. A hold does not stop a wake, and the hold stays. The wake is in the action record with you as actor.

A directive or a report to an agent that is asleep, or is going to sleep, is refused. The answer says that the agent is not running because it is asleep. The refusal is in the action records.

The shapes of the requests are in [the sleep protocol](../specs/changes/archive/0018-idle-sleep/contracts/sleep-protocol.md).

## Start at login

The server runs only while you are logged in. Agents end when you log out or shut the machine down. After the next login the server starts again, and the agents that were running show `interrupted`. No agent starts without your action.

The app registers the server for login on its first start and on the first start after an upgrade, so you do not need to do it yourself. After you run `office-harnessd unregister`, the app does not register it again; the button below or `office-harnessd register` turns login start on again. The app also shows a "Server at login" section with the button "Start the server at login".

You can also register it from a terminal. `office-harnessd` has the login subcommands:

```sh
office-harnessd register
office-harnessd unregister
office-harnessd status
```

It has one more subcommand, `agent-call`, which runs inside an agent session (see [Calling the office from an agent](agent-api.md#calling-the-office-from-an-agent)).

- `register` copies the server program to `<data folder>/bin/<version>/` and points the login item at that copy. The copy is stable if the app moves or an AppImage unmounts. Each version gets its own folder. Running `register` again gives the same result.
- `unregister` removes the login item and every copy in `<data folder>/bin`, and records in the data folder that login start is off. The other files in the data folder stay. On Windows, stop the server first: Windows does not delete the file of a running program, so the command exits with code 1 when the server runs.
- `status` prints `registered` or `not registered`.

The subcommands always use the default data folder, because the login item starts the server without arguments. On Linux, run them in your desktop session: without a `systemctl --user` connection they do not see a systemd user unit. On Windows the program does not open a console, so redirect the output to read it, for example `office-harnessd status > status.txt`.

The login item is a systemd user unit (or an XDG autostart entry when `systemctl --user` does not answer) on Linux, a LaunchAgent on macOS, and a value under the current user's `Run` registry key on Windows. On Linux, `register` refuses a program path that contains `"`, `\`, `$`, `` ` ``, or `%`, because the login item would read them as special characters. The systemd unit restarts the server after a failure, but not after exit code 75, which means that a server already runs.

Exit codes:

| Code | Meaning                                                                                                                       |
| ---- | ----------------------------------------------------------------------------------------------------------------------------- |
| 0    | The command worked. For `status`, the server is registered.                                                                   |
| 1    | The command failed, for example a file or the OS refused it.                                                                  |
| 2    | An argument is wrong. The subcommands take no arguments, except that `register` accepts `--at-app-start`, which the app uses. |
| 3    | `status` only: the server is not registered.                                                                                  |

The program is in the folder where the installer put the app (the app calls it the sidecar), and a registered copy is in the data folder.
