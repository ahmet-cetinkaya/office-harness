# Requirements checklist: 0093 A question on the screen shows as asks permission

Checked on 2026-12-22 against `SPEC.md` (status `draft`, shape `full`). This spec replaces the first draft of 0093, which read the window title of `gemini`.

- [x] No library, function, or file is named. The seen facts are in the Context table, as input to the plan.
- [x] Each story says what the person sees and why, with an independent test and numbered scenarios.
- [x] Every `FR-###` has an EARS form, `SHALL`, and a user story. FR-001 and FR-002 each hold the related parts of one behavior, the start and the end of a screen ask.
- [x] Every `SC-###` is a count, a percentage, or a time that can be checked without the code.
- [x] States, accessibility, and edge cases (empty, invalid, boundary, concurrent, unauthorized, failure) are listed.
- [x] `PRESERVED`: 5. Assumptions: A1 to A5. `[NEEDS CLARIFICATION]` markers: 0.
- [x] Size: 3 new and 9 changed `FR-###`.
- [x] The changed entries were copied from the living specs by a script, and only the 0093 clauses were added.
- [x] No em dash, en dash, or zero-width character, and no people, team, or tool names other than CLI names.

## Hostile-reader pass

- The words of 0012 alone would call the person for an ended "[y/N]" command that is still on the screen. The question lines are narrower, and the recorded screens show the difference (Context, US3/S1).
- Moving the mark changes the marked line and would restart or end the ask. FR-002 ends it only when no question line is left.
- After the review: 0050/FR-002, 0024/FR-018, and 0024/FR-025 contradicted a screen ask and are changed. The marks ">" and "›" also stand before a prompt of the person, and hints of running work can name both keys; the Terms leave both out.
- A redraw can hide the dialog for a moment. FR-002 waits 1 second.
- Three recorded dialogs are missed by the check before typing today. FR-003 closes that for every session.
