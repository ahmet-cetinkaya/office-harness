# Keyboard shortcuts

## Intent

The person reaches every app action with one hand on Linux, Windows, and macOS, and changes any shortcut in Settings. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0036-configurable-shortcuts](../../changes/archive/0036-configurable-shortcuts/SPEC.md)

## How to read this file

- An id such as `0036/FR-004` names the requirement `FR-004` of change 0036.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0036/FR-001 | 0040 | Change 0036, Requirements |
| 0036/FR-002 | 0049, 0083 | Change 0036, Requirements |
| 0036/FR-004 | 0038 | Change 0036, Requirements |

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0038: [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)
- 0049: [Settings and About](../settings-and-about/SPEC.md)

## Change 0036: Easy, configurable keyboard shortcuts

### Intent

The app shortcuts are hard to reach: every one is `Ctrl+Shift` with an F-key (`Ctrl+Shift+F1` to `Ctrl+Shift+F12`), and on most macOS keyboards the F-keys need `Fn` too. This change gives the shortcuts defaults that one hand reaches, on Linux, Windows, and macOS, and lets the person change every shortcut in Settings.

### Context

- The shortcut table comes from 0003 (agents 1 to 9, the switcher), 0007 (the office hold), 0008 (the jump to the agent that needs you), 0001 A12 (the focus shortcut), and 0033 (the region keys). This change keeps every action and changes only their keys and how the person sets them.
- Every app shortcut except the region keys also leaves a focused terminal (0008 modifies 0001/FR-017; 0033/PB-1). So a shortcut must not take a key that a CLI reads.
- Before this change only the focus shortcut could change, through the server setting `focus_shortcut`, with no screen for it.

### Defaults

Common conventions shaped the choice: tabbed apps and terminal emulators open tab or pane N with `Alt` or `Cmd` and a digit; terminal emulators keep `Ctrl+Shift` with a letter for their own commands, because a terminal sends no control code for it; quick switchers use `K`; macOS apps use `Cmd`, which never reaches a terminal.

| Action | Linux and Windows | macOS |
| --- | --- | --- |
| Leave the terminal | `Alt+0` | `Cmd+0` |
| Next region / previous region | `F6` / `Shift+F6` | `F6` / `Shift+F6` |
| Open agent 1 to 9 | `Alt+1` to `Alt+9` | `Cmd+1` to `Cmd+9` |
| Switch agent | `Ctrl+Shift+K` | `Cmd+K` |
| Next that needs you | `Ctrl+Shift+J` | `Cmd+J` |
| Hold the office | `Ctrl+Shift+H` | `Cmd+Shift+H` |

`0` next to `1` to `9` reads as "the app" next to "agent N". The region keys keep the platform convention for moving between the parts of a window.

### Requirements

- **0036/FR-001:** The app uses the defaults above, by the operating system it runs on, without the row "Open agent 1 to 9": no app shortcut opens an agent by its position. A stored change for an open agent action is dropped when the app loads it, and the other stored changes stay. (modified by 0040)
- **0036/FR-002:** Settings has a Shortcuts section. It shows the table of every action with its current keys, then the button that resets every shortcut, with no disclosure around them. In the table the person can change the keys of each action by pressing them, reset them to the default, and turn them off. The focus shortcut cannot be turned off, so a terminal always has a way out. (modified by 0049, 0083)
- **0036/FR-003:** While the person presses new keys, no app shortcut runs. `Esc` alone cancels, and `Tab` alone leaves the control and cancels.
- **0036/FR-004:** The app refuses keys that a CLI reads, that the system or the desktop takes first, that a screen reader uses, or that the terminal uses for text editing (0038/FR-008), and says why in text. The README lists the rules. (modified by 0038)
- **0036/FR-005:** The app refuses keys that another action has now, and names that action. A reset to a default that another action has now is refused the same way.
- **0036/FR-006:** A change applies at once, everywhere the old keys worked (the window, a focused terminal, the office scene), and the status bar hints and the terminal line show the new keys.
- **0036/FR-007:** The server keeps the changes in the setting `app_shortcuts`, a JSON object from an action id to its keys text, so they survive a restart. An empty text turns an action off. The server refuses an unknown action, keys that name no key, an empty focus shortcut, two actions with the same keys, and a text over 4 KiB. A stored value that this version cannot read loads as no changes.
- **0036/FR-008:** When two actions have the same keys anyway, the action higher in the table keeps them and the other has none; the Settings row and the Needs you section say which action has them.
- **0036/FR-009:** A focus shortcut stored in `focus_shortcut` before this change keeps working: the app uses it while `app_shortcuts` holds no focus change and it is not the old default `Ctrl+Shift+F12`. The server still accepts `focus_shortcut` for older clients.
- **0036/FR-010:** Digit shortcuts follow the physical top-row key, so they work on layouts where a digit needs `Shift`; the number pad does not press them. A letter that a modifier or a non-Latin layout turns into another character still presses its letter shortcut.
- **0036/FR-011:** The status bar names two shortcuts, the jump and the switcher, as key caps on one line, so it stays one line high; Settings lists every shortcut.

### Success criteria

- **0036/SC-001:** With the default keys, a test presses each app shortcut once from the window and from a focused terminal, and each runs its action; the CLI gets no input from them.
- **0036/SC-002:** A test changes a shortcut in Settings; the new keys run the action, the old keys do nothing, the status bar shows the new keys, and the server got the new `app_shortcuts` value.
- **0036/SC-003:** A test presses keys another action has, and a key a CLI reads; both are refused with a reason, and nothing is stored.
- **0036/SC-004:** The Shortcuts section has no serious or critical accessibility violation.

### Edge cases

- The person picks keys that the system takes on another OS only: the check uses the OS the app runs on; the stored text is shared, so the server, not the OS, holds the choice.
- The server refuses the save: the shortcuts stay as they were and the section shows the reason.
- `app_shortcuts` from a newer version names an action this version does not know: the server loads no changes and the defaults apply.

### Out of scope

- Keys inside one widget (arrow keys in lists, `F2` and `Delete` on a board card, the arrow keys, `Home`, and `End` to move between cards, `Alt+Arrow` to move a card, `Alt+PageDown` and `Alt+PageUp` for the next and the previous card in the card page, the formatting keys of the markdown editor, `Enter`, `Esc`) stay fixed; they follow the platform's widget conventions.
- Two-step shortcuts (a prefix key, then a key).

### Notes from Deviations

- 0003 A1 and the F-key fallback table, and 0008 D5 and D6, named fixed keys. This change replaces those keys with the defaults above and replaces the 0008 D6 rule (the focus shortcut keeps the jump key) by FR-008, which covers every pair of actions.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0036-configurable-shortcuts - 2026-12-12 - new capability; 0036 named `agent-panel`, which was at its size limit; split approved by the maintainer
- 0038-terminal-appearance-and-editing - 2026-12-17 - modified 0036/FR-004; the change itself is folded into [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md)
- 0049-settings-calm - 2026-12-17 - modified 0036/FR-002; the change itself is folded into [Settings and About](../settings-and-about/SPEC.md)
- 0083-theme-palettes-and-mode - 2026-12-20 - modified 0036/FR-002; the change itself is folded into [App appearance](../app-appearance/SPEC.md)
