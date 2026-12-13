# Requirements checklist: 0063-waiting-directives-restart

Spec: `specs/changes/0063-waiting-directives-restart/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass. 0 `[NEEDS CLARIFICATION]` markers: the owner was not available, so every open decision took the recommended default and is recorded in Clarifications as decided on the owner's behalf. A search checked every qualified id that SPEC.md cites against the living specs under `specs/`, the archived change specs, the branch `spec/0058-waiting-directives`, and, for 0052, the branch `spec/0052-task-sessions`: 0 are missing.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed when the change involves data.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the spec contract's Size rule, or Out of scope records the declined split.

## Notes

- **Origin:** this change is the third story of 0058 (keeping entries across a restart), split out after the 0058 gate asked for MODIFIED 0025/FR-011, which made 0058 exceed 10 entries. FR-001 to FR-004 here are the earlier 0058/FR-006 to 0058/FR-009. 0055 and 0059 cite the new numbers.
- **Size rule:** 4 ADDED and 2 MODIFIED (0012/FR-005, 0025/FR-011) entries, 6 in all; 0 REMOVED, 4 PRESERVED, 6 success criteria; one capability (`agent-hierarchy`).
- **MODIFIED 0012/FR-005:** the text keeps every condition of the living text, including "its target stopped running", and so still withdraws for a target that is `stopped`, `exited`, `failed`, `asleep`, or deleted. It drops only "or the background server stops normally", keeps the entries of a target that shows `interrupted` because the server ended (FR-002), leaves a target that goes to sleep to 0018/FR-005, and counts the 10 minutes as FR-002 says. It is in `supersedes`.
- **MODIFIED 0025/FR-011:** it builds on the 0058 text (no notification for a withdrawal by the person), drops the exception for a stop of the background server, which no longer withdraws, and sends no notification per schedule for a run whose entry was lost at a start, because FR-003 sends one notification for the start that names those schedules. It is in `supersedes`.
- **Earlier text that this change reverses:** 0012 A4, one line of 0012 Out of scope, the 0012 Key entity "Waiting directive" (lives only while the server runs), two 0025 edge cases and one 0034 edge case, and the shipped marking of every `waiting` run as `failed` at a start. Context names them; A6 names the reversal.
- **Open list for later kinds:** FR-001 keeps each attribute that a later change adds to its entry kind (for example the session and the quoted report of an answer of 0055).
- **Typing at most once:** FR-004 keeps each entry that still waited when the server ended, so a typed or withdrawn entry never comes back; a normal stop lets begun typing end, bounded by the 2 seconds of 0012/FR-003; a crash cuts it off (FR-001).
- **Privacy:** FR-001 makes the kept entries readable only by the owner (as 0001/FR-009), keeps the text after the secret replacement of 0026/FR-012, and removes kept text when an entry leaves the queue.
- **24 hours:** FR-002, A2, and the edge row all count from the first server start since the target last ran, also across later restarts.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2190 to U+21FF), 0 zero-width characters, checked by a character search over both files. No names of team members or agents, no ticket keys, no product names.
- **At ship (2026-12-13):** all 16 items stay ticked; the implementation changes none of them. The spec text stays as approved, and the departures are in its Deviations section: the capability is `directive-delivery`, change 0060 is dropped (so the merge-order note of Context and the 0060 clauses of the notes above do not apply), the start rule for the tree, the task directive at the head after a new-session start, SC-009 measured after the next 30-second tick, the rebase onto `main`, and the smaller departures of the build. The Corrections section holds the one correction (the definition of "office record", which is 0007).

## Hostile-reader pass

Carried from the 0058 reviews (the restart part), with the 0058 gate findings fixed here:

- **Lost runs gave one schedule notification each, and the stop exception of 0025/FR-011 was dead text (medium).** MODIFIED 0025/FR-011 drops the stop exception and folds the lost runs into the one notification of FR-003; SC-003 counts 1 notification and 0 schedule notifications.
- **The modified 0012/FR-005 dropped the asleep target.** It keeps "its target stopped running" and names only the `interrupted` exception and the sleep rule of 0018/FR-005.
- **The durability rule kept entries that were already typed or withdrawn, and used the word "hold".** FR-004 keeps each entry that still waited when the server ended, and never one that the person withdrew.
- **The reversal of the 0025 and 0034 edge cases and of the shipped start behavior was not named.** Context and A6 name it.
- **The kept fields had no identity.** FR-001 keeps the entry id and the version of 0058.
- **The restart criterion could not run** because a resume in a new session leaves the startup prompt unsubmitted. SC-001 continues each target in its last session; an edge row covers a new session.
- **A normal stop cut off typing that had begun.** FR-004 lets it end first, bounded by 2 seconds; SC-006 and US1 scenario 9 cover it.
- **The hold edge row named the resume hold of 0013/FR-005**, which is set only after a resume. It now names a hold that the person set before the end of the server.
- **The edge table had no Empty row.** Added.
- **Check period of a resume in bulk (medium).** A refused continue ends within the check period, and 0013/FR-004 starts a new session; FR-002 and MODIFIED 0012/FR-005 keep the entries through that time and type nothing until the new session runs. US1 scenario 11, SC-008, and an edge row cover it.
- **Scope of the interrupted exception (low).** The exception narrows only "its target stopped running" and pauses the 10-minute count; a hold or a moved sender still withdraws (US1 scenario 12, edge row).
- **The 10-minute pause had no criterion (low).** SC-007 covers it with a tolerance for the approximate stop time of a crash.
- **A normal stop during a task directive (low).** FR-004 starts no new step and lets the current one end; SC-006 and an edge row cover it.
- **Record list per kind, rate limit, and kept runs (low).** FR-002 uses the list of 0058/FR-003 and the kinds that the descendant check covers; SC-001 spreads the entries to stay within 0007/FR-007; Context splits the reversal of the 0034 row from the run that stays `failed`.
- **Nits:** archive edge row, "typing had not begun" in FR-004, one pause end (runs again), both skip reasons of 0034/FR-003, the Concurrent and Invalid rows, and SC-009 for owner-only reads (A5).
- **Archive while kept (low, plan time).** The archive edge row now says that the archive ends the exception of FR-002 and withdraws the entries with "archived" (0044/FR-002).
- **Merge order with 0060 (low, plan time).** Context states that whichever of 0060 and 0063 merges second carries the clauses of the other into 0012/FR-005 and 0012/FR-003.
