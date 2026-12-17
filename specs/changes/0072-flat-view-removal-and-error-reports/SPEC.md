---
status: draft
shape: full
capability: issue-reporting
supersedes: 0070/FR-004, 0070/PB-1, 0051/PB-1
approved_by:
approved_at:
---

# 0072: Remove the Flat view and report errors as GitHub issues

## Intent

The owner wants one office view and a way to report problems. Today the Flat building still shows when the 3D office cannot draw (0070/FR-004). This change removes the Flat building completely: when the 3D office cannot show, the Office view shows an error message with a Report button and a Try again button, and nothing else of the building. Every error display of the app gets a Report button that opens a window with the exact text of a new GitHub issue (the app version, the system, and the kinds of agents in use, and nothing from the office); only the person's choice opens that issue in the browser. The repository also gets two issue templates, Bug report and Feature request.

## Context

- This change alters two capabilities. The Flat removal changes entries of the capability `office-isometric` ([living spec](../../../office-isometric/SPEC.md)) and of `office-scene`, `office-furniture`, and `server-and-terminal`. The Report entries (the Report button, the Report window, the issue text, the templates) are a new capability, `issue-reporting`. Assumption A12 names the living spec that each entry merges into.
- 0070 left the Flat building as the fallback for a computer that cannot draw the scene, and 0051/A4 says "Removing the fallback is a new change". This is that change. The scene itself, its mascots, props, plates, keys, and the stored result of the speed check do not change.
- The Flat building of 0032 ([Office scene](../../../office-scene/SPEC.md)) stays the model of what a floor, a desk, a plate, and a character are. This change removes the Flat drawing of them from the Office view, not the entries of 0032 that the scene follows (0051/FR-002).
- Change 0069 (Flat mascots) was stopped by the owner on 2026-12-14 (0070/A6) and stays stopped: its work is not used.
- Observed in the current app: about 100 places show an error through one shared message, and about 10 more show an error as inline text. The app opens only links to its own repository and never navigates the window to them. The app reads its own version today. It does not read the operating system, the graphics renderer, or the display server, and no template for issues exists in the repository. The Office view shows its "No agent matches the search" text above the notice of the Flat fallback today.
- The 3D office shows an error in place of the Flat building for the same three reasons as today: "cannot start", "too slow", and "lost" (0070/FR-002). This change adds none.
- The About view (0042, approved) shows the version of the app. The dialogs of the app follow the dialog pattern of 0045 (approved). Since 0040, the Agents view of 0003 is the Organization view; this spec says Organization view.

## Terms

| Term | Meaning |
|---|---|
| Scene | The drawn 3D office (0051). |
| Unavailable | As in 0051: the scene cannot start, was lost, or failed the speed check. Each case has a reason: "cannot start", "too slow", or "lost". |
| Error display | A place where the app tells the person that the app or its core failed or cannot work, and that the person cannot fix by changing an input: a request or action that the app could not complete, a lost or refused connection, a storage failure, a failed start of the core, and the Unavailable scene (the error of 0051/FR-005). |
| Not an error display | An agent's status or the result of an agent's program (a status such as "failed", a session note, a line of terminal output); a note in the details of an agent; a refusal or a check that names the input or the choice to change (a missing name, a bad value, a refusal that says what to pick instead); a check shown before a request is sent; and the text "Could not open the browser." (FR-006). |
| Report button | The button on an error display that opens the Report window. |
| Report window | The dialog that shows the text of the issue before anything is opened. |
| Fixed name | The text that the app owns for one error display, with no value inserted into it: never text that came from the core, a file, an agent, or the person. |
| Issue text | The title and the body of the new GitHub issue that the Report window shows and the browser receives. |
| System lines | The six lines of the issue body that describe the computer and the app: app version, operating system (its name and version), processor architecture, graphics renderer, display server, and agent kinds in use. |
| Agent kind | The Character kind of 0032 as 0053 modified it: `claude`, `codex`, `gemini`, `opencode`, `pi`, or the general kind, which the issue writes as `other`. |

## User stories

### US1: See why the 3D office is missing and report it (Priority: P1)

A person opens the Office view on a computer that cannot draw the 3D office. Today a flat copy of the building shows with a notice. After this change the Office view shows only an error message that says why, a Try again button, and a Report button.

**Why this priority:** it is the visible part of the owner's request, and the flat building must be gone.

**Independent test:** set the scene Unavailable for each reason and open the Office view.

**Scenarios:**

1. Given the scene is Unavailable with the reason "cannot start", When the Office view shows, Then it shows the text of that reason, a "Try again" button, and a "Report this problem" button, and no floor, no desk, and no building.
2. Given the Office view shows the error, When the person selects "Try again" and the scene can draw, Then the scene shows.
3. Given the Office view shows the error, When the person uses Next waiting or a row of the Floors list, Then keyboard focus stays and the error text is announced.
4. Given the office has no agent and the scene is Unavailable, When the Office view shows, Then the error shows with the "New agent" button below it.
5. Given a desk has keyboard focus and the scene is lost, When the error replaces the scene, Then keyboard focus moves to "Try again" and only the error text is announced, with no announcement that a desk is gone.
6. Given a search matches no agent and the scene is Unavailable, When the Office view shows, Then "No agent matches the search" shows above the error.

### US2: Report any error (Priority: P1)

A person sees an error anywhere in the app and wants to tell the maker.

**Why this priority:** the owner asked for a report path on every error display.

**Independent test:** cause one error display of each kind in the inventory (A3) and check its Report button.

**Scenarios:**

1. Given an error display shows, When the person selects its Report button, Then the Report window opens within 1 second and shows the full issue text.
2. Given the Report window shows, When the person selects "Cancel" or presses Escape, Then the window closes, nothing opens, and keyboard focus returns to the Report button.
3. Given the Report window shows, When the person selects "Open GitHub issue", Then the default browser opens the new-issue page of the repository with that exact title and body, and the window closes.
4. Given the app is not connected to its core, When the person selects the Report button of the connection error, Then the Report window opens, the line for the agent kinds says "not available", and the other lines are filled.
5. Given the Report window shows and its error display goes away, When the person closes the window, Then keyboard focus goes to the heading of the view that shows.

### US3: Know what is sent (Priority: P1)

A person cares about privacy and wants to know what a report holds.

**Why this priority:** the owner made privacy a requirement.

**Independent test:** report an error in an office whose agents, folders, and prompts hold known marker strings, and search the issue text for them.

**Scenarios:**

1. Given an office with agents named with marker strings, a folder path, a token, and a prompt, When the person opens the Report window for any error, Then the issue text holds none of them.
2. Given an error whose message holds a folder path, When the person opens its Report window, Then the issue text holds the fixed name of the error display and not the message.
3. Given the Report window shows, When the person has not selected "Open GitHub issue", Then no part of the issue text has been sent, and no browser or outside address has been opened because of the Report window.

### US4: File an issue by hand (Priority: P2)

A person goes to the repository's issues page to report a bug or ask for a feature.

**Why this priority:** it is the other half of reporting, and it needs no app change on the person's side.

**Independent test:** open "New issue" on the repository and read the choices.

**Scenarios:**

1. Given the repository, When a person selects "New issue", Then the page offers "Bug report" and "Feature request", each with a body in the three sections Context, Details, and Checklist.

## Requirements

### ADDED

- **FR-001** (US1): WHILE the error of 0051/FR-005 shows, WHEN the person uses Next waiting or a row of the Floors list (0032/FR-004), THE SYSTEM SHALL keep keyboard focus where it is and announce the error text; and SHALL keep reaching every agent through the Organization view, the Needs you list, and the jump shortcut (0051/PB-4).
- **FR-002** (US1): THE SYSTEM SHALL draw no Flat building in any state of the Office view (the scene, Preparing, and Unavailable), SHALL show no control, setting, key, menu item, or text that shows or names the Flat building or the "flat office", and SHALL NOT change what a person sees when the scene shows.
- **FR-003** (US2): THE SYSTEM SHALL show on every error display a Report button that has a report icon and the accessible name "Report this problem" and, on the error of 0051/FR-005, also the visible text "Report this problem"; the button SHALL be reachable by keyboard in the order after the message and after any other button of that error display, SHALL work by Enter and Space, SHALL show a tooltip with the same text, and SHALL NOT change what a screen reader announces for the error (the name of the button is not part of the announced text); and WHEN the person selects it, THE SYSTEM SHALL open the Report window within 1 second.
- **FR-004** (US2, US3): THE SYSTEM SHALL show in the Report window the title and the full body of the issue as read-only, selectable text, exactly as the browser will receive them, and the buttons "Open GitHub issue" and "Cancel"; SHALL keep keyboard focus inside the window while it shows and announce its title; SHALL close the window on "Cancel" and on Escape, and close only that window when the Report button stood inside another dialog; WHEN the window closes, SHALL put keyboard focus on the Report button that opened it, or, when that button no longer shows, on the heading of the view that shows (or, when the button stood in a dialog that is still open, on the first control of that dialog); and SHALL send no part of the issue text, and open no browser or outside address, because of the Report window until the person selects "Open GitHub issue".
- **FR-005** (US2, US3): THE SYSTEM SHALL build the issue text only from these parts: the fixed name of the error display, the reason of the error of 0051/FR-005 when it is one, the System lines, and the fixed headings and prompts of the body of the Bug report template (FR-007); SHALL write the title as the fixed name of the error display (followed by the reason for the error of 0051/FR-005), and the body in the three sections Context (the fixed name and the reason), Details (the System lines), and Checklist (the fixed prompts), separated by lines of three hyphens; SHALL write each System line as a name and a value, with the value "unknown" when the app could not read it, "not available" when the line does not apply (no 3D drawing, the display server on Windows or macOS, the agent kinds while the app is not connected), and "none" for the agent kinds when the office has no agent; SHALL write the operating system line as the name and the version of the system (the distribution name and version on Linux, never the kernel release); SHALL cut a value, the graphics renderer line first and to at most 200 characters, so that the issue text holds at most 2,000 characters and the address of FR-006 at most 8,000 characters; and SHALL leave out of the issue text every file or folder path, every agent, project, organization, team, template, or schedule name, every token, secret, prompt, directive, terminal output, and other office content, the name of the person, of the computer, and of the account, the error message text, and any address of the network.
- **FR-006** (US2): WHEN the person selects "Open GitHub issue", THE SYSTEM SHALL open the new-issue page of the repository ahmet-cetinkaya/office-harness, naming the Bug report template, in the default browser with the issue text as its title and body, WITHOUT leaving the app window and without any other address, and close the Report window as FR-004 says; and IF the browser cannot open, THEN THE SYSTEM SHALL keep the Report window open with its text still selectable and show the text "Could not open the browser.", announced once, with no Report button on that text.
- **FR-007** (US4): THE SYSTEM SHALL provide in the repository an issue template "Bug report" and an issue template "Feature request", each with a body of three sections in the style of the pull request body of the repository: Context, Details, and Checklist, separated by lines of three hyphens, and SHALL keep the creation of an issue without a template enabled; the Bug report template asks for the steps, the expected result, the actual result, the version of the app (shown in the About view), the operating system, and the other System lines of FR-005 if the person has them, and the Feature request template asks for the problem, the wanted behavior, and what was tried.

### MODIFIED

**Capability office-isometric: entries of 0051**

- **0051/FR-001** (US1): THE SYSTEM SHALL draw the building of the Office view in the Isometric style for every user, whatever style value an earlier version stored, except while the Preparing text of 0070/FR-005 or the error of 0051/FR-005 shows in its place, and SHALL offer no other style and no way to change the style: no control in the header of the Office view, and no setting, key, or menu item. (modified by 0070 and 0072)
- **0051/FR-002** (US1): WHILE the Office view shows the scene, THE SYSTEM SHALL show every floor and every desk of the building of 0032 for the same project choice and search (0005/FR-007), in the order and with the labels of 0032; SHALL show on each plate the same two lines as 0032 (name and role word on line 1, the full status word on line 2) with text at least 11 CSS px tall on screen; SHALL draw each character as its mascot (FR-009) with the eyes that the table "Eyes by status" of 0032 gives for its status, and the sleep sign, the Needs you signs, and the selected mark as 0032 does; SHALL keep one fixed view, straight from the front and from above at one angle so that the tops and the fronts of objects show, which the user scrolls up and down, with no turn, tilt, or zoom of the view and no scroll to the side WHILE the middle region is 360 CSS px wide or wider; SHALL give a pointer hover or click to the desk whose mascot, desk, or plate is in front at that point; and, WHEN plates cover one another, SHALL show on top the plate of the desk that has keyboard focus, else of the desk under the pointer, else of the selected agent's desk, and else of the front desk. (modified by Amendment 1 of 0051: it adds the mascot and the solid view; the rule for the pointer and for the plate order was in the original FR-002; modified by 0072: the comparison with the Flat style is removed)
- **0051/FR-003** (US1): THE SYSTEM SHALL show in the header of the Office view, in every state of the Office view (the scene, the Preparing text, and the error), a Next waiting button with a visible name and an accessible name, and SHALL accept the key N while a desk has keyboard focus for the same action; WHILE the scene shows, WHEN the user uses Next waiting, THE SYSTEM SHALL take the desk that has keyboard focus, or else the desk that had it last in the building, and SHALL move keyboard focus to the desk of the agent that comes after that desk's agent in the order of Needs you (0008/FR-003), or to the desk of the first agent in that order when that desk's agent has no item or no desk had focus, counting only desks that show and starting again at the first after the last; SHALL show that desk's focus card; and SHALL NOT open or select the agent or remove its item; IF no desk that shows has a Needs you item, THEN THE SYSTEM SHALL keep the view and the keyboard focus and SHALL say, as visible text and once to screen readers, that no agent needs the user, or, WHILE Needs you has items that the project choice or the search hides, that no agent in the current project choice or search needs the user; and WHILE the Preparing text or the error shows, the use of Next waiting acts as 0070/FR-005 and 0072/FR-001 say. (modified by 0072)
- **0051/FR-004** (US1): WHEN keyboard focus moves to a desk, by any route (the keys of 0005/FR-008, Next waiting, or a Floors list row), THE SYSTEM SHALL bring the desk into view with its plate unobstructed, not covered by the CEO floor that stays in view (0005/FR-003) and not covered by another plate. (modified by 0072)
- **0051/FR-005** (US1): WHEN the Office view shows with the office loaded, IF the scene is Unavailable, THEN THE SYSTEM SHALL show in place of the scene, within 2 seconds, under the header of the Office view and below the text of a search without a match, an error display with the text of the reason from the table "Error by reason" of 0072, a "Try again" button, and a Report button (0072/FR-003), with no floor, no desk, and no building, and, WHILE the office has no agent, the "New agent" button below the error; SHALL announce the error text to screen readers once each time it shows, which is when the Office view opens with the error, after a loss, and after a "Try again" that ends with the scene Unavailable, and not again on a change of the search, the project choice, keyboard focus, or the visibility of the window; and WHEN the user selects "Try again", SHALL start the check of 0051/FR-006 and move keyboard focus to the heading of the Office view. (modified by 0070 and 0072)
- **0051/PB-2** (US1): A desk starts no action of its own in the scene: a click or Enter opens the agent, Space selects it, and nothing else happens (0032/PB-1, 0005/PB-1). Next waiting moves keyboard focus only. (modified by 0072)
- **0051/PB-4** (US1): The Organization view (the Agents view of 0003 before 0040), the Needs you list, the jump shortcut (0008/FR-007), the agent region, and the status announcements work as before, with the same status text for the same agent in every view (0005/SC-003, 0005/PB-3). (modified by 0072)
- **0051/SC-002** (US1): With the same 12 agents, the status words and names that the plates of the scene show equal those of the Organization view, and the floor labels of the scene equal those of the Floors list: 12 of 12 agents. (modified by 0072)
- **0051/SC-003** (US1): With the scene set Unavailable (0051/A12) for each of the reasons "cannot start", "too slow", and "lost", the Office view shows the error text of that reason from the table "Error by reason" of 0072, a "Try again" button, and a "Report this problem" button within 2 seconds in 100 percent of 10 tries per reason, with 0 floors, 0 desks, and 0 blank views; "Try again" shows the scene when the scene can draw again, 3 of 3. (modified by 0070 and 0072)
- **0051/SC-005** (US1): In the scene, 20 status changes give exactly 20 announcements of status in the live region; while the error of 0051/FR-005 shows, 20 status changes also give exactly 20 announcements of status, and the one announcement of the error each time it shows (0051/FR-005) is not counted. (modified by 0070 and 0072)
- **0051/SC-006** (US1): With 5 Needs you items on 3 floors, 2 of them outside the visible part, 5 uses of Next waiting put keyboard focus on the 5 desks in the order of Needs you, each inside the visible part with its plate unobstructed and its focus card shown, and the 6th use returns to the first; the 6 uses open 0 agents and remove 0 items; with 0 items, a use keeps the view and the focus and gives exactly 1 announcement that no agent needs the user. (modified by 0072: it holds for the scene alone)
- **0051/SC-010** (US1): With 100 agents in 10 teams, the Isometric style adds at most 1 MB to the size of the installed app. (modified by 0072: the clause that compared the memory of the Isometric style with the Flat style, at most 50 MB more, is removed because no Flat style exists, A14)
- **0051/A2** (US1): The view is fixed, from the front and above, as 0032/A1 and 0032/A2 say. The scene is drawn live with three.js and a fixed camera. (modified by 0072: the last sentence, about the Flat building, is removed)
- **0051 Edge cases**, the four rows that name the Flat building, in full:
  - "The office has no agent." (Empty): The empty office of 0005 shows, with the New agent button. Next waiting does not show, as the project choice and the search do not, until the office has an agent. WHILE the scene is Unavailable, the error and "Try again" show with the New agent button below them; during the Preparing state, the Preparing text and the New agent button show (0070/FR-005). (modified by 0070 and 0072)
  - "No desk matches the search." (Empty): The text "No agent matches the search" and the Clear search button, above the error WHILE the scene is Unavailable. (modified by 0072)
  - "The scene is lost while it shows." (Failure): 0051/FR-005 as 0072 modifies it: the error for "lost" shows in place of the scene, keyboard focus moves to "Try again" when a desk had it, and only the error text is announced (0070/FR-006). (modified by 0070 and 0072)
  - "The speed check fails on a computer that reports a working start." (Failure): 0051/FR-005 as 0072 modifies it: the error for "too slow" shows at each start, until "Try again" passes or the check after an update of the app passes. (modified by 0070 and 0072)
- **0051 Terms, 0051 Intent, 0051 Notes from Deviations, 0051 Out of scope, 0051/A7, 0070 Intent, 0070 Terms, 0070 User experience, 0070 Edge cases, 0070/A2, 0070/A5, 0070/A6, 0070/A7, 0070/A9, 0064 reading note, 0064 Edge cases and User experience, and the Intent of office-scene (prose, as 0070 listed them):** wherever a sentence names the Flat building, the Flat style, "both styles", "the fallback", the notice, or the "flat office", the merge removes the words or reads "the error of 0051/FR-005", with no new behavior: the 0051 Term Flat is removed and the 0051 Term Style says that Isometric is the only style; the 0070 Term Notice is replaced by the Terms of this change (Error display); 0070/A5 is replaced by 0072/A1; 0070/A6 keeps its first sentence only; 0051/A7 reads "the least readable size of the plate text of 0032"; the 0053 Office view line reads "the Pi mascot".

**Capability office-isometric: entries of 0070**

- **0070/FR-002** (US1): WHILE the scene is Unavailable, THE SYSTEM SHALL show the error of 0051/FR-005 with the text of its reason from the table "Error by reason" of 0072, as visible text that does not rely on color, and the "Try again" button. (modified by 0072; the table "Notice by reason" of 0070 is replaced by the table of 0072, with the sentence about the flat office removed from each text)
- **0070/FR-003** (US1): WHILE a reason "cannot start" or "too slow" is stored for this app version, THE SYSTEM SHALL show the error of 0051/FR-005 at each start, with no control that hides or dismisses it; and WHEN a check that "Try again" started ends with the scene Unavailable, THE SYSTEM SHALL show the error of the new reason. (modified by 0072)
- **0070/FR-005** (US1): WHILE the app has not yet read the stored check result and its own version, or WHILE the check of 0051/FR-006 runs, THE SYSTEM SHALL show in place of the building only the text "Preparing the 3D office." as a status that screen readers announce once each time the Preparing state shows, with no desk and no floor, the header of the Office view as usual, and, WHILE the office has no agent, the New agent button below the text; WHEN the user uses Next waiting or a row of the Floors list during the Preparing state, THE SYSTEM SHALL keep keyboard focus where it is and announce the Preparing text; and IF the Preparing state has shown for 10 seconds, with the scene load and the version read counted, and the check has not ended, THEN THE SYSTEM SHALL end the check, treat the scene as Unavailable with the reason "cannot start", store that result as 0051/FR-006 says, and show the error of 0051/FR-005. (modified by 0072)
- **0070/FR-006** (US1): WHEN the Office view changes between the scene, the Preparing state, and the error of 0051/FR-005, in either direction, THE SYSTEM SHALL keep the project choice, the search, and the selected agent; WHEN a desk had keyboard focus at the change and the new view shows that agent's desk, THE SYSTEM SHALL put keyboard focus on that desk; and WHEN the error of 0051/FR-005 replaces the scene while a desk has keyboard focus, THE SYSTEM SHALL move keyboard focus to the "Try again" button and announce only the error text, with no announcement that a desk is gone. (modified by 0072)
- **0070/FR-007** (US1): WHEN the scene is to show with a stored Available result of this app version, THE SYSTEM SHALL show the Isometric building with its plates and keys, as today, while the scene draws its first frame; and IF no first frame comes within 2 seconds, THEN THE SYSTEM SHALL treat the scene as Unavailable with the reason "cannot start", store that result, and show the error of 0051/FR-005. (modified by 0072)
- **0070/SC-003** (US1): With the scene set Available, across 20 starts and 20 returns to the Office view from other views, the error of 0051/FR-005 shows 0 times. With the check held for 3 seconds and then ended Available (0051/A12), in 10 of 10 starts with no check result of this app version stored, the Preparing text shows with 0 desks until the scene shows, and is announced exactly once; with the app unable to read its version, the same holds in 5 of 5 starts. With the check held longer than 10 seconds, the error for "cannot start" shows within 10.5 seconds of the start of the Preparing state, and the reason is stored, 5 of 5. With a stored Available result and no first frame of the shown scene, the error for "cannot start" shows within 2.5 seconds, 5 of 5. (modified by 0072)
- **0070/SC-004** (US1): For each of the 3 reasons, a reviewer who reads only the error text names what happened and the next step, 3 of 3; each error text has at most 25 words; and the live region gets exactly 1 announcement of the error per show in 10 of 10 shows. (modified by 0072)
- **0070/SC-005** (US1): With a stored reason "too slow", the error shows at 5 of 5 restarts with 0 controls that hide it; after a "Try again" that passes, the error shows 0 times in 5 restarts; after a "Try again" that fails, the error of the new reason shows, 5 of 5. (modified by 0072)
- **0070/SC-006** (US1): With 30 agents, a desk with keyboard focus, a search, and a selected agent, a loss of the scene puts keyboard focus on "Try again", announces only the error text, and leaves the search and the selected agent unchanged, 10 of 10; and after a passing "Try again", the search and the selected agent are unchanged, 10 of 10. (modified by 0072)
- **0070/A3** (US1): The error of 0051/FR-005 cannot be hidden. The owner asked for an error message, and a hidden error would leave a user with an Office view that shows nothing and gives no reason. On a computer that can never draw the scene, the error shows at every start. Default adopted; the owner may overturn it. (modified by 0072)
- **0070/A8** (US1): Tests can set the scene Available, or Unavailable with a given reason, without the real check, and can hold the check for a set time, as 0051/A12 as modified allows; "lost" is set by losing the drawing context, since it is never stored. SC-001, SC-003 to SC-006, and 0051/SC-003 run with that setting. Counts of announcements while the error shows, such as 0051/SC-005, leave out the one announcement of the error. (modified by 0072: the sentence about reaching the Flat building is removed)

**Capability office-isometric: entries that this change leaves unmodified although they are cited.** 0070/A4 (the app returns to the scene only through "Try again", the check after an update, or the next start after a loss) holds no Flat sentence and stays as it is.

**Capability office-scene**

- **0005/FR-002** (US1): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL show one desk for every agent of the project choice, each with a plate whose line 1 shows the agent's name, followed by "CEO", "lead", or "temp" where it applies, and whose line 2 shows the agent's status as the full status word of 0001/FR-014, never shortened and never by the eyes alone, and SHALL mark the selected agent's desk with a sign that is not color alone. The last output line shows in the focus card and the accessible name (0032/FR-002), in the agent's terminal, and in the Organization view, not on the plate. (modified by 0032 and 0072)
- **0005/FR-007** (US1): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL apply the project choice and the search for an agent by name to the desks, with the same result as in the Organization view, SHALL always show the CEO floor, SHALL say on the CEO floor that the CEO is outside the project choice or the search WHILE the CEO's desk does not match, and SHALL show a team floor or the No team floor only while at least one of its desks matches; and IF no desk matches, THEN THE SYSTEM SHALL say that no agent matches the search and offer an action that clears the search, also while the error of 0051/FR-005 shows. Typing in the search does not move keyboard focus: focus stays in the search field, and no first-match desk takes it (0032, Notes from Deviations). (modified by 0032 and 0072)
- **0032/FR-001** (US1): THE SYSTEM SHALL draw each desk's character in the character kind of the agent's CLI command, in original art that uses no logo, mascot, or brand color of a CLI vendor, hidden from assistive technology, with the eyes that the table "Eyes by status" gives for the agent's status; and IF the art of a character kind cannot load, THEN THE SYSTEM SHALL draw a plain placeholder character and leave the plate unchanged. (modified by 0051 for the Isometric style only: in the scene, 0051/FR-009 and 0051/A15 decide which mascot shows and whether a brand color shows; modified by 0072: no Flat style exists, so the rule that the art uses no logo, mascot, or brand color of a CLI vendor holds for the characters outside the Office view, A10)
- **0032/FR-004** (US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text, also WHILE the Preparing text or the error shows (the rows and their counts follow the office, not the drawing); and WHEN the user activates a row, THE SYSTEM SHALL show the Office view and, WHILE the scene shows, scroll to that floor and put keyboard focus on its first desk in reading order, or, WHILE the Preparing text or the error shows, keep keyboard focus on the row and announce the Preparing text (0070/FR-005) or the error text (0072/FR-001). (modified by 0072)
- **0032/SC-007** (US1): 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command show 5 different character kinds; with the art blocked, 5 of 5 show the placeholder character and an unchanged plate; a review of the art finds 0 logos, mascots, or brand colors of a CLI vendor. (modified by 0051 for the Isometric style only: in the scene, 0051/SC-012 replaces it; modified by 0072: it holds for the characters outside the Office view, A10)

**Capability office-furniture**

- **0064/PB-1** (US1): A computer where the scene is Unavailable shows the error of 0051/FR-005 and no building, so it shows no prop. (modified by 0072)
- **0064/PB-3** (US1): The Isometric style shows the floors, desks, labels, and order of 0032 for the same project choice and search (0051/FR-002); the same plate text; each mascot with the eyes, the sleep sign, and the faded look of 0051/FR-009; the Needs you signs and the selected mark; and the plate order of 0051/FR-002, with plates on top. (modified by 0072)
- **0064/SC-006** (US1): With the props, the budgets of 0051/SC-007 to 0051/SC-010 are met (first show under 2 seconds, 95 percent of scroll frames at 17 ms or less, 0 idle frames with "reduce motion" on and at most 12 frames per second with it off, 0 frames while hidden, and at most 1 MB more app size than before 0051), measured on the computers and with the setups of the 0051 QA report; and on the integrated graphics setup of that report, the median frame of the speed check of 0051/FR-006 with the props is at most 10 percent above the value with the props hidden. (modified by 0072: the memory comparison with Flat is removed, A14)
- **0064/A12** (US1): The speed check of 0051/FR-006 runs again after each update of the app, and the props add work to it, so a computer near its limit may show the error of 0051/FR-005 after this update. This is accepted within the bound of SC-006. (modified by 0072)
- **0064 Edge cases**, the two rows that name the Flat building, in full:
  - "The app is updated to this change, and the speed check of 0051/FR-006 runs again." (Failure): A computer that passed the check before may now fail it and show the error of 0051/FR-005. SC-006 bounds the extra cost of the props on the check (A12). (modified by 0072)
  - "The scene is Unavailable." (Failure): The error of 0051/FR-005 shows with no building and no props (PB-1). (modified by 0072)
- The 0064 User experience row "Unavailable or Flat" reads "Unavailable: the error of 0051/FR-005, with no building and no props, PB-1" (modified by 0072).

**Capability server-and-terminal**

- **0053/FR-001** (US1): THE SYSTEM SHALL treat an agent whose command has the program name `pi` (without folder, extension, or case) as the kind `pi` for its sessions, names, status, Command preset, character, and mascot, and SHALL give that kind a character of its own (0032/FR-001) whose body color and feature differ from those of the five other kinds, and its provider mascot in the scene (0051/FR-009 as modified); THE SYSTEM SHALL check the version of the installed Pi at each session start in the agent's environment, without input and without a terminal, and SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does; and IF the check gives a version below the minimum version, no version that the office can read, or no answer within 5 seconds, THEN THE SYSTEM SHALL run that session as a general command (no session id, no continue, no name, estimated status), SHALL keep the Pi preset, character, mascot, and FR-006, and SHALL say why in the agent's details. (modified by 0072: the word Flat is removed)
- **0053/SC-007** (US1): With 6 agents whose commands are `claude`, `codex`, `gemini`, `opencode`, `pi`, and another program, the scene shows 6 different mascots, each the one that 0053/FR-001 and 0051/FR-009 give its kind (PB-4); a review of the scene finds 0 logos, wordmarks, icons, or files taken from a provider, and 0 brand colors of a provider outside a mascot that 0051/A15 or A7 allows; the Pi mascot shows the 8 eye forms of the table "Eyes by status"; the app holds 0 image or model files of the Pi project. (modified by 0072)

**Out of scope entries of the living specs**

- **0070 Out of scope, second bullet:** A control, setting, key, or menu item that hides the error of 0051/FR-005, for example to save battery (0070/A3). (modified by 0072)
- **0070 Out of scope, fifth bullet:** Any change to the scene, its mascots, or its props (0051, 0064). (modified by 0072)

**Error by reason** (read with 0051/FR-005 and 0070/FR-002; the texts are defaults, A1):

| Reason | When it applies | Error text |
|---|---|---|
| cannot start | As "cannot start" in 0070: no 3D drawing, a failed start, a drawing that fails during the speed check, the Preparing state at its limit, or no first frame within 2 seconds. Stored. | "The 3D office cannot start on this computer. Select Try again to check again, or report the problem." |
| too slow | As "too slow" in 0070: the speed check fails. Stored. | "This computer draws the 3D office too slowly. Close other busy apps, then select Try again, or report the problem." |
| lost | As "lost" in 0070: the drawing context is lost or a drawing fails while the scene shows. Not stored. | "The 3D office stopped drawing. Select Try again to start it again, or report the problem." |

### REMOVED

- **0070/FR-004:** the Flat building in the Office view while the notice shows (FR-002 here).
- **0070/PB-1, 0051/PB-1:** "The Flat fallback keeps every behavior of ..." (no Flat fallback remains).
- **0051/A4:** the assumption that the Flat building stays as the fallback and is not a choice; it says nothing else (the fact that the error cannot be hidden is in 0070/A3, and the return to the scene only by "Try again", an update, or the next start is in 0070/A4).
- **0051 Out of scope, last bullet, and 0070 Out of scope, last bullet:** "Removing the Flat building as the fallback" (this change removes it).
- **0064 Out of scope, "Props in the Flat style (0051/A4)":** no Flat style remains.

### PRESERVED

- **PB-1:** The scene, its mascots, its props, its plates, its keys, Next waiting, bring into view, and the speed check keep every behavior of 0051 and 0064 (0070/PB-2, 0070/PB-3); the checks keep their limits (30 frames in 2 seconds, a median of 50 ms, 10 seconds of Preparing).
- **PB-2:** The Organization view, the Needs you list, the jump shortcut, the agent region, and the status announcements work as before, with the same status text for the same agent (0051/PB-4, 0005/PB-3).
- **PB-3:** Every error display keeps its text, its place, its announcement, and its buttons as before; the Report button is added after them (FR-003). A message that asks the person to correct an input stays as it is.
- **PB-4:** The app sends no office data to any service outside the user's machine (0001/FR-005, 0051/PB-3): it opens a browser page only when the person selects "Open GitHub issue" (FR-004), and the page holds only what FR-005 allows. The six System lines are not office data (A13).
- **PB-5:** The last view restores the project choice, the selected agent, the middle view, the agent tab, and the stored speed check result as before (0070/FR-001, 0031). Every status shows as text, never by color alone (0005/PB-3).
- **PB-6:** The links of the About view to the repository work as before.

## User experience

**Flow:** Unavailable scene: the Office view shows the error text, "Try again", and "Report this problem" in place of the building. Any error display: its text, then a small Report button with an icon. The Report window: a title "Report a problem", one sentence "This is exactly what opens on GitHub. Nothing is sent until you select Open GitHub issue.", the title and body as read-only text in a scrolling area, and the buttons "Open GitHub issue" (the main button) and "Cancel".

| State | What the person sees | Covered by |
|---|---|---|
| Error in the Office view | Text of the reason, "Try again", "Report this problem", the header as usual; "No agent matches the search" above it when a search has no match. | 0051/FR-005, US1/S1, US1/S6 |
| Error in the Office view, no agent | The error with the "New agent" button below it. | 0051/FR-005, US1/S4 |
| Scene lost while a desk has focus | The error; focus on "Try again"; only the error text announced. | 0070/FR-006, US1/S5 |
| Next waiting or a Floors row used during the error | Focus stays; the error text is announced. | FR-001, US1/S3 |
| Error display elsewhere | The error as before and the Report button after it. | FR-003, US2/S1 |
| Report window | Title, body, "Open GitHub issue", "Cancel". | FR-004, US2/S1 |
| Closed without opening | The window closes; focus on the Report button, or on the heading of the view. | FR-004, US2/S2, US2/S5 |
| Opening | The browser opens and the window closes. | FR-006, US2/S3 |
| Browser cannot open | "Could not open the browser." in the window, which stays open. | FR-006 |
| Not connected | The window opens; the agent kinds line says "not available". | FR-005, US2/S4 |
| Office not loaded, server stopped, or token rejected | The connection screens of 0001 and 0031 as before, each with its Report button; the scene error does not show. | FR-003, PB-3 |

**Design:** no fixed design exists. The window follows the app's existing dialog pattern with a header, a body, and a footer (0045, approved). The report icon is a plain icon of the app's icon set; its accessible name carries the meaning.

**Accessibility:**

- The Report button has a visible keyboard focus, an accessible name, and a tooltip with the same text; it is a button, not a link, so Space and Enter work (FR-003). Its name is not part of the announced text of the error (FR-003).
- The Report window traps focus while it shows, announces its title, closes with Escape, and returns focus as FR-004 says (US2/S2, US2/S5).
- The issue text is real, selectable text that a screen reader reads, and the "Open GitHub issue" button has a visible name.
- No animation plays on opening or closing, so "reduce motion" needs no exception (0033/PB-4).
- The error of 0051/FR-005 states its reason as text (0005/PB-3).

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Issue text | The title and body of one report. | title, body | Built when the Report window opens from one error display and the System lines; never stored. |
| System line | One fact about the computer or the app. | name, value (or "unknown", "not available", or "none") | Six per report: app version, operating system and version, architecture, graphics renderer, display server, agent kinds. |

## Success criteria

- **SC-001:** A search of the app's code, its tests, and its developer docs (not the `specs/` folder) finds 0 files that are used only to draw the Flat building and 0 uses of the words "flat office" or "Flat style" (the 0032 characters, the small mascots beside names, and the word "flat" in other meanings are not counted); 0 setting, key, or menu item names the Flat building.
- **SC-002:** A walk through every view, dialog, and connection screen of the app finds every failure message to be a row of the inventory of A3 or one of the exceptions of the term "Not an error display", with 0 unclassified; every inventory row has a Report button that opens the Report window within 1 second (N of N, where N is the number of rows); and a keyboard-only person reaches and uses each button (N of N).
- **SC-003:** In 20 reports from 5 different error displays, the title and body that the browser receives are equal, character by character, to the text that the Report window showed (20 of 20); the address is the new-issue page of the repository ahmet-cetinkaya/office-harness and names the Bug report template, and no other address opens; and on GitHub the page shows that same title and body in 5 of 5 checked reports.
- **SC-004:** With an office whose agents, projects, teams, folders, tokens, prompts, and directives hold known marker strings (at least 10 markers), 0 of 20 reports hold any marker, and for 5 errors whose message holds a folder path, 0 of 5 reports hold that path or any part of the message; 20 of 20 issue texts hold at most 2,000 characters and 20 of 20 addresses at most 8,000 characters, also with a graphics renderer text of 500 characters.
- **SC-005:** On the repository, the page "New issue" offers exactly 2 templates, "Bug report" and "Feature request", 2 of 2 bodies hold the 3 sections Context, Details, and Checklist, and an issue can still be opened without a template.
- **SC-006:** On each of Windows, macOS, Linux with Wayland, and Linux with X11, 6 of 6 System lines show a value, "unknown", "not available", or "none" (0 empty lines); the app version equals the one in the About view; the operating system line equals the name and version of the system (on Linux the distribution name and version, never the kernel release); the architecture equals that of the computer; and the display server line says Wayland, X11, or "not available" correctly for the session.
- **SC-007:** Before "Open GitHub issue" is selected, 0 requests carry any part of the issue text and 0 browser windows or outside addresses open because of a Report window, in 20 of 20 tries.

## Edge cases

- **Error message holds a path or a name:** the issue text never holds the message (FR-005); the fixed name of the error display identifies the place.
- **No 3D drawing at all:** the graphics renderer line says "not available"; the reason "cannot start" is in the issue.
- **A long graphics renderer text:** the line is cut to 200 characters, so the issue text stays at 2,000 characters and the address at 8,000 characters (FR-005).
- **Not connected:** the agent kinds line says "not available"; everything else is filled (US2/S4).
- **A value cannot be read:** the line says "unknown" (FR-005).
- **No agent yet:** the agent kinds line says "none".
- **Several error displays show at once:** each has its own Report button; the window shows the report of the one that was selected.
- **The error display goes away while the Report window shows:** the window keeps its text; "Open GitHub issue" still opens it; on close, focus goes as FR-004 says (US2/S5).
- **The browser cannot open:** the window stays open with the text of FR-006 and its issue text still selectable, so the person can copy it; the text carries no Report button, so no report loops.
- **Two windows of the app:** each has its own Report window; they share nothing.
- **A Report button inside a dialog:** the Report window opens over the dialog; Escape closes only the Report window, and the dialog stays (FR-004).
- **A message that asks the person to correct an input:** it is not an error display and has no Report button (Terms).
- **The token is rejected, or the person is not signed in on GitHub:** the connection error has its Report button; the issue holds no token (FR-005); signing in on GitHub is the person's matter on GitHub, and the app does not check it (A5).
- **The scene is lost while a desk has focus:** focus moves to "Try again", and only the error text is announced (0070/FR-006).
- **The search matches no agent while the scene is Unavailable:** "No agent matches the search" shows above the error (0051/FR-005, 0005/FR-007).
- **Forced colors or a high contrast theme:** the Report button and the window keep a visible border and focus mark.
- **An update changes the texts of an error display:** the fixed name in the issue follows the new text.

## Assumptions

- **A1:** The three error texts are defaults. The owner may change the words; the behavior stays. Each text ends with "report the problem" so that the Report button has a stated purpose.
- **A2:** The sections of the issue body use the same headings as the pull request body of the repository: "Context", "Details" in place of "Implementation Details", and "Checklist", with the same marks, separated by lines of three hyphens. The owner may change the headings.
- **A3:** The inventory of error displays is made at planning time from the shared error message of the app, the places that show an error inline, the error of the Unavailable scene, the connection screens, and the storage alerts, and each row has its fixed name. The term "Not an error display" lists what is not in it. SC-002 checks that no failure message is left unclassified.
- **A4:** The error message text is not in the issue, because it may hold paths or names. A person who wants it in the issue types it into the page on GitHub. A later change may offer it as an opt-in that the Report window shows.
- **A5:** The app opens the page and nothing else: it has no GitHub account, token, or network request of its own for reports, and the person signs in on GitHub (PB-4). The app does not check whether the person is signed in.
- **A6:** The graphics renderer line is the renderer text that the 3D drawing system of the computer reports, which names the graphics hardware and driver. It is not personal data of the person. The operating system line is the distribution name and version, not the kernel release, because a kernel release can hold the name of a host or a person. The review of the issue text in the Report window, before it opens, is the protection that remains for any value that still holds something personal.
- **A7:** The display server line applies to Linux only (Wayland or X11); on other systems it says "not available".
- **A8:** The agent kinds line lists the kinds of the agents of the office (the program of each agent's command, as one of the six kinds), once each, with no count, no command, and no name.
- **A9:** The Bug report template asks the person for the app version (shown in the About view) and the operating system, which a person can find without an error display, and for the other System lines "if you have them" (a report from an error fills them).
- **A10:** The small mascot pictures beside agent names (0032/FR-001, 0069 stopped) are part of the agent region and the Needs you list, not of the Flat building, and stay.
- **A11:** The launcher and installer keep their icons; the change touches no icon.
- **A12:** Merge targets on ship. The MODIFIED and REMOVED entries merge into the living spec named in the heading of their group: `specs/office-isometric/SPEC.md` for the entries of 0051 and 0070, `specs/office-scene/SPEC.md` for the entries of 0005 and 0032, `specs/office-furniture/SPEC.md` for the entries of 0064, and `specs/server-and-terminal/SPEC.md` for the entries of 0053. The ADDED entries FR-003 to FR-007, SC-002 to SC-007, and the Report terms merge into a new living spec, `specs/issue-reporting/SPEC.md`; ADDED FR-001, FR-002, and SC-001 merge into `specs/office-isometric/SPEC.md`. This follows the precedent of 0070/A7.
- **A13:** The six System lines (a list of six kind names with no counts, and no name or path) are not office data under 0001/FR-005, so the page that opens on GitHub does not break PB-4. This is an open decision recorded as a default; the owner is asked to approve it (Clarifications).
- **A14:** The budget of at most 50 MB more memory than the Flat style (0051/SC-010, 0064/SC-006) is dropped with the Flat style, and no new memory budget is set. The owner may ask for one.
- **A15:** The Bug report template keeps a plain-text body, not form fields, so that the page on GitHub shows the prefilled text; the plan checks it on GitHub (SC-003).

## Out of scope

- Split: proposed 0072-error-reports, 0073-flat-view-removal; kept as one - the owner asked for one spec for one card
- Sending a report without the person's choice, any account or token of GitHub in the app, and any upload of logs, screenshots, or files.
- Putting the error message text, terminal output, or any office content in an issue (A4).
- Any change to the 3D scene, its speed check, its mascots, or its props.
- A way to show the Flat building again, in a setting or by a key.
- A Report button on a message that only asks for a corrected input (Terms), and on the Report window itself.
- Search of existing issues, duplicate detection, and a list of known problems.
- Changing the About view or adding a "copy system information" action (A9).

## Clarifications

### Session 2026-12-17

- Q: Is the Flat building removed everywhere, or only as the fallback? Answer: completely (owner request, FR-002).
- Q: What shows when the 3D office cannot render? Answer: an error message with a Report link in that area (owner request, 0051/FR-005 as modified).
- Q: Which errors get a report button? Answer: every error display (owner request, FR-003; Terms and A3 define the term).
- Q: What does the issue contain? Answer: the app version and the key system information: operating system and its version, architecture, graphics renderer, display server, and agent kinds in use (owner request, FR-005).
- Q: How is privacy kept? Answer: the person sees exactly what goes into the issue before it opens, and no paths, names, tokens, prompts, or office content are in it (owner request, FR-004, FR-005).
- Q: Does the spec split into 0072-error-reports and 0073-flat-view-removal? Answer: no, kept as one; the owner asked for one spec for one card (Out of scope).
- Q: Is the error of the Unavailable scene a new entry or a change of 0051/FR-005? Answer: a change of 0051/FR-005, so that every earlier citation of that entry stays valid and no duplicate entry exists.
- Q: What does the issue address name, and what does the repository allow? Answer: the address names the Bug report template, and the repository keeps blank issues enabled (FR-006, FR-007).
- Q: Which value shows on the operating system line? Answer: the distribution name and version, not the kernel release (FR-005, A6).
- Q: Is the list of six agent kind names office data under 0001/FR-005? Open decision for the owner, recorded as a default: no, it is not office data, so the issue text may hold it and the page that opens on GitHub may carry it (A13, PB-4). The owner is asked to approve this default.

## Deviations

None.
