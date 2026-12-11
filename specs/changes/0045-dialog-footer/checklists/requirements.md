# Requirements checklist: 0045

Self-check of 2026-12-11, two rounds: the content passes, then the hostile-reader pass, which added FR-010 (a body with no control must scroll by the keyboard), SC-009, the "no footer when no action" clause of FR-001, and the edge cases for a growing body and a long title. Shape: full (two stories and new visible states, the Close button and the scrolling body, exceed the small shape).

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names. "Dialog", "button", and "accessible name" are product and accessibility terms, not design.
- [x] Focused on user value and readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed (Key entities: the change has no data); Deviations stays empty until execution.

## Requirement completeness

- [x] Every FR uses an EARS pattern with SHALL and an observable behavior (FR-001 to FR-010).
- [x] Every FR traces to a user story (US1: FR-001 to FR-005, FR-010; US2: FR-006 to FR-009); each story has a priority reason, an independent test, and scenarios.
- [x] Every SC is measurable with a count, a size, or a value, and is checked without the code (SC-001 to SC-009).
- [x] User experience lists the flow, the layout, every visible state with its covering FR or scenario, the design status (no fixed design), and accessibility.
- [x] Edge cases cover empty (switcher with no action), invalid (double activation), boundary (one action, two stages, short and narrow window, growing body), concurrent (close while a submit is sent), unauthorized and failure (server stops or rejects the token).
- [x] Key entities: omitted, the change involves no data.
- [x] PRESERVED holds eight statements (PB-1 to PB-8): focus trap, Escape, focus return, chosen first focus, Enter submits, accessible name from the title, 0026/FR-018, and 0033/FR-005, FR-007, FR-008, PB-5.
- [x] Assumptions A1 to A7 hold every default; no silent guess remains in the requirement text.
- [x] Out of scope bounds the change.

## Readiness

- [x] 0 NEEDS CLARIFICATION markers.
- [x] No vague words and no placeholders.
- [x] Terms are defined once (header, body, footer, action, Close button, dismiss action, chosen control, wide dialog) and used the same way throughout.
- [x] Size rule met: 10 FR entries, all ADDED, one capability (window-accessibility). The living spec grows from 8 to 18 requirements, within the limit of 30.

## Notes

- FR-008 cannot be exercised by a dialog of today, because no dialog disables its Cancel or Close action (A6). The plan proves it with a component-level check, not with an end-to-end test.
- The number 0042 named in the request is taken by 0042-about-screen; 0043 and 0044 are taken on other branches. This change uses 0045.
