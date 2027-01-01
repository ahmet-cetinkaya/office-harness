<p align="center">
  <img src="src/apps/desktop/src-tauri/icons/128x128.png" width="96" height="96" alt="office-harness icon">
</p>

<h1 align="center">office-harness</h1>

<p align="center">
  office-harness is a self-hosted control room for AI agent CLIs.<br>
  Run Claude Code, Codex, OpenCode, Pi, and other CLIs side by side, see who needs you, and keep them running while the app is closed.
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/office-dark.png">
  <img src="docs/images/office-light.png" alt="The Office view: agents at desks on three floors, with the live terminal of one agent on the right.">
</picture>

## Features

- **An office for your agents.** Every agent sits at a desk in an isometric office, one floor for each team, with its status on a plate. The teams of one project stand together under its name.
- **Live terminals.** A background server runs each CLI in its own terminal and keeps it running while the app is closed. Attach to any agent and type as in a normal terminal.
- **Needs you.** One list of the agents that wait for input, ask for permission, ring the bell, fail, or send you a report, with a shortcut to the next one.
- **An organization.** A CEO, projects, teams, leads, and members. Agents send directives and reports to each other through the office.
- **A task board** for you and for your lead agents, with comments and attached files on each card, and a task line on each agent.
- **A memory** for each team and project: short notes that agents and you leave for the agents that come later. What an agent writes outside its own team waits for your approval. A network graph shows all entries and the links between them.
- **Safety controls.** Hold the whole office or one agent, rate limits for each agent, Git worktree isolation, and encrypted secrets that you grant to single agents.
- **More:** templates, temporary agents, schedules, idle sleep and wake, and resume after a crash.
- **Local only.** The server runs on your machine, accepts only local clients that have the office token, and sends no office data to any outside service, unless you switch on search by meaning and give it the address of another computer.

<table>
  <tr>
    <td width="33%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/organization-dark.png">
        <img src="docs/images/organization-light.png" alt="The Organization view: projects, teams, and agents with their tasks, and the details of one agent.">
      </picture>
      <p align="center">Organization</p>
    </td>
    <td width="33%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/needs-you-dark.png">
        <img src="docs/images/needs-you-light.png" alt="The Needs you view: a failed agent, an agent that asks for permission, and a bell.">
      </picture>
      <p align="center">Needs you</p>
    </td>
    <td width="33%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/tasks-dark.png">
        <img src="docs/images/tasks-light.png" alt="The Tasks view: a board with a column for each status, and one card open beside it with its comments and its description.">
      </picture>
      <p align="center">Tasks</p>
    </td>
  </tr>
</table>

## Install

Download the installer for your OS from the [Releases page](https://github.com/ahmet-cetinkaya/office-harness/releases), or build it from source as [Install](docs/install.md) shows.

| OS      | Installer               | Install                                                                 |
| ------- | ----------------------- | ----------------------------------------------------------------------- |
| Linux   | `.deb` package          | `sudo apt install ./<file>.deb`                                         |
| Linux   | `.AppImage` file        | `chmod +x <file>.AppImage`, then start the file                         |
| NixOS   | nix flake               | `nix profile install github:ahmet-cetinkaya/office-harness/v0.1.0`      |
| macOS   | `.dmg` image            | Apple silicon only. Open it and move the app to the Applications folder |
| Windows | `.exe` installer (NSIS) | Start the `.exe`                                                        |

The installers are not signed. macOS can refuse to open the app: open System Settings, go to Privacy & Security, and choose the option to open the app anyway. Windows SmartScreen can show "Windows protected your PC": choose "More info", then "Run anyway". The macOS installer has not been tested by hand yet, and the Windows installer only once, in a virtual machine with an earlier build.

For a NixOS or Home Manager configuration, for building the installers yourself, and for updates, see [Install](docs/install.md) and [Getting started on Linux](docs/getting-started-linux.md).

## Quick start

1. Start the office-harness app. If the office server is not running, choose "Start server".
2. A new office shows a setup. Pick your CLI (for example Claude Code) and check it, name the CEO and choose its working folder, and choose "Open the Office view". The CEO starts.
3. Select the CEO. Its terminal opens on the right of the window.
4. Type into the terminal as usual. Press `Alt+0` (`Cmd+0` on macOS) to move focus back to the app.
5. Close the app when you want. The agents keep running, and the app shows their output when you open it again.

The full walk-through is in [Using the app](docs/using-the-app.md).

## Documentation

- [Using the app](docs/using-the-app.md): the terminal, keyboard shortcuts, Needs you, the task line, the persona and briefing of an agent, files, and the task board.
- [Organizing agents](docs/organizing-agents.md): the hierarchy, templates, holds and limits, worktrees, temporary agents, and schedules.
- [Agent lifecycle](docs/agent-lifecycle.md): resume, idle sleep, and start at login.
- [Supported CLIs](docs/supported-clis.md) and the [agent API](docs/agent-api.md).
- [Data, token, and troubleshooting](docs/operations.md), including the office backup and the known limits.
- [Development](docs/development.md), [architecture](docs/ARCHITECTURE.md), and [product goals](docs/PRD.md).

The full index is in [docs/](docs/README.md).

## License

office-harness is free software under the GNU Affero General Public License, version 3 or later (`AGPL-3.0-or-later`). See [LICENSE](LICENSE).
