# Requirements checklist: 0061 Office backup and restore

Checked on 2026-12-13 against `SPEC.md` (status `draft`, shape `full`).

## Content quality

- [x] No implementation detail: no language, framework, storage, table, script, or code layout is named. Database scripts of 0044 and 0052 are named only to state why the file names data by what it is.
- [x] Focused on user value: each story says what the person gets and why.
- [x] Sections that do not apply are removed; every section of a full spec has content.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior (FR-001 to FR-010).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-012).
- [x] User experience lists the flow, the visible states (each maps to an FR), the reason for no design link, and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed (export file, record in the file, import result).
- [x] PRESERVED statements: 6 (PB-1 to PB-6); the rule that no test touches the owner's real office data is the Test constraint in Context, measured by SC-008.
- [x] Assumptions (A1 to A11) and dependencies (0044 and 0052 merge first) are listed.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. Ten open questions are decided on the owner's behalf and recorded in Clarifications ("owner may overturn").
- [x] No vague words or placeholders.
- [x] Terminology is consistent: carried, not carried, empty office, preview, export file, format version.
- [x] Size: 10 ADDED + 0 MODIFIED = 10 FR entries, within the limit of 10.
- [x] Pending migrations: the spec names data by kind, keeps the format version apart from database versions (A2), starts the build after 0044 and 0052 merge (A1), and checks coverage against the final scripts (SC-009).

## Text rules

- [x] No em dash, no en dash, no arrows.
- [x] No people or team names, no ticket keys; "the owner" for the product owner.
- [x] Qualified ids for other changes, bare ids for this change's entries.

## Independent read (fixed)

An independent read found 6 high, 12 medium, and 10 low items. All are fixed in `SPEC.md`:

1. High: carrying secret names and grants broke 0026/FR-014. Fixed: no secret name, grant, or value is carried; the result lists what to save again (A11).
2. High: "never holds a secret" was false and the 0009/FR-007 warning was missing. Fixed in Intent, FR-002, A6, and the edge case on file sharing.
3. High: a hand-edited file could inject environment values, a switched-on schedule, or unknown fields. Fixed in FR-005, A2, and SC-003.
4. High: normal data has dangling links (deleted schedule target or maker, deleted lead of an archived member), so a valid export was refused by its own import. Fixed in FR-001, FR-005, FR-008, SC-011.
5. High: the settings row was incomplete and a restore could give agents more rights. Fixed: settings carried or not by name, permission switches carried and shown first (A10, SC-012).
6. High: no emptiness check at confirm. Fixed in FR-007, US2 scenario 7, SC-007.
7. Medium: tasks counted in the empty office and kept their ids; 0044 holds; own worktree branch name; folder check wording (A7, PB-1); new-temp commands in the preview; which caps apply; export larger than the import limit; FRs packed with behaviors (split into FR-001, FR-003, FR-009, FR-010); uncovered kinds of data (machine, finished temps, schedule history, revision counters, creation order, data folder files); the test rule made measurable (Test constraint, SC-008); one create entry per created agent (FR-009); the off reason of imported schedules (FR-008).
8. Low: citations, wording, pronouns, and the apostrophe in "owner's behalf".
