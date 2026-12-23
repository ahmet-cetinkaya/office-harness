---
status: shipped
shape: small
capability: ceo-keep-awake
supersedes: 0088/FR-005, 0003/FR-006, 0003/SC-004
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
---

# 0095: One system notification for a CEO that the office starts again

## Intent

When a kept-awake CEO keeps failing, the person gets a system notification for each failure and one more when the office gives up. 0003/FR-006 asks for one per failure and 0088/FR-005 for one at the end. The owner decided on 2026-12-23: one system notification, when the office gives up, and each failure stays in the notification list.

## Requirements

### MODIFIED

- **0088/FR-005** (US1, US2, US3): WHILE a CEO is kept awake, THE SYSTEM SHALL show its keep-awake state as text in its Details tab and in its row of the Organization view, within 2 seconds of each change and without a reload: "awake", "starting", "starting again in N seconds (short run K of 3)", "stopped by you", "waiting: office on hold" or "waiting: on hold" with the hold's reason, "stopped trying after 3 short runs", or "waiting for you: a process of the last session may still run"; SHALL give each keep-awake start the result text of 0013/FR-006; and SHALL send an OS notification for the CEO's ends and starts only for the cases that FR-002 and FR-003 name, never for a keep-awake start that succeeds: each exit or failure after which the office starts the CEO again by itself, and the one after which it gives up, adds an unread notification to the list and sends no OS notification (0003/FR-006 (d)), EXCEPT that an exit or a failure notifies as for any other agent WHEN the office did not make the start by itself (a keep-awake start or the fallback of 0013/FR-004) and the CLI ended within the check period of that start, or WHEN a hold covered the CEO at that moment. (modified by 0095)
- **0003/FR-006** (in part) (US3): WHEN an agent exits, fails, changes from `working` to `waiting for input`, rings the terminal bell, is put on hold automatically (0007/FR-008), or sends a report for the person (0015/FR-007), THE SYSTEM SHALL notify the user with the agent's name and the event, EXCEPT that (a) while an unread bell notification of that agent exists, a further bell adds none, and while an unread report notification of that agent exists, a further report adds none; (b) for the agent whose terminal is open in the focused desktop app window, an exit, failure, `waiting for input`, or bell event shows in the notification list as read and sends no OS notification, and exception (b) does not apply to the automatic hold or to a report, because the terminal does not show them; (c) an unprompted change to `waiting for input` (0022 Terms) adds no notification and sends no OS notification; and (d) an exit or a failure of a kept-awake CEO that the office starts again by itself, as 0088/FR-005 says, adds its unread notification and sends no OS notification. (modified by 0007, 0015, 0022, 0095)
- **0003/SC-004:** While the desktop app runs, the user gets a notification within 10 seconds after an agent exits, fails, rings the bell, or makes a prompted change to `waiting for input` (that is, within 10 seconds after the quiet period ends), except as 0003/FR-006 (a) to (d) say. (modified by 0022, 0095)

### PRESERVED

- **0095/PB-1:** An exit or a failure of any agent that is not a kept-awake CEO sends its OS notification at once, a CEO with the keep-awake switch off and a team lead or a member included.
- **0095/PB-2:** A start of a kept-awake CEO by the person, by an agent, or by a schedule that ends within the check period sends its OS notification at once.
- **0095/PB-3:** A change to `waiting for input` notifies as before (0003/FR-006), also in a run that the office started. The Needs you item of an exit or a failure, its place in the notification list, and the hold with its notification stay as they are (0008/FR-001, 0088/FR-003).

## Success criteria

- **0095/SC-001:** A CEO that runs a short time after each start and fails gives 4 unread failures in the list, 0 OS notifications for them, and 1 OS notification for the hold (1 of 1).
- **0095/SC-002:** A CEO that fails once and runs on the next try gives 1 unread failure and 0 OS notifications for a failure, a start, or a hold (1 of 1).
- **0095/SC-003:** When the person starts a kept-awake CEO whose command ends at once, the person gets 1 OS notification for that start, 0 for the two tries of the office, and 1 for the hold (1 of 1).
- **0095/SC-004:** The failure of a team lead, and of a CEO with the switch off, each send 1 OS notification at once (2 of 2).

## Edge cases

- The CEO ran for hours after a start of the person and then fails: the start itself worked, so the office repairs the end and sends nothing.
- The office or the CEO is on hold when the CLI ends: the office starts nothing, so the failure notifies at once.
- The person puts the CEO on hold, or turns the switch off, while the office waits for its next try: the failure stays in the list only; the person has just looked at the CEO.
- The office cannot read whether it will try again: the failure notifies at once.
- A restart of the desktop app shows the unread failures in the list and sends no OS notification for them, as for every older entry.

## Assumptions

- **A1:** "A start that the person made by hand" is a start that fails within the check period of 0013 (20 seconds). A later end is an end of a run and not of a start.
- **A2:** An exit counts like a failure, because both are an unexpected end (0088 Terms).
- **A3:** A start by an agent or by a schedule counts like one by the person: someone waits for it.

## Out of scope

- The number of tries, their waits, and the hold.
- The text of the notifications.
- A setting for this rule.

## Plan

1. `notification.created` gets the field `is_quiet: true` for an end that the office repairs. It is on the event only: nothing is stored, and there is no migration. A client that does not know the field notifies as before.
2. `server/keep_awake_ends.rs` decides from facts that the server has: the role, the switch, the last session, the holds, and the time span in which the office made its own start. `NotificationBridge` asks it for each exit and failure.
3. The desktop app adds the row and sends no OS notification for a quiet one.

| Entry | Proof |
|---|---|
| 0088/FR-005, SC-001 | `three_short_runs_send_one_system_notification_at_the_give_up` |
| SC-002 | `a_ceo_that_comes_up_again_sends_no_system_notification` |
| SC-003, PB-2 | `a_command_that_ends_at_once_is_held_by_the_resume_hold_with_one_notice`, `a_command_that_ends_before_the_loop_sees_the_ceo_is_held_too` |
| SC-004, PB-1 | `a_failure_of_any_other_agent_notifies_at_once` |
| 0003/FR-006 (d), 0003/SC-004 | unit tests of `notification_bridge`, `keep_awake_ends`, and `notification-store` |
| PB-3 | the existing tests of `keep_awake` and `notification_bridge` |

Roll back: revert the commit; no data changes.
