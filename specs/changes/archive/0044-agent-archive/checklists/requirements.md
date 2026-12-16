# Requirements checklist: 0044-agent-archive

Spec: `specs/changes/archive/0044-agent-archive/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-11 · Result: 15 of 16 items pass, 1 passes with a note (one observable per requirement). No `[NEEDS CLARIFICATION]` marker. A script checked every qualified id that SPEC.md cites against the living specs on this branch and against 0040 on its open branch: 0 are missing.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. Note: FR-001, FR-002, FR-005, and FR-006 each hold several observables of one action (archive, what an archive keeps and ends, the Archived group, restore), as the 0040 requirements do. The plan traces each observable to its own test.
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

- **Size rule:** 7 ADDED (FR-001 to FR-007) and 3 MODIFIED (0001/FR-012, 0040/FR-001, 0040/FR-007) requirements, 10 in all; 0 REMOVED. The MODIFIED 0002/SC-005 does not count. 0002/FR-006 keeps its text and applies to the permanent delete, so it is not modified. Out of scope records the declined split.
- **Dependency:** 0040 is not shipped. MODIFIED 0040/FR-001 and 0040/FR-007 are written in full from the 0040 text on its open branch. The ship step of this change waits for 0040 (spec contract, Requirement IDs).
- **Cross-capability modify:** 0002/SC-005 is in `agent-hierarchy`; 0040/FR-001 and 0040/FR-007 go to `agent-panel` when 0040 ships. `supersedes:` lists all four.
- **Today's delete:** the Context section lists what a delete does today, from a read of the server and the desktop app. One fact is not confirmed: no code was found that removes the team of a deleted lead. The spec does not depend on it; the plan checks it.
- **Design link:** no design exists. The spec states that the plan adds a fixed design before it builds the visuals.
- **Text rules:** 0 characters outside ASCII in SPEC.md and this file (checked by a script).

## Hostile-reader pass

Round 1 (spec writer):

- Today's delete was mapped before writing; every effect of it has a rule for an archive: stop (FR-001), sessions, grants, worktrees, board links, files (FR-002), holds (FR-002, A-10), Needs you items, directives, reports, schedules (FR-002), action record (FR-001, FR-006), temps (FR-001, PB-2), agent calls (FR-004).
- A permanent delete keeps the delete of today, with its questions (FR-007, PB-1).

Round 2 (independent review, folded in 2026-12-11):

- **Temps:** an archive's stop ends a temp under 0020/FR-005, so temps are never archived. FR-001 ends them, PB-2 and A-4 say so, and the temp edge rows changed.
- **Restore of a lead:** a lead's last place is valid while its team is archived with it; it takes the active CEO as parent, or none (FR-006). A member restored without its lead leaves the archived team (FR-003).
- **Requests in the name of an archived agent,** a secret read included, are refused (FR-004, SC-004).
- **Schedules:** new-temp schedules whose parent is archived are switched off, and a save or switch-on with an archived target or parent is refused (FR-002).
- **Half-done archive:** the set is archived as one change only after every stop succeeded; agent-made actions on the set are refused meanwhile (FR-001, US1 scenario 5).
- **0040 text:** MODIFIED 0040/FR-001 and 0040/FR-007 are full texts. 0040/FR-008 keeps its text, with its delete key read in Context.
- **Holds:** a hold stays while archived and comes back with the restore (FR-002, FR-006, A-10). A restore under a held ancestor is an explicit exception to 0040/A-15 (PB-4).
- **Counts:** the Organization row and the list of agents on hold leave archived agents out (FR-002).
- **Stale restore question:** FR-006 now changes nothing and asks again.
- **Waiting directives and reports:** both directions are withdrawn (FR-002).
- **Smaller fixes:** SC-005 counts 9 states; SC-004 separates a refusal from a list; the US1 test counts only the new archive entry; FR-004 does not tell an agent outside 0002/FR-008 that an archived agent exists; the CEO edge row leaves agents without a role active.
