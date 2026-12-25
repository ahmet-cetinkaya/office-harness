# QA report: 0110

Checked on 2026-12-25. The real programs ran in a closed box with no network, an empty home folder, and a stand-in for the model: `claude` 2.1.354, `codex` 0.177.4, `opencode` 2.5.1, `pi` 1.10.0, and `gemini` 0.74.1. The counts are from the last build, with the changes of 0109 in it, except where the table says it.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | A CLI that shows its input after 1 second; the person types a line with Enter at 30 moments. | 30 of 30 are messages of their own after the office text, and the office text has no character of them. |
| SC-002 | 30 starts with a typed briefing and a line 0 to 290 ms after the first wait, five times (test in `task_sessions`). | 150 of 150 are two messages. 30 of them ran on the last build. |
| SC-003 | Two windows send 200 keys during the sending (test in `directive_keys_wait`). | All arrive, in the order of each window. |
| SC-004 | The text never shows, is withdrawn, or cannot be typed; the session ends and a new one starts (same tests). | The kept input arrives complete and in order. The new session gets none. |
| SC-005 | Ctrl+C before the text; during a text of 8,000 bytes; while the text does not show; after a click; after a key. | Before the text nothing is typed. During it, the key arrives right after the last character. While the text does not show, the key arrives after 4 ms. No Enter follows, and the record names Ctrl+C. Behind a key it waits. |
| SC-006 | A key at 200 moments around the last check. | 200 of 200 are apart: on an earlier build 101 times the key came first and 99 times the text. |
| SC-007 | 2,000 keys to each build, in turns. | The median is 0.006 ms longer (limit 0.1 ms), measured before the pause in "A text for `gemini`" came in. Outside a sending the two builds are the same. |
| SC-008 | 20 keys to another agent during a sending. | 20 of 20, the slowest after 1.5 ms. |
| SC-009 | The person types a line with Enter while the office types, with the program stopped for about a second (3 times each) and running (3 to 6 times each). | `claude`, `codex`, `gemini`, `opencode`, and `pi`: 15 of 15 with the program stopped and 33 of 33 with it running are two messages. In 5 of the 33, on a busy machine, the first key came before the office text; then the text waited in the queue. |
| SC-009 | A key repeats 30 times a second and the wheel turns (test in `directive_keys_wait`). | The kept input runs out within 1 second. |

Not tried with the real program: `agy`.

## A text for `gemini`

Before this change `gemini` did not send a text of the office, also when no person typed: 6 of 6 stayed at the input line, and the record said that they were sent. `gemini` takes an Enter within 40 ms after a paste for a line break, and the office pressed Enter a few ms after the text showed. Now the Enter follows 0.1 seconds after the text shows, when it still stands there. 3 of 3 texts are sent.

A startup prompt is not hit, because the office types it without Enter.

## One line that stayed in `codex`

In six more runs with `codex` stopped, one line of the person stayed in its input. The office text had come after the first key, so it waited in the queue. `codex` takes an Enter that it reads together with the text before it for a line break, and a line typed while `codex` stands still is read like that. The build before 0110 does the same: 6 of 6 when the person types first or alone.
