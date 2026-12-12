# Requirements checklist: 0061 Office backup and restore

Checked on 2026-12-13 against `SPEC.md` (status `approved`, shape `full`).

## Content quality

- [x] No implementation detail: no language, framework, storage, table, script, or code layout is named. Database scripts of 0044 and 0052 are named only to state why the file names data by what it is.
- [x] Focused on user value: each story says what the person gets and why.
- [x] Sections that do not apply are removed; every section of a full spec has content.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior (FR-001 to FR-008, and the two MODIFIED entries).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-017 except SC-013, which is removed: 16 SC entries). SC-004 seeds a team directly, SC-008 needs the guard of the Test constraint, and SC-009 needs a check over the database scripts; these three need a test harness, the others only the product.
- [x] User experience lists the flow, the visible states (each maps to an FR), the reason for no design link, and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed (export file, record in the file, import result).
- [x] PRESERVED statements: 6 (PB-1 to PB-6); the rule that no test touches the owner's real office data is the Test constraint in Context, measured by SC-008.
- [x] Assumptions (A1 to A12) and dependencies (0044 and 0052 merge first) are listed.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. Eleven open questions are decided on the owner's behalf and recorded in Clarifications ("owner may overturn").
- [x] No vague words or placeholders.
- [x] Terminology is consistent: carried, not carried, empty office, preview, export file, format version.
- [x] Size: 8 ADDED + 2 MODIFIED (0025/FR-013, 0035/FR-003, both in `supersedes`) = 10 FR entries, within the limit of 10. The action record and the result are one entry (FR-008), and the export read of one moment is part of FR-001.
- [x] Pending migrations: the spec names data by kind, keeps the format version apart from database versions (A2), starts the build after 0044 and 0052 merge (A1), and checks coverage against the final scripts (SC-009).

## Text rules

- [x] No em dash, no en dash, no arrows.
- [x] No people or team names, no ticket keys; "the owner" for the product owner.
- [x] Qualified ids for other changes, bare ids for this change's entries.

## Independent read (fixed)

An independent read found 6 high, 12 medium, and 10 low items. All are fixed in `SPEC.md`:

1. High: carrying secret names and grants broke 0026/FR-014. Fixed: no secret name, grant, or value is carried; the result lists what to save again (A11).
2. High: "never holds a secret" was false and the 0009/FR-007 warning was missing. Fixed in Intent, FR-002, A6, and the edge case on file sharing.
3. High: a hand-edited file could inject environment values, a switched-on schedule, or unknown fields. Fixed in FR-004, A2, and SC-003.
4. High: normal data has dangling links (deleted schedule target or maker, deleted lead of an archived member), so a valid export was refused by its own import. Fixed in FR-001, FR-004, FR-007, SC-011.
5. High: the settings row was incomplete and a restore could give agents more rights. Fixed: settings carried or not by name, permission switches carried and shown first (A10, SC-012).
6. High: no emptiness check at confirm. Fixed in FR-006, US2 scenario 7, SC-007.
7. Medium: tasks counted in the empty office and kept their ids; 0044 holds; own worktree branch name; new-temp commands in the preview; which caps apply; export larger than the import limit; FRs packed with behaviors (split into FR-001, FR-002, FR-007, FR-008); uncovered kinds of data (machine, finished temps, schedule history, revision counters, creation order, data folder files); the test rule made measurable (Test constraint, SC-008); one create entry per created agent (FR-008); the off reason of imported schedules (FR-007).
8. Low: citations, wording, pronouns, and the apostrophe in "owner's behalf".

## Gate review (fixed)

A gate review found 3 medium and 10 low items. All are fixed in `SPEC.md`:

1. Medium: secret names reached the file through placeholders in agent-supplied text. Fixed: every placeholder is written nameless and counted in the notice (FR-002, A12, SC-002).
2. Medium: switching on an imported schedule changed 0025 and 0035 without a MODIFIED entry. Fixed: MODIFIED 0025/FR-013 and 0035/FR-003, an imported schedule counts as office-off for agents (Terms, FR-007).
3. Medium: the folder check on an untrusted file could contact a network host. Fixed in the round after the re-gate: the import checks no path (see Round 2).
4. Low: the trace to a story that does not exist (FR-006 now US2); control characters follow the rule of each field; a failed overwrite leaves an existing file and the file is owner-only on every OS (SC-014); holds set by the office are carried and marked; links to temps come in empty and are named; the cap per agent is the cap per maker (0035/FR-004); the size limit is 32 MiB, based on the caps; format versions are given at merge; refusals name the field, never its value; no restore over a damaged office is a recorded known gap with a manual path; the team-only fixture is stated (SC-004); the checklist lines for MODIFIED and checkability are corrected.

## Re-gate (fixed)

A re-gate found 3 medium, 6 low, and 4 nit items. All are fixed in `SPEC.md`:

1. Medium: an imported schedule with a missing target, parent, or maker could be switched on without an edit. Fixed: it keeps the off reason of 0025/FR-010 or 0034/FR-006 (an edit is needed), or "maker gone" and stays agent-made; "imported" only when every link came (Terms, FR-007, SC-011).
2. Medium: "local absolute path" was undefined. Fixed in the round after the re-gate: the import checks no path (see Round 2).
3. Medium: a legal office could export a file that its import refused. Fixed: refusal only above the range tops, 200 schedules and 50 per maker (FR-004, SC-003, SC-016).
4. Low and nit: one shape for the secret placeholder (Terms, SC-017); FR-002 limited to the store's own records; the result says that no secret or grant came; A3 no longer claims a bound; field lists corrected; duplicate names after the rewrite fail the export; counts and references in this checklist.

## Round 2 (fixed)

A second re-gate found 1 medium and 4 nit items that this change closes in `SPEC.md`:

1. Medium: the check of folder existence in the import preview judged a path as written, not as the OS opens it, so some paths could still reach a network host. Fixed by removing the check: the import checks no path and contacts nothing, and 0037 reports a missing folder when the agent starts (FR-003, FR-008, PB-1, A7, Terms, edge cases, Clarifications). SC-013 is removed and its id is not reused; FR ids are unchanged.
2. Nit: "(as modified by 0034)" removed from MODIFIED 0025/FR-013, which keeps every living clause.
3. Nit: the Terms row of an imported schedule now uses the office-off wording of MODIFIED 0035/FR-003.
4. Nit: FR-004 and its edge case now say that a card note refuses a control character only when it is not tab or line feed, and that the other card fields refuse any control character.
