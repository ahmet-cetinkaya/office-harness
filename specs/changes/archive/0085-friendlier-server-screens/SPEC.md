---
status: shipped
shape: small
capability: server-and-terminal
supersedes:
approved_by:
approved_at:
---

# 0085: Friendlier office server screens

## Intent

Before the office shows, the app shows one screen about the office server: connecting, busy, not running, not accepted, or another version. Today each screen is a narrow column of text at the top left of the window, the same for every state, and a failure says what went wrong but not where to look next. The owner asked for screens that sit in the middle of the window and that a person understands at a glance: what happened, what to do, and where to find the details.

## Requirements

### ADDED

- **0085/FR-001**: THE SYSTEM SHALL show each office server screen and the "The app core did not answer" screen as one card in the middle of the window, both horizontally and vertically, at every window size, and SHALL keep the whole card readable without a sideways scroll at a window width of 320 CSS px.
- **0085/FR-002**: THE SYSTEM SHALL show on each such card, before its heading, an icon for its state: a turning circle while the app connects, a clock when the server is busy, a power sign when the server is not running, a lock when the server did not accept the app, and a warning sign for another version or no app core; the icon is hidden from assistive technology, so the heading alone names the state.
- **0085/FR-003**: WHEN a screen with a main action shows (Start server, Check again, or Restart server), THE SYSTEM SHALL put the keyboard focus on that action.
- **0085/FR-004**: IF the server did not start or did not restart, THEN THE SYSTEM SHALL show, under the reason, the default place of the server log file for this OS, with a Copy button that puts the place on the clipboard and says "Copied" or, when the clipboard refuses, that the text was not copied.
- **0085/FR-005**: WHEN the server did not accept the app, THE SYSTEM SHALL show the default place of the token file for this OS, with the same Copy button.

### PRESERVED

- **0085/PB-1:** Every heading, button name, and step of 0001/FR-026, 0001/FR-027, and 0048 keeps its words, so the troubleshooting guide still names what the person sees.
- **0085/PB-2:** The restart confirmation of 0048 stays: Restart server opens it, Escape cancels it, and the focus moves to Cancel.
- **0085/PB-3:** The screens keep their roles: the connecting and busy texts are status messages, and a failure is an alert with a Report button (0072).

## Success criteria

- **0085/SC-001:** An e2e test finds, for each of the five server states, the card's center within 2 CSS px of the window's center on both axes at 1280 by 800 CSS px, and no sideways scroll at 320 CSS px.
- **0085/SC-002:** An e2e test finds Start server focused when the not running screen shows, and Check again focused when the not accepted screen shows.
- **0085/SC-003:** An e2e test makes the start fail and finds the server log place with a Copy button that puts it on the clipboard.

## Edge cases

- **A data folder set with `--data-folder`:** the app does not know it, so the screens name the default place and say "by default".
- **A short window:** the card scrolls with the page and starts at the top, so no part of it is cut off.
- **Reduced motion:** the turning circle does not turn when the system asks for reduced motion.

## Assumptions

- **A1:** The default data folder of each OS is the one in the operations guide; a change to it changes the place that FR-004 and FR-005 show.

## Out of scope

- Asking the server or the app core for the data folder in use.
- New states, new actions, and changes to when a screen shows.
