# Requirements checklist: 0097

Checked on 2026-12-23 against `SPEC.md` (status `draft`, shape `full`).

- [x] No library, function, or file is named. The facts of today are in the Context table with their entries.
- [x] Each story says what the person sees and why, with an independent test and numbered scenarios.
- [x] Every `FR-###` has an EARS form, `SHALL`, and a user story, and every `SC-###` is a count or a time.
- [x] States, accessibility, and edge cases (invalid, concurrent, unauthorized, asleep, imported path) are listed.
- [x] `PRESERVED`: 4. Assumptions: A1 to A4. `[NEEDS CLARIFICATION]` markers: 0.
- [x] Size: 3 new and 3 changed `FR-###`.
- [x] The changed entries were copied from the living specs by a script, and only the 0097 clauses were added.

## Hostile-reader pass

- "Used from the next start" left open what the Files tab of a running agent shows. FR-002 names the folder of the session.
- A change by a CEO would pass the rule that protects the folder of an agent with a secret grant. FR-005 of 0074 puts it before the person.
- The list of agents can change while the dialog or the item is open. The edge cases name the result.
