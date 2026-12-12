# Requirements checklist: 0060-context-compaction-rule

Spec: `specs/changes/0060-context-compaction-rule/SPEC.md` · Status: approved · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass after the two review rounds below; the compaction commands of the CLIs and the meaning of the context share need a hands-on run in the plan. 0 `[NEEDS CLARIFICATION]` markers: the owner was not asked, and every open question was decided on the owner's behalf (Clarifications).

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
- [x] The spec meets the spec contract's Size rule: 6 ADDED and 4 MODIFIED, 10 in all.

## Notes

- **Depends on 0054 and 0056:** the share level uses the context share of 0054 and its source rule (0054/FR-001, 0054/FR-002); without it, only the daily time is offered. A daily-time run is skipped, and a share-level run delayed, while the agent is paused (0056).
- **Compaction commands in Context:** only the `claude` command was read in its documentation for this spec, and not checked on an installed version. The commands of `codex`, `gemini`, `opencode`, and `pi` were not checked; the plan checks each, and a CLI without a confirmed command gets no rule.
- **Shared terms:** "context share" is as in 0054; "exact session" and the compaction reports are as in 0024; the queue and the delivery conditions are as in 0012.
- **Needs you item kinds:** this change adds no item kind and no attention event. A run is office text, so the 0022 wait end applies as for a directive.
- **Size rule:** 6 ADDED and 4 MODIFIED (0024/FR-020, 0012/FR-003, 0012/FR-005, 0011/FR-002), 10 in all; 6 PRESERVED; one new capability (`context-compaction`). Compact now joined FR-004 to stay at 10.
- **Counts:** 6 FR in ADDED, 4 MODIFIED, 6 PRESERVED, 12 SC (SC-012 joined in round 2).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search).

## Review round 1 (independent gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it):

- **M1, two changes to 0012 without MODIFIED:** MODIFIED 0012/FR-003 and 0012/FR-005 keep every condition, widen the scheduled exceptions to a compaction run of the office, and add the hold rule of a rule run; both are in supersedes.
- **M2, a waiting run blocks sleep:** the clause that a waiting run does not keep the agent awake is gone; Context and an edge case say that it keeps the agent awake under 0018/FR-002 until it is typed or withdrawn after 10 minutes.
- **M3, the task text became the compaction command:** MODIFIED 0011/FR-002 leaves out compaction runs; PB-6 covers the task line and the text that 0052 keeps; US4 scenario 5 and SC-011 test it.
- **M4, double compaction:** FR-004 checks again just before typing and skips the run as "already compacted" when a compaction ended after the run was asked for or, for a share-level run, the latest reading is below the level; US1 scenario 9 and SC-009 test it.
- **M5, FR-002 could disarm the share level for good:** a share-level trigger makes the level due, and the run is asked for at the next wait for input with no hold or pause; `withdrawn`, `skipped`, and `unsubmitted` keep it due; a hold or a pause delays a share-level run instead of skipping it; US1 scenarios 7 and 8, SC-008, and SC-010 test it.
- **M6, Pi and sessions without compaction reports:** FR-005 and MODIFIED 0024/FR-020 use "a session that sends compaction reports" in place of "exact"; Context says that `pi` runs end `sent` where its command is confirmed, and that a CLI kind without a known command, custom commands included, gets no rule.
- **L7:** Context says that no command was checked on an installed version; US1 scenario 5 offers `codex` a daily time only where the plan confirms its command.
- **L8:** SC-006 says that the one entry of a withdrawn or unsubmitted run is the entry of 0012/FR-005 or 0012/FR-003 as modified.
- **L9:** a session end withdraws a waiting run by FR-004, with its own edge case; a hold or a pause that starts after a run was asked for withdraws it, one answer only.
- **L10:** the pause of 0056 refuses tool calls only, and its token cap criterion moved out with the cap; Context says that a Compact now reaches a paused agent.
- **L11:** FR-001 lets only the person set a rule, refuses and records agent-made requests (0002/FR-009), and Context says that the rule is not part of the definition that agents edit (0037).
- **L12:** FR-001 offers the share level only where the agent's sessions have a source of the context share and the latest session showed no reason of 0054/FR-002.
- **L13:** FR-003 skips a daily-time run when the agent has not shown `working` since its last compaction; US2 scenario 4 tests it.
- **L14:** SC-003 says "waits for input within 10 minutes of the daily time".
- **L15:** this checklist states what passed and the real count, 10 entries, after Compact now joined FR-004.

## Review round 2 (re-gate, 2026-12-13)

Each finding and how this version closes it (decided on the owner's behalf; the owner may overturn it):

- **M1, the due state had no exit outside a run:** FR-002 arms the share level again on a reading below the level while it is due, lets the first later reading decide after a compaction ended report or a run skipped as "already compacted", and keeps it due only after withdrawn, unsubmitted, or skipped for another reason; FR-004 measures a share-level run from the moment the share level became due; US1 scenarios 9 and 10 and SC-009 test it.
- **M2, a new run right after a run that did not settle the level:** FR-002 asks for a run only when none waits or runs, and after a run ended while the level stays due, only at the next prompted change to waiting for input, a new task session, or the end of a hold or a pause that delayed it; US1 scenario 11, SC-012, and the unsubmitted edge case test it.
- **L3, merge order with 0063:** a Context bullet says that whichever change merges second carries the clauses of the other, and that a compaction run is not a kept entry of 0063.
- **L4, 0053 reversed without saying so:** Context says that only a run that the office sent shows `compacting` for `pi`.
- **L5, a new task session of 0052 is not a session end:** FR-004 withdraws a waiting run when one opens, FR-002 arms the level at each, and the edge case says so.
- **NIT, the pause text:** Context says that a pause comes with an agent hold and refuses tool calls.
- **NIT, 0011/FR-002:** MODIFIED text carries "when the office submits it".
- **NIT, SC-006:** names the queue-full skip of 0012/FR-004 as the one entry of that run.
- **NIT, FR-003:** "or, with none, since the current session started".

## Review round 2 re-gate at 1dce715 (LOW-1 to LOW-5)

- **LOW-1:** FR-002 no longer lists "each new task session" as a moment to ask for a run; it only arms the level there.
- **LOW-2:** FR-002 asks only at a moment with no hold or pause, in both the first ask and the ask after a run, so a hold causes no withdrawn record per prompted change (SC-008).
- **LOW-3:** FR-002 makes the share level wait at a compaction ended report or a run ended `done`, `sent`, `failed`, or skipped as "already compacted", and arms it again at a reading below the level; Terms define `waits`; "or a Compact now" is dropped.
- **LOW-4:** FR-005 ends a run that waits or runs when the background server ends as `withdrawn` or `failed` with "background server ended", never kept (0063); the Context merge-order bullet says the same.
- **LOW-5:** FR-002 arms the level at each new or reopened task session, FR-004 withdraws a waiting run when one opens or is reopened, and the session edge case says so.

## Review round 3 at 6c57e38 (PASS, nits fixed at approval)

- **NIT, Terms `waits`:** says "a compaction or a compaction run ended", as FR-002 also counts a `failed` run.
- **NIT, Details text:** "rule waits: last compaction <run result>, armed again at a reading below <level>%" no longer states a context share before the next reading is known (FR-002, US1 s3, Visible states).
- **NIT, server stop reason:** FR-005 says that "background server ended" takes the place of "session ended" of FR-004 for a server stop.
- **NIT, pause:** Context says that the pause of 0056 also ends the turn.
- **NIT, 0053 sections:** Context names User experience, edge cases, A5, and Out of scope of 0053.
- **NIT, withdrawn clause:** FR-002 starts it with "WHILE it is due,".
- **NIT, prompted change:** US1 s8, s11, SC-012, and the unsubmitted edge row say "prompted change", as FR-002 does.
- **Clarification text:** the answer on a compaction that does not lower the context no longer says "or a Compact now", as round 2 dropped it from FR-002.
