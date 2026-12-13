# Directive delivery

## Intent

Every text that the office types into an agent's terminal for someone else (a directive, a report, a temp objective, an end notice, or a scheduled directive) waits in one queue per target and is typed only when the target can take it safely. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0012-safe-directive-delivery](../changes/archive/0012-safe-directive-delivery/SPEC.md)

## How to read this file

- An id such as `0012/FR-004` names the requirement `FR-004` of change 0012.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0012/FR-002 | 0024, 0052 | Change 0012, Requirements |
| 0012/FR-003 | 0025 | Change 0012, Requirements |
| 0012/FR-005 | 0025 | Change 0012, Requirements |

Changes of other capabilities that this file names:

- 0002, 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)

## Change 0012: Safe directive delivery

### Intent

A parent agent's directive was typed into the target's terminal at once, with Enter, whenever the target ran. When the target's CLI showed a question for a person, the Enter or a letter of the text could answer it, and nobody saw it. This change puts each directive in a queue per target and types it only when the target waits for input, no person types or has unsent text there, no text the office typed without Enter waits there, and the screen shows no question that the office recognises. Enter follows only after the text, or the CLI's placeholder for it, shows at the input line. The sender learns whether its directive was submitted, waits, or was left unsubmitted, and a directive that cannot be typed in time is withdrawn and recorded. This change modifies 0002/FR-010 and amends 0011 (the task line shows the last submitted directive). What the screen checks cannot cover is under Residual risk in the change spec.

### Requirements

- **0012/FR-001** (US1): THE SYSTEM SHALL keep one queue of directives per target and SHALL type the directives of a queue one at a time, in the order it accepted them, each only after the previous one left the queue and the conditions of 0012/FR-002 hold again.
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052)
- **0012/FR-003** (US1): WHEN the system has typed a directive, THE SYSTEM SHALL press Enter only IF the end of the directive's text, or a new paste placeholder, appears at the input line of the target's screen within 2 seconds, and otherwise SHALL press no Enter, leave the typed text in the terminal, and record the directive as unsubmitted with the reason in the sender's and the target's action records; for a scheduled directive (0025), THE SYSTEM SHALL record it once, in the target's action record, with the schedule as the actor, and as an `unsubmitted` run result in the schedule's history. (modified by 0025)
- **0012/FR-004** (US2): WHEN the system accepts a directive, THE SYSTEM SHALL answer the sender that the directive was submitted, that it waits with its place in the target's queue, or that it was left unsubmitted; IF 20 directives already wait for the target, THEN THE SYSTEM SHALL refuse the directive, say that the target's queue is full, and record the refusal.
- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, its target stopped running, the target is no longer the sender's descendant, a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), or the background server stops normally, THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025)

This change modified: 0002/FR-010. The final text is under the change that owns each id.

### Preserved behaviors

- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running descendant, the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007).
- **0012/PB-2:** An accepted directive is recorded once in the target's action record, with the sender as the actor (0002/FR-011). A directive that waits is accepted.
- **0012/PB-3:** The task line shows the text of the last directive that was submitted (0011/FR-002). A directive that waits, was withdrawn, or was left unsubmitted does not change it.
- **0012/PB-4:** The office writes nothing into a CLI's configuration (0001/FR-021). Both screen checks read only the screen copy that the office keeps.
- **0012/PB-5:** Person input reaches the terminal at once and unchanged (0001); the queue never holds it back.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting directive | A directive the office accepted and has not typed yet. | sender, target, text, time accepted, place in the queue | Belongs to one target's queue until it is typed or withdrawn. Lives only while the background server runs; a normal stop withdraws it (0012/FR-005), and a crash drops it without a withdrawal entry. |

### Success criteria

- **0012/SC-001:** Of 50 directives sent to an agent whose screen shows a permission question, 0 characters are typed into its terminal while the question shows.
- **0012/SC-002:** Of 20 directives sent to an agent that shows an unrecognised question and does not echo input, 0 are followed by Enter.
- **0012/SC-003:** Of 20 directives sent while a person types into the target's terminal, 0 are typed earlier than 30 seconds after the person's last input.
- **0012/SC-004:** 10 directives sent in a row to one working agent are each typed exactly once, 100% in the order they were sent.
- **0012/SC-005:** 100% of withdrawn and unsubmitted directives have an entry with the text and the reason in the sender's and the target's action records.
- **0012/SC-006:** A directive sent to an agent that waits for input and echoes input, with no open question and no person input in the last 30 seconds, is submitted within 2 seconds of sending.
- **0012/SC-007:** Of 10 directives sent to an agent with pending office text, a pasted startup prompt or an unsubmitted directive, 0 are typed before a person input reaches that terminal.
- **0012/SC-008:** Of 10 directives sent while a person's half-typed line waits unsent, 0 are typed until the person sends or clears the line.

### Notes from Deviations

- **One delivery per target, not one write lock for all.** A delivery can wait up to 2 seconds for the input line, so the handler marks one delivery per target. Directives to other targets go on meanwhile, and writes and receipts of one target keep their order.
- **Readiness has three answers.** The handler needs only ready, busy, or gone, so the reasons a target is busy are not carried.
- **Input-line check by count.** The check counts how often the text's end, and a paste placeholder, show at the input line before and after typing, so a line that already held the same text elsewhere does not count.
- **Commits.** The hierarchy change and the server change do not build apart, so their code and tests are one commit, and the documents are another.
- **Gap found after ship (2026-11-23).** 0012/FR-002 is not met for an unnumbered choice list, such as the start question of `claude` in a new folder: the office typed the directive after the quiet period, without Enter (0012/FR-003 held). #127 closed it: the check now reads such a list as an open question.
- **A late sender in the full-queue race gives its rate slots back (0012/A6).** A6 says that a queue-full refusal takes no rate-limit slot and feeds no automatic hold. A directive that finds the queue full at the first check, which runs before the hold guard, never takes a slot. When two senders race for the last place, the later one has already passed the hold guard when the push finds the queue full. It gives its rate slots back then, so the refusal counts toward no limit, as the first check does. The refusal itself is not a rate-limit refusal.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the agent hierarchy spec.

- 0012-safe-directive-delivery - 2026-11-23
- split - 2026-12-13 - from `specs/agent-hierarchy/SPEC.md` (capability `agent-hierarchy`); change 0012 moved word for word, its ids kept, because adding 0058 would pass the limit of 30 requirements there; split approved by the maintainer
