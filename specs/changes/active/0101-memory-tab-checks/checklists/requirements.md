# Requirements checklist: 0101

Checked on 2026-12-23 against `SPEC.md` (status `draft`, shape `full`).

Content quality:

- [x] No implementation detail: no language, framework, storage, API, or file name is chosen here. Markdown is the format that the person gets.
- [x] Focused on user value, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and has an observable result.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count or a time that an observer can confirm.
- [x] User experience lists the flow, the states, and accessibility, and the table of states names what covers each. No design exists.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED`: 6.
- [x] Assumptions (A1 to A12) and dependencies (0097, 0098, 0100) are listed.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0. The capability waits for the marker of 0100.
- [x] No vague words and no placeholders.
- [x] Terminology is consistent across stories, requirements, entities, and criteria, and with 0100.
- [x] Size: 10 new `FR-###`. With the 7 changed ones it holds 17, so Out of scope records the split that was not made.

## Notes

- Changed entries: 0040/FR-001 and 0040/FR-003 (from the texts of 0097 and 0098) and 0040/FR-008 (from the living spec). A script copied them and added only the 0101 clauses. They must be compared again when 0097 and 0098 ship.

## Hostile-reader pass

- "It only proposes" did not hold for a review by a member, whose team writes are active at once. FR-009 makes them proposals while the review is open.
- An undo could take back the work of somebody else. FR-004 leaves such entries as they are and names them.
- "Read" could mean that the person opened a flagged entry, which would remove the flag. A4 counts reads by agents and gives the person Confirm.
- The check of a source could look at any path that an agent wrote. FR-008 stays inside the folder of the project and opens no file.
- An export could hold the names of secrets. FR-005 follows 0026/FR-015.
- The new marks could go before the person saw the list. FR-006 counts the tab as opened only after the list has loaded.
