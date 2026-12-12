# Requirements checklist: 0059-wake-on-directive

Spec: `specs/changes/0059-wake-on-directive/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass (after a review round by the spec writer, an independent advisor read, and one gate round). 0 `[NEEDS CLARIFICATION]` markers: every open decision took the recommended default on the owner's behalf (Clarifications, 12 lines). A search checked every qualified id that SPEC.md cites against the living specs, the archived change specs, and the branches `spec/0052-task-sessions`, `spec/0058-waiting-directives`, `spec/0063-waiting-directives-restart`, and `spec/0055-answer-from-needs-you`: 0 are missing.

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

- **Markers:** none. The owner was not asked. Each decision is a Clarifications line that ends "(decided on the owner's behalf; the owner may overturn it)".
- **Size rule:** 4 ADDED (FR-001 to FR-004) and 6 MODIFIED entries (0018/FR-004, 0018/FR-005, 0018/FR-008, 0015/FR-005, 0012/PB-1, 0025/FR-010), 10 in all, at the limit of 10. 2 REMOVED (0018/SC-009, 0025/PB-6), 10 PRESERVED, 10 success criteria; one capability (`idle-sleep`). Wake all (the earlier FR-005, US3, and SC-006) is split out and recorded in Out of scope as a follow-up for a later change; it is not written.
- **MODIFIED and REMOVED entries:** 0015/FR-005 and 0012/PB-1 refused every receiver that is not running, an asleep one included; both now except an asleep or going-to-sleep receiver, and keep every other word. 0018/FR-005 accepts instead of refusing, and refuses a receiver whose CLI cannot continue. 0018/FR-008 adds the wake result `not continued`, for a wake on directive only, and keeps every other result. 0025/FR-010 joins a running wake instead of making a second one, and records `failed` with the wake's reason when that wake is not continued. 0018/SC-009 and 0025/PB-6 are REMOVED with a reason each. All eight ids are in `supersedes`. Every MODIFIED entry keeps its story tags (0012/PB-1 has none) and ends with its earlier modifiers and 0059.
- **No fallback for a wake on directive:** 0018/PB-1 keeps its text ("the fallback of FR-007 follows only the person's wake"), and this change keeps it true: a wake on directive starts no new session (FR-001, FR-004), so it needs no MODIFIED 0018/PB-1, sets no hold of 0013/FR-005, and never leaves an unsubmitted startup prompt that keeps the agent awake.
- **Entries that this change does not modify:** 0012/FR-005 keeps its text as 0063 modifies it: the 10 minutes count from the accept (FR-003), and a failed wake on directive withdraws its entries once under FR-004 before "its target stopped running" could. 0018/FR-002 is not modified; where the spec cites its condition (d), it uses the text as 0055 modifies it. 0058/PB-6 no longer restates the old refusal of 0018/FR-005, so it does not contradict MODIFIED 0018/FR-005. The wait reason of FR-003 takes the place of the reasons of 0058/FR-002 for the head entry only until the wake result is final; 0058/FR-002 says that later changes may add reasons.
- **Patterns, not placeholders:** `<sender name>` in FR-001 and Key entities is the format of the recorded reason, with an observable entry in the action record.
- **One requirement, several clauses:** FR-001 and FR-004 each hold one behavior with its cases (the wake and its joins; the checks before the start and the withdrawals after a failed wake). They are kept whole so that each case and its record stay in one place.
- **Dependency on 0052:** US1 scenario 6 needs 0052/FR-002 to reuse only a run that started a new session. The person's wake has the same gap, so the fix belongs to 0052 before it ships. A6 names the amendment text of 0052/FR-002 as a dependency of this change and says the rows apply once 0052 has shipped with FR-002 amended. The amendment is not filed in 0052 yet: it must be filed in the SPEC and PLAN of 0052 (which now carries a related FR-002 deviation: only a run that started a new session holds a task) before 0052 ships, and that filing is outside this change.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2192 and other arrow characters), 0 zero-width characters, checked by a character search in both files. No names of people or agents of the team, no ticket keys, and no names of other products appear.

## Hostile-reader pass

The gate round below replaced some fixes of rounds 1 and 2: the fallback and the hold of 0013 after a wake on directive, the 10 minutes counted from the wake result, the count pause for an asleep receiver after a server end, Wake all, and A9 and A10. The rounds are kept as history.

Round 1 (spec writer). Findings fixed in place:

- **A second wake for a later entry.** FR-001 said "one wake", but not for a wake that the person or a schedule had already begun. FR-001 now starts no second wake while any wake of the receiver runs or waits, and the later entry waits for that result. Edge cases cover the person's Wake and a due schedule run during a wake on directive.
- **A failed wake withdrew an entry twice.** A wake that ends `on hold` also meets the hold condition of 0012/FR-005, and a failed sign-in check makes the receiver `failed`. FR-004 now records each entry once, with the wake's reason, and forbids a second withdrawal.
- **A hold set during the wake.** The hold is checked at sending, so a hold set after it could still let an agent's directive start a CLI. FR-004 now checks the receiver's hold right before the start; a hold on the sender withdraws only that sender's entries (Edge cases).
- **The 10-minute limit could withdraw an entry during a slow wake.** FR-003 now counts it from the wake result `continued` or `new session`; SC-008 tests it.
- **A sleep that fails left entries waiting for a wake that never comes.** FR-002 now delivers them under 0012 when the receiver does not become asleep.
- **Idle sleep off with agents still asleep.** It was unclear whether a directive wakes them. A3 and a Clarifications line now say yes; PB-6 keeps the rule that the office puts nothing to sleep while idle sleep is off.
- **A server stop between acceptance and the wake.** An automatic wake at the next start would break 0018/PB-1. PB-1 and Edge cases now say that the office starts nothing at a server start, and the kept entries wait under 0063/FR-002.
- **Wake all could start agents that went to sleep after the confirm, or wake ones already awake.** FR-005 now wakes only agents still asleep at the confirm and skips the others with the reason; an agent that goes to sleep later is not part of that use.

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: a fallback new session shows the startup prompt unsubmitted (0019/PB-3)**, which is pending office text (0012/FR-002, 0012/SC-007), so its entries cannot arrive without the person. US1 scenario 5 now covers only a wake that continues the session; a new edge case and A2 say that the entries wait with "pending office text waits" until the person submits or clears the prompt, and that the 10-minute limit applies.
- **0015/FR-005 and 0012/PB-1 still refused an asleep receiver as not running.** Both are now MODIFIED entries, and the Context sentence that said they keep their text is gone.
- **Size.** 0018/SC-009 and 0025/PB-6 are REMOVED with a reason each and stay in `supersedes`. The record of the old FR-006 moved into FR-001; ADDED is FR-001 to FR-005. The split of Wake all is recorded as declined in Out of scope and in Clarifications.
- **Entries could go into a session that the CLI then refuses.** FR-003 now types no entry during the wake, the check period of 20 seconds included, and gives the head entry the wait reason "the agent is being woken: " with the wake result. SC-009 tests that 0 characters reach a refused session.
- **A going-to-sleep receiver that does not become asleep.** FR-002 now drops the wake for any reason (the last check of 0018/FR-002 or 0018/FR-009), and the entries wait under the delivery conditions.
- **Starts with no entry left, and holds checked only once.** FR-004 now checks before every start of a wake on directive, the fallback included, that an entry still waits and that no hold covers the receiver, and withdraws the entries of held senders; otherwise nothing starts and the receiver stays `asleep` (A10). The edge cases on withdraws and holds now say before or after the start of the CLI.
- **The hold of 0013/FR-005 covers the receiver's descendants (0007/FR-004).** A new US2 scenario, an edge case, A9, a Clarifications line, and SC-010 state that a failed wake of a lead puts its team under hold, with exactly 1 notification.
- **Other wakes during a wake on directive.** FR-001 now says that a schedule run, the person's Wake, or an answer (0055) starts no wake and joins the waiting entries, and that the person's Wake shows that wake's result. 0025/FR-010 would have woken the target a second time, so it is a MODIFIED entry that joins the running wake and records the run result under 0025/FR-009; the schedule edge case now gives the run results.
- **US1 scenario 6 assumed the continued task session takes the new task.** A continued run is not a run with no input under 0052/FR-002, so the task for T-3 opens a new task session that holds none of the conversation of T-2. A8 says that the task-directive rows apply once 0052 has shipped.
- **SC-003 and SC-007 broke the rate limits** (3 directives per target per 60 seconds, one waiting report per sender). SC-003 now uses 3 directives and 2 reports; SC-007 uses 1 directive per round in 10 rounds. SC-001 and SC-002 now send one entry to each receiver.
- **Kept entries across a server end.** FR-003 now counts no time toward the 10-minute limit for a receiver that was asleep or being woken until a later wake succeeds, and applies the 24 hours of 0063/FR-002. An edge case says which actions make that wake.
- **A failed wake gave no notification.** FR-004 now notifies the person once per receiver until a wake of it succeeds, as 0025/FR-011 does, with no second notification when 0013/FR-005 or 0019/FR-005 already notified.
- **SC-008 did not test the upper bound.** It now also requires that 5 of 5 entries that cannot be typed are withdrawn between 10 and 11 minutes after the wake result.
- **Wake all details.** FR-005 now places the action beside "Resume interrupted" or in its place, keeps the confirm list current and wakes the agents it lists at the confirm, wakes agents with no role after the CEO in name order, announces one summary, and handles a failed request (US3 scenarios 4 and 6). The User experience states focus after Confirm, Cancel, and close.
- **Smaller text fixes.** A5 includes the check period; FR-001 cites the rate limits by id (0007/FR-007, 0015/FR-006); FR-004 records withdrawals as the rules of each entry kind do (0012/FR-005, 0015/FR-009, 0058/FR-003).
- **Final 0058 and 0055 texts.** Context now says that a wake is not a start under the 0058 term "runs again", that the wait reasons are open to later changes, and that 0055 modifies 0018/FR-002 (d); PB-1 cites 0063/PB-2 (a kept entry starts and wakes no agent).

Gate round (independent review). Findings fixed in place:

- **Missing MODIFIED entries (medium).** A wake on directive now has no fallback, so 0018/PB-1 holds as it is. The 10 minutes count from the accept, so 0012/FR-005 does not change. 0058/PB-6 no longer restates the old refusal. MODIFIED 0018/FR-008 adds the result `not continued`. Wake all is split out to stay within 10 entries.
- **The sign-in failure path and the status after a failed continue (medium, two findings).** With no fallback, a refused or ended continue gives `not continued`, the receiver keeps the status that its ended CLI set, and the entries are withdrawn once (FR-004, US2 scenarios 1 and 2, SC-004, SC-009). Nothing claims a return to `asleep` after the CLI started.
- **A joined person's wake lost the person's rights (medium).** The person's Wake or an answer that finds a wake on directive makes it the person's wake: no pre-start hold checks, and the fallback of 0013/FR-004 applies (FR-001, PB-7, US2 scenario 6, SC-006).
- **US1 scenario 6 and 0052/FR-002 (medium).** The gap is in 0052 and also hits the person's wake; A6 records it as a follow-up for 0052. The edge row no longer calls the startup prompt of a task directive pending office text.
- **SC-003 could not pass (medium).** It now uses 3 directives from the parent and 1 report from each of 2 members.
- **The 10 minutes for entries that wait without a final result, and entries that run out after a new session.** The 10 minutes count from the accept for every entry (FR-003), and a wake on directive starts no new session (A2).
- **"A hold covers" in FR-004** now names the office hold (0007/FR-002) and the agent hold (0007/FR-004).
- **Temps.** Edge rows and SC-010: an asleep temp that reaches its idle limit ends under 0020/FR-004; a temp whose wake is not continued ends under 0020/FR-005, with no hold.
- **SC fixtures.** SC-004 uses a different receiver for each failed wake, so the once-until-success rule gives 1 notification each. The test clock of the old SC-008 is gone with the moved 10 minutes; SC-008 now counts refusals of receivers that cannot continue.
- **Text rules cite.** FR-001 cites the 0002 Terms for the text rules and 0002/FR-009 for the refusal.
- **Wait reason precedence.** FR-003 says that its reason takes the place of the reasons of 0058/FR-002 until the wake result is final.
- **The gap source said that a failed wake returns the directive as refused.** The spec withdraws and records instead; Clarifications records it as decided on the owner's behalf.
- **Checklist claims.** The size note now counts 10 entries with the split; the id search covers 0063; FR-001 and FR-004 are named as one behavior with several cases.
- **0025/FR-010 gave a joined run `withdrawn` but its own failed wake `failed`.** Both are now `failed` with the wake's reason; SC-004 uses directives only, so schedule notifications do not change its count.
- **One notification per failed wake (medium, re-gate).** A failed wake leaves the receiver `exited` or `failed`, and 0003/FR-006 already notifies for that. FR-004 now adds no notification of its own; the exit or failure notification of 0003/FR-006, or that of 0019/FR-005, is the one. This replaces the once-until-success rule named in the older notes above.
- **Re-gate lows.** FR-001 and the person-joins edge row name only the pre-start checks and the not-continued clause of FR-004 as switched off; A6 names the 0052/FR-002 amendment text as a dependency of this change.
- **Round 3 (gate at 8b359da), fixed.** L1: FR-004 now shows `not continued` with the reason for a wake cancelled before the start, leaves the receiver `asleep`, and adds no notification; the Flow limits the notification text to a wake after a start or a sign-in refusal, and a state row, US2 scenario 5, and two edge rows cover the cancelled wake. L2: FR-004 clause 3 and the on-hold edge row say "SHALL add no notification of its own" and "FR-004 adds no notification". N1: the sign-in edge row names the 0003/FR-006 failure notification. N2: FR-004 and US2 scenario 1 say "ended or not-started CLI, or 0019/FR-002". N3: this checklist and A6 no longer call the 0052 fix a follow-up; the filing in 0052 is still open. N4: the server-end edge row adds the answer (0055/FR-003) as a wake source. N5: Flow, States row, and US2 scenario 1 say the exit or failure notification of 0003/FR-006, with FR-004 adding none.
