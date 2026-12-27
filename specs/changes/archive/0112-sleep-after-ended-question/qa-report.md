# QA report: 0112

Checked on 2026-12-27 with automated tests on Linux. The change has no user interface.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | 10 agents ask on their screens and get an answer. In this test the office always sees the end of a question later than the quiet period. | 10 of 10 go to sleep, and 10 of 10 items are still in Needs you. |
| SC-002 | The same 10 agents, watched for 3 times the idle time before the answer. | 0 go to sleep. |
| SC-003 | An item with a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a report, then a question, then its end. | 7 of 7 keep the agent awake. |

Without the change, the tests of SC-001 and of the item rule fail.

Tests: `ten_agents_sleep_with_their_items_after_their_questions_and_not_before` in `screen_question.rs`, and `an_item_keeps_the_agent_awake_only_until_its_last_question_ended` and `an_ended_question_does_not_hide_an_earlier_cause` in `idle_sleep_gate.tests.rs`.

## Not tried

- A real CLI with a real pause of the server.
- Windows and macOS.
