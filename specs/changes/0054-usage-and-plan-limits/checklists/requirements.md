# Requirements checklist: 0054-usage-and-plan-limits

Spec: `specs/changes/0054-usage-and-plan-limits/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after one self-review round and one independent advisor round). 0 `[NEEDS CLARIFICATION]` markers: the owner was not asked, and every open question was decided on the owner's behalf (Clarifications).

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

- **CLI data in Context:** the table names where `claude` gives each number, with its documentation source, read on 2026-12-13. It is external product fact that shapes FR-001 and PB-3, not a design choice; the requirements name no field. The plan checks each row on the installed version.
- **Shared terms with 0056 and 0060:** "counted tokens", "context share", "usage reading", "plan", and "plan item" are defined here and used unchanged by 0056 (loop and spend breaker) and 0060 (context compaction rule).
- **Needs you item kinds:** this change adds the plan item, the only item that does not belong to an agent, and it sends no notification. 0056 adds breaker step events to agent items; 0060 adds no item kind.
- **Size rule:** 7 ADDED and 4 MODIFIED (0024/FR-002, 0024/FR-003, 0024/FR-009, 0008/FR-003), 11 in all, one over the limit of 10; 6 PRESERVED; one new capability (`usage-limits`). Out of scope records the declined split, decided on the owner's behalf.
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search). Company and product names show only in source links.

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **An office status line would hide the person's own one**, because a settings file on the command line wins over the person's settings for a single value. PB-3 and SC-005 now require the same status line text as without the office, and Clarifications say that no reading is taken where that cannot hold.
- **"Per account" had no observable**: the office reads no account data. "Plan" is now told apart by CLI and configuration folder (Terms, FR-006), and A3 states the limit.
- **A deleted temp would drop out of the office total.** FR-004 keeps its history under its last name with "deleted".
- **The jump shortcut had no agent for a plan item.** FR-007 makes the jump skip plan items, so 0008/FR-007 keeps its text.
- **A dismissed plan item could come back at every reading.** FR-007 brings it back only at a higher level or in a new window period; SC-003 counts it.
- **A model call written twice in the record could count twice.** Edge cases count it once by the CLI's own id.

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: the person's status line could not be shown without a read of the person's settings, and the office status line broke 0024/FR-003.** FR-002 now allows a read-only lookup of the status line value, MODIFIED 0024/FR-003 says the CLI shows the status line it would show without the office file, and a status line set by managed settings gives "no reading" (US2 scenario 5).
- **Blocking: counting each call once after a restart needed state that 0024/FR-009 did not allow.** MODIFIED 0024/FR-009 keeps the record path, the call ids, and the read position only while the session runs, never shown or logged.
- **Privacy: the record holds prompts, tool output, and secret values.** Context states that 0024/PB-3 and 0008/PB-2 keep their meaning; FR-003 quotes no file content in a reason; SC-006 adds a stored secret value to the marker test.
- **Security: a forged report could name any file.** FR-001 reads only a regular file inside the session's configuration folder, through no link that leaves it, at most 16 MiB per read; SC-008 and the forged-reading edge case test it, and the edge case now says that a forged plan reading can raise or clear the plan item of its plan.
- **Needs you rules for an item without an agent.** Context gives 0008/FR-007 and FR-008 their meaning for plan items, US3 scenarios 6 to 8 cover the jump shortcut and opening the Safety view, and a plan item's wait time is defined.
- **Notifications of a plan event had no rule in 0003.** A plan item sends no notification (Context, Out of scope), as Needs you adds none of its own (0008/PB-1).
- **One item, two windows, and an undefined period.** "Window period" is defined with a 5-minute tolerance; the item shows the window with the higher level; within a period the highest used share stays, and a past reset time shows "reset since the last reading".
- **SC-001 summed duplicated calls.** It now sums distinct model calls over every record of the session.
- **Smaller fixes:** the 5-hour period, "ran in the period", and the uncounted agents in the total row (FR-005); SC-003 says "at or above"; the reset time shows a date; SC-004 adds the 0024/FR-004 case; SC-007 checks per-day rows; trace tags of MODIFIED entries keep their original story; "agent A" in the example.
- **Split:** the advisor advised a split; it was declined on the owner's behalf (Out of scope, Clarifications).
