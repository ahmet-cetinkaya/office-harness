# Research: the form of a reference for each supported CLI (0091/A5, T8)

Checked on 2026-12-21, offline: `--version`, `--help`, the installed documentation, and strings of the installed program. No sign-in, no message sent, no network.

| CLI | Program | Version | Form | How it was checked |
|---|---|---|---|---|
| Claude Code | `claude` | 2.1.341 | `@path#L<a>-<b>`, `@path#L<a>` | `--version`. The help text has no mention of file mentions. The installed program holds the line-range readers `^#L(\d+)$` and `L(\d+)(?:\s*(?:[-\u2013\u2014]\|to)\s*L?(\d+))?`, so a `#L` suffix on a file mention is read as a line range. Proven with a signed-in run of 2.1.354 (see the last section). |
| Codex | `codex` | codex-cli 0.177.4 | `<path>:<a>-<b>`, `<path>:<a>` | `--version`, `--help`. No documented line-range syntax, so the plain text form is used. The model reads the text and opens the file itself. |
| Gemini CLI | `gemini` | 0.70.0 | `<path>:<a>-<b>`, `<path>:<a>` | `--version`, `--help`, the bundled `docs/reference/commands.md`. Its `@<path>` mention has no line suffix (0 uses of `#L` in the document), so the colon form is used and the agent opens the file itself. |
| opencode | `opencode` | 2.5.1 (path of the installed package; `--version` fails in the read-only sandbox) | `<path>:<a>-<b>`, `<path>:<a>` | `--help` fails in the sandbox on its log file. No documented line-range syntax, so the plain text form is used. |
| pi | `pi` | 1.10.0 | `<path>:<a>-<b>`, `<path>:<a>` | `--version`, the installed `docs/cli.md`: `@path` includes a whole file in the first prompt only, with no line suffix, and not for a message typed later, so the colon form is used. |

Every CLI other than Claude Code reads the colon form as plain text: no parsing is needed, so the form cannot fail to be read. An old-side reference (`<path>:<a>-<b> (old side, ...)`) is plain text for every CLI.

No Deviation: no CLI refuses a form of A5. If a later `claude` stops reading `@path#L`, the fallback is the colon form, a one-line change in `ReferenceForm::for_program` (`src/modules/agent/domain/src/services/references/message.rs`).

## Result of the owner step

Run on 2026-12-22 with a signed-in `claude` 2.1.354, in print mode with no tools, so the model could not open a file itself. The file had 6 lines, each with its own marker word.

| Text in the prompt | Lines that `claude` saw |
|---|---|
| `@src/a.rs#L3-4` with a note after it | 3 and 4 only |
| `@src/a.rs#L5` | 5 only |
| `src/a.rs:3-4` | none attached, as expected for the plain text form |

So the `@path#L` form attaches exactly the named lines, and a note after it does not disturb the range. Not covered: the same line typed into an interactive session of a signed-in `claude`.
