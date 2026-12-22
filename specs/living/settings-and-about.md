# Settings and About

## Intent

The person sees which version of the app runs and whether a newer release exists, and sets up the office in one calm Settings view: five named groups, with dialogs for the forms that the person seldom uses. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0042-about-screen](../changes/archive/0042-about-screen/SPEC.md)
- [0049-settings-calm](../changes/archive/0049-settings-calm/SPEC.md)
- [0087-about-screen-cards](../changes/archive/0087-about-screen-cards/SPEC.md)
- [0092-office-day-night](../changes/archive/0092-office-day-night/SPEC.md) (modifies 0049/FR-001 only; its other entries are in [Office isometric](office-isometric.md))

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0049/SC-002, 0049/SC-008, 0049/A4, and 0049/A5, by 0083.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0042/FR-001 | 0049 | Change 0042, Requirements |
| 0049/FR-001 | 0071, 0083, 0073, 0092 | Change 0049, Requirements |
| 0049/FR-011 | 0074 | Change 0049, Requirements |

Requirements of other capabilities that a change here modified, with their final text there:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0031/FR-001 | 0042, 0049 | [Agent panel](agent-panel.md), Change 0031, Requirements |
| 0031/SC-001 | 0049 | [Agent panel](agent-panel.md), Change 0031, Success criteria |
| 0031/SC-005 | 0049 | [Agent panel](agent-panel.md), Change 0031, Success criteria |
| 0033/SC-004 | 0049 | [Window accessibility](window-accessibility.md), Change 0033, Success criteria |
| 0026/FR-017, 0026/FR-018 | 0049 | [Secrets that reach running agents](agent-secrets.md), Change 0026, Requirements |
| 0036/FR-002 | 0049, 0083 | [Keyboard shortcuts](keyboard-shortcuts.md), Change 0036, Requirements |
| 0038/FR-001 | 0049 | [Terminal appearance and text-edit keys](terminal-appearance.md), Change 0038, Requirements |

Changes of other capabilities that this file names:

- 0007: [Hold switch and agent action limits](hold-and-limits.md)
- 0018: [Idle sleep](idle-sleep.md)
- 0021: [Installed packages in new agent worktrees](worktree-dependencies.md)
- 0024: [Exact agent status from CLI hooks](agent-status.md)
- 0026: [Secrets that reach running agents](agent-secrets.md)
- 0031: [Agent panel](agent-panel.md)
- 0033, 0045: [Window accessibility](window-accessibility.md)
- 0035: [Scheduled directives](scheduled-directives.md)
- 0036: [Keyboard shortcuts](keyboard-shortcuts.md)
- 0038: [Terminal appearance and text-edit keys](terminal-appearance.md)
- 0040: [Organization view](organization-view.md)
- 0043: [Open with editor](open-with-editor.md)
- 0074: [Agent hierarchy and directives](agent-hierarchy.md)

## Change 0042: About view with an update check

### Intent

The app does not show which version runs, where its source and help are, or whether a newer release exists. This change adds an About view that shows the app's identity and version, links to the project pages, and checks for a newer release only when the person looks at the view.

### Context

- 0031/FR-001 fixes the navigation rows; Notifications, Safety, and Settings sit apart at the bottom. This change adds About as the last row of that group, so 0031/FR-001 and 0031/SC-001 (11 middle views) change (Deviations).
- The README says the app sends no office data to an outside service, and PRD NFR-02 ruled out an update check. Today the window can connect to no outside address. The update check is the only outside request, and it sends no office data (Deviations).
- The build sets the version of the desktop app. The view reads that value; it does not keep its own copy.

### Requirements

- **0042/FR-001** The navigation region shows an About row directly below Settings, so the bottom group is Notifications, Settings, About. The row opens the About middle view and its view tab, like every other middle view. (modified by 0049)
- **0042/FR-002** The About view shows the same app icon as the navigation header (the stepped OH building in the colors of the icon color choice, 0071), the name `office-harness`, the tagline "A self-hosted control room for AI agent CLIs.", and the running version that the build sets.
- **0042/FR-003** Each time the About view opens, it runs one quiet update check: no dialog and no system notification. A "Check for updates" button runs the check again. While a check runs, the button does not start a second check.
- **0042/FR-004** The check asks for the latest published release at `https://api.github.com/repos/ahmet-cetinkaya/office-harness/releases/latest`. A draft or a pre-release is never the latest release.
- **0042/FR-005** The view shows one of these states as text: "Checking"; "Up to date"; "Version X is available", with a link to that release page; "Check failed", with the reason and the button to try again.
- **0042/FR-006** The view shows "Up to date" when the release version is equal to or lower than the running version, and when the repository has no release (HTTP 404).
- **0042/FR-007** The view shows "Check failed" when the device is offline, when no answer comes in 10 seconds, on any other HTTP error, when the answer cannot be read, and when the release tag is not a version.
- **0042/FR-008** Version compare follows semantic versioning precedence, pre-release identifiers included. The app ignores a leading `v` in the release tag and ignores build metadata (`+` and the text after it).
- **0042/FR-009** Screen readers get each check result as a polite announcement.
- **0042/FR-010** The view has these links: Repository, Issues, Releases, License (the `LICENSE` file on `main`, AGPL-3.0-or-later), Documentation (the `docs` folder on `main`), and Support the project (`https://ahmetcetinkaya.me/donate/`, FR-013).
- **0042/FR-011** Every link, and the release link of FR-005, opens in the system browser through the desktop core. The core opens only `https` addresses under `https://github.com/ahmet-cetinkaya/office-harness`, and the support page of FR-013 as the one page outside the repository; it refuses every other address. When the core refuses an address or cannot open it, the view shows the reason in text.
- **0042/FR-012** The update check is the only network request of the view, and it goes only to the address of FR-004. The window allows that one outside address and no other. The request carries no token, no telemetry, and no identifier beyond what a browser request sends. No check runs while the view is closed.
- **0042/FR-013** The navigation region shows a small "Support the project" link below the bottom group, and the About view lists the same link. Both open exactly `https://ahmetcetinkaya.me/donate/` in the system browser through the desktop core, and no other path or query on that host opens. The link is a real link that the keyboard reaches; where the region shows icons, a heart icon stands for it and the words stay as its accessible name. When the core cannot open the page, the navigation shows the reason in text beside the link. (added after 0042)

### Success criteria

- **0042/SC-001** Unit tests for the version compare pass for this order: `1.0.0-alpha` < `1.0.0-alpha.1` < `1.0.0-alpha.beta` < `1.0.0-beta` < `1.0.0-beta.2` < `1.0.0-beta.11` < `1.0.0-rc.1` < `1.0.0`. They also show that `v1.2.3` equals `1.2.3`, that `1.2.3+build.5` equals `1.2.3`, and that a tag that is not a version is refused.
- **0042/SC-002** An e2e test finds the About row directly below Settings as the last row of the bottom group, and the row opens the About view.
- **0042/SC-003** An e2e test finds the name, the tagline, and the version that the build set in the About view.
- **0042/SC-004** With a mocked release answer, e2e tests show each state: up to date, a newer version with the right release link, no release (404), and check failed (offline).
- **0042/SC-005** An e2e test activates each link and the release link, and the core gets a request to open the right address.
- **0042/SC-006** The About view has no serious or critical axe violation, in each update state.

### Edge cases

- The running build is newer than the latest release (a local or development build): the view shows "Up to date".
- The person presses the button many times during a check: only one request goes out.
- The person closes the view during a check: the result is dropped, and no check runs until the view opens again.
- The release answer names a page outside the allowed address: the core refuses it, and the view shows the reason.

### Assumptions

- **0042/A1** "Up to date" covers the no-release case and the newer-build case, so the person sees no error when nothing needs action.
- **0042/A2** The state labels in FR-005 are the meaning, not fixed wording; the plan may adjust the words.
- **0042/A3** Each opening of the view runs a check, also when a view tab for About is already open and the person shows it again. The check has no cache.
- **0042/A4** The release link uses the release page address from the answer, and FR-011 applies to it like every other link.
- **0042/A5** The capability is the agent panel, because that spec owns the navigation region and the middle views.

### Out of scope

- Downloading or installing an update, and automatic updates.
- Update notices outside the About view.
- A choice to get pre-releases.
- Release notes in the view.

This change modified 0031/FR-001. The final text is under [Change 0031](agent-panel.md), Requirements.

### Notes from Deviations

- 0031/FR-001 fixed the bottom group as Notifications, Safety, and Settings. This change adds About after Settings. 0031/SC-001 counts 12 middle views after this change.
- PRD NFR-02 ruled out any update check. This change allows the one check of FR-003 to FR-007, only while the About view is open; PRD NFR-02 and decision D-13 now say so. 0031/PB-8 (no request outside the local preview) keeps true for every other view.

## Change 0049: A calm Settings view

### Intent

The Settings view shows every form open at the same time. For example, the Secrets card shows the full "Add a secret" form, and each secret can open more forms inside the list. Next to it, the Safety view holds the office hold and the limits, and the Settings icon reads as a sun. This change makes Settings the one calm place for the office: related cards sit in five named groups, the Safety content moves into the first group and the Safety view goes, a card shows its current state and a short list, a form that the person seldom uses opens in a dialog from a button, and the Settings icon becomes a gear. The change is to the screen only; every setting, rule, and limit stays as it is.

### Context

- The Settings view is a middle view (0031/FR-001, 0031/A6). Today it shows eight cards in one column: Idle sleep, Secrets, Status from CLI hooks, Worktree dependencies, Shortcuts, Terminal appearance, Office token, and Code editor. Each card has a title, one summary line, and an optional "Read more" disclosure.
- Secrets (0026) shows the store status, a reset area, one block per secret with inline grant, replace, and delete forms, and an "Add a secret" form that is always open. Terminal appearance (0038/FR-001) shows its four fields and buttons on the page. Shortcuts (0036/FR-002) shows a table of more than 10 rows.
- The navigation region has a Safety row in its bottom group (0031/FR-001, as modified by 0042/FR-001). The Safety view shows the office hold bar ("Hold office" or "Release office", and "Office record"), the "Schedules made by agents" section, and the Limits section (0007/FR-009 to 0007/FR-011, 0035). While the office is on hold, the Safety row shows "On hold". The hold shortcut holds the office without the view, and no other control opens the Safety view. The 0031 Terms table and 0031/A6 also name the Safety view; the living spec merge updates them with 0031/FR-001.
- 0040 (approved, not shipped) also changes 0031/FR-001: Organization replaces Agents and Team. Its text keeps Safety and counts 11 middle views.
- Every dialog comes from the shared dialog of 0045: a fixed header with the title and a Close button, a body that scrolls, and a footer with the actions. Office token already asks in such a dialog.

### Requirements

- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with CEO guide, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, the light of the office, and the colors of the app icon and the window.", with Theme, Office light, and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083, 0073, 0092)
- **0049/FR-002** The Secrets card shows the store status line, the reset area when the store is locked or keeps its key, the list of secrets, and an "Add secret…" button. It shows no name or value field. While the store is locked, the "Add secret…" button is disabled. With no secret saved, the card says "No secret is saved. Use Add secret to give an agent a key."
- **0049/FR-003** "Add secret…" opens the dialog "Add a secret" with the field Name and the masked field Value, with today's hints and checks, and "Save secret" and Cancel in the footer. When the save succeeds, the dialog closes, the new secret shows in the list, and focus goes back to "Add secret…". When the server refuses, the dialog stays open, keeps the name, empties the value, and shows the failure in the dialog.
- **0049/FR-004** Each secret has a "Replace value…" button, disabled while the store is locked as today. It opens the dialog "Replace the value of S" (S is the secret name) with the masked field "New value of S" and today's hint, and "Save new value" and Cancel in the footer. A success closes the dialog and the list shows the new version.
- **0049/FR-005** While at least one agent holds no grant for a secret, that secret has a "Grant…" button. It opens the dialog "Grant S to an agent" with the select "Agent", which lists only the agents with no grant for S and starts on the first one, and "Grant" and Cancel in the footer. A success closes the dialog and the list shows the new grant. Each grant keeps its inline "Revoke A from S" button.
- **0049/FR-006** Each secret has a "Delete…" button. It opens the dialog "Delete S?" whose body says "This removes S and its N grants." (N is the number of grants), with the danger action "Delete S" and Cancel in the footer. Cancel takes the first focus. A success closes the dialog, and the secret leaves the list.
- **0049/FR-007** The "Reset…" button of the reset area opens the dialog "Reset the store?" whose body is today's reset text, which names how many secrets it removes, with the danger action "Reset the store" and Cancel in the footer. Cancel takes the first focus. After a reset, the dialog closes and the card shows the reset note as today.
- **0049/FR-008** The accessible name of each per-secret button starts with its visible words and names the secret: "Replace value of S", "Grant S to an agent", and "Delete S".
- **0049/FR-009** A failure of an action that starts in a dialog shows in that dialog, under the lead "The change was not made.", and the dialog stays open. A failure of a revoke shows in the Secrets card as today. While a dialog sends its action, its submit action is unavailable, so one press sends one request.
- **0049/FR-010** Showing the Settings view, opening a dialog, and closing a dialog without its submit action send no change request to the server.
- **0049/FR-011** The Safety group has the description "Hold the office, and the limits of agents and schedules." It shows the office hold bar with "Hold office" or "Release office" and the "Office record" button, then the "Schedules made by agents" section, then the Limits section, with today's words, states, failures, and results, and, by 0074, the switch "Agents may change the office structure" with its state as text and one line that says what it allows, directly after the switch "Agents may edit agent definitions". No Safety view and no Safety row remain. (modified by 0074)
- **0049/FR-012** The icon of the Settings row is a gear: an outline with 8 teeth and a hole in the center, on the same 20 by 20 grid and with the same stroke style as the other row icons. It shows no rays. The Safety icon goes with the Safety row.

### Preserved behaviors

- **0049/PB-1:** Idle sleep, Status from CLI hooks, Worktree dependencies, and Code editor keep their controls and their Save button in the card, with today's words, rules, and results (0018/FR-001, 0024/FR-024, 0021/FR-001, 0043/FR-001 to 0043/FR-003).
- **0049/PB-2:** Office token keeps its "Regenerate token…" button and its confirmation dialog as they are.
- **0049/PB-3:** Every check, limit, and stored setting stays: a secret name and value (0026/FR-016), the terminal appearance values (0038/FR-002), and the shortcut rules (0036/FR-003 to 0036/FR-008). A saved appearance and a changed shortcut still apply at once (0038/FR-003, 0036/FR-006).
- **0049/PB-4:** No secret value is ever shown or read back (0026/FR-004), and the list keeps the name, version, last change, and grants of each secret (0026/FR-001, 0026/FR-008).
- **0049/PB-5:** Every new dialog follows the shared dialog of 0045: Tab stays inside it (0045/PB-1), Escape and the Close button do what Cancel does (0045/PB-2, 0045/FR-007), focus goes back to the control that opened it (0045/PB-3), Enter in a field submits (0045/PB-5), and the actions stay in the footer (0045/FR-001).
- **0049/PB-6:** The office hold, its release, the office record, the agent schedule switch, and every limit keep their behavior and their checks (0007/FR-009 to 0007/FR-011, 0035). The hold shortcut still holds and releases the office from any view, and the status bar still shows the hold state.
- **0049/PB-7:** The view and its dialogs keep 0033/FR-005 (360 CSS px width, 200% zoom, no clipped text), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark), and every state shows as text (0033/PB-5).

### Success criteria

- **0049/SC-001** Unit tests of the appearance line give "App monospace font, 12 px, line height 1.5, block cursor." for the defaults and "Test Mono, 14 px, line height 1.2, bar cursor." for that look.
- **0049/SC-003** An e2e test finds the headings "Safety", "Agents", "Editor and terminal", and "Security" at level 2 in that order, each card under its group, and 0 fields named Name, Value, Font family, or "New value of" in the view while no dialog is open.
- **0049/SC-004** By the keyboard only, an e2e test moves to "Add secret…", presses Enter, types a name and a value, and presses Enter in Value: the server gets 1 save, the dialog closes, the secret shows in the list, and focus is on "Add secret…".
- **0049/SC-005** An e2e test types a value in "Add a secret" and leaves by Cancel, by the Close button, by Escape, and after a refusal: the value field is empty in 4 of 4 cases, and after the refusal the dialog is still open with the failure inside it.
- **0049/SC-006** E2e tests open Replace, Grant, Delete, and Reset by the keyboard: each dialog has the title of FR-004 to FR-007, Delete and Reset start with focus on Cancel, the action sends 1 request, and after Cancel focus is on the button that opened the dialog in 4 of 4 cases.
- **0049/SC-007** An e2e test opens "Edit appearance…", sets the text size to 16, and saves: the dialog closes, the line names 16 px, and the server got the value. "Reset to defaults" shows the default line, and a text size of 40 keeps the dialog open with the failure.
- **0049/SC-009** An automated accessibility check finds 0 serious or critical violations in the view and in each of the dialogs Add a secret, Replace, Grant, Delete, Reset, and Terminal appearance, in the dark and the light theme.
- **0049/SC-010** Opening the view, and opening and closing each dialog of SC-009 by Cancel, sends 0 change requests.
- **0049/SC-011** An e2e test finds 0 Safety rows in the navigation region and the bottom group Notifications, Settings, About. After "Hold office" in the Safety group, the Settings row reads "On hold"; after "Release office", it does not. The hold shortcut gives the same 2 results.
- **0049/SC-012** A unit or e2e test finds that the Settings row icon is drawn on a 20 by 20 grid with the stroke width of the other row icons, as one outline with 8 teeth and one center hole, and with 0 ray strokes.

### Edge cases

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

### Assumptions

- **0049/A1** The capability is the agent panel, because that spec owns the middle views (0031).
- **0049/A2** The group descriptions are "How agents sleep, report their status, and share packages.", "How you open folders, how terminals look, and which keys run actions.", and "Keys that agents read, and the token of this office." The plan may adjust these words; the heading names are fixed.
- **0049/A3** The select in the Grant dialog is named "Agent", because the dialog title already names the secret.
- **0049/A6** "Add secret…" is disabled only while the store is locked, as "Save secret" is today. It stays available at 100 secrets, and the server refuses with the reason.
- **0049/A7** Results are announced through the window's live region as today; this change adds no announcement.
- **0049/A8** 0036, 0038, 0040, and 0042 are not yet in the archive. Under the spec contract, the ship step of this change waits until the ones it modifies (0036, 0038, 0042) are shipped.
- **0049/A9** 0007 and 0035 do not name the Safety view; they say "in the desktop app" and "in the office settings", so they need no MODIFIED entry. The Safety view comes from the 0031 Terms table and 0031/FR-001.
- **0049/A10** The Safety group comes first because the hold is the action that the person needs most at a bad moment.

### Out of scope

- A new setting, a changed check or limit, or a new server request.
- Search or filter in Settings, and a remembered state of the Shortcuts disclosure.
- Changes to the Office token card, the Idle sleep, CLI hooks, Worktree dependencies, and Code editor forms, beyond their place in a group.
- Changes to the shared dialog of 0045.
- Changes to the hold, the limits, or the agent schedule switch, and any icon other than Settings and Safety.
- Split: proposed 0049 settings calm (groups and dialogs) and a separate Safety merge with the gear icon; kept as one, because the owner added the Safety merge and the icon to this change and all of it is one screen.

This change modified 0031/FR-001, 0031/SC-001, 0031/SC-005, 0033/SC-004, 0026/FR-017, 0026/FR-018, 0036/FR-002, 0038/FR-001, and 0042/FR-001, and the Terms entry "Middle view" and 0031/A6 of Change 0031. The final text of each is under the change that owns its id (see the table at the top).

## Change 0087: About screen with a centered header and cards

### Intent

The owner wants the About view to look finished. Today the app icon, the name, the tagline, and the version sit in a small row at the left, and the project links are a line of underlined words. This change puts the identity in a larger header at the center of the view, keeps the update check and the links in their own cards below it, and shows each link as a button with an icon.

### Requirements

- **0087/FR-001**: THE SYSTEM SHALL show, at the top of the About view and centered in it, the app icon on its tile at a larger size than the navigation icon, the name `office-harness`, the tagline, and the running version, one under the other.
- **0087/FR-002**: THE SYSTEM SHALL show, under the header, an "Updates" card with the update state and the "Check for updates" button, and a "Links" card with the project links of 0042/FR-010, each card with a title and a one-line summary like a Settings card.
- **0087/FR-003**: THE SYSTEM SHALL show each project link, and the release link of 0042/FR-005, as a button with a border and a fill, with an icon beside its words; the words stay its accessible name, and it stays a link for assistive tech.

### Preserved behaviors

- **0087/PB-1:** Every behavior of 0042/FR-002 to 0042/FR-013 stays: one quiet check each time the view opens, the states and their announcement, the button that does not start a second check, the links that open in the system browser through the desktop core, and the reason in text when a link does not open.
- **0087/PB-2:** The links keep their words, their order, and their addresses, "Support the project" included.
- **0087/PB-3:** The navigation region, its icon, and its support link do not change.

### Success criteria

- **0087/SC-001:** An e2e test finds the icon, the name, the tagline, and the version centered in the view: the middle of each is within 2 px of the middle of the view's content.
- **0087/SC-002:** An e2e test finds the six project links in the "Links" card, each with a visible border and an icon that assistive tech does not read, and the release link in the "Updates" card.
- **0087/SC-003:** The e2e tests of 0042/SC-002 to 0042/SC-006 pass without change to what they check.

### Edge cases

- A narrow window: the header stays centered and the link buttons wrap to more rows; no text is cut.
- A long version text, such as a pre-release with build data: it wraps under the tagline and stays readable.

### Assumptions

- **0087/A1** "Buttons" means the look of a button. A control that opens a page stays a link (0042/FR-013 asks for a real link), so the keyboard, a middle click, and screen readers treat it as before.
- **0087/A2** The view uses the button and card look that the app already has; it adds no new color.

### Out of scope

- A new link, a changelog, or release notes in the view.
- The look of the navigation support link.

### Clarifications

- Q: Do the link buttons become `button` controls? → A: No: they look like buttons and stay links (A1). Decided for the owner, 2026-12-20.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0042-about-screen - 2026-12-17 - new capability; 0042 named `agent-panel`, which was at its size limit; modified 0031/FR-001
- 0049-settings-calm - 2026-12-17 - new capability, with 0042; 0049 named `agent-panel`; modified 0031/FR-001, 0031/SC-001, 0031/SC-005, 0033/SC-004, 0026/FR-017, 0026/FR-018, 0036/FR-002, 0038/FR-001, and 0042/FR-001
- 0071-icon-color-preference - 2026-12-17 - modified 0049/FR-001; its own requirements are in [App appearance](app-appearance.md)
- 0074-ceo-office-control - 2026-12-18
- 0083-theme-palettes-and-mode - 2026-12-20 - modified 0049/FR-001; removed 0049/SC-002, 0049/SC-008, 0049/A4, and 0049/A5; its own requirements are in [App appearance](app-appearance.md)
- 0087-about-screen-cards - 2026-12-20
- 0092-office-day-night - 2026-12-20 - modified 0049/FR-001; its own requirements are in [Office isometric](office-isometric.md)
- 0073-ceo-office-guide - 2026-12-21 - modified 0049/FR-001; its own requirements are in [Agent briefing](agent-briefing.md)
