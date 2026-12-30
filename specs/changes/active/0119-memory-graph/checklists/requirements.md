# Requirements checklist: 0119

Checked on 2026-12-30 against `SPEC.md` (status `draft`, shape `full`).

Content quality:

- [x] No implementation detail: no language, framework, storage, request name, or file name of the code is chosen in the spec. The form of the reading is in `contracts/memory-graph.md`.
- [x] Focused on user value, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. The pattern holds for all; see Notes for "one behavior".
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count or a time that an observer can confirm.
- [x] User experience lists the flow, the states, and accessibility, and the table of states names what covers each. The owner picked the look on 2026-12-30.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED`: 9.
- [x] Assumptions (A1 to A12) and dependencies (0100, 0101, both shipped) are listed.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague words and no placeholders. The brackets in `[[title]]` are what a person writes.
- [x] Terminology is consistent across stories, requirements, entities, and criteria, and with 0100 and 0101. See Notes for the one text that says "note".
- [x] Size: 14 new `FR-###` (5 in part A, 9 in part B), more than ten, so Out of scope records the split that was not made.

## Notes

- Failing item, "one observable behavior": as in 0100 and 0101, one requirement holds the clauses of one topic. Example, FR-009: "SHALL offer in the Memory view one search and the filters [...]; SHALL show in the list only the entries that match [...]; WHEN the person presses a dot, SHALL open the entry". A split would give about 30 requirements for the same behavior.
- The MODIFIED entries state only the clause that changes, as 0118 does. The spec contract asks for the complete text. The ship step writes the complete texts into the living specs.
- FR-010 fixes the text "No entry with this title", as decided for this change. Every other text of the memory says "entry" ("No entry matches", "Add entry").
- The owner picked the look on 2026-12-30 and asked for a graph that moves with push and pull. FR-007, FR-009, FR-012, FR-013, SC-009, SC-010, and A4 were read again against it: FR-007 now has one choice between graph and list, FR-012 and both criteria have the forces, and FR-013 stays. The owner then found the feel of the moving mockup right and asked for its three values: FR-014 and SC-012.

## Hostile-reader pass

Two rounds; the second found only wrong counts in SC-001 and SC-004.

- A link could end inside a title that ends with a replaced secret. FR-001 ends it where each single bracket has its partner.
- "Earlier title" could win over a title that shows today, or the reverse. FR-002 puts every title of now before every earlier one.
- A link of a team could lead into the project that the team had before. FR-002 takes the project of the moment.
- A search over entries without texts could match titles alone. FR-004 and SC-008 ask for a word that stands only in the text.
- Opening the screen could take away every "new" mark of the office. FR-007 counts only a memory that the person chose.
- "Settle softly" could be met by a graph that never rests, or missed without a number. SC-009 gives a time until the rest, a largest step between two frames, and 0 frames at rest.
- The reminder could come to a temp that ended, or after a write that waits for the person. FR-005 leaves out temps and counts every memory write.
- The nearest entries could end a review that reads a memory page by page. The modified 0100/FR-003 leaves a search with a page mark as it was.
- The number in the row could count the proposals of an archived team. FR-006 leaves them out.
