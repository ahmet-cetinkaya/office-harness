# QA report: Wake an asleep agent on a directive or a report (0059)

## Delivered state

- **Head checked:** 12b5e4b (branch `feat/0059-wake-on-directive`, merge of main). No product file was changed in this QA.
- **Build:** a debug build of the server (`cargo build -p office-harnessd`, with a build lock shared by all builds, in the existing target folder of the branch). The binary was copied once and every run used that copy.
- **Computer:** Linux. Headless: no display variable, no window of the owner was touched. No desktop frontend was built or run in this QA (see Open).
- **Setup:** one scratch data folder per scenario under a scratch folder outside the repository, each with its own home, XDG folders, temp folder, and a stand-in login shell. The server ran with that environment and `--data-folder` only. Every CLI was a fake `sh` script of the pattern of `tests/support/fake_cli.rs`: an input box that records what it receives, a first start that prints a ready line and waits, a continue (`--resume`) that either takes input or ends within a second, and a sign-in status answer that a flag file flips to "not signed in". No real CLI, credential, CLI configuration, `.env`, or office database was read or written.
- **Driver:** small scripts (kept outside the repository, with the logs) that speak the real wire protocol to the real server (handshake, `directive.waiting.list`, `directive.waiting.withdraw`, `wake.start`, `needs_you.answer`, `agent.stop`, `agent.archive`, `agent.delete`, `schedule.save`, `schedule.run_now`, `schedule.history`, `agent.actions`) and run the real `agent-call` helper from inside a fake CLI, as a CLI session would (`directive.send`, `report.send`). The role and parent of each agent were set in the scratch database while the server was stopped, as the 0055 QA did, because the wire has no placement request. Counts of notifications and holds were read from the scratch database (read only).
- **Idle sleep:** the lowest setting (5 minutes) was used, with the default timings of the server (check period 20 s, stop grace 10 s). Each run therefore waited 310 to 330 s for its receivers to fall asleep. A lead falls asleep only after its members are asleep, so a member that must send a report was put to sleep too and woken by the person's Wake before it sent.
- **Not a test run:** this is a hands-on observation with an owner-style client, not the Rust tests. The Rust tests were not re-run here.
- **Processes:** every server was started by a driver and ended by it (or killed on purpose in scenario 7); none is left.

## Result

| Scenario | SC and edge rows | Status | What was seen |
| --- | --- | --- | --- |
| 1a directive from a lead to an asleep member | US1 1, 5, 7; SC-001 shape | PASS | One case, not 20. See below. |
| 1b report from a member to an asleep lead | US1 2; SC-002 shape | PASS | One case, not 10. See below. |
| 1c 3 directives and 2 reports to one asleep lead | SC-003, FR-001 | PASS | One wake entry, five entries typed in accept order. One surprise on the answer text (see Surprises). |
| 2 receiver whose CLI cannot continue | US1 8; SC-008 shape | PASS | Refused at sending, recorded in the sender's record, nothing started. One directive and one report, not 10. |
| 3 sign-in refusal and a continue that ends | US2 1, 2, 4; SC-004, SC-009 shape; edge rows | PASS | Withdrawn once in each record with the reason, one notification per failed wake, no hold, no new session. Not at the scale of SC-004. SC-010 (temps) NOT RUN. |
| 4 the person's Wake during a wake on directive | US2 6; SC-006 shape; PB-7 | PASS | `{"joined": true}`, one person entry, no second start, the Conflict texts of OD-17. Falls back once when the continue ends. |
| 5 the person withdraws the only entry before the start | US2 5 | PASS (going-to-sleep window only) | Nothing started, `not_continued`, receiver stays asleep, no notification. |
| 6 stop, archive, delete of the receiver during the wake | edge rows | PASS | Entries withdrawn once in both records, nothing typed. Delete alone is refused by the archive rule (0044). |
| 7 server killed before the wake began | PB-1, edge row | PASS for the "before the wake" row. "While a wake runs" NOT RUN | Entry kept, no wake at the start, a later directive makes the wake, both typed in order. |
| 8 scheduled directive to an asleep agent | 0025/FR-010 as modified | PASS | Alone: the run wakes its target. Joined: result `waiting` then `submitted`. `failed` with the wake's reason NOT RUN. |
| 9 answer from Needs you to an asleep agent | 0055/FR-003, FR-001 | PASS | Alone: wakes and types once. Joined before the start: person entry, both typed in order. At the stage `checking`: NOT RUN. |
| SC-001 (20 directives), SC-002 (10 reports), SC-004, SC-005, SC-006, SC-007, SC-008, SC-009 (10 each) at scale | | NOT RUN | Only the shapes above were seen, one to four cases each. |
| SC-005 refusal of stopped, exited, failed, interrupted receivers | | PARTIAL | Seen only for a failed receiver (a later report to a lead that failed). The other statuses were not sent to. |
| SC-007 directive accepted while the receiver goes to sleep | | PARTIAL | Seen once (scenario 5, second receiver): kept, then woken and typed. Not 10 rounds. |
| SC-010 temps | | NOT RUN | |
| A real CLI agent with a sign-in | | NOT RUN | See Open. |
| The real desktop app against the real server | | NOT RUN | See Open. |
| macOS and Windows | | NOT RUN | See Open. |

## Scenario details

Times are seconds since the start of the run that is named. "Typed" is the raw text that reached the fake CLI's terminal.

### 1a Directive to an asleep member (US1 1, 5, 7)

- A lead (running, sending from inside its fake CLI through the real helper) sent "run the tests" to an asleep member whose CLI can continue.
- The answer to the lead: `{"delivery":"waiting","position":1,"wake":"asleep_being_woken"}`.
- The waiting list right after: one entry, place 1, reason code `being_woken`, stage `waking`.
- Wake events of the member: `waking` (333.45), `checking` (333.57), `continued` final (353.57). The text was first seen in the terminal at 353.80, 0.24 s after `continued` and 20.7 s after sending. Nothing was typed before that.
- The member's CLI had two starts: the first, and one continue (`--resume`). The typed text was `run the tests` followed by Enter.
- The member's record has one wake entry, actor the lead, detail "a directive from LeadA". The lead's record shows no wake.

### 1b Report to an asleep lead (US1 2)

- A member sent a report to its asleep lead. The answer: `{"delivery":"waiting","position":1,"receiver":"parent","wake":"asleep_being_woken"}`.
- Wake events: `waking`, `checking`, `continued` final (20.1 s after `waking`). Typed at 374.68, 0.24 s after `continued`: `[report from MemberB (<id>): info] tests are green` followed by Enter.
- The lead's record: the report entry, then one wake entry with the member as actor and detail "a report from MemberB".

### 1c SC-003 (three directives from the parent, one report each from two members)

- The three directives and the two reports were sent by three senders at once. All five answers came back within 301 ms. The waiting list (accept order): report 1 (place 1, reason `being_woken`, stage `checking`), report 2, directive D1, D2, D3 (place 5).
- One wake entry in the lead's record (actor: the member whose report came first). One `waking`, one `checking`, one `continued`. The CLI had two starts.
- Typed order: report 1, report 2, D1, D2, D3, the order of the waiting list. All five were typed after `continued`.
- Surprise (see below): only the entry that started the wake got `"wake":"asleep_being_woken"` in its answer; the other four got `{"delivery":"waiting","position":N}`.

### 2 Receiver whose CLI cannot continue (US1 8)

- A receiver whose command does not support continuing a session, asleep: a directive was refused with code `refused` and the text `the agent is asleep and its session cannot be continued: PlainM (the agent's command does not support continuing a session)`. The same for a report to an asleep lead of that kind.
- The refusal is in the sender's record (result field `invalid: the agent is asleep and its session cannot be continued: ...: run the tests`) and, for the directive, also in the receiver's record. No wake event, no start, nothing waiting, the receiver stayed asleep.

### 3 Failed wakes (US2 1, 2, 4; SC-004 and SC-009 shapes)

- A: a continue that ends at once (exit code 1), two directives from the lead. One wake entry. Wake events: `waking`, `checking`, `not_continued` final 0.2 s later with the reason "the wake did not continue the session: the CLI ended 0 s after the continue, with exit code 1". The receiver showed `failed`. Typed: nothing. Waiting list: empty. CLI starts: the first and the one continue, no new session. Each of the two directives is withdrawn once in the receiver's record and once in the lead's record, with that reason ("withdrawn before typing: ..."). Notifications of the receiver: one new, `failed`. Holds in the database: 0.
- B: the sign-in status answers "not logged in", two directives. One wake entry (its result field carries the sign-in message). Wake events: `waking`, `checking`, `not_continued` final with the reason "the continue did not start: ... not signed in ...". The receiver showed `failed`, the CLI was not started again (one start in total). Both directives are withdrawn once in each record with the sign-in reason. One new notification, `failed`. Holds: 0. Nothing typed.
- C: an asleep lead whose continue ends at once, a report from a member. `waking`, `checking`, `not_continued` final; the lead showed `failed`; the report is withdrawn once in the lead's and the member's record. A later report from a second member was refused: "the agent is not running: LeadE", recorded. One new notification for the lead. Holds: 0.

### 4 The person's Wake during a wake on directive (US2 6, PB-7)

- Press at once (stage `waking`): `{"joined":true}`. A second press right after: Conflict "the agent is already being woken". The wake events showed a second `waking`, then `checking`, then `continued` final. The receiver's record: the wake entry of the sender, and one person entry "joined the wake of a directive from LeadX". One continue only. The directive was typed once.
- Press 6 s later (stage `checking`): `{"joined":true}` again; the second press: Conflict "the agent is no longer asleep". One person entry, one continue.
- A press after the wake ended: Conflict "the agent is no longer asleep".
- With a continue that ends at once and the person's press during the sign-in check (a check slowed to 4 s): `{"joined":true}`. After the continue ended, the office fell back once to a new session (record: "new session: the CLI ended 0 s after the continue, with exit code 1", actor the office). The wake events ended with `new_session` final. The directive was typed into the new session. One person entry; no hold.

### 5 The person withdraws the only entry before the start (US2 5)

- The receiver's CLI ignored the stop signal, so going to sleep lasted the stop grace (10 s). A directive accepted in that window waited with reason `being_woken`, stage `going_to_sleep`. The person withdrew it (`{"withdrawn":true}`). When the receiver was asleep, the wake events were `waking` and `not_continued` final with the reason "no entry waits for the wake". The record has the wake entry with the office as actor ("a wake on directive; not continued: no entry waits for the wake"). The receiver stayed asleep, with one start in total, nothing typed, and no notification added. The sender's record shows "entry_withdrawn: withdrawn by the person".
- The window between the accept and the start of a normal wake is below 100 ms and was not hit. This scenario covers the wait for the going-to-sleep end only.
- A second receiver in the same window kept its directive. It waited at place 1 with the reason "going to sleep", then was woken after it was asleep and typed once (SC-007 shape, one round).

### 6 Stop, archive, delete during the wake

- Stop during `checking`: the receiver became `stopped`, nothing was typed, the directive is withdrawn once in each record: "M1 is no longer running".
- Stop in the going-to-sleep window: the stop request waited for the end of that window (about 10 s), then the receiver showed `stopped`, the wake ended `no_longer_asleep`, the entry is withdrawn once in each record, nothing typed.
- Archive during `checking`: withdrawn once in each record with "the agent was archived", nothing typed. After the archive and then a delete of the archived agent: the same, plus the delete record.
- A delete of an active agent is refused by the archive rule: "is active; archive it first". The wake went on, as it should (not a defect).

### 7 Server killed before the wake began (PB-1)

- Four receivers asleep (the first trial was enough). A directive was accepted and the server was killed with SIGKILL at once after the answer (0.0 s). On restart the receiver was `asleep`, the entry still waited, the record has "kept across the server restart: 1 waiting entry". 12 s after the restart: no wake event, one start in total, nothing typed. A later directive from the lead made the wake (place 2, answer with `wake`), and "kept directive" and "second directive" were typed in that order, once each, after one continue.
- A kill in the going-to-sleep window left the receiver `interrupted` at restart, with the entry kept (reason `not_running`, status `interrupted`) and no wake after 15 s. This is the status that a kill leaves for a running agent, not the asleep row.
- NOT RUN: a kill while a wake runs (the check period).

### 8 Scheduled directive to an asleep agent

- Run now on a schedule of an asleep target with no other wake: the run woke the target (a wake entry with the schedule as actor), and its result went from empty to `submitted` after about 20 s. The text was typed once.
- Run now while a wake on directive of the target ran: no second wake. The result was empty, then `waiting` with the reason "place 2 in the queue", then `submitted` 25 s later. Typed: the directive of the lead, then the scheduled text. The record: one wake entry (the lead as actor), the scheduled directive entry with the schedule as actor.

### 9 Answer from Needs you to an asleep agent

- Alone: accepted at place 1 with `waits_for_wake: true` and reason `not_running`. The wake had the person as actor. Typed once: `[answer from the person] answer for MA` followed by Enter. Records: "answer accepted at place 1", "answer submitted".
- During a wake on directive, in the going-to-sleep window: the request returned after the stop grace (10 s), accepted at place 2 (`behind`, count 1) with `waits_for_wake: true`. The wake events showed a second `waking`. The record has the sender's wake entry and one person entry "joined the wake of a directive from LeadX". Typed: the directive, then the answer, once each, after one continue.
- With a continue that ends at once: the answer joined, the continue ended, the office fell back once to a new session, the answer was withdrawn with "the agent started a new session" (the 0055 rule, the second deviation in the SPEC), the directive was typed into the new session. One `failed` notification for the end of the CLI.
- An answer at the stage `checking` could not be sent: the item of the agent was gone once it ran, and the driver failed on a missing event id. NOT RUN.

## Surprises (not marked as defects; the owner decides)

- **The answer to a sender that joins a running wake has no `wake` field.** Contract 4.1 ends with "The answer is the same when the entry joins a wake that runs or waits". In scenario 1c, the entries that came after the wake had started the CLI (state `checking`) got `{"delivery":"waiting","position":N}`; the one that started the wake got `"wake":"asleep_being_woken"`. In scenario 3 two directives sent 0.1 s apart both had the field. Delivery, order, and typing were correct in every case. A sender that relies on the field to learn that the receiver was asleep sees it only while the receiver is still asleep at the accept.
- **The view of a stopped or archived receiver.** After a stop during `checking`, the last wake event was `continued` (final). After an archive during `checking`, no final wake event came at all, so a window that still shows that agent would keep "checking".
- **The person's requests wait for the stop grace.** While a receiver goes to sleep (CLI slow to end), `agent.stop` and `needs_you.answer` waited about 10 s for the answer. This follows the status order of idle sleep; it is noted for the screen that shows the request.

## Open (not run, or not fully run)

- **A real CLI agent with a sign-in:** NOT RUN. The command of the real CLI on this computer is a shell function that loads settings from the owner's real home, so it cannot run with a scratch home and no credential. The continue and the sign-in refusal were covered with fake CLIs, with the sign-in status answer flipped by a file. No credential file was read.
- **The real desktop app against the real server:** NOT RUN. The desktop frontend talks to its host through the shell's call layer and has no mode that connects to the server, and the shell build needs the heavy native toolkit stack. So the wake result texts, the waiting list reason, the notification, and the "already being woken" text in the desktop were not seen. Only the wire (events, answers, list codes, records) was seen. No screenshot of the User experience states exists.
- **Screen reader and keyboard pass:** NOT RUN (PLAN item for Linux with a screen reader).
- **macOS and Windows:** NOT RUN. The host tests run there in CI.
- **Scale:** SC-001 (20), SC-002 (10), SC-004 (20 wakes, 40 directives), SC-005 (20 refusals), SC-006 (10), SC-007 (10 rounds), SC-008 (10), SC-009 (10), SC-010 (5 temps) were not run at their counts. One to four cases of each shape were seen.
- **SC-005:** only a failed receiver was sent to. Stopped, exited, and interrupted receivers were not.
- **A kill while a wake runs, a wake that ends `on hold` with the person joined, a scheduled run that ends `failed` with the wake's reason, a hold that begins after the accept (FR-004 sweep), a task directive (0052 has not shipped), a sender deleted before the start:** NOT RUN.
- **The pre-start sweep and the 10-minute limit:** NOT RUN by hand (the window is too short on a real server).
- **Rust tests:** not re-run in this QA.

## Notes on the run

- The first round of runs used senders that were put to sleep by idle sleep as well (their output lines were equal, so the quiet period passed) and a lead with working members that never fell asleep. Both were driver mistakes, not product behavior. The drivers were changed (distinct output lines, members woken by the person after the sleep) and every scenario in this report is from the reruns.
- One line of the driver log of the scenario with a slowed sign-in check shows a transient shell message instead of the answer to the sender. The output file on disk holds the correct answer (`"wake":"asleep_being_woken"`), the record shows the directive, and it was typed. It is a driver read, not a product answer.
- No product defect was found in the scenarios above.

## Evidence

Kept in a scratch folder outside the repository (not committed): the drivers, one log per scenario, and the server logs of each scratch office.
