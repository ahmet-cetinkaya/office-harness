# Requirements checklist: 0104-task-panel

Checked on 2026-12-23 by the spec writer against `SPEC.md` (status: draft, shape: full).

Content quality:

- [x] No implementation detail: no language, framework, storage, or file names.
- [x] Focused on what the person sees and why, readable without knowledge of the code.
- [x] Sections that do not apply are removed. Key entities is left out because no kept data changes.

Requirement completeness:

- [x] Every requirement uses an EARS form with `SHALL` and has an observable result.
- [ ] Every requirement holds one observable behavior. See Notes.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and scenarios.
- [x] Every success criterion names a count or a time and a pass value.
- [x] The user experience lists the flow, the states, and accessibility; every state names the entry that covers it.
- [ ] The user experience links a fixed version of the design. See Notes.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs (empty sections are in US2, scenario 5).
- [x] At least two `PRESERVED` statements name behavior that must keep working (9).
- [x] Each entry of another change that this change alters has a MODIFIED entry with its full text, taken from its living file on 2026-12-23.
- [x] Defaults are listed under Assumptions; no silent guess is left in a requirement.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] No vague words and no placeholders without an observable.
- [x] Terms are the same in stories, requirements, and criteria. "Description" is defined as the body of 0090.
- [x] Size: 13 added requirements are more than ten; Out of scope records the declined split.
- [x] No name of another product, and no name of an office or an agent.
- [ ] An independent read agrees with the marks above. Not done.

## Notes

- One behavior per requirement: FR-001 ("SHALL show the card page as a side panel ... SHALL NOT show the agent region"), FR-005, FR-009, and FR-010 each hold a small group of behaviors that belong to one moment. The MODIFIED entries keep the long form of their living text so that their ids stay.
- Design link: "the owner approved the side panel of the mockup for this change". The mockup is outside the repository, so the spec describes the look in words and links nothing.

## Hostile-reader pass

Gaps found and closed in the text:

- Opening an agent while the panel holds its place: FR-003, A4.
- A lost connection replaces the whole window and would drop typed text: FR-011, SC-008.
- An agent whose terminal is hidden by the panel would count as seen and send no notification: the term of 0031, PB-8, SC-014.
- "Save mine over it" could undo other fields that the agent changed: FR-009 replaces only the description.
- An automatic save could run again while the person decides on a conflict: FR-009 stops it.
- A change of a property by the person could turn their own description into a conflict: FR-009, last sentence.
- A card dropped on the description could add text to it: FR-013, SC-013.
- A delete that is cancelled or refused could lose the page and its text: 0029/FR-004.
- "Save and close" could be offered where it cannot work: FR-010 limits it.
- A new comment could push a comment away while the person reads it: 0090/FR-007, A10.
- A cut activity line breaks the rule of no clipped text: 0033/FR-005, 0090/FR-009.
- A chip has no room for the author and the time that 0090/FR-010 asks for: 0090/FR-010, A11.
