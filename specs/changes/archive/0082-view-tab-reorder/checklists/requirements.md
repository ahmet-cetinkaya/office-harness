# Requirements checklist: 0082-view-tab-reorder

Evaluated 2026-12-18 by the spec writer. The independent read of this revision is still open, so the spec stays draft.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology or file; the drag method is left to the plan.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion is measurable by an observer: each names a count or a state and a pass value.
- [x] The user experience lists the flow, the states, and the accessibility expectations; every state is covered by a requirement or a preserved behavior.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and failure inputs; no input needs authorization (the move is local to the window).
- [x] Key entities are listed (the last view gains the tab order).
- [x] At least two PRESERVED statements name behavior that must keep working (5).
- [x] At most ten requirements in this change (8 ADDED, 1 MODIFIED).
- [x] Defaults are recorded under Assumptions; no open [NEEDS CLARIFICATION] marker.
- [x] The MODIFIED entry (0031/FR-003) was word-compared with the living spec on main; it changes only the order rule.
- [x] The owner's decisions are each covered: press and hold then drag (FR-001), order kept across restarts (FR-007), drop indicator (FR-002), Escape cancels (FR-004), a short click shows the tab (FR-005), a keyboard way to move a tab (FR-006).
- [ ] An independent read of this revision agrees with the marks above.

## Notes

- 0031/A3 (the user cannot reorder the tabs) is an assumption, not a requirement; the ship step replaces it in the living spec with a pointer to this change.
