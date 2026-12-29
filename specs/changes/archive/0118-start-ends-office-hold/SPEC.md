---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-29
shape: small
capability: ceo-keep-awake
---

# 0118: A start by the person ends the office's hold on a CEO

## Intent

After three short runs, or a continue that failed, the office puts a CEO on hold. When the person then starts the CEO without "Release", it runs, but the hold stays, and the office refuses the directives, the reports, and the changes of the CEO and of every agent below it. The person's start now ends that hold, as "Release" does.

## Requirements

### ADDED

- **FR-001:** WHEN the person starts, continues, or wakes a CEO, or gives it a new task, and the office accepts the request, THE SYSTEM SHALL end a hold that the office set on that CEO, in the same way as the person's release ends it: the window shows the end within 2 seconds, the action record gets one release entry with the person as actor, and the hold does not come back after a restart. THE SYSTEM SHALL NOT end a hold for a start that the office, an agent, or a schedule makes.

### MODIFIED

- **0088/FR-003:** the last clause "and WHEN the person releases that hold or starts, continues, or wakes the CEO, THE SYSTEM SHALL set the count to zero and keep the CEO awake again" becomes "and WHEN the person releases that hold, or ends it by a start, a continue, a wake, or a new task of the CEO (0118/FR-001), THE SYSTEM SHALL set the count to zero and keep the CEO awake again". The rest of the requirement stays.
- **0007/FR-006:** "until the user releases it" becomes "until the user releases it or, for a hold that the office set on a CEO, starts that CEO (0118/FR-001)". The rest of the requirement stays.

### PRESERVED

- **PB-1:** A hold that the person set on a CEO stays when the person starts the CEO (0007/FR-006).
- **PB-2:** The office hold stays when the person starts a CEO (0007/FR-006).
- **PB-3:** A hold on an agent that is no CEO stays until the person releases it, whoever set it (0007/FR-006, 0007/FR-008, 0013/FR-005).
- **PB-4:** While a hold covers a CEO, the office makes no keep-awake start of it (0088/FR-004).

## Success criteria

- **SC-001:** For a CEO that the office holds, each of the 5 ways of the person (start, continue of a session, resume of interrupted agents, wake, new task) ends the hold (5 of 5): 0 holds are listed, 1 release entry names the person, and a directive of the CEO and a report of the lead below it are accepted.
- **SC-002:** After such a start a run of a schedule for the lead below the CEO is no longer refused (1 of 1).
- **SC-003:** After three short runs and a start by the person, the CEO is kept awake again: its next unexpected end gets a keep-awake start (1 of 1).
- **SC-004:** A hold of the person on the CEO, the office hold, and a hold of the office on a lead each stay after a start by the person (3 of 3).

## Edge cases

- The office refuses the start, for example because the CEO runs already: the hold stays.
- The CEO broke a rate limit three times and the office holds it (0007/FR-008): a start by the person ends this hold too. When the CEO breaks the limit again, it is held again with a new notification.
- The CEO ends again soon after the start: the office tries again and holds it again as before, with a new notification (0088/FR-003, 0013/FR-005).
- A hold of the person covers the whole office and the office also holds the CEO: only the hold on the CEO ends.

## Out of scope

- A hold on a team lead or a member.
- What a hold refuses, and when the office sets one.
