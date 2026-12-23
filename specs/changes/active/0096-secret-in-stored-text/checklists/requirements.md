# Requirements checklist: 0096

Checked on 2026-12-23 against `SPEC.md` (status: approved, shape: small).

- [x] The Intent names the problem and the outcome.
- [x] Each modified entry holds its full text and keeps its id; for 0026/FR-012 only the last paragraph changes, and the entry says so.
- [x] Each success criterion can be counted without reading the code.
- [x] `PRESERVED` statements name what must not change (PB-1 to PB-5).
- [x] Edge cases cover a value inside a word, a text over its limit, unsaved text, a locked store, a reset, an unreadable record, a stop between the two steps, and a failed second step (SC-004).
- [x] The findings of the first review are in: the reach of the gate, a late unlock, a failed secret change, the set of values, and seven smaller ones.
- [x] Assumptions and known limits are listed; no `[NEEDS CLARIFICATION]` marker is left.
- [ ] Size: 3 new requirements, which fits the small shape, but the line of FR-003 is new on the screen. The small shape is the owner's choice.
