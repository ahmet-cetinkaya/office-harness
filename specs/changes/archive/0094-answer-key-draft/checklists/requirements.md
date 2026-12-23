# Requirements checklist: 0094

Checked on 2026-12-23 against `SPEC.md` (status at the check: draft, shape: small).

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on the person's need: an answered question no longer holds directives and sleep.
- [x] Only the sections of a small spec are present, plus Terms (see Notes).

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is a count that a run with stand-in CLIs shows without the code.
- [x] User experience: omitted (small).
- [x] Edge cases cover the boundary (two questions within 1 second), concurrent (keys after Enter), and invalid (unrecognised question) inputs; SC-002 covers the failure case (no report). Empty and unauthorized inputs do not apply.
- [x] Key entities: omitted (small).
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-3).
- [x] Assumptions are listed (A1 to A3), with the accepted worst error in A2.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] No vague words and no placeholders.
- [x] Terminology is consistent: "question", "question keys", "run", "answer key", "over".
- [x] Size: one capability (`directive-delivery`), 2 added and 1 modified `FR-###` (and 1 modified `SC-###`), within the small-spec limit of 3.

## Notes

- **Terms section:** the small shape does not name it. It is kept because the requirements depend on four defined terms; 0089 is a small spec with one too.
- **0012/FR-002:** compared with the living text by a script. Only the clause that names 0094, its number in the closing note, and the story tag (a small spec has no stories) differ.

Hostile-reader pass, two rounds. Gaps found and closed:

- A session can turn late while its question is open, which left two possible ends for one question. Terms: a question that began with an ask ends only with a report.
- A new permission ask could be read as the same question. Terms: it is a report, so it ends one question and opens the next.
- Keys after Enter in the same question could be read as a new run. Terms and Edge cases: Enter makes the run no answer key, so they count as today.
- Two questions on the screen within 1 second could be read as two runs. Edge cases: they are one question, as in 0093.
- "Two or more characters are never sent" was too wide, because each of several questions can leave one character. A2: the limit holds per question.

Independent review, 2026-12-23. Gaps found and closed:

- Arrows and Tab can bring back or complete a whole line, so one of them could let a whole prompt go. Terms: an answer key is exactly one key, a printable character or Escape; SC-002 has the two cases.
- 0012/SC-008 was named as preserved although A2 breaks its wording. It is MODIFIED now, and PB-1 names only what stays.
