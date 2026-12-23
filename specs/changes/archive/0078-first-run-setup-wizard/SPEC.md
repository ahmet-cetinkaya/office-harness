---
status: shipped
shape: full
capability: settings-and-about
plan: specs/changes/archive/0078-first-run-setup-wizard/PLAN.md
supersedes:
approved_by: ahmet-cetinkaya (on the owner's behalf, after the independent plan review; the owner may overturn it)
approved_at: 2026-12-20
---

# 0078: First-run welcome and setup wizard

## Intent

On the first start the person sees an empty Office view with a few buttons and has to know the order of the steps: pick an agent CLI, make sure it is signed in, create the first CEO agent, add a project and a team, and only then start work. A CLI that is not signed in shows up as a failed start after the person has already created agents. This change shows a welcome and a step-by-step setup on the first start of an empty office, checks the CLI before the first CEO exists, creates the first CEO (which gets the CEO guide of 0073 in its briefing), offers a first project and team and the app icon color, and then lands in the Office view. The person can skip it, leave and come back to it, will not see it again once it is done, and can open it again from Settings.

## Context

- The Office view is the default middle view and shows on the first start (0005/FR-001, 0051/PB-5). An empty office shows the CEO floor with its note and no New agent button on it (0075/FR-007); New agent, From template, and Create CEO are actions of its floor menu (0075/FR-003), and the Organization view shows its own empty state with New agent, New project, and Create CEO (0040/FR-004). The setup wizard shows above the Office view and leaves those actions as they are.
- The agent form offers the command presets Claude Code (`claude`), Codex (`codex`), Antigravity CLI (`agy`), OpenCode (`opencode`), Pi (`pi`), and Custom (0047/FR-001). Before a start the office asks a signed-in check of the CLI where it knows one: `claude auth status --text` for `claude` and `codex login status` for `codex`; no other CLI has one (0019/A1). The check times out after 5 seconds, is skipped for a command with its own arguments, for flags in the office additions, or with a sign-in key variable (0019/FR-003, 0019/FR-010), and quotes at most one line of what the CLI showed (0019/FR-007, 0019/FR-008).
- The app icon color has 14 palettes, Teal and navy by default, kept per OS user and applied without a restart (0071/FR-001, 0071/FR-002, 0071/FR-004). The theme follows the system's dark or light setting, unless the person picks Light or Dark in the Theme card of Settings (0071/PB-4, 0033/FR-007 as modified by 0083); the Theme choice has three values, Match system, Light, and Dark, and the Look step offers it (FR-006).
- A team needs one lead (0002/FR-002), and an agent needs a working folder or a project (0037/FR-004). A project has a name and a folder (0040/FR-003).
- The CEO guide is added to the briefing of every CEO by 0073/FR-001 and shown in Settings by 0073/FR-003; it is the default guide unless the person saved a custom one (0073/FR-004, 0073/FR-005). A CEO may also change the structure of the office on its own while the setting "Agents may change the office structure" is on, which it is by default (0074/FR-006, 0074/A1). This change depends on 0073 (draft, not merged) and through it on 0068 (in progress: its server part is on main, its desktop part is not) and on 0074 (shipped): its ship step waits until 0073 has shipped and re-bases its MODIFIED text of 0049/FR-001 on the living text of the day it ships, because other in-flight changes modify the same requirement.
- 0079 (a system prompt for each agent, a draft spec on main) makes the CEO guide the default system prompt of a CEO with no system prompt of its own and puts it first in the briefing; a new agent starts with the default text of its role and Expert mode off (0079/FR-005, 0079/A1). So the CEO that the wizard makes gets the CEO guide that applies with or without 0079, and a team lead that it makes gets the default text of the team lead role once 0079 ships. This change does not depend on 0079.
- Settings shows five groups (0049/FR-001, as modified by 0071, 0083, and 0073, which adds the CEO guide card to the Agents group). This change adds one card to the Agents group, so it modifies 0049/FR-001 in the MODIFIED block below, on the text that 0073 leaves.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| CEO, project, team, team lead | As defined in 0002 and 0040. |
| Setup wizard | The step-by-step setup of this change, with the steps of FR-002. |
| Welcome | The first step of the wizard. |
| Empty office | An office that has no agent, active or archived. |
| Setup state | The office's record of the wizard: not started, in progress (with the step reached), skipped, or done. |
| CLI check | The check of the CLI that the CLI step runs (FR-003): whether the program is found and, where the office knows how, whether it is signed in. |
| CEO guide that applies | The CEO guide of 0073 that the office adds to a CEO's briefing: the default guide, or the custom guide when the person saved one. |

## User stories

### US1: A new person gets to a working CEO (Priority: P1)

**Why this priority:** It is the whole point of the change: from a first start to a CEO that runs, with a CLI that is known to work.

**Independent test:** The person starts the app against a new, empty office, presses Start setup, picks Claude Code, runs the check and sees "signed in", names the CEO and picks a folder, leaves the optional steps, presses Finish, and lands in the Office view with the CEO running. The CEO's briefing holds the CEO guide of 0073 that applies, the default guide in this test.

1. Given an empty office whose setup state is not started, When the window connects, Then the welcome shows above the Office view.
2. Given the CLI step, When the person runs the check, Then the result shows as text and the person can go on only when it is "signed in" or "cannot be checked".
3. Given the CEO step with a valid name and folder, When the person goes on, Then the CEO exists and its briefing holds the CEO guide that applies.
4. Given the last step, When the person presses Finish, Then the setup state is done and the Office view shows with the new agents.

### US2: The person adds a first project, a team, and a look (Priority: P2)

**Why this priority:** A first project and team make the office useful at once, but they are optional, and the icon color is a taste choice.

**Independent test:** In the optional step the person enters a project name and folder and a team name and lead name, then picks the theme Dark and the icon color Plum. After Finish the Organization view shows the project, the team, and the lead under the CEO, and the app shows Dark and Plum.

1. Given the project and team step, When the person fills project and team, Then the project, the team, and its lead are created and the lead's command is the one of the CLI step.
2. Given the same step, When the person skips it, Then nothing is created.
3. Given the look step, When the person picks a palette, Then the icons and accent change at once and the choice is saved as in Settings.
4. Given the look step, When the person picks Light, Dark, or Match system in the Theme choice, Then the theme changes at once and the choice is saved as in the Theme card of Settings.

### US3: The person skips or leaves and comes back (Priority: P2)

**Why this priority:** A person who knows the app, or who is interrupted, must not be forced through it, and must not lose work.

**Independent test:** The person gets through the CLI step, closes the app during the CEO step, and starts it again. The wizard shows at the CEO step with the CLI choice kept. The person presses Skip setup, and the wizard does not show at the next start.

1. Given a wizard in progress, When the window closes or the app restarts, Then the next start shows the same step with the values entered so far.
2. Given any step, When the person presses Skip setup, Then the wizard closes, the Office view shows, what the wizard created stays, and the wizard does not show again by itself.
3. Given a done wizard, When the app starts, Then the wizard does not show.

### US4: The person opens the setup later (Priority: P3)

**Why this priority:** Someone who skipped, or a second person on another office, needs a way back.

**Independent test:** After Skip setup, the person opens Settings, sees "Setup guide: Skipped", presses "Continue setup", and the wizard opens at the first step that is not finished.

1. Given a skipped or in-progress setup, When the person opens Settings, Then the Setup guide card shows the state and "Continue setup".
2. Given a done setup, When the person presses "Run setup again", Then the wizard opens at the welcome and creates nothing until the person goes through the steps.

## Requirements

### ADDED

- **FR-001** (US1, US3): WHEN the window connects to an office whose setup is in progress, or that is empty and whose setup state is not started, THE SYSTEM SHALL show the wizard above the Office view: for a setup not started, the welcome with the one-line purpose of the app and the actions "Start setup" and "Skip setup"; for a setup in progress, the step reached (FR-009); THE SYSTEM SHALL NOT show the wizard by itself while the window is not connected, while the setup state is done or skipped, or while the office has an agent and the setup is not in progress.
- **FR-002** (US1, US2): THE SYSTEM SHALL order the wizard as: Welcome, CLI, CEO, Project and team (optional), Look, Done; SHALL show "Step n of 5" as text from the CLI step on, with Back on every step after the Welcome and Next on every step before Done; and SHALL name each step in a heading.
- **FR-003** (US1): THE SYSTEM SHALL show in the CLI step the command presets of 0047/FR-001 with the arguments box, SHALL run the CLI check when the person presses "Check", and SHALL show one result as text: "Found and signed in"; "Found, not signed in" with the reason of 0019/FR-007, whose last step is to choose "Check again" in place of a start of the agent; "Found, sign-in cannot be checked" with why (no known check for this CLI, the command has its own arguments, a sign-in key variable is set, timed out after 5 seconds, or unclear answer, per 0019); or "Not found" with the program name; the CLI check SHALL use the rules of 0019/FR-003 to 0019/FR-010 (timeout, no input, no terminal, the login environment, the same quoted line and no other output), SHALL start no CLI session, and SHALL write no file in the CLI's own configuration (0001/FR-021); THE SYSTEM SHALL turn Next on only after a result of "Found and signed in" or "Found, sign-in cannot be checked" for the chosen command, and turn it off again when the person changes the preset or the arguments.
- **FR-004** (US1): THE SYSTEM SHALL show in the CEO step a name field (default "CEO"), the working folder with the folder picker of 0041, the command of the CLI step as fixed text, and the choice "Start the CEO when setup ends" on by default; WHEN the person goes on, THE SYSTEM SHALL create the CEO with the same checks, refusal messages, and results as the new agent form (0037/FR-004, 0040/FR-004) and no briefing text of its own (its briefing is built as 0068 and 0073 say, with the CEO guide that applies); SHALL show under the start choice, as text, that the CEO may create and change projects, teams, and agents on its own while the setting "Agents may change the office structure" (0074/FR-006) is on, whether that setting is on or off now, and that the person turns it off in the Safety group of Settings; WHERE the office already has a CEO, THE SYSTEM SHALL show that CEO and offer no second CEO; and WHEN the person ends the setup with "Open the Office view" (FR-007) and the choice is on, THE SYSTEM SHALL start the CEO as any start (0001/FR-004, 0019/FR-001), and, IF that start fails, THE SYSTEM SHALL still end the setup, show the Office view, and show the agent as failed with its reason.
- **FR-005** (US2): THE SYSTEM SHALL offer in the Project and team step an optional project (a name, and a folder with the folder picker) and, only after a project is entered, an optional team (a name, and the name of its lead), SHALL create the project, then the team together with its lead in one change (0002/FR-002), when the person goes on, with the checks of 0040/FR-005 and 0037/FR-004 and with the lead's command from the CLI step, and SHALL create nothing when the person presses "Skip this step".
- **FR-006** (US2): THE SYSTEM SHALL show in the Look step first the Theme choice of 0083/FR-005 (Match system, Light, Dark, with the current one selected) and under it the 14 palettes of 0071/FR-001 in table order with the current one selected, SHALL apply and save a theme pick as 0083/FR-005 does and a palette pick as 0071/FR-002 does, and SHALL say as text that Match system follows the system's dark or light setting.
- **FR-007** (US1): THE SYSTEM SHALL show in the Done step what the wizard made (the CEO, and the project, team, and lead if any), a line that the CEO starts with the CEO guide that applies, which the person can read and change in Settings (0073/FR-003), and the line of FR-004 about the structure setting with its state now, and the action "Open the Office view"; WHEN the person presses it, THE SYSTEM SHALL set the setup state to done, close the wizard, and show the Office view with the new agents.
- **FR-008** (US3): THE SYSTEM SHALL show "Skip setup" in every step; WHEN the person presses it, THE SYSTEM SHALL set the setup state to skipped, close the wizard without asking, keep every project, team, and agent that the wizard made, start none of them (the CEO starts only at "Open the Office view", FR-004), and show the Office view; and THE SYSTEM SHALL NOT show the wizard by itself again.
- **FR-009** (US3): THE SYSTEM SHALL keep the setup state in the office with the step reached and the values entered in the steps, so that WHEN the window closes, the app restarts, or the connection drops before the setup is done or skipped, the next connection to the office shows the wizard at the same step with the same values, never makes the CEO, project, team, or lead twice, and, WHEN another window finishes or skips the wizard, closes it in this window within 2 seconds.
- **FR-010** (US4): THE SYSTEM SHALL show a "Setup guide" card first in the Agents group of Settings with the setup state as text (Not started, In progress at step n, Skipped, Done) and, by state, the action "Start setup", "Continue setup", or "Run setup again"; "Continue setup" SHALL open the wizard at the first step that is not finished, and "Run setup again" SHALL open it at the welcome, with the earlier values of the steps empty and without a second CEO (FR-004), without making anything until the person goes on in a step.

### MODIFIED

- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Setup guide, CEO guide, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, and the colors of the app icon and the window.", with Theme and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083, 0073, 0078)

### PRESERVED

- **PB-1:** The Office view is still the default middle view and still shows on the first start (0005/FR-001, 0051/PB-5); the wizard shows above it and the Office view shows when it closes.
- **PB-2:** The empty-office actions (New agent, New project, Create CEO) and the new agent form keep their behavior, their checks, and their refusal messages (0040/FR-004, 0047, 0037/FR-004).
- **PB-3:** The signed-in check before each start keeps its rules (0019/FR-001 to 0019/FR-011); the CLI check of the wizard starts no session and adds no rule to a start.
- **PB-4:** The icon color choice and the Theme choice keep their storage, their defaults, their fallback, and their rules (0071/FR-002, 0071/FR-004, 0071/FR-005, 0083/FR-005); the Look step only gives another way to pick.
- **PB-5:** No agent starts without an action of the person (0001/FR-004); the CEO starts only with the choice "Start the CEO when setup ends", which the person can turn off.
- **PB-6:** The CEO of the wizard has the same role, place, and rights as a CEO that the person makes elsewhere (0002/FR-001), and its briefing is built as 0068 and 0073 say, with the CEO guide that applies.

## User experience

- **Flow:** The wizard is one large panel above the Office view, with a heading per step, the step count as text, and a footer with Back, Next, and "Skip setup" (the pattern of 0045 for its footer and its focus return). Welcome shows the one-line purpose and "Start setup" and "Skip setup". CLI shows the presets, the arguments box, "Check", and the result under it. CEO shows the name, the folder, the fixed command, the start choice, and the line about the structure setting. Project and team shows two small groups and "Skip this step". Look shows the Theme choice of 0083 and under it the palette list of 0071. Done shows the summary, the line about the structure setting, and "Open the Office view". Settings shows the Setup guide card.
- **States:**
  - Welcome; each step; a step with a refused entry (the reason as text under the field, nothing created).
  - CLI result: not checked, checking, found and signed in, found and not signed in, cannot be checked, not found (FR-003).
  - Creating (the Next action off with the text "Creating"), created, failed (the error text names the reason; nothing changed beyond what is shown as made).
  - The Setup guide card: Not started, In progress at step n, Skipped, Done.
  - Not connected: no wizard and no Setup guide card, as for Settings today (0071 not-connected row).
- **Accessibility:** every state shows as text (0001/FR-028); every control works with the keyboard alone; focus goes to the step heading when a step opens and to the control that opened the wizard when it closes; Escape closes only an open list or picker and never skips the setup; the result of the CLI check and a created or failed result are announced politely; the wizard keeps 0033/FR-005 (360 CSS px width, 200% zoom, no clipped text), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark).

## Key entities

- **Setup state:** one record per office: not started, in progress with the step reached and the values entered, skipped, or done. Identity: the one record of the office. Relation: decides whether the wizard shows (FR-001).
- **CLI check result:** the answer of FR-003 for one chosen command; not stored, shown as text.

## Success criteria

- **SC-001:** In the independent test of US1, the person reaches the Office view with a CEO in the 5 steps after the Welcome (CLI, CEO, Project and team, Look, Done) or fewer, and the CEO's briefing holds the CEO guide that applies (the default guide when the person saved no custom one) in 1 of 1 runs.
- **SC-002:** With test CLIs for the 4 results of FR-003 (signed in, not signed in, cannot be checked, not found), 4 of 4 show the right text, Next is on for 2 of 4 (signed in, cannot be checked) and off for 2 of 4, 0 CLI sessions start, and 0 files of the CLI's configuration change.
- **SC-003:** With a test status command that never ends, the check shows "cannot be checked" with the timeout reason within 6 seconds (3 of 3), and no process of it runs 1 second later.
- **SC-004:** The wizard shows by itself in 1 of 1 starts against an empty office with the state not started, and in 0 of 4 starts against an office with an agent and the setup not started, a state done, a state skipped, or no connection.
- **SC-005:** After a close, a restart, and a dropped connection in the CEO step, 3 of 3 starts show the wizard at the CEO step with the entered values, and 0 duplicate agents, projects, or teams exist after the setup ends.
- **SC-006:** After Skip setup on each of the 6 screens (the Welcome and the 5 steps), 6 of 6 states are skipped, what was made stays, no agent is started by the skip (6 of 6), and the wizard does not show at the next start.
- **SC-007:** The Setup guide card shows the right text and the right action in 4 of 4 states, and "Run setup again" makes 0 agents before the person goes on in a step.
- **SC-008:** The CEO step refuses an empty name, a name that exists (ignoring case), a name over 64 characters, and a folder that is not an absolute path (4 of 4) with the reason as text and creates nothing.
- **SC-009:** A project and team made in the Project and team step show in the Organization view with the lead under the CEO in 1 of 1 runs, and with Skip this step 0 are made.
- **SC-010:** All screens work by keyboard alone and at 360 CSS px width and 200% zoom with no clipped text (6 of 6 screens: the Welcome and the 5 steps), checked by hand once on Linux.
- **SC-011:** The CEO step and the Done step each show the text about the structure setting with its state (on or off) in 2 of 2 screens, in 1 of 1 run with the setting on and 1 of 1 run with it off.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The CLI program is not on the path. | Invalid | "Not found" with the program name; Next stays off (FR-003). |
| The CLI is not signed in. | Invalid | The reason of 0019/FR-007, with "Check again" as its last step, and "Check again" after the person signs in in their own terminal; Next stays off (FR-003). |
| The CLI has no known check, or the command has its own arguments. | Boundary | "Cannot be checked" with why; Next is on (FR-003). |
| The check does not end in 5 seconds. | Failure | "Cannot be checked", timed out; the check's processes end (FR-003, 0019/FR-003). |
| The person presses Check twice quickly. | Concurrent | One check runs and one result shows (FR-003). |
| The working folder does not exist or is relative. | Invalid | Refused with the reason under the field; nothing is created (FR-004). |
| The CEO name exists. | Invalid | Refused with the reason of the new agent form (FR-004). |
| A CEO appears while the wizard is open (made in another window). | Concurrent | The CEO step shows that CEO and offers no second (FR-004). |
| The CEO is created, then the app closes before Next on the Look step. | Boundary | The next start shows the wizard at the step reached, with the CEO kept and not made again (FR-009). |
| The CEO's start fails after the setup ends. | Failure | The setup is done, the Office view shows the CEO as failed with the reason (FR-004). |
| The server refuses the project, the team, or the lead. | Failure | The step names the reason and stays; what was made stays and is not made again (FR-005, FR-009). |
| The person enters a team name with no project. | Invalid | The team part is off until a project is entered (FR-005). |
| An existing office with agents upgrades to this version. | Boundary | The wizard never shows by itself (FR-001); the Setup guide card shows "Not started". |
| The person deletes every agent after the setup was done. | Boundary | The wizard does not show again by itself (FR-001). |
| Two windows show the wizard and one finishes it. | Concurrent | The other closes within 2 seconds and shows the Office view (FR-009). |
| The person runs the setup again in an office that has a CEO. | Boundary | The CEO step shows the CEO and makes no second one (FR-010). |
| The person presses Skip setup after the CEO step made the CEO. | Boundary | The CEO stays as made and stopped, the setup is skipped, and no agent starts (FR-008, PB-5). |
| The structure setting of 0074 is off when the wizard shows the CEO step or the Done step. | Boundary | The line says that the setting is off, so the CEO may not change the structure until the person turns it on in the Safety group (FR-004, FR-007). |
| The person saved a custom CEO guide before the wizard. | Boundary | The new CEO gets that guide, and the Done step says so (FR-004, FR-007, A5). |
| The connection drops during a step. | Failure | The wizard waits for the connection and keeps the entered values (FR-009). |

## Assumptions

- **A1:** "Empty office" means no agent at all, active or archived, so an office that someone filled before, or imported (0061), never shows the wizard by itself.
- **A2:** The setup state lives with the office, not with the app on this machine, so every window and every restart sees the same state, and a different office has its own.
- **A3:** "Skippable and resumable" means two things: Skip setup closes the wizard for good unless the person opens it from Settings, and leaving it any other way (closing the window, quitting the app, a dropped connection) keeps it open at the same step for the next start. The owner may overturn this reading.
- **A4:** The owner's "theme" means the look of the app: the Theme choice of 0083/FR-005 (Match system, Light, Dark) and the icon color palette (0071). The Look step offers both, with the same storage and rules as their cards in Settings, and adds no new look setting. Decided on the owner's behalf, owner may overturn.
- **A5:** The CEO step makes the CEO but gives it no text of its own: the CEO guide comes from 0073/FR-001, so the wizard changes nothing when the default guide changes, and a custom guide that the person saved earlier applies to this CEO as to every CEO.
- **A9:** The wizard tells the person about the structure setting of 0074 and does not offer to change it: the setting stays in the Safety group of Settings, and the default "on" of 0074/A1 is the owner's decision.
- **A6:** A team in the wizard needs a project, because a lead needs a working folder or a project (0037/FR-004), and the lead uses the command of the CLI step. The team's later growth is the CEO's or the person's job.
- **A7:** The CLI check reuses the status commands, the timeout, and the quoting of 0019; it adds no new CLI and no rule for starts.
- **A8:** The CEO starts at the end of the setup by default, because the person came to use it; the person can turn the start off in the CEO step.

## Out of scope

- A tour of the app after the setup, tooltips, and sample data.
- Installing a CLI or signing the person in to it (the person signs in in their own terminal).
- Secrets, schedules, holds, and the office settings of Safety.
- More than one project, team, or CEO in the wizard.
- Setup for a remote or second office.

## Clarifications

- Q: What does "skippable and resumable" mean? Answer: Skip setup closes it for good and Settings can reopen it; any other leave keeps it at the same step (FR-008, FR-009, A3). Decided on the owner's behalf, owner may overturn.
- Q: Does the wizard start the CEO? Answer: yes by default, as a visible choice, when the person presses "Open the Office view"; Skip setup starts nothing (FR-004, FR-008, A8). Decided on the owner's behalf, owner may overturn.
- Q: Does the wizard tell the person what the CEO may do on its own? Answer: yes, one line about the structure setting of 0074 with its state, in the CEO step and the Done step; the wizard offers no switch for it (FR-004, FR-007, A9). Review of 2026-12-18.
- Q: Which "theme" does the wizard offer? Answer: the Theme choice of 0083 (Match system, Light, Dark) above the 14 icon color palettes, with the same storage and rules as the Settings cards (FR-006, PB-4, A4). Reason: since 0083 the app has a real theme choice, and a Look step without it sends the person to Settings for the most visible setting; the cost is one reused choice. Decided on the owner's behalf, owner may overturn.
- Q: Does the first CEO get a briefing text of its own from the wizard? Answer: no, only the CEO guide of 0073 that applies, default or custom (FR-004, A5).

## Deviations

- **Deviation 1 (US2, FR-006):** the independent test of US2 names the palette Plum. The palette table of 0071 no longer has it, so the test uses Nord. The step shows the 14 palettes of the table as it is.
- **Deviation 2 (FR-010):** a setup that is in progress at the Welcome has no step number, so the card says "In progress at the welcome".
- **Deviation 3 (FR-007, A5):** since 0079 the CEO guide is the default system prompt of a CEO and the first text of its briefing. The line of the Done step stays true: it names the guide, default or custom, that a new CEO starts with.
- **Deviation 4 (FR-008):** "Skip setup" while Next creates something keeps what that request makes; no further request follows, so a project can be made without its team.
- **Deviation 5 (FR-004):** when the CEO runs already, the CEO step says so in place of the start choice, and the end of the setup sends no start.
- **Deviation 6 (SC-010, FR-003), a gap:** the checks by hand of the keyboard alone, of 200 percent zoom, and of a real CLI, signed in and signed out, did not run before the ship. The browser tests and a run of the built app with a stand-in CLI cover the rest; the steps for the owner are in the QA report of the change.
- **Deviation 7 (FR-003):** the not-signed-in reason of 0019/FR-007 ends with "then start the agent again". No agent exists at this step, so the setup says "then choose "Check again"". A start keeps its text.

Each was decided on the owner's behalf; the owner may overturn it.
