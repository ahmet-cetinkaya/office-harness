# Requirements checklist: 0091-workspace-references

Evaluated 2026-12-20 by the spec writer, then read by an independent gate the same day. Its findings are fixed and its decisions are recorded under Clarifications, so the spec is approved.

- [x] Every requirement uses an EARS form and has an observable result.
- [x] No requirement names a technology or file; the Context section cites code only to state today's behavior.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] P1 (US1) delivers value alone: the file view beside the live terminal. US2 to US5 add to it in priority order.
- [x] Every success criterion is measurable by an observer: each names a count, a time, or a state and a pass value.
- [x] The user experience lists the flow, the states, and the accessibility expectations; every state is covered by a requirement, a scenario, or a preserved behavior.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and failure inputs; no new unauthorized state (the window already needs the office token).
- [x] Key entities are listed (reference, tray, workspace tab, queue entry of kind `references`).
- [x] The trust boundary of the text typed into a terminal is stated with its controls and residual risk.
- [x] At least two PRESERVED statements name behavior that must keep working (6).
- [x] At most ten requirements in this change (9 ADDED, 1 MODIFIED). A split is proposed and the decision to keep one spec is recorded under Out of scope.
- [x] The MODIFIED entry (0031/FR-005) was word-compared with the living spec on main; it removes the Files agent tab and adds the Files action and the tray bar, keeps the story tag and the #206 note of the living text, adds the "(modified by 0091)" tag, and changes nothing else.
- [x] Defaults are recorded under Assumptions; no open [NEEDS CLARIFICATION] marker. The five owner questions are resolved under Clarifications, each taking its recommendation.
- [x] The owner's asks are each covered: the file view in the middle region with the terminal kept (FR-001, FR-002, 0031/FR-005), a live diff (FR-003), line references from a file or a diff (FR-004, FR-005), a tray per agent (FR-006), one message through safe delivery (FR-007, FR-008), staleness and agent states (FR-007, FR-009, Edge cases), keyboard use and accessibility (FR-004, FR-006, User experience).
- [x] An independent read of this revision agrees with the marks above.

## Notes

- The new capability `workspace-references` is proposed because the living file browser spec is already past 400 lines; the ship step may instead merge into `file-browser` after a split of that spec.
- The plan updates `docs/using-the-app.md:161`, which tells the person to open the Files tab of the agent region; after this change the file view opens from the "Files" action of the header.
- A5 (the reference form per CLI) must be checked on the current version of each CLI by the plan before the form is built.
