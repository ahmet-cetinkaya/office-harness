# Agent lifecycle

## Resume interrupted agents

When the background server stops while agents run (a crash, a logout, a restart of the machine), those agents show `interrupted` at the next start. The office starts none of them by itself, except a CEO that is kept awake (see [Keep a CEO awake](#keep-a-ceo-awake)). The "Organization" view then offers **Resume interrupted (N)** beside "New agent".

- The dialog lists the interrupted agents in start order: members first, then leads, then the CEO, so a resumed lead finds its members running. Each row says what will happen: continue the session that started at a given time, or start a new session, with the reason (for example, the CLI cannot continue a session, or the session started under another command or folder than the agent has now). Agents on hold are listed unchecked.
- After an unclean stop (for example a SIGKILL of the server, a crash, or a power loss), the agents whose last session was still open are marked. A warning says that their CLI processes from before may still run, and Confirm waits until you tick that you understand that a second copy may start. The session list shows such a session as `lost`. Before this warning, the server ends the leftover processes that it can prove are its own (see below).
- After Confirm, each agent's result shows live: checking, continued, new session (with the reason), on hold (with the reason), or skipped (with the reason). You can close the dialog; the server finishes the checks.
- The office watches each start for 20 seconds. When a continued session ends by itself in that time, the office starts the agent once in a new session. That start is in the agent's action record with the office as actor and the reason, because the CLI's earlier context was not carried over. When that new session also ends within 20 seconds, the office does not start the agent again: it puts the agent on hold with the reason and notifies you once.
- Any end of the CLI within the 20 seconds counts, whatever its exit code. A command that ends quickly by design is started twice and then held; uncheck such agents.

Each start gives the agent the briefing of that moment, with the titles that are pinned in the memory of its team and its project then. A pin that changes while the agent runs types nothing into its terminal; the agent gets it at its next start, or with the next briefing note.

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
- An idle agent stays awake when its item in Needs you is more than a plain wait for input (a permission ask, a report, a bell, a failure, an exit, or a hold), when its screen shows an open question or cannot be read, when a hold covers it, when a directive or a report waits in its queue, when pending office text or unsent text of yours waits at its input line, when one of its children runs, or when it is a CEO with the keep-awake switch on. The office checks these again right before it ends the CLI.
- A sleep ends the CLI as your stop does. The agent shows `asleep`. The terminal view keeps the last output, with the lines that the CLI printed while it ended. The office keeps the session so that a wake can continue it. The action record gets one `sleep` entry with the office as actor and the reason "idle for N minutes". A sleep sends no notification and adds no Needs you item.
- **Warning:** a sleep also ends every program that the CLI started and that still runs, such as a background task or a development server. The office does not detect these programs, and their work is lost.
- An asleep agent stays asleep when the server restarts and when you turn idle sleep off. It is not listed in **Resume interrupted**. It wakes when you, its CEO, or its team lead wakes it, when a directive, a report, or a run of a schedule comes to it, or, for a CEO that is kept awake, when the office wakes it.

To wake an agent, give its terminal view keyboard focus and press Enter, or press **Wake** in the terminal view or in the agent's Details tab. No other key reaches the CLI while the agent is asleep. The office continues the last session. When the CLI cannot continue it, the office starts one new session with the reason. When a continued session ends within 20 seconds, the office starts one new session. When that session also ends within 20 seconds, the office puts the agent on hold with the reason and notifies you once, as it does for a resume. The result shows as text in the details and in the terminal view. A hold does not stop a wake. The hold stays, except a hold that the office set on a CEO: your wake ends it. The wake is in the action record with you as actor.

A directive or a report to an agent that is asleep, or is going to sleep, wakes it. The office continues its last session and then types the text under the usual rules; the sender hears that the text waits. When the last session cannot be continued because the project has another folder now, the wake starts a new session. In every other case that the session cannot be continued, the office starts no new session: it refuses or withdraws the text and says why.

The shapes of the requests are in [the sleep protocol](../specs/changes/archive/0018-idle-sleep/contracts/sleep-protocol.md).

## Keep a CEO awake

Each CEO has the switch "Keep this CEO awake" in the "Settings" tab of its agent region. The switch is on for each CEO that you create and for each CEO of an office that you upgrade. Only a CEO has it, and only you change it: a request of an agent to change it is refused and recorded. A change applies at once and stays after a restart.

While the switch is on, the office starts the CEO by itself in these cases.

- **The server starts.** After the sweep of leftover processes ends, the office continues the last session of a CEO that is `interrupted`, `exited`, or `failed`, as **Resume interrupted** does, and wakes a CEO that is `asleep`. The action record gets an entry with the office as actor and the reason "kept awake: server start". The office starts only this CEO. Every other interrupted agent stays `interrupted` until you resume it, or its CEO or team lead continues it.
- **The CLI ends by itself.** The office starts the CEO again after 10 seconds. A start that ends within 10 minutes is a short run. After one short run the wait is 60 seconds, and after two short runs in a row it is 5 minutes. A start that runs longer than 10 minutes sets the count of short runs to zero. The reason in the action record is "kept awake: the CLI ended by itself".
- **The third short run in a row.** The office stops trying, puts the CEO on hold with the reason "kept awake: stopped trying after 3 short runs", and notifies you once. Release the hold or start the CEO yourself to begin again. Your start ends this hold, and any other hold that the office set on the CEO. A hold that you set yourself stays until you release it.

While the office still tries, a failure or an exit of the CEO shows in the "Notifications" list only and sends no system notification. You get the system notification when the office gives up. A CEO that ends within 20 seconds after you, an agent, or a schedule started it notifies you at once, and so does one that ends while a hold covers it.

The office does not start the CEO in these cases.

- You stopped the CEO. It stays `stopped` across restarts until you start it, continue it, wake it, or give it a new task.
- The office hold or a hold on the CEO is on. The office starts the CEO within 10 seconds after the last such hold is released.
- The CEO is archived.
- The sweep cannot rule out that a process of the last session still runs. You get a notification.

Idle sleep never puts a kept-awake CEO to sleep, and no agent can put it to sleep.

The CEO's Details tab and its row in the "Organization" view show the state as text, without a reload: "awake", "starting", "starting again in N seconds (short run K of 3)", "stopped by you", "waiting: office on hold" or "waiting: on hold" with the reason of the hold, "stopped trying after 3 short runs", or "waiting for you: a process of the last session may still run".

When the first session of a CEO after a server start runs and 20 seconds have passed, the CEO gets one startup report in its queue. The report lists, at most 50 agents of its own subtree that are `interrupted` or `asleep`. For each agent it gives the name, the role, the status, the last task, the start of the last session, whether that session can continue, whether a hold covers the agent, and the number of waiting directives and reports. The report holds no terminal text. The CEO then decides which agents to continue with `agent.resume`, or to wake with `agent.wake`. The office starts none of them by itself.

## Start at login

The server runs only while you are logged in. Agents end when you log out or shut the machine down. After the next login the server starts again, and the agents that were running show `interrupted`. No agent starts without your action, except a CEO that is kept awake (see [Keep a CEO awake](#keep-a-ceo-awake)).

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
