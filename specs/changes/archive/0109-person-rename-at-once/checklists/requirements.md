# Requirements checklist: 0109

Checked on 2026-12-24 against `SPEC.md` (status `draft`, shape `small`). Approved on 2026-12-25 after two rounds of review.

- [x] No library, function, or code file is named. `/rename` and the CLI names are what the person sees.
- [x] The two changed requirements were copied from the living spec by a script; only the clauses of 0109 were added or replaced.
- [x] Every success criterion is a count.
- [x] Security: only a name of the person is typed, one line of at most 80 printable characters with each stored secret replaced (0102/FR-001), under the typing rules of 0012 (PB-2). A name of an agent still never reads as words of the user (PB-1).
- [x] The failure of the command, its withdrawal, and a busy agent have a result.
- [x] `PRESERVED`: 4. Assumptions: A1. `[NEEDS CLARIFICATION]` markers: 0.
