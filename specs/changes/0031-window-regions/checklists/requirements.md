# Requirements checklist: 0031-window-regions

Spec: `specs/changes/0031-window-regions/SPEC.md` · Status: draft · Shape: full · Date: 2026-11-30 · Result: 16 of 16 items pass. No `[NEEDS CLARIFICATION]` marker. Every requirement id that the spec cites was checked against the specs on this branch.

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

- **Size rule:** 6 ADDED and 4 MODIFIED (0003/FR-008, 0005/FR-001, 0005/FR-006, 0008/FR-010) requirements, 10 in all. The whole layout was split into 0031, 0032, and 0033 so that each change stays within the rule.
- **Unchanged under new terms:** 0003/FR-001, 0003/FR-004, 0003/FR-005, 0005/FR-005, 0008/FR-009, 0017/FR-007, 0027/FR-001, 0029/FR-007, and the success criteria 0003/SC-002, 0003/SC-006, and 0027/SC-001 keep their text (Context). 0005/PB-2 and 0027/PB-7 get new wording in Context.
- **Decisions applied:** fixed tab order, no command palette, no per-agent idle sleep field, no sample numbers from the design.
- **Design link:** the owner chose the design on 2026-11-28. A fixed copy is not in this repository, so the spec describes the design in text and states that the plan adds the fixed copy before it builds the visuals. This item passes on that condition; a reviewer who wants the copy first can hold the approval.
- **Hostile-reader pass:** done in 2 rounds. Findings fixed in place: the tab close rule (now: the Office view shows), the meaning of "the panel" and "the agent list" after the change (Terms), the last view when another middle view showed at close, and changes that are not saved in the Settings tab.
