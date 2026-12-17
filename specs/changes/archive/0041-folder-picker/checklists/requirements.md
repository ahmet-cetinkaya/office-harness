# Requirements checklist: 0041-folder-picker

Spec: [SPEC.md](../SPEC.md) (status: draft, shape: full). Checked on 2026-12-11. Passes run: defaults before questions, success-criteria rules, hostile-reader pass. Rounds: 1.

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] omitted: Key entities. The change involves no data; a folder path is the value of an existing field.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two). PB-1 to PB-4.
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.

## Readiness

- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec. Count: 0.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the Size rule: one capability, 9 `FR-###` entries (limit 10).

## Notes

- Shape: `full`, not `small`. The small shape allows one user story, at most three `FR-###`, and no new user-interface state. This change needs nine requirements (the security requirement FR-009 alone cannot merge into another), and it adds a new Error state (FR-005).
- One observable behavior: FR-005 ("show ... a reason ... and WHEN the user then picks a folder or edits the field, ... remove that reason") and FR-006 (accessible name, focus order, Enter and Space, focus mark) group closely linked observables of one control, as the living spec does (for example 0031/FR-004). Each clause has its own check: SC-003 for FR-005, SC-004 and SC-005 for FR-006.
- Implementation detail: PB-3 and SC-006 name the `dialog:` and `fs:` permission prefixes. This is intentional: they quote the existing preserved rule 0033/A7 of the window-accessibility living spec, so the regression check stays exact. No other technology, file, or command name appears.
- Hostile-reader findings folded in: the path form (FR-003, "as the operating system writes it"; edge case for spaces and non-ASCII), a second activation while the dialog is open (FR-008), a form that closes while the dialog is open (edge case), the template with many agent fields (edge case), the disabled field (edge case and User experience state), a path given by web content (FR-009 and edge case), and the dialog start place (A1).
- Dependency: A6 names a parallel change that adds a working folder field to the Settings agent tab; FR-001 covers it without naming its internals.
