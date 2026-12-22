# Requirements checklist: 0090-task-page

Evaluated 2026-12-20 by the spec writer, revised the same day after an independent gate read (verdict CHANGES, 5 HIGH, 10 MEDIUM). Every HIGH and MEDIUM finding is addressed in this revision, and the five owner questions are decided by the gate on the owner's behalf (Clarifications). The spec stays draft until a gate read of this revision.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology, file, or design choice; the library choice is in research.md only.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion is measurable by an observer: each names a count and a pass value.
- [x] The user experience lists the flow, the states, accessibility, and both themes; every state is covered by a scenario or a requirement.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] At least two PRESERVED statements name behavior that must keep working (7).
- [ ] At most ten requirements in this change: 16 ADDED. A split into 0090 to 0093 is proposed under Out of scope; the spec is kept as one at the owner's request, with stories that ship in phases.
- [x] Defaults are recorded under Assumptions and Clarifications; no open [NEEDS CLARIFICATION] marker. The five owner questions are decided under Clarifications, Decisions 2026-12-20.
- [x] Every entry of another change that this change alters has a MODIFIED entry (0027/FR-003, 0027/FR-005, 0027/PB-4, 0029/FR-004, 0030/FR-001, 0030/FR-002, 0002/FR-008, 0007/FR-007, 0028/PB-3, 0029/PB-3, 0030/PB-3, 0026/FR-012, the 0061 table of carried data, 0061/FR-008, 0027/A5, 0027/A11, three edge cases of 0027, four out-of-scope lines of 0027, two of 0029, and two of 0030), with the text taken from its living file on 2026-12-20. The order with the pending 0074 on 0002/FR-008 and 0007/FR-007 is declared in Context.
- [x] A mention sends nothing to an agent, so 0027/PB-1, 0011/FR-002, and 0012 stay unmodified.
- [x] The living spec of the task board has 487 lines (past 400); this change starts the living spec `task-page` for its own entries.
- [x] The scan for office-internal names, card keys, dashes, and arrows finds nothing.
- [ ] An independent read of this revision agrees with the marks above (the first read, of d0f1a91, returned CHANGES).

## Notes

- Security topics covered: rendering of untrusted markdown in the page, the editor, and paste, and the scheme check in the desktop core (FR-005, SC-005); visible form of agent text and the author line (FR-005, FR-007); attachment storage and names (FR-011); agent file paths and the copy folder (FR-012, SC-010); agent access beyond board agents (FR-008, decision Q1); secret values in board text (0026/FR-012 modified, A12); and the rate limit, copies included (0007/FR-007 modified).
- Decision Q1 changes the trust rule of 0030 for members; if the owner overturns it, FR-008 and FR-012 drop the card assignee agent and the MODIFIED entries 0027/PB-4, 0028/PB-3, 0029/PB-3, 0030/PB-3, 0030/FR-002, 0002/FR-008, and the 0030 out-of-scope line shrink to the board agents.
