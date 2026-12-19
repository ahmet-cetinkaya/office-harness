# Requirements checklist: 0088-ceo-always-awake

Evaluated 2026-12-20 by the spec writer. The independent read is still open, so the spec stays draft.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice (code paths appear only in Context as observed facts).
- [x] Every requirement traces to a story.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs where they apply.
- [x] At least two PRESERVED statements name behavior that must keep working.
- [x] At most ten requirements in this change (9).
- [x] Defaults are recorded under Assumptions.
- [x] Every shipped requirement or table row that this change alters has a MODIFIED entry with its full revised text, checked against the living spec on main: 0018/FR-002, 0018/FR-003, 0018/FR-004, and the 0007 rate limit row. 0002/FR-008 is modified in the text that 0074 gives it, and 0074/FR-009, 0074 US4 scenario 1, and 0074/SC-007 are modified as 0074 stands on main, because 0074 is a draft there and not shipped; each addition is marked, and the plan rebases these entries if 0074 changes before it ships.
- [x] Dependencies named: 0074 (continue of a stopped descendant, which this change extends to an interrupted one, refusal of setting changes by agents) and 0068 (session briefing) ship first.
- [x] No open owner question. Q1 to Q7 were decided by gate on the owner's behalf, 2026-12-20, and are recorded under Clarifications.
- [x] Every requirement has a success criterion: FR-001 (SC-010), FR-005 (SC-011), and the bound over repeated server starts (SC-012) were added on review.
- [x] The documentation lines that this change makes wrong are named in Context for the plan.
- [ ] An independent read of this revision agrees with the marks above.
