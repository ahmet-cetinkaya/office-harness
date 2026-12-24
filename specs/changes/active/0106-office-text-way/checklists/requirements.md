# Requirements checklist: 0106

Checked on 2026-12-23 against `SPEC.md` (status `draft`, shape `full`).

- [x] No library, function, or file of the product is named. Program names and their options are the subject of the change.
- [x] Each story says what the person sees and why, with an independent test and numbered scenarios.
- [x] Every `FR-###` has an EARS form, `SHALL`, and a user story, and every `SC-###` is a count.
- [x] States, accessibility, and edge cases (concurrent, invalid, failure, old record, old version) are listed.
- [x] `PRESERVED`: 5. Assumptions: A1 to A6. `[NEEDS CLARIFICATION]` markers: 0.
- [x] Size: 3 new and 7 changed entries, 2 of them in agent confinement; 3 entries of change 0103 moved (Deviations). The living spec is past 400 lines already, and this change adds 3 requirements: 31 today, 34 with this one. The ship step reports the size drift.
- [x] The changed entries were copied from the living spec and, and the two 0080 entries from the living confinement spec, by a script (0068/FR-004 includes the clauses of 0099, now on main); only the 0106 clauses differ.

## Hostile-reader pass

- A continued session with a setting and an older note would hold two answers. FR-001 types a note then.
- A program could ignore a setting in silence. The Details tab says what the office did, not what the agent read, and FR-003 bounds the versions.
- `opencode` shares one background service between agents. FR-002 names the case where a server of its own is not possible, and SC-003 counts it.
- The instructions file lies outside the private folder. FR-002 and SC-007 keep it to its own session where sessions are hidden.
- A secret saved during a session would have stayed in the file. FR-002 and SC-008 rewrite it first.
- A note built from changed lines could be read as a patch. FR-001 gives whole parts.
