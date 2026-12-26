# Settings and About

## Intent

The person sees which version of the app runs and whether a newer release exists, and sets up the office in one calm Settings view: five named groups, with dialogs for the forms that the person seldom uses. On the first start of an empty office a setup leads the person to a working CEO. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0042-about-screen](../../changes/archive/0042-about-screen/SPEC.md)
- [0049-settings-calm](../../changes/archive/0049-settings-calm/SPEC.md)
- [0087-about-screen-cards](../../changes/archive/0087-about-screen-cards/SPEC.md)
- [0078-first-run-setup-wizard](../../changes/archive/0078-first-run-setup-wizard/SPEC.md)
- [0103-model-and-level](../../changes/archive/0103-model-and-level/SPEC.md) (modifies 0078/FR-004 only; its other entries are in [New agent form](../agent-form/SPEC.md))
- [0092-office-day-night](../../changes/archive/0092-office-day-night/SPEC.md) (modifies 0049/FR-001 only; its other entries are in [Office day and night](../office-day-night/SPEC.md))

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0049/SC-002, 0049/SC-008, 0049/A4, and 0049/A5, by 0083.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0042/FR-001 | 0049 | Change 0042, Requirements |
| 0049/FR-001 | 0071, 0083, 0073, 0092, 0078, 0099 | Change 0049, Requirements |
| 0049/FR-011 | 0074 | Change 0049, Requirements |
| 0078/FR-004 | 0103 | Change 0078, Requirements |
| 0078/FR-005, 0078/FR-007, 0078/SC-009 | 0098 | Change 0078 |

Requirements of other capabilities that a change here modified, with their final text there:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0031/FR-001 | 0042, 0049 | [Agent panel](../agent-panel/SPEC.md), Change 0031, Requirements |
| 0031/SC-001 | 0049 | [Agent panel](../agent-panel/SPEC.md), Change 0031, Success criteria |
| 0031/SC-005 | 0049 | [Agent panel](../agent-panel/SPEC.md), Change 0031, Success criteria |
| 0033/SC-004 | 0049 | [Window accessibility](../window-accessibility/SPEC.md), Change 0033, Success criteria |
| 0026/FR-017, 0026/FR-018 | 0049 | [Secrets that reach running agents](../agent-secrets/SPEC.md), Change 0026, Requirements |
| 0036/FR-002 | 0049, 0083 | [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md), Change 0036, Requirements |
| 0038/FR-001 | 0049 | [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md), Change 0038, Requirements |

Changes of other capabilities that this file names:

- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0103: [New agent form](../agent-form/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0021: [Installed packages in new agent worktrees](../worktree-dependencies/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)
- 0033, 0045: [Window accessibility](../window-accessibility/SPEC.md)
- 0035: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0036: [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md)
- 0038: [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)
- 0043: [Open with editor](../open-with-editor/SPEC.md)
- 0074: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)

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
- **0042/FR-011** Every link, and the release link of FR-005, opens in the system browser through the desktop core. The core opens only `https` addresses under `https://github.com/ahmet-cetinkaya/office-harness`, and the support page of FR-013 as the one page outside the repository; it refuses every other address. When the core refuses an address or cannot open it, the view shows the reason in text. On Linux, an opener of the system that ends with an error within 2 seconds counts as "cannot open". From the AppImage, the opener starts without the variables that the AppImage sets for its own libraries, so the default browser of the person can start. (last two sentences added after 0042)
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

This change modified 0031/FR-001. The final text is under [Change 0031](../agent-panel/SPEC.md), Requirements.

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

- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Setup guide, CEO guide, Agent language, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, the light of the office, and the colors of the app icon and the window.", with Theme, Office light, and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083, 0073, 0092, 0078, 0099)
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

## Change 0078: First-run welcome and setup wizard

### Intent

On the first start the person sees an empty Office view with a few buttons and has to know the order of the steps: pick an agent CLI, make sure it is signed in, create the first CEO agent, add a project and a team, and only then start work. A CLI that is not signed in shows up as a failed start after the person has already created agents. This change shows a welcome and a step-by-step setup on the first start of an empty office, checks the CLI before the first CEO exists, creates the first CEO (which gets the CEO guide of 0073 in its briefing), offers a first project and team and the app icon color, and then lands in the Office view. The person can skip it, leave and come back to it, will not see it again once it is done, and can open it again from Settings.

### Terms

| Term | Meaning |
|---|---|
| CEO, project, team, team lead | As defined in 0002 and 0040. |
| Setup wizard | The step-by-step setup of this change, with the steps of FR-002. |
| Welcome | The first step of the wizard. |
| Empty office | An office that has no agent, active or archived. |
| Setup state | The office's record of the wizard: not started, in progress (with the step reached), skipped, or done. |
| CLI check | The check of the CLI that the CLI step runs (FR-003): whether the program is found and, where the office knows how, whether it is signed in. |
| CEO guide that applies | The CEO guide of 0073 that the office adds to a CEO's briefing: the default guide, or the custom guide when the person saved one. |

### User stories

#### US1: A new person gets to a working CEO (Priority: P1)

**Why this priority:** It is the whole point of the change: from a first start to a CEO that runs, with a CLI that is known to work.

**Independent test:** The person starts the app against a new, empty office, presses Start setup, picks Claude Code, runs the check and sees "signed in", names the CEO and picks a folder, leaves the optional steps, presses Finish, and lands in the Office view with the CEO running. The CEO's briefing holds the CEO guide of 0073 that applies, the default guide in this test.

1. Given an empty office whose setup state is not started, When the window connects, Then the welcome shows above the Office view.
2. Given the CLI step, When the person runs the check, Then the result shows as text and the person can go on only when it is "signed in" or "cannot be checked".
3. Given the CEO step with a valid name and folder, When the person goes on, Then the CEO exists and its briefing holds the CEO guide that applies.
4. Given the last step, When the person presses Finish, Then the setup state is done and the Office view shows with the new agents.

#### US2: The person adds a first project, a team, and a look (Priority: P2)

**Why this priority:** A first project and team make the office useful at once, but they are optional, and the icon color is a taste choice.

**Independent test:** In the optional step the person enters a project name and folder and a team name and lead name, then picks the theme Dark and the icon color Plum. After Finish the Organization view shows the project, the team, and the lead under the CEO, and the app shows Dark and Plum.

1. Given the project and team step, When the person fills project and team, Then the project, the team, and its lead are created and the lead's command is the one of the CLI step.
2. Given the same step, When the person skips it, Then nothing is created.
3. Given the look step, When the person picks a palette, Then the icons and accent change at once and the choice is saved as in Settings.
4. Given the look step, When the person picks Light, Dark, or Match system in the Theme choice, Then the theme changes at once and the choice is saved as in the Theme card of Settings.

#### US3: The person skips or leaves and comes back (Priority: P2)

**Why this priority:** A person who knows the app, or who is interrupted, must not be forced through it, and must not lose work.

**Independent test:** The person gets through the CLI step, closes the app during the CEO step, and starts it again. The wizard shows at the CEO step with the CLI choice kept. The person presses Skip setup, and the wizard does not show at the next start.

1. Given a wizard in progress, When the window closes or the app restarts, Then the next start shows the same step with the values entered so far.
2. Given any step, When the person presses Skip setup, Then the wizard closes, the Office view shows, what the wizard created stays, and the wizard does not show again by itself.
3. Given a done wizard, When the app starts, Then the wizard does not show.

#### US4: The person opens the setup later (Priority: P3)

**Why this priority:** Someone who skipped, or a second person on another office, needs a way back.

**Independent test:** After Skip setup, the person opens Settings, sees "Setup guide: Skipped", presses "Continue setup", and the wizard opens at the first step that is not finished.

1. Given a skipped or in-progress setup, When the person opens Settings, Then the Setup guide card shows the state and "Continue setup".
2. Given a done setup, When the person presses "Run setup again", Then the wizard opens at the welcome and creates nothing until the person goes through the steps.

### Requirements

- **0078/FR-001** (US1, US3): WHEN the window connects to an office whose setup is in progress, or that is empty and whose setup state is not started, THE SYSTEM SHALL show the wizard above the Office view: for a setup not started, the welcome with the one-line purpose of the app and the actions "Start setup" and "Skip setup"; for a setup in progress, the step reached (FR-009); THE SYSTEM SHALL NOT show the wizard by itself while the window is not connected, while the setup state is done or skipped, or while the office has an agent and the setup is not in progress.
- **0078/FR-002** (US1, US2): THE SYSTEM SHALL order the wizard as: Welcome, CLI, CEO, Project and team (optional), Look, Done; SHALL show "Step n of 5" as text from the CLI step on, with Back on every step after the Welcome and Next on every step before Done; and SHALL name each step in a heading.
- **0078/FR-003** (US1): THE SYSTEM SHALL show in the CLI step the command presets of 0047/FR-001 with the arguments box, SHALL run the CLI check when the person presses "Check", and SHALL show one result as text: "Found and signed in"; "Found, not signed in" with the reason of 0019/FR-007, whose last step is to choose "Check again" in place of a start of the agent; "Found, sign-in cannot be checked" with why (no known check for this CLI, the command has its own arguments, a sign-in key variable is set, timed out after 5 seconds, or unclear answer, per 0019); or "Not found" with the program name; the CLI check SHALL use the rules of 0019/FR-003 to 0019/FR-010 (timeout, no input, no terminal, the login environment, the same quoted line and no other output), SHALL start no CLI session, and SHALL write no file in the CLI's own configuration (0001/FR-021); THE SYSTEM SHALL turn Next on only after a result of "Found and signed in" or "Found, sign-in cannot be checked" for the chosen command, and turn it off again when the person changes the preset or the arguments.
- **0078/FR-004** (US1): THE SYSTEM SHALL show in the CEO step a name field (default "CEO"), the working folder with the folder picker of 0041, the command of the CLI step as fixed text with the two fields of 0103/FR-001 under it, which change only the command of the CEO and neither the command nor the check result of the CLI step, and the choice "Start the CEO when setup ends" on by default; WHEN the person goes on, THE SYSTEM SHALL create the CEO with the same checks, refusal messages, and results as the new agent form (0037/FR-004, 0040/FR-004) and no briefing text of its own (its briefing is built as 0068 and 0073 say, with the CEO guide that applies); SHALL show under the start choice, as text, that the CEO may create and change projects, teams, and agents on its own while the setting "Agents may change the office structure" (0074/FR-006) is on, whether that setting is on or off now, and that the person turns it off in the Safety group of Settings; WHERE the office already has a CEO, THE SYSTEM SHALL show that CEO and offer no second CEO; and WHEN the person ends the setup with "Open the Office view" (FR-007) and the choice is on, THE SYSTEM SHALL start the CEO as any start (0001/FR-004, 0019/FR-001), and, IF that start fails, THE SYSTEM SHALL still end the setup, show the Office view, and show the agent as failed with its reason. (modified by 0103)
- **0078/FR-005** (US2): THE SYSTEM SHALL offer in the Project and team step an optional project (a name, and a folder with the folder picker) and, only after a project is entered, an optional team (a name), SHALL create the project, then the team without a lead (0002/FR-002), when the person goes on, with the checks of 0040/FR-005, and SHALL create nothing when the person presses "Skip this step". (modified by 0098)
- **0078/FR-006** (US2): THE SYSTEM SHALL show in the Look step first the Theme choice of 0083/FR-005 (Match system, Light, Dark, with the current one selected) and under it the 14 palettes of 0071/FR-001 in table order with the current one selected, SHALL apply and save a theme pick as 0083/FR-005 does and a palette pick as 0071/FR-002 does, and SHALL say as text that Match system follows the system's dark or light setting.
- **0078/FR-007** (US1): THE SYSTEM SHALL show in the Done step what the wizard made (the CEO, and the project and team if any, with a line that a lead and members are added in the Organization view or by the CEO), a line that the CEO starts with the CEO guide that applies, which the person can read and change in Settings (0073/FR-003), and the line of FR-004 about the structure setting with its state now, and the action "Open the Office view"; WHEN the person presses it, THE SYSTEM SHALL set the setup state to done, close the wizard, and show the Office view with the new agents. (modified by 0098)
- **0078/FR-008** (US3): THE SYSTEM SHALL show "Skip setup" in every step; WHEN the person presses it, THE SYSTEM SHALL set the setup state to skipped, close the wizard without asking, keep every project, team, and agent that the wizard made, start none of them (the CEO starts only at "Open the Office view", FR-004), and show the Office view; and THE SYSTEM SHALL NOT show the wizard by itself again.
- **0078/FR-009** (US3): THE SYSTEM SHALL keep the setup state in the office with the step reached and the values entered in the steps, so that WHEN the window closes, the app restarts, or the connection drops before the setup is done or skipped, the next connection to the office shows the wizard at the same step with the same values, never makes the CEO, project, team, or lead twice, and, WHEN another window finishes or skips the wizard, closes it in this window within 2 seconds.
- **0078/FR-010** (US4): THE SYSTEM SHALL show a "Setup guide" card first in the Agents group of Settings with the setup state as text (Not started, In progress at step n, Skipped, Done) and, by state, the action "Start setup", "Continue setup", or "Run setup again"; "Continue setup" SHALL open the wizard at the first step that is not finished, and "Run setup again" SHALL open it at the welcome, with the earlier values of the steps empty and without a second CEO (FR-004), without making anything until the person goes on in a step.

### Preserved behaviors

- **0078/PB-1:** The Office view is still the default middle view and still shows on the first start (0005/FR-001, 0051/PB-5); the wizard shows above it and the Office view shows when it closes.
- **0078/PB-2:** The empty-office actions (New agent, New project, Create CEO) and the new agent form keep their behavior, their checks, and their refusal messages (0040/FR-004, 0047, 0037/FR-004).
- **0078/PB-3:** The signed-in check before each start keeps its rules (0019/FR-001 to 0019/FR-011); the CLI check of the wizard starts no session and adds no rule to a start.
- **0078/PB-4:** The icon color choice and the Theme choice keep their storage, their defaults, their fallback, and their rules (0071/FR-002, 0071/FR-004, 0071/FR-005, 0083/FR-005); the Look step only gives another way to pick.
- **0078/PB-5:** No agent starts without an action of the person (0001/FR-004); the CEO starts only with the choice "Start the CEO when setup ends", which the person can turn off.
- **0078/PB-6:** The CEO of the wizard has the same role, place, and rights as a CEO that the person makes elsewhere (0002/FR-001), and its briefing is built as 0068 and 0073 say, with the CEO guide that applies.

### User experience

- **Flow:** The wizard is one large panel above the Office view, with a heading per step, the step count as text, and a footer with Back, Next, and "Skip setup" (the pattern of 0045 for its footer and its focus return). Welcome shows the one-line purpose and "Start setup" and "Skip setup". CLI shows the presets, the arguments box, "Check", and the result under it. CEO shows the name, the folder, the fixed command, the start choice, and the line about the structure setting. Project and team shows two small groups and "Skip this step". Look shows the Theme choice of 0083 and under it the palette list of 0071. Done shows the summary, the line about the structure setting, and "Open the Office view". Settings shows the Setup guide card.
- **States:**
  - Welcome; each step; a step with a refused entry (the reason as text under the field, nothing created).
  - CLI result: not checked, checking, found and signed in, found and not signed in, cannot be checked, not found (FR-003).
  - Creating (the Next action off with the text "Creating"), created, failed (the error text names the reason; nothing changed beyond what is shown as made).
  - The Setup guide card: Not started, In progress at step n, Skipped, Done.
  - Not connected: no wizard and no Setup guide card, as for Settings today (0071 not-connected row).
- **Accessibility:** every state shows as text (0001/FR-028); every control works with the keyboard alone; focus goes to the step heading when a step opens and to the control that opened the wizard when it closes; Escape closes only an open list or picker and never skips the setup; the result of the CLI check and a created or failed result are announced politely; the wizard keeps 0033/FR-005 (360 CSS px width, 200% zoom, no clipped text), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark).

### Key entities

- **Setup state:** one record per office: not started, in progress with the step reached and the values entered, skipped, or done. Identity: the one record of the office. Relation: decides whether the wizard shows (FR-001).
- **CLI check result:** the answer of FR-003 for one chosen command; not stored, shown as text.

### Success criteria

- **0078/SC-001:** In the independent test of US1, the person reaches the Office view with a CEO in the 5 steps after the Welcome (CLI, CEO, Project and team, Look, Done) or fewer, and the CEO's briefing holds the CEO guide that applies (the default guide when the person saved no custom one) in 1 of 1 runs.
- **0078/SC-002:** With test CLIs for the 4 results of FR-003 (signed in, not signed in, cannot be checked, not found), 4 of 4 show the right text, Next is on for 2 of 4 (signed in, cannot be checked) and off for 2 of 4, 0 CLI sessions start, and 0 files of the CLI's configuration change.
- **0078/SC-003:** With a test status command that never ends, the check shows "cannot be checked" with the timeout reason within 6 seconds (3 of 3), and no process of it runs 1 second later.
- **0078/SC-004:** The wizard shows by itself in 1 of 1 starts against an empty office with the state not started, and in 0 of 4 starts against an office with an agent and the setup not started, a state done, a state skipped, or no connection.
- **0078/SC-005:** After a close, a restart, and a dropped connection in the CEO step, 3 of 3 starts show the wizard at the CEO step with the entered values, and 0 duplicate agents, projects, or teams exist after the setup ends.
- **0078/SC-006:** After Skip setup on each of the 6 screens (the Welcome and the 5 steps), 6 of 6 states are skipped, what was made stays, no agent is started by the skip (6 of 6), and the wizard does not show at the next start.
- **0078/SC-007:** The Setup guide card shows the right text and the right action in 4 of 4 states, and "Run setup again" makes 0 agents before the person goes on in a step.
- **0078/SC-008:** The CEO step refuses an empty name, a name that exists (ignoring case), a name over 64 characters, and a folder that is not an absolute path (4 of 4) with the reason as text and creates nothing.
- **0078/SC-009:** A project and team made in the Project and team step show in the Organization view with the text "no lead" in 1 of 1 runs, and with Skip this step 0 are made. (modified by 0098)
- **0078/SC-010:** All screens work by keyboard alone and at 360 CSS px width and 200% zoom with no clipped text (6 of 6 screens: the Welcome and the 5 steps), checked by hand once on Linux.
- **0078/SC-011:** The CEO step and the Done step each show the text about the structure setting with its state (on or off) in 2 of 2 screens, in 1 of 1 run with the setting on and 1 of 1 run with it off.

### Edge cases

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

### Assumptions

- **0078/A1:** "Empty office" means no agent at all, active or archived, so an office that someone filled before, or imported (0061), never shows the wizard by itself.
- **0078/A2:** The setup state lives with the office, not with the app on this machine, so every window and every restart sees the same state, and a different office has its own.
- **0078/A3:** "Skippable and resumable" means two things: Skip setup closes the wizard for good unless the person opens it from Settings, and leaving it any other way (closing the window, quitting the app, a dropped connection) keeps it open at the same step for the next start. The owner may overturn this reading.
- **0078/A4:** The owner's "theme" means the look of the app: the Theme choice of 0083/FR-005 (Match system, Light, Dark) and the icon color palette (0071). The Look step offers both, with the same storage and rules as their cards in Settings, and adds no new look setting. Decided on the owner's behalf, owner may overturn.
- **0078/A5:** The CEO step makes the CEO but gives it no text of its own: the CEO guide comes from 0073/FR-001, so the wizard changes nothing when the default guide changes, and a custom guide that the person saved earlier applies to this CEO as to every CEO.
- **0078/A9:** The wizard tells the person about the structure setting of 0074 and does not offer to change it: the setting stays in the Safety group of Settings, and the default "on" of 0074/A1 is the owner's decision.
- **0078/A6:** A team in the wizard needs a project, because a lead needs a working folder or a project (0037/FR-004), and the lead uses the command of the CLI step. The team's later growth is the CEO's or the person's job.
- **0078/A7:** The CLI check reuses the status commands, the timeout, and the quoting of 0019; it adds no new CLI and no rule for starts.
- **0078/A8:** The CEO starts at the end of the setup by default, because the person came to use it; the person can turn the start off in the CEO step.

### Out of scope

- A tour of the app after the setup, tooltips, and sample data.
- Installing a CLI or signing the person in to it (the person signs in in their own terminal).
- Secrets, schedules, holds, and the office settings of Safety.
- More than one project, team, or CEO in the wizard.
- Setup for a remote or second office.

### Notes from Deviations

- **Deviation 1 (US2, FR-006):** the independent test of US2 names the palette Plum. The palette table of 0071 no longer has it, so the test uses Nord. The step shows the 14 palettes of the table as it is.
- **Deviation 2 (FR-010):** a setup that is in progress at the Welcome has no step number, so the card says "In progress at the welcome".
- **Deviation 3 (FR-007, A5):** since 0079 the CEO guide is the default system prompt of a CEO and the first text of its briefing. The line of the Done step stays true: it names the guide, default or custom, that a new CEO starts with.
- **Deviation 4 (FR-008):** "Skip setup" while Next creates something keeps what that request makes; no further request follows, so a project can be made without its team.
- **Deviation 5 (FR-004):** when the CEO runs already, the CEO step says so in place of the start choice, and the end of the setup sends no start.
- **Deviation 6 (SC-010, FR-003), a gap:** the checks by hand of the keyboard alone, of 200 percent zoom, and of a real CLI, signed in and signed out, did not run before the ship. The browser tests and a run of the built app with a stand-in CLI cover the rest; the steps for the owner are in the QA report of the change.
- **Deviation 7 (FR-003):** the not-signed-in reason of 0019/FR-007 ends with "then start the agent again". No agent exists at this step, so the setup says "then choose "Check again"". A start keeps its text.

Each was decided on the owner's behalf; the owner may overturn it.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0042-about-screen - 2026-12-17 - new capability; 0042 named `agent-panel`, which was at its size limit; modified 0031/FR-001
- 0049-settings-calm - 2026-12-17 - new capability, with 0042; 0049 named `agent-panel`; modified 0031/FR-001, 0031/SC-001, 0031/SC-005, 0033/SC-004, 0026/FR-017, 0026/FR-018, 0036/FR-002, 0038/FR-001, and 0042/FR-001
- 0071-icon-color-preference - 2026-12-17 - modified 0049/FR-001; its own requirements are in [App appearance](../app-appearance/SPEC.md)
- 0074-ceo-office-control - 2026-12-18
- 0083-theme-palettes-and-mode - 2026-12-20 - modified 0049/FR-001; removed 0049/SC-002, 0049/SC-008, 0049/A4, and 0049/A5; its own requirements are in [App appearance](../app-appearance/SPEC.md)
- 0087-about-screen-cards - 2026-12-20
- 0092-office-day-night - 2026-12-20 - modified 0049/FR-001; its own requirements are in [Office day and night](../office-day-night/SPEC.md)
- 0073-ceo-office-guide - 2026-12-21 - modified 0049/FR-001; its own requirements are in [Agent briefing](../agent-briefing/SPEC.md)
- 0078-first-run-setup-wizard - 2026-12-22 - modified 0049/FR-001
- 0098-simple-create-dialogs - 2026-12-23 - modified 0078/FR-005, 0078/FR-007, and 0078/SC-009; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0099-agent-language - 2026-12-23 - modified 0049/FR-001; its own requirements are in [Agent briefing](../agent-briefing/SPEC.md)
- 0103-model-and-level - 2026-12-23 - modified 0078/FR-004; its own requirements are in [New agent form](../agent-form/SPEC.md)
