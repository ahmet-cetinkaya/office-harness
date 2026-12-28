# Getting started on Linux

This page tells you how to install office-harness on Linux and use it for the first time. For all features, see the [documentation index](README.md).

office-harness has two programs:

- `office-harness-desktop`, the app that you open.
- `office-harnessd`, the office server. It runs your agents and keeps them running while the app is closed. The app starts it for you.

## 1. Install

Choose the way for your system.

### A. NixOS

The repository flake has a development shell, not a package. So on NixOS you build the app once with that shell and copy the two programs to a folder of your own. You need nix with flakes enabled. Building takes some minutes.

1. Get the code and build it:

   ```sh
   git clone https://github.com/ahmet-cetinkaya/office-harness.git ~/src/office-harness
   cd ~/src/office-harness
   mkdir -p ~/.local/state/office-harness
   nix develop --profile ~/.local/state/office-harness/build-shell \
     -c bash -c "bun install --frozen-lockfile && cd src/apps/desktop && bun run tauri build --no-bundle"
   ```

   The programs link the GTK and WebKit libraries of the shell. `--profile` keeps that shell as a garbage collector root, so `nix-collect-garbage` does not remove the libraries that the app needs. Keep the `build-shell` link.

2. Copy the two programs into one folder. The app finds the server program next to itself.

   ```sh
   mkdir -p ~/.local/opt/office-harness
   install -m 755 target/release/office-harness-desktop target/release/office-harnessd \
     ~/.local/opt/office-harness/
   ```

   If you set `CARGO_TARGET_DIR`, the programs are in `$CARGO_TARGET_DIR/release/` instead of `target/release/`.

3. Add the app to your application menu:

   ```sh
   mkdir -p ~/.local/share/applications
   cat > ~/.local/share/applications/office-harness.desktop <<EOF
   [Desktop Entry]
   Type=Application
   Name=office-harness
   Exec=$HOME/.local/opt/office-harness/office-harness-desktop
   Terminal=false
   EOF
   ```

4. Start "office-harness" from the menu, or run `~/.local/opt/office-harness/office-harness-desktop`.

To update later:

1. Stop your agents, and copy `~/.local/share/office-harness/private/office.db` to a safe place. The database upgrade cannot be undone.
2. Run `git pull` in `~/src/office-harness`, then steps 1 and 2 again.
3. Open the app. If it shows "The server has another version", choose "Restart server" and confirm.

Notes for NixOS:

- Do not build an AppImage on NixOS. The AppImage tool (`linuxdeploy`) does not run there, and the build fails at the bundle step. The installers of a release (deb and AppImage) expect the libraries of other distributions.
- The folder picker of the app needs the GTK settings schemas. A NixOS desktop with GNOME or another GTK desktop has them. Without them, type the folder path instead.

### B. Debian, Ubuntu, and other apt systems

The package needs glibc 2.39 or later, for example Ubuntu 24.04. `ldd --version` shows your version. On an older system `apt` can install the package, but the app does not start; build from source there (see [Install](install.md#build-the-linux-installers-yourself)).

1. Download the `.deb` file from the [Releases page](https://github.com/ahmet-cetinkaya/office-harness/releases).
2. Install the package:

   ```sh
   sudo apt install ./office-harness_0.1.0_amd64.deb
   ```

The package puts `office-harness-desktop` and `office-harnessd` in `/usr/bin` and adds "office-harness" to the application menu.

### C. Other distributions (AppImage)

The AppImage needs glibc 2.39 or later, for example Ubuntu 24.04. `ldd --version` shows your version. On an older system, build from source (see [Install](install.md#build-the-linux-installers-yourself)).

1. Download the `.AppImage` file from the [Releases page](https://github.com/ahmet-cetinkaya/office-harness/releases).
2. Make the AppImage executable and start it:

   ```sh
   chmod +x office-harness_0.1.0_amd64.AppImage
   ./office-harness_0.1.0_amd64.AppImage
   ```

## 2. Before the first start

Install and sign in to each CLI that you want to run as an agent, in your own terminal: `claude`, `codex`, `gemini`, `agy`, `opencode`, or `pi`. office-harness uses your login environment and your CLI configuration. It does not sign in for you and does not change CLI files.

## 3. First start

1. Open the app. It shows "The office server is not running".
2. Choose "Start server". The app connects and shows the setup of a new office.
3. Follow the setup: check your CLI, create the CEO, and, if you want, add a project and a team and pick the look of the app. "Skip setup" closes it. You find it again in the "Setup guide" card of the "Agents" group in "Settings". See [Set up a new office](using-the-app.md#set-up-a-new-office).

The first start also registers the server to start when you log in (a systemd user unit, or an XDG autostart entry). To check it, run `office-harnessd status` (on NixOS, `~/.local/opt/office-harness/office-harnessd status`).

The office keeps its data in `~/.local/share/office-harness` (or `$XDG_DATA_HOME/office-harness`).

## 4. Add your agents

1. In the Office view, click the empty floor with the secondary button (or focus the floor and press the Menu key or Shift+F10) and choose "New agent". In an office that has agents already, open the Organization view and choose "New agent" there.
2. Type a name.
3. In "Command preset", choose the CLI: Claude Code, Codex, Antigravity CLI, OpenCode, Pi, or Custom (any command, for example `gemini`).
4. Type the working folder, an absolute path. Or choose a project, and leave the folder empty.
5. Choose "Create agent".
6. Select the agent, open its Details tab, and choose "Start agent".
7. Open the Terminal tab and type into the CLI. Press `Alt+0` to move focus back to the app.

Claude Code asks two questions of its own: whether you trust a new folder (choose "Yes, I trust this folder"; the first answer ends the session), and whether the agent may call the office (choose "Yes, and don't ask again"; the agent then sends every request of its role without a question, and a CEO or a team lead can also start other agents). See [Questions of Claude Code](supported-clis.md#questions-of-claude-code).

## 5. Make a team (optional)

1. Open the Organization view.
2. Choose "New project". Type a name and the project folder, then choose "Create project".
3. Choose "New team". Type the team name and choose the project.
4. Choose "Create team".
5. Open the menu of the team row (secondary click, or `Shift+F10`) and choose "Add lead". Type a name and choose "Create agent". In a team without a project, also type a working folder.
6. Choose "Add member" in the same menu to add members under the lead.

## 6. Daily use

- **Needs you.** When an agent waits for input, fails, or exits, the "Needs you" number goes up. Press `Ctrl+Shift+J` to open the terminal of the next agent that needs you.
- **Notifications.** The Notifications view lists each event.
- **Close the app.** The agents keep running. When you open the app again, each terminal shows its output.
- **After a reboot or a server stop.** The server starts at login. The agents that ran show `interrupted`. The office starts only a CEO by itself, because "Keep this CEO awake" is on by default; no other agent starts without you. In the Organization view, choose "Resume interrupted", check the list, and choose "Confirm". After about 20 seconds, each row shows "Continued" or "New session" with the reason.
- **Archive.** Open the menu of an agent row and choose "Archive". The agent stops and moves to the Archived group. You can restore it.
- **Settings.** The Settings view holds the office hold, the limits for agents, the shortcuts, the secrets, and the token. A saved change stays after you close the app.

## 7. If something goes wrong

- **"The office server is not running".** Choose "Start server". If it does not start, read the last lines of `~/.local/share/office-harness/private/server.log`.
- **"The server has another version".** This happens after you install a new version while the old server runs. Choose "Restart server" and confirm. This stops the running agents.
- **Before you install a new version,** copy `~/.local/share/office-harness/private/office.db`. The database upgrade cannot be undone.

For more, see [Troubleshooting](operations.md#troubleshooting).
