# Research: Pi as an agent CLI (0053)

Facts that the plan relies on, with the evidence for each. Read on 2026-12-13 on Linux with the installed Pi 1.9.1 (npm package `@earendil-works/pi-coding-agent` and its TUI package `@earendil-works/pi-tui` 1.9.1). Paths below are inside the installed package (`dist/...`). Hands-on runs used a scratch Pi folder (`PI_CODING_AGENT_DIR` in a temporary folder) and a scratch working folder, never the person's own Pi folder.

## Checked on 1.9.1

| Topic | Fact | Evidence |
|---|---|---|
| Version | `pi --version` prints `1.9.1` and exits 0 in 0.2 s. It creates no file in the Pi folder, not even the folder itself. (`pi --help` creates `auth.json` and `models-store.json`.) | hands-on run |
| Session id form | `^[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?$`. A UUID fits. | `dist/core/session-manager.js` `assertValidSessionId` (line 15) |
| `--session-id` | Opens the session of the current folder with that id when one exists. Otherwise it prints "Warning: No project session found with id '<id>'; creating a new session with that id." and creates it. It cannot be combined with `--session`, `--continue`, or `--resume` (exit 1). With `--fork`, an existing id is an error. It never asks a question. | `dist/main.js` `validateSessionIdFlags` (284), `createSessionManager` (325 to 392); hands-on run |
| `--session` | Resolves a path, an exact local id, a partial local id, then a session of another folder. For another folder it asks "Fork this session into current directory?". | `dist/main.js` 348 to 366 |
| Session folder order | `--session-dir`, else `PI_CODING_AGENT_SESSION_DIR` (a leading `~` is expanded), else the `sessionDir` setting of the startup settings (project `.pi/settings.json` deep-merged over the global `settings.json`), else the default. | `dist/main.js` 606 to 609; `dist/core/settings-manager.js` `getSessionDir` (555) |
| Configuration folder | `--agent-dir`, else `PI_CODING_AGENT_DIR` (`~` expanded), else `~/.pi/agent`. | `dist/config.js` `getAgentDir` (517); `pi --help` |
| Default session folder | `<agent dir>/sessions/--<working folder>--`, where the working folder is the resolved absolute path with one leading `/` or `\` removed and every `/`, `\`, and `:` replaced by `-`. Pi creates this folder when it starts a session, even with no message. | `dist/core/session-manager.js` `getDefaultSessionDirPath` (293), `getDefaultSessionDir` (299); hands-on run |
| Find by id | Pi reads the first line (the header, scanned up to 1 MiB) of every `*.jsonl` file in the session folder and matches `id`. Only in a session folder other than the default one of the working folder does it also require `cwd` of the header to equal the working folder (case-folded on Windows). An unreadable file is skipped. The file name is not used. | `dist/core/session-manager.js` `findById` (1467), `readSessionHeaderForDiscovery` (432), `sessionCwdMatches` (446); `dist/utils/paths.js` `getPathComparisonKey` |
| Header | `{"type":"session","version":...,"id":...,"timestamp":...,"cwd":...,"parentSession":...}` | `dist/core/session-manager.js` 715 to 726 |
| No file before a message | A session with no user or assistant message leaves an empty session folder. | hands-on run (two starts, both folders empty) |
| `--name` / `-n` | Takes the next argument as the name, whatever it starts with (`-x /quit` is accepted as a name). | `dist/cli/args.js` 116 to 123; hands-on run |
| `--` | Every later argument is a message (or a file with a leading `@`). | `dist/cli/args.js` 61 to 70 |
| Options that turn things off | `--no-tools`/`-nt`, `--no-builtin-tools`/`-nbt`, `--tools`/`-t`, `--no-extensions`/`-ne`, `--no-mcp`, `--no-skills`/`-ns`, `--no-prompt-templates`/`-np`, `--no-themes`, `--no-context-files`/`-nc`, `--no-approve`/`-na`, `--no-session`, `--offline`; trust: `--approve`/`-a`. | `pi --help` |
| Status report form | `ESC ] 7501 ; state=<state> [:app=<app>] [:kind=<kind>] [:msg=<base64>] ESC \`. The message is at most 2048 bytes before base64; control characters are replaced. | `pi-tui/dist/program-status.js` `formatProgramStatus` |
| When reports are sent | `PI_PROGRAM_STATUS=1`: always, without a query. `0`: never. Any other value or none: Pi sends the query `ESC ] 7501 ; ? ESC \` and reports only after a reply. On stop (exit or suspend) Pi writes `state=clear`. | `pi-tui/dist/terminal.js` 203 to 217, 372 to 381, 484 to 492 |
| States | `working` (a run or a compaction; a compaction has the message "Compacting context"), `blocked` (the latest open dialog: extension select and input dialogs default to kind `question`, an extension editor dialog is `question`, sign-in is `auth`, a custom overlay only when it passes `blocked`), `done`, `error`, `idle` (start, or a cancelled run). Pi does not repeat an unchanged report. | `dist/modes/interactive/program-status-reporter.js`; `dist/modes/interactive/interactive-mode.js` 2321 to 2554, 5541 |
| Trust question | With `PI_PROGRAM_STATUS=1` in a folder with `.pi/settings.json`, the first report is `state=blocked:app=pi:kind=permission:msg=<"Trust project folder?">`, written before the trust question shows. The question also showed in a scratch folder with no `.pi` folder, because its parent folder held `.agents/skills`: Pi also looks at the parent folders, and the question offers "Trust parent folder". | hands-on run through a pseudo terminal (`script`) on Linux |
| Trust question screen | Title row "Trust project folder?", the folder, two text rows, a list of 5 entries with `→` before the selected one, a blank row, the key hint "↑↓ navigate  enter select  escape/ctrl+c cancel", a blank row, and a border row of `─`. The 0012 screen check does not find it: the list has no numbers, no row holds a question phrase it knows, and two rows (hint and border) follow the list where it allows one. | hands-on screen text; `src/modules/terminal/domain/src/services/open_question.rs` |
| Custom provider | A provider in `models.json` with `baseUrl` and `api` (for example `openai-completions`) adds a provider, so a local stub server can answer without a sign-in or a network. | `docs/models-configuration.md` |

## Not yet checked (T1)

- A continue with `--session-id` shows the earlier conversation; `/resume` lists the name; a stored file has the header id and folder (needs a first message, so the stub provider).
- In a working folder reached through a symbolic link, Pi uses the physical path (`process.cwd()`) for the session folder name and the header `cwd`.
- The states during a real run, Escape, an error, extension dialogs, sign-in, and `clear` at exit, through the office's own pseudo terminal on Linux and macOS.
- The screen rows of the first-time setup question, the missing session folder question, the fork offer, extension dialogs, and the sign-in dialog.

## Windows pseudo console (ConPTY) and OSC 7501

Nobody has checked that the Windows pseudo console passes OSC 7501 through to the office. Findings:

- `portable-pty` 0.9.0 (the crate the office uses) loads a `conpty.dll` found by the normal library search (one placed next to the server program), else the system's `CreatePseudoConsole`. It passes `PSEUDOCONSOLE_INHERIT_CURSOR | RESIZE_QUIRK | WIN32_INPUT_MODE`. It defines `PSEUDOCONSOLE_PASSTHROUGH_MODE` (0x8) but never passes it. Source: `portable-pty-0.9.0/src/win/psuedocon.rs` lines 30 to 31, 45 to 60, 83 to 91.
- Microsoft documents no list of the OSC sequences that the pseudo console passes on ([CreatePseudoConsole](https://learn.microsoft.com/en-us/windows/console/createpseudoconsole)).
- A byte capture on Windows Server 2025 showed the system pseudo console dropping an APC sequence and passing an OSC 1337 sequence, while a newer bundled pseudo console passed both ([senpi #3596](https://github.com/code-yeongyu/senpi/issues/3596)). A report that a bundled pseudo console dropped OSC 7501 was withdrawn by its author ([noctty #454](https://github.com/amanthanvi/noctty/issues/454)).
- Pi's Windows notes say nothing about OSC 7501 ([windows.md](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/windows.md)).
- With `PI_PROGRAM_STATUS=1`, Pi writes the reports without a query, so only the pseudo console decides whether they arrive.

Result: unknown. The pass-through test of T6 settles it on Windows in CI, through the office's own pseudo terminal; D8 states the branch for each result.
