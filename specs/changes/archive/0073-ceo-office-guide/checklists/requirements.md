# Requirements checklist: 0073-ceo-office-guide

Evaluated 2026-12-17 by the spec writer; an independent read follows.

Re-evaluated 2026-12-18 after the review of #326: the dependency on 0074 is declared, the 0049/FR-001 entry is modified, the guide card has its place in the Agents group, SC-002 has a pass condition, and the three 0068 entries were compared word for word with 0068 as it stands (they only add); the comparison is repeated when 0068 merges.

Re-evaluated 2026-12-18 against 0079 (on main) and 0068 after its review fixes: the 0068 entries still only add to its text; 0068/FR-004 is now modified so that a change of the guide counts as a change of the briefing; the quotes of this change in 0079 match it word for word; A1 tells the guide's approval step from the Expert mode of 0079.

Re-evaluated 2026-12-20 against main after the server part of 0068 and the whole of 0074 shipped: the four 0068 entries still match 0068 word for word (they only add); the dependency lines say that 0074 has shipped and that the desktop part of 0068 has not; the 0049/FR-001 entry follows the current text (Appearance group with Theme, 0083).

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice (code paths appear only in Context as observed facts).
- [x] Every requirement traces to a story or, in the small shape, to the Intent.
- [x] Every success criterion is measurable by an observer.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and unauthorized inputs where they apply.
- [x] At least two PRESERVED statements name behavior that must keep working.
- [x] At most ten requirements in this change.
- [x] Defaults are recorded under Assumptions.
- [x] No open [NEEDS CLARIFICATION] marker. The owner-side decisions are recorded under Clarifications (decided on the owner's behalf, the owner may overturn); the spec stays draft until a gate approves it.
