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
- [x] Every shipped requirement or table row that this change alters has a MODIFIED entry with its full revised text, checked against the living spec on main: 0018/FR-002, 0018/FR-003, 0018/FR-004, and the 0007 rate limit row. 0002/FR-008 is modified in the text that 0074 gives it, because 0074 is not on main; the plan rebases this entry if 0074 changes before it ships.
- [x] Dependencies named: 0074 (continue of an interrupted descendant, refusal of setting changes by agents) and 0068 (session briefing) ship first.
- [ ] No open owner question. Q1 to Q7 under Clarifications wait for the owner; the draft uses the default of each.
- [ ] An independent read of this revision agrees with the marks above.
