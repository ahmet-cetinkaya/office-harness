# Requirements checklist: 0054-usage-and-plan-limits

Spec: `specs/changes/0054-usage-and-plan-limits/SPEC.md` · Status: approved · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass after the review round below; items that need a hands-on run (the Context table facts) are marked for the plan, not passed here. 0 `[NEEDS CLARIFICATION]` markers: the owner was not asked, and every open question was decided on the owner's behalf (Clarifications).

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
- **Living spec texts at merge:** the 0024 Term "Office settings file", its entity row, and the entity "Report" change with MODIFIED 0024/FR-002 and 0024/FR-009 (Context).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search). Company and product names show only in source links.

## Review round (independent gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it):

- **M1, plan items changed 0008 and 0031 without MODIFIED:** closed by M2. No Needs you item kind is added; 0008 and 0031/FR-002 keep their text (Context, PB-5).
- **M2, the split was needed:** split as proposed. This change keeps FR-001 to FR-005 and MODIFIED 0024/FR-002, FR-003, FR-009 (8 entries). Plan readings, the near level, and the plan state move to 0065, which shows the plan state in the status bar (two MODIFIED: 0024/FR-009 and 0031/FR-006) instead of a Needs you item.
- **M3, the file guard allowed sign-in and account files:** FR-001 reads only the record in the CLI's conversation-record location whose name is the reporting session's id, and never a sign-in, credential, or account file; SC-006 forges reports that name the sign-in file, the account file, and another session's record.
- **M4, a continued session double-counted old calls:** FR-004 counts only calls timed at or after the session start and puts each call into the hour of its own time; US1 scenario 5, SC-007, and an edge case cover continue, resume, and wake.
- **M5, record reads against 0008/PB-2:** FR-001 parses a record only for the token counts, ids, and times of model calls and keeps no prompt, answer, or tool text; PB-7 preserves it.
- **L6:** the reason is now "the office reads no usage data from this CLI yet".
- **L7:** FR-002 names managed settings only when the office finds them, and gives a generic reason otherwise; the status line is the one of the session start, and an edge case covers a change while the session runs.
- **L8:** the Context table says the record format is internal, drops the unchecked version claim, and says the last entry of a call id holds its numbers (FR-004). The 100 percent reading moves with the plan readings to 0065.
- **L9:** Context names the 0024 Term and entity texts that change at merge.
- **L10:** the period is "last 6 clock hours", the current clock hour and the 5 before it, which always covers the last 5 hours.
- **NIT:** this checklist cites current ids; "latest" against "highest" moves to 0065; Out of scope no longer names a CLI kind that is not on the main line.

## Review round 2 (independent re-gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it). No id of FR, SC, A, or PB changed or moved; A8 and OD-1 to OD-3 are new.

- **M1, the record guard can be steered:** FR-001 now names the record by a session id that a report of this session carried and that no other running session carried, in the configuration folder that the office gave the session at its start (resolved once, never a path that a report names), as a regular file with no other hard link and no symbolic link below the location, with the checks holding for the file that is opened. SC-006 adds a hard link to the sign-in file, a symbolic link to another session's record, a report with another running session's id, a path in another folder, and a swap during the read. The unauthorized edge row now says what a forged id can still do (count a record that no running session carries, for that one agent, no text kept), and a new concurrent row covers the swap (OD-1).
- **L1, a project's status line command copied into the office settings file:** FR-002 copies a command only from the user settings; project and local project settings are read only to find a status line, and then the office adds none. New scenario 5 of US2, an edge row, an SC-003 case, A8 (not checked on the CLI), and OD-3.
- **L2, settings files that FR-002 reads:** FR-002, Context, and Out of scope name user, project, local project, and readable managed settings files.
- **L3, MODIFIED 0024/FR-003:** "in effect, except the status line, which SHALL be ..." (0056 copies this text).
- **L4, sub-agent records:** not counted in this change; the usage list says so (FR-005), A4, an edge row, SC-001, Out of scope, and OD-2.
- **L5, calls after the last read:** FR-001 and A2 read each record once more when the session ends; A1 says that a continued or copied record keeps the original call times.
- **L6, SC-003 and SC-006 oracles:** the status line prints a value of its input; SC-006 puts a marker text in the unknown-form lines and needs 0 in logs and reasons.
- **NIT:** the 0024 entity row "Office settings file" is in the merge texts; MODIFIED 0024/FR-002 names the status line command that it holds; the "for example" reason text is the same in FR-002, the edge row, and the states table; 0008/PB-2 text in Context no longer says "keeps its text"; FR-005 and an edge row cover an agent with counted and no-reading sessions; the 0065 line says two MODIFIED.

## Review round 3 (independent re-gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it). No id of FR, SC, A, or PB changed or moved. MODIFIED 0024/FR-002, FR-003, and FR-009 keep their text.

- **N1, SC-006 against FR-001:** SC-006 is split into (a) record tampering, where the office reads 0 bytes of any file other than a record that passes FR-001 and the agent shows "no reading", and (b) forged reports, where the office opens 0 files at a path that a report names, counts 0 calls of another running session, and the running session whose id was forged shows "no reading" while the forger runs. FR-001 now says that the checks are made on the opened file before any byte is read.
- **N2, forged id of a running session:** the unauthorized edge row says that the forged id makes that record fail FR-001 for both sessions, that the other session shows "no reading" with its last good numbers until the forger ends, and that a write to or a link of a record can change or blank that session's numbers. FR-001 says that an id that two running sessions carried is read for neither.
- **N3, order and share:** FR-005 puts rows without a number after the counted rows and shows "0%" in every row while the office total is 0.
- **N4, line over 16 MiB:** a new edge row skips the line, counts it as an unknown form, and counts the whole lines after it.
- **NIT:** Context says what MODIFIED 0024/FR-009 allows to be kept; the Report entity merge text names its key attributes; the FR-002 appositive covers project, local project, and managed settings; an unreadable project or local project settings file adds no status line and has its own reason (FR-002, states table, edge row); the no-answer edge row says "unless FR-002 names another reason"; FR-001 and A2 read the record at the end only while the background server runs, and A2 keeps the path and position until that read is done; the SC-003 oracle is what the person sees.
- **Sibling specs:** 0056 must copy the new 0024/FR-002 and FR-003 texts, and 0065 SC-004 needs "whose plan has no other agent with a source". They are not changed here.

## Entries that changed for specs that copy them

- **0024/FR-002 (MODIFIED):** now says that the source of usage readings holds the status line command that 0054/FR-002 copies from the user settings. 0056 copies this entry word for word and needs the same clause.
- **0024/FR-003 (MODIFIED):** now "in effect, except the status line, which SHALL be the one that the CLI would show ... (0054/FR-002), and every hook of the person SHALL run as without it". 0056 copies this entry and needs the same "except the status line" wording next to its own exception.
- **0024/FR-009 (MODIFIED):** unchanged, so 0056 and 0065 stay in sync.
