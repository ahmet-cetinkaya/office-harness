# Requirements checklist: 0053 Pi as an agent CLI

Checked on 2026-12-12 against `SPEC.md` (status `draft`). Two hostile-reader rounds; the findings were fixed in place.

## Content quality

- [x] No implementation detail. Pi's program name, options, environment values, and folders appear in the Context facts table (input to the plan) and where a requirement must name what the office may not touch (PB-2, FR-006), as in 0052. No language, framework, storage, or code layout is named.
- [x] Focused on user value: each story says what the person sees and why.
- [x] Sections that do not apply are removed; every section of a full spec has content.

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. Partial: every FR uses EARS with `SHALL` and observables, but FR-003, FR-005, FR-006, and FR-007 hold several behaviors each, so that the change stays within the size limit of 10 FRs. The split that would relieve this is recorded under Out of scope.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-009).
- [x] User experience lists the flow, the states (success, not-continuable error, general fallback, Pi question, hook status off, mascot fallback), the reason for no design link, and accessibility; each state maps to a scenario or an FR.
- [x] Edge cases cover empty (no stored file), invalid (old or unknown `pi`), boundary, concurrent, unauthorized (trust question, tool-printed report), and failure inputs.
- [x] Key entities are listed (Pi session record, status report).
- [x] PRESERVED statements: 6 (PB-1 to PB-6).
- [x] Assumptions (A1 to A11) and dependencies (0047, 0051, 0052 must ship first) are listed.
- [x] Scope is bounded by Out of scope, including the declined split.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The open trademark confirmation is recorded as A7 and in Clarifications.
- [x] No vague words or placeholders (grep for works, fast, secure, robust, intuitive, TODO, `???`: none).
- [x] Terminology is consistent: kind, Pi question, status report, minimum version, and the 0024 terms are used as the Terms table defines them.
- [x] Size: 7 ADDED + 3 MODIFIED = 10 FR entries, at the limit. The split toward a separate character and mascot change is recorded under Out of scope.

## Text rules

- [x] No em dash or en dash (`grep -nP '[\x{2013}\x{2014}]'`: no match).
- [x] No people or team names, no ticket keys; "the owner" for the product owner.
- [x] Qualified ids for other changes, bare ids for this change's entries.

## Cited ids verified

All exist in their source specs: 0001/FR-014, FR-020, FR-021, FR-024, FR-025, SC-002; 0005/PB-3; 0012/FR-002, FR-005; 0013/FR-003; 0018/FR-007; 0019/PB-2, PB-3; 0024/FR-001, FR-009, FR-011 to FR-022, FR-024, FR-025, PB-1, PB-3, PB-4, A3, SC-008; 0032/FR-001 and the table "Eyes by status"; 0047/FR-001, FR-002, FR-006; 0051/FR-009, A15, A17 (on branch `feat/0051-office-isometric`); 0052/FR-002 to FR-008, PB-3, SC-002 (on branch `spec/0052-task-sessions`). 0007 and 0037 are cited as whole changes.

## Hostile-reader findings (fixed)

1. FR-001: "run as a general command" left open whether an old Pi still gets the Pi character and preset. Fixed: the fallback covers sessions, names, and status only; preset, character, and mascot follow the program name. The version is read at each session start.
2. Answering a Pi question during a run had no defined status. Added an edge case: Pi reports working, the ask ends (0024/FR-011).
3. A task name that starts with `-` or `/` could be read as a Pi option. Added US4 scenario 3 and an edge case; FR-004 requires one argument that Pi does not read as an option.
4. A session with no stored file: added the person-pick branch ("cannot be continued") to the edge case, matching FR-003.
5. Dependencies: 0047/FR-001 is modified, and 0047 is approved but not shipped, so the ship step also waits for 0047 (Context).

## Independent read (fixed)

An independent read found 3 high, 5 medium, and 2 low items. All are fixed in `SPEC.md`:

1. High: the hold on office text during a Pi question had no end event, and one arrow key could end it under 0024/FR-013. Fixed: the term "Open Pi question" ends only at a report that is not blocked after a person input; FR-006 covers every agent of kind `pi`; the startup prompt waits for the first report that is not blocked, or the screen check when no report arrives.
2. High: read literally, 0024/FR-007 and 0024/FR-015 would refuse Pi reports and keep Pi sessions estimated. Fixed in the MODIFIED 0024/FR-021: for `pi`, a report is a status report, the settings file phrases read "status reports on", and 0024/FR-007, FR-008, and FR-010 do not apply. FR-005 keeps the 64 KiB and 50 per second limits.
3. High: on Windows a `.cmd` program lets the command host read characters of a task name. Fixed in FR-004 (no shell or command host reads the name, else no name), an edge case, and SC-010.
4. Medium: a false report printed by a tool could end the hold. Fixed by item 1, A10, and SC-004.
5. Medium: checking that the stored session "carries the name" would need reading the session file (PB-2). Fixed: FR-004 checks only that the stored session exists.
6. Medium: where the office looks for a stored session was open. Fixed in FR-003 (command, additions, login environment, else default; the "cannot tell" branch) and an edge case.
7. Medium: the list of Pi questions was closed and left out the fork offer. Fixed in Terms; FR-003 starts Pi so that it asks no question about the session.
8. Medium: the version check had no time limit. Fixed in FR-001 (5 seconds, as 0019/FR-003) and an edge case.
9. Low: packed FRs. Recorded above as a partial item.
10. Low: the terminal output store keeps the report as Pi printed it, and a `PI_PROGRAM_STATUS=0` in the person's environment was open. Fixed in FR-005 and an edge case.

## Notes

One partial item (packed FRs, see Requirement completeness). Open for the owner: A7 (trademark acceptance for the Pi look-alike) and the two defaults in Clarifications.
