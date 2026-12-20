# Requirements checklist: 0080-agent-private-files

Evaluated 2026-12-18 by the spec writer; revised after the first independent read (kinds, process entries, per-session state, move rules). The independent reads of the spec gate and the plan gate (2026-12-18 to 2026-12-20) agreed with the marks below, and the spec was approved.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file format, or API; the OS mechanism is left to the plan (A1). File names appear as the observed layout of the data folder, in Context and FR-001.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] The user experience lists the flow, the states, and the accessibility expectations; every state is covered by a scenario or a requirement.
- [x] Edge cases cover empty, invalid or boundary, concurrent or failure, and unauthorized inputs.
- [x] Key entities are listed.
- [x] At least two PRESERVED statements name behavior that must keep working (5).
- [x] At most ten requirements in this change (9 ADDED, 1 MODIFIED).
- [x] Defaults are recorded under Assumptions and Clarifications; no open [NEEDS CLARIFICATION] marker.
- [x] The one MODIFIED entry (0001/FR-009) was taken word for word from the living spec on main and only adds.
- [x] Alternatives that were not chosen are recorded under Out of scope with the reason.
- [x] An independent read of this revision agrees with the marks above.

## Notes

- The spec describes a weakness of the current layout in its Intent. It is written as a hardening change and is kept on a local branch until the fix is ready to merge.
- 0049 is not modified: the Office token card gains one line of text, which 0049/FR-001 allows ("unless a requirement of a later change changes them").
