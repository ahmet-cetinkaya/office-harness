# QA report: 0102 Rename the current session of an agent

Date: 2026-12-23. System: Linux only.

## Automatic checks

These tests use stand-ins for the CLIs.

| Criterion | Evidence | Result |
|---|---|---|
| SC-001 | `session_rename.rs`: 10 renames of a working agent | 10 of 10 in the list at once, 0 turns interrupted |
| SC-004 | `session_rename.rs`: subtree, itself, member, switch off, hold, limit, name of the person | 7 of 7 refused and recorded; after the clear the rename is taken |
| SC-005 | `rename_session_handler.tests.rs` | 6 of 6 refused, the old name stays |
| SC-006 | `session_rename.rs` (list, record, events), `session_rename_cli.rs` (typed line, answer to a prompt report) | the placeholder in 5 of 5, the value in none |
| SC-007 | `session_rename.rs` (restart), `session_rename_cli.rs` and `session_names.rs` (continue) | the name stays in 2 of 2 |
| SC-010 | `session_rename_cli.rs`: paste mode off; a command that never shows; a click; a letter typed and deleted; `name_command_writer.tests.rs` and `person_input.tests.rs`: a letter right before the paste | nothing typed; two tries and an empty line; no character of the person removed; the next directive arrives alone |
| SC-011 | `session_rename_cli.rs` (switch off, saved secret), `send_directive_rename.tests.rs` (lost right, hold, lost place) | dropped with its reason; the value is not in the typed line |
| SC-012 | `session_rename_cli.rs` | after the clear no name, after the saved secret the placeholder |
| FR-006 | `session-rename.spec.ts`: 4 tests, normal and 360 px width | pass |

## Real CLIs in a closed box (SC-002, SC-003, SC-009)

A container with no network, an empty home, and a stub model that counts and keeps each request. The built server started each CLI on a pty. Each name was read from the data of the CLI. The 5 names hold `@`, `/`, `$HOME`, quotes, a backtick, and `#`.

| CLI | Names that arrived | Model requests from the renames | Rename while it works |
|---|---|---|---|
| `codex` 0.177.4 | 5 of 5 | 0 | `waiting`, shown after the turn |
| `pi` 1.10.0 | 5 of 5 | 0 | `waiting`, shown after the turn |
| `opencode` 2.5.1 | 5 of 5 | 0 | `shown` at once |
| `claude` 2.1.354 | 5 of 5, each after the next message; one more after a continue | 0; the 5 requests are the 5 messages | not run |

In no CLI did a request hold a text about the name.

A rename before the first prompt: `codex` and `pi` answer `office_only`, because they have stored no session yet; `claude` answers `waiting`; `opencode` answers `shown`.

## Hands-on in the built app (SC-008)

A real server and the real window, with a scratch home and a stand-in for `claude`. 8 of 8 checks passed, with the keyboard alone: 9 presses of Tab reach "Rename", the field takes the focus, Enter saves, the list and the server have the name, the line says "name not in the CLI", and the focus goes back to "Rename". A rename from elsewhere showed within 2 seconds, Escape kept the name, and an empty field cleared it.

## Found on the way

- In the box, `codex` opened its file list also after a paste when the last word of the name started with `@`. The Enter then took an entry of the list and sent nothing. The typed line now ends with a space, and after the Enter the office looks whether the line is gone (plan D5d). After this fix `codex` and `pi` ran again. `opencode` and `claude` did not, because nothing is typed into them.
- The added words in the default text of the team lead are shorter than planned. With the planned words the text was longer than the 4,000 characters that a person can save (plan D8).

## Not done

- In the box the person gave each name. A rename by an agent ran against the stand-ins only. Both use the same path to the CLI.
- In the box, the office never saw `opencode` as idle, because it has no status hooks. Its rename does not depend on the status.
- No real model, no signed-in account, no `agy`.
- macOS and Windows were not seen.
- The full server suite and the full Playwright run were not run here; they run in CI.
