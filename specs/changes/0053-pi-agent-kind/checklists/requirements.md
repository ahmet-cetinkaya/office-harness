# Requirements checklist: 0053 Pi as an agent CLI

Checked on 2026-12-12 against `SPEC.md` (status `draft`). Two hostile-reader rounds; the findings were fixed in place. Checked again on 2026-12-13 after the review gate; its findings were fixed in place (see Review gate findings).

## Content quality

- [x] No implementation detail. Pi's program name, options, environment values, and folders appear in the Context facts table (input to the plan) and where a requirement must name what the office may not touch (PB-2, FR-006), as in 0052. No language, framework, storage, or code layout is named.
- [x] Focused on user value: each story says what the person sees and why.
- [x] Sections that do not apply are removed; every section of a full spec has content.

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. Partial: every FR uses EARS with `SHALL` and observables, but FR-001, FR-003, FR-005, and FR-006 hold several behaviors each, so that the change stays within the size limit of 10 FRs. The split that would relieve this is recorded under Out of scope.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-010).
- [x] User experience lists the flow, the states (success, not-continuable error, general fallback, Pi question, hook status off, mascot fallback), the reason for no design link, and accessibility; each state maps to a scenario or an FR.
- [x] Edge cases cover empty (no stored file), invalid (old or unknown `pi`), boundary, concurrent, unauthorized (trust question, tool-printed report), and failure inputs.
- [x] Key entities are listed (Pi session record, status report).
- [x] PRESERVED statements: 6 (PB-1 to PB-6).
- [x] Assumptions (A1 to A11) and dependencies (0047, 0051, 0052 must ship first) are listed.
- [x] Scope is bounded by Out of scope, including the declined split.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The seven open questions of the first draft are decided (Clarifications, session 2026-12-13); none stays open.
- [x] No vague words or placeholders (grep for works, fast, secure, robust, intuitive, TODO, `???`: none).
- [x] Terminology is consistent: kind, Pi question, status report, minimum version, and the 0024 terms are used as the Terms table defines them.
- [x] Size: 6 ADDED + 4 MODIFIED = 10 FR entries, at the limit. The former FR-007 is folded into FR-001 (the Flat character, through 0032/FR-001) and the MODIFIED 0051/FR-009 (the mascot). The split toward a separate character and mascot change is recorded under Out of scope.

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

## Review gate findings (fixed 2026-12-13)

1. Medium: a custom dialog of an extension reports no blocked state by default, so office text could reach it. Fixed: the screen check of 0012 stays on in a session with status reports (Terms "Open Pi question"), the startup prompt waits for it too (FR-006), the Status and Approval facts are corrected, and an edge case and an SC-004 case are added.
2. Medium: the office could not see a session folder set in Pi's settings, and a match on the file name missed the working folder. Fixed: FR-003 looks where Pi looks, in Pi's order, the session folder setting included, and compares the id and working folder that a stored session records; "cannot tell" only when something cannot be read in 10 seconds. PB-2 names what the office may read. Edge cases are updated.
3. Medium: the Pi mascot broke the "no logo" rule of 0051/FR-009. Fixed: MODIFIED 0051/FR-009 allows the Pi logo look-alike as the provider mascot of `pi`, records the owner's decision (A7), and is in `supersedes`.
4. Low: the first task to a freshly started member reused a run without a name. Fixed: FR-004 starts Pi again on the same id with the name option; an edge case and SC-006 cover it.
5. Low: Clarifications, A7, and this checklist said "open for the owner". Fixed: the seven decisions are recorded with the date.
6. Low: Pi reads every argument after `--` as a message, and submits messages of the command at each start. Fixed: a fact row and two edge cases; SC-006 counts only commands without a message.
7. Nit: SC-003 and SC-004 named no system. Fixed: both name Linux, macOS, and Windows, and A1 asks the plan to check that Windows passes the status reports through.

## Notes

One partial item (packed FRs, see Requirement completeness). Nothing is open for the owner: the seven questions are decided with their recommended defaults on 2026-12-13, and the owner can still change them before approval.
