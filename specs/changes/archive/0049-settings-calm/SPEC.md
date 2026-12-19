---
status: shipped
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: settings-and-about
plan:
supersedes:
---

# 0049: A calm Settings view

## Intent

The Settings view shows every form open at the same time. For example, the Secrets card shows the full "Add a secret" form, and each secret can open more forms inside the list. Next to it, the Safety view holds the office hold and the limits, and the Settings icon reads as a sun. This change makes Settings the one calm place for the office: related cards sit in four named groups, the Safety content moves into the first group and the Safety view goes, a card shows its current state and a short list, a form that the person seldom uses opens in a dialog from a button, and the Settings icon becomes a gear. The change is to the screen only; every setting, rule, and limit stays as it is.

## Context

- The Settings view is a middle view (0031/FR-001, 0031/A6). Today it shows eight cards in one column: Idle sleep, Secrets, Status from CLI hooks, Worktree dependencies, Shortcuts, Terminal appearance, Office token, and Code editor. Each card has a title, one summary line, and an optional "Read more" disclosure.
- Secrets (0026) shows the store status, a reset area, one block per secret with inline grant, replace, and delete forms, and an "Add a secret" form that is always open. Terminal appearance (0038/FR-001) shows its four fields and buttons on the page. Shortcuts (0036/FR-002) shows a table of more than 10 rows.
- The navigation region has a Safety row in its bottom group (0031/FR-001, as modified by 0042/FR-001). The Safety view shows the office hold bar ("Hold office" or "Release office", and "Office record"), the "Schedules made by agents" section, and the Limits section (0007/FR-009 to 0007/FR-011, 0035). While the office is on hold, the Safety row shows "On hold". The hold shortcut holds the office without the view, and no other control opens the Safety view. The 0031 Terms table and 0031/A6 also name the Safety view; the living spec merge updates them with 0031/FR-001.
- 0040 (approved, not shipped) also changes 0031/FR-001: Organization replaces Agents and Team. Its text keeps Safety and counts 11 middle views.
- Every dialog comes from the shared dialog of 0045: a fixed header with the title and a Close button, a body that scrolls, and a footer with the actions. Office token already asks in such a dialog.

## Requirements

### ADDED

- **FR-001** The Settings view shows four groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of FR-011; "Agents" with Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement below changes them.
- **FR-002** The Secrets card shows the store status line, the reset area when the store is locked or keeps its key, the list of secrets, and an "Add secret…" button. It shows no name or value field. While the store is locked, the "Add secret…" button is disabled. With no secret saved, the card says "No secret is saved. Use Add secret to give an agent a key."
- **FR-003** "Add secret…" opens the dialog "Add a secret" with the field Name and the masked field Value, with today's hints and checks, and "Save secret" and Cancel in the footer. When the save succeeds, the dialog closes, the new secret shows in the list, and focus goes back to "Add secret…". When the server refuses, the dialog stays open, keeps the name, empties the value, and shows the failure in the dialog.
- **FR-004** Each secret has a "Replace value…" button, disabled while the store is locked as today. It opens the dialog "Replace the value of S" (S is the secret name) with the masked field "New value of S" and today's hint, and "Save new value" and Cancel in the footer. A success closes the dialog and the list shows the new version.
- **FR-005** While at least one agent holds no grant for a secret, that secret has a "Grant…" button. It opens the dialog "Grant S to an agent" with the select "Agent", which lists only the agents with no grant for S and starts on the first one, and "Grant" and Cancel in the footer. A success closes the dialog and the list shows the new grant. Each grant keeps its inline "Revoke A from S" button.
- **FR-006** Each secret has a "Delete…" button. It opens the dialog "Delete S?" whose body says "This removes S and its N grants." (N is the number of grants), with the danger action "Delete S" and Cancel in the footer. Cancel takes the first focus. A success closes the dialog, and the secret leaves the list.
- **FR-007** The "Reset…" button of the reset area opens the dialog "Reset the store?" whose body is today's reset text, which names how many secrets it removes, with the danger action "Reset the store" and Cancel in the footer. Cancel takes the first focus. After a reset, the dialog closes and the card shows the reset note as today.
- **FR-008** The accessible name of each per-secret button starts with its visible words and names the secret: "Replace value of S", "Grant S to an agent", and "Delete S".
- **FR-009** A failure of an action that starts in a dialog shows in that dialog, under the lead "The change was not made.", and the dialog stays open. A failure of a revoke shows in the Secrets card as today. While a dialog sends its action, its submit action is unavailable, so one press sends one request.
- **FR-010** Showing the Settings view, opening a dialog, and closing a dialog without its submit action send no change request to the server.
- **FR-011** The Safety group has the description "Hold the office, and the limits of agents and schedules." It shows the office hold bar with "Hold office" or "Release office" and the "Office record" button, then the "Schedules made by agents" section, then the Limits section, with today's words, states, failures, and results. No Safety view and no Safety row remain.
- **FR-012** The icon of the Settings row is a gear: an outline with 8 teeth and a hole in the center, on the same 20 by 20 grid and with the same stroke style as the other row icons. It shows no rays. The Safety icon goes with the Safety row.

### MODIFIED

- **0031/FR-001** (US2): THE SYSTEM SHALL show a navigation region with one row for each middle view, in the fixed order Office, Agents, Needs you, Tasks, Team, Templates, Temps, Schedules, and, apart at the bottom of the region, Notifications, Settings, and About (0042), each row with the view's name as text, the Agents row with the number of agents in the project choice, the Needs you row with the number of items, the Notifications row with the number of unread notifications, each number as text, and the Settings row with "On hold" as text WHILE the office is on hold; and WHEN the user activates a row, THE SYSTEM SHALL show that middle view. (modified by 0049)
- **0031/SC-001:** From the Office view, the user shows each of the 11 middle views with 1 action from the navigation region, 11 of 11 times with the keyboard and 11 of 11 times with the pointer, and each view shows its content as before. (modified by 0049)
- **0031/SC-005:** In 20 samples taken with All projects chosen while 12 agents change status and 5 items come and go, the number of agents, the number of items, and the hold state in the status bar equal those of the Agents view, the Needs you view, and the Safety group of the Settings view within 2 seconds, 20 of 20 times, and the status bar shows 0 hints for a shortcut that does not exist. (modified by 0049)
- **0033/SC-004:** At widths of 1440, 1300, 1299, 960, 959, and 360 CSS px, and at 1440 by 900 px with 200% zoom, the window shows 0 sideways scrolling and 0 clipped texts, the user reaches 11 of 11 middle views and the agent region, and 0 texts are smaller than 12 CSS px. (modified by 0049)
- **0042/FR-001** The navigation region shows an About row directly below Settings, so the bottom group is Notifications, Settings, About. The row opens the About middle view and its view tab, like every other middle view. (modified by 0049)

- **0026/FR-017** THE SYSTEM SHALL make every action of the Secrets card and its dialogs available from the keyboard (0001/FR-028), SHALL show the state of every grant and every version as text and not only as color, and SHALL confirm a delete and a reset in a dialog before it acts. (modified by 0049)
- **0026/FR-018** THE SYSTEM SHALL show every secret value field as masked input, only inside a dialog, SHALL empty it when the person saves, cancels, closes the dialog by its Close button or by Escape, or when the server refuses the value, and SHALL NOT keep a typed value in the app's saved state, its URL, its logs, or an error text. (modified by 0049)
- **0036/FR-002** Settings has a Shortcuts section. A disclosure holds the table of every action with its current keys and the button that resets every shortcut. The disclosure is closed each time the Settings view opens; its summary reads "Show all shortcuts, N changed", or "Show all shortcuts, none changed", where N is the number of actions whose keys the person changed and did not reset, a turned-off action included. In the table the person can change the keys of each action by pressing them, reset them to the default, and turn them off. The focus shortcut cannot be turned off, so a terminal always has a way out. (modified by 0049)
- **0038/FR-001** Settings has a Terminal appearance section. It shows one line that names the current look, "F, Z px, line height H, C cursor.", where F is the font family or "App monospace font" when the family is empty, Z the text size, H the line height, and C the cursor shape, and an "Edit appearance…" button. The button opens the dialog "Terminal appearance" with the fields Font family, Text size in pixels, Line height, and Cursor shape, and Save, "Reset to defaults", and Cancel in the footer. Save stores the fields and "Reset to defaults" stores the defaults: the app's monospace font, 12 px, 1.5, and a block cursor. On success the dialog closes, and the section shows the new line and "The terminal appearance was saved." On a refusal the dialog stays open and shows the failure. Cancel stores nothing, and the next opening shows the stored look. (modified by 0049)

### PRESERVED

- **PB-1:** Idle sleep, Status from CLI hooks, Worktree dependencies, and Code editor keep their controls and their Save button in the card, with today's words, rules, and results (0018/FR-001, 0024/FR-024, 0021/FR-001, 0043/FR-001 to 0043/FR-003).
- **PB-2:** Office token keeps its "Regenerate token…" button and its confirmation dialog as they are.
- **PB-3:** Every check, limit, and stored setting stays: a secret name and value (0026/FR-016), the terminal appearance values (0038/FR-002), and the shortcut rules (0036/FR-003 to 0036/FR-008). A saved appearance and a changed shortcut still apply at once (0038/FR-003, 0036/FR-006).
- **PB-4:** No secret value is ever shown or read back (0026/FR-004), and the list keeps the name, version, last change, and grants of each secret (0026/FR-001, 0026/FR-008).
- **PB-5:** Every new dialog follows the shared dialog of 0045: Tab stays inside it (0045/PB-1), Escape and the Close button do what Cancel does (0045/PB-2, 0045/FR-007), focus goes back to the control that opened it (0045/PB-3), Enter in a field submits (0045/PB-5), and the actions stay in the footer (0045/FR-001).
- **PB-6:** The office hold, its release, the office record, the agent schedule switch, and every limit keep their behavior and their checks (0007/FR-009 to 0007/FR-011, 0035). The hold shortcut still holds and releases the office from any view, and the status bar still shows the hold state.
- **PB-7:** The view and its dialogs keep 0033/FR-005 (360 CSS px width, 200% zoom, no clipped text), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark), and every state shows as text (0033/PB-5).

## Success criteria

- **SC-001** Unit tests of the appearance line give "App monospace font, 12 px, line height 1.5, block cursor." for the defaults and "Test Mono, 14 px, line height 1.2, bar cursor." for that look.
- **SC-002** Unit tests of the shortcuts summary give "none changed" for the defaults and "2 changed" for one changed and one turned-off action.
- **SC-003** An e2e test finds the headings "Safety", "Agents", "Editor and terminal", and "Security" at level 2 in that order, each card under its group, and 0 fields named Name, Value, Font family, or "New value of" in the view while no dialog is open.
- **SC-004** By the keyboard only, an e2e test moves to "Add secret…", presses Enter, types a name and a value, and presses Enter in Value: the server gets 1 save, the dialog closes, the secret shows in the list, and focus is on "Add secret…".
- **SC-005** An e2e test types a value in "Add a secret" and leaves by Cancel, by the Close button, by Escape, and after a refusal: the value field is empty in 4 of 4 cases, and after the refusal the dialog is still open with the failure inside it.
- **SC-006** E2e tests open Replace, Grant, Delete, and Reset by the keyboard: each dialog has the title of FR-004 to FR-007, Delete and Reset start with focus on Cancel, the action sends 1 request, and after Cancel focus is on the button that opened the dialog in 4 of 4 cases.
- **SC-007** An e2e test opens "Edit appearance…", sets the text size to 16, and saves: the dialog closes, the line names 16 px, and the server got the value. "Reset to defaults" shows the default line, and a text size of 40 keeps the dialog open with the failure.
- **SC-008** An e2e test finds the Shortcuts disclosure closed when the view opens (0 table rows visible), opens it by Tab and Enter, changes one shortcut, and then reads "Show all shortcuts, 1 changed".
- **SC-009** An automated accessibility check finds 0 serious or critical violations in the view and in each of the dialogs Add a secret, Replace, Grant, Delete, Reset, and Terminal appearance, in the dark and the light theme.
- **SC-010** Opening the view, and opening and closing each dialog of SC-009 by Cancel, sends 0 change requests.
- **SC-011** An e2e test finds 0 Safety rows in the navigation region and the bottom group Notifications, Settings, About. After "Hold office" in the Safety group, the Settings row reads "On hold"; after "Release office", it does not. The hold shortcut gives the same 2 results.
- **SC-012** A unit or e2e test finds that the Settings row icon is drawn on a 20 by 20 grid with the stroke width of the other row icons, as one outline with 8 teeth and one center hole, and with 0 ray strokes.

## Edge cases

- The store is locked: "Add secret…" and every "Replace value…" are disabled; "Delete…", "Reset…", and Revoke stay available.
- The secrets did not load: the card shows the load failure as today, with no list, and "Add secret…" stays available.
- After a delete, or after a grant that removes the "Grant…" button, the opener is gone: focus goes to "Add secret…", or to "Reset…" when the store is locked and that button is disabled.
- Another window deletes the secret or the agent while a dialog for it is open: the server refuses, and the failure shows in the dialog.
- The store holds 100 secrets: "Add secret…" stays available, and the server's refusal shows in the dialog.
- A double press of a submit action sends 1 request (FR-009).
- A 64-character secret name in a dialog title wraps and is not cut off (0033/FR-005).
- The office is on hold while the Settings view is closed: the Settings row reads "On hold", and the Safety group shows "Release office" when the view opens.
- 0040 ships before this change: the ship step applies the same delta to the 0040 text of 0031/FR-001 (Safety leaves the bottom group), and 0031/SC-001 and 0033/SC-004 count 10 middle views, because Organization replaces Agents and Team.
- The person closes the Shortcuts disclosure while the key recorder waits for keys: the recording stops, as Esc does (0036/FR-003).

## Assumptions

- **A1** The capability is the agent panel, because that spec owns the middle views (0031).
- **A2** The group descriptions are "How agents sleep, report their status, and share packages.", "How you open folders, how terminals look, and which keys run actions.", and "Keys that agents read, and the token of this office." The plan may adjust these words; the heading names are fixed.
- **A3** The select in the Grant dialog is named "Agent", because the dialog title already names the secret.
- **A4** The button that resets every shortcut sits inside the disclosure with the table, so that the closed card holds no action.
- **A5** The disclosure does not remember its state; it is closed each time the Settings view opens.
- **A6** "Add secret…" is disabled only while the store is locked, as "Save secret" is today. It stays available at 100 secrets, and the server refuses with the reason.
- **A7** Results are announced through the window's live region as today; this change adds no announcement.
- **A8** 0036, 0038, 0040, and 0042 are not yet in the archive. Under the spec contract, the ship step of this change waits until the ones it modifies (0036, 0038, 0042) are shipped.
- **A9** 0007 and 0035 do not name the Safety view; they say "in the desktop app" and "in the office settings", so they need no MODIFIED entry. The Safety view comes from the 0031 Terms table and 0031/FR-001.
- **A10** The Safety group comes first because the hold is the action that the person needs most at a bad moment.

## Out of scope

- A new setting, a changed check or limit, or a new server request.
- Search or filter in Settings, and a remembered state of the Shortcuts disclosure.
- Changes to the Office token card, the Idle sleep, CLI hooks, Worktree dependencies, and Code editor forms, beyond their place in a group.
- Changes to the shared dialog of 0045.
- Changes to the hold, the limits, or the agent schedule switch, and any icon other than Settings and Safety.
- Split: proposed 0049 settings calm (groups and dialogs) and a separate Safety merge with the gear icon; kept as one, because the owner added the Safety merge and the icon to this change and all of it is one screen.
