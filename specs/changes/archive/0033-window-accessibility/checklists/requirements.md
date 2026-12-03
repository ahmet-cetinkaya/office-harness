# Requirements checklist: 0033-window-accessibility

Spec: `specs/changes/archive/0033-window-accessibility/SPEC.md` · Status: shipped · Shape: full · Date: 2026-11-30 · Result: 16 of 16 items pass. No `[NEEDS CLARIFICATION]` marker. Every requirement id that the spec cites was checked against the specs on this branch.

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

- **Size rule:** 8 ADDED requirements and no MODIFIED requirement, 8 in all.
- **Decisions applied:** accessibility is part of the new layout and takes the place of the accessibility pass on the old layout; a light theme with the same thresholds as the dark theme.
- **Design link:** the owner chose the design on 2026-11-28. A fixed copy is not in this repository, so the spec describes the design in text and states that the plan adds the fixed copy before it builds the visuals. This item passes on that condition; a reviewer who wants the copy first can hold the approval.
- **Hostile-reader pass:** done in 2 rounds. Findings fixed in place: the focus target when the origin is gone, the terminal keys that must still reach the CLI, focus when a region stops showing at a narrow width, and a focus card that would cover the focused desk.
- **Review round 1 (2026-11-30):** the change has its own capability, `window-accessibility`, so that `agent-panel` stays under 30 requirements; the first breakpoint is 1300 CSS px after a measurement (A1), and the plan may move a breakpoint by measurement as a deviation; the light theme is drawn and A4 says so, and the terminal colors of the light theme stay for the plan to measure; US2 has a story sentence.
