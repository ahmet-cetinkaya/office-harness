# Requirements checklist: 0058-waiting-directives

Spec: `specs/changes/0058-waiting-directives/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after two review rounds and one gate round). 0 `[NEEDS CLARIFICATION]` markers: the owner was not available, so every open decision took the recommended default and is recorded in Clarifications as decided on the owner's behalf. A search checked every qualified id that SPEC.md cites against the living specs under `specs/`, the archived change specs, and, for 0052, the branch `spec/0052-task-sessions`: 0 are missing.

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

- **Markers:** none. Eight decisions are recorded in Clarifications, each with "(decided on the owner's behalf; the owner may overturn it)".
- **Patterns, not placeholders:** "waits behind <n> entries" is a format that FR-002 defines (n is the place minus 1), with an observable result in the US1 independent test.
- **Size rule and split:** the gate asked for MODIFIED 0025/FR-011, which made 11 entries. The earlier US3 (keeping entries across a restart: the earlier FR-006 to FR-009, the MODIFIED 0012/FR-005, and their criteria) moved to change 0063 (`spec/0063-waiting-directives-restart`). This change now has 5 ADDED and 1 MODIFIED (0025/FR-011) entries, 6 in all; 0 REMOVED, 6 PRESERVED, 7 success criteria; one capability (`agent-hierarchy`). FR-001 to FR-005 keep the numbers that 0055 and 0059 cite.
- **MODIFIED 0025/FR-012:** the living text word for word, plus one exception: the run result that a withdrawal by the person settles is recorded with the person as actor (0058/FR-003), once, as the action record entry of that run result. Supersedes lists 0025/FR-011 and 0025/FR-012. The spec holds 5 ADDED and 2 MODIFIED entries.
- **MODIFIED 0025/FR-011:** the text keeps every condition of the living text and adds one exception: no notification for a run that the person withdrew (0058/FR-003). It keeps the exception for a stop of the background server, because a stop still withdraws until 0063 ships; 0063 changes that part. It is in `supersedes`.
- **Earlier text that this change reverses:** 0012 A7 and one line of 0012 Out of scope (the view and the withdraw by hand). Context names them. 0012 A4 still holds until 0063.
- **Open lists for later kinds:** the "Entry kind" term says that later changes may add kinds; FR-003 records a withdrawal of a later kind in the action records that the later change names; FR-004 lets a later change name a kind as editable and keeps the attributes that a later change adds. 0055 adds the kind `answer` through these openings with no MODIFIED entry.
- **Entry identity:** an entry id, which an edit keeps, and a version, which an edit raises (Terms, Key entities). FR-005 refuses a withdraw or an edit whose version is no longer the one shown; US2 scenario 10 and SC-007 cover two entries with the same text.
- **Agent requests:** an agent request for the queue is refused and recorded as 0002/FR-009 requires (PB-3, the Unauthorized edge row, SC-006).
- **Schedules:** a withdrawal by the person settles the run result as `withdrawn` (FR-003), so 0025/FR-008 does not skip the later runs, and MODIFIED 0025/FR-011 sends no notification for it (SC-002).
- **0018/FR-005:** PB-6 says that this change does not change it, without restating its text, so a later change to 0018/FR-005 (0059) does not contradict this spec.
- **Dependency:** the task directive kind comes from 0052, which is approved and not shipped (A3).
- **Deviations from the spec text, found at the plan stage:** the plan lists them in T9 for the spec's Deviations section: the entry being typed counts as place 1, so a list can show 21 lines (the 20-line edge row); the office as a sender (FR-001 lists none); a paste guard that does not cover macOS dictation of a new line; an unknown wait reason shown as `waits: <code>`. The spec text stays as approved.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2190 to U+21FF, U+2192 included), 0 zero-width characters, checked by a character search over both files. No names of team members or agents, no ticket keys, no product names.

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **The head entry had no reason when every delivery condition holds** for a moment before the office types it. FR-002 adds "ready to be typed".
- **The withdrawal record had no place for a temp objective of the person or of a schedule**, which have no agent action record. FR-003 records those in the target's action record only.
- **A withdrawal and the start of typing could both happen.** An edge case now says whichever comes first wins, never both, and FR-005 refuses the later one.
- **A scheduled directive whose schedule was deleted** has no history for a `withdrawn` run result. The edge case records it in the target's action record only, and the entry still waits (0025 A13).
- **A misclick could withdraw a lead's directive with no way back.** Withdraw now asks one confirmation (User experience, Clarifications).
- **Bidirectional format characters in the edit field** could change the text without the person seeing it. Accessibility now shows them as visible signs that stay unless the person deletes them.

Round 2 (independent read). Findings fixed in place:

- **Text shape was wrong.** Directive text has no control character, and a report is one line. FR-001 shows the first 80 characters in visible form with an ellipsis; the edit field is one line and takes no line break; FR-004 states the rule (not blank, at most 8,192 characters, no control character C0, DEL, or C1).
- **SC-001 and SC-002 could not run.** Each temp objective is in its own new temp's queue, and each report and scheduled directive comes from a different sender (0015/FR-010, 0025/FR-008).
- **A newer report could replace the one being withdrawn.** New edge case: the withdrawal is refused because the entry left the queue, and the newer report stays.
- **Withdrawing a temp objective leaves an idle temp.** The confirmation says that the temp has no job until its idle limit ends it (US2 scenario 8, User experience). A2 says the temps view shows the edited objective.
- **UX states were missing.** Loading and Error are in FR-001 and US1 scenario 7. Focus moves to the next line or the list heading when the focused line leaves; only refusals and the result of the person's own action are announced.

Gate round (independent review). Findings fixed in place:

- **SC-007 contradicted 0025/FR-011 (medium).** MODIFIED 0025/FR-011 sends no notification for a withdrawal by the person. The restart part, with the lost runs and the stop exception, moved to 0063, which modifies 0025/FR-011 again for them.
- **MODIFIED 0012/FR-005 dropped the asleep target, FR-009 kept typed entries, A9 reversed the 0025 edge cases without saying so, SC-005 needed a continue, and a normal stop cut off typing.** These belong to the restart part and are fixed in 0063.
- **Entries had no identity.** Entry id and version in Terms and Key entities; FR-005 compares the version.
- **SC-001 broke the rate limit of 3 directives per target per 60 seconds.** SC-001 sets the limit to 10.
- **The Unauthorized row said "not possible".** It is refused and recorded (PB-3, SC-006).
- **A pasted line break.** US2 scenario 3 and FR-004 say that a pasted line break is refused.
- **The edge table had no Empty row.** Added.
- **The departure from the gap source** (the sender learns from the answer) is in Clarifications as decided on the owner's behalf.
