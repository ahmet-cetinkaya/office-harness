# QA report: 0094 An answer key is not a half-typed line

Date: 2026-12-23. System: Linux only. The CLIs were stand-ins; no real CLI ran.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| SC-001 | `answer_key.rs`: `1`, `y`, and Escape, in an exact and an estimated session, 10 agents each | 10 of 10 directives typed in each of the 6 rows |
| SC-002 | `answer_key.rs`: the 5 cases in both sessions, and Escape with no report in the exact one, 10 agents each | 0 of 10 typed in each of the 11 rows, with the reason "unsent person text waits"; 10 of 10 typed after Enter or Ctrl+U |
| SC-003 | `answer_key.rs`: idle sleep on, both sessions, 10 agents each | 10 of 10 asleep in time in both rows |
| FR-001, FR-002, PB-1, PB-2 | unit tests of `question_keys`, `standing_question`, `hook_sessions`, and `person_input` | pass; the older tests are unchanged |
| PB-3 | wait reasons in `answer_key.rs`, older tests of `directive_bridges` | pass |

Without the change of the input line (T4), the 6 rows of SC-001 and the 2 of SC-003 fail, and the 11 of SC-002 pass.

The 2 seconds of SC-001 were measured in 6 runs of the 6 rows: the slowest directive came 1.74 seconds after nothing else held it. The test in the repository allows 5 seconds more, so that a busy machine does not fail it.

## Hands-on in the built app

A stand-in drew a framed choice beside a moving sign. The keys were typed in the terminal of the app.

- `1` at the choice, with no Enter, while a directive waited: the list said "a person typed in the last 30 seconds", and the directive arrived 30 seconds after the key.
- "half a line" before the choice, then `1`: after 60 seconds the directive still waited, with "unsent person text waits". It arrived 30 seconds after Enter.

## Found on the way

- The first version of the server tests used a quiet period of 0.4 seconds, and the two sleep tests then failed at times. The item in "Needs you" still counted as a permission ask after the question had gone, and that keeps an agent awake (0018/FR-002 b). In an estimated session this happened whenever the quiet period was shorter than the second after which a question counts as gone. The code of the items is older than this change and was not touched. The tests now use 2 seconds, and the default is 5. In the exact session the cause was not traced to the end; it was not seen again with 2 seconds.
- A permission ask can be reported after the screen already showed its question and the person already typed there. Both keys then count as one run, so two keys at one dialog are never let go.

## Not done

- A real CLI was not tried. Whether each CLI takes a number key without Enter is not known.
- macOS and Windows were not seen. The server tests of this change run on Unix only.
