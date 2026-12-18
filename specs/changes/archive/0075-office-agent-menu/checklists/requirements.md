# Requirements checklist: 0075-office-agent-menu

Evaluated 2026-12-17 by the spec writer and again on 2026-12-18 after the review of the pull request, after the re-gate that added the keyboard route to the floor menu (FR-008) and the 0032/PB-5 entry, and after the change that gives the icon layout its own keyboard routes (FR-009, FR-010, SC-010). The independent re-read of this revision is still open, so the spec stays draft.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice (code paths appear only in Context as observed facts).
- [x] Every requirement traces to a story or, in the small shape, to the Intent.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and unauthorized inputs where they apply.
- [x] At least two PRESERVED statements name behavior that must keep working.
- [x] At most ten requirements in this change.
- [x] Defaults are recorded under Assumptions.
- [x] Every shipped requirement, preserved behavior, or table row that this change alters has a MODIFIED entry with its full revised text, checked against the living spec on main. The Office isometric Out of scope line and the empty-office edge cases and states are quoted in full, the two other copies of the desk rule (0032/PB-1 and 0064/PB-6) are modified as 0051/PB-2 is, and 0032/FR-004 (floor menu key on a Floors list row) and 0032/PB-5 (desks are not renamed) are quoted from the living spec on main.
- [x] No open [NEEDS CLARIFICATION] marker. The owner-side decisions are recorded under Clarifications (decided on the owner's behalf, the owner may overturn).
- [x] Every floor has a keyboard route to its menu at every window width: the Floors list row in the wide layout (FR-008, US3 scenarios 3 and 4, SC-009), the desk's agent menu and the tab stop of a floor with no desk in the icon layout (FR-009, FR-010, US3 scenarios 5 to 7, SC-010), including with no agent, which 0005/FR-008 as modified requires.
- [ ] The 0033/FR-004 window range (960 to 1299 CSS px) is taken from the review; 0033 is not in this tree and the range is not re-checked against its text.
- [ ] An independent read of this revision agrees with the marks above.
