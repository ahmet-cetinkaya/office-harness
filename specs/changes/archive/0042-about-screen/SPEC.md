---
status: shipped
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: settings-and-about
plan:
supersedes: 0031/FR-001, 0031/SC-001, 0031/PB-8, PRD NFR-02
---

# 0042: About view with an update check

## Intent

The app does not show which version runs, where its source and help are, or whether a newer release exists. This change adds an About view that shows the app's identity and version, links to the project pages, and checks for a newer release only when the person looks at the view.

## Context

- 0031/FR-001 fixes the navigation rows; Notifications, Safety, and Settings sit apart at the bottom. This change adds About as the last row of that group, so 0031/FR-001 and 0031/SC-001 (11 middle views) change (Deviations).
- The README says the app sends no office data to an outside service, and PRD NFR-02 ruled out an update check. Today the window can connect to no outside address. The update check is the only outside request, and it sends no office data (Deviations).
- The build sets the version of the desktop app. The view reads that value; it does not keep its own copy.

## Requirements

- **FR-001** The navigation region shows an About row directly below Settings, so the bottom group is Notifications, Safety, Settings, About. The row opens the About middle view and its view tab, like every other middle view.
- **FR-002** The About view shows the same app mark as the navigation header, the name `office-harness`, the tagline "A self-hosted control room for AI agent CLIs.", and the running version that the build sets.
- **FR-003** Each time the About view opens, it runs one quiet update check: no dialog and no system notification. A "Check for updates" button runs the check again. While a check runs, the button does not start a second check.
- **FR-004** The check asks for the latest published release at `https://api.github.com/repos/ahmet-cetinkaya/office-harness/releases/latest`. A draft or a pre-release is never the latest release.
- **FR-005** The view shows one of these states as text: "Checking"; "Up to date"; "Version X is available", with a link to that release page; "Check failed", with the reason and the button to try again.
- **FR-006** The view shows "Up to date" when the release version is equal to or lower than the running version, and when the repository has no release (HTTP 404).
- **FR-007** The view shows "Check failed" when the device is offline, when no answer comes in 10 seconds, on any other HTTP error, when the answer cannot be read, and when the release tag is not a version.
- **FR-008** Version compare follows semantic versioning precedence, pre-release identifiers included. The app ignores a leading `v` in the release tag and ignores build metadata (`+` and the text after it).
- **FR-009** Screen readers get each check result as a polite announcement.
- **FR-010** The view has these links: Repository, Issues, Releases, License (the `LICENSE` file on `main`, AGPL-3.0-or-later), and Documentation (the `docs` folder on `main`).
- **FR-011** Every link, and the release link of FR-005, opens in the system browser through the desktop core. The core opens only `https` addresses under `https://github.com/ahmet-cetinkaya/office-harness` and refuses every other address. When the core refuses an address or cannot open it, the view shows the reason in text.
- **FR-012** The update check is the only network request of the view, and it goes only to the address of FR-004. The window allows that one outside address and no other. The request carries no token, no telemetry, and no identifier beyond what a browser request sends. No check runs while the view is closed.

## Success criteria

- **SC-001** Unit tests for the version compare pass for this order: `1.0.0-alpha` < `1.0.0-alpha.1` < `1.0.0-alpha.beta` < `1.0.0-beta` < `1.0.0-beta.2` < `1.0.0-beta.11` < `1.0.0-rc.1` < `1.0.0`. They also show that `v1.2.3` equals `1.2.3`, that `1.2.3+build.5` equals `1.2.3`, and that a tag that is not a version is refused.
- **SC-002** An e2e test finds the About row directly below Settings as the last row of the bottom group, and the row opens the About view.
- **SC-003** An e2e test finds the name, the tagline, and the version that the build set in the About view.
- **SC-004** With a mocked release answer, e2e tests show each state: up to date, a newer version with the right release link, no release (404), and check failed (offline).
- **SC-005** An e2e test activates each link and the release link, and the core gets a request to open the right address.
- **SC-006** The About view has no serious or critical axe violation, in each update state.

## Edge cases

- The running build is newer than the latest release (a local or development build): the view shows "Up to date".
- The person presses the button many times during a check: only one request goes out.
- The person closes the view during a check: the result is dropped, and no check runs until the view opens again.
- The release answer names a page outside the allowed address: the core refuses it, and the view shows the reason.

## Assumptions

- **A1** "Up to date" covers the no-release case and the newer-build case, so the person sees no error when nothing needs action.
- **A2** The state labels in FR-005 are the meaning, not fixed wording; the plan may adjust the words.
- **A3** Each opening of the view runs a check, also when a view tab for About is already open and the person shows it again. The check has no cache.
- **A4** The release link uses the release page address from the answer, and FR-011 applies to it like every other link.
- **A5** The capability is the agent panel, because that spec owns the navigation region and the middle views.

## Out of scope

- Downloading or installing an update, and automatic updates.
- Update notices outside the About view.
- A choice to get pre-releases.
- Release notes in the view.

## Deviations

- 0031/FR-001 fixed the bottom group as Notifications, Safety, and Settings. This change adds About after Settings. 0031/SC-001 counts 12 middle views after this change.
- PRD NFR-02 ruled out any update check. This change allows the one check of FR-003 to FR-007, only while the About view is open; PRD NFR-02 and decision D-13 now say so. 0031/PB-8 (no request outside the local preview) keeps true for every other view.
