---
status: in_progress
shape: full
capability: directive-delivery
supersedes: 0012/FR-005, 0063/FR-002, 0015/FR-010
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2027-01-01
---

# 0121: Keep waiting messages and tell the sender how they end

## Intent

The office types a directive or a report only while the target waits for input. After 10 minutes it withdraws the text, and only the action record says so. Turns of 30 minutes and more are normal, so texts get lost, and the sender, which was answered "waits", goes on as if its text had arrived. A "done" report can also vanish, because a newer report of the same sender replaces it. This change keeps a waiting text for 24 hours, tells the sending agent when a text did not get through, lets the agent ask for the state of its own texts, and never replaces a `done`, `question`, or `blocked` report.

## Context

- **One time limit.** 0063/FR-002 has a second limit: 24 hours from the first server start since the target last ran, with the 10 minutes paused meanwhile. A count of 24 hours from acceptance always ends first, because every kept entry was accepted before that start. So one rule replaces both, and the pause goes away.
- **Reversed lines.** This change reverses these lines of archived specs: in the Out of scope of 0058, a change of the 10-minute limit, a queue request for agents, and a list of the outgoing entries of a sender (only as far as FR-003 goes); in the Out of scope of 0055, 0059, and 0063, a change of the 10-minute limit; the Assumptions 0063/A1 and 0063/A2; and the sentence in the Intent of 0063 that a kept, cut-off, or lost entry reaches the sender only in its action record.
- **Not an event.** The connection of an agent still gets no events (0015/PB-7). The line of FR-001 is office text that waits in the queue of the sender and is typed like every other office text.

## Terms

| Term | Meaning |
|---|---|
| Waiting entry, entry kind, sender, place, wait reason, waiting list | As defined in 0058. |
| Delivery conditions | The conditions of 0012/FR-002. |
| Cut off, lost | As in 0063/FR-001 and 0063/FR-003. |
| Visible form | As defined in 0015/FR-003. |
| Sent text | A directive, a task directive, a report to the parent, or the objective of a temp, that an agent sent and that the office put into a queue or typed at once. A report for the person, a refused text, and the directive of a schedule are not sent texts. |
| Beginning of a text | Its first 80 characters, as the sender sent it, in visible form, with each stored secret value replaced (0026/FR-012) and an ellipsis when shortened. It never shows words that the person typed in an edit (0058/FR-004); an entry that the person edited before the update to this change has no beginning. |
| Outcome notice | The office line of FR-001. |
| Reachable sender | An agent that shows `starting`, `working`, `waiting for input`, or `asleep`, or is going to sleep, and an agent whose entries 0063/FR-002 keeps (`interrupted` because the background server ended, or in the check period of a resume in bulk). An agent that is stopped, exited, failed, archived, or deleted is not reachable. |

## User stories

### US1: A text survives a long turn (Priority: P1)

An agent sends a text to an agent that works for 45 minutes. The text waits and arrives.

**Why this priority:** without it, every text to an agent in a long turn is lost.

**Independent test:** send a directive to an agent whose turn takes 45 minutes. After the turn the directive is typed once.

- **S1:** Given a member that works on a turn, When its lead sends a directive and the turn ends 45 minutes later, Then the office types the directive once, and nothing was withdrawn.
- **S2:** Given an entry whose target never meets the delivery conditions, When 24 hours have passed since the office accepted it, Then the office withdraws it with the reason "not typed within 24 hours" and records it as before.
- **S3:** Given an entry that waits for 5 hours when the background server ends, When the server starts 1 hour later and the target runs again 2 hours after that, Then the entry still waits, and its limit is still 24 hours after its acceptance.

### US2: The sender learns that its text did not get through (Priority: P1)

An agent was told "waits". When the text ends without a submit, one line from the office tells the agent.

**Why this priority:** with a longer limit, a sender would believe for a longer time that its text arrived.

**Independent test:** a lead sends a directive to a working member, and the person withdraws it. The terminal of the lead gets one `[office]` line with the name of the member, the reason, and the beginning of the text.

- **S1:** Given a lead whose directive waits for a member, When the member is stopped, Then the lead gets one line that starts with `[office]` and names the member, the reason, and the beginning of the text.
- **S2:** Given a lead that works on a turn and has 5 texts in queues, When all 5 are withdrawn during that turn, Then after the turn the lead gets one line that names all 5.
- **S3:** Given a lead that is asleep, When its waiting text is withdrawn, Then the lead stays asleep, the notice waits in its queue, and When something else wakes the lead, Then it gets the line.
- **S4:** Given a directive that was being typed when the background server crashed, When the sender runs again after the next start, Then it gets one line that says that the text was cut off and that a part of it may have arrived.
- **S5:** Given an outcome notice that waits, When the person withdraws it, Then no agent gets another notice for it.

### US3: The sender asks for the state of its texts (Priority: P2)

An agent asks what became of the texts that it sent.

**Why this priority:** it helps an agent that was stopped and got no line, and one in a new session. US2 covers the usual case.

**Independent test:** a lead with one waiting, one arrived, and one withdrawn directive asks, and reads the three states.

- **S1:** Given a directive that waits at place 2, When its sender asks, Then the answer shows the target, the beginning of the text, place 2, and "waits behind 1 entry".
- **S2:** Given a directive that was submitted and one that was withdrawn, When the sender asks, Then the answer shows "arrived" with the time, and "ended" with the reason and the time.
- **S3:** Given a CEO and a team lead with waiting texts for the same member, When the lead asks, Then the answer holds only its own texts, and nothing of the CEO but the number of entries ahead.
- **S4:** Given an office on hold, When an agent asks, Then it gets the answer.

### US4: An important report is not replaced (Priority: P1)

A "done" report stays in the queue when the same agent sends another report.

**Why this priority:** a lead that never reads "done" waits for work that is finished.

**Independent test:** a member sends `done` and then `info` to a working lead. The lead gets both, in this order.

- **S1:** Given a waiting `done` report, When the same sender sends an `info` report, Then both wait.
- **S2:** Given a waiting `info` report, When the same sender sends a newer `info` report, Then only the newer one waits, in the same place, and the answer says that it replaced the earlier one.
- **S3:** Given 3 waiting reports of one sender, none of them `info`, When it sends one more `done`, `question`, or `blocked` report, Then the office refuses it at once and names the rule, and an `info` report of it and a report of another sender are still accepted.

## Requirements

### ADDED

- **FR-001** (US2): WHEN a sent text that its sender was told to wait for (0012/FR-004, 0015/FR-004, 0018/FR-005), or the objective of a temp that an agent created, leaves the queue in any way other than submitted (withdrawn for any reason, left unsubmitted, cut off, or lost at a start), and its sender is a reachable sender, THE SYSTEM SHALL put one outcome notice into the sender's own queue within 2 seconds, or within 2 seconds after the start that found it; the notice is one line that starts with `[office]`, says that the text was not submitted, and holds the name of the target, the reason in the words of the action record, at most 200 characters of it, and the beginning of the text where there is one; for a text left unsubmitted it SHALL say that the text was typed without Enter and can still stand at the input line of the target, and for a cut-off text that a part of it may have arrived. An `info` report that a newer one of the same sender replaced (0015/FR-010) gives no notice. IF the office can no longer read who sent a lost entry, THEN THE SYSTEM SHALL give no notice for it.
- **FR-002** (US2): THE SYSTEM SHALL type an outcome notice under 0012/FR-001 to 0012/FR-003, as office text with the office as sender; SHALL keep at most one waiting notice per agent and add each further outcome to it until its typing begins; SHALL name at most 10 outcomes in one line, the oldest first, and then "and <k> more" with the name of the request of FR-003; SHALL show each name and reason in visible form; SHALL count the notice toward neither the 20 places of 0012/FR-004, nor the report places of 0015/FR-010, nor a rate limit, nor an automatic hold, and refuse or withdraw it for no hold; SHALL start or wake no agent for it, and let it wait for an agent that is asleep or going to sleep until the agent runs again; SHALL apply no time limit to it, so that it ends only WHEN it is typed, WHEN the person withdraws it, or WHEN its agent is no longer a reachable sender, or as the last clause of this entry says; SHALL let the person withdraw but not edit it (0058/FR-003, 0058/FR-004), recorded in the action record of its agent; SHALL record its withdrawal because its agent is no longer reachable in the action record of that agent; and SHALL make no notice about the end of a notice, but IF a notice is left unsubmitted, cut off, or lost at a start, THEN SHALL put its outcomes once into the next notice of that agent, and not a second time.
- **FR-003** (US3): WHEN a running agent asks for the state of its sent texts, by one read-only request that, like the read of 0014, takes no field and is refused and recorded when it has one, THE SYSTEM SHALL answer with the sent texts of that agent that still wait or that ended in the last 24 hours, also across restarts of the background server; each with the name and id of its target, its kind (with the report kind or the task id), the time it was accepted, the beginning of its text, whether the person edited it, and one state: "waits" with its place and the wait reason that the person sees (0058/FR-002, 0059/FR-003), "arrived" with the time of its submit, or "ended" with the reason and the time; and SHALL list the waiting ones first, oldest first, then the others, newest first, at most 50 in all, with the number of those left out. The answer that a text waits SHALL name this request.
- **FR-004** (US3): THE SYSTEM SHALL answer the request of FR-003 only about the asking agent itself, with no text, name, or kind of an entry of another sender; SHALL answer it while the office or the agent is on hold; SHALL count it toward no rate limit or automatic hold; and SHALL NOT add an answered request to the action record. THE SYSTEM SHALL keep what FR-003 needs of an ended text for 24 hours after its end, readable only by the owner (as 0063/FR-001 says for kept entries), and then remove it, and SHALL remove it at once when its sender is deleted.
- **FR-005** (US3, US4): THE SYSTEM SHALL say in the default text of each role that names the replacement of a waiting report (today the member role) that only a newer `info` report replaces a waiting `info` report, that at most 3 other reports wait, and that the agent reads the state of its sent texts with the request of FR-003.

### MODIFIED: full text

- **0012/FR-005** (US1): IF a waiting directive was not typed within 24 hours after the office accepted it, its target stopped running, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; THE SYSTEM SHALL count the 24 hours by the clock of the machine from the acceptance, for every entry kind but a name command and an outcome notice (0121/FR-002), and nothing pauses, restarts, or extends them; a target that shows `interrupted` because the background server ended, and a target whose continue of a resume in bulk ended within its check period until the new session of 0013/FR-004 runs, keep their waiting directives under 0063/FR-002 (this exception narrows only the condition "its target stopped running"; the other conditions apply), a target that goes to sleep follows 0018/FR-005, and a normal stop of the background server keeps the waiting directives under 0063/FR-001; a name command (0102/FR-003) is no directive: it has no waiting limit and ends as 0102/FR-003 says; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history.
- **0063/FR-002** (US1): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason, each kept entry for which one of these now holds: the 24 hours of 0012/FR-005 have passed; for each entry kind except a scheduled directive, a report, and an outcome notice (0121/FR-002), the target is no longer the sender's descendant; for a report, the agent that it was sent to is no longer above its sender in the tree, except a report or end notice of a temp that the system ended (0015/FR-005); or, for each entry kind except an outcome notice, a hold would refuse it, and SHALL record each withdrawal in the action records that 0058/FR-003 names for its entry kind; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept; WHILE a target shows `interrupted` because the background server ended, or is within the check period of a continue of a resume in bulk, or has been started by 0013/FR-004 after that check period and has not run again, THE SYSTEM SHALL keep its entries in the queue, SHALL type nothing into its terminal, and SHALL apply to them no condition of 0012/FR-005 other than the 24 hours, the target is no longer the sender's descendant, and a hold would now refuse the entry, so that this exception narrows only the condition "its target stopped running" of 0012/FR-005, and a hold set or a sender moved in that time still withdraws the entry; none of these three conditions applies to an outcome notice; THE SYSTEM SHALL record each of these withdrawals, the one after 24 hours included, in the action records that 0058/FR-003 names for its entry kind; and THE SYSTEM SHALL let 0012/FR-005 and 0018/FR-005 decide for the entries of a target with another status.
- **0015/FR-010** (US4): WHILE reports wait in a parent's queue, THE SYSTEM SHALL let a newer `info` report replace the waiting `info` report of the same sender, in the same place, SHALL record the replaced one as withdrawn with the reason that a newer report of its sender replaced it, and SHALL say in the answer to the newer one that it replaced a report; THE SYSTEM SHALL never replace a waiting `done`, `question`, or `blocked` report or an end notice (0020/FR-007), and none of these SHALL replace a waiting report; THE SYSTEM SHALL keep at most 3 waiting reports per sender, its `info` report and its end notice not counted, and at most 10 waiting reports per queue, all of these counted; IF a report that replaces none would pass one of these numbers, THEN THE SYSTEM SHALL refuse it, tell the sender at once the reason, which is that the parent's queue has no room for reports or that 3 reports of the sender wait there, and that the report was not delivered, so that the sender sends it again later or puts the result into its one `info` report, and SHALL NOT count this refusal toward any rate limit or automatic hold; and THE SYSTEM SHALL refuse no end notice and no `done` report of a temp for these two numbers, only for a full queue (0012/FR-004, 0020/FR-007). (The second reason is new; until now a full report share was the only one.)

### MODIFIED: one clause

Each entry names only the clause that changes. The rest of the entry stays.

- **0063/FR-001** (US1): the words "the time already counted toward the 10-minute limit of 0012/FR-005," go away. "SHALL remove the kept text of an entry when the entry leaves the queue" gets the addition "except the beginning that 0121/FR-004 keeps for 24 hours".
- **0052/FR-002** (US1): "SHALL count the 10 minutes of 0012/FR-005 until the task is submitted" becomes "SHALL count the 24 hours of 0012/FR-005 until the task is submitted".
- **0059/FR-003** (US1): "the 10 minutes of 0012/FR-005 for each entry" becomes "the 24 hours of 0012/FR-005 for each entry".
- **0055/FR-003** (US1): "under the 10-minute limit and the end of the agent's run of 0012/FR-005 as 0063 changes them (the 24-hour bound of 0063/FR-002 included), with the 10 minutes counted from the moment the office accepted the answer" becomes "under the 24-hour limit, counted from the moment the office accepted the answer, and the end of the agent's run of 0012/FR-005".
- **0020/FR-007** (US4): "WHERE the parent runs and its queue has room" becomes "WHERE the parent runs and fewer than 20 entries count toward 0012/FR-004 in its queue; the 10 report places do not hold it back". The rest stays: with a full queue the person gets the one notification for an idle limit, and for an exit or a failure that of 0003/FR-006.
- **0102/FR-003** (US1): "has no 10-minute limit (0012/FR-005)" becomes "has no waiting limit (0012/FR-005)".
- **0002/FR-008** (US3): one more action for any running agent: it reads the state of the texts that it sent itself (0121/FR-003).
- **0058/PB-3** (US3): "Agents get no view of the queue and no request for it" becomes "Agents get no view of the queue; an agent reads only the state of the texts that it sent itself (0121/FR-003)". A request to withdraw or edit an entry stays refused.
- **0058/SC-006** and the edge case of an agent that asks for a waiting entry (US3): both hold for a request to read a queue, or to withdraw or edit an entry, and not for the request of 0121/FR-003.
- **0059/PB-9** (US2, US3): "of a withdrawal only from its action record" becomes "of a withdrawal from an office line (0121/FR-001), by asking (0121/FR-003), and from its action record".
- **0015/PB-7** (US2, US3): "a report's answer is the only thing it returns" becomes "a report returns only its answer; the sender learns a later end by an office line in its terminal (0121/FR-001) or by asking (0121/FR-003)".
- **0015/PB-2**, **0025/PB-3**, and **0058/PB-1** (US1): "the 10-minute limit" becomes "the 24-hour limit". **0015/PB-2** (US4): "so directives always keep at least 10" gets the addition "less those that end notices and the `done` reports of temps take when 10 reports wait already". **0058/PB-1** (US4): "at most one waiting report per sender" becomes "at most 3 waiting reports per sender, its `info` report and its end notice not counted".
- **0015/SC-011** (US4): "a second report from a child whose report waits leaves exactly one waiting report of that child" becomes "a second `info` report from a child whose `info` report waits leaves exactly one waiting report of that child".
- **0025/SC-019** (US1): "withdrawn after 10 minutes in the queue" becomes "withdrawn after 24 hours in the queue".
- **0063/SC-004** (US1): the 24 hours count from the acceptance of each entry.
- **0063/SC-007** (US1) becomes: "Of 5 targets whose entries were accepted 8 minutes before the server was killed, and that run again 1 hour later, 5 of 5 entries are typed once, and 0 are withdrawn."
- **0063/SC-009** (US3): "0 kept texts of them remain" gets the addition "but for the beginning that 0121/FR-004 keeps for 24 hours".
- **Edge cases and assumptions** of 0053, 0055, 0059, 0063, and 0097 that name the 10 minutes of 0012/FR-005 say 24 hours from the acceptance, and so does the one of 0063 that counts from the first server start. 0063/A1 and 0063/A2 go away.
- **Edge cases of a newer report** in 0058 and 0059 (US4): "a newer report" that replaces a waiting one becomes "a newer `info` report" that replaces a waiting `info` report.
- **Key entities of 0063** (US1): in the action record entry and in the run result, "the target did not run again within 24 hours" becomes "not typed within 24 hours".

### PRESERVED

- **PB-1:** One queue per target, accept order, the delivery conditions, the Enter rule, and the cap of 20 entries stay, and a full queue refuses a directive at once with the reason (0012/FR-001 to 0012/FR-004).
- **PB-2:** Every other reason of a withdrawal stays: the target stopped, is deleted, or is archived, the sender is no longer above it, a hold, a failed wake, and a withdraw by the person. Each is recorded where it was recorded before (0012/FR-005, 0044/FR-002, 0058/FR-003, 0059/FR-004).
- **PB-3:** A schedule whose earlier directive still waits skips its new run (0025/FR-008), so at most one directive of each schedule waits. The person is notified of a withdrawn run as before (0025/FR-011).
- **PB-4:** After a server stop nothing starts without an explicit action, a kept entry wakes no agent (0063/PB-2), and an entry is typed at most once (0063/FR-001).
- **PB-5:** The person withdraws and edits waiting entries as before (0058/FR-003 to 0058/FR-005).
- **PB-6:** The other office lines stay as they are: the outcome of a confirmation request (0074) and the startup report (0088/FR-006).
- **PB-7:** A report for the person goes to Needs you as before, with no number of waiting reports (0015/FR-007, 0015/FR-008). A waiting report or end notice of an ended temp still reaches its parent (0015/FR-005).

## User experience

- **Flow:** no new screen and no new control. The person sees waiting entries where they show today, in the Details tab.
- **States:**
  - Waiting: as 0058/FR-001 and 0058/FR-002. The age of an entry can now reach 24 hours (US1/S3).
  - An outcome notice waits: one line of the kind "office notice" with the sender "the office", with Withdraw and without Edit (FR-002).
  - Withdrawn after 24 hours: one entry in the action records with the reason "not typed within 24 hours" (US1/S2).
  - Empty, loading, and error: as 0058/FR-001.
- **Accessibility:** the lines keep the accessibility of 0058, and every value is text.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (0058, 0063) | One item that waits in a queue. | loses the time counted toward the 10-minute limit; the time accepted decides the limit; adds the beginning that the sender sent, which an edit keeps | As before. |
| Outcome notice | What the office tells a sender. | agent, list of outcomes (target, reason, beginning of the text), time accepted | At most one waits per agent. A waiting entry of the kind "office notice". |
| State of a sent text | What became of one sent text. | sender, target, kind, time accepted, beginning of the text, edited (yes or no), state, reason, time of the end | One per sent text. Removed 24 hours after the end. |

## Success criteria

- **SC-001:** Of 10 directives, 5 reports, and 5 directives of schedules sent to agents whose turn takes 45 minutes, 20 of 20 are typed once after the turn, in their order, and 0 are withdrawn.
- **SC-002:** Of 10 entries that never become ready, 3 of them with a server stop of 2 hours in between and 3 with an `interrupted` target, 10 of 10 are withdrawn within 1 minute after 24 hours from their acceptance, and 0 before.
- **SC-003:** For each of these ends, the sender, when it waits for input, gets exactly 1 line with the name, the right reason, and the beginning of the text within 5 seconds, for one directive and for one report each: the 24 hours, the target stopped, the target moved away from the sender, a hold, a withdraw by the person, a failed wake, left unsubmitted, a cut-off, and a lost entry whose text cannot be read, without a beginning (18 of 18). For a cut-off and a lost entry, the 5 seconds count from the moment the sender runs again and waits for input.
- **SC-004:** 12 texts of one sender that end while it works give exactly 1 line, which names 10 and says "and 2 more".
- **SC-005:** Of 10 texts of 10 senders that end while their sender is asleep or stopped (5 each), 0 agents are started or woken, and 10 of 10 have their entry in the action record. After all 10 run again, 2 days later, the 5 that slept get 1 line each, and the 5 that were stopped get 0.
- **SC-006:** With 20 entries waiting for a sender, an outcome notice is still queued (1 of 1). After 10 notices, the next directive of the sender is refused by no rate limit, and 5 withdrawn notices give 0 further notices.
- **SC-007:** With the rate limits raised so that no text is refused, a CEO and a team lead send 10 directives each to the same 3 members of that lead. Each reads the state once: each answer holds its own 10 texts with the right state (20 of 20) and 0 parts of a text or the name of the other sender. After a restart of the background server, the states are the same (20 of 20).
- **SC-008:** Under an office hold, 10 of 10 state requests are answered. After 30 requests within 60 seconds, the next directive is refused by no limit, and the action record has 0 new entries for the requests. Of 5 requests with a field, 5 are refused and recorded.
- **SC-009:** A member sends `done`, `question`, `blocked`, `info`, and then `done` to a working lead: the first 4 wait, and the fifth is refused at once with the reason that 3 reports of it wait. Another member sends `info`, `done`, and `info`: 2 wait, the newer `info` and the `done`. A temp whose `blocked` report waits ends at its idle limit: the report and the end notice wait. All 8 are typed once. With 10 waiting reports, the end notice of one more temp and the `done` report of another are still queued (2 of 2).
- **SC-010:** A text with a stored secret value, and a text that the person edited: 0 notices and 0 state answers hold the secret value or a word that only the person typed (4 of 4).
- **SC-011:** After an update of the office with 5 waiting entries that the version before accepted 1 hour ago for an `interrupted` target, 5 of 5 still wait, keep their order, and have 23 hours left.
- **SC-012:** 0 default texts of a role say that any newer report replaces a waiting one, and the member text names the limit of 3 and the request of FR-003. A running member with the default text gets exactly 1 briefing update from it (1 of 1).

Time in these criteria: a test moves the clock that the server reads; it does not wait for hours. The 45 minutes of SC-001 and the 24 hours of SC-002 and SC-011 are such moved times. The times of a few seconds are real.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| An agent without sent texts asks for the state. | Empty | The answer holds an empty list (FR-003). |
| The 20 places of a target are full, which happens more often with the longer limit. | Boundary | The next directive is refused at once with the reason, as today, and the refusal is in the action record (PB-1). The person can withdraw entries. |
| A target waits for hours at a permission question, and up to 20 entries collect. | Boundary | Nothing is typed while the question shows. After the answer, the office types them one at a time in accept order, each only when the target waits for input again (0012/FR-001, 0012/FR-002). So each entry starts a turn of its own, and no two join into one. The person can withdraw the ones that are out of date (0058/FR-003). |
| An entry becomes ready in the same moment in which its 24 hours end. | Concurrent | Whichever comes first wins. An entry whose typing has begun is not withdrawn. |
| The machine is off or suspended for longer than the rest of the 24 hours. | Boundary | The entry is withdrawn at the next start, or right after the machine wakes up (A1). |
| The clock of the machine is changed. | Boundary | The end of the 24 hours moves by the same amount. A change of the time zone or of daylight saving time moves nothing. |
| The office is updated while entries wait. | Boundary | They keep their place and get 24 hours from their acceptance. One that is older is withdrawn at the start. Texts that ended before the update are not in the state (SC-011). |
| A `done` report from the version before waits when its sender sends the next report. | Boundary | The `done` report stays. The rules of 0015/FR-010 hold from the update on. |
| A temp ends while texts wait for it. | Boundary | They are withdrawn with the reason (0012/FR-005), and their senders get the notice, next to the `done` report or the end notice. |
| A temp ends while its own reports wait for the parent. | Boundary | The reports stay and are typed (PB-7). The end notice follows them and replaces none. |
| A temp with 3 waiting `question` and `blocked` reports sends `done`. | Boundary | Accepted: a temp sends one `done` and then ends. Only a full queue refuses it. |
| A target goes to sleep while entries wait. | Boundary | As 0018/FR-005: they stay, and the target is woken. |
| An entry for an asleep target lost its wake because the server ended. | Failure | It waits with the reason "the agent does not run: asleep" until something wakes the target, at most 24 hours from its acceptance (PB-4). The sender sees this state when it asks. |
| A sender goes to sleep while its notice waits. | Concurrent | The notice stays, wakes nobody, and is typed when the agent runs again (FR-002). |
| A sender stops, exits, or fails while its notice waits. | Concurrent | The notice is withdrawn (FR-002). The agent can ask within 24 hours (FR-003). |
| The queue of the parent holds 20 entries when a temp ends. | Boundary | As today: no end notice. The person is notified (0020/FR-007, 0003/FR-006). |
| A notice is cut off by a crash, lost at a start, or left without Enter. | Failure | Its outcomes come once more in the next notice (FR-002). If that one fails too, only the state (FR-003) and the action record hold them. |
| The background server ends while a notice waits. | Failure | The notice is kept as every entry and typed when the agent runs again (FR-002). |
| The sender is deleted or archived while its text waits. | Boundary | The text is withdrawn as today (0012/FR-005, 0044/FR-002). Nobody gets a notice. |
| The person edits an entry, and it is then withdrawn. | Boundary | The notice and the state show the beginning that the sender sent. The state says that the person edited it. For an edit before the update, both show no beginning. |
| The person sets the office on hold while 30 texts of 5 agents wait. | Boundary | The texts are withdrawn as today. Each reachable sender gets one line for all outcomes that come before its typing begins (FR-002). |
| A start cannot read the text of an entry, but still its sender and target. | Failure | The sender gets a notice with the name and the reason, and without a beginning. |
| An agent adds a field to the request, for example the id of another agent. | Unauthorized | Refused and recorded, whatever the field holds (FR-003). |
| A newer `info` report comes while the earlier one is being typed. | Concurrent | It replaces nothing and waits at the end of the queue. |

## Assumptions

- **A1:** The 24 hours are clock time from the acceptance, also while the machine is off. This is the one rule that fits in one sentence, and the person can read the end of the limit from the time accepted. The price: a text that waits on a Friday evening is withdrawn when the office starts on Monday, where 0063 kept it for 24 hours after that start. The sender gets the notice when it runs again.
- **A2:** An agent that shows `interrupted` because the server ended gets its notice when it runs again. Without this, no sender could learn of a cut-off or a loss, because agents do not run yet at a server start. The check period of a resume in bulk counts too, because the entries are still kept then. Nothing is started for it.
- **A3:** 3 waiting reports per sender, and one `info` beside them, so that an `info` never blocks a `done`. One agent takes at most 4 of the 10 places. The price: an agent that finishes a fourth task while its lead works on one long turn gets its `done` refused, and nothing tells it when a place is free. The refusal says what to do. The result of a task can also stand on its card.
- **A4:** A sender reads the wait reason of its target also when the target is its parent, whose state it could not read before (0014/FR-002). The reason names only what holds up its own text.
- **A5:** FR-005 changes the default text of the member role, so each running member with that text gets one briefing update (0079/FR-001). This is the price of a text that stays true.
- **A6:** The office tells the sender of an edit by the person only through the state (FR-003), not by a line.
- **A7:** A notice is typed also during a hold, as the line for a confirmation request is today. A hold stops actions of agents, not lines of the office.
- **A8:** The place of a waiting `info` report stays when a newer one replaces it, as today, so a newer `info` can be read before an older `done`.
- **A9:** 24 hours are as long as the repeat of a daily schedule. When a daily run is stuck, the next one is skipped because the earlier one still waits (0025/FR-008), and the stuck one is withdrawn soon after. The notification of that withdrawal (0025/FR-011) is the signal for the person; the skip alone gives none. An hourly schedule with a stuck target is skipped up to 23 times before that notification; until now it came after 10 minutes. The schedule's history shows each skip.
- **A10:** End notices and the `done` reports of temps can take places beyond the 10 of reports. The cap of temps (0020/FR-003) keeps their number small.

## Out of scope

- Messages between agents that are not above or below each other.
- An answer of the person from the phone.
- A mark that names the source of each typed line. A separate change follows; the notice uses the form of the office lines that exist.
- Typing into a terminal whose agent works.
- Priorities in the queue, and a change of the cap of 20 entries.
- Starting or waking an agent for a notice.
- A setting for the 24 hours.
- A split into two changes. It stays one spec, delivered in two parts of the same release: first US1 and US4, then US2 and US3.

## Clarifications

### 2027-01-01

- **Do the 24 hours also run while the computer is off?** Yes, clock time from the acceptance (A1). A sender that can be reached is told of a withdrawal.
- **One change or two?** One spec. The code comes in two parts: US1 and US4, then US2 and US3, both in the same release.

## Deviations

None yet.
