# Requirements checklist: 0100

Checked on 2026-12-23 against `SPEC.md` (status `draft`, shape `full`).

Content quality:

- [x] No implementation detail: no language, framework, storage, API, or file name is chosen here.
- [x] Focused on user value, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and has an observable result.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count or a time that an observer can confirm.
- [x] User experience lists the flow, the states, and accessibility, and each state has an `FR-###` or a scenario. No design exists.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED`: 7.
- [x] Assumptions (A1 to A12) and dependencies are listed.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0 of at most 3. The new capability name was approved on 2026-12-23.
- [x] No vague words and no placeholders.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] Size: 10 new `FR-###`. With the 13 changed ones it holds 23, so Out of scope records the split that was not made.

## Notes

- The capability `project-team-memory` is new: no living spec covers what agents write down for each other.
- Changed entries: 0002/FR-008, 0007/FR-007, 0007/FR-009, 0026/FR-012, 0040/FR-007, 0068/FR-001, 0068/FR-009, 0068/SC-009, 0079/FR-002, 0061/FR-001, 0061/FR-003, 0061/FR-004, 0044/FR-007, and 0074/FR-005. A script copied them from the living specs and added only the 0100 clauses.

## Hostile-reader pass

- "Its project" had two meanings for an agent whose own project differs from the project of its team. The term Place names the project of the team.
- The refusal of an entry of another team could show that the entry exists. FR-002 gives the answer of an unknown id.
- A loop of proposals passed the cap of 200 active entries. FR-006 has caps for waiting proposals.
- An agent could change a pinned title and so write into the briefing of others. FR-009 ends the pin.
- A new version of the export file could make older files unreadable. FR-008 names them.
- "The same for every program" could stop at the known kinds. FR-010 and SC-011 include a script that the office does not know.
