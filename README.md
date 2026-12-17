# office-harness

office-harness is a self-hosted control room for AI agent CLIs. A background server, `office-harnessd`, runs your agents in pseudo-terminals and keeps them running while the desktop app is closed. The desktop app shows every agent with its status and attaches to the live terminal of any agent. The server runs only on your machine, accepts only local clients that have the office token, and sends no office data to any outside service. The only outside request of the app is the update check of the About view, which asks the GitHub releases API for the latest version while that view is open. It never writes the configuration files of the CLIs that it runs.

For the product goals, see [docs/PRD.md](docs/PRD.md). For the design, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). For the behavior, see the living specs in [specs/](specs/), one folder for each capability. The first two changes are [the server and terminal spec](specs/changes/archive/0001-office-server-and-terminal/SPEC.md) and [the agent hierarchy spec](specs/changes/archive/0002-agent-hierarchy/SPEC.md). For the evidence of the MVP, see [docs/mvp-readiness.md](docs/mvp-readiness.md).

## Install

For a step-by-step guide on Linux, including NixOS, see [Getting started on Linux](docs/getting-started-linux.md).

The manual `release` workflow in `.github/workflows/release.yml` builds the installers on Linux, macOS, and Windows. It keeps them as workflow artifacts and publishes nothing.

1. Open the Actions tab of the repository on GitHub and run the `release` workflow.
2. When the run ends, download the artifact for your OS.

| OS      | Artifact                    | Installer                        |
| ------- | --------------------------- | -------------------------------- |
| Linux   | `installers-ubuntu-latest`  | `.deb` package, `.AppImage` file |
| macOS   | `installers-macos-latest`   | `.dmg` image                     |
| Windows | `installers-windows-latest` | `.exe` installer (NSIS)          |

The installers are not signed. Your OS can warn you when you open them. Use an installer only if you built it yourself or got it from a source that you trust.

- **Linux, deb:** run `sudo apt install ./<file>.deb`.
- **Linux, AppImage:** run `chmod +x <file>.AppImage`, then start the file.
- **macOS:** open the `.dmg` and move the app to the Applications folder. macOS can refuse to open an app that is not signed. If it does, open System Settings, go to Privacy & Security, and choose the option to open the app anyway.
- **Windows:** start the `.exe`. Windows SmartScreen can show a "Windows protected your PC" notice for an unsigned installer. Choose "More info", then "Run anyway".

The exact wording of these OS notices depends on the OS version. The macOS and Windows installers have not been tested by hand yet (see [Known limits](#known-limits)).

### Build the Linux installers yourself

You need the tools of the [Development](#development) section. In the repository root, run `bun install --frozen-lockfile`. Then run `bun run tauri build` in `src/apps/desktop`. The installers appear in `target/release/bundle/deb/` and `target/release/bundle/appimage/`. The build also makes `.dmg` and `.exe` targets only on macOS and Windows. Install the `.deb` as shown above, or start the AppImage. The app starts `office-harnessd` for you, and it needs no other setup.

To update, install the new package over the old one. Copy `office.db` first, because the database upgrade cannot go back (see [Known limits](#known-limits)). To remove the app, run `sudo apt remove office-harness`. The data folder stays (see [Data folder](#data-folder)).

## First use

1. Start the office-harness app. If the office server is not running, the app shows "The office server is not running". Choose "Start server".
2. The app connects to the server. A new office shows "The office is empty". Choose "Create the first agent".
3. Enter a name, a command, and a working folder. You can also choose a project.
   - **Command.** "Command preset" offers Claude Code, Codex, Antigravity CLI, OpenCode, Pi, and Custom. A new agent starts with Claude Code. With a preset, the program (for example `claude`) is fixed and you type only the arguments and flags after it; another preset keeps your arguments. Custom lets you edit the whole command. The form picks the preset whose program is the first word of the command, else Custom.
   - **Project.** The project field opens a list with a search box. It keeps the names that contain the text you type, in any letter case. "No project" clears the choice. "Add project…" opens the new project form; the project that you create there becomes the choice.
4. Select the agent and choose "Start agent".
5. The terminal of the agent opens in the Terminal tab of the agent region, on the right of the window. Type into it as in a normal terminal. Every key goes to the CLI, except the app shortcuts (described below), which leave the terminal for the app.
6. To move focus from the terminal back to the rest of the app, press `Alt+0` (`Cmd+0` on macOS).
7. Close the app when you want. The agents keep running and the server keeps recording their output.

## Edit an agent

Select an agent and open the "Settings" tab of the agent region. The "Agent definition" form shows the name, the command, the working folder, the project, and the own worktree of the agent.

- **Name.** You can rename an agent in any status. A running session keeps running; every view shows the new name at once, in every open window. The name must be unique when letter case is ignored and at most 64 characters.
- **Command, working folder, and project.** These change only while the agent is not running. While the agent is starting, working, waiting for input, or asleep, they show as values that cannot change, with the reason "Stop the agent to change its command, folder, or project." If you have unsaved values when a lock arrives, they stay beside the field until you discard them. An agent with its own worktree keeps its working folder and project.
- **Save.** "Save definition" sends only the fields that you changed. A save that breaks a rule changes nothing and names each field with the reason. A change that another window saved meanwhile shows "The definition changed in another window." and keeps your draft. The next start uses the new values.
- **Sessions.** A session that started under another program or in another folder cannot be continued: the session list shows "Started with another command or folder; it cannot be continued." A resume or a wake then starts a new session.
- **Action record.** Each kept save adds one "Changed the definition" entry that names the changed fields and never holds a command.

The shapes of the request and the event are in [the definition protocol](specs/changes/archive/0037-edit-agent-definition/contracts/definition-protocol.md).

## Keyboard shortcuts

Every shortcut can be changed in Settings, under Shortcuts. Open "Show all shortcuts", which also says how many shortcuts you changed, choose "Change" on a row and press the new keys, or press `Esc` to cancel. "Reset" gives one shortcut its default keys back, "Turn off" removes its keys, and "Reset all shortcuts" restores every default. A change applies at once and the server keeps it, so it survives a restart of the app. The status bar shows the current keys. On Linux and Windows the `Alt+0` default takes that digit-argument key away from shells such as bash inside agents; you can change it in Settings > Shortcuts.

| Action                               | Linux and Windows | macOS             |
| ------------------------------------ | ----------------- | ----------------- |
| Leave the terminal (focus the app)   | `Alt+0`           | `Cmd+0`           |
| Next region / previous region        | `F6` / `Shift+F6` | `F6` / `Shift+F6` |
| Switch agent (find an agent by name) | `Ctrl+Shift+K`    | `Cmd+K`           |
| Next that needs you (see below)      | `Ctrl+Shift+J`    | `Cmd+J`           |
| Hold the office                      | `Ctrl+Shift+H`    | `Cmd+Shift+H`     |

Every shortcut except the region keys also works while a terminal has focus, and the CLI does not get its keys. The region keys go to the CLI while a terminal has focus.

The defaults avoid keys that CLIs read, keys that the system takes, and screen reader keys. The app refuses such keys when you change a shortcut, and tells you why:

- a key without `Ctrl`, `Alt`, or `Cmd` that types or edits text (an F-key alone is allowed),
- `Ctrl` with one character, such as `Ctrl+C` or `Ctrl+R`, which a terminal sends to the CLI, and `Ctrl+Shift+C`, `Ctrl+Shift+V` (copy and paste in terminals) and `Ctrl+Shift+U` (Unicode input on Linux),
- `Alt` with a letter, which CLIs read as a word command (on macOS it types a character),
- `Ctrl+Alt` with a character on Linux and Windows, which is how `AltGr` types characters on many keyboards, and `Ctrl+Alt` with an F-key, which switches the console on Linux,
- the `Meta` (Windows or Super) key on Linux and Windows, which belongs to the desktop,
- keys that the system takes first, such as `Alt+Tab`, `Alt+F4`, `Cmd+Q`, `Cmd+H`, `Cmd+Space`, and `Cmd+Tab`,
- `Insert` and `Caps Lock`, which screen readers use as their own key.

The app also refuses keys that another shortcut has: free them there first. A digit shortcut follows the key, not the character it types, so `Alt+0` works on AZERTY keyboards too, and the number pad does not press it.

The server stores the changes as the setting `app_shortcuts`: a JSON object from an action to its keys, for example `{"switcher": "Ctrl+Shift+P", "jump": ""}`. An empty text turns the action off; the focus shortcut always keeps keys. The action names are `focus`, `region_next`, `region_previous`, `switcher`, `jump`, and `office_hold`. No shortcut opens an agent by its position: the app ignores a stored `agent_1` to `agent_9` value from an older version and keeps the other changes. A client can change it with the `settings.set` request (see [the client protocol](specs/changes/archive/0001-office-server-and-terminal/contracts/client-protocol.md)). The older setting `focus_shortcut` is still accepted for older clients. The app uses it as the focus keys only while `app_shortcuts` holds no focus change and `focus_shortcut` is not its old default `Ctrl+Shift+F12`, so a focus shortcut chosen before keeps working.

## The terminal

**Text-edit keys.** These keys work in the terminal as in other text fields. Some send the control code that shells and most CLI line editors bind to the same edit; selection, copy, paste, and select all stay in the app, and the CLI does not get them.

| Keys                           | Linux and Windows                                  | macOS                                      | What the CLI gets                                   |
| ------------------------------ | -------------------------------------------------- | ------------------------------------------ | --------------------------------------------------- |
| Word left / right              | `Ctrl+Left` / `Ctrl+Right`                         | `Option+Left` / `Option+Right`             | `CSI 1;5D` / `CSI 1;5C`; on macOS `ESC b` / `ESC f` |
| Delete the word before / after | `Ctrl+Backspace` / `Ctrl+Delete`                   | `Option+Backspace` / `Option+Delete`       | `^W` / `ESC d`                                      |
| Line start / end               | `Home` / `End`                                     | `Home` / `End`, `Cmd+Left` / `Cmd+Right`   | the `Home` / `End` sequence; `^A` / `^E` for `Cmd`  |
| Delete to line start           |                                                    | `Cmd+Backspace`                            | `^U`                                                |
| Select                         | `Shift` with the arrows, `Shift+Home`, `Shift+End` | the same                                   | nothing                                             |
| Select by word                 | `Ctrl+Shift+Left` / `Ctrl+Shift+Right`             | `Option+Shift+Left` / `Option+Shift+Right` | nothing                                             |
| Select to line start / end     | `Shift+Home` / `Shift+End`                         | `Cmd+Shift+Left` / `Cmd+Shift+Right` too   | nothing                                             |
| Copy / paste / select all      | `Ctrl+Shift+C` / `Ctrl+Shift+V` / `Ctrl+Shift+A`   | `Cmd+C` / `Cmd+V` / `Cmd+A`                | the pasted text only                                |

A selection starts at the terminal cursor. While a CLI shows a full-screen view, `Shift` with the arrows goes to the CLI. `Ctrl+C` stays the interrupt key. These keys cannot be an app shortcut. Copy and paste use the system clipboard through the app, so the webview asks no paste question. On Windows, `cmd.exe` and the default PowerShell edit mode can ignore `^W`; there `Ctrl+Backspace` deletes nothing.

**Appearance.** Settings, under Terminal appearance, shows the current values. "Edit appearance…" opens a dialog that sets the font family, the text size (8 to 32 px), the line height (1.0 to 2.0), and the cursor shape (block, underline, or bar) of every terminal. A saved change applies at once to the open terminals of that window; another open window uses it when it opens again. The server stores it as the setting `terminal_appearance`, for example `{"font_size": 14, "cursor_style": "bar"}`; a field that is not there keeps its default.

## Needs you

The "Needs you" view lists the agents that wait for you. The navigation also shows a short list of them. An agent gets one item when it asks for input (it was quiet for the quiet period), rings the terminal bell, fails, exits, is put on hold by the office after it hit a limit, or sends you a report. Each item shows the agent's name, its project, what the office saw, and how long the agent has waited, as text. A deleted agent, an agent that starts working again, and an agent that you stop have no item.

The items are in groups: failed agents first, then agents that wait for input, ring the bell, or were held by the office, then exited agents. Inside a group the longest wait comes first. The number of items shows next to "Needs you" in the navigation, in the status bar, and in the office building. The server keeps the items, so events that happened while the app was closed show when it opens.

Press `Ctrl+Shift+J` (`Cmd+J` on macOS) to open the terminal of the agent at the top of the list, with keyboard focus, from any view of the window, from a focused terminal, or from the Office building view. The item leaves the list. Press the key again for the next agent. When the list is empty the view stays and the app says "No agent needs you". An exited agent that you will not restart can leave the list with its "Dismiss" button, which changes nothing else. Opening an agent's terminal by any route also removes its item. In the Office view, the "Next waiting" button, or the key `N` on a desk, moves keyboard focus to the desk of the next agent that needs you. It opens nothing and removes no item.

If two shortcuts have the same keys (a stored setting can hold that), the shortcut higher in the table keeps them and the other has none. When the jump loses its keys this way, the Needs you section says which shortcut has them. Change one of them in Settings, under Shortcuts.

A report from an agent shows its kind and text on the item; a long text shows its first three lines and a "Show the whole report" button. The item stays when the agent works again, and leaves when you open its terminal or dismiss it. Answer the agent from the item (see below) or in its terminal.

### Answer from an item

An item of an agent that sent a report, or that finished its turn and waits, has an "Answer" button. It opens a one-line field under the item text. Press `Enter` or "Send" to send, and `Escape` to close the field and keep your draft. The text has 1 to 8,192 characters and no line break or other control character. Typing in the field is not input to the agent's terminal, so it does not move the idle time. An item for a permission ask, a bell, a failure, an exit, or a hold has no "Answer" button. Answer those in the terminal.

The office types the answer as your text, under the same rules as a directive: it waits while a question shows on the agent's screen, while you typed in the terminal in the last 30 seconds, and while other text waits at the input line. It starts with a heading line, so the agent knows what the answer is for: `[answer from the person to your <kind> report of <time>: "<first 200 characters of the report>"]`, then your text on the same line. An item with no report gets `[answer from the person]`. A hold and the rate limits do not refuse an answer. An answer to an asleep agent wakes it first.

An answer belongs to the session in which the agent sent the report. If the agent shows another session when you send, the office refuses the answer with "the agent shows another session". If the agent starts another session while the answer waits, the office withdraws the answer and types nothing. A wake that starts a new session is such a case.

The item shows what became of the answer:

- "Answer waits": the answer is in the agent's queue, with its place and the reason it waits. The item stays. A newer report from the agent shows on the item, and the item says which report your answer quotes. You can withdraw or edit the answer in the waiting list of the agent's Details tab.
- Submitted: the item leaves the list, unless the agent sent a newer report after you sent the answer.
- "Answer typed but not sent": the office typed the answer and could not press `Enter`. The text stays at the input line. Open the terminal to send or clear it.
- "Answer not delivered": the answer was withdrawn, was cut off by a stop of the background server (it may have reached the agent), or was lost at a start. The item shows the reason and your text with a "Copy" button, and, when you can still answer, offers the text in the field again. After a loss at a start the office has no text to show.

Every accepted answer and every result has one entry in the agent's action record, with you as the actor.

A client sends an answer with the `needs_you.answer` request. The shapes are in [the answer contract](specs/changes/archive/0055-answer-from-needs-you/contracts/interfaces.md).

A client reaches the list with the `needs_you.list` and `needs_you.dismiss` requests and the `needs_you.changed` event. The shapes are in [the needs-you protocol](specs/changes/archive/0008-needs-you-queue/contracts/needs-you-protocol.md).

## The agent hierarchy

office-harness can organize the agents of an office as a company. The office has one CEO at the top. Under the CEO are teams, and each team has one team lead with its members under the lead. An agent without a role stays outside the hierarchy and keeps the behavior described so far.

The "Organization" view shows the office as one tree: the CEO, each project with its teams, each team with its lead and its members, and the agents without a role in the No team group of their project. Each agent row shows the agent's name, its place, its project, and its status as text. Above the tree, search for an agent by name and filter by status: All, Running, or Needs you. Move in the tree with the arrow keys, open the menu of a row with `Shift+F10`, the Menu key, or a secondary click, and press `F2` to rename. When the tree cannot load, the view says so and offers to try again.

A click or `Enter` on an agent row opens the agent on the right. `Space` or a click on a project or team row shows its detail there: the name, the folder or the lead, the counts, and the actions. `Enter` on a project or team row expands or collapses it.

Create a project, a CEO, a team, or an agent with the buttons above the tree, or from the menu of a row: "New team" in a project's menu fills in the project, and "New member" in a team's menu fills in the team. The role choice offers only the roles that the chosen place allows. From the menu of a row you also rename a project, a team, or an agent, move a member or a team ("Move to"), and change the lead of a team ("Change lead", "Make lead"). The agents keep running through each of these changes, with the same CLI process and session. "Stop" and "Archive" ask for confirmation and show how many agents the action affects. The server applies the same rules: it refuses a second CEO and names the existing one, it refuses a name that another project, team, or agent already has (ignoring case), it refuses a role that a place does not allow, naming the roles that are allowed there, and it refuses a change to a place that another window changed first, with the reason.

Stopping or archiving an agent that has agents under it affects them too. A confirmed archive archives the agent and every agent under it that is not a temp, and ends the temps under it. A stop can stop the agent alone, or the agent together with the agents under it in one action. The server counts the agents again and refuses the archive when they have changed since your confirmation.

**Archive, restore, and delete permanently.** Archive replaces the delete of an agent that is not a temp. The agent and the agents under it stop and leave the tree, the counts, and every other view, but the office keeps their sessions, files, action record, secret grants, holds, and worktrees. A team lead takes its team with it. Archived agents show in the Archived group at the end of the Organization tree. The group starts collapsed with its number as text, a search that matches an archived name opens it, and the Running and Needs you filters hide it. Open an archived agent to read its action record, its sessions, and the last output of its terminal; it takes no input and no Start, Wake, Stop, or Continue. Schedules that target it are switched off. A restore brings the agent back to its last place, stopped, after a question that names what comes back. An agent whose lead or team is gone comes back without a role in the No team group of its project, and the window says why. The server refuses a restore of a CEO while another CEO is active. "Delete permanently" shows only on an archived agent, asks the questions that a delete asked before, and cannot be undone. The names of archived agents and teams stay taken until then.

Deleting a team removes the team only. Its lead and members keep running and show without a role in the No team group of their project. The app refuses to delete a project that agents use, and names them.

A client reaches the hierarchy over the protocol: the `team.create`, `team.delete`, `hierarchy.tree`, and `hierarchy.descendants` requests, and `agent.stop` and `agent.delete` extended with an `include_descendants` field; deleting an agent that has agents under it also carries `descendant_count`, the number that a confirmation showed. The shapes are in [the hierarchy protocol](specs/changes/archive/0002-agent-hierarchy/contracts/hierarchy-protocol.md). The `agent.archive` and `agent.restore` requests carry the agents and the team that the question named, and `agent.list_archived` lists the archived agents; `agent.delete` takes only an archived agent or a temp. Their shapes and events are in [the archive protocol](specs/changes/archive/0044-agent-archive/contracts/archive-protocol.md). The rename, move, and lead change requests (`project.rename`, `team.rename`, `team.move`, `team.change_lead`, `agent.move`) and their events are in [the organization protocol](specs/changes/archive/0040-organization-screen/contracts/organization-protocol.md).

## Templates

A template is a saved definition that you reuse. An agent template holds a name pattern, a CLI command, an optional working folder, the office additions (flags, environment variables, startup prompt), an optional role, and the [own worktree](#git-worktree-isolation) choice, which is off by default. A team template holds one lead entry and one or more member entries. Each member entry has a count, and a team can have at most 50 agents. Templates are copies. Editing or deleting a template changes no agent or team that was made from it, and a team template keeps its own copy of each entry. The server keeps the templates in the office, so they survive a restart. Only you use templates: agents cannot.

Open the "Templates" view to see them. The view says "No template exists yet." when there is none. It has the buttons "New template", "Import templates", and "Export templates". Every part of the flow works from the keyboard.

**Name patterns.** A pattern is the text that the office makes an agent name from. `{team}` becomes the name of the team, and `{n}` becomes the lowest number that makes the name unique. A pattern without `{n}` gets `-<number>` added only when the name is taken. An agent that you save as a template gets the pattern `<agent name>-{n}`. In a team template, the lead entry creates a team lead and each member entry creates members, whatever role the entry holds. A pattern with `{team}` needs a team: used for a direct creation without one, it is refused and names the pattern.

**Save an agent as a template.** Open the agent's Details tab in the agent region and choose "Save as template". The dialog copies the command, working folder, office additions, and role of the agent. Give the template a name and a pattern, then save. The agent does not change. You can also build an agent template from nothing with "New template" in the templates view.

**Own worktree in a template.** The agent editor and each entry of a team template have an "own worktree" checkbox, off by default. A template file without the field imports with the choice off. "Save as template" copies the choice from an agent that has its own worktree, and writes the repository folder (with its subfolder) as the working folder, not the worktree folder. A template never stores the base or a branch name: each creation reads the base from the working folder and takes the next free branch name (`office-harness/<agent name>`, then `-2`, `-3`). Each agent that is made from an entry with the choice on gets its own branch and worktree. If the folder of such an entry is not inside a git repository, the office refuses the whole creation with "own worktree needs a git repository" beside the other reasons and creates nothing. If a late step fails, the office removes every agent, worktree, and branch that the creation made, without asking. The create dialog and the import preview show the choice as "Own worktree: yes" or "no".

**Build a team template.** In the templates view, choose "New template" and pick the team kind. Fill in the lead entry and each member entry with its count. The office refuses a team template that would create more than 50 agents and names the limit.

**Create from a template.** Choose "From template" above the tree of the "Organization" view, then pick a template.

- For an agent template, pick the place (a team, when the template has a role) and an optional project. The office creates one agent and does not start it. When the template has no working folder, the folder of the project is the working folder.
- For a team template, type the team name and pick an optional project. The office creates the team, its lead under the CEO, and each member under the lead in one action. A CEO and two teams of one lead and six members take three create actions.

Creation is all-or-nothing. If the team or any agent cannot be created, the office creates none of them and names each reason, for example a taken name, a role that the place does not allow, or a folder that does not exist. When a working folder is missing and no project gives one, the office says that a working folder is needed. Each created agent is recorded in the action record with you as the actor.

**Export.** Choose "Export templates". The app first says that the file leaves out every environment value, and that flags and startup prompts are written as they are, so you must remove a secret from them first. Then choose "Choose a file and export" and pick the file in the system file dialog. The file is plain text with a format version. Each environment variable keeps its name and has no value. The text of the file is the `text` that the server returns for the `template.export` request, and the app writes exactly that text to the path you picked. If the file cannot be written, the app says that it was not written, and no template changes.

**Import.** Choose "Import templates" and pick a file. The app shows an import preview with every template: its name in the file, the name it will be saved under, its kind, CLI commands, working folders, flags, environment variable names, and startup prompts. Control characters in the text show as visible symbols and are never applied. The preview saves nothing. Choose "Save this template" (or "Save these <n> templates") and the office saves the templates. It creates no agent. Cancel (or press Escape) and the office saves nothing. An imported template never replaces one: a name that exists gets ` (2)`, ` (3)`, and so on. The office refuses the whole file, names the template and the reason, and saves nothing when the format version is unknown, the text cannot be read as a template file, the file is larger than 256 KiB, a team template holds more than 50 agents, or a template breaks a save rule (for example an empty command or a count below 1). Treat a file from another person like a program: the preview shows every command that the office could run later.

**Environment variables without a value.** The values of an imported file are never saved: every imported environment variable is saved with no value. The template and the create dialog show it as `NAME: no value`. The details of an agent list it as `NAME: no value`. In the editor of the additions it is a bare `NAME` line, and a line `NAME=` is an empty value. The office does not pass a variable without a value to the CLI, so the value from your login environment stays in effect. A variable with an empty value is different: the office passes it as empty. Inside the office, templates keep the values that you type, as agents do. Only export and import leave them out.

A template holds only definitions of office-harness. The office never writes the configuration of a CLI because of a template, and an export writes only the file that you pick. The shapes of the requests are in [the template protocol](specs/changes/archive/0009-agent-templates/contracts/template-protocol.md). The behavior is in [the templates spec](specs/changes/archive/0009-agent-templates/SPEC.md), and the QA status is in [the QA report](specs/changes/archive/0009-agent-templates/qa-report.md).

## Holding the office and limiting agents

An agent can create agents, start and stop them, start new tasks, and send directives without you. If one agent loops, it can flood a terminal or churn agents faster than you can read. A hold stops these agent-made actions. The limits slow an agent that acts too fast.

**Hold the office.** Open the "Safety" group of the "Settings" view and choose "Hold office". The group then says "Office on hold" as text and offers "Release office". The shortcut is `Ctrl+Shift+H` (`Cmd+Shift+H` on macOS) while the keyboard focus is anywhere in the window. It also works inside a focused terminal: every key of the shortcut table leaves a terminal and is not sent to the CLI.

**Hold one agent.** Select the agent and choose "Hold agent" in the header of the agent region. The agent and every agent under it are held. The agent's row says "on hold" as text. Choose "Release agent" in the same place to end it. Releasing the office does not release agent holds.

**What a hold refuses.** While the office is on hold, the office refuses every agent-made `directive.send`, `agent.create`, `agent.start`, `agent.stop`, and `agent.new_task`. While one agent is on hold, the office refuses these actions when the held agent or an agent under it asks for them, and when the held agent or an agent under it is the target. The parent and the CEO of a held agent are refused too when they act on it. Each refusal reaches the asking agent as the answer to its request, and the action record keeps it.

**What a hold never refuses.** Your own actions in the app (create, start, stop, delete, new task) work as without a hold. Your typing reaches the terminals. The terminals and the CLIs keep running. To stop a CLI, use the stop action.

**Holds survive restarts.** A hold stays until you release it, also after a server or machine restart. It never ends on a timer.

**Limits.** An agent that acts too fast is refused. The office counts each limit over a rolling 60 seconds:

| Limit                                     | Default |
| ----------------------------------------- | ------- |
| Directives sent by one agent              | 10      |
| Directives sent to one target agent       | 3       |
| Agents created by one agent               | 5       |
| Starts, stops, and new tasks by one agent | 10      |
| Reports sent by one agent                 | 5       |
| Reads of secrets by one agent             | 20      |
| Board changes by one agent                | 20      |
| Schedule changes by one agent             | 10      |

A limit is a whole number from 1 to 1000. The "Limits" section of the "Safety" group in the "Settings" view shows each limit with its default and lets you change it. A client can also change a limit with `settings.set` and the keys `limit_directives_per_agent`, `limit_directives_per_target`, `limit_creates_per_agent`, `limit_lifecycle_per_agent`, `limit_reports_per_agent`, `limit_secret_reads_per_agent`, `limit_board_changes_per_agent`, and `limit_schedule_changes_per_agent`. A new value applies to the next agent-made action. The office does not queue or retry a refused action. Rate counts start again at 0 after a server restart.

**Automatic hold.** When an agent is refused by a limit 3 times within 60 seconds, the office puts that agent on hold and sends you one notification. The notification names the agent and the limit. Refusals that come from a hold do not count. You release an automatic hold the same way as any other hold.

**Office record.** The "Office record" list in the "Safety" group of the "Settings" view, beside the office hold control, shows the entries that have no agent: each office hold and release. A hold or release of one agent shows in that agent's details. The user is the actor of a hold or release that you take. The office is the actor of an automatic hold.

The holds and the limits are a brake against mistakes and loops. They are not a security boundary: an agent CLI runs as your OS user and can act outside the office. The shapes of the requests are in [the hold protocol](specs/changes/archive/0007-hold-and-limits/contracts/hold-protocol.md).

## The task line

Each agent row can show one more line under the last output line: the last task the office gave the agent, with its age, for example `Task given 3 min ago: Fix the login form`. The line shows the first line of the text, at most 80 characters, with an ellipsis when it is cut. The age counts whole minutes ("0 min ago" to "59 min ago") and then hours ("2 h ago").

**Where the text comes from.**

- A directive that the office entered into the agent's terminal sets the text, from the time it arrived. A directive that the office refused sets nothing.
- You can set, edit, or clear the text in the agent's Details tab, in the "Task" section: choose "Set task" or "Edit task", type, and choose "Save task"; choose "Clear task" to remove it. The text can have at most 8,192 characters. Empty text clears it. This writes nothing to the terminal.
- A new task (the "Start new task" action) clears the text. Starting an agent, continuing a session, and a restart of the server keep it.
- The office never reads the text from terminal output, prompts, or window titles.

**Safe display.** The row and the details show control characters and terminal escape codes as visible symbols (for example ESC shows as the symbol U+241B) and never apply them. The details show the full text. The scene's desks and the "Needs you" list do not show the task text.

The shapes of the request and the event are in [the task protocol](specs/changes/archive/0011-task-line/contracts/task-protocol.md).

## Git worktree isolation

Two agents that work in one git repository folder change the same files. To keep them apart, turn on "Git worktree isolation" (the agent works on its own worktree of the project) when you create an agent whose working folder is inside a git repository. The office then creates a new branch and a git worktree of it for that agent, and the agent's CLI starts there. Your own repository folder does not change; the repository only gets the new branch and the worktree record.

**At create.**

- "Git worktree isolation" shows right under the project, only when the folder is inside a git repository, and it is off by default. The folder is the working folder, or the project folder when the working folder is empty. It needs git 2.22 or newer on the login `PATH`.
- When that folder is not inside a git repository, the form shows "Git worktree isolation needs a git repository: the working folder, or the project folder when the working folder is empty." instead of the checkbox.
- The base is the branch checked out in that folder (or its commit, when no branch is checked out). You can pick another local branch.
- The branch is named `office-harness/<agent name>`, in lower case with every other character replaced by `-`. When that name is taken, the office adds `-2`, `-3`, and so on. The form shows the name before you create the agent.
- The worktree is in the `worktrees/` folder of the [data folder](#data-folder), never inside your repository. When you chose a subfolder of the repository, the agent starts in the same subfolder of its worktree.
- Untracked files, such as local environment files, are not copied into the worktree.
- If the branch or the worktree cannot be made, no agent is created and no branch or folder is left.
- The office runs git without hooks and without asking for credentials, and it writes no git configuration. Checkout filters that your repository configures, such as Git LFS, still run during the checkout, as in your own checkout, and can download files. Later reads, such as the change count before a delete, run no filter; a file that only a filter changes, such as a Git LFS file, can then count as changed.
- Only you can turn the choice on for an agent. An agent that another agent creates gets no own worktree, except a temp (an agent for one job), which gets one by default when its folder is in a git repository.

**In the details.** The agent's Details tab shows its branch, its base, and the worktree folder. If the worktree folder is gone or no longer linked to its repository (for example after you moved the repository), the agent does not start and says why.

**At permanent delete.** Deleting an archived agent with an own worktree asks once, for the agent and every descendant that the delete covers, whether to keep or remove the worktrees. Keep is the default.

- **Keep:** the folder and the branch stay, and the office shows where they are. From then on they are yours; the office does not manage them.
- **Remove:** the office stops the agent, counts the changes in the worktree again, and removes it only if nothing changed since the question. A worktree with uncommitted changes (changed, added, deleted, or untracked files) is removed only after a second confirmation that names the number of changed files. Files that git ignores are not counted and are removed with the worktree.
- The branch is deleted only when it has no commits that its base lacks and the base still exists. Otherwise it stays, and the office names it. A branch checked out in another folder also stays.
- A worktree whose repository cannot be read is kept, and the agent is still deleted.

The office never commits, merges, pushes, or rebases. Worktrees share the repository's history, so their branches and commits show in your repository too. To remove a kept worktree yourself, run `git worktree remove <folder>` in the repository and `git branch -D <branch>` if you no longer need the branch.

The shapes of the requests are in [the worktree protocol](specs/changes/archive/0010-agent-worktree/contracts/worktree-protocol.md).

**Installed Node.js packages.** A new worktree has no `node_modules`, because git does not check out the files that it ignores. So that the agent can build and test without an install, the office shares the packages that you installed in your checkout:

- At create, each `node_modules` folder of your checkout, at the top and beside each tracked `package.json`, gets a real `node_modules` folder at the same place in the worktree. That folder holds one link per package entry: every name that does not start with a dot, plus `.bin`, `.pnpm`, `.modules.yaml`, `.package-lock.json`, `.yarn-state.yml`, and `.bun`. Tool caches such as `.vite` and `.cache` are not linked, so each worktree keeps its own.
- A place gets links only when git ignores its `node_modules` folder in your checkout and in the new worktree, and the worktree has nothing there yet. The links never count as changes: `git status` and the delete question do not show them, and the office writes no ignore entry.
- A link that would lead outside your checkout, or to nothing, is not made. A link that cannot be made is skipped. In both cases the agent is still created, and the server log names the place.
- Before the office removes a worktree, it removes its links without following them, so your checkout's packages never change. A kept worktree keeps its links.
- The packages are shared, not copied. An install, update, or removal of packages in the worktree changes your checkout's packages too. Packages that you install later in your checkout can be missing in older worktrees, and workspace packages resolve to your checkout's copy.
- Only Node.js packages are shared. Other languages keep their dependencies in a per-user cache or in a folder that does not work from another place, so the office leaves them alone.
- On Windows the office makes no links, because a link to a folder needs Developer Mode or administrator rights there.
- To turn this off, open "Worktree dependencies" in the "Settings" view and switch it off. A change applies to the next creates; existing worktrees keep their links. The create form says whether the packages are shared.

## Browse an agent's files

To review what an agent did, open the Files tab of the agent region. A read-only view of the folder the agent starts in (its working folder, its own worktree, or its project's folder) opens with three tabs:

- **Files:** the folder as a tree, folders first. Open a file to read it with line numbers.
- **Changes:** the files that differ from the last commit, staged and unstaged together, with what kind of change each is. Open one to see its diff. Ignored files are not listed. For an agent with its own worktree, the choice **Against base** shows the files that the agent's branch changed since it left its base, with a header that names the base, the tip, the merge base, and how many commits the branch is ahead and behind. It shows committed work only, never contacts a remote, and says why when the base is gone, no history is shared, or the checkout has no commit. The Changes tab opens on **Since last commit** each time.
- **History:** the commits that changed this folder, 50 at a time ("Show more" adds the next 50). Open a commit to see its message and its files, and a file to see its diff against the commit's first parent.

**What it shows and what it does not.**

- Only the agent's folder: a path that leads outside it, also through a link, is refused. The repository's `.git` folder is never listed or opened.
- Files and diffs up to 512 KiB; a larger one shows its size only. Binary files are not shown. A folder lists at most 1,000 entries and the Changes tab at most 1,000 files; the rest is counted.
- Files with names that often hold secrets, such as `.env`, `*.pem`, `*.key`, `id_rsa`, or names containing `secret` or `credential`, show their content or diff only after you choose "Reveal". The reveal lasts until you open another file, switch tabs or the Changes choice, or refresh.
- Everything shows as plain text: no markup is rendered, no image loads, and control characters show as visible symbols.
- The view writes nothing. It changes no file, takes no git lock, and runs no git hook, filter, external diff, text conversion, or signature program that a repository configures. It shows the state at the time of the last load; choose "Refresh" to load again.

Agents cannot use this view. The shapes of the requests are in [the file view protocol](specs/changes/archive/0016-agent-file-browser/contracts/file-view-protocol.md) and, for "Against base", in [the branch comparison requests](specs/changes/archive/0062-branch-compare/contracts/compare-requests.md).

## Resume interrupted agents

When the background server stops while agents run (a crash, a logout, a restart of the machine), those agents show `interrupted` at the next start, and none starts by itself. The "Organization" view then offers **Resume interrupted (N)** beside "New agent".

- The dialog lists the interrupted agents in start order: members first, then leads, then the CEO, so a resumed lead finds its members running. Each row says what will happen: continue the session that started at a given time, or start a new session, with the reason (for example, the CLI cannot continue a session, or the session started under another command or folder than the agent has now). Agents on hold are listed unchecked.
- After an unclean stop (for example a SIGKILL of the server, a crash, or a power loss), the agents whose last session was still open are marked. A warning says that their CLI processes from before may still run, and Confirm waits until you tick that you understand that a second copy may start. The session list shows such a session as `lost`. Before this warning, the server ends the leftover processes that it can prove are its own (see below).
- After Confirm, each agent's result shows live: checking, continued, new session (with the reason), on hold (with the reason), or skipped (with the reason). You can close the dialog; the server finishes the checks.
- The office watches each start for 20 seconds. When a continued session ends by itself in that time, the office starts the agent once in a new session. That start is in the agent's action record with the office as actor and the reason, because the CLI's earlier context was not carried over. When that new session also ends within 20 seconds, the office does not start the agent again: it puts the agent on hold with the reason and notifies you once.
- Any end of the CLI within the 20 seconds counts, whatever its exit code. A command that ends quickly by design is started twice and then held; uncheck such agents.

The shapes of the requests are in [the resume protocol](specs/changes/archive/0013-bulk-resume/contracts/resume-protocol.md).

### Leftover processes after an unclean stop

While a session runs, the server stores the identity of its CLI process and of the helper processes that descend from it. After an unclean stop, the server ends those processes before any agent can start again. The panel shows "Ending processes left from the last run" until this is done, and your start requests wait.

- The server ends a process only when its start time, its command line, and the machine run all match what it stored. It asks the process to stop, and ends it by force after the stop grace period. On Windows it ends it by force at once.
- A process that the server cannot prove is its own is left alone. On Windows and on Linux 5.3 and later, the server ends a process through a handle that it checked, so a process that gets the same process id later is never ended. macOS and a Linux kernel before 5.3 have no such handle: there the server checks the process and then ends it by its process id, so a process that exits and whose id is reused in that short time can be ended by mistake.
- Each result is in the action record as `end_leftover`. When a process cannot be ended, you get a `leftover_kept` notification for the agent.
- After the sweep, the resume warning names only the agents for which the server cannot rule out a running process.

The shapes are in [the sweep protocol](specs/changes/archive/0017-orphan-sweep/contracts/sweep-protocol.md).

## Idle sleep

Idle sleep is off by default. When you turn it on, the office puts an agent to sleep after it stays idle for a set time. A sleeping agent uses no memory for its CLI or for the helper servers that the CLI started.

Open the "Idle sleep" section of the "Settings" view. Turn the switch on and set the idle time in minutes, a whole number from 5 to 1440. The field shows 30 when you first turn it on. A change applies at once, and the count starts again from that moment, so no agent that was idle for hours sleeps before the idle time has passed. The background server keeps the setting and applies it while the desktop app is closed.

- An agent is idle when its status is `waiting for input` without a break. The idle time counts from the latest of three moments: the agent changed to `waiting for input`, your last key reached its terminal, and you last turned idle sleep on or changed the idle time.
- An idle agent stays awake when it has an item in Needs you, when a hold covers it, when a directive or a report waits in its queue, when pending office text or unsent text of yours waits at its input line, or when one of its children runs. The office checks these again right before it ends the CLI.
- A sleep ends the CLI as your stop does. The agent shows `asleep`. The terminal view keeps the last output, with the lines that the CLI printed while it ended. The office keeps the session so that a wake can continue it. The action record gets one `sleep` entry with the office as actor and the reason "idle for N minutes". A sleep sends no notification and adds no Needs you item.
- **Warning:** a sleep also ends every program that the CLI started and that still runs, such as a background task or a development server. The office does not detect these programs, and their work is lost.
- An asleep agent stays asleep when the server restarts and when you turn idle sleep off. It is not listed in **Resume interrupted**. Nothing starts it except your action.

To wake an agent, give its terminal view keyboard focus and press Enter, or press **Wake** in the terminal view or in the agent's Details tab. No other key reaches the CLI while the agent is asleep. The office continues the last session. When the CLI cannot continue it, the office starts one new session with the reason. When a continued session ends within 20 seconds, the office starts one new session. When that session also ends within 20 seconds, the office puts the agent on hold with the reason and notifies you once, as it does for a resume. The result shows as text in the details and in the terminal view. A hold does not stop a wake, and the hold stays. The wake is in the action record with you as actor.

A directive or a report to an agent that is asleep, or is going to sleep, is refused. The answer says that the agent is not running because it is asleep. The refusal is in the action records.

The shapes of the requests are in [the sleep protocol](specs/changes/archive/0018-idle-sleep/contracts/sleep-protocol.md).

## Temporary agents

A temporary agent, a "temp", does one job. You, the CEO, or a team lead create it with an objective. The office starts it at once and types the objective into its terminal when the CLI waits for input, with the same checks as a directive. When the temp reports `done`, the office ends it and keeps the results.

To create a temp, check **Temporary agent (one job)** in the create form and write the objective on one line, up to 8,192 characters. When the folder is in a git repository, the temp gets its own branch and worktree by default; you can turn that off. An agent creates a temp with `agent.create` and `"temp": true` plus an `objective` (see [Calling the office from an agent](#calling-the-office-from-an-agent)). An agent that a temp creates is always a temp.

The office ends a temp when:

- it sends a `done` report that the office accepts;
- it produced no output for the idle limit (30 minutes by default) while no hold covers it, none of its children runs, and it has no item in Needs you;
- its CLI exits or fails by itself;
- you or an agent stop it, alone or with an ancestor, or you end it in the **Temps** view;
- you archive or delete one of its ancestors, you delete it, or its parent temp ends.

A new task or a continued session on a temp does not end it. A temp that is `interrupted` after a restart is not ended; resume it, end it, or delete it.

To end a temp, the office ends its child temps first, stops its CLI, and removes the agent. Its worktree and branch stay when the worktree has uncommitted changes or the branch has commits that its base lacks; otherwise the office removes both. Files that git ignores are not uncommitted changes, so they are removed with a removed worktree. A delete that you start still asks whether to keep or remove worktrees. The office never merges or pushes anything.

Open the **Temps** view to see every temp with its creator, parent, objective, status, run time, and quiet time, and every finished temp with its end reason, its `done` report, and the worktree folder and branch that stayed. **End** asks once and then ends the temp. **Dismiss** removes a finished entry only, never a folder or a branch. Finished entries stay across restarts until you dismiss them.

At most 8 temps exist at once by default. A create over the cap is refused with the cap in the reason; the refusal counts toward no rate limit and no automatic hold. Set the **Temp cap** (1 to 100) and the **Temp idle limit** in minutes (5 to 1440) in the **Limits** section of the **Safety** group in the **Settings** view. When the office ends a temp for the idle limit, or because its CLI exited or failed, its running parent gets one line `[temp ended: <name> (<agent id>): <reason>]`; when no parent hears of an idle end, you get one notification.

The shapes of the requests are in [the temp protocol](specs/changes/archive/0020-temporary-agents/contracts/temp-protocol.md).

## Schedules

A schedule sends a text to an agent later or on a repeat, or makes a new temp on a repeat. Open the "Schedules" view to see every schedule with its name, target, repeat in words, switch, next due time, last run result, last missed time, and off reason. Every action works from the keyboard.

- **Make or edit.** Choose "New schedule". Give it a name (at most 100 characters, unique without regard to case), the text (at most 8,192 characters, with the rules of a directive), a target, and a repeat. The target is an "Existing agent", or a "New temp" with its parent (a team lead), CLI command, working folder, and the own worktree choice (on by default). A new temp is made under the parent's team with the text as its objective, and a name made from the schedule's name and a number. A run makes no new temp while the last one it made still runs.
- **Repeat.** Once, every day, on chosen weekdays, or every N hours (1 to 168). Times of day are in the time zone of the machine.
- **Runs.** A run starts within 60 seconds after its due time. The text enters the queue of the target as a directive that the schedule sends. It follows the same checks as any directive, and an asleep target wakes first. A run that the office can start only more than 2 minutes late, or that falls while the server is stopped, is not made: the history and the action record show it as missed, and a once schedule switches off. The history keeps the last 20 results. A hold refuses a run. A run is skipped while the previous run still waits.
- **Actions.** "Run now" makes one run and changes neither the next due time nor the switch. You can switch a schedule off and on, and open its history. A delete asks first. A schedule with an off reason, or a once schedule whose time has passed, switches on only after you edit it.
- **Limits.** The office keeps at most 50 schedules by default. Change the schedule cap (1 to 200) with the setting `schedule_cap`. A failed run notifies you once, until a run of that schedule works again.

The schedule requests are `schedule.list`, `schedule.save`, `schedule.switch`, `schedule.delete`, `schedule.run_now`, and `schedule.history`. The behavior is in [the schedules spec](specs/scheduled-directives/SPEC.md).

## Start at login

The server runs only while you are logged in. Agents end when you log out or shut the machine down. After the next login the server starts again, and the agents that were running show `interrupted`. No agent starts without your action.

The app registers the server for login on its first start and on the first start after an upgrade, so you do not need to do it yourself. After you run `office-harnessd unregister`, the app does not register it again; the button below or `office-harnessd register` turns login start on again. The app also shows a "Server at login" section with the button "Start the server at login".

You can also register it from a terminal. `office-harnessd` has the login subcommands:

```sh
office-harnessd register
office-harnessd unregister
office-harnessd status
```

It has one more subcommand, `agent-call`, which runs inside an agent session (see [Calling the office from an agent](#calling-the-office-from-an-agent)).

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

## Back up and restore the office

Open Settings and find "Office backup" in the Security group. Every step works from the keyboard.

**Export.** Choose "Export office". The app first tells you what the file will hold and its size, and what it leaves out: secrets and their grants, environment values (each variable keeps its name and gets an empty value), the store key and the office token, the files of this machine, sessions and stored output, the action record, Needs you items and notifications, the state of a running office, temps, and the settings of this machine. A secret placeholder in a text keeps its place but loses the name of the secret. CLI commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are, so remove a secret from them first. Choose "Choose file" and pick the file in the system dialog. The file is created so that only you can read it. Keep it private: anyone who can read it can read your commands, prompts, and notes. The row under the buttons then names the file and the number of records of each kind, or the reason it was not saved. The action record keeps one entry with the counts.

**Import.** An import goes only into an empty office, for example on a new machine. Choose "Import office" and pick the file. Nothing is written yet: the app shows every agent with its command, folder, flags, environment variable names, startup prompt, and holds, every project, schedule, and template, the settings that differ from this office (the two switches that let agents act for you come first), and a warning for each folder that is not an absolute path on this computer. Choose "Import this office" to write it all in one step, or Cancel. A file that the office cannot read, or a check that fails, is refused with the record, the field, and the reason, never with a value of the file. An office that is not empty is refused, and the app names what it already holds.

**After an import nothing runs by itself.** Every agent is stopped and starts a new session the first time you start it. Every schedule is off; one whose links all came shows the reason "it came in off with an imported office", and you switch it on without an edit. A schedule whose target, parent, or maker did not come keeps the reason of that link and needs an edit first. The result lists what is left to do: start the agents you need, create the secrets again and grant them, name the placeholders, set the empty environment values, check the schedules, the holds, and the links that did not come. An open window shows the imported office without a restart.

The shapes of the requests are in [the office request contract](specs/changes/archive/0061-office-backup-restore/contracts/office-requests.md), the behavior is in [the office backup spec](specs/changes/archive/0061-office-backup-restore/SPEC.md), and the one-transaction design is in [ADR 0001](docs/adr/0001-office-backup-one-transaction.md).

## Data folder

The server keeps its state in your local application data folder:

| OS      | Folder                                                              |
| ------- | ------------------------------------------------------------------- |
| Linux   | `$XDG_DATA_HOME/office-harness`, or `~/.local/share/office-harness` |
| macOS   | `~/Library/Application Support/dev.office-harness.office-harness`   |
| Windows | `%LOCALAPPDATA%\office-harness\office-harness\data`                 |

The folder holds `office.db` (the office), `token` (the office token), `server.json` (the port of the running server), `server.lock`, `server.log`, `output/` (one capped output file for each session), `secrets.key` (the store key of your secrets, only when no OS keyring keeps it, see [Secrets for agents](#secrets-for-agents)), `secret-office-id` (the name of this office in the keyring), `hooks/` (one settings file for each running `claude` session, see [Status from CLI hooks](#status-from-cli-hooks)), `worktrees/` (the agents' own git worktrees, see [Git worktree isolation](#git-worktree-isolation)), and `bin/` (the login copies). The token file, the stored output, and the key file are readable only by your OS user.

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

## Supported CLIs

| CLI             | Command     | Continue a session |
| --------------- | ----------- | ------------------ |
| Claude Code     | `claude`    | Yes                |
| Codex           | `codex`     | Yes                |
| Gemini CLI      | `gemini`    | Yes                |
| Antigravity CLI | `agy`       | Yes                |
| OpenCode        | `opencode`  | Yes                |
| Pi              | `pi`        | Yes                |
| Other           | any command | No                 |

You can run any other command as an agent. It starts as a generic command and cannot continue a session.

Antigravity CLI (`agy`) follows Gemini CLI. `agy` makes a conversation at the first input that you submit; the office reads its id from the conversation files of `agy` and continues that conversation with `--conversation <id>`. A session that ended before its first input cannot be continued. The sign-in screen of `agy` ends the session as not signed in. An `agy` agent takes its status from its terminal, because `agy` reads its hooks only from its own settings files. It shows the same character as a `gemini` agent. Agents that run `gemini` keep working as before; the form shows them under Custom.

office-harness starts each CLI with your home folder, your login environment, and your CLI configuration. It adds only the flags, environment variables, and startup prompt that you set for that agent. It never creates, changes, or deletes a file in a CLI's configuration. It reads some session files of a CLI to tell its sessions apart.

The startup prompt is pasted into the terminal after the first output of the CLI. office-harness never presses Enter for you. If the CLI shows a question first, for example a trust question, you answer it and press Enter to submit the prompt. A change to the additions of a running agent applies at the next session start.

### Sign-in check

Before a session of `claude` or `codex` starts, the office asks the CLI whether it is signed in, with its own read-only command (`claude auth status --text`, `codex login status`). The command gets the agent's folder, login environment, and additions, never the office's agent credential, and runs for at most 5 seconds. Other requests do not wait for it.

- When the CLI says it is not signed in, the agent shows `failed`, and the reason says so and tells you to sign in to the CLI in your own terminal. On a running agent, a new task or a continue is refused with that reason, and the running session goes on.
- When the command times out, cannot run, or gives an answer the office does not know, the start goes on as before, with a note in the action record.
- No check runs when the agent's command has its own arguments, the additions hold flags, or a sign-in key variable is set (for example `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`), because the status command cannot see what those change.
- For the first 20 seconds of a `claude`, `codex`, `gemini`, or `agy` session, the office reads the bottom of the screen for the CLI's sign-in screen. When it shows and nobody typed into the terminal, the office ends the CLI, the session ends as not signed in, and you get one notification. A startup prompt that holds the sign-in words turns this watch off.

The office shows at most one line of what the CLI printed, at most 200 characters, with control characters made visible. It never shows or keeps the output of a signed-in answer.

### Status from CLI hooks

For an agent whose CLI is `claude`, the office takes the status from the hooks of the CLI, not from a guess on the output. The office starts the session with its own settings file, which holds report-only hooks. It keeps the file in the `hooks/` folder of the data folder, never in the configuration of the CLI, and your own hooks and settings stay in effect. The status shows within about a second when a turn ends, and a request for permission shows as "asks permission". The details of the agent show the status source, `exact`, `estimated`, or `late`. `codex` reports through one option that the office adds to its command line (see [Status hooks for codex](#status-hooks-for-codex)). `pi` reports its status in its own terminal output (see [Pi](#pi)). The other CLIs use the quiet period.

The setting is on by default. To turn it off, open "Status from CLI hooks" in the "Settings" view. A client can use `settings.set` and the key `hook_status` (`on` or `off`). A change applies from the next session start of each agent. When an agent's command or additions already pass a settings option to `claude`, the office adds no file and the session stays estimated.

### Status hooks for codex

An agent whose command runs `codex` gets the same exact status. It needs `codex` 0.166.0 or later, up to the newest version that the office has checked (0.166.0 in this release). A newer version runs as before, estimated, until a later office release has checked it. A version inside that range that the office did not check itself is trusted.

What the office adds to a `codex` start:

- One `-c` option at the end of the command line. It holds seven report-only status hooks, and the trust of exactly those hooks, for that run only. Each hook runs `office-harnessd hook-report <event>`, found through `OFFICE_HARNESS_CLI`.
- Two environment values, `OFFICE_HARNESS_HOOK_SECRET` and `OFFICE_HARNESS_HOOK_URL`, so the report program can send the report to the office. The secret is on no command line.
- No file. The office writes nothing in the folders of `codex`, and reads nothing from them to find the status.

The office never skips hook trust: it passes no `--dangerously-bypass-hook-trust`, and the trust of its own hooks travels in the option. Your own hooks, their trust, and your settings stay as they are. The report program always ends within 2 seconds and has no effect on `codex`, also when the office does not answer.

Before it adds the option, the office checks the version of `codex` and asks `codex` itself to load the option, offline and within 5 seconds. The answer is kept for the life of the server for that program and version.

`codex` starts a session that has a `-c` option without the shared background server. The session shows and works in its terminal as before.

The session stays `estimated`, with the reason in the details, when:

- the hook status setting is off;
- the `codex` version is older than 0.166.0, newer than the checked range, or not known;
- `codex` did not accept the options, or did not answer the check within 5 seconds;
- the command, or the additions, already set `codex` hook options (`-c hooks...`, `--enable hooks`, `--dangerously-bypass-hook-trust`);
- the command runs `codex` without its interactive screen (`exec`, `review`, `--remote`, and similar);
- the command holds `--`, so the office adds no option;
- the command is a batch script that cannot take the option safely;
- your login shell is PowerShell on Linux or macOS;
- the system is Windows. The office does not use the hooks there until the hook shell of `codex` has been checked on a real Windows machine;
- a turn starts and no report arrives within one second (work without a report). The next report makes the session exact again;
- the first start ended early with a non-zero exit code. The office then starts the session once more without the options and says so in the details. This restart is only for a start that ends in its first seconds with no report and no input. A task session that ends this way is not restarted; its directive is withdrawn with the reason.

The setting and the way to turn it off are the same as for `claude` (see above).

Known limits:

- A `codex` that you start from an npm `codex.cmd` shim on Windows follows the Windows rule. When a later release enables the Windows hooks, the office can still refuse the option for a `.cmd` shim as an unsafe batch start, so that agent stays estimated.
- A `codex` tool or a `!` command of yours can read the session secret from the environment. It authorizes only the status reports of its own session.
- `codex` reports no failed turn. After a turn that ends with an error, the session turns `late` after the quiet period.
- Output that the start files of your shell print can reach a hook before its command runs. The office cannot silence it.

### Pi

An agent whose command runs `pi` (the program name, with no folder, extension, or case) is a Pi agent. It needs Pi 1.6.1 or later. At each start the office runs `pi --version` for at most 5 seconds. When Pi is older, gives no version, or does not answer, the agent runs as a general command and the details say why. It keeps the Pi preset and the Pi character.

What the office adds to a Pi start:

- A new session starts with `--session-id <id>`, where the office chooses the id. A continue starts with the same option and the recorded id, never by name and never as "the latest session".
- A new task session also gets `--name <name>` as a start option, so that Pi's own `/resume` list shows the task name. The office never types the name into the terminal.
- One environment value, `PI_PROGRAM_STATUS=1`. Pi then writes its status reports into its terminal output, and the office reads only the state of each report (`working`, `blocked`, `done`, `error`, or `idle`). It drops the message of a report and keeps nothing of it. The status is `exact` from the first report, and a Pi question shows as `asks permission`. The session has no settings file and no secret.

The office never passes `--approve` or any other option that trusts the project, answers a question, or turns off a tool, extension, skill, or context file. Pi asks its own questions (project trust, first-time setup, sign-in, the dialogs of extensions). While one shows, the office types nothing into the terminal: the startup prompt and the directives wait until you answer it. The startup prompt is pasted only after Pi turns bracketed paste on. When Pi does not do that within 30 seconds, the office types nothing, and the session note says so. Then you type the prompt yourself.

The session stays `estimated`, with the reason in the details, when:

- the hook status setting is off;
- the command, the additions, or your login environment set `PI_PROGRAM_STATUS` to a value other than `1` (the office keeps your value);
- the command runs Pi without its terminal interface (`-p`, `--print`, `--mode json`, `--mode rpc`);
- no report arrives (see Windows below).

When the command already chooses its own session (`--session`, `--session-id`, `--fork`, `--continue`, `-c`, `--resume`, `-r`, `--no-session`), or holds `--`, the office adds no session option and cannot continue the session. The details show a "Session note" with the reason. Pi's own `/new`, `/resume`, `/fork`, and `/clone` change the session inside the terminal; the office keeps the id that it chose.

**What the presence check reads.** Before a continue, the office checks that Pi still stores the session. It looks where Pi looks, in Pi's order: `--session-dir`, then `PI_CODING_AGENT_SESSION_DIR`, then the `sessionDir` setting of `.pi/settings.json` in the agent's folder (also when Pi does not trust the project), then the same setting of `settings.json` in Pi's configuration folder, else the default folder `sessions/` in that configuration folder (`~/.pi/agent`, or the folder that `--agent-dir` or `PI_CODING_AGENT_DIR` names). It reads only that setting, the names of the files in the session folder, and the id and the working folder in the first line of each stored session. It never reads the messages of a session, never changes a file, and never reads a Pi file to find the status. Pi reads `--session-dir <folder>` and `--agent-dir <folder>` as two words and does not accept the `--option=<folder>` form, so the office reads only the two-word form.

- When Pi stores no such session, a pick in the session list shows "Cannot continue: " with the reason, and nothing starts. A bulk resume or a wake starts a new session and says so in the details and the action record. A task session shows "cannot be reopened".
- When the office cannot tell within 10 seconds (a file cannot be read), it continues on the recorded id and says in the details that it could not check. A task session shows "cannot be reopened".
- A Pi session gets a file only after its first message, so a session with no input cannot be continued.

**Windows.** Whether the Windows terminal layer passes Pi's status reports through depends on the Windows build, so the office decides at run time. On Windows a Pi run starts with the reports on. When no report arrives within one quiet period after the first output, the run stays `estimated` with the reason "no status report from pi arrived, so the status is estimated (on Windows the terminal layer may not pass them)", and the next start tries again. This README states no Windows test result yet.

## Calling the office from an agent

While an agent's session runs, office-harness gives that session three environment variables. A `claude` session with the status hooks on gets a fourth, `OFFICE_HARNESS_HOOK_SECRET`, which only authorizes its own status reports. A `codex` session with the status hooks on gets that one and a fifth, `OFFICE_HARNESS_HOOK_URL`, the address that the reports go to. They are additions to the session environment only; office-harness writes nothing to the configuration of the CLI.

| Variable                     | Value                                                                                                                                                      |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `OFFICE_HARNESS_AGENT_TOKEN` | The call credential of this session, as `<agent id>:<secret>`. A new session of the same agent gets a new one, and it stops working when the session ends. |
| `OFFICE_HARNESS_CLI`         | The absolute path of the running `office-harnessd` program.                                                                                                |
| `OFFICE_HARNESS_SERVER_FILE` | The path of the `server.json` file in the data folder, from which the helper reads the port.                                                               |

The office token is not in any agent environment. An agent connection proves its own credential, reaches only the local server, and gets no events and no terminals.

An agent asks the office with the helper:

```sh
office-harnessd agent-call <request type> [<json fields>]
```

The helper reads the credential and the server file from the environment, connects to the server, sends one request, and prints the answer as JSON. It exits with code 0 when the answer is a success, code 2 when the command is used wrong or runs outside an agent session, and code 1 when anything else fails, for example when the server refuses the request or cannot be reached.

The office answers `agent.whoami` with the agent's own id:

```sh
office-harnessd agent-call agent.whoami
```

```json
{ "id": 1, "ok": true, "result": { "agent_id": "<agent id>" } }
```

The command works the same in every supported CLI, because it is an ordinary program and the credential lives in the session environment, which the CLI and everything that it starts share. An agent runs it as a shell command in its session, in the way that its CLI runs shell commands. Outside a session the environment has no credential, so the command exits with code 2.

An agent reads the state of the agents below it with `agent.subtree`, which takes no fields:

```sh
office-harnessd agent-call agent.subtree
```

The answer lists each descendant after its parent, with its name, role, status, the time its terminal last showed output, whether it waits in Needs you, whether a hold covers it, and its task line. It never carries terminal output, and it lists no agent outside the caller's own subtree. A hold does not refuse the read, the read counts toward no rate limit, and an answered read is not in the action record. The shapes are in `specs/changes/archive/0014-subtree-status/contracts/subtree-protocol.md`.

An agent reports to its parent with `report.send`, with a kind (`done`, `question`, `blocked`, or `info`) and a text of up to 1,000 characters:

```sh
office-harnessd agent-call report.send '{"kind":"done","text":"tests pass"}'
```

The office types the report into the parent's terminal as one line, `[report from <name> (<agent id>): <kind>] <text>`, with the same checks as a directive: it waits while the parent works, shows a question, or a person types there. The parent answers with `directive.send` to the id in the line. A report from the CEO, from an agent without a parent, or with `"for_person":true` goes to you instead: it joins Needs you and notifies you once. Control characters, line breaks, and bidirectional characters in the text show as visible symbols. One sender has at most one report waiting in its parent's queue (a newer one replaces it), and reports take at most 10 of the queue's 20 places. Holds and the reports limit apply. The shapes are in `specs/changes/archive/0015-upward-reports/contracts/report-protocol.md`.

An agent creates a temp below it with `agent.create` and the fields `"temp": true` and `"objective"`; `"own_worktree": false` turns off its own worktree:

```sh
office-harnessd agent-call agent.create '{"name":"docs","command":"claude","role":{"kind":"member"},"temp":true,"objective":"update the changelog and report done"}'
```

An agent also creates, starts, and stops agents below it, starts new tasks on them, and sends them directives; the protocol contract lists the request shapes. Every other request type is refused, and the refusal names the rule: an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants, send reports to its parent or the person, and read the secrets that you granted to it. A CEO or a team lead agent may also read and change the board (see [The board for agents](#the-board-for-agents)) and the schedules of its own subtree (see [Schedules made by agents](#schedules-made-by-agents)).

A parent agent sends a directive with `directive.send` and the fields `target_agent_id` and `text`. With `task_name`, `task_id`, or both, the directive is a task directive: the target's CLI starts a new session for the task, and the office types the task there. The task name has 1 to 80 printable characters on one line, with no leading or trailing space. The task id has 1 to 32 letters, digits, `.`, `_`, or `-`. With no task id, the office gives the next free `T-<number>`. With the id of an existing task and no task name, the office uses that task's name and reopens that task's session. A new task needs a task name, and the office alone makes a new task with an id of the form `T-<number>`. The answer adds the field `task_id` to the delivery answer:

```sh
office-harnessd agent-call directive.send '{"target_agent_id":"<agent id>","text":"fix the login test","task_name":"fix login"}'
```

```json
{ "delivery": "submitted", "task_id": "T-1" }
```

The office opens the new session only when the checks of a directive hold, and then types the startup prompt of the agent and the task text as one input. A directive with no task fields goes into the session that the CLI shows, as before. Each CLI treats a task directive in its own way:

- `claude` starts the session with the name `<project> <task name> <task id>` in the CLI. The CLI's own session list shows it.
- `opencode` shows the session in its list after the first input, and the office then sets the name in the CLI.
- `codex`, `gemini`, and any other CLI get no name from the office. The name stays in the office, and the session list of the agent shows "name not in the CLI". The new session is still a new session of the CLI. A CLI other than the four above cannot reopen a session, so its task session is listed as "cannot be reopened".

A task session can be reopened with its CLI session id, never with its name. A later task directive with the same task id types into that session. If the CLI can no longer reopen it, the office opens a new session for the task and lists the earlier one as "cannot be reopened". If the run for the task does not start, the office tries once more with a new run. If that fails too, the office withdraws the directive. The action records of the sender and of the target show each of these steps.

A hold or a limit can refuse these requests as well. The answer is `refused`, and its message is one of these, checked after the rules above in this order:

| Message                                        | Meaning                                                                                                                                                                                                                                                                                  |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `the office is on hold`                        | You hold the office.                                                                                                                                                                                                                                                                     |
| `the agent <id> is on hold`                    | The asking agent, the target, or one of their ancestors is on hold.                                                                                                                                                                                                                      |
| `the limit "<name>" allows <n> per 60 seconds` | The agent is over a limit. `<name>` is `directives sent by one agent`, `directives sent to one target agent`, `agents created by one agent`, `starts, stops, and new tasks by one agent`, `reports sent by one agent`, `reads of secrets by one agent`, or `board changes by one agent`. |

The agent decides whether to try again. See [Holding the office and limiting agents](#holding-the-office-and-limiting-agents).

An agent acts only within its own descendants: the agents under it in the tree. When the actions of that list arrive, a request about an agent that is not the asking agent's descendant will be refused and recorded.

## Secrets for agents

Open the **Secrets** section of the **Settings** view to save an API key once and let running agents read it without a restart. You give a secret a name such as `OPENAI_API_KEY` and a value of at least 8 bytes, and grant it to each agent that may read it. A grant belongs to one agent: it passes to no parent, child, or later agent. The value is write-only. The section never shows it again; to change it, save a new value under the same name, and every agent reads the new value at its next read. For each grant the section shows the version the agent read last, so you see which agents are behind after a rotation. Deleting a secret removes it and its grants at once; revoking a grant applies at the agent's next read.

The office keeps every value sealed (an authenticated cipher, a fresh nonce for each save, bound to the secret's name and version). The key that seals them is kept outside `office.db`:

| OS      | Where the key lives                                                                                                                    |
| ------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| macOS   | The Keychain of your login.                                                                                                            |
| Windows | The Credential Manager of your login.                                                                                                  |
| Linux   | The Secret Service of your login session (GNOME Keyring, KWallet), when one answers.                                                   |
| Any     | `secrets.key` in the data folder, readable only by your OS user, when no keyring takes the key (for example a headless Linux machine). |

The choice is made once, when you save the first secret, and the section says which one it is (`Stored with: OS keyring` or `Stored with: key file`). If a keyring is locked or its entry is gone, the section says `Locked` with the reason, reads and saves are refused, and nothing is overwritten; it works again when the keyring returns. **Reset** removes every secret and the key, after a confirmation, for a key that is lost for good.

An agent asks for what it may read with `secret.available` and reads one value with `secret.get`:

```sh
office-harnessd agent-call secret.available
office-harnessd agent-call secret.get '{"name":"OPENAI_API_KEY"}' --value-only | tool --password-stdin
```

`--value-only` prints the value alone, with no line break, and prints nothing to standard output on an error. Hand the value to a tool through standard input or a file descriptor, never as an argument: a command line is stored for the sweep of leftover processes and shown in the CLI's own transcript. Every read, and every refusal, is in the agent's action record with the name and the version, never the value. A hold refuses a read, and the limit `reads of secrets by one agent` (default 20 per 60 seconds) applies.

What the office does with a value besides sealing it: it replaces each exact occurrence of a saved value by `[secret NAME]` in the output it stores and replays, in the stored command lines of processes, in the action record, in notifications and Needs you items, and in the text agents send in directives, reports, task texts, the names and objectives of new agents, and the name and command of an `agent.update`; template exports never hold a secret. It does not change the live terminal you watch, a value that an agent changed (for example base64), or what a CLI keeps in its own transcript. A value that an agent has read is in the agent's hands: revoke the grant and save a new value. The server asks the OS not to write a memory dump of itself (Linux and macOS); Windows has no per-process switch for that. A program that runs as you can read the keyring and the key file, as it can read the office token. The full threat model is in `specs/changes/archive/0026-agent-secrets/SPEC.md`.

## The task board

Open the "Tasks" view for the board of the office. It has four columns in a fixed order: To do, Doing, Blocked, and Done. A card has a title (at most 200 characters), a note (at most 8,192 characters), a status, and an optional project and assignee. The office keeps at most 200 cards.

- Choose "New card" in a column to add a card. Open a card to read or edit it. Move a card by pointer drop, or with the keyboard to the previous column, the next column, or any column from the card's action list. Delete asks first.
- The project choice of the panel also filters the board. A card with no project shows under "All projects".
- Every card shows who changed it last, as text: you, an agent, or the office. A change shows in every open window within 2 seconds. A change that is based on an older version of a card is refused, and your typed text stays in the form.
- Titles and notes show as plain text. Control characters show as visible symbols.
- Deleting a project or an agent clears that link on its cards. The cards stay.

## The board for agents

An agent whose role is CEO or team lead reads and changes the task board with the helper. A member agent, and an agent with no role, cannot: the answer is `refused`, its message says that the board is for CEO and team lead agents, and the action record keeps the refusal.

```sh
office-harnessd agent-call board.list
office-harnessd agent-call board.get '{"card_id":"<card id>"}'
office-harnessd agent-call board.create '{"title":"Fix the login test","note":"","status":"todo","request_key":"<a new key for each card>"}'
office-harnessd agent-call board.update '{"card_id":"<card id>","expected_version":3,"title":"New title","assignee_id":"<agent id>","project_id":null}'
office-harnessd agent-call board.move '{"card_id":"<card id>","status":"doing","expected_version":3}'
office-harnessd agent-call board.delete '{"card_id":"<card id>","expected_version":3}'
```

`board.list` answers every card with its `version`, its project and assignee, and who changed it last, but without the note; `board.get` answers one card with its note. A change names the `version` that the agent read. If anyone changed the card after that, the answer is `conflict` with the card as it is now; if the card was deleted, the answer is `not_found`. `board.update` sends only the fields it changes, and `null` clears the project or the assignee. A new card carries a `request_key`, so a repeated request keeps one card. The assignee and the project must exist in the office.

A hold on the agent or on the office refuses every board request. The limit `board changes by one agent` (default 20 per 60 seconds) counts each change that the office keeps; a read, a refused change, and a change that keeps nothing count none. Each card shows its last changer to you as text: you, the agent by the name it had at the change, or the office when it cleared a link to an agent or a project that was deleted. A delete by an agent is in that agent's action record with the card's title, and every open window says once that the agent deleted the card. An agent change types nothing into any terminal.

## Schedules made by agents

An agent whose role is CEO or team lead reads schedules and makes, edits, switches, and deletes schedules of its own subtree with the helper. A member agent, an agent with no role, `schedule.run_now`, and `schedule.history` stay refused, and the action record keeps the refusal.

```sh
office-harnessd agent-call schedule.list
office-harnessd agent-call schedule.save '{"name":"nightly","text":"run the tests","target_agent_id":"<agent id>","repeat":{"kind":"daily","time":"09:00"},"on":true}'
office-harnessd agent-call schedule.switch '{"schedule_id":"<schedule id>","on":false,"expected_version":2}'
office-harnessd agent-call schedule.delete '{"schedule_id":"<schedule id>","expected_version":2}'
```

The target of such a schedule, or the parent of its new temp, must be the agent or one of its descendants. A change that names an older version than the stored one is refused. An agent switches on only a schedule that an agent made. If an agent changes the target, parent, or text of one of your schedules, the schedule switches off. Before each run the office checks the maker again: when the maker is gone, is no longer a CEO or team lead, or the target left its subtree, the office switches the schedule off, says why, and notifies you. Each change adds one action record entry and one notification, and no Needs you item.

Turn the "Schedules made by agents" switch of the "Safety" group in the "Settings" view off, or set `agents_manage_schedules` to `off`, to refuse all of this. The office then switches off every schedule that an agent made, and only you switch them on again. Two more settings limit it: `limit_schedule_changes_per_agent` (10 per 60 seconds by default) and `limit_schedules_per_agent` (10 by default, 1 to 50). A hold refuses these requests like any agent-made action.

## Definition changes by agents

An agent whose role is CEO or team lead changes the name, the command, the working folder, or the project of an agent of its own subtree with the helper. The same rules as for you apply: the command, the working folder, and the project change only while the target is not running, and every broken rule is listed with its field.

```sh
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","name":"reviewer"}'
office-harnessd agent-call agent.update '{"agent_id":"<agent id>","command":"claude --model opus"}'
```

The answer holds only the agent id, its name, and the names of the fields that changed, never the command or the folder. A member agent, an agent with no role, an agent that names itself or an agent outside its subtree is refused, and the action record keeps the refusal. An agent may not change the command, the working folder, or the project of an agent that holds a secret grant or has an environment variable in its office additions: the whole request is refused with a reason that does not say which of the two it is, and the agent may still rename it. You are not limited. Each kept change counts as one create toward the limit of creates by one agent, adds one action record entry with the agent as actor, and adds one notification that names the agent, the target, and the changed fields, with no Needs you item. A grant that you add after a change does not undo it.

Turn the "Agents may edit agent definitions" switch of the "Safety" group in the "Settings" view off, or set `agents_edit_definitions` to `off`, to refuse all of this; it is on by default. A hold refuses these requests like any agent-made action.

## Known limits

- A server that the OS starts at login has no `DISPLAY` or `WAYLAND_DISPLAY` variable, so the agents that it runs get none. A CLI can then lose clipboard and browser-open features.
- The installers are not signed (see [Install](#install)).
- The hands-on checks on macOS and Windows are still open. CI runs the Rust tests on all three OSes and the webview tests on Linux, but nobody has used the installers by hand on macOS or Windows yet. The QA status is in [the QA report](specs/changes/archive/0001-office-server-and-terminal/qa-report.md).
- Windows stops an agent with `taskkill /T /F`. It can miss a child process whose parent already ended.
- The quiet period and the output limit apply after a server restart.
- After an unclean stop of the server, a CLI that ignores the terminal hang-up can keep running until the next server start. The `opencode` background service does. The next start ends it (see [Resume interrupted agents](#resume-interrupted-agents)). On macOS and on a Linux kernel before 5.3, no process handle exists, so a process that exits and whose id is reused in the short time before the end could be ended by mistake.
- A Pi extension can show a custom dialog that waits for you and sends no blocked report. The office finds such a dialog only when it shows a choice list or question words, and types nothing into a dialog that it finds. A dialog of another form is not found by any check.
- The update check of the About view only tells you about a newer release and links to its page. The app downloads and installs nothing.
- The database upgrade is forward-only. An older program refuses a database that a newer one upgraded. To go back, use the previous program together with a copy of `office.db` that you made before the upgrade (see [Data folder](#data-folder)). The program does not make that copy for you, so copy the file before you install a new version. Restore the copy and the previous program as one step.

## Development

You need Rust 1.100.0 (the repository pins it in `rust-toolchain.toml`), Bun 1.4.4, and Node 24. On Linux you also need the Tauri system packages. The list is in the `Install Linux system packages for Tauri` step of `.github/workflows/ci.yml`.

With nix flakes enabled, run `nix develop` in the repository root. The shell has the Rust toolchain from `rust-toolchain.toml` (with rustfmt and clippy), Bun, Node 24, and on Linux the Tauri system packages. On macOS it has the toolchain, Bun, and Node only. With [direnv](https://direnv.net), run `direnv allow` once: the repository has an `.envrc` that loads the same shell whenever you enter the folder. The shell sets no `RUSTFLAGS`, and you do not need to. The lines below are for people without flakes.

On a machine without rustup, run the Rust lint gates with scripts/lint-rust.sh through the pinned toolchain, so that a wrong rustc cannot hide lints from CI:

```sh
nix-shell -p rustup --run "rustup run 1.100.0 scripts/lint-rust.sh -p <crate>"
```

The `justfile` in the repository root runs every project command. Install [just](https://github.com/casey/just) with `cargo install just`, `brew install just`, `winget install Casey.Just`, or `scoop install just`. On NixOS, or anywhere with flakes, `nix develop` gives a shell that already has it, and `nix develop -c just check` runs a recipe without opening one. It needs just 1.56 or later. Run `just` to list the recipes:

| Command            | What it runs                                                                                                                         |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------ |
| `just setup`       | `bun install --frozen-lockfile`                                                                                                      |
| `just sidecar`     | builds the server program that the desktop app needs                                                                                 |
| `just dev`         | builds the sidecar, then `bun run tauri dev`                                                                                         |
| `just build`       | `bun run tauri build --no-bundle`                                                                                                    |
| `just test`        | the Rust tests and the webview unit tests (`just test-rust`, `just test-web`)                                                        |
| `just e2e-install` | installs Chromium and its system packages for Playwright (it calls `sudo`, so it does not work on NixOS)                             |
| `just e2e`         | Playwright                                                                                                                           |
| `just lint`        | the Rust format and clippy checks, the boundary check, and the webview checks (`just lint-rust`, `just boundaries`, `just lint-web`) |
| `just fmt`         | `cargo fmt --all` and Prettier on the webview (`just fmt-web`)                                                                       |
| `just check`       | every step of the Linux CI job, in its order                                                                                         |
| `just clean`       | removes the build output                                                                                                             |

Tauri needs the server program for the desktop app to exist, so the recipes that build or lint Rust build it first (`just sidecar`).

`bunfig.toml` in the repository root sets a minimum release age of 14 days. `bun install` and `bun add` then pick only package versions that are at least 14 days old, also when you run them in `src/apps/desktop`. Versions that are already in `bun.lock` are not checked again. To take a newer version early, add its exact version to `minimumReleaseAgeExcludes` in that file, and say why in the pull request.

CI runs the Rust tests on Linux, macOS, and Windows, and the other steps on Linux. The `justfile` sets PowerShell as the Windows shell. Every recipe is written to run there, but CI does not run `just` on Windows. The boundary check runs through `bash`, which Git for Windows provides. The commands are the same ones that `.github/workflows/ci.yml` runs.

To try the desktop app by hand without touching your own office, build it with `bunx tauri build --debug --no-bundle` in `src/apps/desktop`, then run `scripts/scratch-desktop.sh <app binary> <office-harnessd binary>`. The script refuses your own data folder, runs the app in a scratch home, stops the scratch server at the end, and fails when your login items changed.

`bun run tauri build` builds the installers for your OS. They appear under `target/release/bundle/`.

## License

office-harness is free software under the GNU Affero General Public License, version 3 or later (`AGPL-3.0-or-later`). See [LICENSE](LICENSE).
