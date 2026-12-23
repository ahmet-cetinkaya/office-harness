# Changelog

All notable changes to this project are written here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

There is no release yet. office-harness is a self-hosted control room for AI agent CLIs. It runs on your machine only and sends no office data to any outside service.

### Added

- A background server that runs your agents in their own terminals and keeps them running while the desktop app is closed. The server can start at login.
- A desktop app for Linux, macOS, and Windows that shows every agent with its status and attaches to the live terminal of any agent, with copy, paste, text-edit keys, and your own font, text size, line height, and cursor shape.
- An exact status for Claude Code and Codex agents, read from the status hooks of the CLI when you turn on the status hook setting. When a Codex agent cannot use the hooks, its details show the reason.
- Presets for Claude Code, Codex, Antigravity CLI, OpenCode, and Pi, and a custom command for any other CLI. A check before each start tells you when a CLI is not signed in.
- A Model and a Thinking level field in every form that sets the command of an agent or a template, for Claude Code, Codex, Antigravity CLI, OpenCode, and Pi. The Model list shows what the installed CLI offers, or, for Claude Code, the names that the app knows and those that your office uses. A pick writes the option into the command, so each start uses it. OpenCode has no such option in its interactive program, so the office passes the model in another way: an older version of office-harness cannot start an OpenCode agent whose command has `--model`, until you take the option out in its settings tab.
- An OpenCode agent works on a server of its own, inside its session.
- An office view that shows your agents as people at desks in an isometric office, with rooms, furniture, and a desk for each agent.
- When the 3D office view cannot draw, the Office view shows an error in its place with a Try again button and a Report button. Report shows the text of a GitHub issue for you to read, and Open GitHub issue then opens it in your browser.
- Pick the color of the app icon in Settings from 14 palettes. The window icon where the system allows it, the macOS Dock icon, and the accent color of the app follow your pick. The default accent color is teal.
- An organization view with a CEO, projects, teams, team leads, and members. Create, rename, and move agents and teams, and edit the name, command, folder, and project of an agent from its settings tab.
- Create a project, a team, and each of its agents one at a time. A team can start without a lead, and its lead and members are added in the same dialog as any other agent.
- Change the folder of a project from its detail. The dialog names the agents that start there and says what changes for each of them. A CEO can ask for the same change, and you accept or decline it in Needs you.
- Archive an agent instead of deleting it. The office keeps its sessions, files, and history, and you can restore it later.
- A "Needs you" list for agents that wait for input, ring the bell, fail, exit, or send you a report, with a shortcut to jump to the next one, and a way to answer an agent right from its item.
- Directives from you or from a parent agent to a running agent. You can see, withdraw, and edit waiting directives, and they survive a restart.
- Reports from agents to you or to their parent, and a task line on each agent row that shows the last task it was given. Each task goes into its own CLI session.
- Agent and team templates with import and export, and creation of a whole team in one step.
- Temporary agents that do one job and are cleaned up when they finish.
- Git worktree isolation for agents, a read-only browser for the files of an agent, a comparison of an agent branch with its base, and live file previews.
- A task board for you and for CEO and team lead agents. Each card opens in a panel beside the board, or as a full page in a small window, with a markdown body that you write in place, comments in which you can mention agents, its activity, and its attachments, and the board works from the keyboard. An agent adds files and gets copies in the folder that it works in, also when that is the folder of its project, and git does not list the copies.
- A guide to the office for each CEO agent, the first text of its briefing. You read it in the "CEO guide" card of Settings, change it only after a confirmation, and restore the default at any time.
- A language for the talk with your agents. Each briefing tells the agent to talk to you in the language of your system, or in the one of 30 languages that you pick in the "Agent language" card of Settings. The first start after the update changes the briefing of every agent, also on an English system: an agent whose briefing is typed takes one turn for it, and sometimes a second one when the window reports the language later.
- Rename the current session of an agent in its session list. CEO and team lead agents can rename the sessions of the agents below them, also while those work, unless you chose the name. Claude Code, Codex, OpenCode, and Pi show the new name in their own session lists. After the update, each running CEO and team lead with a default system prompt gets one briefing update, which takes one turn. A future version of Claude Code could tell its model that the name came from you.
- A system prompt for each agent, the first text of its briefing, with a default for the CEO, team lead, and member roles. You read it in the Settings tab of the agent, change it for that agent after you turn on Expert mode, and restore the default at any time.
- Schedules that send a directive or start a new temporary agent at a set time.
- Encrypted secrets that you can grant to single agents. The office replaces secret values in what it stores.
- Safety controls: hold the whole office or one agent, per-agent rate limits, and an automatic hold for an agent that keeps hitting a limit.
- Sleep for idle agents, with one key to wake them. An asleep agent also wakes when a directive or a report comes to it. A plan helps you resume interrupted sessions after a crash or restart. The next start ends processes that an unclean stop left behind.
- Back up and restore the whole office from the desktop app. Export it to one file, and import that file into an empty office after a preview of everything that the import will create.
- Shortcuts that you can change in Settings, a switcher to find an agent by name, and an About view with an update check.
- Open an agent project folder in your code editor and pick folders with the system folder dialog.
- Screen reader support and keyboard access across the app.
- Linux installers (`.deb` and AppImage), a macOS image, and a Windows installer from the `release` workflow, which attaches them to a draft release for each version tag. They are not signed. Each installer includes the licenses of the third-party packages it ships, in the `THIRD_PARTY_LICENSES` file.
- Reorder the view tabs: press and hold a tab, then drag it to a new place. Escape cancels. With a tab focused, Ctrl+Shift+Left or Right (Cmd+Shift on macOS) moves it. The order of the view tabs stays after a restart.
- A middle click on a view tab, including a file tab, closes it like its close control. The Office tab ignores it.
- A "Support the project" link in the navigation and in the About view. It opens https://ahmetcetinkaya.me/donate/ in your browser.
- A briefing for each agent at the start of its session: its name, role, team, lead, and direct members, and how to use the office channel. Write a persona for an agent in the new agent form or in its Settings tab, and read the briefing that the agent got in its Details tab. The agent can ask the office who it is.
- A welcome and a five-step setup on the first start of an empty office: it checks your CLI and its sign-in, creates the CEO, and offers a first project and team and the look of the app. You can skip it, come back to it at the same step, and open it again from the "Setup guide" card in Settings.

### Changed

- The palette that you pick under "App icon color" in Settings now colors the whole window, not only the accent: the background, panels, cards, text, muted text, borders, and focus mark take the hue of the palette, in the dark and the light theme. Teal and navy keeps the neutral gray look. Signs that something needs you, the status colors, the terminal, and the office scene keep their colors.

### Fixed

- Two settings that are saved at the same moment no longer undo each other.
- After a crash of the server, the "Resume interrupted" list also warns when a CLI still runs that replaced itself with another program right after its start.
- "Save" in the CEO guide card is off until the text differs, so a click never turns the default guide into a custom one.
- When you accept a change that a CEO or team lead agent asked for itself while that agent starts, the change waits for its next start and is not refused.
- An agent now hears that its request to you is stale when the server stopped while your answer was being carried out.
- An open "Briefing" section in the details of an agent that does not run now follows a change of its team, its project, or the name of another agent.
- Keyboard focus in "Needs you" no longer falls to the page when an item goes by itself, when Escape closes the answer field, or when you dismiss the line above a terminal or cancel a pending change. The jump shortcut no longer says that no agent needs you while a request waits, and an accepted change shows at once in an open Settings tab.
- Opening another agent no longer drops unsaved changes in the Settings tab. The app asks first, as it does for another tab, a team, or a project.
- The app icon in the navigation and the About view is the stepped OH building, in the color you pick in Settings, and not the old "oh" text mark.
- A CEO whose command ends right after its start is now always started again, and held when that fails too. Before, the office could miss that end and leave the CEO down with no notice.
- The release workflow writes the checksums and creates the draft release from the installer files, not from the bundle folders that the build jobs upload them in.
- An agent on OpenCode that asks to approve a command, or any other agent without an exact status that shows a question while a sign moves on its screen, now shows "asks permission" and calls you. It showed "working" before.
- The office no longer types a waiting text into a choice or a sign-in of Gemini CLI that stands in a frame, or into a question of OpenCode.
- A CEO that is on hold because its new session failed at once now shows that hold and its reason, and no longer "stopped trying after 3 short runs".
- The focus ring of a control in the first and the last row of "Needs you" is no longer cut.
- An agent that finished no longer stays "working", with its waiting directives held back, when the office was slow to handle its last output.
- When you answer a question of an agent with one key and no Enter, such as `1`, `y`, or Escape, the waiting directives now arrive once the question is over, and the agent can go to sleep. Before, that key counted as unsent text until you pressed Enter, and the directives were withdrawn after 10 minutes.

### Security

- A stored secret value no longer stays in a CEO guide, a system prompt, or a persona: the office stores `[secret NAME]` in its place, when you save the text and again when you save, replace, or delete a secret. The value does not come back into the text, also when it is a common word. If you replaced or deleted a secret before this version, check these texts once. A secret can be deleted only while the secret store is open.
- The server accepts only local clients that hold the office token, and it keeps its files readable by your user only.
- The app never writes the configuration files of the CLIs that it runs.
- On Windows, a link or a mapped drive in a path that an agent chooses no longer makes the server contact another computer. A working folder that you put on a share works as before.
