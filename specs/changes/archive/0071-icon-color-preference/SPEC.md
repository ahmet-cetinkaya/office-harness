---
status: shipped
shape: full
capability: app-appearance
supersedes: 0049/FR-001
approved_by: ahmet-cetinkaya
approved_at: 2026-12-17
---

# 0071: App icon color preference

## Intent

The desktop app has one icon color today: the stepped OH building in teal on a navy tile. Some people run several tools with similar icons, or want the app to match the editor theme they use every day, and want to pick the color themselves. This change lets the person pick the app icon color in Settings from a fixed list of 14 palettes. The window icon, the macOS Dock icon, and the accent color of the app change at once and stay changed after a restart. The icon of the installed app cannot change while the app runs, so it stays teal, and Settings says so in one sentence.

## Context

- No living spec covers the app icon or the accent color, so this change creates the capability `app-appearance`. It changes the Settings layout of 0049 (capability `agent-panel`) through the MODIFIED entry, and it keeps the theme and contrast rules of 0033 (capability `window-accessibility`, [living spec](../../../window-accessibility/SPEC.md)).
- Observed in the current app: the installed app and the window show the stepped teal OH icon. The app shows no tray icon. Two colors carry meaning in the window today, in both themes: **amber** (the attention signals of Terms, and also the app mark, the underline of a pressed button, and the stripe of the selected organization row) and **blue** (primary buttons, switches, checkboxes, selections, and primary links). The focus mark uses the main text color. The theme follows the system's dark or light setting (0033/FR-007).
- The window shows its views, Settings included, only while it is connected to the office server. Before that it shows a connection screen (loading, not reachable, not authorized, or version mismatch).
- The Settings view shows four groups (0049/FR-001). 0049 is approved and not yet archived.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Palette | One named set of four icon colors from the Palette table: tile, roof, front wall, side wall. |
| Icon color choice | The palette that the person picked, or Teal and navy when no valid choice is saved. |
| Window icon | The icon of the open window. On Windows: the title bar, Alt+Tab, and a taskbar button that is not pinned. On Linux: the switcher and the taskbar, where the desktop uses the window's own icon. macOS has no window icon; the Dock icon and the Cmd+Tab icon take its place while the app runs. |
| Running icons | The icons that the app can change while it runs: the window icon, the macOS Dock and Cmd+Tab icon while the app runs, and a tray icon where the app shows one. |
| Installed app icon | The icon that the system shows from the installed app: launcher, file manager, pinned shortcut, pinned Windows taskbar item, pinned Dock item while the app does not run, and installer. It is always the teal icon. |
| Accent elements | Every element that shows the blue today, for example primary buttons, switches that are on, checkboxes, the selected desk, selected items in lists, the selected file-browser tab, selected choice chips, the key recorder box of Shortcuts, and primary links; and three elements that show amber today without meaning attention: the app mark (navigation header and About view), the underline of a pressed button, and the stripe of the selected organization row. |
| Attention signals | The needs-you counts and texts, the needs-you banner stripe, the waiting-for-input status, the needs-you badge and dashed ring of a desk, the office hold bar, the "On hold" text and icon of the Settings navigation row, and the sweep text of the status bar. |

### Palette table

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

## User stories

### US1: Pick the app icon color (Priority: P1)

The person opens Settings, sees each palette as a small icon preview with its name, picks one, and the running icons and the accent change at once.

**Why this priority:** this is the feature. Without the picker and the live change, nothing else has value.

**Independent test:** on Windows, on macOS, and on a Linux desktop that uses the window's own icon, pick each of the 14 palettes in turn with the keyboard alone; after each pick, the window icon (the Dock and Cmd+Tab icon on macOS) shows that palette and the accent elements show its accent within 1 second, with no restart.

**Scenarios:**

1. Given the Settings view, When the person reaches the Appearance group, Then the "App icon color" card shows the 14 palettes in table order, each with its display name as text and an icon preview in its four colors, the current choice selected, the installed-icon sentence, and "Reset to default".
2. Given Teal and navy is the choice, When the person selects Nord, Then within 1 second the window icon and, on macOS, the Dock icon show the Nord palette, the accent elements show the Nord accent, and the choice is saved.
3. Given a desktop that shows the installed app icon for the open window, When the person selects Dracula, Then the choice is saved, the accent elements show the Dracula accent, the icon that the desktop shows stays teal, and no error shows.
4. Given keyboard focus on the palette list, When the person presses the arrow keys, Then focus and the selection move together as FR-003 says, each step applies as in scenario 2, and a screen reader says the name, the position out of 14, and the selected state of each option.
5. Given Dracula is selected, When the person selects Dracula again, Then nothing changes and no live-region message is announced.

### US2: Keep the choice (Priority: P2)

The choice survives a restart and an update and applies as the app opens; a fresh install, a reset, or a damaged saved value gives Teal and navy.

**Why this priority:** a color that resets on each restart is of little use, but the picker alone can be shown without it.

**Independent test:** pick Gold and black, quit, and start the app 10 times; each launch shows Gold and black with no frame in the teal accent. Then damage the saved value and start again: Teal and navy shows with no error.

**Scenarios:**

1. Given no saved choice for this OS user, When the app starts, Then the running icons and the accent are Teal and navy, and the card shows Teal and navy selected.
2. Given Tokyo Night is saved, When the app starts while the office server is not reachable, Then the connection screen shows the Tokyo Night accent from its first frame, and the running icons show Tokyo Night within 2 seconds of the window showing.
3. Given a saved value of one of the four bad kinds of FR-005, When the app starts, Then Teal and navy applies, the card shows it selected, the app starts as normal, and no error shows.
4. Given Monokai is the choice, When the person activates "Reset to default", Then Teal and navy applies as in US1 scenario 2, the live region says "App icon color reset to Teal and navy.", and focus stays on the button.
5. Given the choice cannot be saved, When the person selects a palette, Then the palette applies for this session, the card shows "Could not save the icon color. It applies until you close the app.", and the live region says that text once.

### US3: The accent follows the icon and stays readable (Priority: P3)

The accent elements take the color of the chosen palette in both themes, at a contrast that every person can read, while the attention signals keep their own color.

**Why this priority:** it makes the app look like one piece with its icon, but the icon choice has value without it.

**Independent test:** for each of the 28 palette and theme combinations (14 palettes, dark and light), measure every accent element and surface pair, and every text on an accent fill; every pair passes FR-008, and the attention signals show the same amber as before.

**Scenarios:**

1. Given Electric blue and the dark theme, When the system changes to the light theme, Then within 1 second the accent elements show the light-theme Electric blue accent, which meets FR-008.
2. Given Grey, When the person looks at a primary button, Then its fill is the Grey accent and its label meets 4.5:1 against that fill.
3. Given Gold and black, When an agent waits for input, Then the waiting-for-input status shows in amber with its text, as before.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show in the Settings view an "App icon color" card with a summary line, the sentence "The installed app keeps the teal icon in your launcher, file manager, pinned shortcuts, and installer.", a single-choice list of the 14 palettes of the Palette table in table order, each option with its display name as text and a preview of the app icon, at least 24 CSS px wide, in the palette's four colors, the current icon color choice selected, a "Reset to default" button, and a "Read more" text that says the window and, on macOS, the Dock show the color while the app runs, that some desktops show the installed teal icon for the open window, and that signs that something needs you keep their own color.
- **FR-002** (US1): WHEN the person selects a palette that is not the current choice, THE SYSTEM SHALL, within 1 second and without a restart, show every running icon and the accent elements in that palette, with the macOS Dock icon at the size and margins of the installed icon, and save the choice; WHEN the person selects the current choice, THE SYSTEM SHALL change nothing and announce no live-region message.
- **FR-003** (US1): THE SYSTEM SHALL give the palette list one stop in the Tab order; SHALL select the next option with Right or Down and the previous option with Left or Up, in table order whatever the row layout, wrapping from the last option to the first and from the first to the last, with focus and selection moving together; SHALL show the focus mark of 0033/FR-008 on the focused option; and SHALL give assistive technology the group name "App icon color" and, for each option, its display name, its position out of 14, and its selected state, with the previews hidden from assistive technology.
- **FR-004** (US2): WHEN the app starts, THE SYSTEM SHALL apply the saved icon color choice, or Teal and navy when none is saved for this OS user, with the accent elements in that palette from the first frame that the window shows and the running icons within 2 seconds of the window showing, whether or not the office server is reachable and without the office token.
- **FR-005** (US2): IF the saved choice is missing, empty, unreadable or of the wrong kind, or an unknown id (a palette that is not in the Palette table, including one that a later version removes), THEN THE SYSTEM SHALL apply Teal and navy, show it selected on the card, start as normal, show no error, and replace the saved value at the next successful pick.
- **FR-006** (US2): WHEN the person activates "Reset to default", THE SYSTEM SHALL apply and save Teal and navy as FR-002 does, say "App icon color reset to Teal and navy." through the window's live region, and keep focus on the button; WHEN Teal and navy is already the choice, THE SYSTEM SHALL save nothing and still announce the reset text.
- **FR-007** (US3): THE SYSTEM SHALL show the accent elements in the accent of the icon color choice, and SHALL show the attention signals in their current amber in both themes for every palette.
- **FR-008** (US3): THE SYSTEM SHALL show the accent of every palette, in the dark and in the light theme, with an HSL hue within 10 degrees of the palette's front wall, at a contrast of at least 4.5:1 for accent text and at least 3:1 for accent parts of controls against every surface that they show on, with the text on an accent fill at least 4.5:1 against that fill; and WHEN the theme changes, THE SYSTEM SHALL show the accent of the new theme within 1 second.
- **FR-009** (US1, US2): IF the system shows the installed app icon in a place instead of the running icon (for example many Wayland desktops, or a pinned Windows taskbar item), or the system refuses an icon change, THEN THE SYSTEM SHALL leave that icon as it is, show no error, and still save the choice and apply the accent and every running icon that can change; IF the save fails, THEN THE SYSTEM SHALL apply the palette for this session, show "Could not save the icon color. It applies until you close the app." on the card until a later save succeeds, and say that text once through the live region.

### MODIFIED

- **0049/FR-001** (0071/US1): The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "How the app icon and the accent color look.", with App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them.

### PRESERVED

- **PB-1:** The attention signals keep their current amber in both themes, and every status still shows as text, never color alone (0001/FR-014).
- **PB-2:** The focus mark keeps the main text color and meets 0033/FR-008 on every surface, for every palette.
- **PB-3:** The office scene keeps its colors for every palette: rooms, floors, walls, furniture, props, and characters. Only the selection mark of a desk follows the accent.
- **PB-4:** The theme follows the system's dark or light setting, and is dark when the system has none (0033/FR-007).
- **PB-5:** The terminal colors follow the app's dark or light theme only (0033/A4), and the error, success, and change colors stay as they are.
- **PB-6:** The installed app icon is the stepped teal OH icon in every installer and package.
- **PB-7:** Every other Settings card keeps its title, summary, "Read more" text, fields, and behavior, and every action stays available from the keyboard (0001/FR-028).

## User experience

**Flow:**

1. The person opens Settings and reaches the Appearance group, with the pointer or the keyboard.
2. The person picks a palette from the list. The running icons and the accent change at once; no Save button exists.
3. The person can activate "Reset to default" to return to Teal and navy.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Choice shown | The 14 options, the current one selected, the installed-icon sentence. | FR-001, US1/S1 |
| Applied | The new palette in the running icons and accent elements. | FR-002, US1/S2 |
| Icon kept by the system | The accent changes, the icon that the system shows stays teal, no error. | FR-009, US1/S3 |
| Fallback | Teal and navy selected after a bad saved value, no error. | FR-005, US2/S3 |
| Reset | Teal and navy selected and the announcement. | FR-006, US2/S4 |
| Save failed | The palette applies, with the text "Could not save the icon color. It applies until you close the app.", announced once. | FR-009, US2/S5 |
| Not connected | No Settings view and no card, as today; the connection screen and the running icons already show the saved choice. | FR-004, US2/S2 |

No loading or empty state exists: the list is fixed and the choice is read before the window shows. The card needs no permission of its own; it shows only where the Settings view shows, that is while the window is connected.

**Design:** no fixed design exists. The card follows the existing Settings card pattern (0049): title, summary, "Read more". The Palette table is the fixed color reference.

**Accessibility:**

- The list works by keyboard alone and by screen reader (FR-003); the color name is always text, so no choice depends on color.
- Accent contrast meets FR-008 in both themes for all 14 palettes; the focus mark is unchanged (PB-2).
- No animation plays on a change, so "reduce motion" needs no exception (0033/PB-4).
- A dark tile edge can be hard to see against a dark taskbar or Dock; the building stays visible (A4).

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Palette | One fixed icon color set. | id, display name, tile, roof, front wall, side wall, accent per theme, default flag | Identified by its id; the 14 entries of the Palette table, one of them the default. |
| Icon color choice | The person's pick on this computer. | palette id | One per OS user of the desktop app on a computer; names one palette; not office data. |

## Success criteria

- **SC-001:** Starting from the Office view, a keyboard-only person opens Settings and changes the icon color in under 30 seconds; for 14 of 14 palettes, the window icon (the Dock and Cmd+Tab icon on macOS) and the accent elements show the pick within 1 second, on Windows, macOS, and a Linux desktop that uses the window's own icon.
- **SC-002:** With a non-default palette saved, 10 of 10 launches show it: no frame shows a different accent, and the running icons show it within 2 seconds of the window showing, also with the office server stopped.
- **SC-003:** With no saved choice for the OS user, 100% of first launches show Teal and navy selected and the Teal and navy accent.
- **SC-004:** 28 of 28 palette and theme combinations pass FR-008 for every accent element and surface pair and every text on an accent fill, and 28 of 28 keep the attention signals in their current amber.
- **SC-005:** For the group and 14 of 14 options, assistive technology gets the group name, each option's name, its position out of 14, and its selected state, and the reset announcement after "Reset to default". On Linux this is checked with the accessibility tree in an automated test; a screen reader check stays a residual that the QA report states, as for 0033/SC-008.
- **SC-006:** For 4 of 4 kinds of bad saved value of FR-005 (missing, empty, unreadable or of the wrong kind, unknown id), the app starts normally with Teal and navy and shows no error.
- **SC-007:** Where an icon cannot change (FR-009), 100% of picks are saved, change the accent within 1 second, and show no error.

## Edge cases

- **Empty:** no saved choice for this OS user gives Teal and navy (FR-004).
- **Invalid:** each of the four bad kinds of FR-005 gives Teal and navy with no error; a palette removed in a later version counts as an unknown id.
- **Boundary:** selecting the current choice changes nothing and announces no live-region message (FR-002); "Reset to default" while Teal and navy is the choice saves nothing and still announces (FR-006). Moving through all 14 options quickly with the arrow keys ends with the last selected palette in every running icon and the accent within 1 second of the last key.
- **Update:** an update of the app keeps the saved choice; a choice that the new version does not list falls back as FR-005 says.
- **Concurrent:** the app can run as two copies at once. A pick in one copy applies to that copy at once; the other copy keeps its own palette and card until it restarts, and the last saved pick applies at the next launch.
- **Unauthorized:** the saved choice applies at launch without the office server or the office token (FR-004). The picker is in Settings, so it is usable only while the window is connected. No agent can read or change the choice.
- **Failure:** a failed save keeps the palette for the session and shows and announces the save error (FR-009). A failed icon change leaves that icon and shows no error (FR-009).
- **Theme change:** the accent changes to the new theme's accent within 1 second (FR-008).
- **macOS quit:** after the app quits, a pinned Dock item shows the installed teal icon; at the next launch the Dock shows the teal icon until FR-004 applies the choice.
- **Forced colors:** while a system high-contrast or forced-colors mode is on, its colors win over the accent; the running icons still change.
- **Similar colors:** the accents of Amber and indigo, Gold and black, and Solarized Dark are close to the attention amber; the Monokai accent is close to the error red, and the Dark (GitHub style) accent is close to the success green. A10 records why these are accepted.

## Assumptions

- **A1:** "The UI accent color follows the icon color" means the accent elements of Terms, which today show blue or amber without meaning attention. The attention signals keep amber, as a system accent color on desktop systems leaves warning colors alone, because a needs-you sign in Grey would look like muted text. The owner approved this on 2026-12-17.
- **A2:** Because Teal and navy is the default and the accent follows it, people who update see teal accent elements in place of today's blue and amber ones. This is intended.
- **A3:** The app shows no tray icon today and this change adds none. A tray icon that a later change adds shows the choice as a running icon.
- **A4:** A dark tile edge is nearly invisible against a dark taskbar or Dock (contrast near 1:1); the building stays visible. This is accepted. A light-tile palette is excluded because it has the same problem against light backgrounds.
- **A5:** The summary line of the card is "The color of the app icon and of buttons, switches, and selections." The plan may adjust these words; the card title, the group name, and the installed-icon sentence are fixed.
- **A6:** The choice is not part of the office and is not carried by the office backup of 0061; it stays on the computer for the OS user.
- **A7:** Editor theme palettes use the theme's dark variant and borrow only its colors, under the theme's name. No logo or artwork of a theme or vendor shows. Because GitHub is a trademark, its palette has the neutral name "Dark (GitHub style)"; no trademark check was made for the other names. The owner may rename any palette.
- **A8:** The 1-second and 2-second limits are defaults for a change that a person reads as immediate; they were not measured against the current app. The owner may change them.
- **A9:** 0049 waits for 0038 and 0042 to ship (0049/A8), and this change modifies 0049/FR-001, so the order is 0038 and 0042, then 0049, then 0071.
- **A10:** Similar colors are accepted because every attention signal and status carries text or a distinct shape (the banner stripe sits beside the banner text, the dashed desk ring is dashed, PB-1), a danger button names its action and every confirmation that deletes, stops, or replaces starts with focus on Cancel (0045/PB-4), and a success or change mark carries its text. A filled primary button and a danger button may differ by color only, as today.

## Out of scope

- Changing the installed app icon at run time (launcher, file manager, pinned shortcut, pinned taskbar or Dock item, installer).
- Adding a tray icon.
- A free color picker or custom palettes; palettes other than the 14 listed, including the light-tile palette; light variants of editor themes.
- Changing the attention amber, the focus mark, the office scene, the terminal colors, or the error and success colors.
- Changing the shape of the app mark in the window to the stepped icon.
- The icon in system notifications.
- Making the app a single running copy; sharing the choice between computers, between copies while they run, or through the office backup.

## Clarifications

### Session 2026-12-17

- Q: Does the macOS Dock icon change in the first version? Answer: yes (FR-002, FR-004).
- Q: Does the accent color of the app follow the icon color? Answer: yes (FR-007, FR-008); which elements count as accent is A1.
- Q: Which colors are offered? Answer: the six recommended palettes and popular editor themes: Dracula, One Dark, Nord, Monokai, Solarized, Catppuccin, Tokyo Night, and GitHub; the spec picks the final set (Palette table, 14 entries). Teal and navy stays the default.
- Q: What happens to the installed app icon? Answer: it cannot change at run time and stays teal; Settings says so in one sentence (FR-001, FR-009). The window icon and a tray icon change at run time.
- Q: Do the needs-you and waiting signs keep amber while the rest of the accent follows the palette? Answer: yes, the owner approved it on 2026-12-17 (FR-007, A1).

## Deviations

- **DV-1 (2026-12-17, ship step):** 0049 is in the app but its spec is still `approved` and not archived, so the MODIFIED 0049/FR-001 cannot be merged into the Agent panel living spec. Its final text goes into `specs/app-appearance/SPEC.md` under "Change 0049 as 0071 modified it", for the merge of 0049 to take over. Decision: the owner's dispatch states that 0038, 0042, and 0049 shipped; ship 0071 now.
- **DV-2 (2026-12-17, QA):** the hands-on rows (SC-001 and SC-002 timing by hand, Windows and macOS icons, a screen reader) are waived by the owner, who uses the app daily. The QA report lists what automation covers.
