---
status: completed
spec: specs/changes/archive/0031-window-regions/SPEC.md
also_spec: specs/changes/archive/0032-office-building/SPEC.md, specs/changes/archive/0033-window-accessibility/SPEC.md
commits: per-task
---

# Plan: The new window, its office building, and its accessibility (0031, 0032, 0033)

## Summary

The desktop app changes from "agent list or office scene, with a terminal that takes the place of what you looked at" to one window with four regions: a navigation column, a middle region with one view at a time, an agent region with the selected agent, and a status bar (0031). The Office view becomes a building with floors, desks, characters, and Needs you signs (0032). The window gets keyboard moves between regions, three layouts by width, a light and a dark theme, and measured contrast (0033).

The three specs ship in order, as four phase PRs into one umbrella branch. The work is almost all in the webview (`D/src`), plus one small server change (a creation time on each team, so floors can be numbered by creation order). No agent action is added.

**What you get:**
- A fixed copy of the owner-approved design in `docs/design/window-layout/`, before any visual is built.
- A shell (`D/src/shell/`) that composes the existing modules into the four regions; the 11 middle views; the agent region with Terminal, Details, Settings, and Files tabs; the short Needs you list; the status bar.
- Colour tokens for a dark and a light theme, a bun spec that measures every text and control pair in both themes and the 16 ANSI colours of the terminal in both themes, and the xterm `minimumContrastRatio` of 4.5.
- A building built from our own original characters (one per CLI plus a placeholder), a keyboard model, and motion that stops for reduced motion, a hidden window, and floors out of view.
- F6 region moves, the focus shortcut back to the origin, 1300, 960, and 360 px layouts, a resizable agent region, and measured breakpoints.
- Tests: bun specs for every model, Playwright e2e on the mock core for every success criterion, a real run on Linux, and a QA report.

**Why this approach:**
- Composition lives in one new folder (`D/src/shell/`), so the existing modules do not import each other and the boundary spec keeps its meaning.
- Every colour is a token, and a spec bans raw colour classes, so one measurement covers the whole app in both themes.
- The building is HTML and SVG with the text and focus in the DOM (0032/A1), so assistive technology, focus, and announcements are the ones the app already has.

**What it will not do:** a command palette, tab reordering, a "+" tab, walking figures, a moving camera, real-time 3D, a per-agent character picker, a high-contrast theme of the app's own, other languages, and any new agent action.

## Goal

Ship specs 0031, 0032, and 0033 as written, with the QA evidence that proves each success criterion, and move the living specs and the PRD to the new meaning of "window", "Agents view", and "Office view".

## Context

- Specs: `specs/changes/archive/0031-window-regions/SPEC.md`, `archive/0032-office-building/SPEC.md`, `archive/0033-window-accessibility/SPEC.md` (all `shipped`, PR #179). The plan is for all three; each change keeps its own ids.
- Design input (reference only; the build follows the spec text and the 12 CSS px floor, 0033/FR-005): `index.html` (dark), `light.html` (light), `deck.css`, and `BRIEF.md` (sections 6.2 contrast and 6.3 breakpoints) of the owner-approved design, and the token table `THEMES` and the light palette `ANSI_LIGHT` in its generator. T1 copies the pages into the repository.
- Desktop code today (read on `feat/0029-board-editing`, abbreviations: `D` = `src/apps/desktop`, `H` = `src/apps/office-harnessd/src`, `M` = `src/modules`):
  - `D/src/app.svelte` (315 lines) chooses between connection states, board, panel, and scene; the last-view writer is at lines 42 to 106.
  - `D/src/modules/panel/state/panel-store.svelte.ts` holds `OpenView = "panel" | "scene" | "board"`, the project choice, `storedView`, and the selection wrappers.
  - `D/src/modules/panel/views/panel-view.svelte` (780+ lines) mounts the agent list and also opens Temps, Schedules, Notifications, Idle sleep, Hold and limits, Hook status, and Templates as dialogs or sections.
  - `D/src/modules/office-scene/` draws floors per project as an HTML grid of buttons; no SVG, no image.
  - `D/src/modules/terminal/views/terminal-view.svelte` sets only `background` and `foreground` of the xterm theme (line 58), a fixed height `h-96` (line 318), and handles the focus shortcut at lines 145 to 168.
  - Styling is Tailwind v4 with fixed `neutral-*`, `white`, and `blue-*` classes. There is no dark theme, no token, and no `prefers-color-scheme` rule.
  - `last_view` is one JSON setting (`project`, `agent`, `terminal_open`, `view`). The server stores any object with the documented shape and ignores unknown keys (`M/agent/domain/src/value_objects/settings.rs:448-470`), so new keys need no server change.
  - The hierarchy tree answer has no creation time for a team (`M/hierarchy/presentation/src/handlers/hierarchy_handlers.rs:219`; table `hierarchy_teams` has no time).
  - Tests: bun specs next to code, Playwright on the mock core (`D/e2e/support/mock-core.ts`, 28 files), axe in 23 specs, no screenshot tests. Boundary rule: `D/src/boundaries.spec.ts`. Commands: `just check` (the whole gate), `just test-web`, `just e2e`, `just lint-web`, `just lint-rust`, `just test-rust`, `just boundaries`.
- Assumptions of the specs that this plan settles by measurement: 0032/A12 (500 px) and 0033/A1 (1300, 960, 360) in T20, and 0033/A4 (the terminal palettes) in T18.
- Public-repo rules: Conventional Commits; no names of tools or people who work on the repository, no workflow words, no vendor names beyond the CLI names that the product supports, no em dash or zero-width character in added text; every commit signed.

## Decisions

- **D1 Delivery.** One umbrella branch `feat/0031-window-layout` from `main`. Four phase branches from the umbrella, each PR into the umbrella, in the order 0031, 0032, 0033, then QA and ship. A later phase starts after the earlier one is merged into the umbrella. The final PR is the umbrella into `main` with `just check` green. The existing board and panel e2e must pass at the end of every phase.
- **D2 Fixed copy of the design.** T1 copies `index.html`, `light.html`, and `deck.css` into `docs/design/window-layout/` with a README. The README states: the owner chose this design on 2026-11-28 and approved the light theme on 2026-11-30; the pages use sample data (30 agents, 7 Needs you items, wait times, "15 min") and text under 12 px in places; the build follows the specs; the Turkish captions of the contrast tables are the reference author's. The generator is not copied (it needs Python helpers that the repository does not have). The tokens it holds are ported to `tokens.css` in T2, which is the one source after that.
- **D3 Tokens.** `D/src/styles/tokens.css` defines the colours as CSS custom properties named as the design's token keys (`bg`, `s1`, `s2`, `card`, `line`, `hair`, `fg`, `mut`, `acc`, `acc-ink`, `pri`, `pri-ink`, `foc`, `ok`, `plate`, `plate-line`, `floor`, `slab`, `carpet`, `term`, `term-fg`, `term-dim`, and the scene colours). The dark values are in `:root`; the light values are in `@media (prefers-color-scheme: light)` (T18). `color-scheme: dark light` is set. Tailwind v4 `@theme inline` maps the semantic names to utilities (`bg-card`, `text-fg`, `text-mut`, `border-line`, `ring-foc`). The mascot art and the logo keep their own colours in both themes.
- **D4 No raw colours.** A bun spec `D/src/shell/theme/no-raw-colors.spec.ts` scans `D/src/**/*.svelte` and `*.ts` for Tailwind colour classes that are not tokens (`neutral-`, `gray-`, `blue-`, `red-`, `amber-`, `green-`, `bg-white`, `text-black`, and the like) and for hex colours outside `tokens.css`, `terminal-theme.ts`, and the character art. T2 migrates every existing component by a mapping table that its first step derives from the classes in use; the spec then keeps it so.
- **D5 Where the layout lives.** A new folder `D/src/shell/` (regions, navigation, view tabs, status bar, window state, layout modes, focus model, theme specs). Like `app.svelte`, it may import the public `index.ts` of every module. `D/src/boundaries.spec.ts` is extended in T4 to allow `shell` that import and nothing else. Modules still never import `shell` or each other.
- **D6 Window state.** A pure model `D/src/shell/window-state.ts` (bun-testable, no runes) holds: `middleView` (the 11 ids), `openTabs` (ordered by the navigation order, Office always present), `lastBrowseView` (`office` or `agents`), `selectedAgentId`, `agentTab` (`terminal`, `details`, `settings`, `files`), `projectChoice`, `search`, and `origin` (D12). A rune store `window-store.svelte.ts` wraps it and replaces the panel store's `openView`, `storedView`, `sceneOpenAgentId`, and `viewBeforeBoard`. The project choice and the search keep their current owners; the store only reads and writes them (0005/FR-006).
- **D7 Last view.** The `last_view` JSON gets one new key `agent_tab`. `view` is written as `office` or `agents`; the reader maps the old `scene` to `office` and `panel` to `agents` and any other value to `office` (the default view is now Office, 0031/US1). `terminal_open` stays and is written `true` when the stored tab is `terminal`, so an older app version still restores a terminal. Open tabs are not stored (0031/A4). No server change; T3 adds a host-level shape test only if the existing `agent_protocol.rs` test does not already cover an object with unknown keys (it does; T3 only confirms it).
- **D8 Open and select.** Two actions in the window store: `openAgent(id, origin?)` sets the selection, the tab `terminal`, asks the agent region to focus its terminal, keeps the middle view and the project choice, and removes the agent's Needs you item; `selectAgent(id)` sets the selection and leaves the tab, the focus, and the item alone. Rows and desks call `selectAgent` on Space and `openAgent` on Enter and click. The agent shortcuts, the switcher, the jump shortcut, a short Needs you item, and "Next that needs you" call `openAgent`. Switching to the Terminal tab of the selected agent also removes its item (0008/FR-004 modified).
- **D9 Attention rule.** The rule "an event for the agent whose Terminal tab shows in the focused window adds no item and no OS notification" reads the window store (`selectedAgentId`, `agentTab === "terminal"`, and one-region mode showing the agent region) and the window's system focus, and replaces today's read of `sceneOpenAgentId` and the panel's open terminal. T7 starts by reading how the needs-you controller (`hideOrigin`, `showOrigin`) and the notification module get the open-terminal fact, then rewires only that input.
- **D10 Middle views.** The ten views that are dialogs or sections today (Needs you full list, Team, Templates, Temps, Schedules, Notifications, Safety, Settings, and the Agents list itself) get a view component each that reuses the module's controller and service. Safety is the hold bar and the limits; Settings is the idle sleep setting and the secrets of 0026. The dialog wrappers and the panel buttons that opened them are removed in T5. The Tasks view is the existing `board-view.svelte` unchanged except its header (the project switcher moves to the view header, FR-003).
- **D11 Agent region.** The tabs reuse the existing components: Details is `AgentDetails`, Settings is the agent form (without an idle sleep field, 0031/PB-3), Files is the file tree and view, Terminal is `TerminalView` with its height changed from fixed to the region's height. The dirty-state prompt of the Settings tab ("discard changes?") uses `ConfirmDialog`. A deleted selected agent shows the text and moves focus per 0031/US1 scenario 5.
- **D12 Origin of an opened agent.** When `openAgent` has an origin control (a desk, an Agents row, a short Needs you item, another row), the shell stores a reference to it (`HTMLElement` weak reference plus a stable key: kind and id). The focus shortcut handler (T19) restores focus to it if it is still in the document and visible, else to the selected agent's desk or row, else to the middle view's heading (0033/FR-002).
- **D13 Layout modes.** `D/src/shell/layout-mode.ts` maps the window's CSS px width to `three` (1300 or more), `icons` (960 to 1299), or `one` (less than 960), from `matchMedia` queries, and holds the constants `WIDE = 1300`, `NARROW = 960`, `MIN_REGION = 360`, `CEO_PIN_MIN_HEIGHT = 508` (500 in the first draft; T20 measured the CEO floor at 254 px, so the pin moved to 508 and the move is recorded in the 0032 spec under Deviations). The agent region default width is 500 px, kept per window and not stored (0033/A5). The Tauri window gets `minWidth` 360 and `minHeight` 360 in `tauri.conf.json` so the 360 layout can be reached by a real window.
- **D14 Team creation time.** `hierarchy_teams` gets `created_at INTEGER NOT NULL DEFAULT 0` (migration `0003_team_created_at.sql`); existing rows are set to their `rowid` (this keeps their order and sorts below every new time), new teams take the server clock in milliseconds, and the tree answer carries `created_at` per team. The webview numbers floors by ascending `created_at`, ties by team id. An alternative (order by the lead's `created_at`) breaks when a lead changes; rejected.
- **D15 Characters.** One original character per CLI kind (`claude`, `codex`, `gemini`, `opencode`, general) and a placeholder, authored as SVG files in `D/src/shell/assets/characters/` (body, antenna or ears or hat for the kind, a closed laptop and a lit laptop as separate groups), using no logo, mascot, or brand colour of a vendor (0032/A4). Eyes are drawn by one component from the status table of 0032 at fixed anchor points per kind (`eye-anchors.ts`), so the art can later be replaced by renders from 3D models (0032/A1) by changing only the files and the anchors. The files ship with the app (bundled, no network). The command to kind map reads the program name of `agent.command` (basename, case-insensitive; `claude`, `codex`, `gemini`, `opencode`, else general). A failed image load shows the placeholder; the plate is plain HTML and does not depend on it.
- **D16 Building.** Floors and desks are HTML with SVG for the character and the scene dressing. The model `building.ts` is pure: it takes agents, the hierarchy tree, the project choice, the search, and Needs you items, and returns the CEO floor, the team floors (numbered by D14, newest on top), the No team floor, each desk with its plate texts, and per-floor Needs you counts. The view applies the layout of 0032/FR-003: a lead office beside the member rows, above them when even one member column does not fit (width measured in T20: 266 px fixed part plus 141 px per member column), desks per row from the middle region width, the CEO floor pinned while the floor area is at least `CEO_PIN_MIN_HEIGHT`.
- **D17 Keyboard in the building.** One tab stop; `roving tabindex` over desks; the keys of 0005/FR-008 (Left, Right, Up, Down, Home, End, Page Up, Page Down, Enter, Space) in a pure function `desk-focus.ts` over the reading order (bun-tested with 30 agents); each floor is `role="group"` with its label.
- **D18 Motion.** CSS keyframes with the periods of 0032/A11, a per-desk delay, a body class `motion-off` set from `prefers-reduced-motion` (live, `matchMedia` change), from `document.hidden` (`visibilitychange`), and a per-floor `IntersectionObserver` attribute `data-in-view`; animations run only under `:not(.motion-off) [data-in-view="true"]`. The eyes change by status with no transition.
- **D19 Contrast measurement.** `D/src/shell/theme/contrast.ts` (WCAG relative luminance and ratio) and `contrast.spec.ts` read `tokens.css` (both themes) and `terminal-theme.ts` (both palettes) and check the pair table of the design (34 pairs, each against the colour directly behind it) plus the plate signs, the Needs you signs, the focus mark, and every ANSI colour against the terminal background and the selection. A pair below 4.5 (text) or 3 (large text, parts, signs, focus) fails the spec.
- **D20 Terminal palettes.** `D/src/modules/terminal/models/terminal-theme.ts` exports `TERMINAL_THEMES.dark` and `.light` (xterm `ITheme`) and `MINIMUM_CONTRAST_RATIO = 4.5`; `terminal-view.svelte` passes `theme`, `minimumContrastRatio`, and reacts to a theme change at once (`matchMedia` listener sets `terminal.options.theme`). Light terminal: background `#fbfbfa`, foreground `#1c1c1c`, selection `#d6e4f8`, ANSI from the design (`black #1c1c1c`, `red #b42318`, `green #196b2d`, `yellow #7a5c00`, `blue #1d5fd1`, `magenta #9b2c9b`, `cyan #0a6570`, `white #5c5c5c`, `brightBlack #5f5f5f`, `brightRed #ad2b1d`, `brightGreen #1a7030`, `brightYellow #8a5300`, `brightBlue #265cc0`, `brightMagenta #a2309a`, `brightCyan #0b6b77`, `brightWhite #3d3d3d`; lowest ratio 4.52 on the selection). Dark terminal, designed here and measured by the spec: background `#111111`, foreground `#f3f4f6`, selection `#1f2d44` (foreground on selection 12.6:1), ANSI `black #9aa0a6`, `red #ff6b6b`, `green #5fd38a`, `yellow #e5c07b`, `blue #6aa9ff`, `magenta #d68cf0`, `cyan #56d4dd`, `white #d4d4d4`, `brightBlack #a8adb3`, `brightRed #ff8a8a`, `brightGreen #7fe0a3`, `brightYellow #f0d28f`, `brightBlue #8bbcff`, `brightMagenta #e3a8f7`, `brightCyan #7fe3ea`, `brightWhite #ffffff` (lowest ratio 4.99 on the selection, checked while writing this plan). The 24-bit colours that a CLI prints are corrected by `minimumContrastRatio`. The owner sees the light terminal in the QA run before release (0033/A4).
- **D21 Breakpoints and pin are measured.** T20 adds `D/e2e/layout-measure.spec.ts`: it renders the real components at 12 CSS px text and asserts the numbers of the design brief (member column at least 141 px, fixed part 266 px, two columns need 548 px, three regions with labels need 1296 px, icons need 940 px, the CEO floor is 249 px tall in the brief, so 500 px was twice that; measured 254 px, so the pin is 508 px). It prints the measured values into the test output and the QA report. If a number differs by more than 4 px, the constant moves and the move is a deviation in the spec.
- **D22 Announcements.** The window keeps one app-level live region (the existing announcer) for status changes of agents, independent of which views have a tab (0005/FR-008 modified); the board, form, and dialog regions of 0027 to 0029 stay as they are.
- **D23 Existing tests.** Every existing e2e that opens a view through a panel button or a dialog is updated in T8 to open it through the navigation row. A test that checks behavior is not weakened; only its way in changes (0031/SC-008).

## Delivery

Branches use the umbrella `feat/0031-window-layout`, created from `main` after the specs PR (#179) is merged. Each phase PR goes into the umbrella; a phase starts when the earlier one is merged. Phase PRs are not squashed together; the final PR squash message lists the phases.

**Phase 1: tokens and the four regions (0031).** Branch `feat/0031-p1-regions`.
- Outcome: the window has the four regions, the 11 middle views, the agent region with its four tabs, the short Needs you list, and the status bar, in the dark theme; every existing function works from its new place; the old panel and scene entry paths are gone.
- Scope: T1 to T9. Exclusions: the new building (the existing floor-per-project scene stays as the Office view until phase 2), the light theme, F6, responsive layouts.
- Acceptance and evidence: each task's acceptance; `just test-web`, `just e2e`, `just lint-web`, `just check` green; the e2e of 0031 SC-001 to SC-009.

**Phase 2: the office building (0032).** Branch `feat/0031-p2-building`.
- Outcome: the Office view is the building with characters, plates, signs, floors, a Floors list, keyboard moves, motion rules.
- Scope: T10 to T17. Exclusions: themes and layouts (phase 3). The server change in T10 is the only Rust change of the whole plan.
- Acceptance and evidence: each task's acceptance; `just test-rust`, `just lint-rust`, `just boundaries`, `just test-web`, `just e2e` green; the e2e of 0032 SC-001 to SC-008.

**Phase 3: window accessibility (0033).** Branch `feat/0031-p3-access`.
- Outcome: the light theme and the terminal palettes with measured contrast, F6, the focus shortcut to the origin, the three layouts, the resizable agent region, the measured breakpoints.
- Scope: T18 to T21. Exclusions: new views or agent actions.
- Acceptance and evidence: each task's acceptance; `just check` green; the e2e of 0033 SC-001 to SC-008; the contrast spec; the measurement spec.

**Phase 4: QA, living specs, and ship.** Branch `feat/0031-p4-ship`.
- Outcome: the real-run QA report, the living specs updated, the three change specs shipped and archived.
- Scope: T22 and T23. Docs only.
- Acceptance and evidence: the QA report with a row for every FR, SC, and PB of the three specs; the link check clean.

**Final PR:** `feat/0031-window-layout` into `main`, after phase 4, `just check` green on its head and CI green on three systems.

## Commit strategy

`commits: per-task`. One commit per task, Conventional Commit title, no process words, signed. Stage by path; check `git status` for tool placeholder files (`.claude/`, `.mcp.json`) before every commit.

| Task | Files | Proposed message |
|---|---|---|
| T1 | `docs/design/window-layout/**` | `docs(design): add a fixed copy of the window layout design` |
| T2 | `D/src/styles/**`, `D/src/**` (class migration), `D/src/shell/theme/**` | `feat(desktop): add colour tokens and move every component to them` |
| T3 | `D/src/shell/window-state*`, `D/src/modules/notification/models/last-view*`, `D/src/modules/office-scene/state/last-view*` | `feat(desktop): add the window state and the last view of the new layout` |
| T4 | `D/src/shell/**`, `D/src/app.svelte`, `D/src/boundaries.spec.ts`, `D/src-tauri/tauri.conf.json` | `feat(desktop): add the window regions, the navigation, and the status bar` |
| T5 | `D/src/modules/*/views/**`, `D/src/modules/panel/**` | `feat(desktop): show every view in the middle region` |
| T6 | `D/src/shell/agent-region/**`, `D/src/modules/terminal/**` | `feat(desktop): add the agent region with its four tabs` |
| T7 | `D/src/shell/**`, `D/src/modules/needs-you/**`, `D/src/core/shortcuts/**` | `feat(desktop): open and select agents from every view` |
| T8 | `D/e2e/**` | `test(desktop): cover the window regions in the browser` |
| T9 | `docs/PRD.md`, `docs/ARCHITECTURE.md` | `docs(architecture): describe the window regions` |
| T10 | `M/hierarchy/**`, `H/../tests/**` | `feat(hierarchy): keep the creation time of a team` |
| T11 | `D/src/shell/assets/characters/**`, `docs/design/window-layout/characters.html` | `feat(desktop): add the character art for each CLI` |
| T12 | `D/src/shell/building/building*.ts` | `feat(desktop): add the building model` |
| T13 | `D/src/shell/building/**`, `D/src/modules/office-scene/**` (removed) | `feat(desktop): draw the office as a building` |
| T14 | `D/src/shell/building/**`, `D/src/shell/navigation/**` | `feat(desktop): add the floors list and the floor layout rules` |
| T15 | `D/src/shell/building/motion*`, styles | `feat(desktop): move the characters within the motion rules` |
| T16 | `D/src/shell/building/**`, `D/src/shell/announcer*` | `feat(desktop): announce each status change once` |
| T17 | `D/e2e/**` | `test(desktop): cover the office building in the browser` |
| T18 | `D/src/styles/tokens.css`, `D/src/modules/terminal/**`, `D/src/shell/theme/**` | `feat(desktop): add the light theme and measured terminal palettes` |
| T19 | `D/src/shell/focus/**`, `D/src/modules/terminal/**` | `feat(desktop): move focus between regions and back from a terminal` |
| T20 | `D/src/shell/**`, `D/e2e/layout-measure.spec.ts` | `feat(desktop): lay the window out by width and size the agent region` |
| T21 | `D/e2e/**` | `test(desktop): cover window accessibility in the browser` |
| T22 | `specs/changes/archive/0031-window-regions/qa-report.md` | `docs(specs): add the window layout QA report` |
| T23 | `specs/**` (living specs, archive moves) | `docs(specs): ship the window regions, the office building, and window accessibility` |

## Scope

In: specs 0031, 0032, and 0033 as approved, including the modified and removed requirements, and the PRD line of 0031 Context. Out: everything in their Out of scope lists.

## Tasks

### Phase 1

**T1 Design copy** (deps: none). Copy `index.html`, `light.html`, and `deck.css` of the approved design to `docs/design/window-layout/` and write `README.md` as D2 says. Before the copy, scan the pages for text that must not be public (names of tools or people who work on the repository, and workflow words) and remove only that text, noting each removal in the README. Acceptance: the files open in a browser with no network access; the README names the approval dates and the "sample data" and "under 12 px" warnings; the hygiene scan (office words, em dash, zero-width) is clean; the link check is clean. Evidence: the scan output.

**T2 Tokens and retheme** (deps: T1). Create `D/src/styles/tokens.css` (dark values from the design's `THEMES.dark`; the scene colours are included) and the Tailwind mapping (D3). First step: list the colour classes in use (`grep -oh` over `D/src`) and write the mapping table into the commit message body. Replace every raw colour class by a token class in `shared/ui` and every module. Add `no-raw-colors.spec.ts` (D4) and `contrast.ts` with a first `contrast.spec.ts` that checks the dark pairs of the design (34). Acceptance: `bun test src` passes with the new specs; `bun run check`, eslint, and prettier clean; the whole existing Playwright suite passes (axe included) with the dark theme as the only theme; no raw colour is left (the spec); the app starts dark.

**T3 Window state and last view** (deps: T2). `window-state.ts` and its spec (D6, D7): opening a view adds its tab in navigation order; activating a row of an open tab adds no tab; closing the shown tab shows Office; Office cannot be closed; `lastBrowseView` follows the last of Office and Agents; open and select as D8 at the model level. Extend `last-view` parse and write for `agent_tab` and the `office` and `agents` values. Acceptance: bun specs for each rule above, the old `scene` and `panel` values, a missing `agent_tab`, an unknown tab, and a deleted agent (no selection); the existing last-view specs pass with the mapped names.

**T4 Shell and regions** (deps: T3). `D/src/shell/` with `window.svelte` (grid of the four regions), `navigation.svelte` (FR-001: fixed order, apart bottom group, counts as text, accessible name includes the count), `view-tabs.svelte` (FR-003: tab list, close controls except Office, project switcher and search per view), `status-bar.svelte` (FR-006), landmarks (`nav` "Navigation", `main`, `aside` "Agent", `footer` as content information). `app.svelte` mounts `window.svelte` after the connection states (PB-5) and drops the panel, scene, and board branches. Extend `boundaries.spec.ts` (D5). Set `minWidth` and `minHeight` in `tauri.conf.json` (D13). Acceptance: bun and component specs; landmarks present in the accessibility tree; with the old views still mounted by the next task, the app builds and starts.

**T5 Middle views** (deps: T4). D10. For each of Agents, Needs you, Tasks, Team, Templates, Temps, Schedules, Notifications, Safety, and Settings: the view component, mounted from the shell. Remove the dialog wrappers, the section buttons, and the old `panel-view.svelte` parts that opened them. Office view mounts the existing scene (floor per project) until phase 2. Settings holds the idle sleep and secrets sections, no agent field of idle sleep, and a section for each of the two dialogs of today's panel that are not views: "Status from CLI hooks" (`HookStatusDialog`, 0024) and the worktree dependencies (`WorktreeDependenciesDialog`), shown inline with their current behavior. Acceptance: each view shows its content and works as before (the existing module specs and e2e pass with only their way in changed); the Agents view keeps every function of PB-1; the hook status and the worktree dependencies work from the Settings view as they did from the panel (an e2e opens each, changes nothing, and sees the same content as before); `bun run check` clean.

**T6 Agent region** (deps: T5). D11 and FR-005: header (name, status text, hold and stop with today's confirmations), the line (program, project, role and parent, working folder, long text cut with a visible sign and the full text in the accessible name), the banner (wait time, latest event, Dismiss), the tab list, the four tab bodies, the empty state with "Next that needs you", the deleted-agent text and focus, the Settings dirty prompt. The terminal fills the region height and still resizes by `ResizeObserver`. Acceptance: component specs for the empty, selected, needs-you, deleted, and not-running states (a not-running agent shows output and no typing, focus goes to the region heading); the Settings prompt keeps the agent, tab, and changes on Cancel; the terminal e2e of 0001 passes.

**T7 Open, select, Needs you, shortcuts** (deps: T6). D8, D9, D12 (storing the origin). The short Needs you list in the navigation region (FR-002: groups in 0008/FR-003 order, headings with counts, items with name and wait time, project and latest event in the accessible name, the empty text). The jump shortcut opens the top agent in the agent region for any middle view and keeps the middle view and the project choice (0008/FR-010 removed). The status bar hints list only shortcuts of `app-shortcuts.ts` with their current keys. The terminal help line names the agent that receives typing and the current focus shortcut (read from the setting, not hard-coded). Acceptance: bun specs of the open and select rules; the attention rule (an event for the agent with a shown Terminal tab in the focused window adds no item and sends no OS notification; for a Details tab or an unfocused window it adds the item and the banner); the status bar lists 0 hints for a key that does not exist; `app-shortcuts.spec.ts` unchanged and passing.

**T8 e2e for 0031** (deps: T7). Update every existing e2e that used a panel button, a scene button, or a dialog opener (D23); extend `mock-core.ts` only for what the new window needs (the last-view setting with `agent_tab`, a window focus control). Write `D/e2e/window-regions.spec.ts`: SC-001 (11 views, keyboard and pointer), SC-002 (30 agents, open in 1 s, Office stays, 20 trials), SC-003 (20 switches keep the project, search, selected agent, tab), SC-004 (5 items in 3 groups), SC-005 (20 samples of the status bar against the views), SC-006 (the jump from 5 views), SC-007 (5 closed states restore), SC-008 (the older specs pass; 0 idle sleep fields in the Settings tab), SC-009 (select with Space keeps the item, switching to Terminal removes it, attention rules), the modified 0005/SC-005 (a keyboard round trip between the agent list and a terminal, and Space to select) and 0005/SC-006 (20 round trips), 0005/PB-2 (a spec lists the functions of the Agents view and checks each is reachable there, so the Office view adds none that the Agents view lacks) and 0027/PB-7 (the board keeps its views and keyboard moves in the new window), the Settings entries for the hook status and the worktree dependencies, and the edge cases (no agents, no items, deleted selected agent, a view tab activated twice, two windows). Acceptance: the whole Playwright suite passes; axe clean on every region.

**T9 Docs** (deps: T8). `docs/PRD.md` section 4.1 is checked against the line of 0031 Context (the 0.5 history row already amended it; change it only if it differs); `docs/ARCHITECTURE.md` describes the shell, the window state, the middle views, and the agent region. Acceptance: the link check is clean; the text matches the code.

### Phase 2

**T10 Team creation time** (deps: phase 1 in the umbrella). D14 in `M/hierarchy/{domain,application,infrastructure,presentation}`: `Team.created_at`, the migration `0003_team_created_at.sql` (existing rows set to `rowid`) in `SCRIPTS`, the tree answer field, and the webview model field `created_at` on `HierarchyTreeTeam`. Acceptance: unit tests (a new team takes the clock; stored teams read back); a migration test on a database with 3 teams made before the column (order kept, new team sorts last); host test of `hierarchy.tree` carrying `created_at` and a restart; `just test-rust`, `just lint-rust`, `just boundaries` green.

**T11 Characters** (deps: phase 1). D15. Write the SVG files (five kinds plus the placeholder), `eye-anchors.ts`, `character-kind.ts` (command to kind) and `character.svelte` (body, eyes by status per the table of 0032, the sleep sign, the faded stopped look, the open and closed laptop). Add `docs/design/window-layout/characters.html`, a contact sheet of the six characters in the six eye states and both themes, for review. Acceptance: bun specs (command to kind for `claude`, `/usr/bin/codex`, `GEMINI`, `opencode`, `bash`; eyes for all 8 statuses; a failed load gives the placeholder); the art review checklist (no logo, mascot, or brand colour of a CLI vendor; no text in the art) is in the PR and passes; each file is small (under 20 KB).

**T12 Building model** (deps: T10). D16 `building.ts` and `desk-focus.ts` (D17). Acceptance: bun specs for SC-001 (CEO, 3 teams, 2 no-role agents, 1 temp: order, numbers, the temp on its parent's floor, the fourth team keeps the first three numbers), the project choice and the search (CEO outside the choice; a floor shows only while a desk matches; no desk matches), the edge cases of 0032 (no agents, no CEO, empty team, a team deleted, a role change, a temp whose parent has no role or is the CEO), counts per floor, and the reading order and every key of `desk-focus.ts` with 30 agents.

**T13 Building view** (deps: T11, T12). Replace `modules/office-scene` views and components by `D/src/shell/building/`: floors as groups, desks as buttons with plates (name with CEO, lead, or temp; full status word), the selected mark (not colour alone), the Needs you signs, the focus card (stays under the pointer, hides on Escape, never covers the focused plate), accessible names (FR-002), long names cut with a visible sign. Remove the old scene module and its dead code and move its search and status text helpers that the Agents view still uses. Acceptance: component specs; the old scene e2e are rewritten for the building in T17; `bun run check` clean; no dead code.

**T14 Floors list and layout** (deps: T13). The Floors list in the navigation region (one row per shown floor, top to bottom, label and Needs you count as text; activating a row scrolls to the floor and focuses its first desk, or the first desk below it for a floor with no desk, or stays on the row), the pinned CEO floor while the floor area height is at least `CEO_PIN_MIN_HEIGHT`, the lead office beside or above the rows, desks per row from the width. Acceptance: bun spec of the layout function (widths 360, 548, 689; heights 507 and 508); component specs.

**T15 Motion** (deps: T13). D18. Acceptance: bun specs of the motion class logic (reduced motion, hidden, out of view); a scan test in e2e (T17) counts running animations.

**T16 Announcements** (deps: T13). D22: one announcement per status change from one live region mounted by the shell, whatever tabs are open. Acceptance: bun spec (20 changes give 20 texts with both Office and Agents tabs); the reuse of the existing announcer.

**T17 e2e for 0032** (deps: T14, T15, T16). `D/e2e/office-building.spec.ts`: SC-001 to SC-008 (the 8 statuses on the plate, the 5 character kinds and the placeholder with the art blocked, the Needs you signs and counts, 30 desks by keyboard, 20 announcements, the motion scan with reduced motion on and off and a hidden page, the 508 and 507 px floor areas and the 360 px region), and the modified 0005 criteria: SC-001 (12 agents in 3 teams shown in under 10 s), SC-002 (50 changes of plate, and the focus card within 2 s), SC-003 (50 samples with the same status and last line in the Office and Agents views), SC-004 (100 agents in 10 teams shown in under 2 s and one found in under 15 s), and SC-007 (reduce motion keeps the eyes of the status). Acceptance: whole Playwright suite passes; axe clean.

### Phase 3

**T18 Themes and terminal palettes** (deps: phase 2 in the umbrella). D3, D19, D20. Add the light values and the `prefers-color-scheme` rule; `terminal-theme.ts`; the terminal reacts to a theme change. Extend `contrast.spec.ts` to both themes (34 pairs each, plate signs, Needs you signs, focus mark) and to both terminal palettes (each ANSI colour against the terminal background and the selection, at least 4.5). Acceptance: the spec passes (the dark lowest ANSI ratio is 4.99 and the light is 4.52 on the selection, as D20 says; the spec states any other value it finds); an e2e with the colour scheme emulated shows both themes and the switch within 2 seconds (SC-006); axe passes in both.

**T19 Focus** (deps: T18). `D/src/shell/focus/`: the region order and F6 and Shift+F6 outside a terminal, the focus shortcut restoring the origin (D12), arrow keys on both tab lists, the close control of each view tab as its own tab stop, Escape closing the menu, popup, and drawer and returning focus to the opener, and the focus mark token (at least 2 px, 3:1 against every surface it touches) applied by one rule. In a focused terminal every key reaches the CLI (7 keys). Acceptance: bun specs of the region order and the origin rules (origin gone, no origin); e2e in T21.

**T20 Layouts and measurement** (deps: T19). D13, D21. `layout-mode.ts`, the icon navigation (accessible name, label on focus and hover, count as text), the one-region mode (the agent region in full with Back and the focus shortcut returning to the middle region; the navigation as a drawer), the separator (role `separator`, arrow keys, `aria-valuenow`, minimum 360 each side), the board at full width in one-region mode, desks per row. `D/e2e/layout-measure.spec.ts` as D21. Acceptance: the measurement spec passes and its numbers are recorded in the QA report; widths 1440, 1300, 1299, 960, 959, 360, and 720 by 450 (200% zoom of 1440 by 900) show no sideways scroll, no clipped text, and no text under 12 CSS px (a computed-style scan), and reach 11 of 11 views and the agent region.

**T21 e2e for 0033** (deps: T20). `D/e2e/window-accessibility.spec.ts`: SC-001 to SC-008 (F6 both ways, the origin in 10 trials plus 3 fallbacks, the 7 keys in a terminal, the width matrix, the contrast spec referenced, the theme switch, the separator by pointer and keys 10 and 10, the landmarks in the accessibility tree). Acceptance: whole Playwright suite passes in both colour schemes where a row names a theme.

### Phase 4

**T22 Real run and QA report** (deps: phase 3 in the umbrella). On Linux with the real server and the app (a debug build), keyboard input through WebDriver key actions: open each of the 11 views; open agents from every route; real agent sessions for the attention rule; the building with 12 or more real agents including a temp; window widths and a real zoom; both system themes with the light terminal shown to the owner; F6 and the focus shortcut; the terminal passthrough of the 7 keys; the character art on screen next to the design copy. Write `specs/changes/archive/0031-window-regions/qa-report.md` (it covers all three) with one row per FR, SC, and PB of the three specs and the modified requirements, the commands, the evidence folder, the Linux screen reader residual (0027/A13), and the waived macOS and Windows hand rows. A row that was not run is GAP or PARTIAL with the reason, never PASS. Acceptance: the report has no unstated gap; the link check is clean.

**T23 Verify and ship the specs** (deps: T22). `/ac:verify` against the three specs; then set the three specs `shipped`; apply their MODIFIED and REMOVED requirements in the living specs (`agent-panel`, `office-scene`, `needs-you-queue`, `task-board` for 0027/PB-7); merge the ADDED requirements of 0031 into `agent-panel`, of 0032 into `office-scene`, and create `specs/living/window-accessibility/SPEC.md` from 0033; replace assumption A1 of 0005; change 0005/PB-2 as 0031 says; move the three change folders to `specs/changes/archive/`. Acceptance: the link check is clean; every id keeps its change number prefix; the modified requirements carry "(modified by ...)" notes.

## Traceability

| Requirement | Task(s) | Evidence |
|---|---|---|
| 0031/FR-001 navigation region | T4, T5 | component spec, e2e SC-001 |
| 0031/FR-002 short Needs you list | T7 | bun, e2e SC-004 |
| 0031/FR-003 view tabs, header, project switcher, search | T3, T4, T5 | bun (window state), e2e SC-001, SC-003 |
| 0031/FR-004 open and select | T3, T7 | bun, e2e SC-002, SC-006, SC-009 |
| 0031/FR-005 agent region | T6 | component specs, e2e SC-002 |
| 0031/FR-006 status bar | T4, T7 | e2e SC-005 |
| 0003/FR-008, 0005/FR-001, 0005/FR-006, 0008/FR-004 (modified), 0008/FR-010 (removed) | T3, T7, T23 | bun, e2e SC-003, SC-006, SC-007, SC-009; living specs |
| 0031/SC-001 to SC-009 | T8, T22 | e2e rows, real run |
| 0031 modified 0005/SC-005, 0005/SC-006 | T8, T22 | `window-regions.spec.ts` keyboard round trip and 20 round trips, real run |
| 0031 changed 0005/PB-2, 0027/PB-7 | T5, T8 | `window-regions.spec.ts` function list of the Agents view; board e2e in the new window |
| Hook status and worktree dependencies (0024, 0031/PB-2) | T5, T8 | e2e that opens each from Settings |
| 0031/PB-1 to PB-8 | T5, T6, T7, T8 | existing module specs and e2e unchanged in intent; 0 terminal input; PB-4 in T19 |
| 0032/FR-001 characters | T11, T13 | bun, e2e SC-007, contact sheet |
| 0032/FR-002 accessible name and focus card | T13 | component spec, e2e |
| 0032/FR-003 Needs you signs | T13 | e2e SC-003 |
| 0032/FR-004 Floors list | T14 | bun, e2e SC-003, SC-004 |
| 0032/FR-005 motion | T15 | bun, e2e SC-006 |
| 0005/FR-002, FR-003, FR-007, FR-008, FR-009 (modified) | T12, T13, T14, T15, T16, T23 | bun (building, desk-focus), e2e SC-001, SC-002, SC-004, SC-005, SC-008; living specs |
| 0032/SC-001 to SC-008 | T12, T17, T22 | bun, e2e, real run |
| 0032 modified 0005/SC-001 to SC-004, 0005/SC-007 | T12, T13, T15, T17, T22 | `office-building.spec.ts` (timed 12 and 100 agent cases, 50 changes, 50 samples against the Agents view, reduce motion), real run |
| 0032/PB-1 to PB-5 | T13, T16 | e2e, review (no network, no stored data) |
| 0033/FR-001 region order, F6 | T19 | bun, e2e SC-001 |
| 0033/FR-002 focus shortcut to origin | T7 (origin), T19 | bun, e2e SC-002 |
| 0033/FR-003 tab keys, close controls, Escape | T19 | e2e |
| 0033/FR-004 layouts | T20 | e2e SC-004, measurement spec |
| 0033/FR-005 reflow, 12 px, desks per row, board full width | T14, T20 | e2e SC-004 scan |
| 0033/FR-006 resizable agent region | T20 | e2e SC-007 |
| 0033/FR-007 themes and contrast | T2, T18 | contrast spec, e2e SC-005, SC-006 |
| 0033/FR-008 focus mark | T19 | contrast spec, e2e |
| 0033/SC-001 to SC-008 | T18 to T21, T22 | specs, e2e, real run |
| 0033/PB-1 to PB-5 | T19, T21 | e2e SC-003 (7 keys), existing specs |
| 0033/A1, 0032/A12 | T20 | measurement spec, QA report |
| 0033/A4 | T18, T22 | terminal palettes measured; the owner sees the light terminal |

## QA and evidence

- The real-run evidence folder is `qa/evidence/b-0031-window/` (outside the repository) and is quoted in the QA report.
- Rows that cannot run on Linux (macOS and Windows hand proof) are WAIVED by the standing owner decision, not PASS. The Linux screen reader check is a stated residual (0027/A13), proven there by live-region text and the accessibility tree in automated tests.
- The character art is reviewed in the PR against the contact sheet and the checklist of T11; the owner sees the real window in T22.

## Final verification

1. `just check` passes on the delivered umbrella tree.
2. The real run of T22 is done and its rows are in the QA report.
3. `/ac:verify` reports READY with a criterion table for every FR, SC, and PB of the three specs and for the modified and removed requirements.
4. Public-repo hygiene: Conventional Commit titles and PR bodies, no workflow words, no em dash or zero-width character in added text; every commit signed; no tool placeholder files committed.
5. The specs ship (T23): all three set to `shipped`, merged into the living specs, and moved to the archive.

## Risks

- **Retheme breadth (T2).** Every component uses fixed colour classes. A missed class breaks a screen in dark. Guard: `no-raw-colors.spec.ts`, the whole axe e2e suite (contrast rules), and the real run.
- **Moving ten views out of dialogs (T5).** Dialog focus and Escape behavior goes away with the dialog; each view needs its own heading and focus target. Guard: the existing module specs, the heading focus rules of T6 and T19, and the e2e of T8.
- **Terminal in a variable-size region (T6).** The terminal today has a fixed height and a debounced fit. A region that resizes by drag and by layout mode fits more often. Guard: the existing 100 ms debounce, the terminal e2e, and the real run with a resize.
- **Attention rule (T7).** The rule that suppresses items for a shown terminal changes its input. A wrong input would add or drop items. Guard: the unit table and SC-009 with real events.
- **Art quality and rights (T11).** Original art can look poor; a likeness to a vendor mark is a risk. Guard: the contact sheet, the checklist, and a first release that may use simple characters (0032/A1); changing art later changes only files and anchors.
- **Team creation time (T10).** A migration on the live office data. Guard: the migration test on a database with teams, the `rowid` backfill, and the fact that the column only orders floors.
- **Breakpoints depend on the font.** The numbers are for the font of the machine that measured. Guard: T20 measures the real components in CI and records a move of more than 4 px as a deviation.
- **Last view compatibility.** An older app version reads the new file: unknown `view` values fall back to the panel there, and `terminal_open` is still written. A newer app reads old files by the mapping of D7.
- **Live theme change on Linux (T18, T22).** In WebKitGTK `prefers-color-scheme` follows the GTK theme, and a live change may not fire on every desktop, which 0033/SC-006 (the switch within 2 seconds) needs. Guard: the real run of T22 on Linux checks the live switch; if the media query does not fire, T18 adds the Tauri theme change event as the source of the theme and the e2e keeps the emulated scheme.
- **Size.** Four PRs, each large. Guard: the phases are independent in tests; each phase leaves the app working.

## Owner decisions

None open. Decisions taken by default and recorded: the first release of the characters may be flat SVG (0032/A1); floors are numbered by a new team creation time (D14); the dark terminal palette is ours and the light one is the owner-approved design's; the owner sees the light terminal in the real run (0033/A4).
