# Requirements checklist: 0071 App icon color preference

Checked on 2026-12-17 against `SPEC.md` (status `approved`, shape `full`), after the independent review was folded in.

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names. Colors are given as values because the palette is the product behavior; platform places (title bar, Alt+Tab, Dock, Wayland desktops) name where a person looks, not how the app is built.
- [x] Focused on user value: each story says what the person gets and why.
- [x] Sections that do not apply are removed; every section of a full spec has content (Deviations reads "None." until the first decision).

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior (FR-001 to FR-009, and MODIFIED 0049/FR-001, which keeps the wording form of its source change).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios (US1: 5, US2: 5, US3: 3).
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-007); SC-005 names its method (accessibility tree on Linux, screen reader residual).
- [x] User experience lists the flow, seven visible states each mapped to an FR and a scenario, the reason for no design link, and accessibility; the not-connected state is the existing connection screen.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs, plus update, theme change, macOS quit, forced colors, and similar colors.
- [x] Key entities are listed (Palette, Icon color choice).
- [x] PRESERVED statements: 7 (PB-1 to PB-7), taken from the current app: amber attention signals, focus mark color, office scene colors, theme following the system, terminal and status colors, the installed teal icon, other Settings cards.
- [x] Assumptions (A1 to A10) and the dependency chain (0038 and 0042, then 0049, then 0071, A9) are listed.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The meaning of "accent" is settled by default A1, which the owner may overturn.
- [x] No vague words or placeholders; "at once" is bounded by 1 second in FR-002 and FR-008.
- [x] Terminology is consistent: palette, icon color choice, window icon, running icons, installed app icon, accent elements, attention signals (Terms); the four bad saved-value kinds are one list in FR-005, Edge cases, and SC-006.
- [x] Size: 9 ADDED + 1 MODIFIED (0049/FR-001, in `supersedes`) = 10 FR entries, within the limit of 10. The save failure is folded into FR-009 and the reset-when-default rule into FR-006. One capability (`app-appearance`, new).

## Text rules

- [x] No em dash, no en dash, no arrows, no zero-width characters.
- [x] No people or team names, no ticket keys; editor theme names appear only as palette names, and the GitHub palette has the neutral name "Dark (GitHub style)" (A7).
- [x] Qualified ids for other changes, bare ids for this change's entries; the MODIFIED entry traces to `0071/US1`.

## Hostile-reader pass, round 1 (fixed)

1. "Accent" could mean the amber token, the blue primary color, or both. Fixed: Terms defines accent elements and attention signals by what they show today; FR-007 and PB-1 keep the attention amber; A1 records the reason.
2. The accent could be the raw front-wall color, which fails contrast in the light theme (for example Teal at 2.6:1 on the light ground). Fixed: FR-008 requires per-theme lightness with HSL hue within 10 degrees and the 4.5:1 and 3:1 limits.
3. The picker could be a dropdown with no announced position or state. Fixed: FR-003 states one Tab stop, arrow keys, group name, position out of 14, and selected state.
4. The choice could be read from the office server, so the window would flash teal before connecting. Fixed: FR-004 applies it from the first frame whether or not the server is reachable; SC-002 tests with the server stopped.
5. A damaged saved value could crash or show an error. Fixed: FR-005 and SC-006.
6. A platform that keeps its own icon could make the app show an error or skip the save. Fixed: FR-009 and SC-007.
7. Previews could be too small to show four colors. Fixed: at least 24 CSS px wide (FR-001).
8. Selecting the current palette could re-announce or re-save. Fixed: FR-002 second clause.
9. The tray is named by the owner but the app has no tray. Fixed: "running icons" covers a tray only where one exists (Terms, A3); adding one is out of scope.
10. Timing limits stated as measured when they were not. Fixed: A8 says they are defaults.

## Independent review (fixed)

Blocking, all fixed in `SPEC.md`:

1. FR-002 and FR-006 contradicted when Teal and navy is already the choice. Fixed: FR-006 saves nothing and still announces the reset text; Edge cases, Boundary.
2. The Unauthorized edge case and the UX said the picker works without the server, but the window shows its views only while connected (checked: `app.svelte` shows the window only when the core has no error and the connection is up, otherwise a connection screen). Fixed: Context, the Not connected state, and the Unauthorized edge case; the saved choice still applies at launch (FR-004).
3. "Window icon" had no meaning per platform. Fixed: Terms row (Windows title bar, Alt+Tab, unpinned taskbar button; macOS Dock and Cmd+Tab; Linux where the desktop uses the window's own icon); US1 independent test and SC-001 scoped the same; FR-009 condition rewritten (installed icon shown instead, for example many Wayland desktops or a pinned Windows taskbar item, or a refusal); SC-001 starts from the Office view.
4. The Terms lists did not match the code. Fixed (checked: checkboxes in the agent definitions, agent schedules, and resume dialog use the blue; the selected file-browser tab, the choice chips, and the key recorder box use it too; the Settings navigation row shows "On hold" text and icon in amber): accent elements read "every element that shows the blue today, for example ..." with those added; the On hold row is an attention signal.
5. FR-008 used an undefined hue model and "neutral" for Grey. Fixed: HSL in FR-008 and the Palette text; "neutral" dropped; Grey keeps its tint (checked: `#9CA3AF` is HSL hue 218, saturation 11%).

Non-blocking, all folded in:

- PB-5 cites 0033/A4 (0038 puts color themes out of scope).
- Similar colors: Monokai against the error red and Dark (GitHub style) against the success green added to the edge case; "always carry text" corrected to "text or a distinct shape"; A10 records the acceptance, including that filled primary and danger buttons can differ by color only (checked: the primary and danger button variants differ in fill, border, and ink color).
- Save failure folded into FR-009; the live region says the message once.
- Bad saved values: one list of 4 in FR-005, Edge cases, and SC-006; a removed palette is an unknown id.
- Fresh install means no saved choice for this OS user (US2/S1, FR-004, SC-003); an update keeps the choice (Edge cases).
- US3 independent test counts 28 palette and theme combinations against element pairs, as SC-004 does.
- MODIFIED 0049/FR-001 traces to `0071/US1`.
- A9 names the chain (checked: 0049/A8; 0036 is archived, 0038 and 0042 are not).
- A5 gives the summary-line words, as 0049/A2 does.
- FR-003 names the arrow keys, the wrap, and table order across rows.
- SC-005 names its method, as 0033/SC-008 does.
- Concurrent edge case: two running copies of the app (no single-copy rule exists); the other copy keeps its palette and card until it restarts.
- FR-002: the runtime Dock icon keeps the size and margins of the installed icon.
- US1/S5 and FR-002 say "no live-region message".
- A7: neutral palette name "Dark (GitHub style)", and the owner may rename any palette.

## Notes

- Palette check (WCAG relative luminance): roof against tile is 6.6:1 or more and front wall against tile is 3.9:1 or more for all 14 palettes. Front wall against side wall is 1.52:1 to 2.98:1. Three side walls are derived (Monokai, One Dark, Solarized Dark) because the theme has no darker shade of its front color (Solarized's own orange gave only 1.44:1); Catppuccin Mocha keeps its own rose at 1.52:1, the lowest step of the set.
- Open question for the owner: Q1, whether the attention signals keep amber (A1, FR-007); recommended Option A, already written in.
