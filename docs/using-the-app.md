# Using the app

## First use

1. Start the office-harness app. If the office server is not running, the app shows "The office server is not running". Choose "Start server".
2. The app connects to the server. A new office shows the setup of the next section. If you skip it, open the Organization view, which shows "The office is empty", and choose "Create the first agent".
3. Enter a name, a command, and a working folder. You can also choose a project.
   - **Command.** "Command preset" offers Claude Code, Codex, Antigravity CLI, OpenCode, Pi, and Custom. A new agent starts with Claude Code. With a preset, the program (for example `claude`) is fixed and you type only the arguments and flags after it. Another preset keeps your arguments but takes the model and the thinking level out, because their names belong to one CLI. Custom lets you edit the whole command. The form picks the preset whose program is the first word of the command, else Custom.
   - **Model and thinking level.** Both start at "Program default", so the CLI decides. Open "Model" to pick a name or to type one and choose "Use". See [Model and thinking level](#model-and-thinking-level).
   - **Project.** The project field opens a list with a search box. It keeps the names that contain the text you type, in any letter case. "No project" clears the choice. "Add project…" opens the new project form; the project that you create there becomes the choice.
4. Select the agent and choose "Start agent".
5. The terminal of the agent opens in the Terminal tab of the agent region, on the right of the window. Type into it as in a normal terminal. Every key goes to the CLI, except the app shortcuts (described below), which leave the terminal for the app.
6. To move focus from the terminal back to the rest of the app, press `Alt+0` (`Cmd+0` on macOS).
7. Close the app when you want. The agents keep running and the server keeps recording their output.

## Model and thinking level

Every form that sets the command of an agent or a template has the two fields: New agent, Add lead, Add member, Create CEO, the Settings tab of an agent, the template forms, and the CEO step of the setup. Custom has neither, because the office does not know the options of another program.

- The fields show what the command holds. A pick writes the option into the arguments, "Program default" takes it out, and what you type in the arguments shows in the fields. [Supported CLIs](supported-clis.md#model-and-thinking-level) lists the options.
- For Claude Code, the Model list holds the names that the app knows, with the date of that list, and under "Used in this office" the other names in the commands of your agents and templates. For the other CLIs, the list is what the installed program offers, with its age. "Refresh" asks the program again. When there is no list, the list says why, for example that you are not signed in, and a typed name still works.
- A model that only a project folder sets up is not in the list. Type its name. The line "<name> is not in the list." at the field is a hint, not an error.
- The levels are those of the CLI. Not every model has each level. For Codex, they are the levels of the chosen model, from its list. OpenCode does not list its levels: type one after the model name, as in `provider/model#high`.
- In the Settings tab, a change is used from the next start, also for a continued session. OpenCode uses it only for a new session. While the agent runs, both values show as text.

## The Office view

The Office view shows your agents as a building: the CEO on top, one floor for each team, a desk for each agent. It has one look, the 3D office. There is no setting to change it.

The teams of one project stand next to each other on one softly tinted background, with the name of the project at its top. The projects stand in the order of their names, as in the Organization view. The teams without a project stand below them, without a tint. In a project, and among the teams without a project, the newest team is on top. The Floors list beside the office shows the same projects in the same order.

The floors are numbered from the bottom up, from 1, over all teams. A number names a place, not a team: when a team is added, deleted, or moved, the numbers of the floors above it change. With a project choice or a search, each floor keeps the number that it has in the whole building.

The line under a floor names the floor number, the team, its project if it has one, the number of agents, and the number of its Needs you items. On a narrow floor long names are cut; point at the line to read them in full.

The white board on the back wall of a team floor shows the team and, under it, its project. A narrow window has no room for this board.

The cork board at the right end of the wall shows the tasks of the team, one paper note for each task whose assignee is the lead or a member. The columns are those of the Tasks view: yellow for To do, blue for Doing, red for Blocked, and green for Done. When a column has more notes than fit beside each other, the others are pinned over them, so a team with much work has a crowded board. Of the done tasks only the newest hang there.

Point at the cork board to read the four numbers, and press it to open the Tasks view. If the chosen project has none of the tasks of that team, the Tasks view shows all projects and says so. A screen reader reads the four numbers in the line under the floor.

If the computer cannot draw the 3D office, the Office view shows only an error in place of the building: why the 3D office is missing, a "Try again" button, and a "Report this problem" button. The three reasons are "cannot start", "too slow", and "lost". "Try again" checks again and shows the building when the computer can draw it. You still reach every agent through the Organization view, the Needs you list, and the jump shortcut.

### Report a problem

Every error display of the app has a small report button next to its message (the error of the Office view shows the text "Report this problem" too). Select it to open the Report window. The window shows, as read-only text you can select:

- A sentence that the issue will be public on GitHub.
- The title and the body of the issue, exactly as the browser will receive them.

The issue holds only the fixed name of the error, the reason (for the Office view), and six system lines: the app version, the operating system and its version, the processor architecture, the graphics renderer, the display server (Linux only), and the kinds of agents in use (for example `claude`, `codex`, or `other`, with no count and no name). It holds no agent, project, team, or folder name, no path, no token, no prompt, no terminal output, and no error message text. The name of the computer, the name of your account, and your home folder are replaced by "removed" if they appear. The issue is cut to at most 2,000 characters.

Nothing is sent until you choose. The window has three buttons:

- **Open GitHub issue** opens the new-issue page of the repository in your default browser with that title and body. The window stays open. Nothing is posted until you submit the page on GitHub, where you sign in yourself.
- **Copy** puts the shown text on the clipboard, so you can paste it into the page if the page shows no text.
- **Close** (or Escape) closes the window and returns keyboard focus to where you were.

## Edit an agent

Select an agent and open the "Settings" tab of the agent region. The "Agent definition" form shows the name, the command, the working folder, the project, and the own worktree of the agent.

- **Name.** You can rename an agent in any status. A running session keeps running; every view shows the new name at once, in every open window. The name must be unique when letter case is ignored and at most 64 characters.
- **Command, working folder, and project.** These change only while the agent is not running. While the agent is starting, working, waiting for input, or asleep, they show as values that cannot change, with the reason "Stop the agent to change its command, folder, or project." If you have unsaved values when a lock arrives, they stay beside the field until you discard them. An agent with its own worktree keeps its working folder and project.
- **Save.** "Save definition" sends only the fields that you changed. A save that breaks a rule changes nothing and names each field with the reason. A change that another window saved meanwhile shows "The definition changed in another window." and keeps your draft. The next start uses the new values.
- **Sessions.** A session that started under another program or in another folder cannot be continued: the session list shows "Started with another command or folder; it cannot be continued." A resume or a wake then starts a new session.
- **Session name.** "Rename" on the first line of the session list names the current session. Save an empty field to clear your name; until then no agent can replace it. While the CLI does not show the name, the line says when the CLI gets it, or "name not in the CLI" when it does not. [Supported CLIs](supported-clis.md#session-names) says what each CLI does. A CEO or a team lead agent can name the sessions of the agents below it, and the action record keeps each old name.
- **Action record.** Each kept save adds one "Changed the definition" entry that names the changed fields and never holds a command.

The shapes of the request and the event are in [the definition protocol](../specs/changes/archive/0037-edit-agent-definition/contracts/definition-protocol.md).

## Keep a CEO awake

Select a CEO and open the "Settings" tab of the agent region. The switch "Keep this CEO awake" is there, with its state as text ("Off", or the state of the CEO, for example "awake") and one line that says what it does. No other agent has it. A change applies at once and is saved by the server. If the server cannot save it, the tab shows "The keep-awake switch was not saved." and the switch returns to its saved state.

The Details tab of the CEO and its row in the "Organization" view show the state, for example "awake", "starting again in 30 seconds (short run 1 of 3)", "stopped by you", "waiting: on hold", or "stopped trying after 3 short runs". The text changes without a reload. See [Keep a CEO awake](agent-lifecycle.md#keep-a-ceo-awake) for the rules.

## Persona and briefing

Each time the office starts an agent of a known kind (`claude`, `codex`, `gemini`, `opencode`, `agy`, or `pi`), it gives the agent a short briefing: first its system prompt, then its name, role, team, and project, its lead, for a CEO its teams with their projects and leads, its direct members, how to use the office channel, and, for an agent with a project or a team, how to use the memory with the titles of its pinned entries, and last its persona. A command of another kind gets no briefing.

**How the briefing reaches the agent.** `claude`, `codex`, `opencode`, and `pi` have a setting for added instructions, so the office passes the text there and nothing of it shows in the terminal. `gemini` and `agy` get it as their first prompt. The office types it instead, or passes it as the first prompt, when a program is too old for its setting, when the command of the agent already uses that setting, or when the program refuses it. The Details tab then says why. See [Supported CLIs](supported-clis.md) for the versions.

**When something changes.** A running agent gets a short note in its terminal with only the parts that changed, for example its new lead, and the sentence that this replaces what it was told before. It gets the whole briefing again only when a note would not be shorter, or when the office does not know what the session was told before. An agent that does not run gets the new text at its next start. A changed pin of a memory entry sends no note by itself: a running agent gets it at its next start, or with the next note.

- **Persona.** A persona is text that you write for one agent: who it is, how it works, its tone. Write it in the "Persona" field of the new agent form, or change it in the "Persona" block of the Settings tab, in any status of the agent. The field shows a count, for example "300 of 2,000 characters". A persona has at most 2,000 characters, with line breaks and no other control character. A save that breaks a rule names the rule and keeps the old persona. An empty persona is no persona. "Save persona" does not touch the agent definition form.
- **System prompt.** The system prompt says what the role of the agent is in the office. The office ships one text for a CEO (the [CEO guide](#ceo-guide)), one for a team lead, and one for a member; a temporary agent and an agent without a role get the text for a member. The Settings tab shows the text below the persona, with its source ("Default" or "Custom") and its length. The text is read-only until you turn on "Expert mode" for that agent. A dialog warns that an edited text can make the agent misread its role or the office, and "Turn on Expert mode" confirms it. You can then edit the text and choose "Save". A text has at most 4,000 characters, with line breaks and no other control character, and it cannot be blank. When you turn Expert mode off, your text stays in use. "Restore default" brings the text of the role back after a confirmation, also while Expert mode is off. The office always adds the facts about the agent and the office channel after the system prompt, whatever the text says. A stored secret value in the text shows as `[secret NAME]`; if you save the text then, the placeholder is saved in place of the value.
- **Briefing section.** The Details tab has a "Briefing" section under the waiting list. It shows the way that the briefing reached the agent and the time, then the whole text that holds now, which you can copy with "Copy briefing". When a change was typed into the session, "Last change note" with its time and its text follows, with "Copy change note". For an agent that never ran, it shows the briefing that the agent gets at its next start. When the tree or a persona changes after the agent got its briefing, the section says so and says when the agent gets the new one: with the next briefing update, or at its next start. For a briefing that was shortened, it names the cut parts. For an agent that gets none, it says "This agent gets no briefing" and why.
- **Secrets.** A saved secret value in a persona, a system prompt, or the CEO guide is stored as `[secret NAME]`, and the agent gets that text and not the value. The office also replaces it when you save, replace, or delete a secret later, and it cannot bring the value back into the text. A value in a name shows as `[secret NAME]` in the briefing; the stored name does not change.

The shapes of the requests and the events are in [the briefing requests](../specs/changes/archive/0068-agent-briefing/contracts/desktop-requests.md) and [the system prompt requests](../specs/changes/archive/0079-system-prompt-and-brief/contracts/desktop-requests.md).

## Keyboard shortcuts

Every shortcut can be changed in Settings, under Shortcuts, which lists every shortcut. Choose "Change" on a row and press the new keys, or press `Esc` to cancel. "Reset" gives one shortcut its default keys back, "Turn off" removes its keys, and "Reset all shortcuts" restores every default. A change applies at once and the server keeps it, so it survives a restart of the app. The status bar shows the current keys. On Linux and Windows the `Alt+0` default takes that digit-argument key away from shells such as bash inside agents; you can change it in Settings > Shortcuts.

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

The server stores the changes as the setting `app_shortcuts`: a JSON object from an action to its keys, for example `{"switcher": "Ctrl+Shift+P", "jump": ""}`. An empty text turns the action off; the focus shortcut always keeps keys. The action names are `focus`, `region_next`, `region_previous`, `switcher`, `jump`, and `office_hold`. No shortcut opens an agent by its position: the app ignores a stored `agent_1` to `agent_9` value from an older version and keeps the other changes. A client can change it with the `settings.set` request (see [the client protocol](../specs/changes/archive/0001-office-server-and-terminal/contracts/client-protocol.md)). The older setting `focus_shortcut` is still accepted for older clients. The app uses it as the focus keys only while `app_shortcuts` holds no focus change and `focus_shortcut` is not its old default `Ctrl+Shift+F12`, so a focus shortcut chosen before keeps working.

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

## Set up a new office

A new, empty office shows a welcome and then five steps above the Office view:

1. **Command line.** Pick the CLI that your agents run and choose "Check". "Next" turns on when the CLI is found and signed in, or when the office cannot check the sign-in. If the CLI is not signed in, sign in to it in your own terminal and choose "Check again". The check starts no session.
2. **CEO.** Enter the name and the working folder of the CEO. You can pick a model and a thinking level for the CEO alone. "Start the CEO when setup ends" is on by default.
3. **Project and team.** Both are optional. A team needs a project. It starts without a lead: you, or the CEO, add a lead and members later in the "Organization" view. "Skip this step" creates nothing.
4. **Look.** Pick the theme and the app icon color.
5. **Done.** The step shows what the setup made. "Open the Office view" ends the setup and starts the CEO.

"Skip setup" closes the setup in any step. It keeps what the setup made and starts nothing. If you close the app or lose the connection instead, the setup shows again at the same step with your values, and it creates nothing twice.

The "Setup guide" card in the "Agents" group of the "Settings" view shows the state of the setup. It offers "Start setup", "Continue setup", or "Run setup again". In an office that has a CEO, the setup keeps that CEO and makes no second one.

## CEO guide

The "CEO guide" card is in the "Agents" group of the "Settings" view. The guide is the system prompt of each CEO agent, the first text of its briefing: what the office is, which requests a CEO may send, what it does on its own, what it asks you to confirm, and what only you do. A CEO with a system prompt of its own gets that text in place of the guide. A team lead, a member, and a temporary agent get no guide; each gets the text of its own role. The card shows the source of the text ("Default" or "Custom") and its length, and the text is read-only.

To change the guide, choose "Edit". A dialog says that a wrong edit can make every CEO misread the office. The text becomes editable only after "I understand, edit", and the approval ends when you save or cancel, so the next edit asks again. A custom guide has at most 4,000 characters, with line breaks and no other control character, and it cannot be blank. "Save" is off while the text breaks a rule, and the card names the rule. The office hides a stored secret value in the guide as `[secret NAME]`.

A saved or reset guide reaches each running CEO within seconds and each new CEO at its start. "Reset to default" asks for a confirmation and is off while the guide is the default. When a new version of the app brings a newer default guide, a custom guide stays and the card says "A newer default guide exists", with "Read it" to show the new text. The backup of the office does not carry a custom guide: a restored office has the default guide until you save yours again.

## Agent language

The "Agent language" card is in the "Agents" group of the "Settings" view. It sets the language that your agents use when they talk to you: in their replies, and in their questions and reports for you. Code, commit messages, and documents follow the rules of the project.

"System language" is the default: the window tells the office the language of your system each time it connects. Pick another language from the list and choose "Save" to change it. The card names the language in use. When your system language is not one of the 30 languages of the list, the agents get no language until you pick one.

Each running agent gets a briefing update after a change, which takes one turn of it. A stopped agent gets the language at its next start. If you ask an agent for another language, it uses that one. A program that is not a known CLI gets no briefing, so it gets no language either. An office backup does not hold the language.

## Office token and private files

The "Security" group of the "Settings" view has the Office token card. "Regenerate token…" replaces the office token after a confirmation. One line under the summary of the card says the state of the private files: "Private files: hidden from agent file reads" while every running session is hidden, "Private files: no agent session is running" while no session runs, and "Private files: agents on this machine can read them" with the reason while a running session started not hidden or the move of the private files did not finish. When the app cannot read the state, the line says so and the card shows "Retry". The line covers the private files, not the store key in the OS keyring: a session can still ask the keyring for that key. The page [Private files and agent sessions](operations.md#private-files-and-agent-sessions) tells what the line covers.

## Theme

Open the "Appearance" group of the "Settings" view and pick "Match system" (the default), "Light", or "Dark" in the "Theme" card. The window changes at once. "Match system" follows the dark or light setting of your system, and is dark when the system has none; "Light" and "Dark" ignore the system setting. The choice stays on this computer for your OS user and applies from the first frame at launch. If the app cannot save it, the card says so and the choice applies until you close the app. The title bar of the window keeps the system theme.

## App icon color

Open the "Appearance" group of the "Settings" view and pick one of 14 palettes under "App icon color": Teal and navy (the default), six other color pairs, and seven palettes after popular code editor themes. The window icon, the Dock icon on macOS, the app icon in the navigation and the About view, and the accent color of the window (buttons, switches, selections) change at once. "Reset to default" gives Teal and navy back. Signs that something needs you stay amber in every palette.

The choice stays on this computer for your OS user, applies at launch before the window connects to the office, and is not part of the office backup. The installed app keeps the teal icon in your launcher, file manager, pinned shortcuts, and installer, and some desktops (many Wayland desktops, a pinned Windows taskbar item) show that installed icon for the open window too.

The palette colors the whole window, not only the accent: the background, the sidebar, the selected row, the panels and cards, the main and muted text, the borders, and the focus mark. A palette named after a code editor theme shows the published colors of that theme, in the dark and the light theme; a theme with no published light variant shows the light grays in the hue of its dark background. A palette named for two colors shows the neutral grays in the hue of its icon tile. Where a color misses a contrast that the app needs, only its lightness moves, the least that is enough, so the text stays readable, a selected row stands apart from the surface under it, and the walls of the navigation icon show on the sidebar. Teal and navy keeps the neutral gray look. Signs that something needs you, the success and error colors, the terminal, and the office scene keep their colors in every palette.

## Support the project

If office-harness is useful to you, you can support its development. Select "Support the project" at the bottom of the navigation, or in the "Links" card of the "About" view. Both open https://ahmetcetinkaya.me/donate/ in your browser. The app sends nothing else to that page. When the link does not open, the navigation shows the reason beside it.

## The memory of a team and a project

Each team and each project has a memory: short notes that agents and you leave for the agents that come later. Open the page of a team or a project and choose the "Memory" tab. How agents use it is in [the agent API](agent-api.md#the-memory-for-agents).

- **What waits for you.** A lead and a member write to their own team at once. Every other write of an agent waits: open the entry and choose "Approve", "Edit then approve", or "Reject". A change of an entry that you wrote, approved, or pinned waits too. No agent removes an entry; it can only propose it.
- **What is new.** The tree marks a team or a project whose memory has a new, changed, or waiting entry. The mark of new and changed entries goes when you open the tab.
- **Your own changes.** "Add entry", "Edit", "Archive", and "Restore" work at once. "Delete permanently" cannot be undone. "Confirm" says that an entry is still right.
- **Pin.** The briefing of an agent lists the titles of the pinned entries that it can read, as many as fit. A running agent gets a new pin at its next start.
- **Undo an agent** (under "More"). Pick an agent and a time. The list shows first what the undo does: entries that the agent added are archived, entries that it changed get their earlier text back, and its proposals are rejected. An entry that somebody else changed later stays.
- **Export to a folder** (under "More"). The app writes one Markdown file for each active entry into a new folder. A saved secret stands in it as `[secret]`.
- **Links.** Write the title of another entry in double brackets, such as `[[The test server uses port 4100]]`, and it becomes a link. A link in a team finds the entries of the team and of its project. In the Memory view, an open entry lists them under "Links to" and "Linked from". A title that no entry has stays plain text.

A memory holds at most 200 active entries.

**The Memory view.** Choose "Memory" in the navigation to see the memories of all projects and teams that are not archived in one place. The number in that row says how many proposals wait for you.

- **Graph or list.** The graph has one hub for each project and team, one dot for each entry, and one line for each link. The shape of a dot tells the kind of the entry, a larger dot is pinned, and a dashed one waits for you. The list has the same entries as rows. A small window shows the list first.
- **Find.** One search and the filters work on the graph and the list together. Choose one memory to get all that its Memory tab offers.
- **Move.** Drag a dot, and the others make room. Drag the ground to move the graph, and zoom with the wheel or the buttons. With the keyboard, use the arrow keys, `+`, `-`, and `0` to show all.
- **Graph settings.** "Push" sets how strongly the points push each other away, "Pull" how strongly a line pulls, and "Distance" how long a line is. "Reset" brings the first values back. This window keeps your values.

**Search by meaning.** In Settings, the card "Search by meaning" lets your agents also find an entry that says the same in other words. It is off until you set it up with a model program that you run, such as Ollama or LM Studio. Your own search still finds by words. Read first [what goes where](operations.md#search-by-meaning). Then choose "Set up", say where the model runs, pick a model, and choose "Switch on". The office asks the model program first, which can take up to about half a minute, and the dialog stays open until the answer is there. The card then shows how far the preparing is. "Cancel" in the dialog ends a running switch on and leaves the setting as it was. "Change" opens the dialog again, with "Switch off" in it.

**Checks.** The part "Checks" at the end of the tab helps you to keep the memory right.

- **Daily check.** Once a day the office marks entries that are worth a look: two with nearly the same title, one that no agent read and you did not confirm for 90 days, and one whose source file is gone from the project folder. It uses no agent and changes nothing. The filter "Needs a look" shows them.
- **Review with an agent.** Pick a running or asleep agent that can read the memory. It goes through all entries and proposes changes, and this uses its plan. Until it is done, all its writes to this memory wait for you, also those to its own team. The review ends with the report of the agent, with "End review", when the agent stops, when the background server stops, or after 24 hours.
- **Weekly review.** The same on a day and at a time that you pick. It is a schedule, so it also shows in the Schedules view. There you can change its agent, day, and time, but not its text. It is off while its team is archived.

## Needs you

The "Needs you" view lists the agents that wait for you. The navigation also shows a short list of them. An agent gets one item when it asks for input (it was quiet for the quiet period), asks a question on its screen ("asks permission"), rings the terminal bell, fails, exits, is put on hold by the office after it hit a limit, or sends you a report. Each item shows the agent's name, its project, what the office saw, and how long the agent has waited, as text. A deleted agent and an agent that you stop have no item. An agent that starts working again has none either, unless it sent you a report.

The items are in groups: failed agents first, then agents that wait for input, ring the bell, or were held by the office, then exited agents. Inside a group the longest wait comes first. The number of items shows next to "Needs you" in the navigation, in the status bar, and in the office building. The server keeps the items, so events that happened while the app was closed show when it opens.

Press `Ctrl+Shift+J` (`Cmd+J` on macOS) to open the terminal of the agent at the top of the list, with keyboard focus, from any view of the window, from a focused terminal, or from the Office building view. The item leaves the list, unless it holds a question that the agent sent you. Press the key again for the next agent. When the list is empty the view stays and the app says "No agent needs you". An exited agent that you will not restart can leave the list with its "Dismiss" button, which changes nothing else. Opening an agent by any other route also removes its item, except a request that waits for your Accept or Decline, and a report or a question as the text below says. In the Office view, the "Next waiting" button, or the key `N` on a desk, moves keyboard focus to the desk of the next agent that needs you. It opens nothing and removes no item.

If two shortcuts have the same keys (a stored setting can hold that), the shortcut higher in the table keeps them and the other has none. When the jump loses its keys this way, the Needs you section says which shortcut has them. Change one of them in Settings, under Shortcuts.

A report from an agent shows its kind and text on the item; a long text shows its first three lines and a "Show the whole report" button. The item stays when the agent works again. A report that is no question leaves when you open the agent or dismiss the item; "Open terminal" in the detail of the item and the Terminal tab of the agent leave it there. A question stays until you answer it, send the agent a message in its terminal, or dismiss the item. A newer report of the agent takes its place, and it goes when you stop, archive, or delete the agent. Answer the agent from the item (see below) or in its terminal.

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

A client sends an answer with the `needs_you.answer` request. The shapes are in [the answer contract](../specs/changes/archive/0055-answer-from-needs-you/contracts/interfaces.md).

A client reaches the list with the `needs_you.list` and `needs_you.dismiss` requests and the `needs_you.changed` event. The shapes are in [the needs-you protocol](../specs/changes/archive/0008-needs-you-queue/contracts/needs-you-protocol.md).

## The task line

Each agent row can show one more line under the last output line: the last task the office gave the agent, with its age, for example `Task given 3 min ago: Fix the login form`. The line shows the first line of the text, at most 80 characters, with an ellipsis when it is cut. The age counts whole minutes ("0 min ago" to "59 min ago") and then hours ("2 h ago").

**Where the text comes from.**

- A directive that the office entered into the agent's terminal sets the text, from the time it arrived. A directive that the office refused sets nothing.
- You can set, edit, or clear the text in the agent's Details tab, in the "Task" section: choose "Set task" or "Edit task", type, and choose "Save task"; choose "Clear task" to remove it. The text can have at most 8,192 characters. Empty text clears it. This writes nothing to the terminal.
- A new task (the "Start new task" action) clears the text. Starting an agent, continuing a session, and a restart of the server keep it.
- The office never reads the text from terminal output, prompts, or window titles.

**Safe display.** The row and the details show control characters and terminal escape codes as visible symbols (for example ESC shows as the symbol U+241B) and never apply them. The details show the full text. The scene's desks and the "Needs you" list do not show the task text.

The shapes of the request and the event are in [the task protocol](../specs/changes/archive/0011-task-line/contracts/task-protocol.md).

## Browse an agent's files

To review what an agent did, choose "Files" in the header of the agent region. The view opens as a tab in the middle region, named "<agent name> files". The agent's terminal stays where it is, so you can watch the agent work and read its files at the same time. The tab stays bound to its agent when you select another agent. Choose "Files" again to show the same tab. It has a close control, and it closes when its agent is deleted or archived. The window does not keep it when the app closes.

The view is read-only. It shows the folder the agent works in (its working folder, its own worktree, or its project's folder). When the project gets another folder while the agent runs, the view follows at the next start of the agent. It has three parts:

- **Files:** the folder as a tree, folders first. Open a file to read it with line numbers.
- **Changes:** the files that differ from the last commit, staged and unstaged together, with what kind of change each is. Open one to see its diff. Ignored files are not listed. For an agent with its own worktree, the choice **Against base** shows the files that the agent's branch changed since it left its base, with a header that names the base, the tip, the merge base, and how many commits the branch is ahead and behind. It shows committed work only, never contacts a remote, and says why when the base is gone, no history is shared, or the checkout has no commit. The Changes part opens on **Since last commit** each time. It updates by itself while it shows: it loads the list and the open diff again every 2 seconds, or less often when a load is slow, and it says "Updated" with the time and how often it updates. A hidden part or tab loads nothing.
- **History:** the commits that changed this folder, 50 at a time ("Show more" adds the next 50). Open a commit to see its message and its files, and a file to see its diff against the commit's first parent.

**What it shows and what it does not.**

- Only the agent's folder: a path that leads outside it, also through a link, is refused. The repository's `.git` folder is never listed or opened.
- Files and diffs up to 512 KiB; a larger one shows its size only. Binary files are not shown. A folder lists at most 1,000 entries and the Changes tab at most 1,000 files; the rest is counted.
- Files with names that often hold secrets, such as `.env`, `*.pem`, `*.key`, `id_rsa`, or names containing `secret` or `credential`, show their content or diff only after you choose "Reveal". The reveal lasts until you open another file, switch tabs or the Changes choice, or refresh.
- Everything shows as plain text: no markup is rendered, no image loads, and control characters show as visible symbols.
- The view writes nothing. It changes no file, takes no git lock, and runs no git hook, filter, external diff, text conversion, or signature program that a repository configures. The Files and History parts show the state at the time of the last load; choose "Refresh" to load again.

Agents cannot use this view. The shapes of the requests are in [the file view protocol](../specs/changes/archive/0016-agent-file-browser/contracts/file-view-protocol.md) and, for "Against base", in [the branch comparison requests](../specs/changes/archive/0062-branch-compare/contracts/compare-requests.md).

## Point an agent at lines

You can point an agent at exact lines of a file or a diff. You collect the lines as references in a tray, then send the whole tray to the agent in one message. You copy no paths and no line numbers by hand.

**Select lines.** Open a file in a file tab, or open a diff in the Changes part of the "<agent name> files" tab. Press on a line number and drag, or click one line number and Shift and click another. With the keyboard, move the line cursor with Up and Down, and extend the selection with Shift and Up or Down. A selection in a diff stays inside one hunk. A selected line has a background and a mark in its number column, and a screen reader says "Lines 10 to 20 selected". A file that is too large, binary, empty, or secret-looking (before you reveal it) cannot be selected.

**Add a reference.** Choose "Add reference", or press Ctrl+Shift+R (Cmd+Shift+R on macOS) while a file or a diff has focus. A selection that holds removed and added lines gives two references: one for the old side and one for the new side. On a hunk header, choose "Add hunk" to take the whole hunk. The window says "Reference added, 3 in the tray of <agent name>". The reference goes to the tray of the agent of the tab, not of the agent you have selected. If you bound Ctrl+Shift+R to an app shortcut, that shortcut runs. "Add reference" stays on screen.

**The Source view.** A markdown or html file opens rendered. Choose "Source" to see it as plain text with line numbers, and select lines there. The file opens rendered again the next time you open its tab.

**The tray.** While an agent has references, a row shows above its tabs with the number of references, "Show" and "Hide", and "Send". Show the tray to see each reference: its path, its lines, its side and source when it is not a plain file, and its first line of text. The text of a secret-looking file is never shown. Each reference has a note field of up to 300 characters, and actions to move it up or down (also Alt+Up and Alt+Down) and to remove it. "Remove all" asks first. A tray holds at most 50 references. It lives in the window only: it is gone when you close the window, or when its agent is deleted or archived.

**Send.** You can type a message in the tray first. Choose "Send". The office builds one line: your message, then `References:`, then each reference with its note. It puts the line at the end of the queue of the agent. It types the line and presses Enter only when it is safe to type. This is the same safe delivery as for a directive: nothing is typed while the agent works on a turn or shows a question. A hold does not stop it. An asleep agent wakes first. A message cannot start with `!`, `/`, or `#`, and the whole line must stay under 8,192 characters. The line holds paths, line numbers, and notes. It never holds the text of the lines. A Claude Code agent gets `@path#L10-20`, so its CLI attaches the lines. Another CLI gets `path:10-20`. Old-side lines are marked "old side" with a short commit id, because they are not in the file on disk.

While the message waits, the tray says "Waiting", with its place in the queue and the reason. The references of the message are locked. You can add new ones after them. You can withdraw the message from the waiting list of the agent. Send is not offered while the agent is stopped, exited, or failed, or while a message of the tray waits. The tray says why.

When the message ends, the tray shows what happened:

- **Sent.** The office typed the line and pressed Enter. Exactly those references leave the tray, and the window says "References sent to <agent name>".
- **Typed, not sent.** The text is in the input line of the terminal and Enter did not follow. The references stay in the tray. Look at the terminal: the text is still there.
- **Withdrawn or refused.** You withdrew the message, the agent stopped, or the queue was full (20 entries). The references stay, in the same order, with the reason.
- **Outcome not known.** The window missed the answer. The references stay, and you can edit or remove them. Look at the terminal to see if the line arrived.

**Changed since taken.** An agent may rewrite a file after you took a reference. The tray checks each reference every 5 seconds while it shows, and when you choose Send. A reference shows "changed since taken" when its file is gone or shorter, or when its lines hold other text. An old-side reference also shows it when its commit is no longer the last commit or the merge base. The mark is text, not only color. When a reference is marked, Send asks "1 reference changed since you took it. Send anyway?". Nothing is sent until you confirm. A marked reference is sent with its path and lines as you took them.

Agents cannot read a tray or send references. The shapes of the request and the event are in [the references contract](../specs/changes/archive/0091-workspace-references/contracts/references-request.md).

## The task board

Open the "Tasks" view for the board of the office. It has four columns in a fixed order: To do, Doing, Blocked, and Done. A card has a title (at most 200 characters), a body (at most 8,192 characters), a status, and an optional project and assignee. The office keeps at most 200 cards.

- Choose "New card" at the top, or "Add a card" in a column, to add a card. Click a card to open it. Move a card by pointer drop, or with the keyboard to the previous column, the next column, or any column from the card's action list. Delete asks first, and names the comments and attached files that go with the card.
- The project choice at the top filters the board and the other views that have it. A card with no project shows under "All projects".
- Every card shows who changed it last, as text: you, an agent, or the office. A change shows in every open window within 2 seconds. A change that is based on an older version of a card is refused, and your typed text stays.
- Deleting a project or an agent clears that link on its cards. The cards stay.

**The panel of a card.** A card opens in a panel at the right of the board, in the place of the agent region, and the board stays in use. In a window that is less than 900 pixels wide it opens as a full page. From the top it shows the title, the status, the assignee, the project, and the times, then the comments, the description, the attachments, and the activity. You change each of them in its place.

**The description.** Click it and write. It is saved when you go to another place in the window, with "Save", or with `Ctrl+Enter` (`Cmd+Enter` on macOS); "Undo changes" brings the kept text back. The top of the panel says whether your text is saved. The text is markdown: use the toolbar, its keys, or the list of blocks that opens when you type `/` at the start of a line. HTML shows as text, a picture in the text shows as its address, and a link opens in your browser. When someone else changed the card in the meantime, you choose which text stays. When you leave the card or close the app with text that is not saved, the app asks first.

**Comments.** A comment has at most 4,000 characters, and a card at most 500 comments. Type `@` to name an agent. A mention sends nothing to the agent. You can edit and delete your own comments and delete a comment of an agent.

**Attachments.** Add files with "Attach", by a drop, or by a paste. On Linux, a drop refuses a hidden file, a file in a hidden folder of your home folder, and a link to a file in another folder; use "Attach" for these. The program where the drag starts names the file, so drop only from programs that you trust. The board takes images (PNG, JPEG, GIF, WebP), PDF, zip, and text files (`.txt`, `.md`, `.log`, `.csv`, `.json`, `.yaml`, `.yml`, `.toml`, `.diff`, `.patch`). A file has at most 10 MB, a card at most 20 files, and the office at most 1 GB. Images and text show in the app; a PDF opens with the system program; "Save a copy" saves a PDF or a zip file. The office does not scan a file for secrets, and each CEO and team lead agent can read every attachment.

**Activity.** The list shows what changed on the card, who did it, and when, newest first. "Show more" shows the older entries.

**Keys.** On a card, the arrow keys, `Home`, and `End` move between cards, `Enter` opens the card, `F2` edits it, `Delete` deletes it, and `Alt+Left` and `Alt+Right` move it to the next column. In the panel of a card, `Alt+Page Up` and `Alt+Page Down` show the previous and the next card of the column, and `Escape` closes the panel.

**What agents do.** A CEO or team lead agent works on the whole board. The agent that a card is assigned to can read that card, comment on it, and add and get attachments, whatever its role. An agent adds a file from the folder that it works in, which can be the folder of its project, and gets each copy in the folder `.office-attachments` there. When the office makes that folder, git does not list the copies. See [the agent API](agent-api.md).
