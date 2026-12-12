# Requirements checklist: 0054-usage-and-plan-limits

Spec: `specs/changes/0054-usage-and-plan-limits/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass after the review round below; items that need a hands-on run (the Context table facts) are marked for the plan, not passed here. 0 `[NEEDS CLARIFICATION]` markers: the owner was not asked, and every open question was decided on the owner's behalf (Clarifications).

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL`. FR-001 and FR-005 each hold one source or one view with its guards; the split moved the plan behaviors out.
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
- [x] The spec meets the spec contract's Size rule: 5 ADDED and 3 MODIFIED, 8 in all.

## Notes

- **CLI data in Context:** the table names where `claude` gives each number, with its documentation source, read on 2026-12-13. The record format is internal and can change; what the context share is relative to is not checked. The plan checks each row on the installed version.
- **Shared terms with 0056, 0060, and 0065:** "counted tokens", "context share", "usage reading", and "plan" are defined here and used unchanged by 0056 (loop and spend breaker), 0060 (context compaction rule), and 0065 (plan limits).
- **Size rule:** 5 ADDED and 3 MODIFIED (0024/FR-002, 0024/FR-003, 0024/FR-009), 8 in all; 7 PRESERVED; one new capability (`usage-limits`). The plan readings and the plan state are split into 0065.
- **Living spec texts at merge:** the 0024 Term "Office settings file" and the entity "Report" change with MODIFIED 0024/FR-002 and 0024/FR-009 (Context).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search). Company and product names show only in source links.

## Review round (independent gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it):

- **M1, plan items changed 0008 and 0031 without MODIFIED:** closed by M2. No Needs you item kind is added; 0008 and 0031/FR-002 keep their text (Context, PB-5).
- **M2, the split was needed:** split as proposed. This change keeps FR-001 to FR-005 and MODIFIED 0024/FR-002, FR-003, FR-009 (8 entries). Plan readings, the near level, and the plan state move to 0065, which shows the plan state in the status bar (one MODIFIED 0031/FR-006) instead of a Needs you item.
- **M3, the file guard allowed sign-in and account files:** FR-001 reads only the record in the CLI's conversation-record location whose name is the reporting session's id, and never a sign-in, credential, or account file; SC-006 forges reports that name the sign-in file, the account file, and another session's record.
- **M4, a continued session double-counted old calls:** FR-004 counts only calls timed at or after the session start and puts each call into the hour of its own time; US1 scenario 5, SC-007, and an edge case cover continue, resume, and wake.
- **M5, record reads against 0008/PB-2:** FR-001 parses a record only for the token counts, ids, and times of model calls and keeps no prompt, answer, or tool text; PB-7 preserves it.
- **L6:** the reason is now "the office reads no usage data from this CLI yet".
- **L7:** FR-002 names managed settings only when the office finds them, and gives a generic reason otherwise; the status line is the one of the session start, and an edge case covers a change while the session runs.
- **L8:** the Context table says the record format is internal, drops the unchecked version claim, and says the last entry of a call id holds its numbers (FR-004). The 100 percent reading moves with the plan readings to 0065.
- **L9:** Context names the 0024 Term and entity texts that change at merge.
- **L10:** the period is "last 6 clock hours", the current clock hour and the 5 before it, which always covers the last 5 hours.
- **NIT:** this checklist cites current ids; "latest" against "highest" moves to 0065; Out of scope no longer names a CLI kind that is not on the main line.
