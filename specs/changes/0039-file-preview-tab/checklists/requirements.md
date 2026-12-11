# Requirements checklist: 0039

Self-check of 2026-12-11, one round, after the hostile-reader pass. Shape: full (three stories and new visible states exceed the small shape).

## Content quality

- [x] No implementation detail: no language, framework, storage, or API names. Extensions and the existing file read request are product behavior, not design.
- [x] Focused on user value and readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed; Deviations stays empty until execution.

## Requirement completeness

- [x] Every FR uses an EARS pattern with SHALL and an observable behavior (FR-001 to FR-007, and the three MODIFIED entries).
- [x] Every FR traces to a user story; each story has a priority reason, an independent test, and scenarios.
- [x] Every SC is measurable with a count, a time, or a value, and is checked without the code (SC-001 to SC-008).
- [x] User experience lists the flow, every visible state with its covering FR or scenario, the design status (no fixed design), and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities list the file tab (not stored).
- [x] PRESERVED holds five statements (PB-1 to PB-5), citing 0016/FR-003, FR-004, FR-007, 0016/PB-1, PB-3, and 0031/FR-003.
- [x] Assumptions A1 to A10 hold every default; no silent guess remains in the requirement text.
- [x] Out of scope bounds the change.

## Readiness

- [x] 0 NEEDS CLARIFICATION markers.
- [x] No vague words and no placeholders.
- [x] Terms are defined once (file tab, readable file, shown, extension, file type, isolated frame) and used the same way throughout.
- [x] Size rule met: 10 FR entries (7 ADDED, 3 MODIFIED), one capability (file-browser).

## Notes

- A1 records a conflict in the direction: 0016/FR-004 was listed as preserved, but a reveal that lasts while its tab stays open changes its hide rule. The spec modifies 0016/FR-004 for file tabs and keeps its send rule as PB-2. The owner should confirm this at approval.
