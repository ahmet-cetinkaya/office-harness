# Requirements checklist: 0058-waiting-directives

Spec: `specs/changes/0058-waiting-directives/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after two review rounds). 0 `[NEEDS CLARIFICATION]` markers: the owner was not available, so every open decision took the recommended default and is recorded in Clarifications as decided on the owner's behalf. A search checked every qualified id that SPEC.md cites against the living specs under `specs/`, the archived change specs, and, for 0052, the branch `spec/0052-task-sessions`: 0 are missing.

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

- **Markers:** none. Seven decisions are recorded in Clarifications, each with "(decided on the owner's behalf; the owner may overturn it)".
- **Patterns, not placeholders:** "waits behind <n> entries" is a format that FR-002 defines (n is the place minus 1), with an observable result in the US1 independent test.
- **Size rule:** 9 ADDED and 1 MODIFIED (0012/FR-005) entries, 10 in all, at the limit of 10; 0 REMOVED, 7 PRESERVED, 10 success criteria; one capability (`agent-hierarchy`). FR-001 to FR-008 keep the numbers that 0055 and 0059 cite; FR-009 is new.
- **MODIFIED 0012/FR-005:** the text keeps every condition of the living text (the 10-minute limit, the target that no longer runs, the target that is no longer the sender's descendant, the hold with 0007/FR-002, 0007/FR-004, and 0025/FR-007, the record in both action records, and the whole scheduled directive clause). It drops only "or the background server stops normally", names the target statuses that withdraw (`stopped`, `exited`, `failed`, deleted), keeps the entries of an `interrupted` target under FR-007, and counts the 10 minutes as FR-007 says. It is in `supersedes`.
- **Earlier text that this change reverses:** 0012 A4, 0012 A7, two lines of 0012 Out of scope, and the 0012 Key entity "Waiting directive" (lives only while the server runs). Context names them; Key entities extends the entity.
- **Schedules:** each way this change ends an entry settles the run result of 0025/FR-009 (FR-003 `withdrawn`, FR-006 `unsubmitted`, FR-007 and FR-008 `withdrawn`), so 0025/FR-008 never skips the later runs for ever. Context notes that the stop exception of 0025/FR-011 no longer occurs.
- **Privacy:** FR-006 makes the kept entries readable only by the owner (as 0001/FR-009), keeps the text after the secret replacement of 0026/FR-012 (its item (f) covers a directive's queue entry), and removes kept text when an entry leaves the queue. A10 records that text the person types is not replaced, as 0026/FR-012 says.
- **Office record:** no living spec holds its rule; the spec cites the archived 0007 A11.
- **Dependency:** the task directive kind comes from 0052, which is approved and not shipped (A7). FR-006 cites 0052/FR-002 and 0052/FR-010.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2190 to U+21FF, U+2192 included), 0 zero-width characters, checked by a character search over both files. No names of team members or agents, no ticket keys, no product names.

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **"Counts again from the moment the target runs" could mean a fresh 10 minutes or the rest of them.** FR-007 now says the count goes on from the time already counted, FR-006 keeps that time, and A2 states the result for a slow resume.
- **"24 hours after that server start" was open when the server restarts again before the target runs.** FR-007 counts from the first start at which the entries were kept, also across later restarts; an edge case and A3 say so.
- **The head entry had no reason when every delivery condition holds** for a moment before the office types it. FR-002 adds "ready to be typed".
- **"Types none of them" in FR-008 could block a whole queue for one damaged entry.** FR-008 now types no part of an unreadable entry and keeps the readable ones in order; A5 names the risk to order.
- **The withdrawal record had no place for a temp objective of the person or of a schedule**, which have no agent action record. FR-003 records those in the target's action record only.
- **A withdrawal and the start of typing could both happen.** An edge case now says whichever comes first wins, never both, and FR-005 refuses the later one.
- **A scheduled directive whose schedule was deleted** has no history for a `withdrawn` run result. The edge case records it in the target's action record only, and the entry still waits (0025 A13).
- **A new directive to an `interrupted` target could grow the kept queue.** The edge case cites 0012/PB-1: it is refused because the target does not run.
- **A misclick could withdraw a lead's directive with no way back.** Withdraw now asks one confirmation (User experience, Clarifications).
- **Bidirectional format characters in the edit field** could change the text without the person seeing it. Accessibility now shows them as visible signs that stay unless the person deletes them.

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: a schedule run could stay `waiting` for ever.** A cut-off scheduled directive or schedule temp objective now changes the run to `unsubmitted` (FR-006), a lost one to `withdrawn` (FR-008), and a withdrawn schedule temp objective also gets a `withdrawn` run result (FR-003). A9 says kept runs stay `waiting` across a restart, so 0025/FR-008 skips later runs meanwhile. Context says the stop exception of 0025/FR-011 no longer occurs. US2 scenario 9, SC-002, SC-007, SC-008, and Key entities (Run result) cover it.
- **Durability had no requirement.** New FR-009: an entry that the sender saw as waiting, a withdrawal, and an edit that the person saw as done survive any end of the server, and a normal stop begins no new typing. New SC-010 and US3 scenario 7.
- **"Runs again" included a wake**, which does not apply to an `interrupted` agent. Terms now say `working` or `waiting for input` after the person's start, a resume, a continue, a new task, or an agent-made start (0002/FR-008); Context lists the same starts.
- **Cut-off records were narrower than withdrawals.** FR-006 records a cut-off once in the action records that FR-003 names for its kind, with the task id for a task directive, also after a normal stop.
- **Privacy: the kept text on disk had no rule.** The disk rule moved from PB-5 into FR-006: readable only by the owner (0001/FR-009), text after the replacement of 0026/FR-012, kept text removed when the entry leaves the queue, and an unreadable entry removed after FR-008 records the count.
- **Text shape was wrong.** Directive text has no control character, and a report is one line. FR-001 shows the first 80 characters in visible form with an ellipsis; US1 scenario 3 uses a text longer than 80 characters; the edit field is one line and takes no line break; FR-004 states the rule (not blank, at most 8,192 characters, no control character C0, DEL, or C1).
- **SC-001 and SC-002 could not run.** Each temp objective is in its own new temp's queue, and each report and scheduled directive comes from a different sender (0015/FR-010, 0025/FR-008).
- **SC-005, SC-006, and SC-008 were loose.** SC-005 now has no hold and no tree change and counts 15 of 15 kept entries per restart with 0 withdrawn; SC-006 counts 10 of 10 cut-off records with 0 retyped; SC-008 adds 0 early withdrawals and 0 schedules with a `waiting` run.
- **FR-007 conditions were vague.** They now name the directive rule, the report rule with the exception of a temp that the system ended (0015/FR-005), and the hold. The 24 hours count from the first server start since the target last ran (A3, edge case).
- **A newer report could replace the one being withdrawn.** New edge case: the withdrawal is refused because the entry left the queue, and the newer report stays.
- **Withdrawing a temp objective leaves an idle temp.** The confirmation says that the temp has no job until its idle limit ends it (US2 scenario 8, User experience). A6 now says the temps view shows the edited objective.
- **UX states were missing.** Loading ("Loading waiting entries") and Error ("The waiting list could not be read", with Retry) are in FR-001 and US1 scenario 7. Focus moves to the next line or the list heading when the focused line leaves; only refusals and the result of the person's own action are announced.
- **Small text fixes.** FR-002 says "waits behind 1 entry" at place 2; the office record cites 0007 A11; Key entities puts a lost count with no known target in the office record.
- **The kind list was closed (0055 review).** The "Entry kind" term says that later changes may add kinds; FR-004 names "the kinds that allow an edit"; FR-001 gives the kinds as examples. PB-6 now names only a directive or a report, as 0018/FR-005 does.
