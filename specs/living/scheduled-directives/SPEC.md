# Scheduled directives

## Intent

The person schedules a directive for an agent to be sent later or on a repeat. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0025-scheduled-directives](../../changes/archive/0025-scheduled-directives/SPEC.md)
- [0034-scheduled-temp](../../changes/archive/0034-scheduled-temp/SPEC.md)
- [0035-agent-schedules](../../changes/archive/0035-agent-schedules/SPEC.md)
- [0059-wake-on-directive](../../changes/archive/0059-wake-on-directive/SPEC.md)
- [0061-office-backup-restore](../../changes/archive/0061-office-backup-restore/SPEC.md) (modified 0025/FR-013 and 0035/FR-003)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0025/PB-6 (removed by 0059). Its entry stays under the original id and states the removal.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0025/FR-001, 0025/PB-1 | 0034 | Change 0025, Requirements |
| 0025/FR-010 | 0034, 0059 | Change 0025, Requirements |
| 0025/PB-6 | removed by 0059 | Change 0025, Preserved behaviors |
| 0025/FR-011 | 0058, 0063 | Change 0025, Requirements |
| 0025/FR-012 | 0034, 0058 | Change 0025, Requirements |
| 0025/FR-013 | 0061 | Change 0025, Requirements |
| 0025/FR-014 | 0035, 0101 | Change 0025, Requirements |
| 0035/FR-001 | 0101 | Change 0035, Requirements |
| 0035/FR-003 | 0061, 0101 | Change 0035, Requirements |

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012, 0058, 0063: [Directive delivery](../directive-delivery/SPEC.md)
- 0003, 0011: [Agent panel](../agent-panel/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0019: [CLI sign-in check before a start](../cli-sign-in-check/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0018, 0059: [Idle sleep](../idle-sleep/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0017: [Leftover processes and ended commands](../process-cleanup/SPEC.md)
- 0001, 0061: [Server and terminal](../server-and-terminal/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0101: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0025: Scheduled directives

### Intent

The person gives some directives again and again at the same time: a nightly "run the full test suite and report", a Monday "write the status of the week", a check every four hours. Today the person must be at the desk to type each one, and a job that should start while the person sleeps does not start. This change adds the schedule: the person sets, in the desktop app, a directive text for a chosen agent and when it goes: once, daily at a time, weekly on chosen days at a time, or every N hours. A schedule is armed the moment the person saves it and switches it on, with no restart. Each run obeys the holds and rate limits of 0007, each directive goes through the safe delivery queue of 0012, and the action record names the schedule as the actor. A run that the office could not make at its time is recorded as missed and is not made late, so the office never surprises the person with old work.

### Requirements

- **0025/FR-001** (US1, US3): WHEN the person saves a schedule from the desktop app, THE SYSTEM SHALL keep it only IF its name, after the spaces at its ends are removed and the text is put in Unicode normalization form C, is not blank, has at most 100 characters, has no control characters, and is used by no other schedule of the office, compared without case; a weekday that the repeat names twice counts once; its target kind is "Existing agent" with a target that is an existing agent, or "New temp" with temp fields that pass 0034/FR-001; its text follows the text rules of a directive; and its repeat is one of the Terms, a weekly repeat has at least one day, an every-N-hours repeat has a whole N from 1 to 168, and a once repeat of a schedule that is saved on names a future local time; IF any field breaks a rule, THEN THE SYSTEM SHALL keep nothing, name each failing field and its rule, and leave a schedule that the person edited as it was. *(Modified by change 0034.)*
- **0025/FR-002** (US4): IF a save of a new schedule would make the number of schedules in the office greater than the schedule cap, THEN THE SYSTEM SHALL keep nothing and refuse the save with a reason that names the cap and its value; THE SYSTEM SHALL let the person set the schedule cap in the office settings as a whole number from 1 to 200, 50 by default, SHALL refuse any other value with that rule and keep the previous value, and SHALL apply a changed value to the next save without deleting or switching off any schedule.
- **0025/FR-003** (US1, US4): WHEN the person saves a schedule that is on, edits one, or switches one on, THE SYSTEM SHALL compute its next due time at once, without a restart, as the first due time that is later than both that moment and the schedule's last handled due time, SHALL show it in the schedules view in local time with the date and the day of the week, and SHALL clear the off reason at a save; and THE SYSTEM SHALL keep every schedule, its switch, its next and last handled due times, its off reason, and its history across server and machine restarts, readable only by the OS user who owns the office (0001/FR-009).
- **0025/FR-004** (US2): THE SYSTEM SHALL compute the due times of a once, daily, or weekly repeat in local time, in the time zone that the machine has at that moment, and recompute the next due time within 60 seconds after the machine's time zone changes; WHERE a set time does not exist on a day because daylight saving time starts, THE SYSTEM SHALL use the first minute after the skipped hour; WHERE a set time occurs twice on a day because daylight saving time ends, THE SYSTEM SHALL use only its first occurrence; and THE SYSTEM SHALL compute the due times of an every-N-hours repeat as the anchor plus N, 2N, 3N, and each further whole multiple of N hours of elapsed time, which no change of time zone or daylight saving time moves.
- **0025/FR-005** (US1, US2): WHILE a schedule is on, THE SYSTEM SHALL start a run within 60 seconds after each due time, and WHILE the sweep runs (0017/FR-007), SHALL keep a due run waiting until the sweep ends; IF the background server did not run at a due time, or the office can start the run only more than 2 minutes (the grace) after its due time, THEN THE SYSTEM SHALL NOT make that run and SHALL handle the due time as missed under FR-006; THE SYSTEM SHALL handle each due time of a schedule at most once, also when the clock is set back; and WHEN the system handles the due time of a once schedule, THE SYSTEM SHALL switch that schedule off.
- **0025/FR-006** (US2): WHEN the system handles due times as missed, THE SYSTEM SHALL add, for each schedule, one missed entry for all its due times that it finds missed at the same moment, with their count and the first and last of them in local time, to the schedule's history and to the action record; SHALL show the last missed time in the schedules view; SHALL set the next due time to the first future one; SHALL switch a once schedule off with the off reason that its time was missed; and SHALL notify the person with one notification for all the missed entries that it adds in the same minute, which says how many schedules missed runs.
- **0025/FR-007** (US3): THE SYSTEM SHALL treat each run as an agent-made action for the holds of 0007 and SHALL check the holds when the run starts and again when its directive enters the target's queue: WHILE the office is on hold, or an agent hold covers the target, THE SYSTEM SHALL refuse the run with the hold as the reason; IF a scheduled directive would make the target's schedule window exceed the value of the rate limit "directives sent to one target agent" (0007 A3), THEN THE SYSTEM SHALL refuse the run with a reason that names the limit and its value; THE SYSTEM SHALL count a scheduled directive only in the target's schedule window and never in the count of directives that agents send to that target, so that no agent's directive is refused because of a schedule; and THE SYSTEM SHALL NOT make a refused run later and SHALL NOT count a refused run toward the automatic hold of any agent (0007/FR-008).
- **0025/FR-008** (US3): IF a schedule's latest run has no result yet (for example while its target wakes), or its directive still waits in a queue, when a new run of that schedule starts, THEN THE SYSTEM SHALL skip the new run with the reason "previous run still waiting".
- **0025/FR-009** (US1, US3): WHEN a run passes FR-007 and FR-008 and its target is running, THE SYSTEM SHALL put the text into the target's queue as a scheduled directive whose sender is the schedule itself, never the target and never an agent, typed under 0012/FR-001 to 0012/FR-005 as modified by this change; SHALL record the run result as 0012 answers it (`submitted`, `waiting` with the place in the queue, or `unsubmitted`), or as `refused` with the reason when the queue is full (0012/FR-004); and SHALL change a `waiting` result to `submitted`, `unsubmitted`, or `withdrawn` with the reason when 0012 settles that directive.
- **0025/FR-010** (US1, US3): WHEN a run of an agent schedule passes FR-007 and FR-008 and its target is asleep, THE SYSTEM SHALL wake the target as 0018/FR-007 wakes it for the person, with the sign-in check of 0019/FR-001, the fallback of 0013/FR-004, and the hold of 0013/FR-005, and with the schedule as the actor of the wake entry, and SHALL then go on under FR-009 WHEN the wake result is `continued` or `new session`; WHERE the target is going to sleep, THE SYSTEM SHALL wait until it is asleep and then wake it; WHERE a wake of the target already runs or waits (0059/FR-001), THE SYSTEM SHALL make no wake of its own, SHALL put the scheduled directive at once into the target's queue as one of the waiting entries of that wake (0059/FR-003), and SHALL record the run result under FR-009, or `failed` with that wake's reason when 0059/FR-004 withdraws it; IF the wake ends `on hold`, or the session does not start, THEN THE SYSTEM SHALL send no directive and record the run as `failed` with the wake's reason; IF the target is `stopped`, `exited`, `failed`, or `interrupted`, THEN THE SYSTEM SHALL start nothing and record the run as `skipped` with the target's status as the reason; and WHEN the target of an agent schedule is deleted by the person, or removed because it was a temp that ended (0020/FR-006), THE SYSTEM SHALL switch that schedule off at once and show the off reason; and THE SYSTEM SHALL NOT switch a new-temp schedule (0034) off when a temp that one of its runs created ends, because such a schedule has no lasting target and only 0034/FR-006 switches it off. *(Modified by change 0034 and 0059.)*
- **0025/FR-011** (US3): WHEN a run ends `skipped` because its target does not run, `failed`, `refused` for a reason other than a hold, `unsubmitted`, or `withdrawn` for a reason other than a withdrawal by the person (0058/FR-003) or the loss of its entry at a start (0063/FR-003), or WHEN the system switches a schedule off under FR-010, THE SYSTEM SHALL notify the person with the schedule's name, its target, the run result, and the reason, and SHALL add no further such notification for that schedule until a run of it succeeds; THE SYSTEM SHALL add no Needs you item for a schedule notification; and WHEN the person opens a schedule notification, THE SYSTEM SHALL show that schedule in the schedules view, or the schedules view itself for a notification of missed runs (FR-006), and SHALL open no terminal. *(Modified by changes 0058 and 0063.)*
- **0025/FR-012** (US1, US2, US3): THE SYSTEM SHALL add each run result and each schedule-made action, refusal, unsubmitted directive, and withdrawal to the action record once, with the schedule as the actor, named by its name and its id, in the target's details, where for a run of a new-temp schedule (0034) the target is the temp that the run created, or the schedule's parent when the run created no temp; SHALL add each save, edit, switch, Run now, and delete of a schedule with the person as the actor, in the details of its target while the target exists, or of its parent for a new-temp schedule; and SHALL keep the last 20 run results of each schedule in its history, newest first, each with its due time, the time the run started, whether it was due or Run now, the result, the reason, and, for a run that created a temp, the temp's name and id; except the run result that a withdrawal by the person settles, which 0058/FR-003 records with the person as actor. *(Modified by change 0034 and 0058.)*
- **0025/FR-013** (US1, US4): THE SYSTEM SHALL show the person, in one schedules view of the desktop app, every schedule with its name, its target, its repeat in words, its switch as text, its next due time, its last run result with its time, its last missed time, and its off reason; SHALL let the person, with the keyboard alone, make, edit, switch off and on, run now, open the history of, and delete each schedule, a delete only after one confirmation that says that the history goes, that the action record stays, and that a waiting directive stays; SHALL apply an edit and a switch at once under FR-003, where a switch on makes no run for a time the schedule was off and is refused for a once schedule whose time has passed or a schedule with an off reason until the person edits it, except that the person switches on a schedule with the off reason "imported" (0061/FR-007, which means that every link of the schedule came) without an edit, which clears that off reason, unless it is a once schedule whose time has passed, and a schedule that 0061/FR-007 switched off because its target or parent is not carried still needs an edit; and SHALL make a Run now a run under FR-007 to FR-012 that changes neither the next due time nor the switch. (modified by 0061)
- **0025/FR-014** (US4): THE SYSTEM SHALL let the person, through the desktop app, make, edit, switch, run, or delete any schedule and change the schedule cap; and a CEO or team lead agent may read schedules and make, edit, switch, and delete subtree schedules, within the rules of 0035, a review schedule (0101/FR-010) excepted, which only the person edits, switches, runs, or deletes; only the person switches on a schedule of the person or an office-off schedule; Run now stays for the person only; and IF any other agent asks for any of these actions, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, and record the refusal as 0002/FR-009 requires. (modified by 0035, 0101)

This change modified: 0003 Key entities (Notification), 0007/FR-010, 0012/FR-003, 0012/FR-005, 0018/FR-004. The final text is under the change that owns each id.

A later change, 0034, modified 0025/FR-001, 0025/FR-010, 0025/FR-012, 0025/PB-1, and A14 of this change. The final text of each is above, and the section of change 0034 below adds the new-temp target. Change 0059 modified 0025/FR-010 again and removed 0025/PB-6; the text above is final.

### Preserved behaviors

- **0025/PB-1:** The office starts no agent at a server start, and no agent without an explicit action (0001/FR-004, 0013/PB-1, 0018/PB-1). An `interrupted` agent stays `interrupted` until the person acts; a run skips it, and a run of a new-temp schedule whose last temp is `interrupted` creates nothing (0034/FR-003). The only starts that a schedule makes are the wake of its own asleep target and, for a new-temp schedule (0034), the create and start of one new temp, each at a due time while the server runs or at the person's Run now. *(Modified by change 0034.)*
- **0025/PB-2:** The person's own direct actions from the desktop app (create, start, stop, delete, new task, wake, and typing into a terminal) are never held or rate-limited (0007/PB-1, 0018/FR-006). Holds and the per-target limit apply to runs, Run now included.
- **0025/PB-3:** A scheduled directive keeps every 0012 behavior: one queue per target, the readiness and question checks, the input-line check before Enter, the 20-entry queue, the 10-minute limit, and the withdrawals other than the subtree one. Person input reaches the terminal unchanged, and at once except WHILE the office sends a text into it (0110/FR-001), which takes at most about 2 seconds (0110, Terms) (0012/PB-5).
- **0025/PB-4:** The rate limits of agents count as before (0007 A3): a scheduled directive adds nothing to any count of directives that agents send, and an agent is refused or put on automatic hold only for its own actions (0007/FR-007, 0007/FR-008).
- **0025/PB-5:** The agent's connection to the office gets no new request, except from an agent whose role is CEO or team lead (0035/FR-001), and the 0002 tree rules stay as they are: directives from agents go down to descendants only, and every other agent request is refused and recorded (0002/FR-008, 0002/FR-009).
- **0025/PB-6:** Removed by 0059. Its first half repeats 0018/FR-002 (d), and its second half, the refusal of a directive or a report to an asleep agent, is replaced by 0059/FR-001. (removed by 0059)
- **0025/PB-7:** Every desktop app action is available from the keyboard, the actions of this change included, and every status shows as text (0001/FR-014, 0001/FR-028).
- **0025/PB-8:** office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021).

### Terms

Terms that this change defines. The other terms are as in 0001, 0002, 0003, 0007, 0008, 0012, 0013, 0017, 0018, and 0020.

| Term | Meaning |
|---|---|
| Agent, status, session, stop, action record, desktop app, background server | As defined in 0001. Running means the status `starting`, `working`, or `waiting for input`. |
| Directive, text rules of a directive, agent's connection | As defined in 0002. The text rules: not blank, at most 8,192 characters, and no control characters (0020 A3). |
| Notification | As defined in 0003, as modified by this change: it can refer to a schedule. |
| Agent-made action, office hold, agent hold, rate limit, automatic hold, office settings | As defined in 0007. A hold covers an agent under the rules of 0007/FR-004. |
| Needs you, item | As defined in 0008. |
| Queue | As defined in 0012: the entries that wait to be typed into one agent's terminal. |
| Check period | As defined in 0013: the 20 seconds after a start in which the office watches whether the session ends by itself. |
| Sweep | As defined in 0017. While it runs, starts wait (0017/FR-007). |
| Asleep, going to sleep, wake, wake result | As defined in 0018. |
| Temp | As defined in 0020. A temp can be the target of an agent schedule (A14), and a creator of a temp can be a schedule (0034/FR-009). |
| Schedule | A rule that the person makes in the desktop app. It has a name, a target, a directive text, a repeat, and a switch that is on or off. |
| Scheduled directive | The directive that a run of a schedule puts into its target's queue. Its sender is the schedule itself, never the target and never an agent. |
| Target | The agent that an agent schedule sends its directive to. The schedule follows the agent by its id, not by its name or its place in the tree. A new-temp schedule (0034) has no lasting target. |
| Repeat | When a schedule runs: once (a date and a time), daily (a time), weekly (one or more days of the week and a time), or every N hours (N is a whole number from 1 to 168). Times are in hours and minutes. |
| Local time | The wall-clock time of the machine's current time zone, with its daylight saving rules. |
| Due time | A moment at which the repeat says that the schedule runs. |
| Anchor | For an every-N-hours repeat: the moment at which the person last saved a change of the repeat, or switched the schedule on. An edit of other fields does not move it. |
| Run | One attempt of a schedule to send its directive, at a due time or when the person presses Run now. |
| Run result | What one run did: `submitted`, `waiting` (with the place in the queue), `unsubmitted`, `withdrawn`, `refused`, `skipped`, `failed`, or `missed`. Each result other than `submitted` and `waiting` has a reason. |
| Successful run | A run whose directive was submitted. |
| Handled due time | A due time for which the office recorded a run result, `missed` included. |
| Grace | 2 minutes: the longest time after a due time at which the office still starts the run. |
| Missed entry | One entry in a schedule's history for all the due times of that schedule that the office found missed at the same moment: their count, the first one, and the last one. |
| Schedule-made action | An action that a run takes: a wake or a directive. For a new-temp schedule (0034): the create and start of a temp and the typing of its objective. |
| Schedule window | For one target: the scheduled directives that went to it in the last 60 seconds. It is counted apart from the directives of agents (FR-007). |
| Schedule cap | An office setting: the highest number of schedules, on and off, that the office keeps. |
| Schedule history | The last 20 run results of one schedule, newest first. |
| Off reason | Why the office switched a schedule off: its target was deleted or removed, its one-time due time was missed, or, for a new-temp schedule (0034), its parent was deleted or removed; for an agent-made schedule (0035) also its maker is gone, is no longer a CEO or team lead, or lost the target from its subtree, the agent switch was turned off, an agent changed it, or its new-temp template no longer passes the rules of the make; or the schedule came in with an imported office (0061, "imported", which the person clears by a switch on without an edit); or the person switched it off. |
| Schedules view | The desktop app view that lists every schedule (FR-013). |

### Data flow and trust boundary

- **Boundaries:** the person's desktop app connection, which presents the office token (0001/FR-007), and the agent's connection to the office (0002). Only the first can make, change, or run a schedule.
- **Into the office:** from the person, each schedule's fields, a switch on or off, an edit, a delete, a Run now, and the schedule cap. The office checks every field when the person saves (FR-001).
- **Out of the office, to a target's terminal:** the directive text, typed under the rules of 0012 as a directive's text is (FR-009).
- **Out of the office, to the person:** the schedules view, the schedule history, and notifications (FR-006, FR-011).
- **Into the action record:** each run result, each schedule-made action, each refusal, and each save, switch, edit, delete, and Run now of the person (FR-012).
- **Kept by the background server:** every schedule and its history, readable only by the OS user who owns the office (FR-003).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | An agent makes or changes a schedule, so that it acts later outside the tree rules or outside a hold. | The agent's connection has no schedule request; any such request is refused and recorded (FR-014, PB-5). (0035 lets a CEO or team lead agent send one, within its subtree.) |
  | A schedule floods a terminal. | The shortest repeat is 1 hour (FR-001); one schedule never has two runs at once (FR-008); the per-target limit in the schedule window and the 0012 queue limit apply (FR-007, FR-009); the schedule cap bounds the count (FR-002). |
  | Schedules use up an agent's rate limit, so a parent's directive is refused or the agent is put on automatic hold. | Scheduled directives count only in the schedule window, never in the window of agents' directives, and a refused run counts toward no automatic hold (FR-007, PB-4). |
  | A schedule acts while the person has held the office or an agent. | A hold refuses each run that it covers, and the office does not make the run later (FR-007). |
  | A directive text carries control characters or escape codes that act on a terminal. | The text rules of a directive refuse them at save (FR-001); the text is typed only under the 0012 rules (PB-3). |
  | A directive presses Enter into a question meant for the person. | The 0012 question check and input-line check apply to every scheduled directive (FR-009, PB-3). |
  | After a restart, a sleep of the machine, or a clock change, old due times all run at once. | A run more than 2 minutes late is missed, not run; missed due times give one entry per schedule (FR-005, FR-006). |
  | A deleted agent's name is reused, and the schedule sends to the new agent. | The schedule follows its target by id; when the target is deleted or removed, the office switches the schedule off (FR-010). |
  | A schedule text holds private words, and other users of the machine read it. | Schedules are kept readable only by the office owner (FR-003, 0001/FR-009). |

- **Residual risk:** an agent CLI runs as the person's OS user and can act outside the office (0002 A8), for example on the office's own files; the office cannot stop that. A schedule that the person switches on keeps acting while the person is away; the person switches it off, holds the office, or deletes it. A run wakes an asleep agent and starts its CLI, which uses the CLI's quota.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Schedule | One rule of the person. | name, target, text, repeat (kind, date, time, days, N, anchor), switch, next due time, last handled due time, last missed time, off reason, whether a schedule notification waits for a successful run | Unique id; name unique in the office. Refers to one agent by id. Kept by the background server. |
| Run result | What one run did. | due time, start time, due or Run now, result, reason, place in the queue, for a missed entry the count and the first and last missed times | Belongs to one schedule; the last 20 are kept in its history and removed with the schedule. Each is also an action record entry. |
| Schedule window | The scheduled directives that went to one target in the last 60 seconds. | target, the times of those directives | One per target. Counted apart from the directives of agents; not shown. |
| Schedule settings | The office bound of schedules. | schedule cap (1 to 200, default 50) | One per office, with the 0007 and 0020 settings. |
| Action record entry (extends 0001, 0002, 0007) | One recorded action. | actor: the user, a named agent, the office, or now a schedule (its name and its id); actions now also the run results and the person's schedule actions | Belongs to the office and shows in the details of the agent it names. An entry of a run is recorded once, in its target's details. Stays after its schedule is deleted. |
| Notification (changes 0003) | An event that the user must see. | can now refer to a schedule and its target, or to the missed runs of one minute | As in MODIFIED, 0003 Key entities. Adds no Needs you item. |

### Success criteria

- **0025/SC-001:** The person saves a schedule that is on, with a once repeat 3 minutes ahead, for a running agent that waits for input: with 0 restarts, the agent's terminal receives the text with Enter within 60 seconds after the due time (1 of 1), and the action record entry names the schedule and its id.
- **0025/SC-002:** A daily schedule at a set time runs on 10 days in a row that include a start and an end of daylight saving time: 10 of 10 runs start within 60 seconds after the set wall-clock time. On the day the clock skips 02:00 to 03:00, a schedule at 02:30 runs once at 03:00; on the day the clock repeats 01:00 to 02:00, a schedule at 01:30 runs once.
- **0025/SC-003:** An every-2-hours schedule across a start and an end of daylight saving time makes runs whose starts are 2 hours of elapsed time apart, within 60 seconds, in 100% of 12 runs.
- **0025/SC-004:** With an every-1-hour schedule and a once schedule, a server stop that spans 3 due times of the first and the due time of the second leads to 0 runs of those due times, exactly 1 missed entry with count 3 for the first, the second switched off with the off reason "missed", and exactly 1 notification for both, because the office adds both missed entries in the same minute. The first then runs at its next future due time.
- **0025/SC-005:** A due run that waits for the sweep (0017) runs when the sweep ends 90 seconds after the due time (1 of 1), and is missed when the sweep ends 150 seconds after the due time (1 of 1).
- **0025/SC-006:** After a run, the clock is set back 30 minutes: that due time runs 0 more times. The clock is set forward 3 hours over 3 due times of an every-1-hour schedule: 0 of those runs are made, and 1 missed entry with count 3 is added.
- **0025/SC-007:** Under an office hold, 10 of 10 due runs are refused with the hold reason; under an agent hold on the target, 10 of 10 are refused; 100% have an action record entry with the schedule as actor; after the release, 0 of them run later, and 0 agents are on automatic hold.
- **0025/SC-008:** With the limit "directives sent to one target agent" at 3, 4 schedules due in the same minute for one target give 3 directives in the queue and 1 refusal that names the limit and its value; in the same 60 seconds, a directive from the target's parent agent is accepted (1 of 1), and 0 agents are on automatic hold.
- **0025/SC-009:** For an asleep target whose CLI can continue its session, the schedule wakes it and the directive is submitted within 2 minutes after the due time in 10 of 10 runs, each with 1 wake entry with the schedule as actor.
- **0025/SC-010:** For a stopped target, 5 due runs give 5 `skipped` results with the status as reason, 0 starts, and exactly 1 notification; after the person starts the target and 1 run succeeds, the next skip gives exactly 1 new notification.
- **0025/SC-011:** When the person deletes the target of a schedule that is on, the view shows the schedule off with the off reason within 2 seconds, the person gets 1 notification, and 0 runs follow.
- **0025/SC-012:** The person presses Run now twice within 5 seconds while the target is working: the first run waits in the queue and the second is skipped with "previous run still waiting" (1 of 1).
- **0025/SC-013:** With the schedule cap at 3 and 3 schedules, a 4th save is refused with the cap and its value, and 0 schedules are added. 200 schedules with the cap at 200 are accepted.
- **0025/SC-014:** 10 schedules (5 on, 5 off), each with history, survive 5 server restarts and 1 machine restart with 100% of their fields and history unchanged, and the 5 that are on run at their next due time with 0 person actions after the restart.
- **0025/SC-015:** 50 schedules that are on and due in the same minute for 50 running agents that wait for input start 50 of 50 runs within 60 seconds after the due time.
- **0025/SC-016:** Of 10 agent requests to make, edit, switch, run, or delete a schedule, 10 are refused and recorded, and 0 schedules change.
- **0025/SC-017:** With the keyboard alone, the person makes, switches off, edits, switches on, runs now, and deletes a schedule with 0 pointer actions, and each step adds 1 action record entry with the person as actor.
- **0025/SC-018:** The person deletes a schedule whose directive waits in the target's queue: the directive is still typed when the target is ready (1 of 1), the schedule and its history are gone, and 100% of its action record entries stay.
- **0025/SC-019:** A scheduled directive left unsubmitted (the text does not show at the input line) and one withdrawn after 10 minutes in the queue each give exactly 1 action record entry, in the target's action record, with the schedule as actor (2 of 2), and the matching `unsubmitted` and `withdrawn` results in the schedule's history.

### Assumptions

The bare `A1` to `A15` in the text above and in the data flow name these assumptions of 0025.

- **A1:** A run that the office could not make at its time is never made late. A nightly job that fires when the person turns the machine on surprises the person and can collide with the person's work; a burst of catch-up runs is worse; and the office starts nothing by itself at a server start (0001/FR-004, 0013/PB-1, 0018/PB-1). One missed entry per schedule per moment, and one notification per minute, keep a long absence from flooding the history and the person.
- **A2:** The grace of 2 minutes lets a busy server, or the sweep at a start, delay a run without losing it, and is short enough that a run never comes at a time the person did not expect. A due time before the server start is missed even if it is less than 2 minutes before it, because the server did not run then.
- **A3:** A schedule is the person's explicit action, set ahead of time and switched on. So a run may wake the target, as the person's wake does, and 0018/PB-1 stays true. A run never starts an agent that is `stopped`, `exited`, `failed`, or `interrupted`: the person stopped it, or it ended, or the office must not start it after a restart (0001/FR-004).
- **A4:** A run counts as an agent-made action for the holds, because the person is not present when it acts. A hold means "nothing acts without me", so it refuses runs, Run now included. Of the rate limits, only "directives sent to one target agent" applies, with the same value, because one terminal is one input stream whoever sends; the others count actions per sending agent, and a schedule is not an agent. Scheduled directives fill a count of their own per target, so a schedule never makes a parent's directive fail and never brings an agent near an automatic hold. A refused run is not retried, so a hold release does not set off a burst, and it counts toward no automatic hold (0007/FR-008).
- **A5:** The office notifies the person when a run did not deliver for a reason the person may not know: the target does not run, a failure, a limit, an unsubmitted or withdrawn directive, or a switch off by the office. It does not notify for a hold refusal (the person set the hold), an overlap skip (the previous run is still on its way, and its own result notifies when it fails), or a withdrawal by the person. An entry that the office loses at a server start gives one notification for the start, not one per schedule (0063/FR-003). One notification per schedule until a run succeeds keeps a nightly failure from adding one notification per night.
- **A6:** A schedule notification adds no Needs you item: Needs you lists agents that wait for the person (0008), and a schedule is not an agent. The notification shows as unread when the desktop app opens (0003/FR-007).
- **A7:** Once, daily, and weekly times are wall-clock times, because the person thinks of "02:00 every night". When the time zone changes, the next run follows the new zone, so a daily run can come sooner or later than 24 hours after the last one; at most one run per due time stays true. Every-N-hours counts elapsed time, because the person thinks of "every 4 hours"; it starts N hours after the anchor, so a new or switched-on schedule does not run at once.
- **A8:** The default schedule cap of 50 is far above the number of repeated jobs that one person keeps, and low enough that a mistake cannot make thousands. The range goes to 200. The history keeps the last 20 results per schedule; the action record keeps every entry (0001/FR-003).
- **A9:** A run begins within 60 seconds after its due time. Schedules are for jobs that run hours or days apart; a minute of delay does not change what the person gets.
- **A10:** A directive's text follows the text rules of a directive (0002). The text is checked at save, so a run never fails on its text.
- **A11:** The sender of a scheduled directive is the schedule itself, never the target and never an agent. A schedule has no action record of its own, so each result that 0012 records "in the sender's and the target's action records" is recorded once, in the target's, with the schedule as actor, and also as a run result in the schedule's history. The 0012 withdrawal for a target that left the sender's subtree does not apply, because the person, not an agent, chose the target. The task line (0011) shows a scheduled directive once it is submitted, as for any directive (0012/PB-3).
- **A12:** Run now exists so that the person can try a schedule. It makes a normal run, so it obeys holds, the limit, and the overlap rule, and its result shows in the history. It never changes the next due time, so it does not move an every-N-hours anchor.
- **A13:** A delete removes the schedule and its history, but no action record entry, because the action record is the office's lasting trail (0001/FR-011). It does not withdraw a waiting directive, because it already left the schedule; the person withdraws nothing by deleting a rule.
- **A14:** A schedule follows its target by id. For an agent schedule, a target that is deleted, or a temp target that ends, switches the schedule off, rather than letting it pick a new agent with the same name, which could be a different job. A new-temp schedule (0034) has no lasting target: each run creates a new temp, so the end of that temp is the normal end of one run and leaves the schedule on. It follows its parent by id instead, and a parent that is deleted, or a parent temp that ends, switches it off for the same reason. *(Modified by change 0034.)*
- **A15:** Every schedule field can be edited, the target included. An edit never changes a run that already started.

### Out of scope

- Schedules made, changed, or run by an agent, and any agent request about schedules (FR-014). (0035 adds agent access for CEO and team lead agents.)
- A schedule that starts a temp (0020). Change 0034 adds it, with the new-temp target; it reuses the schedule, the repeat and missed-run rules, the schedule as actor, and the schedule notifications of this change.
- Catch-up runs, late runs, and retries of a refused, skipped, or failed run (A1, A4).
- Waking the machine, or running a schedule while the background server is off.
- Other repeats: monthly, cron-style rules, an end date, a run count, skipped dates, or a time zone per schedule.
- One schedule for many targets, or for a team.
- Conditions on a run, such as "only if the target is idle".
- Other actions than a directive, such as a report, a start, a stop, or a new task.
- Starting an agent that is not running; a run only wakes an asleep target (A3).
- Sending schedule results outside the machine (0001/FR-005).
- Import, export, or copying of schedules.
- Split: proposed and done at spec review r1, scheduled temps to a follow-up change. A further split of the 14 ADDED requirements (for example the schedules view apart from the runs) was considered; kept as one, because a schedule without its missed-run, hold, and view rules is not safe to ship alone. The owner can still ask for it at approval.

### Notes from Deviations

- **No requirement is deferred or changed.** 0025 has no Deviations section.
- **Correction (2026-12-08): the action record does not say who made the schedule.** Earlier text of 0025/FR-012, the Key entities table, and 0025/SC-001 said that the entry names the schedule with the note that the person made it. The desktop action entry shows the schedule by its name and the first 8 characters of its id (`actorText` in `src/apps/desktop/src/modules/audit/models/action-entry.ts`) and has no field for the maker, so the texts now name only the name and the id. The maker shows elsewhere: on the schedule itself and in the creator label of a temp (0034/FR-009).
- **Success criteria that the QA report marks PARTIAL (automated).** 0025/SC-002 and 0025/SC-003 prove the daylight saving rules in the domain tests with fixed zones, not over real days. 0025/SC-005 has no wire test of the wait for a running sweep. 0025/SC-007, 0025/SC-009, 0025/SC-015 and 0025/SC-016 run on fewer cases than the criterion names (3 of 10 refused runs, 1 of 10 wakes, 12 agents instead of 50, 5 of 10 agent requests). 0025/SC-014 runs one restart, not 5 restarts and a machine restart. 0025/SC-019 proves the withdraw by a stop of the target, not by the 10-minute queue limit.
- **Reversed by 0063: a stop of the background server (2026-12-13).** A normal stop no longer withdraws the waiting directive of a run, and after a crash a run whose directive waited in the queue is no longer recorded as `failed` with the reason that the server stopped (the two 0025 edge cases on a stop of the server). A run whose directive waited as a kept entry stays `waiting` across the restart, so later runs of that schedule are skipped under 0025/FR-008 until the entry is typed, withdrawn, cut off, or lost (0063/FR-001 to 0063/FR-003). A run with no result because its target was being woken keeps the old edge case, and a `waiting` run with no kept entry still becomes `failed` at a start. The archived edge cases stay as history.
- **An imported schedule keeps its reason (0061 DV-9).** A schedule that is off with the reason "imported" keeps that reason when its target or parent is deleted, as every other office-off reason does (0025/FR-013, 0035/FR-003 as modified by 0061). The switch on, by the person or an agent, is refused while the target or the parent does not exist, with the refusal of 0025/FR-010 or 0034/FR-006.
- **Edge cases, user stories, the user experience, and the Clarifications** are in the archived spec.

## Change 0034: Scheduled temps

### Intent

Some repeated jobs should not go to an agent that already exists: a nightly "run the full test suite and report" is better done by a fresh helper with its own branch, which reports `done` and goes away. This change adds a second target kind to a schedule, "New temp": each run creates one new temp under a team lead that the person picked, with the schedule's text as its objective. The schedule keeps its repeat, missed-run, hold, Run now, actor, and notification rules from 0025; a run never stacks a second temp on one that has not ended; and the end of a temp leaves the schedule on, because each run makes a new one.

### Requirements

- **0034/FR-001** (US1, US3): WHEN the person saves a schedule whose target kind is "New temp", THE SYSTEM SHALL keep it only IF it passes 0025/FR-001 as modified by this change, its parent is an existing agent whose role is team lead, its CLI command is not blank and passes the rules that the person's create of an agent applies to a CLI command (0001/FR-012), its working folder is an existing folder, and its own worktree choice is on or off, on by default; IF any of these fields breaks a rule, THEN THE SYSTEM SHALL keep nothing, name each failing field and its rule, and leave a schedule that the person edited as it was.
- **0034/FR-002** (US1): WHEN a run of a new-temp schedule passes FR-003 and FR-004, THE SYSTEM SHALL create exactly one temp as 0020/FR-001 creates a temp that the person creates: a member under the schedule's parent in the parent's team, with the schedule's CLI command and working folder, with own worktree under 0020/FR-002 as the schedule's own worktree choice says and from the base of that folder at the run, with the schedule's text as the objective, the same text at every run, with the schedule as the creator and as the sender of the objective, and with a name made of the schedule's name, cut where needed to meet the name rules of an agent, a space, and the lowest whole number from 1 that makes the name unique in the office; SHALL start it at once with the sign-in check of 0019/FR-001; and SHALL record the run result from the objective as 0025/FR-009 records a scheduled directive (`waiting` with the place in the queue, then `submitted`, `unsubmitted`, or `withdrawn` with the reason), with the temp's name and id.
- **0034/FR-003** (US2): IF the last temp of a new-temp schedule has not ended when a new run of that schedule starts, THEN THE SYSTEM SHALL create no temp and SHALL record the run as `skipped` with the reason "previous temp still exists", the temp's name, and its status; and THE SYSTEM SHALL apply 0025/FR-008 to a run whose previous run has no result yet.
- **0034/FR-004** (US2): THE SYSTEM SHALL treat each run of a new-temp schedule as an agent-made action for the holds of 0007 and SHALL check the holds when the run starts and again just before it creates the temp: WHILE the office is on hold, or an agent hold covers the schedule's parent, THE SYSTEM SHALL refuse the run with the hold as the reason and create nothing; IF the create would make the number of temps greater than the temp cap (0020/FR-003), THEN THE SYSTEM SHALL create nothing and record the run as `failed` with a reason that names the cap and its value; THE SYSTEM SHALL count the run, its create, and its objective toward no rate limit and no schedule window; and THE SYSTEM SHALL NOT make a refused or failed run later and SHALL NOT count it toward the automatic hold of any agent (0007/FR-008).
- **0034/FR-005** (US2): IF, when a run of a new-temp schedule creates its temp, the working folder no longer exists or is not a folder, the parent no longer exists, or the office cannot make the branch or the worktree (0010/FR-004), THEN THE SYSTEM SHALL create nothing, leave no branch or folder behind, and record the run as `failed` with the reason; IF the temp's CLI does not start, because the sign-in check answers "not signed in" (0019/FR-002) or for another reason, THEN THE SYSTEM SHALL record the run as `failed` with that reason and end the temp as 0020/FR-005 and 0020/FR-006 end a temp whose CLI failed; and WHERE the working folder is not inside a git repository at the run, THE SYSTEM SHALL create the temp without own worktree (0020/FR-002) and SHALL NOT record that as a failure.
- **0034/FR-006** (US1, US3): THE SYSTEM SHALL keep a new-temp schedule, its switch, and its next due time unchanged WHEN a temp that one of its runs created ends, for any end reason of 0020/FR-005; and WHEN the parent of a new-temp schedule is deleted by the person, or removed because it was a temp that ended (0020/FR-006), THE SYSTEM SHALL switch that schedule off at once with the off reason that its parent was deleted or removed, notify the person once under 0025/FR-011, and refuse a switch on of that schedule until the person saves it with another parent (0025/FR-013).
- **0034/FR-007** (US2): THE SYSTEM SHALL notify the person about the runs of a new-temp schedule under 0025/FR-011, where a run `skipped` under FR-003, a run `failed` under FR-004 or FR-005, and a run `unsubmitted` or `withdrawn` as 0025/FR-011 lists them each count as a run that did not deliver, and a successful run is one whose objective was submitted; each such notification SHALL name the schedule, its parent, the temp when the run created one, the run result, and the reason; and THE SYSTEM SHALL add no schedule notification for the end of a temp that a run created, which 0020/FR-007 and 0003/FR-006 notify as for any temp.
- **0034/FR-008** (US1, US3): THE SYSTEM SHALL offer in the schedule form a target kind with the two choices "Existing agent", the default, and "New temp"; for "New temp", SHALL show a parent choice that lists each team lead with its team's name, the CLI command, the working folder, and the own worktree choice, and SHALL hide the choice of an existing agent, or, WHERE no team lead exists, SHALL say that a new temp needs a team lead as parent; and SHALL show in the schedules view, for a new-temp schedule, its target as "New temp under" followed by the parent's name, and with its last run result the last temp's name and a control that opens the temp's details while the temp has not ended, or its finished temp entry in the temps view after it ended, or, when neither exists, the name as text without a control.
- **0034/FR-009** (US1, US3): THE SYSTEM SHALL show the creator of a temp that a run created as the schedule, by the name that the schedule had at that run and with the note of who made it: the person, or the agent by its name at the make (0035), as text in the temps view, in the temp's details, and in its finished temp entry, also after the schedule is deleted or renamed; and SHALL keep the temp running, with that creator, WHEN the person switches the schedule off, edits it, or deletes it.

This change modified: 0025/FR-001, 0025/FR-010, 0025/FR-012, 0025/PB-1, and A14 of 0025. The final text is under change 0025.

### Preserved behaviors

- **0034/PB-1:** Agent schedules keep every 0025 behavior: the directive and its queue rules, the wake of an asleep target, the skip of a target that does not run, the per-target limit in the schedule window, and the switch off when the target is deleted or is a temp that ends (0025/FR-007 to 0025/FR-011, 0025 A14 for agent schedules). A schedule saved before this change is an agent schedule and needs no action of the person.
- **0034/PB-2:** The repeat, due time, grace, missed-run, sweep wait, Run now, schedule cap, edit, switch, delete, and history rules of 0025 stay as they are and apply to both target kinds (0025/FR-002 to 0025/FR-006, 0025/FR-013).
- **0034/PB-3:** The office starts no agent by itself after a restart (0001/FR-004, 0020/PB-6): a due time that passed while the server did not run, or more than 2 minutes before the office could start the run, creates no temp and is a missed entry (0025/FR-005, 0025/FR-006); an `interrupted` temp waits until the person resumes, ends, or deletes it.
- **0034/PB-4:** A temp that a run creates follows every 0020 rule: the temp cap and the idle limit with their values and ranges, the end reasons, the keep rule, the end notice, the finished temp entry, the temps view, and the person's end and delete. Its objective and reports are typed under the 0012 and 0015 rules.
- **0034/PB-5:** Only the person makes, edits, switches, runs, and deletes a schedule; the agent's connection to the office gets no new request, except from an agent whose role is CEO or team lead (0035/FR-001; 0025/FR-014, 0025/PB-5). The 0002 tree rules stay as they are; the temp of a run is a member under a team lead, the place where the person's own create puts a member temp.
- **0034/PB-6:** Holds, idle sleep, and the sign-in check stay as they are: a hold refuses runs and never the person's own actions (0007/PB-1, 0025/PB-2), an asleep target of an agent schedule is woken under 0025/FR-010, and each start of a temp runs the sign-in check as any start does (0019/FR-001).
- **0034/PB-7:** The person's own creates of temps and the agent-made creates of temps keep their 0020 behavior, with the person or the agent as the creator, and the rate limit "agents created by one agent" counts agent-made creates as before (0007, 0020/PB-3).
- **0034/PB-8:** Every desktop app action is available from the keyboard, the actions of this change included, and every status and result shows as text (0001/FR-014, 0001/FR-028, 0025/PB-7). office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021).

### Terms

Terms that this change defines. The other terms are as in 0025 and in the changes that it names.

| Term | Meaning |
|---|---|
| Target kind | A field of a schedule: "Existing agent" or "New temp". A schedule saved before this change has the kind "Existing agent". |
| Agent schedule | A schedule whose target kind is "Existing agent". It works as 0025 says. |
| New-temp schedule | A schedule whose target kind is "New temp". Each run creates one new temp (0034/FR-002). It has no lasting target. |
| Parent (of a new-temp schedule) | The team lead under which each run of the schedule creates its temp. The schedule follows it by id. |
| Temp fields | The fields of a new-temp schedule that a create of an agent needs: the parent, the CLI command, the working folder, and the own worktree choice. |
| Last temp | The temp that the latest run of a schedule created, kept by its name and id, also after an edit of the schedule. |
| Has not ended | A temp that is still an agent of the office, whatever its status, `interrupted` and `asleep` included. A temp that ended is no longer an agent (0020/FR-006). |
| Successful run (new-temp schedule) | A run whose temp was created and whose objective was submitted. |
| Creator label | The name that a schedule had when its run created a temp, kept on the temp and on its finished temp entry, with the note of who made it: the person, or the agent by its name at the make (0035). |

### Data flow and trust boundary

- **Boundaries:** as in 0025: the person's desktop app connection and the agent's connection to the office. Only the first can make, change, or run a schedule (0025/FR-014; from 0035, a CEO or team lead agent can also make and change subtree schedules, but not run one).
- **Into the office:** from the person, the target kind and the temp fields of a schedule, checked at save (0034/FR-001).
- **Out of the office, to a new temp's terminal:** the objective, typed under the rules of 0012 as 0020/FR-001 types it.
- **Out of the office, into a git repository:** a branch and a worktree record for each new temp with own worktree on, as 0010/FR-002 makes them.
- **Out of the office, to the person:** the schedules view, the schedule history, the temps view, and notifications.
- **Into the action record:** each run result, each create and start of a temp by a run, and each person action on a schedule (0025/FR-012 as modified).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | An agent makes a new-temp schedule and so creates temps outside the tree rules or a hold. | The agent's connection gets no schedule request (0025/FR-014, 0034/PB-5). (0035 adds access for CEO and team lead agents, with the target a team lead or the agent's subtree.) |
  | A schedule fills the machine with temps. | One temp per schedule at a time (0034/FR-003); the temp cap counts every temp (0034/FR-004, 0020/FR-003); the shortest repeat is 1 hour and the schedule cap bounds the count (0025/FR-001, 0025/FR-002). |
  | A schedule acts while the person has held the office or the parent. | A hold refuses the run, at its start and again just before the create; the run is not made later (0034/FR-004). |
  | Refused or failed runs put an agent on automatic hold. | A run counts toward no rate limit and no automatic hold (0034/FR-004). |
  | After a restart, missed due times create a burst of temps. | A due time that passed while the server did not run creates no temp; it is a missed entry (0025/FR-005, 0025/FR-006, 0034/PB-3). |
  | The office removes work that a scheduled temp made. | The 0020 keep rule applies to every temp that a run creates (0034/PB-4). |
  | The objective carries control characters or escape codes. | The text rules of a directive refuse them at save (0025/FR-001); the objective is typed only under the 0012 rules (0034/PB-4). |

- **Residual risk:** as in 0025 and 0020: an agent CLI runs as the person's OS user and can act outside the office (0002 A8). A new-temp schedule that is on starts a new CLI session at each run while the person is away, which uses the CLI's quota. A temp that never ends blocks the later runs of its schedule until the person ends it (0034/FR-003).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Schedule (extends 0025) | One rule of the person. | as in 0025, plus target kind; for a new-temp schedule the parent, CLI command, working folder, own worktree choice, and the last temp (name and id) | As in 0025. A new-temp schedule refers to its parent by id and to no lasting target. |
| Run result (extends 0025) | What one run did. | as in 0025, plus the name and id of the temp that the run created, if any | As in 0025. |
| Temp (extends 0020) | An agent for one job. | creator: the person, an agent, or now a schedule (its name, its id, and the note of who made it: the person, or the agent by its name at the make (0035)) | As in 0020. The creator stays after the schedule is deleted. |
| Finished temp entry (extends 0020) | What stays of a temp after it ends. | the creator as above | As in 0020. The schedules view can open it from the run that created the temp. |

### Success criteria


- **0034/SC-001:** The person saves a new-temp schedule that is on, with a once repeat 3 minutes ahead, a team lead as parent, and a folder in a git repository: with 0 restarts, within 60 seconds after the due time 1 temp exists under that lead in its own worktree, its terminal receives the text with Enter once its CLI waits for input (1 of 1), and the temps view names the schedule as its creator.
- **0034/SC-002:** A daily new-temp schedule whose temps each send `done` within 30 minutes runs on 5 days in a row: 5 of 5 due runs create a temp, 5 of 5 temps end, the schedule is on with a next due time after each end (5 of 5), and 0 schedule notifications are added.
- **0034/SC-003:** An every-1-hour new-temp schedule whose temp works for 150 minutes: the 2 due times while it works give 2 `skipped` results that name the temp, 0 further temps, and exactly 1 notification; the first due time after the temp ended creates 1 temp within 60 seconds.
- **0034/SC-004:** With the temp cap at 3 and 3 temps in the office, 3 due runs of one new-temp schedule give 3 `failed` results that name the cap and its value, 0 temps created, exactly 1 notification, and 0 agents on automatic hold.
- **0034/SC-005:** Under an office hold, 5 of 5 due runs are refused with the hold reason; under an agent hold on the parent, 5 of 5 are refused; 0 temps are created, and after the release 0 of these runs are made later.
- **0034/SC-006:** When the person deletes the parent of a new-temp schedule that is on, the row shows "off" with the reason that the parent was deleted within 2 seconds, the person gets 1 schedule notification, and 0 runs follow in the next 3 due times.
- **0034/SC-007:** With an every-1-hour new-temp schedule, a server stop over 3 due times leads to 0 temps created at or after the server start for those due times, exactly 1 missed entry with count 3, and, when the last temp is `interrupted` after the start, 0 starts of it by the office and a `skipped` result at the next due time.
- **0034/SC-008:** A run whose working folder was removed after the save gives 1 `failed` result that names the folder, 0 agents created, and 0 branches or folders left behind; a run whose folder is not in a git repository creates 1 temp without own worktree (1 of 1) and records no failure.
- **0034/SC-009:** A run whose CLI is not signed in gives 1 `failed` result with the not-signed-in reason and 1 finished temp entry, and the schedule stays on with its next due time (1 of 1).
- **0034/SC-010:** With the temp cap at 8 and 0 temps, 10 new-temp schedules due in the same minute give 8 temps created within 60 seconds after the due time and 2 `failed` results with the cap reason, and 0 schedules are switched off.
- **0034/SC-011:** With the keyboard alone, the person makes a new-temp schedule (kind, parent, CLI command, folder, own worktree, text, repeat), presses Run now, opens the last temp from the row, and, after the temp ended, opens its finished temp entry from the row, with 0 pointer actions; each run result and reason shows as text.
- **0034/SC-012:** An agent schedule whose target is a temp that ends is switched off within 2 seconds with its off reason (1 of 1), and an agent schedule whose target is asleep wakes it and submits its directive within 2 minutes after the due time (1 of 1), as in 0025.
- **0034/SC-013:** 10 new-temp schedules (5 on, 5 off), each with a last temp, survive 5 server restarts with 100% of their kind, temp fields, last temp, and history unchanged.

### Assumptions

The bare `A1` to `A11` in the 0034 text above and in this section name these assumptions of 0034.


- **A1:** The parent of a new temp is a team lead that the person picks, and the temp is a member of that lead's team. The 0002 tree rules allow nothing narrower that works at every run: a temp under the CEO would be a team lead and would need a team without a lead for each run. A new temp without a parent, or as a CEO or team lead, is out of scope.
- **A2:** A new-temp schedule keeps the fields that a create of an agent needs (0001/FR-012): the CLI command and the working folder, plus the own worktree choice, on by default as 0020/FR-002 has it. The temp gets no project, no office additions, and no granted secrets; these stay with the person's own create.
- **A3:** Agent names are unique in the office (0001), so each temp name is the schedule's name and the lowest free number. A number can come back after an earlier temp ended; finished entries then differ by number and start time, and 0010 gives each new branch a free name.
- **A4:** "Previous temp still exists" counts every status of a temp that has not ended, `interrupted` and `asleep` included, so a restart or a sleep never lets a second temp start beside the first. Unlike the overlap skip of 0025 A5, this skip notifies the person once, because a temp that does not end blocks every later run until the person acts.
- **A5:** A run refused by the temp cap is `failed`, not `refused`, and notifies the person, because the cap is a bound of the machine, not a rate limit or a hold (0020/PB-3), and the person must lower the number of temps or raise the cap.
- **A6:** No rate limit counts a run of a new-temp schedule: the limits of 0007 count actions per sending agent, and a schedule is not an agent (0025 A4). The objective is the first entry of a new queue and counts toward no directive limit (0020 A3). One temp per schedule, the temp cap, the 1-hour shortest repeat, and the schedule cap bound the runs instead. Where 0025/FR-007 speaks of the target's schedule window, FR-004 is the rule for a new-temp run: the holds of 0025/FR-007 apply, and the schedule window does not.
- **A7:** A run neither needs nor changes the parent's status: it does not start or wake the parent, as the person's own create of a member temp does not. A temp whose parent does not run can still mark its report for the person (0015), and the idle limit ends it if it stays quiet (0020/FR-004).
- **A8:** The end of a temp is the normal end of one run, so it leaves the schedule on. The parent is the only lasting agent of a new-temp schedule, so its delete or removal switches the schedule off with one notification, as a target delete does for an agent schedule (0025 A14).
- **A9:** A successful run of a new-temp schedule is one whose objective was submitted, matching the successful run of 0025 (a submitted directive). What the temp then does is its own job; its end and its reports follow 0020 and 0015.
- **A10:** A run that created a temp is recorded in that temp's details; a run that created none (skipped, refused, failed before the create, missed) is recorded in the parent's details, the lasting agent of the schedule.
- **A11:** Every field of a schedule can be edited, the target kind included (0025 A15). An edit, a switch off, and a delete never change a temp that already exists; the person ends it from the temps view.

### Out of scope

- Schedules made, changed, or run by any agent, a team lead or the CEO included (0025/FR-014). (Lifted for CEO and team lead agents by 0035.)
- More than one temp per run, or a second temp while the last one has not ended (stacking).
- An objective that changes per run, such as variables, dates, or the result of the last run in the text.
- Any change of the temp cap, the idle limit, their defaults, or their ranges.
- A new temp under the CEO, as a CEO or team lead, or without a parent (A1).
- A temp from an agent template, with office additions, granted secrets, or a project (A2). The owner decided this: a scheduled temp gets no project, no office additions, and no secrets.
- A time limit for each scheduled temp. The owner decided this: a runaway temp is bounded by the temp cap, the idle limit, and the token cap, and its schedule stays blocked until the person ends it (0034/FR-003).
- Waking, starting, or holding the parent for a run (A7), and ending a temp from a schedule.
- Retries, catch-up runs, and late runs (0025 A1, A4).

### Notes from Deviations

- **Run's temp is its own store write.** The temp of a run is recorded on the run and on the schedule by a separate write (`record_run_temp`), not inside the write that settles the run.
- **Second hold check.** The hold is checked again right before the create request, not inside the create handler just before the insert (0034/FR-004).
- **Objective through the directive queue.** The objective is queued as a directive of the schedule, so a new-temp run settles `waiting` and then `submitted`. A hold that arrives before the first typing gives `refused`, not `withdrawn`.
- **A CLI that does not start.** The run is `failed` with "the CLI did not start: <reason>", and the existing temp watcher ends the temp (0034/FR-005).
- **Creator label on the wire.** `creator_label` is always in the JSON of a temp: `null` for a temp that a person or an agent made.
- **Missing temp field in a save.** A required new-temp field that is missing from a save is a plain invalid answer, without a list of fields. A field that is present and breaks a rule is named with its rule (0034/FR-001).
- **Reversed by 0063: a run whose temp was being created at a server stop (2026-12-13).** The 0034 edge case on a server that stops without a clean stop while a run creates its temp stays true for a run that still created its temp: the run is `failed` with the reason that the server stopped. It no longer holds for a run whose objective waited as a kept entry: that run stays `waiting`, and the later runs are skipped as "previous run still waiting" (0025/FR-008) and as "previous temp still exists" (0034/FR-003) until the entry settles (0063/FR-001, 0063/A6). The archived edge case stays as history.
- **Proof limits.** The QA report of change 0034 lists what is not proven: no run with a real CLI, 5 days of runs on a fake clock, 10 schedules due together with own worktree off, the desktop checked against the mock core only, and the persistence of 5 restarts proved by reopen tests.

## Change 0035: Agent access to schedules

### Intent

The person sets recurring directives in the schedules view of 0025 and 0034. This change lets the agents that run the work, the CEO and the team leads, read, make, edit, switch, and delete schedules for their own subtree, so that a lead can set up its own nightly check without the person opening the view. The person can tell an agent's schedule from their own, learns of each agent change, and can stop all agent schedules with one setting. It lifts the rule of 0025/FR-014 that only the person changes schedules, for CEO and team lead agents only.

### Requirements

- **0035/FR-001** (US1): THE SYSTEM SHALL let an agent whose role is CEO or team lead read the schedules of its own subtree with the version of each, and make, edit, switch off, and delete subtree schedules, a review schedule (0101/FR-010) excepted, which it only reads, and switch on an agent-made subtree schedule that is not office-off, on its own connection, under the rules of 0025 and 0034 and the limits of FR-003 and FR-004, without the confirmation of a delete that the person gets. (modified by 0101)
- **0035/FR-002** (US1, US2): IF an agent whose role is member, or that has no role, asks to read or change schedules, or IF any agent asks while the agent switch is off, or IF a schedule agent asks while it or the office is on hold, or beyond the rate limit of FR-004, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason in its answer, record the refusal (0002/FR-009), and change no schedule.
- **0035/FR-003** (US1): IF a schedule agent makes or edits a schedule whose target is not a descendant of the agent, or is the agent itself, or whose new-temp parent is neither the agent nor a team lead in its subtree, THEN THE SYSTEM SHALL keep nothing and name the rule; AND IF a schedule agent asks to edit, switch, or delete a schedule that is not a subtree schedule, or asks to switch on a schedule of the person or an office-off schedule, or asks to edit, switch, or delete a review schedule (0101/FR-010), THEN THE SYSTEM SHALL refuse the request with that reason and record the refusal; a name never decides ownership; and a schedule with the off reason "imported" (0061/FR-007) counts as an office-off schedule in every rule of 0025 and 0035 until the person switches it on. (modified by 0061, 0101)
- **0035/FR-004** (US1): IF a schedule change by an agent would give the agent more agent-made schedules than the cap per agent, or would exceed the rate limit for schedule changes, or would break the schedule cap of 0025/FR-002, THEN THE SYSTEM SHALL keep nothing and refuse with a reason that names the limit and its value; the cap per agent is 10 and the rate limit 10 schedule changes per rolling 60 seconds by default, and the person may change both in the office settings (0007/FR-009), 1 to 50 for the cap.
- **0035/FR-005** (US1): IF a schedule change by an agent names a schedule version older than the current version, or names a schedule that was deleted, THEN THE SYSTEM SHALL refuse it with the reason that the schedule changed or was deleted, and tell the agent in its answer.
- **0035/FR-006** (US1, US2): THE SYSTEM SHALL record the maker and the last changer on each schedule and show both as text in the schedules view and the history, and SHALL show each agent change in every open window within 2 seconds.
- **0035/FR-007** (US1, US2): WHEN the office keeps a schedule change by an agent, THE SYSTEM SHALL record it in the action record with the agent as actor, the schedule's name and id, the kind of change, the names of the fields that changed, and the time, show it in the agent's details and in the history of the schedule, and add one notification for the person that names the agent, the schedule, and the change, and no Needs you item.
- **0035/FR-008** (US2): THE SYSTEM SHALL give the person an office setting "Agents may manage schedules", on by default; WHEN the person switches it off, THE SYSTEM SHALL refuse every agent request about schedules with that reason, switch off every agent-made schedule that is on with the off reason, and notify once per schedule, and leave every schedule of the person as it is; WHEN the person switches it on, THE SYSTEM SHALL switch no schedule on, and the schedules stay off until the person switches each on.
- **0035/FR-009** (US3): WHEN a run of an agent-made schedule is due, THE SYSTEM SHALL check again that its maker exists, is a CEO or team lead, and is not on hold, that the agent switch is on, and that the target, or the new-temp parent, is still in the maker's own subtree; IF the maker is on hold THEN THE SYSTEM SHALL refuse the run with the hold as reason; IF any other check fails THEN THE SYSTEM SHALL make no run, switch the schedule off with that reason (the schedule is then office-off), and notify the person once; for a new-temp schedule the check covers the parent and the template (the command and the folder), each judged by the rules of the make; the worktree choice is not judged, because the make sets no rule for it; a schedule of the person has no such check, because the person is its maker and an edit by an agent is checked at the edit (FR-010).
- **0035/FR-010** (US2): WHEN a schedule agent edits the target or the directive text of a schedule of the person that is on, THE SYSTEM SHALL switch it off with the reason that an agent changed it, notify the person once, and keep it off until the person switches it on; an edit of any other field SHALL leave the switch as it was.

This change modified: 0025/FR-014 (final text above under Change 0025), 0002/FR-008, 0007/FR-007, 0007/FR-009, and 0001/FR-011. The final text of each is under the change that owns the id, in the file of its capability. In short:

- **0025/FR-014** (as modified by 0034) (US1): THE SYSTEM SHALL let the person, through the desktop app, make, edit, switch, run, or delete any schedule and change the schedule cap; and a CEO or team lead agent may read schedules and make, edit, switch, and delete subtree schedules, within the rules of 0035; only the person switches on a schedule of the person or an office-off schedule; Run now stays for the person only; and IF any other agent asks for any of these actions, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, and record the refusal as 0002/FR-009 requires.
- **0002/FR-008** (as modified by 0014, 0015, 0026, and 0030) (US1): adds that a CEO or team lead agent reads schedules and makes, edits, switches, and deletes schedules of its own subtree (0035/FR-001).
- **0007/FR-007** and **0007/FR-009** (as modified by 0026 and 0030) (US1): the rate-limit table gains a row, schedule changes by one agent (`limit_schedule_changes_per_agent`, 10 per rolling 60 seconds), and a setting for the cap of agent-made schedules per agent (`limit_schedules_per_agent`); each kept schedule change counts as one agent-made action, a read as none.
- **0001/FR-011** (US1) adds each schedule change by an agent to the action record, shown in the agent's details.

### Preserved behaviors

- **0035/PB-1:** Schedules of the person work as before in every part: the repeats, the missed-run rule, the holds, the overlap skip, the notifications, the history, and the new-temp target (0025/FR-001 to FR-013, 0034).
- **0035/PB-2:** A run of an agent-made schedule is a run as 0025 and 0034 define it: the schedule is the sender, a directive reaches the target's queue under 0012, and the limit "directives sent to one target agent" applies as before.
- **0035/PB-3:** The tree rules, holds, and rate limits of 0002 and 0007 stay as before for every other action; the agent panel, the Needs-you queue, and the board stay as before.
- **0035/PB-5:** A schedule that no agent changed stays exactly as before, and the person's own edit, switch, delete, and Run now work on every schedule whoever changed it last.
- **0035/PB-4:** An agent schedule request types nothing into any terminal and sets no task text; the office sends no office data outside the machine (0001/FR-005).

### Terms

Terms that this change defines. The other terms are as in 0025 and 0034.

| Term | Meaning |
|---|---|
| Schedule, run, target, repeat, history, schedule cap | As defined in 0025 and 0034. |
| Role, CEO, team lead, member, descendant | As defined in 0002/FR-001. |
| Schedule agent | An agent whose role is CEO or team lead. Only a schedule agent may read or change schedules. |
| Own subtree | The descendants of a schedule agent in the tree of 0002; for the CEO, every agent except itself. A schedule agent is not in its own subtree. |
| Maker | Who made a schedule: the person, or a schedule agent. The office keeps the agent's id, which decides every check of ownership, and the name it had at the make, which is shown as text. A later rename of the agent changes neither the id nor the shown name; a name that another agent takes later never gives that agent the schedule. A schedule made before this change has the person as maker. |
| Agent-made schedule | A schedule whose maker is a schedule agent. |
| Subtree schedule | A schedule whose target is in the agent's own subtree, or whose new-temp parent is the agent itself or in its own subtree, and whose maker is the person, the agent itself, or an agent in its own subtree. A schedule made by an agent above or beside the asking agent is not a subtree schedule, even when its target is in the subtree. |
| Last changer | Who made the last change of a schedule: the person, a schedule agent by its id and the name it had at the change, or the office. A schedule that no agent changed shows the person. |
| Schedule change | A make, an edit, a switch on or off, or a delete of a schedule by an agent. A read is not a schedule change. |
| Schedule version | A number that the office keeps for each schedule. It rises by one with each kept change by a window, an agent, or the office (a switch off under FR-008 or FR-009), and a run does not raise it. A read gives the version of each schedule. |
| Office-off | The state of an agent-made schedule that the office switched off under FR-008 or FR-009, or that the person switched off. Only the person switches it on. |
| Agent switch | The office setting "Agents may manage schedules". |

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Schedule (extends 0025 and 0034) | One recurring job. | adds: maker, last changer, version | The maker and the last changer are the person, an agent by id (shown by the name it had), or the office. |
| Office settings (extends 0007 and 0025) | The person's limits. | adds: Agents may manage schedules; cap per agent; schedule changes per 60 seconds | One value each per office. |

### Success criteria

- **0035/SC-001:** A schedule agent reads schedules and makes an on schedule, edits, switches off, and deletes 1 schedule each: 4 of 4 changes are kept under the rules of the person, show in an open window within 2 seconds with the agent as maker, add 4 notifications and 0 Needs you items, and type 0 inputs in any terminal.
- **0035/SC-002:** 5 of 5 requests of a member agent and 2 of 2 of an agent without a role are refused with the reason and recorded; 0 schedules change.
- **0035/SC-003:** 6 of 6 invalid makes by a lead are refused with the rule named and 0 schedules kept: a target outside the subtree, the agent itself, a new-temp parent outside the subtree, the 11th agent-made schedule, a schedule beyond the schedule cap, and the 11th change within 60 seconds.
- **0035/SC-004:** 5 of 5 requests to change a schedule that is not a subtree schedule (a target outside the subtree, or a maker above or beside the asking agent) are refused with the reason and recorded; in 20 trials with an older version, 20 of 20 are refused and 0 schedules are lost or doubled.
- **0035/SC-005:** With the agent switch off, 5 of 5 agent requests are refused with the reason, every agent-made schedule that was on is off within 2 seconds with 1 notification each, and 0 runs are made; switching it on switches 0 schedules on; 5 of 5 requests of an agent to switch on an office-off schedule or a schedule of the person are refused, and a rename of an agent that takes another agent's old name gives it 0 of the old agent's schedules.
- **0035/SC-006:** For 5 agent-made schedules, a hold on the maker gives 5 of 5 refused runs with the hold as reason, and a delete of the maker, or a change of its role, or a move of the target out of its subtree switches the schedule off within 2 seconds with 1 notification, 0 runs made.
- **0035/SC-009:** A lead edits 5 schedules of the person in its subtree, 3 by the target or the text and 2 by another field: within 2 seconds each shows the person as maker and the lead as last changer, 5 history entries and 5 notifications are added, the 3 are off with the reason that an agent changed them and the 2 keep their switch, 0 Needs you items are added, and 5 of 5 requests of the lead to switch a schedule of the person on are refused.
- **0035/SC-007:** Each of the 5 agent changes is in the action record with the agent, the schedule, the kind, and the time, and shows in the agent's details.
- **0035/SC-008:** The tests of 0025, 0034, 0002, and 0007 pass unchanged except for the modified requirements (PB-1 to PB-3).

### Assumptions

- **0035/A1:** Scope is the own subtree, so a schedule gives a lead no reach beyond what 0002/FR-008 already lets it do by a directive now. A lead cannot target itself, as it cannot send itself a directive.
- **0035/A2:** An agent changes only subtree schedules. The owner decided on 2026-12-03 that a lead may change schedules that the person made for its subtree, so a lead can keep a recurring job up to date; the controls are the last changer shown, the history, the notification, and FR-010. A schedule that an agent above or beside the lead made stays out of reach, so a lead cannot undo the work of a lead above it.
- **0035/A3:** The first run of an agent-made schedule does not wait for the person (owner decision of 2026-12-03). The controls are the notification at the make, the cap and rate limit, the agent switch, and the person's own switch off. Only the person switches on an office-off schedule, because the office switched it off for a reason the person should read. Only the person switches on a schedule of the person, so an edit by a lead of the target or text of a schedule that is on (FR-010) needs the person to switch it on again; an agent-made schedule needs no such step.
- **0035/A4:** Agent makes use the same repeats as the person; the shortest repeat is every hour (0025/FR-001), so a lead cannot make a fast loop. The 10 schedules per agent is enough for a lead's nightly, weekly, and hourly checks.
- **0035/A5:** The agent switch is on by default, as 0030 gives the board; the person can switch it off at any time.
- **0035/A6:** The notification for each agent change is bounded by the rate limit of 10 per 60 seconds; the person accepts it as the price of seeing every change.
- **0035/A7:** A run of an agent-made schedule uses the schedule as sender, not the maker, so the directive limits of 0007 count the target as before (0025 A4, A11) and a lead does not need to be running when the run happens.
- **0035/A9:** An edit of the repeat, the name, or the switch of a schedule of the person by a lead leaves the schedule on, because the job and its directive are the person's; the person sees each edit in the history and the notification.
- **0035/A8:** The role and the subtree are judged at each request and at each run, so a later change of the tree takes effect without the person editing the schedule.

### Out of scope

- Schedule access for a member agent or an agent without a role.
- An agent that changes a schedule that is not a subtree schedule, for example one made by an agent above or beside it (A2).
- An agent that uses Run now, or changes the schedule cap or the limits.
- Catch-up and retry of missed runs, new repeats, conditions on a run, and one schedule for many targets (0025 Out of scope stays).
- A history of changes per schedule beyond the action record.

### Notes from Deviations

- **Wider than the wording.** An agent edit of the parent or the template of a new-temp schedule of the person switches it off like an edit of the target (0035/FR-010).
- **The person's switch-off is its own reason.** It is office-off, and an edit by the person that leaves the schedule off keeps it.
- **No agent delete of an office-off schedule.** The request is refused with the reason and the advice to ask the person.
- **A change without a version.** An agent change of an existing schedule without a version is refused; the person's window sends its version, and an absent version from the person is accepted.
- **Success criteria that the QA report marks PARTIAL or GAP.** See [qa-report.md](../../changes/archive/0035-agent-schedules/qa-report.md): the real desktop is not run, and several failure paths have no test.
- **A temp made by a schedule before the maker was kept (0035/FR-006).** The office keeps the maker's name on a temp only from the change that added it. A temp from before it has no name, so its creator text reads "made by the person", also when an agent made the schedule. The name of that agent was not stored and cannot be found again.
- **An edit that changes nothing (0025/FR-001, 0035/FR-006).** An edit, by the person as by an agent, that leaves every field as it was keeps no new version, writes no entry in the action record or the history, and sends no change notice.
- **User stories, edge cases, the user experience, and the Clarifications** are in the archived spec.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0025-scheduled-directives - 2026-11-26
- 0034-scheduled-temp - 2026-12-03
- 0035-agent-schedules - 2026-12-05
- 0061-office-backup-restore - 2026-12-17 - modified 0025/FR-013 and 0035/FR-003; the change itself is folded into [Server and terminal](../server-and-terminal/SPEC.md)
- 0101-memory-tab-checks - 2026-12-27 - modified 0025/FR-014, 0035/FR-001, and 0035/FR-003; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
