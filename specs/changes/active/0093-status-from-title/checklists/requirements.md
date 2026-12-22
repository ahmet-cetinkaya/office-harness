# Requirements checklist: 0093 Status from the window title for Gemini sessions

Checked on 2026-12-22 against `SPEC.md` (status `draft`, shape `full`). Three rounds by the writer: rounds 1 and 2 on the draft requirements, round 3 on the full text. Round 4 took in one independent read and the results of a closed-box run of the real program.

## Content quality

- [x] No implementation detail: no language, library, function, or file is named. The facts about `gemini` are in the Context table, as input to the plan.
- [x] Focused on user value: each story says what the person sees and why.
- [x] Every section of a full spec has content.

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. Partial, see Notes.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and numbered scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time that an observer can check without the code (SC-001 to SC-010).
- [x] User experience lists the flow, the states with their texts, and accessibility. Every state names its `FR-###`. No design is needed.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (false titles), and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED` statements: 6 (PB-1 to PB-6).
- [x] Assumptions A1 to A12 are listed. A1 to A3 were seen in the closed-box run; A4 (macOS and Windows) is open and says what happens if it is false.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague words and no placeholders. `<v>`, `<min>`, `<max>`, and `<n>` in the states table are values that the text shows.
- [x] Terminology is consistent: title state, known title, title session, quiet rules, silent limit.
- [x] Size: 7 new and 7 changed `FR-###` in five capabilities pass the limit of 10. Out of scope records the proposed split and why it is kept as one.

## Changed entries

- [x] The full text of 0001/FR-014, 0008/FR-002, 0012/FR-002, 0012/SC-006, 0018/FR-002, 0024/FR-019, 0024/FR-021, 0024/FR-024, 0024/SC-008, and 0055/A7 was copied from the living specs of this branch by a script, and only the 0093 clauses were added.
- [x] Every cited id was found in the living specs, except 0053/PB-1, which is only in archived specs (Context).

## Hostile-reader pass

- Round 1:
  - A false Ready title could let text in before the quiet period. 0012/FR-002 now also needs the quiet rules (PB-2, SC-004).
  - A Ready title shows before the first screen, so a start could look like a finished turn. FR-003 ignores Ready before the first turn.
  - A false Ready title under real work could lead to a sleep. FR-006 ends it after the work bound, and 0018/FR-002 (a) also needs the quiet rules.
- Round 2:
  - A question under a Working title would be hidden for 5 minutes, which is worse than today. FR-005 now also ends Working when the question check finds a question.
  - The clock sign is a second Working title and would have ended the late state at once. FR-005 now needs another title state.
  - Titles that change many times per second would flood the person with notifications. Added FR-008 and SC-010.
  - The time in which the machine sleeps would have counted as silence. The silent limit leaves it out.
- Round 3:
  - 0024/FR-015 said that a session without a report follows the old rules without change, which contradicts a title session. 0024/FR-021 now limits it.
  - The wait reason was missing for text that waits only for the quiet rules, and US2/S2 named one reason where 0058/FR-002 can give two. Both are fixed.
- Round 4 (independent read and closed-box run):
  - The reason of US1 was false: a silent tool does not look finished today, because a sign moves on the screen. The intent, US1, and US2 now name the real gap, a command that waits for typing.
  - The quiet rules had no state at the moment of a change from the title. They now run from the start of the session, and PB-2 covers every session whose title is read.
  - The quiet-rules clause of 0018/FR-002 stood in (a), which 0088/FR-007 leaves out. It is in (g) now.
  - The silent limit started at an undefined moment. It counts from when the quiet rules show `waiting for input`.
  - 0012/SC-006 and the term Estimated session contradicted a title session. Both are changed.
  - FR-008 and SC-010 of the draft (a limit on notifications) and the clause about a sleeping machine had no need and were removed (A12).

## Text rules

- [x] No em dash, en dash, arrow, or zero-width character (checked with a script).
- [x] No people, team, or tool names other than the CLI and system names, and no ticket keys.

## Notes

- Partial item: FR-001, FR-003, FR-004, and FR-006 each hold a few related conditions of one behavior, as in 0024 and 0057. For example FR-004: "SHALL show `waiting for input` with the event `asks permission` within 1 second and SHALL treat it as an open permission ask until a title comes that is not Action Required".
