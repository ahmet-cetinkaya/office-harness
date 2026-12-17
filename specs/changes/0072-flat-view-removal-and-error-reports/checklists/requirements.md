# Requirements checklist: 0072 Remove the Flat view and report errors as GitHub issues

Checked on 2026-12-17 against `SPEC.md` (status `draft`, shape `full`), after the revision that answers the gate review of the same day.

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names; places are named by what a person sees (the Office view, the Report window, the browser). The templates are named by their title and the folder of the repository, as the owner asked. Quoted text of living entries (0051/A2) keeps the one technology word that the living entry holds.
- [x] Focused on user value: each story says what the person gets and why.
- [x] Sections that do not apply are removed; every section of a full spec has content (Deviations reads "None." until the first decision).

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior. The 8 ADDED entries do. The 17 MODIFIED `FR-###` entries keep the wording form of their source change (some are compound, as their source entries are); the MODIFIED preserved behaviors, success criteria, assumptions, and edge rows are not EARS because their targets are not.
- [x] Every MODIFIED entry keeps the living text word for word except the changes that its note declares, and keeps its original story tag with the story of this change appended (checked by a word-level comparison against the living specs). The wording "Agents view" of the living text is kept in MODIFIED entries.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios (US1: 7, US2: 8, US3: 4, US4: 1).
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-009); SC-001 states observable behavior in 5 states; SC-004 names its method (marker strings, including the name of the computer, the name of the account, and the home folder, and a renderer text with a path); SC-002 does not depend on the plan's own inventory; FR-001 has SC-008, and the Copy and fallback flow has SC-009.
- [x] User experience lists the flow, thirteen visible states each mapped to an FR and a scenario, the reason for no design link, and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (a rejected token, not signed in on GitHub), and failure inputs, plus a long renderer text, a value with machine identity, no 3D drawing, not connected, a browser that cannot open, GitHub unreachable or without a body, a failed copy, a self-closing error display, and a Report button inside a dialog.
- [x] Key entities are listed (Issue text, System line).
- [x] PRESERVED statements: 6 (PB-1 to PB-6), taken from the current app.
- [x] Assumptions (A1 to A17) are listed, with the merge target of every entry (A12); the open owner decisions are A13 (agent kinds line under 0001/FR-005) and A14 (memory budget); A15 records the unverified body behavior of GitHub with its fallback.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The open points are settled by defaults the owner may overturn: the error texts (A1), the issue headings (A2), no error message in the issue (A4), the agent kinds line as a narrow exception to 0001/FR-005 (A13, open owner decision), the 50 MB memory budget against the scene set Unavailable (A14, open owner decision), and the Report window that stays open with a Copy button (A15).
- [x] No vague words or placeholders; "at once" is bounded by 1 second and 2 seconds in FR-003 and 0051/FR-005.
- [x] Terminology is consistent: error display, Report button, Report window, Issue text, System lines, Agent kind, Fixed name (Terms). "Report link" appears only where it quotes the owner's wording (Clarifications).
- [ ] Size: the spec spans the new capability `issue-reporting` and four existing living specs, and holds 8 ADDED and 17 MODIFIED `FR-###` entries (25 in all, above the limit of 10), with many modified success criteria, preserved behaviors, assumptions, and edge rows. The split is recorded in Out of scope as `Split: proposed 0072-error-reports, 0073-flat-view-removal; kept as one - the owner asked for one spec for one card`, with a Clarifications entry. The plan can order the Report entries and the Flat removal as separate tasks.

## Text rules

- [x] No em dash, en dash, arrow, or zero-width character; no office, agent, or vendor-internal names; no card keys. GitHub and the repository name ahmet-cetinkaya/office-harness are named because the owner asked for them.

## Notes

- Size (open): the owner asked for one spec; the item stays unchecked until the owner accepts the record or asks for the split.
- EARS (open): the MODIFIED entries that are preserved behaviors, success criteria, assumptions, and edge rows use the form of their targets, not an EARS pattern.
- Open decision for the owner (A13, Clarifications): the line of agent kinds is allowed as a narrow exception in 0001/FR-005 as modified; the spec does not treat it as settled. If the owner declines, the System lines number five.
- Open decision for the owner (A14, Clarifications): the 50 MB memory budget stays with the baseline "scene set Unavailable"; the owner may keep it, change the figure, or drop it.
- Unverified (A15): whether GitHub keeps the body of the address when it also names a template. The Report window stays open with a Copy button so that the person can paste the text; the plan checks it on GitHub.
- Re-checked after the second gate: the notes of 0032/FR-001 and 0032/SC-007 declare the reworded 0051 notes; `supersedes:` lists only entries that REMOVED replaces; FR-005 covers backslash, drive-letter, and network paths and removes a computer name only from 4 characters (SC-004 tests both sides); FR-003 and A16 exclude the case of a modal dialog that holds focus; the merge list adds the 0070 state row "Unavailable, lost", the 0070 edge row "The app cannot tell its own version", and the 0070 Design sentence, each in full with a declared change.
- The "Notes from Deviations" of 0051 are not merged or edited (stated in the MODIFIED group of 0051).
- Lifecycle drift of other changes (reported, not fixed here): 0042 (About view) and 0045 (dialog footer) are `status: approved` and still under `specs/changes/`, although their work is in the app. They are cited as approved changes.
