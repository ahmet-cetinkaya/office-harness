# Requirements checklist: 0090-task-page

Evaluated 2026-12-20 by the spec writer. The independent read of this revision is still open, and five owner questions are open, so the spec stays draft.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice; the library choice is in research.md only.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] The user experience lists the flow, the states, accessibility, and both themes; every state is covered by a scenario or a requirement.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] At least two PRESERVED statements name behavior that must keep working (7).
- [ ] At most ten requirements in this change: 16 ADDED. A split into 0090 to 0093 is proposed under Out of scope; the spec is kept as one at the owner's request, with stories that ship in phases.
- [x] Defaults are recorded under Assumptions and Clarifications; no open [NEEDS CLARIFICATION] marker. The five owner questions are listed under Open questions, each with a recommended option that the text follows.
- [x] Every entry of another change that this change alters has a MODIFIED entry (0027/FR-003, 0027/FR-005, 0027/PB-4, 0029/FR-004, 0030/FR-001, 0030/FR-002, 0002/FR-008, 0007/FR-007), with the text taken from its living file on 2026-12-20.
- [x] The living spec of the task board has 487 lines (past 400); this change starts the living spec `task-page` for its own entries.
- [x] The scan for office-internal names, card keys, dashes, and arrows finds nothing.
- [ ] An independent read of this revision agrees with the marks above.

## Notes

- Security topics covered: rendering of untrusted markdown (FR-005, SC-005), attachment storage and names (FR-011), agent file paths (FR-012, SC-010), agent access beyond board agents (FR-008, Open question 1), and the rate limit (0007/FR-007 modified).
- Open question 1 changes the trust rule of 0030 for members; if the owner picks (a), FR-008 and FR-012 drop the card assignee agent and the MODIFIED entries 0027/PB-4, 0030/FR-002, and 0002/FR-008 shrink to the board agents.
