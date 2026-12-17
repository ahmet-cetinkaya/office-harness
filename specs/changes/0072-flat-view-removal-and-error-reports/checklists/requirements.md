# Requirements checklist: 0072 Remove the Flat view and report errors as GitHub issues

Checked on 2026-12-17 against `SPEC.md` (status `draft`, shape `full`), after the independent review of the same day.

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names; places are named by what a person sees (the Office view, the Report window, the browser). The templates are named by their title and the folder of the repository, as the owner asked. Quoted text of living entries (0051/A2) keeps the one technology word that the living entry holds.
- [x] Focused on user value: each story says what the person gets and why.
- [x] Sections that do not apply are removed; every section of a full spec has content (Deviations reads "None." until the first decision).

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior. The 7 ADDED entries do. The 15 MODIFIED entries keep the wording form of their source change (some are compound, as their source entries are); 0051/PB-2, 0051/PB-4, 0064/PB-1, 0064/PB-3, 0051/SC-010, the assumptions, and the edge rows are not EARS because their targets are not.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios (US1: 6, US2: 5, US3: 3, US4: 1).
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-007); SC-004 names its method (marker strings in the office, search of the issue text); SC-002 no longer depends on the plan's own inventory (0 unclassified failure messages).
- [x] User experience lists the flow, eleven visible states each mapped to an FR and a scenario, the reason for no design link, and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (a rejected token, not signed in on GitHub), and failure inputs, plus a long renderer text, no 3D drawing, not connected, a browser that cannot open, and a Report button inside a dialog.
- [x] Key entities are listed (Issue text, System line).
- [x] PRESERVED statements: 6 (PB-1 to PB-6), taken from the current app.
- [x] Assumptions (A1 to A15) are listed, with the merge target of every entry (A12) and the privacy default for owner approval (A13); the inventory of error displays is a planning task (A3).
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The open points are settled by defaults the owner may overturn: the error texts (A1), the issue headings (A2), no error message in the issue (A4), the six System lines as not office data (A13), no memory budget after the Flat style (A14).
- [x] No vague words or placeholders; "at once" is bounded by 1 second and 2 seconds in FR-003 and 0051/FR-005.
- [x] Terminology is consistent: error display, Report button, Report window, Issue text, System lines, Agent kind, Fixed name (Terms).
- [ ] Size: the spec spans two capabilities (office-isometric with three other living specs, and the new issue-reporting) and holds 7 ADDED and 15 MODIFIED `FR-###` entries (22 in all, above the limit of 10), with 12 modified success criteria, 4 modified preserved behaviors, and several modified assumptions and edge rows. The split is recorded in Out of scope as `Split: proposed 0072-error-reports, 0073-flat-view-removal; kept as one - the owner asked for one spec for one card`, with a Clarifications entry. The plan can order the Report entries and the Flat removal as separate tasks.

## Text rules

- [x] No em dash, en dash, arrow, or zero-width character; no office, agent, or vendor-internal names; no card keys. GitHub and the repository name ahmet-cetinkaya/office-harness are named because the owner asked for them.

## Notes

- Size (open): "the spec spans two capabilities (office-isometric with three other living specs, and the new issue-reporting) and holds 7 ADDED and 15 MODIFIED `FR-###` entries". The owner asked for one spec; the item stays unchecked until the owner accepts the record or asks for the split.
- EARS (open): the MODIFIED entries that are preserved behaviors, success criteria, assumptions, and edge rows use the form of their targets, not an EARS pattern.
- Open decision for the owner (A13, Clarifications): the six System lines, which list agent kind names with no counts, are recorded as not office data under 0001/FR-005.
- Lifecycle drift of other changes (reported, not fixed here): 0042 (About view) and 0045 (dialog footer) are `status: approved` and still under `specs/changes/`, although their work is in the app. They are cited as approved changes.
