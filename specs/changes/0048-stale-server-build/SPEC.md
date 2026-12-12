---
status: approved
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: server-and-terminal
plan:
supersedes:
---

# 0048: Replace a stale server copy and name a server of another build

## Intent

The app and the login start copy of the server can come from different builds of the same version. Login start keeps the first copy of a version, so a newer build of that version never replaces it, and the app then talks to an older server without a word. The person sees errors such as "unknown setting: code_editor" for each new feature instead of one clear cause. This change makes the app start replace a copy of the same version whose bytes differ, and makes the app name a running server of another build, with one action to restart it.

## Context

- Login start copies the server program to `bin/<version>/` in the data folder and starts that copy at login (0001, plan D13). The app asks for this at each start with `register --at-app-start`, which does nothing when the copy of this version exists.
- The server writes `server.json` with its protocol and version at each start. The app reads it before it connects and shows "The server has another version", with a Restart action, when the version differs.
- A copy is written beside its target and moved into place in one step, so a running server keeps its own program file.

## Requirements

- **FR-001** WHEN the app starts and the copy of this version exists with bytes that differ from the server program next to the app, THE SYSTEM SHALL replace the copy with the app's server program. The login item keeps its entry as it is.
- **FR-002** The replacement of FR-001 writes the new copy beside the old one and moves it into place in one step. A server that runs from the old copy keeps running from its own program file.
- **FR-003** The app start replaces no copy after `office-harnessd unregister` turned login start off, and changes nothing when the copy has the same bytes.
- **FR-004** At each start the server writes a build id into `server.json`: the SHA-256 of its own program file, as lowercase hex.
- **FR-005** WHEN the server has the app's protocol and version but its build id differs from the build id of the server program next to the app, or `server.json` has no build id, THE SYSTEM SHALL show that the running server is another build of the same version, with the Restart action of a version mismatch, instead of the office.
- **FR-006** WHEN the app cannot read the server program next to it, THE SYSTEM SHALL compare protocol and version only, as before this change.

## Success criteria

- **SC-001** A unit test shows that an app start with a copy of different bytes replaces the copy and does not enable the login item again; a copy with the same bytes and the turned-off marker each leave the copy as it is.
- **SC-002** A unit test shows that `server.json` holds the build id of FR-004.
- **SC-003** Unit tests show that the app finds no problem for the same build, a restartable mismatch for another build and for a missing build id, and no build check when its own build id is unknown.
- **SC-004** An e2e test shows the same-version text and the Restart action, with no serious or critical axe violation.

## Edge cases

- On Windows a running program file cannot be replaced. The replacement then fails, the old copy stays, the app writes the failure to its log, and the next app start tries again. The Restart action of FR-005 ends the old server. Before the app starts a server, it replaces the copy as in FR-001, now that no server runs from it, so the next login starts the new build.
- A server of an earlier release of this change writes no build id: FR-005 counts it as another build.

## Assumptions

- **A1** A build id from the program bytes is exact for every kind of build, also for a development build in which code changed without a version change.
- **A2** The build id is computed once per process; the app computes it for the server program next to it, the server for its own program file.

## Out of scope

- Removing copies of older versions.
- A Restart action that keeps running agents.

## Deviations

- 0001 plan D13 replaced a copy only on the first start of a new version. This change also replaces a copy of the same version whose bytes differ (FR-001).
