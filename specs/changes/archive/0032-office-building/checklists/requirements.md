# Requirements checklist: 0032-office-building

Spec: `specs/changes/archive/0032-office-building/SPEC.md` · Status: shipped · Shape: full · Date: 2026-11-30 · Result: 16 of 16 items pass. No `[NEEDS CLARIFICATION]` marker. Every requirement id that the spec cites was checked against the specs on this branch.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed when the change involves data.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the spec contract's Size rule.

## Notes

- **Size rule:** 5 ADDED and 5 MODIFIED (0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009) requirements, 10 in all. Five success criteria of 0005 are modified (SC-001, SC-002, SC-003, SC-004, SC-007).
- **Decisions applied:** a fixed scene with depth and characters made once from 3D models, the view from the front and above, one character per CLI in original art, agents without a team on the floor "0 · No team", stacked floors with the CEO floor pinned, Needs you on a desk as signs plus text in the accessible name, the focus card, and the short Needs you list, and the last output line moved from the plate to the focus card (0005/SC-003 changed to match).
- **Design link:** the owner chose the design on 2026-11-28. A fixed copy is not in this repository, so the spec describes the design in text and states that the plan adds the fixed copy before it builds the visuals. This item passes on that condition; a reviewer who wants the copy first can hold the approval.
- **Hostile-reader pass:** done in 2 rounds. Findings fixed in place: the CEO floor under a filter, a lead that does not match while members do, a Floors row of a floor with no desk, floor numbers after a team is deleted, and a temp whose parent has no role.
- **Review round 1 (2026-11-30):** 0005/FR-008 keeps "every scene action available from the keyboard"; Space selects an agent as in the Agents view (0031/FR-004); the supersedes header lists 0005/SC-001 to SC-004 and SC-007; a temp of the CEO sits on the CEO floor outside the CEO's office; a CEO hidden by the project choice or the search has its own text; the lead office stands above the member rows in a narrow middle region; the CEO floor stays in view only while the floor area is at least 500 CSS px tall (A12, an estimate the plan measures); US3 has a story sentence; SC-008 measures these.
