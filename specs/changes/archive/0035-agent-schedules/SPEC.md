---
status: shipped
shape: full
capability: scheduled-directives
plan: specs/changes/archive/0035-agent-schedules/PLAN.md
supersedes: 0025/FR-014 (as modified by 0034), 0002/FR-008 (as modified by 0014, 0015, 0026, and 0030), 0007/FR-007 and 0007/FR-009 (as modified by 0026 and 0030), 0001/FR-011 (as modified by 0030)
---

# 0035: Agent access to schedules

## Intent

The person sets recurring directives in the schedules view of 0025 and 0034. This change lets the agents that run the work, the CEO and the team leads, read, make, edit, switch, and delete schedules for their own subtree, so that a lead can set up its own nightly check without the person opening the view. The person can tell an agent's schedule from their own, learns of each agent change, and can stop all agent schedules with one setting.

## Context

- The owner decided in 0025 (FR-014) that only the person changes schedules. This change lifts that rule for CEO and team lead agents only. The owner approved it on 2026-12-03, with the answers in Clarifications.
- This change depends on 0025 and 0034 (schedules, runs, holds, notifications), on 0002 (roles, the tree, the refusal of an agent request), on 0007 (holds, rate limits), on 0020 (temps), and on 0001 (the action record). It follows the pattern of 0030 (board agent access): the same roles, refusal, conflict rule, and rate-limit setting.
- A schedule keeps acting after its maker stops. That is the reason for the limits in FR-003 to FR-008.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term                                                 | Meaning                                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Schedule, run, target, repeat, history, schedule cap | As defined in 0025 and 0034.                                                                                                                                                                                                                                                                                                                                                                          |
| Role, CEO, team lead, member, descendant             | As defined in 0002/FR-001.                                                                                                                                                                                                                                                                                                                                                                            |
| Schedule agent                                       | An agent whose role is CEO or team lead. Only a schedule agent may read or change schedules.                                                                                                                                                                                                                                                                                                          |
| Own subtree                                          | The descendants of a schedule agent in the tree of 0002; for the CEO, every agent except itself. A schedule agent is not in its own subtree.                                                                                                                                                                                                                                                          |
| Maker                                                | Who made a schedule: the person, or a schedule agent. The office keeps the agent's id, which decides every check of ownership, and the name it had at the make, which is shown as text. A later rename of the agent changes neither the id nor the shown name; a name that another agent takes later never gives that agent the schedule. A schedule made before this change has the person as maker. |
| Agent-made schedule                                  | A schedule whose maker is a schedule agent.                                                                                                                                                                                                                                                                                                                                                           |
| Subtree schedule                                     | A schedule whose target is in the agent's own subtree, or whose new-temp parent is the agent itself or in its own subtree, and whose maker is the person, the agent itself, or an agent in its own subtree. A schedule made by an agent above or beside the asking agent is not a subtree schedule, even when its target is in the subtree.                                                           |
| Last changer                                         | Who made the last change of a schedule: the person, a schedule agent by its id and the name it had at the change, or the office. A schedule that no agent changed shows the person.                                                                                                                                                                                                                   |
| Schedule change                                      | A make, an edit, a switch on or off, or a delete of a schedule by an agent. A read is not a schedule change.                                                                                                                                                                                                                                                                                          |
| Schedule version                                     | A number that the office keeps for each schedule. It rises by one with each kept change by a window, an agent, or the office (a switch off under FR-008 or FR-009), and a run does not raise it. A read gives the version of each schedule.                                                                                                                                                           |
| Office-off                                           | The state of an agent-made schedule that the office switched off under FR-008 or FR-009, or that the person switched off. Only the person switches it on.                                                                                                                                                                                                                                             |
| Agent switch                                         | The office setting "Agents may manage schedules".                                                                                                                                                                                                                                                                                                                                                     |

## Data flow and trust boundary

- **Boundary:** the connection of an agent (0002), whose role and place in the tree the office knows. The person's connection stays as in 0025.
- **Into the office:** from a schedule agent, a request to read schedules or to make a schedule change, with the schedule version that the agent read. The office checks the agent switch, the role, the hold, the rate limit, the scope, the version, the caps, and every field when it receives the request, and checks scope, holds, and maker again at each run (FR-009).
- **Out of the office:** to a schedule agent, the schedules of its subtree with their versions; to the person, each agent change in the schedules view, in a notification, and in the action record.
- **Threats and controls:**

  | Threat                                                                                                                    | Control                                                                                                                                                                                                                                 |
  | ------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
  | A member agent, or an agent without a role, makes a schedule.                                                             | Refused with the reason and recorded (FR-002).                                                                                                                                                                                          |
  | A lead schedules work for an agent outside its subtree, or for itself, and so gains reach it does not have (0002/FR-008). | The target of an agent-made schedule is a descendant, checked at the make, at each edit, and at each run (FR-003, FR-009).                                                                                                              |
  | A lead floods the office with schedules, or loops over changes.                                                           | A cap of schedules per agent and a rate limit for schedule changes (FR-004).                                                                                                                                                            |
  | An agent changes or deletes a schedule outside its reach, to hide or take over a job.                                     | An agent changes only subtree schedules (FR-003).                                                                                                                                                                                       |
  | A lead edits a schedule of the person so that it sends something the person did not choose.                               | The person is told and sees the lead as last changer (FR-006, FR-007); an edit of the target or the text takes the schedule off until the person switches it on (FR-010); an agent never switches a schedule of the person on (FR-003). |
  | A schedule keeps running after its maker is held, deleted, or no longer a schedule agent.                                 | The schedule is refused or switched off as FR-009 states.                                                                                                                                                                               |
  | The person cannot tell an agent's schedule from their own, or misses an agent change.                                     | The maker shows on each schedule; each agent change is recorded and notified (FR-006, FR-007).                                                                                                                                          |
  | The person wants all agent schedules to stop at once.                                                                     | The agent switch (FR-008).                                                                                                                                                                                                              |
  | An agent changes a schedule from an old view and overwrites a newer change.                                               | A change that names an older version is refused (FR-005).                                                                                                                                                                               |

## User stories

### US1: A team lead sets up its own recurring directive (Priority: P1)

A team lead L reads the schedules of its subtree, makes a nightly schedule that sends "run the full test suite and report" to its member M, and switches it on. The person sees it in the schedules view with L as maker, gets one notification, and the schedule runs as any other. A member agent that asks to make a schedule is refused.

**Why this priority:** it is the owner's wish for the lead role, and it is the whole value of the change.

**Independent test:** with a team lead L and its member M, L makes a daily schedule for M that is on. Within 2 seconds the person's view shows it on with L as maker, 1 notification is added, 0 Needs you items. At its due time the directive reaches M as for any schedule, with the run recorded. M asks to make a schedule: refused with the reason, 1 refusal recorded.

**Scenarios:**

1. Given a schedule agent, When it asks for schedules, Then it gets every schedule whose target, or whose parent for a new-temp schedule, is in its own subtree, with the fields, the maker, the version, the next due time, and the last result.
2. Given a schedule agent, When it makes a schedule for a descendant, or for a new temp whose parent is itself or a team lead in its subtree, Then the office applies the rules of 0025 and 0034 as for the person, with the limits of FR-004, and shows it in every open window within 2 seconds with the agent as maker.
3. Given a subtree schedule, whoever made it, When a schedule agent edits, switches off, or deletes it with the version it read, Then the office applies the change under the same rules as for the person; a delete needs no confirmation; the agent may also switch on an agent-made schedule that is not office-off.
4. Given a schedule that is not a subtree schedule, or a request to switch on a schedule of the person or an office-off schedule, When a schedule agent asks, Then the office refuses it with the reason, and records the refusal.
5. Given a member agent, an agent without a role, or any agent while the agent switch is off, When it asks to read or change schedules, Then the office refuses it with the reason and records the refusal.
6. Given a target outside the agent's own subtree, or the agent itself, When the agent makes or edits a schedule, Then the office keeps nothing and names the rule.

### US2: The person sees and controls what agents schedule (Priority: P1)

The person opens the schedules view and sees which schedules an agent made and which an agent changed last, can edit, switch, or delete any of them, and can switch off agent scheduling with one setting.

**Why this priority:** schedules act later and out of sight, so the person needs the control in the same release.

**Independent test:** L makes 3 schedules. The view shows each with L as maker; the person deletes 1, and switches the agent switch off: the other 2 show off with the reason that the agent switch is off, and L's next request is refused with that reason. L then edits a schedule of the person: the view shows the person as maker and L as last changer, the history lists the edit, and 1 notification is added.

**Scenarios:**

1. Given an agent-made schedule, When the person looks at it, Then the view shows the maker's name as text.
2. Given the person edits or deletes an agent-made schedule, When the office keeps it, Then it applies as for the person's own, and the maker stays.
3. Given the person switches the agent switch off, When the office keeps it, Then every agent-made schedule is switched off with the off reason, each is notified once as one notification, and no run of one is made; schedules are kept, not deleted.
4. Given the person switches the agent switch on again, When the office keeps it, Then office-off schedules stay off until the person switches each on, an agent cannot switch them on, and agents may ask again.
5. Given a lead edits a schedule of the person, When the office keeps it, Then the view shows the person as maker and the lead's name as last changer, the history lists the change with the lead, the kind, the time, and the names of the fields that changed, and one notification names the agent, the schedule, and the change.
6. Given that edit changes the target or the directive text of a schedule of the person that is on, When the office keeps it, Then the schedule is off with the reason that an agent changed it, and stays off until the person switches it on; an edit of another field leaves the switch as it was.

### US3: A schedule stops when its maker no longer may act (Priority: P2)

A lead is deleted, put on hold, or demoted. Its schedules do not keep sending directives it could no longer send.

**Why this priority:** it closes the gap between the time of the make and the time of the run.

**Independent test:** L has 2 schedules on. The person puts L on hold: the next run of each is refused with the hold as reason. The person deletes L: both schedules switch off within 2 seconds with one notification each.

**Scenarios:**

1. Given an agent-made schedule whose maker is on hold, When a run is due, Then the office refuses the run with the hold as reason, as 0025/FR-007 does for a hold.
2. Given the maker is deleted, or its role is no longer CEO or team lead, or its target is no longer in the maker's subtree, When the office finds it, Then it switches the schedule off with that reason and notifies the person once.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL let an agent whose role is CEO or team lead read the schedules of its own subtree with the version of each, and make, edit, switch off, and delete subtree schedules, and switch on an agent-made subtree schedule that is not office-off, on its own connection, under the rules of 0025 and 0034 and the limits of FR-003 and FR-004, without the confirmation of a delete that the person gets.
- **FR-002** (US1, US2): IF an agent whose role is member, or that has no role, asks to read or change schedules, or IF any agent asks while the agent switch is off, or IF a schedule agent asks while it or the office is on hold, or beyond the rate limit of FR-004, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason in its answer, record the refusal (0002/FR-009), and change no schedule.
- **FR-003** (US1): IF a schedule agent makes or edits a schedule whose target is not a descendant of the agent, or is the agent itself, or whose new-temp parent is neither the agent nor a team lead in its subtree, THEN THE SYSTEM SHALL keep nothing and name the rule; AND IF a schedule agent asks to edit, switch, or delete a schedule that is not a subtree schedule, or asks to switch on a schedule of the person or an office-off schedule, THEN THE SYSTEM SHALL refuse the request with that reason and record the refusal; a name never decides ownership.
- **FR-004** (US1): IF a schedule change by an agent would give the agent more agent-made schedules than the cap per agent, or would exceed the rate limit for schedule changes, or would break the schedule cap of 0025/FR-002, THEN THE SYSTEM SHALL keep nothing and refuse with a reason that names the limit and its value; the cap per agent is 10 and the rate limit 10 schedule changes per rolling 60 seconds by default, and the person may change both in the office settings (0007/FR-009), 1 to 50 for the cap.
- **FR-005** (US1): IF a schedule change by an agent names a schedule version older than the current version, or names a schedule that was deleted, THEN THE SYSTEM SHALL refuse it with the reason that the schedule changed or was deleted, and tell the agent in its answer.
- **FR-006** (US1, US2): THE SYSTEM SHALL record the maker and the last changer on each schedule and show both as text in the schedules view and the history, and SHALL show each agent change in every open window within 2 seconds.
- **FR-007** (US1, US2): WHEN the office keeps a schedule change by an agent, THE SYSTEM SHALL record it in the action record with the agent as actor, the schedule's name and id, the kind of change, the names of the fields that changed, and the time, show it in the agent's details and in the history of the schedule, and add one notification for the person that names the agent, the schedule, and the change, and no Needs you item.
- **FR-008** (US2): THE SYSTEM SHALL give the person an office setting "Agents may manage schedules", on by default; WHEN the person switches it off, THE SYSTEM SHALL refuse every agent request about schedules with that reason, switch off every agent-made schedule that is on with the off reason, and notify once per schedule, and leave every schedule of the person as it is; WHEN the person switches it on, THE SYSTEM SHALL switch no schedule on, and the schedules stay off until the person switches each on.
- **FR-009** (US3): WHEN a run of an agent-made schedule is due, THE SYSTEM SHALL check again that its maker exists, is a CEO or team lead, and is not on hold, that the agent switch is on, and that the target, or the new-temp parent, is still in the maker's own subtree; IF the maker is on hold THEN THE SYSTEM SHALL refuse the run with the hold as reason; IF any other check fails THEN THE SYSTEM SHALL make no run, switch the schedule off with that reason (the schedule is then office-off), and notify the person once; for a new-temp schedule the check covers the parent and the template (the command, the folder, and the worktree choice), each judged by the rules of the make; a schedule of the person has no such check, because the person is its maker and an edit by an agent is checked at the edit (FR-010).
- **FR-010** (US2): WHEN a schedule agent edits the target or the directive text of a schedule of the person that is on, THE SYSTEM SHALL switch it off with the reason that an agent changed it, notify the person once, and keep it off until the person switches it on; an edit of any other field SHALL leave the switch as it was.

### MODIFIED

- **0025/FR-014** (as modified by 0034) (US1): THE SYSTEM SHALL let the person, through the desktop app, make, edit, switch, run, or delete any schedule and change the schedule cap; and a CEO or team lead agent may read schedules and make, edit, switch, and delete subtree schedules, within the rules of 0035; only the person switches on a schedule of the person or an office-off schedule; Run now stays for the person only; and IF any other agent asks for any of these actions, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, and record the refusal as 0002/FR-009 requires.
- **0002/FR-008** (as modified by 0014, 0015, 0026, and 0030) (US1): adds that a CEO or team lead agent reads schedules and makes, edits, switches, and deletes schedules of its own subtree (0035/FR-001).
- **0007/FR-007** and **0007/FR-009** (as modified by 0026 and 0030) (US1): the rate-limit table gains a row, schedule changes by one agent (`limit_schedule_changes_per_agent`, 10 per rolling 60 seconds), and a setting for the cap of agent-made schedules per agent (`limit_schedules_per_agent`); each kept schedule change counts as one agent-made action, a read as none.
- **0001/FR-011** (US1) adds each schedule change by an agent to the action record, shown in the agent's details.

### PRESERVED

- **PB-1:** Schedules of the person work as before in every part: the repeats, the missed-run rule, the holds, the overlap skip, the notifications, the history, and the new-temp target (0025/FR-001 to FR-013, 0034).
- **PB-2:** A run of an agent-made schedule is a run as 0025 and 0034 define it: the schedule is the sender, a directive reaches the target's queue under 0012, and the limit "directives sent to one target agent" applies as before.
- **PB-3:** The tree rules, holds, and rate limits of 0002 and 0007 stay as before for every other action; the agent panel, the Needs-you queue, and the board stay as before.
- **PB-5:** A schedule that no agent changed stays exactly as before, and the person's own edit, switch, delete, and Run now work on every schedule whoever changed it last.
- **PB-4:** An agent schedule request types nothing into any terminal and sets no task text; the office sends no office data outside the machine (0001/FR-005).

## User experience

**Flow (a lead makes a schedule):** the lead asks the office. The person's open window shows the schedule in the list within 2 seconds, with the lead's name as maker and the notification in the notification list. No focus moves and no announcement interrupts a screen reader.

**Visible states:**

| State                                              | What the person sees                                                        | Covered by     |
| -------------------------------------------------- | --------------------------------------------------------------------------- | -------------- |
| Made by an agent                                   | The maker's name as text on the schedule and in the history.                | FR-006         |
| Switched off by the agent switch or a failed check | The off reason as text, one notification.                                   | FR-008, FR-009 |
| Agent switch off                                   | The setting shows off with a line that says agents cannot manage schedules. | FR-008         |

**Design:** plain text, no new visual style. **Accessibility:** the maker and the reason are text in each schedule's accessible description, never color or an icon alone; the setting is reachable by keyboard.

## Key entities

| Entity                                  | Represents           | Key attributes                                                                    | Identity and relationships                                                                               |
| --------------------------------------- | -------------------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Schedule (extends 0025 and 0034)        | One recurring job.   | adds: maker, last changer, version                                                | The maker and the last changer are the person, an agent by id (shown by the name it had), or the office. |
| Office settings (extends 0007 and 0025) | The person's limits. | adds: Agents may manage schedules; cap per agent; schedule changes per 60 seconds | One value each per office.                                                                               |

## Success criteria

- **SC-001:** A schedule agent reads schedules and makes an on schedule, edits, switches off, and deletes 1 schedule each: 4 of 4 changes are kept under the rules of the person, show in an open window within 2 seconds with the agent as maker, add 4 notifications and 0 Needs you items, and type 0 inputs in any terminal.
- **SC-002:** 5 of 5 requests of a member agent and 2 of 2 of an agent without a role are refused with the reason and recorded; 0 schedules change.
- **SC-003:** 6 of 6 invalid makes by a lead are refused with the rule named and 0 schedules kept: a target outside the subtree, the agent itself, a new-temp parent outside the subtree, the 11th agent-made schedule, a schedule beyond the schedule cap, and the 11th change within 60 seconds.
- **SC-004:** 5 of 5 requests to change a schedule that is not a subtree schedule (a target outside the subtree, or a maker above or beside the asking agent) are refused with the reason and recorded; in 20 trials with an older version, 20 of 20 are refused and 0 schedules are lost or doubled.
- **SC-005:** With the agent switch off, 5 of 5 agent requests are refused with the reason, every agent-made schedule that was on is off within 2 seconds with 1 notification each, and 0 runs are made; switching it on switches 0 schedules on; 5 of 5 requests of an agent to switch on an office-off schedule or a schedule of the person are refused, and a rename of an agent that takes another agent's old name gives it 0 of the old agent's schedules.
- **SC-006:** For 5 agent-made schedules, a hold on the maker gives 5 of 5 refused runs with the hold as reason, and a delete of the maker, or a change of its role, or a move of the target out of its subtree switches the schedule off within 2 seconds with 1 notification, 0 runs made.
- **SC-009:** A lead edits 5 schedules of the person in its subtree, 3 by the target or the text and 2 by another field: within 2 seconds each shows the person as maker and the lead as last changer, 5 history entries and 5 notifications are added, the 3 are off with the reason that an agent changed them and the 2 keep their switch, 0 Needs you items are added, and 5 of 5 requests of the lead to switch a schedule of the person on are refused.
- **SC-007:** Each of the 5 agent changes is in the action record with the agent, the schedule, the kind, and the time, and shows in the agent's details.
- **SC-008:** The tests of 0025, 0034, 0002, and 0007 pass unchanged except for the modified requirements (PB-1 to PB-3).

## Edge cases

| Case                                                                                 | Kind         | Required behavior                                                                                                         |
| ------------------------------------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------------------- |
| A lead is demoted to member, then asks.                                              | Unauthorized | Refused as FR-002; its schedules switch off (FR-009).                                                                     |
| A lead moves a target out of its own subtree by a tree change.                       | Boundary     | The next run makes no run and the schedule switches off with the reason (FR-009).                                         |
| A lead and the person edit the same schedule at once.                                | Concurrent   | The first change kept wins; the other gets the version refusal (FR-005).                                                  |
| The person edits an agent-made schedule.                                             | Boundary     | Kept; the maker stays; the agent's later change names the new version.                                                    |
| A lead edits the target of a schedule of the person to an agent outside its subtree. | Unauthorized | Nothing kept; the rule is named (FR-003).                                                                                 |
| A lead and the person edit a schedule of the person at once.                         | Concurrent   | The first change kept wins; the other gets the version refusal (FR-005); the person's own window shows what it displayed. |
| The lead that changed a schedule of the person is deleted.                           | Boundary     | The schedule stays as it is, with the person as maker and the name the lead had as last changer; nothing switches off.    |
| A lead switches off a schedule of the person.                                        | Boundary     | Kept; the person switches it on again; the lead cannot.                                                                   |
| The maker is renamed or deleted.                                                     | Boundary     | The schedule keeps the name it had at the make; a delete switches it off (FR-009).                                        |
| A lead reads schedules many times.                                                   | Boundary     | Reads are not counted (FR-004).                                                                                           |
| A schedule agent makes a schedule whose target is on hold.                           | Failure      | Kept; each run is refused with the hold as 0025/FR-007 says.                                                              |
| Agent scheduling is off, then on.                                                    | Boundary     | Schedules stay off until the person switches them on (FR-008).                                                            |

## Assumptions

- **A1:** Scope is the own subtree, so a schedule gives a lead no reach beyond what 0002/FR-008 already lets it do by a directive now. A lead cannot target itself, as it cannot send itself a directive.
- **A2:** An agent changes only subtree schedules. The owner decided on 2026-12-03 that a lead may change schedules that the person made for its subtree, so a lead can keep a recurring job up to date; the controls are the last changer shown, the history, the notification, and FR-010. A schedule that an agent above or beside the lead made stays out of reach, so a lead cannot undo the work of a lead above it.
- **A3:** The first run of an agent-made schedule does not wait for the person (owner decision of 2026-12-03). The controls are the notification at the make, the cap and rate limit, the agent switch, and the person's own switch off. Only the person switches on an office-off schedule, because the office switched it off for a reason the person should read. Only the person switches on a schedule of the person, so an edit by a lead of the target or text of a schedule that is on (FR-010) needs the person to switch it on again; an agent-made schedule needs no such step.
- **A4:** Agent makes use the same repeats as the person; the shortest repeat is every hour (0025/FR-001), so a lead cannot make a fast loop. The 10 schedules per agent is enough for a lead's nightly, weekly, and hourly checks.
- **A5:** The agent switch is on by default, as 0030 gives the board; the person can switch it off at any time.
- **A6:** The notification for each agent change is bounded by the rate limit of 10 per 60 seconds; the person accepts it as the price of seeing every change.
- **A7:** A run of an agent-made schedule uses the schedule as sender, not the maker, so the directive limits of 0007 count the target as before (0025 A4, A11) and a lead does not need to be running when the run happens.
- **A9:** An edit of the repeat, the name, or the switch of a schedule of the person by a lead leaves the schedule on, because the job and its directive are the person's; the person sees each edit in the history and the notification.
- **A8:** The role and the subtree are judged at each request and at each run, so a later change of the tree takes effect without the person editing the schedule.

## Clarifications

### Session 2026-12-03 (before approval)

- Request: a spec for lead-agent read, make, edit, switch, and delete of schedules within the lead's own subtree, modelled on 0030, with a security section. It lifts the 0025 out-of-scope item.
- Q: May a lead change schedules that the person made for its subtree? -> A: Yes (owner, 2026-12-03). Edits show the lead as last changer, are in the history and the action record, and are notified (A2, FR-006, FR-007).
- Q: When the person switches off an agent-made schedule, may the lead switch it on again? -> A: No (decided in review on 2026-12-04, the owner may overturn). The person's switch-off is a control of A3, and an agent must not undo a human's off, so the schedule is office-off and only the person switches it on. A lead may still switch on its own agent-made schedule that it or another agent switched off.
- Q: May an agent delete a schedule that the office switched off by a policy (any office-off reason)? -> A: No (owner, 2026-12-05). The request is refused with an error that names the reason and tells the agent to ask the person, who can delete the schedule or switch it on. The schedule keeps its slot in the schedule caps until the person acts. An agent may delete a schedule that is off for a broken field.
- Q: Does the first run of an agent-made schedule wait for the person's approval? -> A: No (owner, 2026-12-03; A3). This replaces the review decision that only the person switches agent-made schedules on; the person still switches on an office-off schedule and a schedule of the person that an agent edited by target or text.

## Out of scope

- Schedule access for a member agent or an agent without a role.
- An agent that changes a schedule that is not a subtree schedule, for example one made by an agent above or beside it (A2).
- An agent that uses Run now, or changes the schedule cap or the limits.
- Catch-up and retry of missed runs, new repeats, conditions on a run, and one schedule for many targets (0025 Out of scope stays).
- A history of changes per schedule beyond the action record.

## Deviations

The build matches the requirements above, except in these places. The first four widen a control and none removes one. The QA report lists what is not proven.

- **New-temp parent counts for FR-010.** An agent edit of the parent of a new-temp schedule of the person, and of its command, folder, or worktree choice, also switches the schedule off with the reason that an agent changed it, as an edit of the target does. This stops an agent from moving a schedule of the person to a new place without the person's switch-on (FR-010).
- **Switch-off by the person is its own reason.** The person's switch-off of an agent-made schedule stores the office-off reason "switched off by the person" (migration 0005), and an edit by the person that leaves it off keeps that reason (Clarifications, 2026-12-04).
- **An agent does not delete an office-off schedule.** The request is refused with the reason and the advice to ask the person (Clarifications, 2026-12-05).
- **A change without a version.** An edit, switch, or delete by an agent without a version is refused with that reason. The person's window sends the version it displayed, and an absent version from the person is accepted so that older clients keep working.
- **Settings ranges.** The rate limit for schedule changes takes 1 to 1000 like the other limits, and the cap per agent takes 1 to 50 (FR-004).
