# Requirements checklist: 0074-ceo-office-control

Evaluated 2026-12-17 by the spec writer and again on 2026-12-18 after the review of the pull request. The independent re-read passed on the pull request.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice (code paths appear only in Context as observed facts).
- [x] Every requirement traces to a story or, in the small shape, to the Intent.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and unauthorized inputs where they apply.
- [x] At least two PRESERVED statements name behavior that must keep working.
- [x] At most ten requirements in this change.
- [x] Defaults are recorded under Assumptions.
- [x] Every shipped requirement, preserved behavior, or table row that this change alters has a MODIFIED entry with its full revised text, checked against the living spec on main. 0068 is not on main, and this change does not modify it. 0044/FR-004, its edge case, and its out-of-scope line are modified, because an agent may now request an archive, a restore, or a permanent delete.
- [x] No open [NEEDS CLARIFICATION] marker. The owner-side decisions are recorded under Clarifications (decided on the owner's behalf, the owner may overturn).
- [x] An independent read of this revision agrees with the marks above. The independent review of the pull request that added this spec passed before it merged (2026-12-18).
