# QA report: Answer from Needs you (0055)

## Delivered state

- **Head checked:** cf46bec (T1 to T11). The head moved to b308ef8 (a documentation commit) during the run; it changes no product code.
- **Build:** a debug build of the server (`cargo build -p office-harnessd`, through the floor build slot, own target folder on the SSD) and a production build of the desktop frontend (`vite build`, written outside the repository).
- **Computer:** Linux. The real display was not used: the server runs headless, and the browser runs headless with software WebGL flags.
- **Setup:** a scratch data folder under `/tmp/claude-1000/0055/qa-home`, one sub-folder per scenario, each with its own home, XDG folders, temp folder, and a stand-in login shell. The server ran with that environment and `--data-folder` only. Every CLI was a fake `sh` script of the pattern of `tests/support/fake_cli.rs` (an input box that echoes what it receives and keeps it in a file). No real CLI, credential, CLI configuration, `.env`, or office database was read or written. No window of the owner was touched. Every process started here was a child of the drivers and was ended by them; none is left.
- **Driver:** small scripts (kept in the evidence folder) that speak the real wire protocol to the real server (handshake, `needs_you.answer`, `directive.waiting.*`, `session.continue`, and the rest) and start the real `agent-call` helper from inside a fake CLI, as a CLI session would. The status hooks of the permission ask were posted by the driver to the real hook endpoint with the session secret the server gave the fake CLI.
- **Not a test run:** this is a hands-on observation with an owner-style client, not the Rust tests. The Rust tests were not re-run here.

## Result

| Scenario | Status | What was done and seen |
| --- | --- | --- |
| SC-001 answer a question, the item leaves | PASS | See below. |
| SC-002 answer while a permission ask shows | PASS (hook events posted by the driver) | See below. |
| SC-003 heading with and without a report | PASS | See below. |
| SC-004 answer while the agent works | PASS | See below. |
| SC-005 withdraw, typed but not sent, Copy | PASS for the server; Copy PARTLY OPEN | The real clipboard was not used (see Open). |
| SC-007 asleep agent, idle sleep on | PASS | See below. |
| SC-010 keyboard only | PASS in the mock-backed browser; screen reader NOT USED | See below. |
| SC-012 a new task of the person while the answer waits | PASS | See below. |
| SC-015 kill the server while an answer waits, then continue | PASS for typed once; asleep and lost cases NOT RUN | See below. |
| A real CLI agent with a sign-in | NOT RUN | See Open. |
| The real desktop app against the real server | NOT RUN | See Open. |
| macOS and Windows | NOT RUN | See Open. |

### SC-001 (server, 25 agents)

- 20 agents held a question report for the person (sent by the real helper from inside the fake CLI, as the head of the office), and 5 held a plain waiting item. Every agent was waiting for input and had its item before the first answer.
- Each item was answered with "use option B" through `needs_you.answer`, one after the other. All 25 answers were accepted. All 25 lines were typed and all 25 original items were gone (replaced by a newer event or removed) within 2000 ms of Send: the typed line took 73 to 314 ms, the item left in 127 to 377 ms. One run is in `logs/sc001-003.log`.
- The server answered `accepted` and wrote two records for the first agent, both with the person as actor: "answer accepted at place 1, to the question report of 07:52: use option B" and "answer submitted".
- Nothing was written into the fake CLI home or XDG folders (0 files before and after).
- Observation, not a failure: after the fake CLI echoed the typed line and went quiet for the 5 s quiet period, some agents showed a new plain waiting item (a new event, no report). In one run 9 of the 25 had one at the time of the check. It is not the answered item: its event id and report differ. A real CLI that replies would also bring its own new item.

### SC-002 (server)

- A. Five agents showed a question ("Do you want to proceed? (y/n)") on their screen. Each answer was accepted with the wait reason `question_on_screen`. After 2.5 s nothing was typed for any of them (the file that records what reached the terminal while the question showed was empty for all 5, and the item showed state "waits"). When the question was closed, the line was typed within 293 to 601 ms, after the screen was cleared. 0 characters reached a question.
- B. A fake CLI of the hook-capable shape (started with the office settings file and the hook secret) got a working turn, then a question report, then an answer (accepted, reason `working_on_turn`). The driver then posted `PermissionRequest` to the hook endpoint: the status became waiting for input, the item showed the answer waiting with the reason `permission_ask_open`, and after 2.5 s nothing was typed. After `UserPromptSubmit` and `Stop` the line was typed within 292 ms, with the heading of the question report.
- In the browser (mock-backed), an item of kind permission asked, bell, or failed offers no Answer button, and a plain waiting item does.

### SC-003 (server and browser)

- With a report, the line typed was: `[answer from the person to your question report of 07:49: "Use option A or B?"] use option B` followed by Enter.
- With no report: `[answer from the person] use option B` followed by Enter.
- In the browser the field is described as "Answers the done report of 08:07: The migration is done and the tests pass. 1 to 8,192 characters on one line" for an item with a report, and "This answer quotes no report 1 to 8,192 characters on one line" for one without.

### SC-004 (server, browser for the row)

- Five agents worked on a turn (output every 100 ms) and held a question report. All five answers were accepted. After 2.5 s all five items were still in Needs you with the answer state "waits", place 1, the reason `working_on_turn`, and the quote of the question report named; nothing was typed. The waiting list showed one entry each, of kind `answer`, report kind `question`, the person as sender, with its text, editable.
- After the work was released, the three answers that were not withdrawn were typed with the heading of the report and recorded as "answer submitted", and their items left.
- In the browser (mock-backed) the row reads: "Answer waits, place 1: the agent works on a turn" (`screenshots/sc004-answer-waits.png`).
- Observation: the row of a waiting answer still shows an Answer button. The server refuses a second answer by contract (SPEC, scenario 8 of US1); that refusal was not exercised here.

### SC-005 (server, browser for the rows)

- Withdraw: two waiting answers were edited ("use option C") and withdrawn through the waiting list. Each item stayed and showed the state `not_delivered`, the reason "withdrawn by the person", the text "use option C" for the field, and Answer offered again. The record reads "answer withdrawn: withdrawn by the person: use option C". After the work was released, nothing was typed for them (checked for 1.5 s).
- Typed but not sent: two agents whose input box does not show what it receives were answered. Each text was typed without Enter, and the item showed `typed_not_sent` with the reason "the text did not show at the input line" and no Answer offered. A second send was refused with "an answer was typed but not sent; open the terminal". Records: accepted, typed but not sent, refused (one each).
- In the browser (mock-backed): "Answer typed but not sent: open the terminal to send or clear it" with 0 Answer buttons; and "Answer not delivered: withdrawn by the person" with the text in a field named "Undelivered answer to ..." and a Copy button (`screenshots/sc005-states.png`). Copy put the text on the clipboard of the test page. That clipboard is a stand-in: the real clipboard plugin runs only inside the app.

### SC-007 (server)

- Three agents (each in its own folder, with a command name that makes the continue path run) were waiting for input, then idle sleep was set to 5 minutes. All three were asleep after 310 s; their plain items were still in Needs you with Answer offered. Idle sleep was then set to 1440 minutes so that the woken agents stay awake.
- Each answer was accepted with `waits_for_wake: true` and the reason `not_running` (asleep). The wake began and the line was typed 20.4 s after Send (the default period of the wake check is 20 s). Each agent had one wake record with the person as actor, one "answer submitted" record, and the status `working`.

### SC-010 (browser, keyboard only)

- With the mock-backed window, five items with reports were answered with the keyboard alone: Tab to the first Answer button (3 presses from the start of the page), Enter to open the field, type, Enter to send, five times. In each case the field took focus on its own, was found by its role and its name "Answer to <agent>", and had a description that names the report. After each Enter the row read "Answer waits, place 1: ...". After the last send, focus was on the heading "Needs you (5)". The five host calls carried the right agent, text, and report id (`logs/ui.log`).
- No mouse was used for that run. **A screen reader was NOT used.** The names and descriptions were read by the browser's accessibility tree, not heard.

### SC-012 (server)

- A lead (command: a fake CLI that keeps its environment) and a member (a fake CLI with a session store) were set up. The person typed a line into the member, so that a task opens a new session. The lead sent a task directive (named "fix login") to the member through the real helper. The person then answered the member: accepted at place 2 with the reason "behind" (1 entry ahead).
- After the task directive was delivered (about 25 s with the default timings), the item showed `not_delivered`, the reason "the agent started a new session", the text kept, and no Answer offered. The task text reached the new session; the answer text reached no session (checked over every typed file for 7.5 s). Records: "answer accepted at place 2: ...", then "answer withdrawn: the agent started a new session: use option B", once each.
- A send from the old item state while the new session was shown was refused: "the agent shows another session". After that, a fresh item of the new session took a new answer, as it should.
- The person's own task line (typing "x" and Enter into the terminal) was used to make the next task open a new session, as the automated test does.

### SC-015 (server)

- Three agents worked on a turn and held a question each; three answers waited (state "waits", reason `working_on_turn`, nothing typed). The server was killed with SIGKILL, then started again on the same data folder. The agents showed `interrupted`, the items still showed the answer waiting (reason `not_running`, interrupted), and one record each.
- `session.continue` for each agent: the line was typed exactly once, with the heading of the question report (the text occurs once in each terminal), "answer submitted" was recorded once, and the item left.
- NOT RUN here: an agent that is asleep at the start (the answer is withdrawn and never typed), and an item whose answer row is lost or unreadable (shown as lost, no text). These stay covered by the Rust lab tests only.

## Open (not run, or not fully run)

- **A real CLI agent with a sign-in:** NOT RUN. The command of the real CLI on this computer is a shell function that loads settings from the owner's real home, so it cannot run with a scratch home and no credential. No credential file was read. The hook-capable shape was covered with a fake CLI plus status hooks posted by the driver.
- **The real desktop app:** NOT RUN. The desktop frontend talks to its host only through the desktop shell's own call layer (`src/core/api`). It has no web mode that connects to the server, and the shell build needs the heavy native toolkit stack. The UI was covered with the production frontend build and the browser test mock of the e2e suite, with the server side driven directly over the wire. So the UI and the server were not seen together: the row texts above come from the mock, the answers and states from the real server.
- **Real clipboard (Copy), real focus and window behavior, real OS notification:** NOT RUN (need the real app).
- **Screen reader:** NOT USED (SC-010).
- **SC-015:** asleep-at-start and lost cases NOT RUN (above).
- **macOS and Windows:** NOT RUN. The host tests and the e2e suite run there in CI; SC-001 and SC-010 by hand on those systems are still to do.
- **Scale:** the plan counts of 20 (and 30 and 10) were seen for SC-001 only (25 agents). The other scenarios used 2 to 5 agents.
- **Rust tests:** not re-run in this QA (the earlier task logs hold them).

## Known limits of the plan (recorded, not exercised here)

- **A5:** a `/clear` that the CLI does not report keeps the session key. The office cannot tell that the session changed, so a waiting answer is still typed into the cleared session.
- **A7:** a permission prompt of a CLI with no exact permission report is answerable. Only the question check keeps an answer out of that prompt.

## Notes on the run

- The first runs of two drivers had mistakes of the driver, not of the product: a wrong request type for the report (refused by the agent allow list, so no report was made), a fake CLI whose identical output lines let the quiet period pass (it showed "waiting for input" while it should work), and agents whose role was needed before they may report (the scratch database was edited for the role and the parent, as the Rust tests do, because the wire has no placement request). Each was fixed in the driver and the scenario rerun from a fresh scratch folder. The logs in the evidence folder are from the reruns.
- No product bug was found in the scenarios above.

## Evidence

All under `.agents/work/0055-answer-from-needs-you/evidence/qa/` (the folder is ignored by git, like the other task evidence):

- `logs/` (one log per scenario and the build logs), `server-logs/` (the server log of each scratch office), `screenshots/` (browser screenshots), `driver/` (the drivers).
