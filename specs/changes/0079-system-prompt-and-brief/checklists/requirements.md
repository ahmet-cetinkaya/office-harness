# Requirements checklist: 0079-system-prompt-and-brief

Evaluated 2026-12-18 by the spec writer. The independent read of this revision is still open, so the spec stays draft.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] The user experience lists the flow, the states, and the accessibility expectations; every state is covered by a scenario or a requirement.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] At least two PRESERVED statements name behavior that must keep working (7).
- [x] At most ten requirements in this change (10).
- [x] Defaults are recorded under Assumptions and Clarifications; no open [NEEDS CLARIFICATION] marker.
- [x] Every entry of 0068 and 0073 that this change alters has a MODIFIED entry; the MODIFIED texts were taken from the branches of 0068 (in progress) and 0073 (draft) and are compared again with the final text before approval and before ship.
- [x] The scan for office-internal names, card keys, dashes, and arrows finds nothing.
- [ ] An independent read of this revision agrees with the marks above.

## Notes

- Revised on 2026-12-18 after the owner's clarification: Expert mode is a switch of one agent in its Settings tab (not a setting of the office), the persona is not renamed, and the change stays small. 0073 is not folded in: only its placement, its default text for the CEO, and two of its success criteria are modified (MODIFIED block); its office-wide custom guide, card, approval step, and reset stay (PB-3).
- 0078 (draft) says "CEO guide" and needs no edit: the CEO guide stays a thing of 0073.
