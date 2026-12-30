# Requirements checklist: 0120

Checked on 2026-12-30 against `SPEC.md` (status `draft`, shape `full`).

Content quality:

- [x] No implementation detail in the spec: no language, storage engine, library, or file name of the code. Addresses, paths, and request names are in the contract.
- [x] Focused on user value, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. The pattern holds for all; FR-002, FR-004, and FR-005 hold more than one behavior each.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count or a time that an observer can confirm.
- [x] User experience lists the flow, the states, and accessibility. No mockup exists.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED`: 6.
- [x] Assumptions (A1 to A8) and dependencies (0100, 0101 shipped; 0119 in build) are listed.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague words and no placeholders.
- [x] Terminology is consistent across stories, requirements, entities, and criteria, and with 0100 and 0119.
- [x] Size: 10 new `FR-###` (7 in part A, 3 in part B).

Not done: no trial with a real model program; no measurement of search quality or speed.
