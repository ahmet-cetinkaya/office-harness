# Requirements checklist: 0060-context-compaction-rule

Spec: `specs/changes/0060-context-compaction-rule/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after one self-review round and one independent advisor round). 0 `[NEEDS CLARIFICATION]` markers: the owner was not asked, and every open question was decided on the owner's behalf (Clarifications).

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

- **Depends on 0054 and 0056:** the share level uses the context share of 0054; without it, only the daily time is offered. A rule run is skipped while the agent is paused (0056). Both ship first.
- **Compaction commands in Context:** only the `claude` command was read in its documentation for this spec. The commands of `codex`, `gemini`, and `opencode` were not checked; the plan checks each on the installed version, and FR-001 offers no rule to a CLI without a known command.
- **Shared terms:** "context share" is as in 0054; "exact session", "estimated session", and the compaction reports are as in 0024; the queue and the delivery conditions are as in 0012.
- **Needs you item kinds:** this change adds no item kind and no attention event. A run is office text, so the 0022 wait end applies as for a directive: the agent's item ends, and its next wait adds an item and a notification (PB-5, A6). 0054 adds the plan item; 0056 adds breaker step events.
- **Size rule:** 7 ADDED and 1 MODIFIED (0024/FR-020), 8 in all; 5 PRESERVED; one new capability (`context-compaction`).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search).

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **A compaction that does not lower the context could repeat without end.** FR-002 keeps the share level disarmed after such a run until a reading below the level or a Compact now; SC-002 counts it over 2 hours.
- **A daily time could wake an asleep agent or catch up after a restart.** FR-003 skips it with the reason and never starts, wakes, or catches up.
- **Two triggers in the same minute could send two commands.** FR-004 asks for no second run while one waits or runs.
- **An estimated session gives no end report.** The run result `sent` says only that the command was submitted and the session waits again (Terms, FR-006, A5).
- **Holds and a compaction run.** First written as not refused by a hold; round 2 changed it (below).
- **Actor of a run.** FR-004 and FR-007 name the office for a rule run and the person for a Compact now.

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: a run of a session that was not exact could never end.** FR-006 ends it `sent` at the first change from `working` to `waiting for input` after the submit, `done` at a compaction ended report for a session exact at the submit, and `failed` when the session ends or after 10 minutes; MODIFIED 0024/FR-020 uses the same end.
- **When the share level is armed.** FR-002 arms it at save and at each session start; after any run, the first reading decides, so failed runs cannot loop either.
- **SC-001 contradicted FR-002.** It now counts each rise while armed; SC-002 and SC-003 name the share level and the days the server runs.
- **Safety: an unsubmitted command could be followed by a directive on one line.** A run is a directive whose sender is the office for 0012 (Context), so a typed and unsubmitted command is pending office text.
- **Holds and the pause.** A rule run is skipped under a hold or a pause, as a scheduled directive is refused (0025/FR-007), because a compaction spends tokens; Compact now passes as the person's own action (FR-004, FR-005, SC-008).
- **Records and the hierarchy for an office sender.** Context says that each 0012 record is made once in the target's record, the descendant condition does not apply, the run counts in the 20 places, and the Details tab shows its place.
- **The wait end of 0022.** PB-5 and A6 state that a run ends the item and notifies at the next wait; silent runs are out of scope.
- **Offer rule.** FR-001 offers the share level only for `claude` with the hook status on and no settings option of its own.
- **Smaller fixes:** sleep withdraws a waiting run (0018/FR-005); the person's own `/compact` and a parent's `/compact` directive are named in the edge cases and PB-3; Context says that `compacting` is text, not a status, so 0024/FR-021 keeps its text.
