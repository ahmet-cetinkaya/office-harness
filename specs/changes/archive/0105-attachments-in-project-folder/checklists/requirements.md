# Requirements checklist: 0105

Checked on 2026-12-23 against `SPEC.md` (status `draft`, shape `small`).

- [x] No library, function, or code file is named. `.gitignore` is named because the person sees it.
- [x] The changed requirement was copied from the living spec by a script, and only the clauses of 0105 were added.
- [x] Every success criterion is a count.
- [x] Security: every path check of 0090 stays (PB-2), and the data folder of the office is refused for add and copy, because the server can read what the session cannot (review finding, SC-001).
- [x] Writes in the person's folder: one folder and one file, both named in 0090/FR-012, never over a file.
- [x] Concurrent, missing folder, and moved project cases have a result.
- [x] `PRESERVED`: 3. Assumptions: A1 to A5. `[NEEDS CLARIFICATION]` markers: 0.
