---
status: approved
shape: small
capability: server-and-terminal
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-19
---

# 0084: App identifier

## Intent

The app's identity repeats its own name: the macOS data folder is `dev.office-harness.office-harness` and the Windows data folder is `office-harness\office-harness\data`. The owner's domain becomes the organization, so each data folder names the app once and the desktop bundle identifier matches it. The project is unreleased, so no data moves from the old folders.

## Requirements

### ADDED

- **0084/FR-001**: THE SYSTEM SHALL keep its default data folder in the OS user's local application data folder at `office-harness` on Linux, `me.ahmetcetinkaya.office-harness` on macOS, and `ahmetcetinkaya\office-harness\data` on Windows.
- **0084/FR-002**: THE SYSTEM SHALL use `me.ahmetcetinkaya.office-harness` as the identifier of the desktop app bundle.

### PRESERVED

- **0084/PB-1:** The desktop app and the server find the same default data folder, so the app reads the server's `server.json` and token as before.
- **0084/PB-2:** On Linux the default data folder stays `$XDG_DATA_HOME/office-harness`, or `~/.local/share/office-harness`.
- **0084/PB-3:** `--data-folder <path>` still replaces the default data folder.
- **0084/PB-4:** The keyring service name, the login item name, and the names of the files inside the data folder do not change.

## Success criteria

- **0084/SC-001:** On each of Linux, macOS, and Windows, the server started without arguments writes `server.json` in the folder that FR-001 names, and the desktop app connects to it.

## Edge cases

- An office that ran with the old identity on macOS or Windows starts as a new, empty office: the old folder stays on disk and is not read (Out of scope).

## Assumptions

- **A1:** No person outside the owner runs the app on macOS or Windows yet, so the old folders hold no data that must move.

## Out of scope

- Moving data from the old macOS or Windows data folder.

## Clarifications

- Q: Does the change move an existing office from the old folders? → A: No: the project is unreleased. Owner decision, 2026-12-19.
