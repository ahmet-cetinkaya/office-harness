# Data, token, and troubleshooting

## Data folder

The server keeps its state in your local application data folder:

| OS      | Folder                                                              |
| ------- | ------------------------------------------------------------------- |
| Linux   | `$XDG_DATA_HOME/office-harness`, or `~/.local/share/office-harness` |
| macOS   | `~/Library/Application Support/dev.office-harness.office-harness`   |
| Windows | `%LOCALAPPDATA%\office-harness\office-harness\data`                 |

The folder holds `office.db` (the office), `token` (the office token), `server.json` (the port of the running server), `server.lock`, `server.log`, `output/` (one capped output file for each session), `secrets.key` (the store key of your secrets, only when no OS keyring keeps it, see [Secrets for agents](agent-api.md#secrets-for-agents)), `secret-office-id` (the name of this office in the keyring), `hooks/` (one settings file for each running `claude` session, see [Status from CLI hooks](supported-clis.md#status-from-cli-hooks)), `worktrees/` (the agents' own git worktrees, see [Git worktree isolation](organizing-agents.md#git-worktree-isolation)), and `bin/` (the login copies). The token file, the stored output, and the key file are readable only by your OS user.

The server accepts `--data-folder <path>` to use another folder. A server started at login always uses the default folder.

## Regenerate the token

A client needs the office token before the server accepts it. The app reads the token from the `token` file in the data folder. The server writes the file when it first starts. To make a new token, for example after the server rejected the app:

1. Stop the office server program (`office-harnessd`). The app then shows "The office server is not running".
2. Delete the file `token` in the data folder (the folder that holds `server.json`).
3. In the app, choose "Start server". The server writes a new token and the app reads it.

A client that is already connected can also send the `token.regenerate` request. The server then rejects the old token and closes every connection that used it. The app has no button for this.

## Troubleshooting

**"The office server is not running"** (server not reachable). The app cannot reach the server. Choose "Start server". If the app shows "The server did not start" with a reason, read the reason and the last lines of `server.log` in the data folder.

**"The server did not accept this app"** (not authorized). The server rejected the token that the app reads. Follow the steps in [Regenerate the token](#regenerate-the-token). If you changed the token file another way, choose "Check again".

**"The office server is busy"**. The server has no free connection slot. The app tries again on its own. Wait a few seconds.

**"The server has another version"**. The app and the running server have different versions. Choose "Restart server" and confirm. This stops every running agent and ends its session, and the app starts the server again. If the server speaks a protocol that the app does not know, the app cannot restart it. Stop the server program yourself, then reopen the app.

## Known limits

- A server that the OS starts at login has no `DISPLAY` or `WAYLAND_DISPLAY` variable, so the agents that it runs get none. A CLI can then lose clipboard and browser-open features.
- The installers are not signed (see [Install](install.md#install)).
- The hands-on checks on macOS and Windows are still open. CI runs the Rust tests on all three OSes and the webview tests on Linux, but nobody has used the installers by hand on macOS or Windows yet. The QA status is in [the QA report](../specs/changes/archive/0001-office-server-and-terminal/qa-report.md).
- Windows stops an agent with `taskkill /T /F`. It can miss a child process whose parent already ended.
- The quiet period and the output limit apply after a server restart.
- After an unclean stop of the server, a CLI that ignores the terminal hang-up can keep running until the next server start. The `opencode` background service does. The next start ends it (see [Resume interrupted agents](agent-lifecycle.md#resume-interrupted-agents)). On macOS and on a Linux kernel before 5.3, no process handle exists, so a process that exits and whose id is reused in the short time before the end could be ended by mistake.
- A Pi extension can show a custom dialog that waits for you and sends no blocked report. The office finds such a dialog only when it shows a choice list or question words, and types nothing into a dialog that it finds. A dialog of another form is not found by any check.
- The update check of the About view only tells you about a newer release and links to its page. The app downloads and installs nothing.
- The database upgrade is forward-only. An older program refuses a database that a newer one upgraded. To go back, use the previous program together with a copy of `office.db` that you made before the upgrade (see [Data folder](#data-folder)). The program does not make that copy for you, so copy the file before you install a new version. Restore the copy and the previous program as one step.
