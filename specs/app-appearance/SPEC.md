# App appearance

## Intent

The person picks how the app looks where the look is a matter of taste: the color of the app icon and of the accent of the window. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0071-icon-color-preference](../changes/archive/0071-icon-color-preference/SPEC.md), with its [plan](../changes/archive/0071-icon-color-preference/PLAN.md) and [QA report](../changes/archive/0071-icon-color-preference/qa-report.md). The user stories US1 to US3 that the requirements cite are in that spec.

## How to read this file

- An id such as `0071/FR-002` names the requirement `FR-002` of change 0071.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-002`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: none.

Requirements of other capabilities that 0071 modified, with their final text:

| Requirement | Final text is under |
| --- | --- |
| 0049/FR-001 | This file, "Change 0049 as 0071 modified it", until change 0049 merges into [Agent panel](../agent-panel/SPEC.md) |

## Change 0071: App icon color preference

### Intent

The desktop app has one icon color today: the stepped OH building in teal on a navy tile. Some people run several tools with similar icons, or want the app to match the editor theme they use every day, and want to pick the color themselves. This change lets the person pick the app icon color in Settings from a fixed list of 14 palettes. The window icon, the macOS Dock icon, and the accent color of the app change at once and stay changed after a restart. The icon of the installed app cannot change while the app runs, so it stays teal, and Settings says so in one sentence.

### Terms

| Term | Meaning |
|---|---|
| Palette | One named set of four icon colors from the Palette table: tile, roof, front wall, side wall. |
| Icon color choice | The palette that the person picked, or Teal and navy when no valid choice is saved. |
| Window icon | The icon of the open window. On Windows: the title bar, Alt+Tab, and a taskbar button that is not pinned. On Linux: the switcher and the taskbar, where the desktop uses the window's own icon. macOS has no window icon; the Dock icon and the Cmd+Tab icon take its place while the app runs. |
| Running icons | The icons that the app can change while it runs: the window icon, the macOS Dock and Cmd+Tab icon while the app runs, and a tray icon where the app shows one. |
| Installed app icon | The icon that the system shows from the installed app: launcher, file manager, pinned shortcut, pinned Windows taskbar item, pinned Dock item while the app does not run, and installer. It is always the teal icon. |
| Accent elements | Every element that shows the blue today, for example primary buttons, switches that are on, checkboxes, the selected desk, selected items in lists, the selected file-browser tab, selected choice chips, the key recorder box of Shortcuts, and primary links; and three elements that show amber today without meaning attention: the app mark (navigation header and About view), the underline of a pressed button, and the stripe of the selected organization row. |
| Attention signals | The needs-you counts and texts, the needs-you banner stripe, the waiting-for-input status, the needs-you badge and dashed ring of a desk, the office hold bar, the "On hold" text and icon of the Settings navigation row, and the sweep text of the status bar. |

#### Palette table

Order, ids, and display names are fixed. Hue, saturation, and lightness below are HSL. Values marked "derived" are not in the theme's own palette: they are the front wall at 62% of its HSL lightness. Editor theme palettes use the dark variant of the theme and borrow only its colors; no logo shows.

| # | id | Display name | Tile | Roof | Front wall | Side wall |
|---|---|---|---|---|---|---|
| 1 | `teal-navy` | Teal and navy (default) | `#0C1929` | `#FFFFFF` | `#22AAA3` | `#105A61` |
| 2 | `amber-indigo` | Amber and indigo | `#1B1E35` | `#FAF9F5` | `#E98B2F` | `#A85A17` |
| 3 | `mint-charcoal` | Mint and charcoal | `#1C1D1F` | `#DBF6E2` | `#77D39A` | `#49A973` |
| 4 | `electric-blue` | Electric blue | `#0B1020` | `#FFFFFF` | `#3B82F6` | `#1D4ED8` |
| 5 | `grey` | Grey | `#111111` | `#FFFFFF` | `#9CA3AF` | `#4B5563` |
| 6 | `gold-black` | Gold and black | `#0A0A0A` | `#FFF8E1` | `#F2B705` | `#B07C00` |
| 7 | `catppuccin-mocha` | Catppuccin Mocha | `#1E1E2E` | `#CDD6F4` | `#F5C2E7` | `#F38BA8` |
| 8 | `dracula` | Dracula | `#282A36` | `#F8F8F2` | `#BD93F9` | `#6272A4` |
| 9 | `github-dark` | Dark (GitHub style) | `#0D1117` | `#E6EDF3` | `#3FB950` | `#238636` |
| 10 | `monokai` | Monokai | `#272822` | `#F8F8F2` | `#F92672` | `#AD0541` (derived) |
| 11 | `nord` | Nord | `#2E3440` | `#ECEFF4` | `#88C0D0` | `#5E81AC` |
| 12 | `one-dark` | One Dark | `#282C34` | `#ABB2BF` | `#61AFEF` | `#1371BD` (derived) |
| 13 | `solarized-dark` | Solarized Dark | `#002B36` | `#FDF6E3` | `#B58900` | `#705500` (derived) |
| 14 | `tokyo-night` | Tokyo Night | `#1A1B26` | `#C0CAF5` | `#7AA2F7` | `#3D59A1` |

The shape is the stepped OH building of the current app icon in every palette. The accent of a palette is its front wall color, with its HSL lightness set per theme only as far as FR-008 needs; Grey keeps its blue tint (hue about 220).

### Requirements

- **0071/FR-001** (US1): THE SYSTEM SHALL show in the Settings view an "App icon color" card with a summary line, the sentence "The installed app keeps the teal icon in your launcher, file manager, pinned shortcuts, and installer.", a single-choice list of the 14 palettes of the Palette table in table order, each option with its display name as text and a preview of the app icon, at least 24 CSS px wide, in the palette's four colors, the current icon color choice selected, a "Reset to default" button, and a "Read more" text that says the window and, on macOS, the Dock show the color while the app runs, that some desktops show the installed teal icon for the open window, and that signs that something needs you keep their own color.
- **0071/FR-002** (US1): WHEN the person selects a palette that is not the current choice, THE SYSTEM SHALL, within 1 second and without a restart, show every running icon and the accent elements in that palette, with the macOS Dock icon at the size and margins of the installed icon, and save the choice; WHEN the person selects the current choice, THE SYSTEM SHALL change nothing and announce no live-region message.
- **0071/FR-003** (US1): THE SYSTEM SHALL give the palette list one stop in the Tab order; SHALL select the next option with Right or Down and the previous option with Left or Up, in table order whatever the row layout, wrapping from the last option to the first and from the first to the last, with focus and selection moving together; SHALL show the focus mark of 0033/FR-008 on the focused option; and SHALL give assistive technology the group name "App icon color" and, for each option, its display name, its position out of 14, and its selected state, with the previews hidden from assistive technology.
- **0071/FR-004** (US2): WHEN the app starts, THE SYSTEM SHALL apply the saved icon color choice, or Teal and navy when none is saved for this OS user, with the accent elements in that palette from the first frame that the window shows and the running icons within 2 seconds of the window showing, whether or not the office server is reachable and without the office token.
- **0071/FR-005** (US2): IF the saved choice is missing, empty, unreadable or of the wrong kind, or an unknown id (a palette that is not in the Palette table, including one that a later version removes), THEN THE SYSTEM SHALL apply Teal and navy, show it selected on the card, start as normal, show no error, and replace the saved value at the next successful pick.
- **0071/FR-006** (US2): WHEN the person activates "Reset to default", THE SYSTEM SHALL apply and save Teal and navy as FR-002 does, say "App icon color reset to Teal and navy." through the window's live region, and keep focus on the button; WHEN Teal and navy is already the choice, THE SYSTEM SHALL save nothing and still announce the reset text.
- **0071/FR-007** (US3): THE SYSTEM SHALL show the accent elements in the accent of the icon color choice, and SHALL show the attention signals in their current amber in both themes for every palette.
- **0071/FR-008** (US3): THE SYSTEM SHALL show the accent of every palette, in the dark and in the light theme, with an HSL hue within 10 degrees of the palette's front wall, at a contrast of at least 4.5:1 for accent text and at least 3:1 for accent parts of controls against every surface that they show on, with the text on an accent fill at least 4.5:1 against that fill; and WHEN the theme changes, THE SYSTEM SHALL show the accent of the new theme within 1 second.
- **0071/FR-009** (US1, US2): IF the system shows the installed app icon in a place instead of the running icon (for example many Wayland desktops, or a pinned Windows taskbar item), or the system refuses an icon change, THEN THE SYSTEM SHALL leave that icon as it is, show no error, and still save the choice and apply the accent and every running icon that can change; IF the save fails, THEN THE SYSTEM SHALL apply the palette for this session, show "Could not save the icon color. It applies until you close the app." on the card until a later save succeeds, and say that text once through the live region.

### Preserved behaviors

- **0071/PB-1:** The attention signals keep their current amber in both themes, and every status still shows as text, never color alone (0001/FR-014).
- **0071/PB-2:** The focus mark keeps the main text color and meets 0033/FR-008 on every surface, for every palette.
- **0071/PB-3:** The office scene keeps its colors for every palette: rooms, floors, walls, furniture, props, and characters. Only the selection mark of a desk follows the accent.
- **0071/PB-4:** The theme follows the system's dark or light setting, and is dark when the system has none (0033/FR-007).
- **0071/PB-5:** The terminal colors follow the app's dark or light theme only (0033/A4), and the error, success, and change colors stay as they are.
- **0071/PB-6:** The installed app icon is the stepped teal OH icon in every installer and package.
- **0071/PB-7:** Every other Settings card keeps its title, summary, "Read more" text, fields, and behavior, and every action stays available from the keyboard (0001/FR-028).

### Success criteria

- **0071/SC-001:** Starting from the Office view, a keyboard-only person opens Settings and changes the icon color in under 30 seconds; for 14 of 14 palettes, the window icon (the Dock and Cmd+Tab icon on macOS) and the accent elements show the pick within 1 second, on Windows, macOS, and a Linux desktop that uses the window's own icon.
- **0071/SC-002:** With a non-default palette saved, 10 of 10 launches show it: no frame shows a different accent, and the running icons show it within 2 seconds of the window showing, also with the office server stopped.
- **0071/SC-003:** With no saved choice for the OS user, 100% of first launches show Teal and navy selected and the Teal and navy accent.
- **0071/SC-004:** 28 of 28 palette and theme combinations pass FR-008 for every accent element and surface pair and every text on an accent fill, and 28 of 28 keep the attention signals in their current amber.
- **0071/SC-005:** For the group and 14 of 14 options, assistive technology gets the group name, each option's name, its position out of 14, and its selected state, and the reset announcement after "Reset to default". On Linux this is checked with the accessibility tree in an automated test; a screen reader check stays a residual that the QA report states, as for 0033/SC-008.
- **0071/SC-006:** For 4 of 4 kinds of bad saved value of FR-005 (missing, empty, unreadable or of the wrong kind, unknown id), the app starts normally with Teal and navy and shows no error.
- **0071/SC-007:** Where an icon cannot change (FR-009), 100% of picks are saved, change the accent within 1 second, and show no error.

### Assumptions

- **0071/A1:** "The UI accent color follows the icon color" means the accent elements of Terms, which today show blue or amber without meaning attention. The attention signals keep amber, as a system accent color on desktop systems leaves warning colors alone, because a needs-you sign in Grey would look like muted text. The owner approved this on 2026-12-17.
- **0071/A2:** Because Teal and navy is the default and the accent follows it, people who update see teal accent elements in place of today's blue and amber ones. This is intended.
- **0071/A3:** The app shows no tray icon today and this change adds none. A tray icon that a later change adds shows the choice as a running icon.
- **0071/A4:** A dark tile edge is nearly invisible against a dark taskbar or Dock (contrast near 1:1); the building stays visible. This is accepted. A light-tile palette is excluded because it has the same problem against light backgrounds.
- **0071/A5:** The summary line of the card is "The color of the app icon and of buttons, switches, and selections." The plan may adjust these words; the card title, the group name, and the installed-icon sentence are fixed.
- **0071/A6:** The choice is not part of the office and is not carried by the office backup of 0061; it stays on the computer for the OS user.
- **0071/A7:** Editor theme palettes use the theme's dark variant and borrow only its colors, under the theme's name. No logo or artwork of a theme or vendor shows. Because GitHub is a trademark, its palette has the neutral name "Dark (GitHub style)"; no trademark check was made for the other names. The owner may rename any palette.
- **0071/A8:** The 1-second and 2-second limits are defaults for a change that a person reads as immediate; they were not measured against the current app. The owner may change them.
- **0071/A9:** 0049 waits for 0038 and 0042 to ship (0049/A8), and this change modifies 0049/FR-001, so the order is 0038 and 0042, then 0049, then 0071.
- **0071/A10:** Similar colors are accepted because every attention signal and status carries text or a distinct shape (the banner stripe sits beside the banner text, the dashed desk ring is dashed, PB-1), a danger button names its action and every confirmation that deletes, stops, or replaces starts with focus on Cancel (0045/PB-4), and a success or change mark carries its text. A filled primary button and a danger button may differ by color only, as today.

## Change 0049 as 0071 modified it

The Settings layout of change 0049 is in the app, but its spec is not archived or merged into a living spec yet. Its FR-001 has this final text; the merge of 0049 takes it from here.

- **0049/FR-001** (0071/US1, modified by 0071): The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "How the app icon and the accent color look.", with App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them.
