---
status: approved
shape: small
capability: settings-and-about
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# 0087: About screen with a centered header and cards

## Intent

The owner wants the About view to look finished. Today the app icon, the name, the tagline, and the version sit in a small row at the left, and the project links are a line of underlined words. This change puts the identity in a larger header at the center of the view, keeps the update check and the links in their own cards below it, and shows each link as a button with an icon.

## Requirements

### ADDED

- **0087/FR-001**: THE SYSTEM SHALL show, at the top of the About view and centered in it, the app icon on its tile at a larger size than the navigation icon, the name `office-harness`, the tagline, and the running version, one under the other.
- **0087/FR-002**: THE SYSTEM SHALL show, under the header, an "Updates" card with the update state and the "Check for updates" button, and a "Links" card with the project links of 0042/FR-010, each card with a title and a one-line summary like a Settings card.
- **0087/FR-003**: THE SYSTEM SHALL show each project link, and the release link of 0042/FR-005, as a button with a border and a fill, with an icon beside its words; the words stay its accessible name, and it stays a link for assistive tech.

### PRESERVED

- **0087/PB-1:** Every behavior of 0042/FR-002 to 0042/FR-013 stays: one quiet check each time the view opens, the states and their announcement, the button that does not start a second check, the links that open in the system browser through the desktop core, and the reason in text when a link does not open.
- **0087/PB-2:** The links keep their words, their order, and their addresses, "Support the project" included.
- **0087/PB-3:** The navigation region, its icon, and its support link do not change.

## Success criteria

- **0087/SC-001:** An e2e test finds the icon, the name, the tagline, and the version centered in the view: the middle of each is within 2 px of the middle of the view's content.
- **0087/SC-002:** An e2e test finds the six project links in the "Links" card, each with a visible border and an icon that assistive tech does not read, and the release link in the "Updates" card.
- **0087/SC-003:** The e2e tests of 0042/SC-002 to 0042/SC-006 pass without change to what they check.

## Edge cases

- A narrow window: the header stays centered and the link buttons wrap to more rows; no text is cut.
- A long version text, such as a pre-release with build data: it wraps under the tagline and stays readable.

## Assumptions

- **A1:** "Buttons" means the look of a button. A control that opens a page stays a link (0042/FR-013 asks for a real link), so the keyboard, a middle click, and screen readers treat it as before.
- **A2:** The view uses the button and card look that the app already has; it adds no new color.

## Out of scope

- A new link, a changelog, or release notes in the view.
- The look of the navigation support link.

## Clarifications

- Q: Do the link buttons become `button` controls? → A: No: they look like buttons and stay links (A1). Decided for the owner, 2026-12-20.
