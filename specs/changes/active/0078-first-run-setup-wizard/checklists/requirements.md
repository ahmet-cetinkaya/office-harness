# Requirements checklist: 0078-first-run-setup-wizard

Evaluated 2026-12-18 by the spec writer; an independent read follows.

Re-evaluated 2026-12-18 after the review of #326: a custom CEO guide is covered, the person is told what the CEO may do on its own (structure setting of 0074), Skip setup starts nothing, the step and screen counts are stated, and 0049/FR-001 keeps the CEO guide card of 0073.

Re-evaluated 2026-12-20 against main after the server part of 0068, 0074, and 0083 shipped: the preset list has Pi (0053); the theme now has a Theme card in Settings (0083), and the Look step offers the Theme choice above the icon color (owner-proxy decision, FR-006); the dependency line says what has shipped; the 0049/FR-001 entry follows the current text.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice (code paths appear only in Context as observed facts).
- [x] Every requirement traces to a story or, in the small shape, to the Intent.
- [x] Every success criterion is measurable by an observer.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and unauthorized inputs where they apply.
- [x] At least two PRESERVED statements name behavior that must keep working.
- [x] At most ten requirements in this change.
- [x] Defaults are recorded under Assumptions.
- [x] No open [NEEDS CLARIFICATION] marker. The owner-side decisions are recorded under Clarifications (decided on the owner's behalf, the owner may overturn); the spec stays draft until a gate approves it.
