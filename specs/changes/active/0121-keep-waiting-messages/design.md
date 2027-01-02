# 0121: Design

## Approach

The code comes in two parts of the same release.

**Part 1 (US1, US4)** makes the queue simpler. An entry has one limit: 24 hours of wall clock time from `accepted_wall`, which every stored row holds already. The paused count, its checkpoint every 30 seconds, and the second limit of 0063 go away. The report rule of a queue asks for the kind of the report instead of only for its sender.

**Part 2 (US2, US3)** adds one place through which every sent text ends. All paths that record an end (typed, withdrawn, withdrawn while kept, withdrawn by the person, replaced, cut off, lost) call `sent_text_ended`. It builds the state of the text. One database transaction stores that state and removes the text from the queue, so a crash never loses both. A state that the sender has to hear of is marked; a second step turns marked states into the one waiting notice of the sender. That step also runs at a start, so it finishes what a crash cut off. The notice is an entry of the queue like every other office line.

```text
end of an entry ──> [queue row goes + state row comes, notice due] ──> action record (as today)
                                             ├─> directive.status (24 h)
                                             └─> notice step: [notice stored + mark cleared] ──> typed line
```

## Affected areas

- `src/modules/hierarchy/application/src/commands/send_directive/`: the limit, the report room, the end of a sent text, the notice, the state request.
- `src/modules/hierarchy/application/src/commands/send_report/`: the answer says that a report was replaced.
- `src/modules/hierarchy/application/src/common/ports/`: the store port loses the counts; a new port keeps ended sent texts; `DirectiveTarget` loses `counts_on` and gets `is_reachable`.
- `src/modules/hierarchy/infrastructure/src/persistence/`: migrations 0006 and 0007, the kept entry body, a repository of ended sent texts.
- `src/apps/office-harnessd/src/bootstrap/`: the start step and the delivery loop.
- `src/apps/office-harnessd/src/bridges/`: target state, the labels of a new origin, replaced secret values, the office backup list.
- `src/apps/office-harnessd/src/server/agent_call.rs`: the answers and the new request.
- `src/modules/agent/domain/src/services/briefing/texts/member.md`: the default text of a member.
- `docs/agent-api.md`, `docs/operations.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- The desktop app needs no change: it knows the kind `office_notice` and the sender `office`.

## Decisions

### DD-1: What does the 24 hours count?

- **Decision:** `accepted_wall + 24 h <= wall_now`. `WAIT_LIMIT` becomes 24 hours. `counted`, `count_from`, `kept_since`, `KEPT_LIMIT`, `waited`, `runs_again`, `counts_on`, `entries_counting`, `save_counts`, `stamp_kept_since`, and the reason "the target did not run again within 24 hours" are removed. The gap between two typings stays on the steady clock.
- **Rationale:** 0012/FR-005 as modified and A1. Every row of the version before holds `accepted_wall`, so waiting entries get the right rest of time with no conversion (SC-011).
- **Alternatives considered:** keeping the counted time and a limit of 24 hours, which keeps a write every 30 seconds and two rules for one sentence; a stored end time, which repeats `accepted_wall`.

### DD-2: Where is the limit checked?

- **Decision:** in `claim_head` for a target in normal delivery, in the kept round for a target that keeps its entries, and in `refused_at_start` before it reads the tree, because that step returns early when the tree cannot be read. An entry that `take_head` took is no longer in the waiting list, so it cannot expire. A task directive between its two steps can, as today.
- **Rationale:** 0063/FR-002 orders the withdrawal first at a start. The delivery loop looks every 250 ms, so the minute of SC-002 holds. 0052/FR-002 counts the limit until the task is submitted.

### DD-3: What becomes of the columns `counted_ms` and `kept_since`?

- **Decision:** migration 0006 drops them.
- **Rationale:** nothing reads them after part 1, and they hold no data of the person. An older build refuses a newer database anyway (`DatabaseTooNew`), so the way back is a copy of the database from before the update. A separate change makes the server write that copy before each database step; it is merged first.
- **Alternatives considered:** leaving dead columns, which the next reader has to understand.

### DD-4: How does a queue decide on a report?

- **Decision:** `report_room` takes the class of the report: `Info`, `Important` (`done`, `question`, `blocked`), `TempDone` (`done` of a temp), or `EndNotice`. The checks run in this order:
  1. `Info` with a waiting `info` of the same sender that is not the claimed head: replace it.
  2. 20 entries count toward the cap: refused, "full".
  3. `TempDone` or `EndNotice`: accepted.
  4. `Important` with 3 waiting reports of its sender, without its `info` and its end notice: refused, `SenderShare`.
  5. 10 reports wait: refused, `NoRoomForReports`.
- **Rationale:** 0015/FR-010, SC-009. The more exact reason comes first, so an agent knows that its own reports are the cause. The class comes from the entry itself (`origin`, `from_temp`), so the check before the hold slot and the check under the lock agree.
- **Alternatives considered:** a count per sender in the handler, which leaves a race between two reports.

### DD-5: Does a refused report cost a slot of the rate limit?

- **Decision:** no. The room is checked before the slot is reserved, as today, and a refusal under the lock gives the slot back.
- **Rationale:** 0015/FR-010. Today only a storage failure gives the slot back, so a queue that filled between the two checks costs one.

### DD-6: Where does the beginning of a text come from?

- **Decision:** it is made when it is needed: the whole text with the secret values replaced, then in visible form, then cut to 80 characters. A report uses its own words without the heading. The first edit by the person keeps the beginning of the text before it in the new field `sent_beginning` of the entry; later edits leave it. An edited entry without that field (edited before the update) has no beginning.
- **Rationale:** FR-001, SC-010, and the last sentence of "Beginning of a text". Replacing before the cut means that a value that crosses the cut is replaced too. An entry that nobody edited needs no second copy of its text.
- **Accepted:** a beginning that is stored after its cut (`sent_beginning`, the outcomes of a notice, the state of an ended text) can hold the first part of a value that the person saves as a secret later and that crosses the 80th character. Only the agent that sent the text can read it.
- **Alternatives considered:** storing the beginning at accept, which would hold a secret value that the person saves later.

### DD-7: Where is the state of an ended text kept?

- **Decision:** in a new table `hierarchy_sent_texts` (migration 0007), one row per ended sent text, keyed by the entry id. Waiting texts are read from the queue. A text that was typed at once gets an id and a row too. The loop removes rows older than 24 hours every 30 seconds, but none that is still marked `notice_due` (DD-8), and then truncates the write log; the answer leaves them out at the exact time. `AgentGateway::forget_deleted_agents`, which runs after each delete and each end of a temp, removes the rows of senders that no longer exist and truncates the log at once; the start does the same beside `prune_holds`. A sender that does not exist gets no new row, and the step every 30 seconds catches a race. The table is runtime data, so the office backup leaves it out, and a change of a stored secret rewrites the beginning and the reason in it.
- **Rationale:** FR-003, FR-004. The `done` report of a temp is typed after the temp was deleted, so the rule for missing senders is a usual case.
- **Alternatives considered:** the action record, which has no id of the entry and no link between accept and end; keeping the rows of `hierarchy_kept_entries` with an end mark, which would keep the whole text and make each reader of the queue skip them; memory only, which loses the states at a restart (SC-007).

### DD-8: How does an end survive a crash, once?

- **Decision:** the state row has a mark `notice_due`.
  1. **Untyped end** (each withdrawal, a replaced report, each removal of the start step): the methods of the queue that remove an entry take its state, and the store removes the kept row and inserts the state row in one transaction.
  2. **Typed end:** the state row is written first, before the delivery of a task ends and before the action record. The kept row goes last, as today. When the state cannot be written, for example on a full disk, the state and the removal go to the retry list together, the state first, so the kept row stays until the state is stored. The stop of the server does not wait for that list.
  3. **Notice step:** it reads the due rows of a sender, adds them to the notice, and clears the mark, in one transaction. It runs after each end, in each round of the loop, and at a start after the queues are back. For a sender that is not reachable it only clears the mark. A status that cannot be read counts as reachable, because the loop withdraws the notice later when the agent is gone.
  4. **Start:** a kept row whose id has a state row is settled: the row goes, no cut-off is recorded, and an open task delivery is closed by the state (submitted or withdrawn). This check also runs before the step that looks for closed deliveries.
- **Rationale:** FR-001 promises the notice after a crash too. With a state and a notice in two writes, a crash between them would either drop the notice or type it twice.
- **Accepted:** the line in the action record can be missing after a crash right after an untyped end. This is so today. And when the server ends while the state of an arrived text still could not be written, the next start reports that text as cut off.
- **Alternatives considered:** writing the notice directly from each ending path, which has both faults.

### DD-9: What is an outcome notice in the queue?

- **Decision:** a new origin `OutcomeNotice { outcomes, more }` with the office as sender. `outcomes` holds at most 10: target name, reason, beginning, how it ended, and whether it was told before; `more` counts the rest. The notice step adds to the waiting notice and raises its version, or appends a new one, under the queue lock. Because a claim compares the version, a notice that changes after its claim is not typed in the old form. The line is built from the outcomes again at its typing, with the secret values of that moment. The state of the target and of the sender is read before the queue lock, and the step does not take `person_changes`, which the withdrawal by the person holds already.
- **Rationale:** FR-002, US2/S2. The stored text stays below 8,192 characters, which the reader of the table requires.
- **Alternatives considered:** the existing `OfficeNotice`, whose sender is the person, which counts toward the 20 places and becomes the task text of the agent.

### DD-10: Which rules skip a notice?

- **Decision:** it has no limit, is not editable, counts toward neither the cap nor the report places, is no task text, wants no wake, and meets no tree or hold rule. It goes into a closed queue too, so an end found while the server stops is kept for the next start. It is withdrawn, and recorded in the record of its agent, when that agent is stopped, exited, failed, archived, or deleted.
- **Places that the compiler does not show**, because they use a catch-all or a negated test. Each gets its own test. `waiting_count` leaves notices out, which settles both of its readers:

| Place | Without a change |
|---|---|
| `is_editable` and `is_expired` in `directive_queue.rs` | it is editable and expires |
| `limited_count` in `directive_queue.rs` | it counts toward the 20 |
| `task_text` in `deliver_head` | it becomes the task text of the agent |
| `record_failure` for the office as sender | its withdrawal is not recorded |
| the sender rule in `parse_row` of `kept_entry_repository.rs` | an agent is accepted as its sender |
| `waiting_count` in `startup_report.rs` | the CEO reads it as a waiting text |
| `waiting_count` in `idle_sleep_gate.rs` | it keeps its agent awake |

- **Delivery rounds:** `targets_to_deliver` leaves out a target that is asleep and has only a notice. Such a notice can wait for days, and each round costs a thread every 250 ms.

- **Rationale:** FR-002.

### DD-11: What happens when a notice itself fails?

- **Decision:** its outcomes that were not told before go into the next notice with the mark "told before"; outcomes with that mark are dropped. A failure is: left unsubmitted, a typing error, a round that broke, cut off, or lost at a start. A notice row that does not read gives its outcomes when its JSON still holds them; its agent is the target of the row. The row of the failed notice goes and its outcomes come into the next notice in one transaction, so a crash in between neither loses them nor tells them a third time.
- **Rationale:** FR-002 last clause. The mark belongs to the outcome, so one that joins a second notice still gets its own second chance. No loop is possible: each outcome is typed at most twice.

### DD-12: What does the start step do?

- **Decision:** it writes a state row with its mark for each cut-off, withdrawn, and lost entry, in the transaction that removes the kept rows. The notice step runs after the kept entries are back in their queues. The entries that the start counts as lost although they read (settled elsewhere, or beyond the cap) carry their sender, kind, and beginning too. The cap skips notices.
- **Rationale:** a notice kept from before would else get a second one beside it.

### DD-13: Who sent an entry whose text cannot be read?

- **Decision:** when a row does not read, the reader looks for the sender, the kind, and the time in the JSON of the body one by one. A body that is no JSON names nobody, and nobody is told.
- **Rationale:** FR-001 last sentence and the edge case of a lost text. No new column is needed.

### DD-14: What is the request called, and how does an agent learn of it?

- **Decision:** `directive.status`. The answer of a text that waits carries `"status_request": "directive.status"`, the notice names it after "and <k> more", and the default text of a member names it. The list of requests in the briefing of the other roles stays as it is.
- **Rationale:** FR-003, FR-005, SC-012. A new line in the facts of every role would give each running agent a briefing update, and the spec accepts that only for members (A5). `directive.sent` differs from `directive.send` by one letter.

### DD-15: Whose words is a wait reason?

- **Decision:** the server gives the words next to the code, in the form that the desktop app shows. A test in each language reads the same list of codes and words, `src/apps/desktop/src/modules/waiting/models/wait-reason-words.json`.
- **Rationale:** FR-003 asks for the reason that the person sees, and US3/S1 for the words "waits behind 1 entry". Two lists without a shared check would drift.
- **Alternatives considered:** moving the words of the app to the server, which changes the protocol of the waiting list for no gain.

### DD-16: How does the state request avoid a text shown twice or not at all?

- **Decision:** it reads the queue first and the table second, and the table wins for an id that both hold.
- **Rationale:** SC-007. A typed text stays in the queue for a moment after its state row is written. An untyped one changes its place in one transaction under the queue lock, so it is in one of the two.

### DD-17: Which words are the reason?

- **Decision:** the reason before the action record adds a text to it, and "withdrawn by the person" for a withdrawal by the person.
- **Rationale:** FR-001 and SC-010. The record of such a withdrawal holds the whole text, which can be the words of the person.
