# QA report: 0106 A quiet start, and only the change typed

Date: 2026-12-24. System: Linux only.

## The real programs in a closed box (SC-003, SC-006)

A real server started the installed programs in their normal window. The box had no network, an empty home folder, read-only programs, and a stand-in model that kept each request. A marker word stood in the persona, so the request shows whether the briefing arrived.

| Program          | New session                    | Continued session, changed text                                         | Change while it runs |
| ---------------- | ------------------------------ | ----------------------------------------------------------------------- | -------------------- |
| `claude` 2.1.354 | the word in the system prompt  | the new word in the system prompt, no note                              | one note             |
| `codex` 0.177.4  | the word in the developer text | the first word stays, one note with the new one                         | one note             |
| `opencode` 2.5.1 | the word in the system prompt  | the new word in a "system update" of the program, no note of the office | one note             |
| `pi` 1.10.0      | the word in the system prompt  | the new word in the system prompt, no note                              | one note             |

- **SC-006:** 4 of 4 new sessions, and 3 of 3 continued sessions of `claude`, `opencode`, and `pi`.
- **SC-003:** two `opencode` agents in one folder at the same time: 10 of 10 requests of each hold their own word, and 0 hold the word of the other. The person's own `instructions` entry stayed in all of them.
- No text of the office showed in the chat of `claude`, `codex`, `opencode`, or `pi` at a new start.
- All instructions files were gone after the agents stopped, and no session was recorded as not hidden.
- An `opencode` file in a data folder with `[`, `{`, `?`, `*`, and a space in its name was read.
- `pi` reads the person's `APPEND_SYSTEM.md` only when no option passes such a text. With that file the office typed the briefing, and the request held both texts.
- Into a `pi` with `-p` or `--mode json` the office typed nothing.

`opencode` keeps the text of its first start in a continued session and adds the new one with the sentence that the old one no longer applies.

## Automatic checks

These checks ran before the documents of Needs you (0107) came in from the main line. The pull request names the checks of the final content.

| Criterion | Evidence                                                                                                    | Result                                                                                                   |
| --------- | ----------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| SC-001    | the start test of each program                                                                              | setting for 4 of 4, first prompt for 2 of 2                                                              |
| SC-002    | `briefing_update.rs`, `pi_briefing_start.rs`                                                                | one note with the new lead only                                                                          |
| SC-004    | `briefing_start.tests.rs`, `claude_briefing_start.rs`, `pi_briefing_start.rs`, `opencode_briefing_start.rs` | pass                                                                                                     |
| SC-005    | the refusal and version tests of the four programs                                                          | pass                                                                                                     |
| SC-007    | `confine.rs`, `opencode_briefing_start.rs`: two hidden agents of one server                                 | each lists and reads its own file alone, also through a second and a third path to the folder            |
| SC-008    | `opencode_briefing_start.rs`                                                                                | no file holds the value after a save or a replace; a database that refuses the change puts the file back |

## Not done

- macOS and Windows were not seen. On macOS and Windows the files of the sessions are not hidden from each other (0080).
- No model of a provider was asked, so nothing says how well a model follows the text.
- The owner has not yet looked at a change of a real agent.
