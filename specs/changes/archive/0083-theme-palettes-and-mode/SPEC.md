---
status: shipped
shape: full
capability: app-appearance
supersedes: 0033/FR-007, 0036/FR-002, 0049/FR-001
approved_by: ahmet-cetinkaya
approved_at: 2026-12-18
---

# 0083: Theme palettes that match their names, a theme choice, and a plain Shortcuts list

## Intent

The owner found four problems in the look of the desktop app. The palette "Dark (GitHub style)" shows a green window, because every palette tints the window in the hue of its icon front wall, and the GitHub one has a green front wall; GitHub's own dark theme is gray-blue with a blue accent. The other editor theme palettes have the same fault: each looks like a gray in its icon's color, not like the theme that it names. This change gives every palette the window colors that its name promises, lets the person pick Light, Dark, or the system setting, shows the app icon in the navigation header without its tile and a little larger, and shows the Shortcuts table without a disclosure, because the list is now short.

## Context

- 0071 added the 14 palettes and their accent; the "Palette color scheme" section of the app-appearance living spec makes each pick tint the window tokens in the hue of the front wall. This change replaces that rule.
- 0033/FR-007 makes the theme follow the system setting; 0071/PB-4 repeats it. This change adds a choice that can override it.
- 0036/FR-002 as modified by 0049 puts the Shortcuts table in a disclosure that is closed each time Settings opens (0049/SC-008, 0049/A4, 0049/A5).

## User stories

### US1: Each palette looks like its name (Priority: P1)

Why P1: the owner reported it as wrong today. Independent test: pick each palette in the dark and the light theme and compare the window ground, surfaces, text, borders, and accent with the published palette of the theme that the name names.

- S1: Given the dark theme, when the person picks "Dark (GitHub style)", then the window ground is GitHub's dark canvas (#0d1117), the text is GitHub's dark foreground, and the accent is GitHub's blue, with no green surface.
- S2: Given the dark theme, when the person picks any other editor theme palette, then the ground, surfaces, text, and borders are that theme's published dark colors, changed only as far as the contrast rules need.
- S3: Given the light theme, when the person picks an editor theme palette whose project publishes a light variant, then the window shows that light variant; for a theme with no light variant, the window shows the neutral light grays in the hue of the theme's dark ground.
- S4: Given a palette named for two colors, when the person picks it, then the surfaces take the hue of the icon tile (the ground color of the name) and the accent takes the front wall.

### US2: The person picks Light or Dark (Priority: P1)

Why P1: the owner asked for it; today the theme can change only in the system settings. Independent test: pick each option and restart.

- S1: Given Settings, when the person opens Appearance, then a "Theme" card shows "Match system", "Light", and "Dark", with "Match system" selected when no choice is saved.
- S2: Given the system is dark, when the person picks "Light", then the window turns light at once and stays light after a restart and after a system change.
- S3: Given "Dark" or "Light" is picked, when the person picks "Match system", then the window follows the system setting again at once.

### US3: A calm app icon in the navigation header (Priority: P2)

Why P2: a look fix. Independent test: open the window and look at the navigation header in both themes.

- S1: Given any palette, when the window shows, then the navigation header shows the building of the app icon with no tile behind it, a little larger than the old tile, and visible in both themes.

### US4: The shortcuts show at once (Priority: P2)

Why P2: the list is short now, so the disclosure only hides it. Independent test: open Settings and read the Shortcuts card.

- S1: Given Settings, when the view opens, then the Shortcuts card shows the table and the "Reset all shortcuts" button with no disclosure to open.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show, for each editor theme palette in the dark theme, the window ground, sidebar, selected row, cards, status bar, fields, borders, scroll bars, main text, and muted text in the published dark colors of the named theme (the Theme colors table), and SHALL keep the accent of 0071 except for "Dark (GitHub style)", whose accent is GitHub's blue.
- **FR-002** (US1): THE SYSTEM SHALL show, for each editor theme palette in the light theme, the published light variant of the theme where its project publishes one (the Theme colors table), and otherwise the neutral light grays in the hue of the theme's dark ground at the luminance of the neutral grays.
- **FR-003** (US1): THE SYSTEM SHALL show, for each palette named for two colors (rows 2 to 6 of the Palette table), the neutral grays in the hue of the icon tile at up to 30% HSL saturation for surfaces and borders and up to 12% for text, at the luminance of the neutral grays, so a gray or black tile gives neutral surfaces; and SHALL keep Teal and navy as it is.
- **FR-004** (US1): IF a published color misses a contrast that the app needs (main and muted text 4.5:1 on every window surface and office scene surface, control borders 3:1, the attention amber 4.5:1 on the sidebar, selected row, and status bar and 3:1 on cards, the accent rules of 0071/FR-008, and the selected row 1.12:1 on the ground, sidebar, and cards under it), THEN THE SYSTEM SHALL move only that color's HSL lightness, the least that reaches every rule, surfaces away from text, text away from surfaces, and the selected row away from the surfaces under it; where the attention amber stops the selected row, the surfaces under it move away from it together, each keeping its step from the others.
- **FR-005** (US2): THE SYSTEM SHALL show in the Appearance group of Settings, before "App icon color", a "Theme" card with a group of three choices, "Match system", "Light", and "Dark", the current choice selected, one stop in the Tab order, and the arrow keys moving the choice.
- **FR-006** (US2): WHEN the person picks a theme choice, THE SYSTEM SHALL show that theme within 1 second without a restart and save the choice for this OS user; WHEN the app starts, THE SYSTEM SHALL show the saved choice from the first frame; IF no valid choice is saved, THEN THE SYSTEM SHALL use "Match system"; IF the save fails, THEN THE SYSTEM SHALL keep the choice for this session and show "Could not save the theme. It applies until you close the app." on the card.
- **FR-007** (US3): THE SYSTEM SHALL show the app icon in the navigation header as the building alone, with no tile, at 24 CSS px, its walls in the palette's colors, each with its HSL lightness moved the least that reaches 3:1 on the sidebar, and its roof in the main text color, so it shows in both themes.

### MODIFIED

- **0033/FR-007** (US2): THE SYSTEM SHALL show a dark theme and a light theme; SHALL show the theme that the person picked in Settings (0083/FR-005), or, for "Match system", follow the system's dark or light setting and use the dark theme when the system has no setting; and, in both themes, give normal text a contrast of at least 4.5:1 and large text, the parts of controls, and the plate signs and Needs you signs of 0032 a contrast of at least 3:1 against the color directly behind them.
- **0036/FR-002** (US4): Settings has a Shortcuts section. It shows the table of every action with its current keys, then the button that resets every shortcut, with no disclosure around them. In the table the person can change the keys of each action by pressing them, reset them to the default, and turn them off. The focus shortcut cannot be turned off, so a terminal always has a way out.
- **0049/FR-001** (US2): The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, and the colors of the app icon and the window.", with Theme and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them.

### REMOVED

- **0049/SC-008**: the Shortcuts disclosure is gone (0036/FR-002 as modified here); SC-004 of this change replaces it.
- **0049/SC-002**: it tests the summary line of the disclosure ("Show all shortcuts, N changed"), which is gone with it.
- **0049/A4** and **0049/A5**: they describe the disclosure, which is gone.

### PRESERVED

- **PB-1:** The 14 palettes keep their order, ids, and display names, the saved icon color choice, the running icons, and every rule of 0071 except the window colors and the GitHub row of the Palette table.
- **PB-2:** The attention amber, the success, error, and change colors, the terminal colors, and the office scene keep their colors in every palette and theme (0071/PB-1, PB-3, PB-5).
- **PB-3:** The focus mark keeps the main text color and meets 0033/FR-008 on every surface for every palette and theme (0071/PB-2).
- **PB-4:** Every shortcut rule stays: recording, reset, turn off, Esc cancels, and the focus shortcut cannot be turned off (0036/FR-003 to 0036/FR-008).
- **PB-5:** The icon of the App icon color choices and the About view keeps its tile (0071).

## Theme colors

Dark and light values per editor theme palette. Sources: GitHub Primer primitives 11.10 (dark and light default), the Catppuccin palette (Mocha, Latte), the Dracula specification and its VS Code theme, the Monokai theme of VS Code, the Nord palette (Polar Night, Snow Storm), Atom One Dark and One Light, Solarized, and Tokyo Night (Night and Light, VS Code). "Neutral" marks a theme with no published light variant (FR-002). FR-004 may move a value's lightness.

| Palette             | Theme                     | Ground  | Sidebar | Selected row | Card    | Status bar | Field   | Border  | Control border | Text    | Muted text | Accent  |
| ------------------- | ------------------------- | ------- | ------- | ------------ | ------- | ---------- | ------- | ------- | -------------- | ------- | ---------- | ------- |
| Catppuccin Mocha    | dark                      | #1e1e2e | #181825 | #313244      | #181825 | #11111b    | #181825 | #313244 | #6c7086        | #cdd6f4 | #a6adc8    | 0071    |
| Catppuccin Mocha    | light (Latte)             | #eff1f5 | #e6e9ef | #ccd0da      | #eff1f5 | #dce0e8    | #eff1f5 | #ccd0da | #8c8fa1        | #4c4f69 | #6c6f85    | 0071    |
| Dracula             | dark                      | #282a36 | #21222c | #44475a      | #21222c | #191a21    | #21222c | #44475a | #6272a4        | #f8f8f2 | #6272a4    | 0071    |
| Dracula             | light                     | neutral |         |              |         |            |         |         |                |         |            | 0071    |
| Dark (GitHub style) | dark                      | #0d1117 | #010409 | #2a313c      | #151b23 | #010409    | #0d1117 | #3d444d | #656c76        | #f0f6fc | #9198a1    | #4493f8 |
| Dark (GitHub style) | light                     | #ffffff | #f6f8fa | #e6eaef      | #ffffff | #f6f8fa    | #ffffff | #d1d9e0 | #818b98        | #1f2328 | #59636e    | #0969da |
| Monokai             | dark                      | #272822 | #1e1f1c | #3e3d32      | #1e1f1c | #1e1f1c    | #1e1f1c | #3e3d32 | #75715e        | #f8f8f2 | #88846f    | 0071    |
| Monokai             | light                     | neutral |         |              |         |            |         |         |                |         |            | 0071    |
| Nord                | dark                      | #2e3440 | #3b4252 | #434c5e      | #3b4252 | #3b4252    | #3b4252 | #434c5e | #4c566a        | #d8dee9 | #4c566a    | 0071    |
| Nord                | light (Snow Storm)        | #eceff4 | #e5e9f0 | #d8dee9      | #e5e9f0 | #e5e9f0    | #eceff4 | #d8dee9 | #4c566a        | #2e3440 | #4c566a    | 0071    |
| One Dark            | dark                      | #282c34 | #21252b | #2c313a      | #21252b | #21252b    | #1d1f23 | #3e4451 | #5c6370        | #abb2bf | #828997    | 0071    |
| One Dark            | light (One Light)         | #fafafa | #eaeaeb | #dbdbdc      | #fafafa | #eaeaeb    | #ffffff | #dbdbdc | #a0a1a7        | #383a42 | #696c77    | 0071    |
| Solarized Dark      | dark                      | #002b36 | #00212b | #073642      | #00212b | #00212b    | #003847 | #073642 | #586e75        | #93a1a1 | #586e75    | 0071    |
| Solarized Dark      | light (Solarized Light)   | #fdf6e3 | #eee8d5 | #e4ddc8      | #fdf6e3 | #eee8d5    | #fdf6e3 | #eee8d5 | #93a1a1        | #586e75 | #657b83    | 0071    |
| Tokyo Night         | dark                      | #1a1b26 | #16161e | #202330      | #16161e | #16161e    | #16161e | #292e42 | #565f89        | #c0caf5 | #565f89    | 0071    |
| Tokyo Night         | light (Tokyo Night Light) | #e6e7ed | #d6d8df | #c4c8da      | #e6e7ed | #d6d8df    | #e6e7ed | #c4c8da | #848cb5        | #343b59 | #6172b0    | 0071    |

The GitHub row of the Palette table of 0071 changes to: tile `#0D1117`, roof `#F0F6FC`, front wall `#4493F8`, side wall `#1F6FEB` (Primer accent colors), so the icon and the accent are GitHub's blue (0071/FR-008 keeps the accent within 10 degrees of the front wall). The selected row of GitHub is Primer's active control color; the Solarized Light selected row is derived (base2 a step darker), as Solarized has no such color.

## User experience

**Flow:** Settings, Appearance group: the Theme card first, then App icon color. A pick applies at once; no Save button exists. The Shortcuts card shows its table at once.

**Visible states:**

| State              | What the person sees                                                                    | Covered by             |
| ------------------ | --------------------------------------------------------------------------------------- | ---------------------- |
| Theme choice shown | Three choices, the current one selected.                                                | FR-005, US2/S1         |
| Theme applied      | The window in the picked theme.                                                         | FR-006, US2/S2, US2/S3 |
| Theme save failed  | The theme applies, with "Could not save the theme. It applies until you close the app." | FR-006                 |
| Palette applied    | The window in the palette's theme colors.                                               | FR-001 to FR-004, US1  |
| Shortcuts shown    | The table and the reset button, no disclosure.                                          | 0036/FR-002, US4/S1    |

**Accessibility:** the theme choices are native radio buttons in a group named "Theme": one Tab stop, arrow keys, and the selected state for assistive technology. The contrast rules of FR-004 hold for all 28 palette and theme combinations. The bare icon in the navigation header is hidden from assistive technology, as the tiled icon was.

## Key entities

| Entity       | Represents                                                                | Key attributes             | Identity and relationships                                                     |
| ------------ | ------------------------------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------------ |
| Theme choice | The person's pick of light, dark, or the system setting on this computer. | one of system, light, dark | One per OS user of the desktop app; not office data, not in the office backup. |

## Success criteria

- **SC-001:** A unit test finds, for 8 of 8 editor theme palettes in the dark theme, every window color equal to the Theme colors table or, where FR-004 moved it, with the same hue; and finds no green hue (90 to 150 degrees) in any window color of "Dark (GitHub style)" in either theme.
- **SC-002:** A unit test passes the contrast rules of FR-004 for 28 of 28 palette and theme combinations.
- **SC-003:** An e2e test picks "Light" with a dark system, finds the root in the light theme, reloads, finds it still light, picks "Match system", and finds the dark theme again.
- **SC-004:** An e2e test opens Settings and finds the Shortcuts table rows visible with no disclosure, changes one shortcut, and finds its new keys in the table.
- **SC-005:** An e2e test finds the navigation header icon with no tile and 24 CSS px wide, and a unit test finds its walls and roof at 3:1 or more on the sidebar for 28 of 28 palette and theme combinations.

## Edge cases

- **Invalid saved theme:** a missing, empty, unreadable, or unknown saved value gives "Match system" with no error.
- **System change while Light or Dark is picked:** the window keeps the picked theme.
- **Theme change with an editor palette:** the palette's other theme colors apply within 1 second.
- **Forced colors:** a system forced-colors mode wins over the theme and the palette.
- **Concurrent copies:** two running copies keep their own theme until restart; the last saved pick applies at the next launch.
- **Unauthorized:** the theme choice applies at launch without the office server or the office token; only the Settings card needs a connected window.

## Assumptions

- **A1:** "Match system" is the default, so nothing changes for a person who never picks.
- **A2:** The title bar and other parts that the system draws may keep the system theme; only the window content follows the choice.
- **A3:** For an editor theme without a light variant (Dracula, Monokai), the neutral light grays in the theme's hue are the light theme, as no published light colors exist. Nord uses its Snow Storm colors, which Nord documents for bright surfaces.
- **A4:** The accent stays the 0071 accent of each palette, except GitHub, because only the GitHub accent contradicts its name.

## Out of scope

- New palettes, a free color picker, and an editor theme's other accent colors.
- Changing the terminal colors or the office scene per palette.
- The title bar theme that the system draws.
- Split: proposed theme palettes, theme choice, and Settings fixes as three changes; kept as one because the owner reported them together and each is small.

## Clarifications

### Session 2026-12-18

- Q: Which behavior do the four fixes have? Answer: the owner decided it in the request: real published palettes, a bare and slightly larger header icon, a Light and Dark switch with the system setting, and no Shortcuts disclosure.

## Deviations
