# Requirements checklist: 0114-floors-by-project

Checked on 2026-12-28 by the spec writer against `SPEC.md` (status: draft, shape: full).

Content quality:

- [x] No implementation detail: no language, framework, storage, or file names.
- [x] Focused on what the person sees and why, readable without knowledge of the code.
- [x] Sections that do not apply are removed. Key entities is left out because no kept data changes (PB-6).

Requirement completeness:

- [x] Every requirement uses an EARS form with `SHALL` and has an observable result.
- [ ] Every requirement holds one observable behavior. See Notes.
- [x] Every requirement traces to a story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every success criterion names a count or a time and a pass value.
- [x] The user experience lists the flow, the states, and accessibility; every state is covered by an entry.
- [ ] The user experience links a fixed version of the design. See Notes.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and failure inputs. Unauthorized does not apply: one person uses the office on one computer.
- [x] At least two `PRESERVED` statements name behavior that must keep working (6).
- [x] Each entry of another change that this change alters has a MODIFIED entry with its full text, taken from its living file on 2026-12-28.
- [x] Defaults are listed under Assumptions; no silent guess is left in a requirement.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] No vague words and no placeholders without an observable.
- [x] Terms are the same in stories, requirements, and criteria.
- [x] Size: 7 added requirements and 3 stories.
- [x] No name of another product, and no name of an office or an agent.
- [x] An independent read (2026-12-28) found two gaps and six unclear places; all are closed in the text.

## Notes

- One behavior per requirement: FR-002, FR-004, and FR-005 each hold the few rules of one thing (the group, the caption, the board). The MODIFIED entries keep the long form of their living text so that their ids stay.
- Design link: the owner accepted a mockup that is outside the repository, so the spec describes the look in words and links nothing (A3).

## Hostile-reader pass

Gaps found and closed in the text:

- A caption that cuts a name down to its ellipsis: FR-004, the first 3 letters stay.
- "No pointer action" against a tooltip on a cut label: FR-002.
- The number of teams in the name of a group while a search hides some: FR-002, the floors that show.
- A handwriting font taken from the computer, with another look on each one: FR-005, SC-004.
- Heads that cover the board on most floors, measured in the real layout: FR-007, SC-007.
- Ink that is hard to read on the board in the dark theme: FR-005, 4.5:1.
- A name with marks that turn the direction of reading could move the numbers of the caption: Edge cases.
- A rename that reaches the caption but not a kept board: Edge cases.
- A person who loses the place in the list because a rename moves the floor: FR-006, SC-002.
