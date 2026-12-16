# Requirements checklist: 0055-answer-from-needs-you

Spec: `specs/changes/archive/0055-answer-from-needs-you/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after a round by the spec writer, a round by an independent advisor, and one gate round). 0 `[NEEDS CLARIFICATION]` markers: the open decisions were taken on the owner's behalf and are in Clarifications. A search checked every qualified id that SPEC.md cites against the living specs and the shipped change specs on this branch, 0052 against the branch `spec/0052-task-sessions`, 0058 against the branch `spec/0058-waiting-directives`, and 0063 against the branch `spec/0063-waiting-directives-restart`: 0 are missing.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed when the change involves data.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the spec contract's Size rule, or Out of scope records the declined split.

## Notes

- **Markers:** 0. Nineteen decisions were taken on the owner's behalf; each Clarifications line ends with "(decided on the owner's behalf; the owner may overturn it)".
- **Size rule:** 7 ADDED (FR-001 to FR-007) and 3 MODIFIED (0008/FR-004, 0008/FR-005, 0018/FR-002) entries, 10 in all, at the limit of 10; 0 REMOVED; 8 PRESERVED; 15 success criteria. The change belongs to `needs-you-queue`; 0018/FR-002 of `idle-sleep` is modified in one condition only.
- **MODIFIED entries:** a word diff against the living text shows only these changes. 0008/FR-004 keeps every condition (open by any route, the Terminal tab, dismiss, and select without open) and adds the submitted answer as a trigger and the waiting answer as a case that leaves the item. 0008/FR-005 keeps every condition and adds one closing clause: while an answer from the item waits, only deletion, `stopped`, and 0008/FR-004 remove the item. This also covers 0022/FR-001, which removes an item only as 0008/FR-004 and 0008/FR-005 say. 0018/FR-002 changes condition (d) only and keeps "all seven". All three are in `supersedes`, and each ends with its full list of modifiers.
- **No new item kind:** the answer state is a state of the existing item (PB-2). The change adds no attention event, no notification event, and no OS notification.
- **0058 and 0063 lists:** 0058 opens its lists to later kinds: the kind list (Terms), the action records of a withdrawal (0058/FR-003), and the editable kinds and their kept attributes (0058/FR-004); 0063/FR-001 keeps the attributes that a later change adds across a restart. FR-006 and FR-007 add the kind `answer` through these openings, with its answer session and quoted report, and modify no entry of 0058 or 0063. 0058/FR-001 to 0058/FR-005 and 0063/FR-001 to 0063/FR-002 match the two drafts.
- **Directive text rule:** the answer follows the directive text rule (1 to 8,192 characters, not blank, no control character, line breaks included), so the field has one line and a pasted line break is refused (FR-002, User experience, A3).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search for U+2014, U+2013, U+2190 to U+21FF, U+200B to U+200D, U+2060, and U+FEFF). No team member names, no ticket keys, and no product names.

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **A submitted answer to an old report removed an item that held a newer report.** FR-005 and MODIFIED 0008/FR-004 now keep the item when the office accepted a report for the person after the answer, and the item names the report that the waiting answer quotes.
- **"Mark the notifications read" could hide a newer report.** FR-005 now marks read only the notifications that arrived before the office accepted the answer.
- **Idle sleep could end the CLI while an answer waits**, because 0018/FR-002 (d) names only directives and reports. Round 2 moved the fix into MODIFIED 0018/FR-002.
- **The 10-minute limit could withdraw an answer while the wake runs.** FR-003 counted the 10 minutes from the wake result `continued`. The gate round changed this back: the 10 minutes count from the accept, as for every entry, because the wake takes at most about 30 seconds and a later start would modify 0012/FR-005. FR-003 names the 24-hour bound of 0063/FR-002.
- **The item could leave before the answer settles** by a dismiss. The edge case says that the answer still waits and that its result shows in the waiting list and the action record.
- **A multi-line field broke the directive text rule.** The field now has one line, and control characters, line breaks included, are refused with the rule (FR-002, SC-009).
- **"The agent runs" was not defined for the field.** The term "answerable status" lists the statuses, `asleep` and going to sleep included.
- **The quote could follow the latest event instead of the report.** The term "quoted report" takes the report that the item holds when the person sends (A6).

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: 0008/FR-005 and 0022/FR-001 removed an item while its answer waited** (at `starting`, on office text while `working`, or past the work bound). MODIFIED 0008/FR-005 now keeps the item while an answer from it waits; only deletion, `stopped`, and 0008/FR-004 remove it. The earlier note that 0008/FR-005 needed no change is gone.
- **Blocking: the keep-awake rule was an ADDED entry beside 0018/FR-002.** It is now MODIFIED 0018/FR-002, condition (d), with the rest of the text kept word for word.
- **An unsubmitted answer stays at the input line as pending office text**, so offering the text again would make two copies. FR-005 now shows "answer typed but not sent: open the terminal to send or clear it" and offers the open action. The text is offered again only after a withdrawal, and after a cut-off with "it may have reached the agent".
- **An answer could reach a new conversation that never saw the report.** FR-003 now withdraws the answer with "the agent started a new session" when the wake result is `new session` or the CLI session changes first (for example a 0052 task session), and types nothing while the wake result is `waking` or `checking`. A5 and the edge rows say so.
- **Security: the quote is agent text inside a person heading.** FR-004 now shows each character of the quote that could end the quote or the heading as a visible sign. US2 scenario 6, an edge row, and SC-011 test a report text that holds the closing text.
- **Two answers to one agent could wait at once.** FR-002 now refuses a second answer with "an answer waits for this agent; edit or withdraw it in the waiting list"; the two-window edge row follows.
- **The A7 hedge about 0058 text is gone.** The kind list of 0058 is open, so FR-006 only adds the kind `answer`.
- **The going-to-sleep path woke an agent that did not go to sleep.** FR-003 now waits until the sleep ends, wakes the agent only if it is then asleep, and otherwise lets the answer wait.
- **0031/FR-005 fixes the banner content.** The banner entry point is gone: the field is in Needs you only (FR-001, PB-2, Out of scope, Clarifications).
- **FR-002 did two things.** It is now FR-002 (accept or refuse) and FR-003 (wake and withdraw). The ADDED entries are FR-001 to FR-007, and every reference follows the new numbers.
- **SC-002 and SC-007 measured too little.** SC-002 now also needs 20 of 20 typed within 2 seconds after the question closes; SC-007 now needs 10 of 10 answers submitted after wakes that continue the session.
- **The heading time was not defined.** FR-004 now gives the clock time at which the office accepted the quoted report, with the date when it is not today.
- **Focus after Send was not defined.** The User experience now moves focus to the next item's Answer action, or to the Needs you heading when no item is left.
- **The dismiss of an undelivered answer had no edge row.** The text then stays only in the action record, in visible form.
- **Typing in the answer field could count as terminal input.** FR-001 now says that it is not person input to the terminal (0012/FR-002) and does not move the idle-since moment (0018/FR-002).

Gate round (independent review). Findings fixed in place:

- **An answer could be typed into the wrong session (medium).** FR-001 records the agent's current session with each report and latest event as the answer session; FR-001 offers Answer and FR-002 accepts only while the agent shows that session, and refuses with "the agent shows another session"; FR-003 withdraws when a new session is shown. Context and A5 now say the same. US1 scenario 9, an edge row, and SC-012 cover a 0052 switch, a new task of the person, and a wake into a new session.
- **An answer could quote a report that the person never read (medium).** Send carries the shown item state (Terms); FR-002 refuses with "the item changed" and keeps the draft. US1 scenario 10, an edge row, and SC-013 cover it.
- **The 0058 lists were closed (medium).** 0058 now opens the record list of FR-003 and the editable kinds and kept attributes of FR-004, and 0063/FR-001 keeps later attributes across a restart, so this change adds the kind `answer` with no MODIFIED entry and stays at 10 entries.
- **An answer took one of the 10 places that 0015/PB-2 keeps for directives.** The answer is outside the cap (FR-002); US1 scenario 7 and the edge row now accept it at place 21.
- **A crash while an answer waits for a wake left it for up to 24 hours.** FR-003 withdraws a kept answer whose agent is asleep at the start; an edge row and SC-015 cover it.
- **The permission prompt of CLIs without an exact permission ask** is named as a residual risk (A7). **A session change** is defined as 0052's new session shown, with the residual of an unseen `/clear` (Terms, A5). **Pending office text** includes an unsubmitted answer (Terms). **The refusal list** names "the item is gone" and "the item is no longer answerable" (FR-002). **US3 scenarios 5, 6, and 9** have SC-015, SC-014, and SC-012.
- **Small fixes.** Context says that 0015 A8 and its out-of-scope line no longer hold, and that the Answer action, the field, and Send are not an open under 0031/FR-004 (also in FR-001). SC-006 names its agents. A1 keeps CLI command prefixes out of the first character of the heading.
