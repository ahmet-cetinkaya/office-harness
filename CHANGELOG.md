# Changelog

All notable changes to this project are written here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- A text to an agent waits up to 24 hours instead of 10 minutes, so it also arrives after a long turn. The 24 hours count from the moment the office accepted it, also while the computer is off.
- A `done`, `question`, or `blocked` report stays in the queue when the same agent sends another report. At most 3 of them from one agent wait at a time, and the next one is refused at once with the reason. Only a newer `info` report replaces a waiting `info` report.

### Fixed

- The screens for a server that did not start or did not accept the app name the right place of the server log and the token file. Both are in the folder `private` of the data folder.

## [0.1.0] - 2027-01-01

This is the first release. office-harness is a self-hosted control room for AI agent CLIs. It runs on your machine only and sends no office data to any outside service, unless you switch on search by meaning and give it the address of another computer.

### Added

#### Agents and their terminals

- A background server that runs your agents in their own terminals and keeps them running while the desktop app is closed. The server can start at login.
- A desktop app for Linux, macOS, and Windows that shows every agent with its status and attaches to the live terminal of any agent, with copy, paste, text-edit keys, and your own font, text size, line height, and cursor shape.
- Presets for Claude Code, Codex, Antigravity CLI, OpenCode, and Pi, and a custom command for any other CLI. A check before each start tells you when Claude Code or Codex is not signed in.
- The form of an agent says when its program is a plain shell, which runs each message as a command.
- An agent on Gemini CLI whose Google account is no longer served ends as not signed in and shows the message of the CLI.
- An agent whose persona or briefing holds the sign-in words of its CLI is not ended as "not signed in".
- An agent program that leaves a helper process running does not block the start of agents.
- A Model and a Thinking level field in every form that sets the command of an agent or a template, for Claude Code, Codex, Antigravity CLI, OpenCode, and Pi. The Model list shows what the installed CLI offers, or, for Claude Code, the names that the app knows and those that your office uses. A pick writes the option into the command, so each start uses it.
- An exact status for Claude Code and Codex agents, read from the status hooks of the CLI. This is on by default, and you can turn it off in the settings. When a Codex agent cannot use the hooks, its details show the reason. For other CLIs the office reads the status from the terminal.
- An OpenCode agent works on a server of its own, inside its session. This needs OpenCode 2.2.5 or newer.
- Sleep for idle agents, with one key to wake them. An asleep agent also wakes when a directive or a report comes to it.
- A CEO that stays awake: the office starts it again after a restart of the server or when its CLI ends by itself, and puts it on hold with a notice after three short runs. You can turn this off for each CEO.
- A plan to resume interrupted sessions after a crash or a restart. The next start ends processes that an unclean stop left behind, and the list warns you when one may still run.
- Temporary agents that do one job and are cleaned up when they finish.
- Schedules that send a directive or start a new temporary agent at a set time.

#### Your office

- An Office view that shows your agents at desks in an isometric office, with rooms, furniture, and a floor for each team. Its light follows the time of day, or stays at day or night. A pulse of light travels between two desks when one agent sends something to another. Agents and floors have a menu with their actions.
- The teams of one project stand together in the Office view, on one softly tinted background with the name of the project, and in the same order in the Floors list. The line under a floor names its team and its project, and where there is room, a white board on the wall shows the same names. A team without a project stands on its own below them. Floors are numbered from the bottom up, so the numbers above a floor change when it is added, moved, or deleted.
- A cork board on the wall of each team floor, where there is room, with a paper note for each open task and for the latest done tasks of the team, in the columns of the Tasks view, so a team with much work has a crowded board. A press opens the Tasks view.
- An Organization view with a CEO, projects, teams, team leads, and members. Create a project, a team, and each agent one at a time; a team can start without a lead. Rename and move agents and teams, and edit the name, command, folder, and project of an agent from its Settings tab.
- Another folder for a project, from its detail. The dialog names the agents that start there and says what changes for each of them.
- Archive an agent instead of deleting it. The office keeps its sessions, files, and history, and you can restore it later.
- Agent and team templates with import and export, and creation of a whole team in one step.
- A welcome and a five-step setup on the first start of an empty office: it checks your CLI and its sign-in, creates the CEO, and offers a first project and team and the look of the app. You can skip it, come back to it at the same step, and open it again from the "Setup guide" card in Settings.
- Back up the office to one file, and import that file into an empty office after a preview of everything that the import will create.

#### Working with your agents

- A "Needs you" list for agents that wait for input, ask for permission, ring the bell, fail, exit, or send you a report, with a shortcut to jump to the next one, and a way to answer an agent right from its item.
- An agent can explain a question or a request in Needs you with a Markdown or HTML document, and offer up to four short answers to pick from. Needs you shows the list and the chosen item on one screen, grouped by project, with filters, and shows a document over the whole window when you want to read it. The document is drawn without scripts and without network.
- A question that an agent sends you stays in Needs you when you open the agent, until you answer or dismiss it.
- On Linux, a click on a notification opens the agent and brings the window to the front when your desktop permits it; otherwise the desktop marks the window. When a notification cannot be shown there, Needs you says so with the reason.
- A report with several lines shows its lines in Needs you.
- Directives from you or from a parent agent to a running agent. The office types them only when no question shows on the screen and no text of yours waits at the input line. You can see, withdraw, and edit waiting directives, and they survive a restart.
- What you type while the office sends a text to an agent waits a moment and goes as its own message.
- Reports from agents to you or to their parent, and a task line on each agent row that shows the last task it was given. Each task goes into its own CLI session.
- Rename the current session of an agent in its session list. CEO and team lead agents can rename the sessions of the agents below them, also while those work, unless you chose the name. Claude Code, Codex, OpenCode, and Pi show the new name in their own session lists. Claude Code tells its model when a name comes from you, not when it comes from an agent.
- When you rename the session of a Claude Code agent, Claude Code gets the name as soon as the agent is free, and the line of the session says when a name comes.
- A CEO agent can run the office: it creates and moves agents and teams. CEO and team lead agents ask you in Needs you before they archive, delete, or grant anything, and a CEO also before it changes the folder of a project. One switch turns this off. A team lead agent creates agents only in its own team.
- The action record names the agent that moved an agent or a team, not you.
- A briefing for each agent at the start of its session: its name, role, team, lead, and direct members, for a CEO also the teams of the office, and how to use the office channel. Write a persona for an agent, and read the briefing that it got in its Details tab. A custom command gets no briefing, except `gemini`, which the office knows.
- When a persona, a lead, or a team changes, a running agent gets a short note with only what changed, not its whole briefing again.
- A continued Claude Code session takes a changed briefing without a typed message (Claude Code 2.1.257 or newer).
- A Pi agent gets its briefing without a typed message (Pi 1.10.0 or newer).
- An OpenCode agent gets its briefing without a typed message (OpenCode 2.5.1 or newer).
- A system prompt for each agent, the first text of its briefing, with a default for the team lead and member roles and an office guide for the CEO. Change it for one agent after you turn on Expert mode, change the guide of every CEO in the "CEO guide" card of Settings, and restore the default at any time.
- A language for the talk with your agents: the language of your system, or one of 30 languages that you pick in the "Agent language" card of Settings.
- A task board for you and for CEO and team lead agents. Each card opens in a panel beside the board, or as a full page in a small window, with a formatted body that you write in place, comments in which you can mention agents, its activity, and attached files, and the board works from the keyboard. An agent adds files from the folder that it works in and gets copies there, and git does not list the copies.
- On Linux, a file from another program can be dropped on a task. A hidden file, a file in a hidden folder, and a link to another folder still need Attach.
- When your system does not hand a dropped or pasted file to the app, the description and the comments of a task say so and point to Attach.
- A memory for each team and each project: short notes that agents and you leave for the agents that come later. A team lead and a member write to their own team at once. A change of a note that you wrote, approved, or pinned, each removal, and each write to another memory wait until you approve them. The briefing of an agent lists the titles of the notes that you pin and that it can read, as many as fit.
- The page of a project or a team has a Memory tab, where you read, change, and decide what agents keep there.
- A Memory view shows the memories of all projects and teams in one place, as a network graph or as a list. The graph moves while you drag a dot, and you set how strongly its points push and pull and how long its lines are. One search and the filters work on both. The list has every entry of the graph and works from the keyboard.
- Link one memory entry to another with its title in double brackets, such as `[[The test server uses port 4100]]`. An open entry shows what it links to and what links to it.
- When no entry has every word of a search, an agent gets the entries with the most of them, and the answer says so. An agent that reports its work as done and kept nothing in the memory gets one line that reminds it.
- Search by meaning, off until you switch it on in Settings: an agent also finds an entry that says the same in other words. The app brings no model. It uses a model program that you run yourself, such as Ollama or LM Studio, and sends it the memory entries and the searches of your agents, without the values of your saved secrets. You can cancel a switch on that still waits for that program. When the program does not answer, agents search by words as before.
- Undo what one agent wrote in a memory, and export a memory to a folder. A note that somebody else changed later stays as it is in an undo.
- Set the daily check and a weekly review of a memory, or let an agent review it now. A review uses the plan of that agent, and its changes to that memory wait for you.
- The question before a delete of a project, a team, or an archived agent says how many notes of a memory go with it.
- A read-only browser for the files, changes, and history of an agent, beside its terminal, with a comparison of its branch with the base and live file previews. Select lines of a file or a change, add notes, and send them to the agent in one message.
- Git worktree isolation, so that agents of one repository do not change the same files.
- Open the folder of a project in your code editor, and pick folders with the system folder dialog.

#### Safety

- Hold the whole office or one agent, limits for how fast an agent acts, and an automatic hold for an agent that keeps hitting a limit.
- Encrypted secrets that you can grant to single agents. The office replaces secret values in what it stores: a persona, a system prompt, or the CEO guide keeps `[secret NAME]` in place of the value, and so does a line of the action record that was written before you saved the secret.
- The server accepts only local clients that hold the office token, and it keeps its files readable by your user only. On Linux systems that allow it, agent sessions, and the programs that the office starts for an agent, cannot read the private files of the office directly; the Office token card in Settings shows the state, and also says when an OpenCode service runs outside the agent sessions.
- The office takes back the access of an agent as soon as it is stopped.
- The app never writes the configuration files of the CLIs that it runs.
- On Windows, a link or a mapped drive in a path that an agent chooses does not make the server contact another computer.

#### The app

- Light and dark themes, and 14 color palettes for the window and the app icon.
- Shortcuts that you can change in Settings, and a switcher to find an agent by name.
- View tabs that you reorder by drag or with Ctrl+Shift+Left and Right (Cmd+Shift on macOS) and close with a middle click. Their order stays after a restart.
- A dialog stays in its place when you scroll past the end of a long form.
- On macOS, Cmd+Q asks before unsaved text of a card is lost.
- Screen reader support and keyboard access across the app.
- An About view with an update check. It tells you about a newer release and installs nothing.
- A report button on each error. It shows you the text of a GitHub issue first, and nothing is sent until you choose.
- A "Support the project" link, which opens https://ahmetcetinkaya.me/donate/ in your browser.
- Linux installers (`.deb` and AppImage, for glibc 2.39 or later), a macOS image for Apple silicon, and a Windows installer, with the licenses of the third-party packages in the `THIRD_PARTY_LICENSES` file.
- A nix flake package for NixOS on x86-64, built from source.
- From the AppImage, links, PDF files, and the code editor open in the programs of your system.

### Known limits

- **macOS:** nobody has used the app or its installer by hand. Only the automatic tests of the server run there.
- **Windows:** one hands-on run on a Windows 10 virtual machine, with an earlier build and a stand-in for the agent CLI. The app and the server worked, but the window stayed blank until its graphics acceleration was turned off, and the server was ready about 2 to 3 minutes after the login. No real agent CLI was tried on Windows.
- The installers are not signed, so macOS and Windows warn you when you open them.
- On macOS, on Windows, and on a Linux system that does not allow user namespaces, agent sessions can read the private files of the office. On Ubuntu 23.10 and later, use the `.deb` package: with the AppImage the sessions can read them.
- On Linux, this hiding is no sandbox: an agent session can still reach the private files in other ways, for example through a program that it asks a user service to start (see [Private files and agent sessions](https://github.com/ahmet-cetinkaya/office-harness/blob/main/docs/operations.md#private-files-and-agent-sessions)).
- The backup does not carry the comments, activity, and attachments of the cards, the earlier versions of the notes in a memory, personas, changed system prompts, Expert mode, a changed CEO guide, the agent language, the limits of agents for structure changes and memory writes, the setting of search by meaning, or secrets. After an import, the switches that keep a CEO awake and let agents change the office structure are off, and you turn them on again if you want them. When the memories together need more than 8 MiB, the file holds none of them, and the app says so before you save.
- Search by meaning was tried with Ollama and LM Studio on Linux, not with a model program on a second computer. It helps only the agents: your own search finds by words. It speaks plain `http://`, so others in the network can read the texts when the model program runs on another computer, and the office does not control what the model program does with them (see [Search by meaning](https://github.com/ahmet-cetinkaya/office-harness/blob/main/docs/operations.md#search-by-meaning)).
- On Linux, a file copied in a file manager cannot be pasted into a task. Drop it or use Attach. A copied picture can be pasted into the description or a comment.
- Claude Code asks for your permission before an agent sends its first request to the office. Choose "Yes, and don't ask again" to allow these requests in that project, or add one rule for all projects; the office sets no such rule itself (see [Questions of Claude Code](https://github.com/ahmet-cetinkaya/office-harness/blob/main/docs/supported-clis.md#questions-of-claude-code)).
- At the first start in a new folder, Claude Code asks whether you trust it. Its first answer, "No, exit", is selected and ends the session.
- In Claude Code, closing the menu of `/resume`, `/config`, or `/permissions` can remove a question from Needs you before you answered it.
- A file preview shows no graphic filters, such as blur or drop shadow, and no parts that a page keeps in a shadow root. The source view shows the whole file. A file that was made to overload the window can still freeze it when you open its preview. The server and the agents keep running; close the app and start it again.
- OpenCode can send the prompt of its start to a model of another provider that you have a key for. The office therefore never uses that prompt: it types its texts after the start, and the briefing comes from a file (OpenCode 2.5.1 or newer). A `--prompt` that you put into the command yourself still has this fault. In rare cases a text of the office can also go to another model: when OpenCode stops for some seconds just before it shows the chosen model, or when a task joins the startup prompt of the agent.
- Codex can take your Enter for a line break when it stands still for a moment while you type. Your line then stays at the input line; press Enter once more to send it.
- With Antigravity CLI, and with Gemini CLI in its mode that accepts every action (Ctrl+Y), a numbered list that you send to an agent can hold back the texts of other agents to it. The office may take the list for an open question while it is near the bottom of the screen. Type in that terminal until the list has moved up; a directive that waits longer than 10 minutes is withdrawn. This was seen with Gemini CLI; it was not tried with a signed-in Antigravity CLI.
- In a very narrow terminal, about 24 columns or fewer (a small window with a large text size), the office may not see on the screen that Claude Code or Codex asks you something, and a text of another agent can then get into your answer. Claude Code normally also reports its questions to the office, which holds the texts back. Keep the terminal wider while you answer.
- The database upgrade cannot be undone. Copy the data before you install a newer version (see [Known limits](https://github.com/ahmet-cetinkaya/office-harness/blob/main/docs/operations.md#known-limits)).

### If you used a build from source before

- The first start gives every agent a new briefing. An agent whose briefing is typed or is its first prompt takes one turn for it, and so does every agent that continues its last session from the older build. Sometimes a second turn follows when the window reports the language later.
- Restart the server once after the update. An OpenCode agent uses its own server from its next start.
- A text of the office, such as a directive, now reaches an agent on Gemini CLI. An older build left it unsent at the input line.
- A signed-in Antigravity CLI now starts. An older build ended most of its starts as not signed in.
- Each agent now gets a text of the office without waiting for the texts of other agents.
- The default system prompts and the CEO guide have new parts. An agent with a default text gets them with that briefing.
- If you replaced or deleted a secret in an older build, check your personas, system prompts, and the CEO guide once for the old value.
- The private files, `office.db` among them, are now in the folder `private/` of the data folder.
