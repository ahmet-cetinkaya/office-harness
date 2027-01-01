---
status: shipped
shape: small
capability: server-and-terminal
supersedes:
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2027-01-01
---

# 0125: A development build has its own office

## Intent

A person who works on office-harness and also uses it every day runs two builds on one computer. Both used the same names, so the build from the source folder opened, stopped, and changed the office of the installed app, and the installed app showed the records of the trial. A development build must never touch the office that the person relies on.

A **development build** is a build without `--release`, as `just dev` makes it. Every other build is a **release build**. The installers, the Nix package, and `just build` make release builds.

## Requirements

### ADDED

- **FR-001:** THE SYSTEM SHALL use names of its own in a development build for each thing that a build keeps outside its program files: the data folder, the folder of the webview, the login item, the service name in the keyring, the folder of the temporary copies of attachments, and the title and the application id of the window. No development name SHALL equal a release name.
- **FR-002:** IF a development build of the app finds a release build of the server beside it, THEN THE SYSTEM SHALL open, start, stop, and register no office, and "Start server" SHALL fail.
- **FR-003:** THE SYSTEM SHALL refuse the default data folder of both kinds of build in the check that protects the office of the person from a test or a scratch run (0061, Test constraint).

### MODIFIED

- **0084/FR-001**, **0084/FR-002**, **0084/PB-2**, and **0084/PB-4** hold for a release build. In a development build each `office-harness` in these names is `office-harness-dev`, and the login item is `office-harnessd-dev`.

### PRESERVED

- **PB-1:** A release build keeps every name of version 0.1.0, so an installed app finds its office, its login item, and its keyring entry after the update.
- **PB-2:** The app and the server of one build find the same data folder (0084/PB-1), and `--data-folder` still replaces it (0084/PB-3).

## Success criteria

- **SC-001:** With a release build in use, a development build starts beside it, makes an office, registers its login item, stops, and removes its login item: 0 files of the release build changed, its server still runs, and both offices show only their own records.
- **SC-002:** A test compares every name of FR-001 and fails when one is shared. A name that is added later fails to compile until the test compares it.
- **SC-003:** A development build of the app beside a release build of the server makes 0 files in the data folder and the login folders of the release build.

## Edge cases

- **`tauri build --debug`:** it makes a development build of both programs.
- **An office that a development build made before this change:** it lies in the folder of the installed app, which opens it. Nothing is moved (Out of scope).
- **A start of the app from a terminal of an agent:** the variables of that agent name no data folder, so they change nothing.

## Assumptions

- **A1:** The kind of build decides, not a setting, so nobody has to remember it.
- **A2:** A development build registers a login item as an installed app does, because this is a part that has to be tried too. The guide says how to remove it.
- **A3:** The sessions and settings of the agent CLIs and the repositories of the person stay common to both. They belong to the person. A branch for a worktree takes the next free name, whichever build made the last one.

## Out of scope

- Moving records between the two offices, and a switch for the person.
- Protection of the installed office from the agents of a development office. The private folder of an office is hidden from its own agents only (0080).
- Two development builds of two source folders at the same time. They share the one development office.
