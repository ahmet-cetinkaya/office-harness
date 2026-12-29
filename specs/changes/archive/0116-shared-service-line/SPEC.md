---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-28
shape: small
capability: agent-confinement
---

# 0116: Name a shared OpenCode service beside hidden sessions

## Intent

OpenCode can run one background service that all its windows share. The person can start it, and the office does not own it: it works outside every agent session. The Settings view tells the person today whether agents can read the private files. It should also tell when such a service runs, because the hiding of the office does not cover a program that the person runs.

## User story

**US1 (P3).** As the person, I want to see that a shared OpenCode service runs beside my agents, so that I can stop it when I do not need it.
Why this priority: it informs and protects nothing. The hiding itself is 0080.
Independent test: start a stand-in service, open Settings, read the line; stop it, read again.

- **S1:** Given agent sessions that are hidden and a shared OpenCode service of the same user, When the person opens the Office token card, Then the card shows the state of today and below it the line about the service.
- **S2:** Given that the service ends while the card is open, When the office looks again, Then the line goes without an action of the person.
- **S3:** Given no such service, When the person opens the card, Then the card is as today.

## Requirements

### MODIFIED

- **0080/FR-005** (US3): all of today, and at its end: WHILE an agent session runs and a shared OpenCode service of the same user runs outside the sessions of the office, THE SYSTEM SHALL show under the state one more line: "An OpenCode service also runs on this machine, outside the agent sessions. The office does not hide files from it." (modified by this change)

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL look for the service when the card opens and at most every 30 seconds while it is open, SHALL NOT start, stop, or contact the service, SHALL open no file of the service, and SHALL take no service for running when it cannot tell.
- **FR-002** (US1): THE SYSTEM SHALL NOT count a server that the office started for a session of an agent as such a service.

### PRESERVED

- **PB-1:** A session starts hidden as today, and no start waits for this look (0080/FR-002).
- **PB-2:** The first line of the card, its reasons, and its Retry button do not change (0080/FR-005).
- **PB-3:** The office changes no file and no setting of OpenCode.

## User experience

- Place: the Office token card of the Settings view, plain text under the state. No button, no color alone, no notification, no item in Needs you.
- A change of the line is announced politely to a screen reader while the card is open.

## Success criteria

- **SC-001:** With a stand-in service, the line shows in 10 of 10 openings of the card within 1 second and goes within 35 seconds after the service ended.
- **SC-002:** With three running OpenCode agents of the office and no shared service, the line shows in 0 of 10 openings.
- **SC-003:** In a search of the database, the log, the action record, and every answer of the server, a value that only the stand-in service holds is found 0 times.

## Edge cases

- The service left its file behind after a crash: no process stands behind it, so no line.
- The service of another user of the machine: no line.
- Two services: one line.
- On a system where sessions are not hidden, a service that a program of a session starts and leaves running counts too, because the system does not show where it came from.
- Windows, where agents are never hidden: the line does not show, because the first line says already that agents can read the files.

## Assumptions

- **A1:** Only OpenCode has such a service among the programs that the office knows today.
- **A2:** The office tells the person and does not stop the service, because the person may use it.

## Out of scope

- Stopping or covering the service.
- Other programs and user services of the person, which `docs/operations.md` names as open already.
