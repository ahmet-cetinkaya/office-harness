---
status: shipped
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: keyboard-shortcuts
plan:
supersedes:
---

# 0036: Easy, configurable keyboard shortcuts

## Intent

The app shortcuts are hard to reach: every one is `Ctrl+Shift` with an F-key (`Ctrl+Shift+F1` to `Ctrl+Shift+F12`), and on most macOS keyboards the F-keys need `Fn` too. This change gives the shortcuts defaults that one hand reaches, on Linux, Windows, and macOS, and lets the person change every shortcut in Settings.

## Context

- The shortcut table comes from 0003 (agents 1 to 9, the switcher), 0007 (the office hold), 0008 (the jump to the agent that needs you), 0001 A12 (the focus shortcut), and 0033 (the region keys). This change keeps every action and changes only their keys and how the person sets them.
- Every app shortcut except the region keys also leaves a focused terminal (0008 modifies 0001/FR-017; 0033/PB-1). So a shortcut must not take a key that a CLI reads.
- Before this change only the focus shortcut could change, through the server setting `focus_shortcut`, with no screen for it.

## Defaults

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

## Requirements

- **FR-001** The app uses the defaults above, by the operating system it runs on.
- **FR-002** Settings has a Shortcuts section that lists every action with its current keys. For each action the person can change the keys by pressing them, reset them to the default, and turn them off. The focus shortcut cannot be turned off, so a terminal always has a way out. One button resets every shortcut.
- **FR-003** While the person presses new keys, no app shortcut runs. `Esc` alone cancels, and `Tab` alone leaves the control and cancels.
- **FR-004** The app refuses keys that a CLI reads, that the system or the desktop takes first, or that a screen reader uses, and says why in text. The README lists the rules.
- **FR-005** The app refuses keys that another action has now, and names that action. A reset to a default that another action has now is refused the same way.
- **FR-006** A change applies at once, everywhere the old keys worked (the window, a focused terminal, the office scene), and the status bar hints and the terminal line show the new keys.
- **FR-007** The server keeps the changes in the setting `app_shortcuts`, a JSON object from an action id to its keys text, so they survive a restart. An empty text turns an action off. The server refuses an unknown action, keys that name no key, an empty focus shortcut, two actions with the same keys, and a text over 4 KiB. A stored value that this version cannot read loads as no changes.
- **FR-008** When two actions have the same keys anyway, the action higher in the table keeps them and the other has none; the Settings row and the Needs you section say which action has them.
- **FR-009** A focus shortcut stored in `focus_shortcut` before this change keeps working: the app uses it while `app_shortcuts` holds no focus change and it is not the old default `Ctrl+Shift+F12`. The server still accepts `focus_shortcut` for older clients.
- **FR-010** Digit shortcuts follow the physical top-row key, so they work on layouts where a digit needs `Shift`; the number pad does not press them. A letter that a modifier or a non-Latin layout turns into another character still presses its letter shortcut.
- **FR-011** The status bar names two shortcuts, the jump and the switcher, as key caps on one line, so it stays one line high; Settings lists every shortcut.

## Success criteria

- **SC-001** With the default keys, a test presses each app shortcut once from the window and from a focused terminal, and each runs its action; the CLI gets no input from them.
- **SC-002** A test changes a shortcut in Settings; the new keys run the action, the old keys do nothing, the status bar shows the new keys, and the server got the new `app_shortcuts` value.
- **SC-003** A test presses keys another action has, and a key a CLI reads; both are refused with a reason, and nothing is stored.
- **SC-004** The Shortcuts section has no serious or critical accessibility violation.

## Edge cases

- The person picks keys that the system takes on another OS only: the check uses the OS the app runs on; the stored text is shared, so the server, not the OS, holds the choice.
- The server refuses the save: the shortcuts stay as they were and the section shows the reason.
- `app_shortcuts` from a newer version names an action this version does not know: the server loads no changes and the defaults apply.

## Out of scope

- Keys inside one widget (arrow keys in lists, `F2` and `Delete` on a board card, `Alt+Arrow` to move a card, `Enter`, `Esc`) stay fixed; they follow the platform's widget conventions.
- Two-step shortcuts (a prefix key, then a key).

## Deviations

- 0003 A1 and the F-key fallback table, and 0008 D5 and D6, named fixed keys. This change replaces those keys with the defaults above and replaces the 0008 D6 rule (the focus shortcut keeps the jump key) by FR-008, which covers every pair of actions.
