# Getting started on Linux

This page tells you how to install office-harness on Linux and use it for the first time. For all features, see the [README](../README.md).

office-harness has two programs:

- `office-harness-desktop`, the app that you open.
- `office-harnessd`, the office server. It runs your agents and keeps them running while the app is closed. The app starts it for you.

## 1. Get the installer

Choose one of these ways.

### A. Debian, Ubuntu, and other apt systems

1. Open the Actions tab of the repository on GitHub and run the `release` workflow.
2. When the run ends, download the artifact `installers-ubuntu-latest` and unzip it.
3. Install the package:

   ```sh
   sudo apt install ./office-harness_0.1.0_amd64.deb
   ```

The package puts `office-harness-desktop` and `office-harnessd` in `/usr/bin` and adds "office-harness" to the application menu.

### B. Other distributions (AppImage)

1. Get the `installers-ubuntu-latest` artifact as in A.
2. Make the AppImage executable and start it:

   ```sh
   chmod +x office-harness_0.1.0_amd64.AppImage
   ./office-harness_0.1.0_amd64.AppImage
   ```

### C. NixOS, or a build from source

The CI installers expect the libraries of an apt system, so they do not run on NixOS as they are. Build the app on your machine instead. You need nix with flakes.

```sh
git clone https://github.com/ahmet-cetinkaya/office-harness.git
cd office-harness
nix develop
bun install --frozen-lockfile
cd src/apps/desktop
bun run tauri build --bundles deb
```

The build takes some minutes. Then start the app:

```sh
../../../target/release/office-harness-desktop
```

The server program `office-harnessd` is in the same folder. The app finds it there. If you set `CARGO_TARGET_DIR`, both programs are in `$CARGO_TARGET_DIR/release/` instead.

Notes:

- Do not use `--bundles appimage` on NixOS. The AppImage tool (`linuxdeploy`) does not run there, and the build fails at the bundle step.
- Start the app from the `nix develop` shell, or keep the shell's `XDG_DATA_DIRS`. Without the GTK settings schemas, the folder picker can fail. You can always type a folder path instead.

## 2. Before the first start

Install and sign in to each CLI that you want to run as an agent, in your own terminal: `claude`, `codex`, `gemini`, `agy`, or `opencode`. office-harness uses your login environment and your CLI configuration. It does not sign in for you and does not change CLI files.

## 3. First start

1. Open the app. It shows "The office server is not running".
2. Choose "Start server". The app connects, and the Office view shows "The office has no agents yet".

The first start also registers the server to start when you log in (a systemd user unit, or an XDG autostart entry). To check it, run `office-harnessd status` (on NixOS, from the folder of the app).

The office keeps its data in `~/.local/share/office-harness` (or `$XDG_DATA_HOME/office-harness`).

## 4. Add your agents

1. Choose "New agent". In an office that has agents already, open the Organization view and choose "New agent" there.
2. Type a name.
3. In "Command preset", choose the CLI: Claude Code, Codex, Antigravity CLI, OpenCode, or Custom (any command, for example `gemini`).
4. Type the working folder, an absolute path. Or choose a project, and leave the folder empty.
5. Choose "Create agent".
6. Select the agent, open its Details tab, and choose "Start agent".
7. Open the Terminal tab and type into the CLI. Press `Alt+0` to move focus back to the app.

## 5. Make a team (optional)

1. Open the Organization view.
2. Choose "New project". Type a name and the project folder, then choose "Create project".
3. Choose "New team". Type the team name, choose the project, and type the name and command of the team lead. Without a project, type the lead's working folder.
4. Choose "Create team".
5. Open the menu of the team row (secondary click, or `Shift+F10`) and choose "New member" to add members under the lead.

## 6. Daily use

- **Needs you.** When an agent waits for input, fails, or exits, the "Needs you" number goes up. Press `Ctrl+Shift+J` to open the terminal of the next agent that needs you.
- **Notifications.** The Notifications view lists each event.
- **Close the app.** The agents keep running. When you open the app again, each terminal shows its output.
- **After a reboot or a server stop.** The server starts at login. The agents that ran show `interrupted`. No agent starts without you. In the Organization view, choose "Resume interrupted", check the list, and choose "Confirm". After about 20 seconds, each row shows "Continued" or "New session" with the reason.
- **Archive.** Open the menu of an agent row and choose "Archive". The agent stops and moves to the Archived group. You can restore it.
- **Settings.** The Settings view holds the office hold, the limits for agents, the shortcuts, the secrets, and the token. A saved change stays after you close the app.

## 7. If something goes wrong

- **"The office server is not running".** Choose "Start server". If it does not start, read the last lines of `~/.local/share/office-harness/server.log`.
- **"The server has another version".** This happens after you install a new version while the old server runs. Choose "Restart server" and confirm. This stops the running agents.
- **Before you install a new version,** copy `~/.local/share/office-harness/office.db`. The database upgrade cannot be undone.

For more, see [Troubleshooting](../README.md#troubleshooting) in the README.
