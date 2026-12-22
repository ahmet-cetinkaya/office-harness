# QA report: 0093 A question on the screen shows as asks permission

Date: 2026-12-22. System: Linux only. No real CLI ran with the new build; the CLIs were seen in recordings that were made before it.

## Automatic checks

| What | Result |
|---|---|
| Question lines on cleaned copies of the recorded screens of `gemini` 0.74.1 and `opencode` 2.5.1, each also with a moving sign and made times (SC-001, FR-003) | 9 of 9 dialogs found after the quiet period, 0 of 4 screens without a dialog |
| Quiet screens of `pi` that the tests hold (7), and made screens in the style of `claude`, `codex`, and `agy` (SC-007) | 0 question lines |
| Standing question with made times: moving sign, moved mark, redraw, second question | pass |
| Bridge: open, end with and without work, exact, late, first report, exit, stop, lost start, lost end | pass |
| Server with a stub CLI: one item and one notification beside a moving sign, work after the answer, dismissed item, sleep, temp, answered question on the screen of a working agent | pass |
| Existing tests of exact sessions, items, sleep, notifications, and temps (SC-005) | pass, unchanged |
| A directive into a framed choice | typed and submitted by the old check; waits with the new one |

## Hands-on in the real app

A stub drew the approval of `opencode` with a sign that moved every 80 ms.

- After 5 seconds the agent showed `waiting for input`, and "Needs you" showed "asks permission", with 1 item and 1 notification. They stayed so for 6 seconds under the moving sign.
- One second after Enter the agent showed `working`, and the item was gone.
- The Office view shows only the status at the desk and the count of the floor; "asks permission" is in "Needs you" and in the notification. No code of the app changed.

## Found and fixed in review

- A CLI that was slow to stop could still open an item after the stop.
- A first report that ended the turn left "asks permission" on the item.
- After an ask that changed no status, the next redraw could give a new item.

## Not done, or seen with less than the spec asks

- SC-002, SC-003, SC-004, and SC-006 name counts of 10 agents, 50 texts, and 10 minutes. The tests show each behavior once per run and not in these numbers.
- `codex` and `agy` screens were made from the texts of the programs, not recorded.
- macOS, Windows, other releases of the CLIs, and a real CLI with this build were not seen.
- Known gaps: "Password:" and "Continue?" are not found (A2), and quoted dialogs or sentences that name both keys can give a false call (A3).
