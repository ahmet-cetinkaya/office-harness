# office-harness documentation

office-harness is a self-hosted control room for AI agent CLIs. A background server, `office-harnessd`, runs your agents in pseudo-terminals and keeps them running while the desktop app is closed. The desktop app shows every agent with its status and attaches to the live terminal of any agent. The server runs only on your machine, accepts only local clients that have the office token, and sends no office data to any outside service. The only outside request of the app is the update check of the About view, which asks the GitHub releases API for the latest version while that view is open. It never writes the configuration files of the CLIs that it runs.

## Guides

| Page                                                 | What it tells you                                                                                                              |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| [Getting started on Linux](getting-started-linux.md) | A step-by-step install and first use on Linux, including NixOS.                                                                |
| [Install](install.md)                                | The installers for each OS, the unsigned-installer notices, and how to build the Linux installers yourself.                    |
| [Using the app](using-the-app.md)                    | First use, editing an agent, keyboard shortcuts, the terminal, Needs you, the task line, the file browser, and the task board. |
| [Organizing agents](organizing-agents.md)            | The agent hierarchy, templates, the office hold and limits, Git worktrees, temporary agents, and schedules.                    |
| [Agent lifecycle](agent-lifecycle.md)                | Resuming interrupted agents, leftover processes, idle sleep, and starting the server at login.                                 |
| [Supported CLIs](supported-clis.md)                  | The CLIs the presets know, the sign-in check, status from CLI hooks, and Pi.                                                   |
| [Agent API](agent-api.md)                            | How an agent calls the office, secrets, the board, schedules, and definition changes made by agents.                           |
| [Data, token, and troubleshooting](operations.md)    | The data folder, the office token, troubleshooting, and the known limits.                                                      |
| [Development](development.md)                        | The toolchain, the `just` recipes, the dependency age rule, CI, and the README screenshots.                                    |

## Design and behavior

For the product goals, see [PRD.md](PRD.md). For the design, see [ARCHITECTURE.md](ARCHITECTURE.md). For the behavior, see the living specs in [specs/](../specs/), one folder for each capability. The first two changes are [the server and terminal spec](../specs/changes/archive/0001-office-server-and-terminal/SPEC.md) and [the agent hierarchy spec](../specs/changes/archive/0002-agent-hierarchy/SPEC.md). For the evidence of the MVP, see [mvp-readiness.md](mvp-readiness.md).
