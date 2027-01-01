# Data, token, and troubleshooting

## Back up and restore the office

Open Settings and find "Office backup" in the Security group. Every step works from the keyboard.

**Export.** Choose "Export office". The app first tells you what the file will hold and its size, and what it leaves out: secrets and their grants, environment values (each variable keeps its name and gets an empty value), the store key and the office token, the files of this machine, sessions and stored output, the action record, Needs you items and notifications, the state of a running office, temps, the comments, activity, and attachments of the cards, the persona, the changed system prompt, and Expert mode of each agent, a changed CEO guide, the keep-awake switch of a CEO, the agent language, the switch for structure changes by agents and its limit, the limit of memory writes by agents, the setting of search by meaning and the numbers that it keeps, earlier versions of the memory entries, and the settings of this machine. A secret placeholder in a text keeps its place but loses the name of the secret. CLI commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are, so remove a secret from them first. The export of the office or of one memory, written while your keyring is locked, can also hold a secret value that stands in a memory entry, so unlock the keyring first. The memory of each project and team is in the file: every entry with its state and its pin, and the changes that wait for you. When it needs more than 8 MiB, or the file would pass 32 MiB with it, the app leaves the whole memory out and says so before you save. A file with a memory has format version 3, which older versions of the app refuse; a file without one stays readable for them. Choose "Choose file" and pick the file in the system dialog. The file is created so that only you can read it. Keep it private: anyone who can read it can read your commands, prompts, and notes. The row under the buttons then names the file and the number of records of each kind, or the reason it was not saved. The action record keeps one entry with the counts and the titles of the pinned memory entries.

**Import.** An import goes only into an empty office, for example on a new machine. Choose "Import office" and pick the file. Nothing is written yet: the app shows every agent with its command, folder, flags, environment variable names, startup prompt, and holds, every project, schedule, and template, the settings that differ from this office (the two switches that let agents act for you come first), and the number of memory entries with the titles of the pinned ones, and a warning for each folder that is not an absolute path on this computer. Choose "Import this office" to write it all in one step, or Cancel. A file that the office cannot read, or a check that fails, is refused with the record, the field, and the reason, never with a value of the file. An office that is not empty is refused, and the app names what it already holds.

**After an import nothing runs by itself.** The switch "Agents may change the office structure" and the keep-awake switch of each CEO are off, because the file does not say how you had them. Turn them on again if you want them. Every agent is stopped and starts a new session the first time you start it. Every schedule is off; one whose links all came shows the reason "it came in off with an imported office", and you switch it on without an edit. A schedule whose target, parent, or maker did not come keeps the reason of that link and needs an edit first. The result lists what is left to do: start the agents you need, create the secrets again and grant them, set the personas and the other values that the file does not hold, name the placeholders, set the empty environment values, check the schedules, the holds, and the links that did not come. An open window shows the imported office without a restart.

The shapes of the requests are in [the office request contract](../specs/changes/archive/0061-office-backup-restore/contracts/office-requests.md), the behavior is in [the office backup spec](../specs/changes/archive/0061-office-backup-restore/SPEC.md), and the one-transaction design is in [ADR 0001](adr/0001-office-backup-one-transaction.md).

## Copy the office before an update

A new version can change the database, and that change cannot be undone. The server makes a copy by itself first. It checks the copy, and it changes nothing when the copy or a change fails. You can also [make a copy by hand](#make-a-copy-by-hand), for example to keep one for longer.

The steps for Linux were tried. The steps for macOS and Windows were not tried yet.

### The copies of the server

The copies are in the folder `private/upgrade-copies` of the [data folder](#data-folder). The name `20270214T091500Z-before-0.2.0.db` tells the time in UTC, and the version that changed the database after that copy. The server keeps the copy of the last change and the one before it, and removes older ones. A name that ends with `.try.db` belongs to a change that did not finish. The server never touches files with other names.

A copy holds everything that the office held at that time, also texts and secrets that you deleted later. It can also hold, as plain text, a value that you saved as a secret only after the copy. Only your OS user can read the folder, and Linux hides it from agent sessions. You can delete the copies at any time; the office does not need them.

A copy is for the way back on the same computer. It does not hold the key of your secrets. To move the office to another computer, use the [export](#back-up-and-restore-the-office).

### The server does not start after an update

When the app says that it could not make a copy, or that the upgrade failed, nothing was changed. The last lines of `private/server.log` name the reason.

- **Try again:** remove the cause, for example make room on the disk, and choose "Start server".
- **Work on without the update:** install the version that you used before. It opens the office as it is, and you need no copy.
- **The log says that the database is damaged:** install the version that you used before, open the office, and [export it](#back-up-and-restore-the-office). Then close the app, end the server as in step 2 of [Go back to a copy](#go-back-to-a-copy), and move every file whose name starts with `office.db` from `private` into a new folder. Install the new version, open the app, and import the file into the empty office. The app tells you what an export leaves out.

### Go back to a copy

The office is then as it was at the copy. What came later is only in the folder `after-update`.

1. Close the app, and install the version that you used before the version in the name of the copy.
2. On Linux and macOS, run these commands, one after the other. On macOS, use `~/Library/Application\ Support/me.ahmetcetinkaya.office-harness/private` in the first line. On Linux with `XDG_DATA_HOME` set, use `$XDG_DATA_HOME/office-harness/private`.

   ```sh
   cd ~/.local/share/office-harness/private
   while pkill -o -x office-harnessd; do sleep 1; done
   ls upgrade-copies
   ```

   The second line ends the server and waits until it has ended, which can take half a minute. The third line shows the copies. Put the name of the copy that you want into the first line here, and run these commands:

   ```sh
   copy=upgrade-copies/20270214T091500Z-before-0.2.0.db
   ls "$copy" && mkdir after-update &&
     mv office.db* after-update/ && cp -p "$copy" office.db &&
     rm -rf ../bin
   ```

   - If `ls` shows an error, the name is wrong, and nothing was changed.
   - If `mkdir` says that the folder exists, nothing was changed: rename the folder of the earlier way back, and run the last command again.
   - If `cp` shows an error, do not open the app. Make room on the disk, and then run `cp -p "$copy" office.db && rm -rf ../bin`.

   The last part, `rm -rf ../bin`, removes the copies of the server that start at login. Without it, the newer version could start at the next login and change the database again. The previous version makes its own copy when you open the app.

   On Windows, end `office-harnessd.exe` in the Task Manager, and wait until it is gone from the list. Move every file whose name starts with `office.db` from `private` into a new folder `after-update`. Copy the file from `upgrade-copies` into `private`, and give it the name `office.db`. Delete the folder `bin` of the data folder.

3. Open the app, and choose "Start server".

Never put a copy beside an `office.db-wal` of a later time: the two files do not belong together, and the office can be damaged.

### Make a copy by hand

Stop the server first, and always copy `office.db-wal` together with `office.db`: the newest data can stand only in `office.db-wal`, also after the server has ended. A copy of `office.db` alone can miss all of it. Stopping the server stops your agents.

1. Close the app.
2. On Linux and macOS, run these commands, one after the other. The first line is as in [Go back to a copy](#go-back-to-a-copy).

   ```sh
   cd ~/.local/share/office-harness/private
   while pkill -o -x office-harnessd; do sleep 1; done
   mkdir before-update && cp -p office.db* before-update/
   ```

   If `mkdir` says that the folder exists, nothing was copied: rename the folder of the earlier update, and run the last line again. If `cp` shows an error, the copy is not complete: delete `before-update`, make room on the disk, and run the last line again.

   On Windows, end `office-harnessd.exe` as above. In the folder `private`, make the folder `before-update`, and copy every file whose name starts with `office.db` into it.

3. Install the new version, open the app, and choose "Start server".

The copy stays in `private/`, which Linux hides from agent sessions. A copy in another folder can be read by your agents.

To go back to this copy, follow [Go back to a copy](#go-back-to-a-copy), and install the version that you used when you made it. On Linux and macOS, use this command in place of the one with the name of a copy:

```sh
ls before-update/office.db && mkdir after-update &&
  mv office.db* after-update/ && cp -p before-update/office.db* . &&
  rm -rf ../bin
```

If `cp` shows an error here, make room on the disk, and run `cp -p before-update/office.db* . && rm -rf ../bin`. On Windows, copy the files of `before-update` into `private`.

## Data folder

The server keeps its state in your local application data folder:

| OS      | Folder                                                              |
| ------- | ------------------------------------------------------------------- |
| Linux   | `$XDG_DATA_HOME/office-harness`, or `~/.local/share/office-harness` |
| macOS   | `~/Library/Application Support/me.ahmetcetinkaya.office-harness`    |
| Windows | `%LOCALAPPDATA%\ahmetcetinkaya\office-harness\data`                 |

The folder holds `server.json` (the port of the running server), `server.lock`, `hooks/` (one settings file for each running `claude` session, see [Status from CLI hooks](supported-clis.md#status-from-cli-hooks)), `instructions/` (the briefing of each running OpenCode session, see [OpenCode runs on a server of its own](supported-clis.md#opencode-runs-on-a-server-of-its-own)), `worktrees/` (the agents' own git worktrees, see [Git worktree isolation](organizing-agents.md#git-worktree-isolation)), `bin/` (the login copies), `call/` (the name by which a `claude` session finds the running program, made right again before each start of such a session), `attachments/` (the files that are attached to cards, each under its own id; only your OS user can open it, and the office backup does not carry it), and the folder `private/`.

The folder `private/` holds the private files: `office.db` (the office, with its `-wal` and `-shm` files), `upgrade-copies/` (the copies that the server makes before an update changes the office, see [Copy the office before an update](#copy-the-office-before-an-update)), `token` (the office token), `server.log`, `output/` (one capped output file for each session), `documents/` (the kept copy of each document in Needs you), `secrets.key` (the store key of your secrets, only when no OS keyring keeps it, see [Secrets for agents](agent-api.md#secrets-for-agents)), and `secret-office-id` (the name of this office in the keyring). Only your OS user can open `private/`. On the first start of this version, the server moves these files from the data folder into `private/` before it serves a client, and leaves the file `MOVED-private-files.txt`, which names the new place and holds no secret.

## Private files and agent sessions

**First, what stays open on every system:** on a systemd system, an agent session can ask the user service manager, through the user bus, to run a program outside the session, and that program can read the private files. `systemd-run --user` itself does not work in a Linux session, but any other D-Bus client (for example `gdbus`) can ask.

**Linux.** Each agent session starts in its own user, mount, and process namespaces. In the session, `private/` is empty, `instructions/` shows only the file of that session, and the rest of the data folder is read-only, except `worktrees/`. The session cannot read a private file by any path, through the entries that the system shows for another process (`/proc`), or from a process that it starts, also a detached one. The session keeps your home folder, your login environment, and the configuration of each CLI as before. The call helper, the status hook files, the agent's worktree, and git work as before. The programs of a session have no capabilities: their permitted, effective, inheritable, and ambient sets are empty, and they cannot gain one (`NoNewPrivs` is 1). Their bounding set shows every capability, as in any new user namespace; it is not a control, because it only limits what a process can gain, and a session process can gain nothing.

**Programs that the office starts for an agent.** On Linux, git (with the filter programs that a repository names, for example git LFS), the version and sign-in checks of a CLI, the check that a session is still there, the title command, and the model list of an agent form run hidden in the same way. If the hiding fails for one of them, it does not run: the start goes on without the answer of the check, a model list says that it could not be read hidden, and a git action shows the cause.

**A command that works outside its session.** An agent whose own command lets a server outside the session do its work starts as usual, but the office does not call it hidden: the card and the action record say so. See [OpenCode runs on a server of its own](supported-clis.md#opencode-runs-on-a-server-of-its-own).

**A shared OpenCode service.** OpenCode can run one background service that all its windows share. When one runs outside the agent sessions, the Office token card says so while an agent session runs. The office does not own that service and does not hide files from it. It never starts, stops, or contacts it.

**Windows, macOS in this version, and a Linux system that does not allow the namespaces.** Agent sessions, and the programs that the office starts for them, start as before and can read the private files. Windows does not offer this yet. On macOS the hiding is switched off in this version. A Linux system that turns off unprivileged user namespaces does not allow it. Ubuntu 23.10 and later restricts them through AppArmor: the `.deb` package installs an AppArmor profile for `/usr/bin/office-harnessd` that allows them; the AppImage and a build of your own do not, and their sessions start not hidden. After an upgrade of the `.deb` package, restart the server: the old server starts new sessions through the new program until then, and a session that does not start right after an upgrade starts again after the restart. The Office token card in Settings shows the state, and the action record of each agent that started not hidden has an entry with the reason.

**What stays open.** These reaches stay open on every system. They need a change of the session's environment or of your own files that the office does not make:

1. A login to the same machine with your own keys (for example `ssh localhost`).
2. A scheduled job (`cron`, `at`, and their equivalents) that runs outside the session. In a Linux session, `crontab` and `at` do not work, because their helpers need privileges that the session does not have.
3. A user-level service (a service manager, a desktop message bus, a launchd agent) that the session asks to run a program.
4. A terminal multiplexer, an editor, or a terminal program whose control socket the session can reach.
5. A container engine, which reads a mounted path outside the session.
6. Your desktop (its windows and its input).
7. Your shell startup files and autostart entries, which a session can write.
8. A rename or a replacement of the data folder or of a folder above it, which a session can do, and a mount of the folder that you make after the session started.
9. A copy of a private file from before the first hidden start (a backup, a snapshot, a hard link), and a process of an old session that is still running after the update.
10. Any program that you run.

The network namespace of a Linux session is the one of your machine, so local network services and abstract sockets stay reachable too. They fall under reaches 3, 4, and 10.

The store key of your secrets, when the OS keyring holds it, stays readable by a session: a process of your user can ask the keyring for it over the same user bus, and this version does not change the keyring.

The Office token card therefore says "hidden from agent file reads" and not "hidden".

**Regenerate the token after the first hidden start.** Copies from before (item 9) still hold the old token. A new token makes them useless; see [Regenerate the token](#regenerate-the-token). This covers the token only: the store key and the secrets in an old copy stay as they were.

**Side effects in a Linux session.** `sudo`, `su`, `pkexec`, `crontab`, `at`, and `fusermount` do not work. Files that belong to root show `nobody` as their owner. The session does not see, and cannot send a signal to, a process outside it. A tool that keeps its process id in a lock file can read the lock of another session as stale. A detached process ends when its session ends.

**Go back to an older version.** An older version reads the private files from the data folder. Before you start it, stop the server and move `office.db`, `office.db-wal`, `office.db-shm`, `token`, `server.log`, `output/`, `documents/`, `secrets.key`, and `secret-office-id` from `private/` back into the data folder, then delete `MOVED-private-files.txt`.

The server accepts `--data-folder <path>` to use another folder. A server started at login always uses the default folder.

## Search by meaning

Search by meaning is off until you switch it on in Settings. The office brings no model. It uses a model program that you already have, such as Ollama or LM Studio, over plain `http://`, on this computer or on another one in your private network.

**What goes where.** While it is on, the title and the text of each active memory entry and the searches of your agents go to the one address that you picked. The office replaces the value of each stored secret before. When it cannot open every secret, as after a start with a locked keyring, it sends no text, the search finds by words, and Settings names the secret, or one of them and how many more there are. Before you delete or replace a lost secret, make sure that no memory entry holds its old value: the office does not know that value any more and cannot replace it. It keeps the numbers that come back in `office.db`. They are in no backup and in no export. When you switch it off, the office sends nothing more and removes the numbers.

**The first preparing takes time.** After the switch on, or a change of the model, the office prepares every entry in the background, and the searches of agents find by words until it is done. As a rough measure, 100 entries of 1,500 characters took about 30 seconds with Ollama and about 100 seconds with LM Studio, each with a small model and without a graphics card.

Know these limits before you switch it on:

- **Another computer.** The connection is not encrypted, so others in that network can read the texts. A private address names another computer in another network, and the office does not know in which network you are. Use such an address only in networks that you trust.
- **This computer.** The office knows where it sends the texts, not what the model program does with them. Such a program can pass them on, for example to a linked device.
- **While the model program does not run,** another program on this computer, an agent included, can take its place and receive the texts, also those that this agent may not read.
- **On Windows, and wherever a session starts without hidden files** (see [Private files and agent sessions](#private-files-and-agent-sessions)), an agent can use the files of the office, so it can change this setting or read the numbers.

Agents get no other answer than before when the model program is stopped, slow, or loading its model: the search then finds by words.

## Regenerate the token

A client needs the office token before the server accepts it. The app reads the token from the file `token` in the folder `private/` of the data folder. The server writes the file when it first starts. To make a new token, for example after the server rejected the app:

1. Stop the office server program (`office-harnessd`). The app then shows "The office server is not running".
2. Delete the file `token` in the folder `private/` of the data folder (the folder that holds `server.json`). A data folder from before the private folder keeps it next to `server.json`.
3. In the app, choose "Start server". The server writes a new token and the app reads it.

A client that is already connected can also send the `token.regenerate` request. The server then rejects the old token and closes every connection that used it. In the app, choose "Regenerate token…" in the Office token card of Settings.

## Troubleshooting

**"The office server is not running"** (server not reachable). The app cannot reach the server. Choose "Start server". If the app shows "The server did not start" with a reason, read the reason and the last lines of `server.log` in the folder `private/` of the data folder.

**"The server did not accept this app"** (not authorized). The server rejected the token that the app reads. Follow the steps in [Regenerate the token](#regenerate-the-token). If you changed the token file another way, choose "Check again".

**"The office server is busy"**. The server has no free connection slot. The app tries again on its own. Wait a few seconds.

**"The server has another version"**. The app and the running server have different versions. Choose "Restart server" and confirm. This stops every running agent and ends its session, and the app starts the server again. If the server speaks a protocol that the app does not know, the app cannot restart it. Stop the server program yourself, then reopen the app.

## Known limits

- A server that the OS starts at login has no `DISPLAY` or `WAYLAND_DISPLAY` variable, so the agents that it runs get none. A CLI can then lose clipboard and browser-open features.
- The installers are not signed (see [Install](install.md#install)).
- The hands-on checks on macOS and Windows are still open. CI runs the Rust tests on all three OSes and the webview tests on Linux, but nobody has used the app or its installer by hand on macOS. On Windows there was one hands-on run in a virtual machine, with an earlier build and a stand-in for the agent CLI (see [the Windows report](qa/windows-hands-on.md)). The QA status is in [the QA report](../specs/changes/archive/0001-office-server-and-terminal/qa-report.md).
- Windows stops an agent with `taskkill /T /F`. It can miss a child process whose parent already ended.
- The quiet period and the output limit apply after a server restart.
- After an unclean stop of the server, a CLI that ignores the terminal hang-up can keep running until the next server start. The `opencode` background service does. The next start ends it (see [Resume interrupted agents](agent-lifecycle.md#resume-interrupted-agents)). On macOS and on a Linux kernel before 5.3, no process handle exists, so a process that exits and whose id is reused in the short time before the end could be ended by mistake.
- A Pi extension can show a custom dialog that waits for you and sends no blocked report. The office finds such a dialog only when it shows a choice list or question words, and types nothing into a dialog that it finds. A dialog of another form is not found by any check.
- On Linux, a file copied in a file manager cannot be pasted into a task. Drop it or use Attach. A copied picture can be pasted into the description or a comment.
- In Claude Code, closing the menu of `/resume`, `/config`, or `/permissions` can remove a question from Needs you before you answered it.
- With Antigravity CLI, and with Gemini CLI in its mode that accepts every action (Ctrl+Y), a numbered list that you send to an agent can hold back the texts of other agents to it. The office may take the list for an open question while it is near the bottom of the screen. Type in that terminal until the list has moved up; a directive that waits longer than 10 minutes is withdrawn. This was seen with Gemini CLI; it was not tried with a signed-in Antigravity CLI.
- In a very narrow terminal, about 24 columns or fewer (a small window with a large text size), the office may not see on the screen that Claude Code or Codex asks you something, and a text of another agent can then get into your answer. Claude Code normally also reports its questions to the office, which holds the texts back. Keep the terminal wider while you answer.
- A file preview shows no graphic filters and no parts that a page keeps in a shadow root; the source view shows the whole file. A file that was made to overload the window can still freeze it when you open its preview. The server and the agents keep running; close the app and start it again.
- The update check of the About view only tells you about a newer release and links to its page. The app downloads and installs nothing.
- The exported office file does not hold the personas, the changed system prompts, Expert mode, a changed CEO guide, the agent language, and the limits of agents for structure changes and memory writes. After an import, set them again.
- The database upgrade is forward-only. An older program refuses a database that a newer one upgraded. The server makes a copy before it changes the database. To go back, use that copy and the previous version together. See [Copy the office before an update](#copy-the-office-before-an-update).
