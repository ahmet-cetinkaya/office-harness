# Getting started on Linux

This page tells you how to install office-harness on Linux and use it for the first time. For all features, see the [documentation index](README.md).

office-harness has two programs:

- `office-harness-desktop`, the app that you open.
- `office-harnessd`, the office server. It runs your agents and keeps them running while the app is closed. The app starts it for you.

## 1. Install

Choose the way for your system.

### A. NixOS

The repository is a flake with a package for `x86_64-linux`. You need nix with flakes enabled. Nix builds the app from source, which can take more than ten minutes the first time and needs no other tool. The app and its libraries take about 1 GB. On another Linux with nix, the window can stay without graphics, because the package uses the graphics drivers of NixOS. Use the `.deb` or the AppImage there.

To try the app without installing it, run `nix run github:ahmet-cetinkaya/office-harness/v0.1.0`. This uses your real data folder and registers the server at login, as an installed app does.

**With a profile.** This is the shortest way:

```sh
nix profile install github:ahmet-cetinkaya/office-harness/v0.1.0
```

**In your NixOS configuration.** Add the input and the package to your `flake.nix`:

```nix
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.office-harness.url = "github:ahmet-cetinkaya/office-harness/v0.1.0";

  outputs = { nixpkgs, office-harness, ... }: {
    nixosConfigurations.my-computer = nixpkgs.lib.nixosSystem {
      modules = [
        ./configuration.nix
        { environment.systemPackages = [ office-harness.packages.x86_64-linux.default ]; }
      ];
    };
  };
}
```

**With Home Manager.** Add the same input, and put the package into `home.packages`:

```nix
{ home.packages = [ office-harness.packages.x86_64-linux.default ]; }
```

Do not set `inputs.office-harness.inputs.nixpkgs.follows`: the package was tried only with the nixpkgs version of its own lock file.

Then start "office-harness" from the application menu, or run `office-harness-desktop`. The menu of some desktops shows a new app only after you log in again. On KDE Plasma, the app can show without its icon after the first install: log out and in once, and the icon appears.

To update:

1. With a profile, run `nix profile remove office-harness`, then the install command with the new version. In a configuration, change the version in the input and rebuild.
2. Close the app and open it again. If it shows "The server has another version", choose "Restart server" and confirm. This stops the running agents.

The database upgrade cannot be undone. The server copies the office before it, and you can go back with that copy: see [Copy the office before an update](operations.md#copy-the-office-before-an-update).

The server that starts at login is a copy in `~/.local/share/office-harness/bin`. It needs libraries of the package that it came from, so the app keeps that package with the link `nix-login-package` in `~/.local/state/office-harness`, and its own package with the link `nix-package` beside it. Therefore `nix-collect-garbage` cannot break the start at login. Each start of the app brings the links up to date. The copy moves to the installed version once the upgrade of the office is done.

To remove the app, close it and run these commands. The second one stops the server and your agents. In a configuration, take the package out and rebuild instead of the last command. Your data folder stays.

```sh
office-harnessd unregister
pkill -x office-harnessd
rm -f ~/.local/state/office-harness/nix-package ~/.local/state/office-harness/nix-login-package
nix profile remove office-harness
```

If you built the app by hand before, into `~/.local/opt/office-harness`: install the package, then delete that folder, `~/.local/share/applications/office-harness.desktop` (it hides the menu entry of the package), and `~/.local/state/office-harness/build-shell`. Your office stays, because both use the same data folder.

Do not build an AppImage on NixOS: the AppImage tool (`linuxdeploy`) does not run there. The installers of a release (deb and AppImage) expect the libraries of other distributions.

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

The first start also registers the server to start when you log in (a systemd user unit, or an XDG autostart entry). To check it, run `office-harnessd status`.

The office keeps its data in `~/.local/share/office-harness` (or `$XDG_DATA_HOME/office-harness`).

## 4. Add your agents

1. In the Office view, click the empty floor with the secondary button (or focus the floor and press the Menu key or Shift+F10) and choose "New agent". In an office that has agents already, open the Organization view and choose "New agent" there.
2. Type a name.
3. In "Command preset", choose the CLI: Claude Code, Codex, Antigravity CLI, OpenCode, Pi, or Custom (any command, for example `gemini`).
4. Type the working folder, an absolute path. Or choose a project, and leave the folder empty.
5. Choose "Create agent".
6. Select the agent, open its Details tab, and choose "Start agent".
7. Open the Terminal tab and type into the CLI. Press `Alt+0` to move focus back to the app.

Claude Code asks two questions of its own: whether you trust a new folder (choose "Yes, I trust this folder"; the first answer ends the session), and whether the agent may call the office (choose "Yes, and don't ask again"; the agent then sends every request of its role without a question). See [Questions of Claude Code](supported-clis.md#questions-of-claude-code).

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
- **You want to go back to the previous version.** An older version does not open a database that a newer one changed. Go back with the copy that the server made before the change. See [Copy the office before an update](operations.md#copy-the-office-before-an-update).

For more, see [Troubleshooting](operations.md#troubleshooting).
