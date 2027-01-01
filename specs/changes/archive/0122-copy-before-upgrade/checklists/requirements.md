# Requirements checklist: 0122

Checked on 2027-01-01 against `SPEC.md` (status `draft`, shape `small`).

Content quality:

- [x] No library, function, or code file is named. The guide and the folders that the person sees are named, because the person uses them.
- [x] The text starts from what the person can lose and is readable without knowledge of the code.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [x] Every `FR-###` uses an EARS pattern with `SHALL`, has an observable result, and traces to the Intent.
- [x] User stories, User experience, and Key entities: omitted (small).
- [x] Every `SC-###` is a count that an observer can confirm.
- [x] Edge cases cover a big office, a process that is ended at each point, files that could not move, a foreign file, and a copy that cannot be removed. A damaged database, a full disk, missing rights, and repeated tries are in FR-002, FR-003, SC-002, and SC-004. A new office is in FR-001.
- [x] Security: the rights of a copy, hidden agent sessions, links, and the private data that a copy keeps each have a requirement, a criterion, or an assumption.
- [x] `PRESERVED`: 5. Each was checked against the living specs or the current code.
- [x] Assumptions and the order of release are listed.
- [x] Out of scope bounds the change.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague word and no placeholder stands without an observable.
- [x] The words upgrade and copy have one meaning in the whole text.
- [x] Small shape: 3 `FR-###`, one capability, no new state of the user interface, no Key entities.

## Notes

- FR-002 changes the reason text of a state that the app already has. It adds no state.
