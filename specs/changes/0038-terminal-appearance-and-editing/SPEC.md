---
status: approved
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: server-and-terminal
plan:
supersedes: 0001/FR-017 (as modified by 0003, 0007, 0008, and 0036), 0036/FR-004
---

# 0038: Terminal appearance and text-edit keys

## Intent

The terminal has one fixed look (12 px monospace on an 18 px line), and the text-edit keys that people use in every other text field either do nothing useful or do something else in it. This change lets the person set the terminal's font, text size, line height, and cursor shape in Settings, and makes the common text-edit keys work in the terminal on Linux, Windows, and macOS.

## Context

- A focused terminal sends every key to the agent's CLI except the app shortcuts (0001/FR-017, modified by 0003, 0007, 0008, and 0036). The CLI is a shell or an AI CLI that reads its input through a line editor, most often readline or a line editor with the same key bindings.
- The terminal view uses xterm.js. Without this change, xterm.js sends `Ctrl+Backspace` as `^H` (most line editors delete one character), `Ctrl+Delete` as `CSI 3;5~` (most line editors ignore it), and nothing for `Cmd` with an arrow; it has no keyboard selection, and copy and paste depend on the webview.
- Common terminals solve this in two ways, and this change follows them. Some keys become the control code that line editors bind to the same edit; a terminal in an editor sends `^W` for `Ctrl+Backspace` and `ESC d` for `Ctrl+Delete`, and on macOS `ESC b` and `ESC f` for `Option+Left` and `Option+Right` and `^A` and `^E` for `Cmd+Left` and `Cmd+Right`. Selection, copy, paste, and select all stay in the terminal window; the program never sees them. Terminals on Linux and Windows copy and paste with `Ctrl+Shift+C` and `Ctrl+Shift+V` and select all with `Ctrl+Shift+A`, because `Ctrl` with a letter is a control code; macOS uses `Cmd`, which never reaches a terminal.
- The webview's own clipboard reading asks the person first on Linux and macOS, or refuses, for text that another app copied. The app reads and writes the system clipboard itself, and lets the webview use only the read-text and write-text commands.

## Keys

The program gets a key's sequence; the view does the rest itself, and the program gets nothing for those keys.

| Keys                            | Linux and Windows                                     | macOS                                                            | Goes to                                                                                 |
| ------------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Word left / word right          | `Ctrl+Left` / `Ctrl+Right`                            | `Option+Left` / `Option+Right`                                   | program: `CSI 1;5D` / `CSI 1;5C` (Linux, Windows, unchanged), `ESC b` / `ESC f` (macOS) |
| Delete the word before / after  | `Ctrl+Backspace` / `Ctrl+Delete`                      | `Option+Backspace` / `Option+Delete`                             | program: `^W` / `ESC d`                                                                 |
| Line start / line end           | `Home` / `End`                                        | `Home` / `End`, `Cmd+Left` / `Cmd+Right`                         | program: the xterm.js `Home` / `End` sequence (unchanged); `^A` / `^E` for `Cmd`        |
| Delete to line start            | (none)                                                | `Cmd+Backspace`                                                  | program: `^U`                                                                           |
| Select by character or line     | `Shift+Left`, `Shift+Right`, `Shift+Up`, `Shift+Down` | the same                                                         | view                                                                                    |
| Select by word                  | `Ctrl+Shift+Left` / `Ctrl+Shift+Right`                | `Option+Shift+Left` / `Option+Shift+Right`                       | view                                                                                    |
| Select to line start / line end | `Shift+Home` / `Shift+End`                            | `Shift+Home` / `Shift+End`, `Cmd+Shift+Left` / `Cmd+Shift+Right` | view                                                                                    |
| Copy                            | `Ctrl+Shift+C`                                        | `Cmd+C`                                                          | view                                                                                    |
| Paste                           | `Ctrl+Shift+V`                                        | `Cmd+V`                                                          | view, which sends the text to the program as a paste                                    |
| Select all                      | `Ctrl+Shift+A`                                        | `Cmd+A`                                                          | view                                                                                    |

## Requirements

- **FR-001** Settings has a Terminal appearance section where the person sets the font family, the text size, the line height, and the cursor shape, saves them, and resets them to the defaults. The defaults are the app's monospace font, 12 px, 1.5, and a block cursor.
- **FR-002** The server keeps the appearance in the setting `terminal_appearance`, a JSON object with any of `font_family` (at most 200 characters: letters, digits, spaces, and `,` `-` `_` `.` `'` `"`, because the terminal writes the family into a style rule), `font_size` (a whole number from 8 to 32), `line_height` (a number from 1.0 to 2.0), and `cursor_style` (`block`, `underline`, or `bar`). A field that is not there keeps its default, and the empty text keeps every default. The server refuses any other field, a value out of range, and a text over 1 KiB, and the section shows the reason. A stored value that this version cannot read loads as the defaults.
- **FR-003** A saved appearance applies at once to every open terminal in the window that saved it, which fits its rows and columns to the new cell size and sends the new size to the agent, and to every terminal that opens later. Another open window uses it when it opens again.
- **FR-004** While a terminal of a running agent has the focus, the keys that the table sends to the program send the sequence it names. Every other key that the table does not name keeps its xterm.js sequence.
- **FR-005** The selection keys start a selection at the terminal cursor, or extend the selection that these keys made, and send nothing to the program. A word is a run of characters that are not spaces; a line is one row of the terminal. A mouse selection replaces the keyboard selection, and the next selection key starts from the cursor again.
- **FR-006** Copy puts the selected text on the system clipboard; with no selection it does nothing. Paste reads the system clipboard, with no question from the webview, and sends its text as a paste, so a program that asked for bracketed paste gets the paste markers. Select all selects the whole scrollback and the screen. These keys also work in the terminal of a stopped agent, except paste, which needs a running agent.
- **FR-007** While the program shows a full-screen view (the terminal's alternate screen), the selection keys go to the program as their xterm.js sequences, because a full-screen program uses them itself.
- **FR-008** The app refuses the keys of the table as an app shortcut (0036/FR-004), and says that the terminal uses them for text editing.

## Modified requirements

- **0001/FR-017** (as modified by 0003, 0007, 0008, and 0036): WHILE an agent's terminal has keyboard focus, THE SYSTEM SHALL send every key to the agent's CLI except the app shortcuts that approved changes let out of a terminal and the keys that the view takes for text editing (FR-004 to FR-007): the selection keys outside a full-screen view, copy, paste, and select all. The keys that the table sends to the program send the sequence it names.
- **0036/FR-004**: The app refuses keys that a CLI reads, that the system or the desktop takes first, that a screen reader uses, or that the terminal uses for text editing (FR-008), and says why in text. The README lists the rules.

## Success criteria

- **SC-001** A unit test maps every row of the table, on both platform groups, to its sequence or view action, and maps an unnamed key to nothing.
- **SC-002** A test saves a new appearance in Settings; the open terminal shows the new font size, line height, font family, and cursor shape at once, the server got the new `terminal_appearance` value, and a reset returns the defaults.
- **SC-003** A test selects text with the selection keys, copies it, and finds the text on the clipboard; select all selects the output; paste sends the clipboard text to the agent; and the agent gets no input from the selection and copy keys.
- **SC-004** A test presses `Ctrl+Backspace` in a running terminal, and the agent gets `^W`.
- **SC-005** The Terminal appearance section has no serious or critical accessibility violation.

## Edge cases

- The system refuses the clipboard (no permission or no clipboard): the terminal says that the clipboard could not be used, and sends nothing.
- A font family that is not installed: the terminal falls back to the next font in the family list, then to the app's monospace font, as a browser does.
- The person stored one of the table's keys as an app shortcut before this change: the app shortcut wins, as the shortcut table comes first; the Shortcuts section shows the refusal at the next change.
- A selection that runs past the left or right edge of a row continues on the row before or after it.
- The clipboard holds no text (it is empty, or holds an image): paste says that the clipboard could not be used, and sends nothing.
- On Windows, `cmd.exe` and PowerShell in its default Windows edit mode can ignore `^W`, so `Ctrl+Backspace` deletes nothing there; line editors with Emacs key bindings delete the word.

## Out of scope

- Color themes and the cursor blink; the terminal keeps following the app's light and dark scheme.
- A per-agent appearance; one appearance applies to every terminal.
- Changing which keys do what; the table is fixed, apart from the app shortcuts.
- `Ctrl+C` as copy; it stays the interrupt key for the program.

## Deviations

- The clipboard goes through the Tauri clipboard plugin, a new dependency (owner-decided 2026-12-11), not the webview's clipboard, because the webview asks the person before it reads text that another app copied. The webview gets only the read-text and write-text permissions.
- `Ctrl+Backspace` sends `^W` on Windows too, where before xterm.js sent `^H`. A shell that does not bind `^W` deletes nothing for the key, where `^H` deleted one character. A hands-on check on Windows is still open.
