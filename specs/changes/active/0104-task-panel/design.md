# Design: The task page as a panel (0104)

## Where the card page lives

`shell/window.svelte` takes a new `cardPage` snippet and renders it in its own region (`data-region="card"`), in the column of the agent region. While it shows, the agent region stays mounted and is hidden, so its tab, tray, and unsaved settings stay (FR-001, SC-002). From 900 to 959 px (one-region layout) the card region sits beside the board inside the middle region. Below 900 px it covers the middle region, the view tabs, and the navigation. `app.svelte` passes the snippet, so the shell imports nothing new from the board module.

## Who holds the typed text

A new store, `modules/board/state/card-page-state.ts`, created once beside the board controller, holds the open card id and every unsaved text: title, description with the text and version it started from, the new comment, comment edits, and the save state. Components render from it and write to it. A view change or a lost connection unmounts the components and keeps the store (FR-011). The one rule for leaving, `leave(next)`, lives there (FR-010): save title and description, then go on, or set the question. Choosing a card, previous and next, close, opening an agent, and closing the window all call it.

`UpdateOutcome` gets `isConflict`, so the store can tell a change by another from a refused rule (FR-009).

## Width

`CARD_PANEL_MIN_WINDOW = 900` joins `shell/layout-mode.ts`. The width is `clamp(440px, 46vw, 620px)`; the board column keeps `minmax(360px, 1fr)`.

## Saving on leaving the text

The description and its controls are one group. On `focusout` the store saves only when, one tick later, `document.activeElement` is outside the group. A switch to another program leaves the active element in place, so it saves nothing.

## Closing the app window

A port in `core/` wraps `getCurrentWindow().onCloseRequested`; the browser tests inject a fake. The listener prevents the close while text is unsaved; "Discard" and "Save and close" call `destroy()`. The framework's listener calls `destroy()` itself for a close that is not prevented, so the capability file needs `core:window:allow-destroy` even for an ordinary close. This is the only new permission; its description line in `capabilities/default.json` is updated with it.

## Announcements

The Tasks view mounts one `BoardAnnouncer` outside both the board and the card region, because below 900 px the board is not shown and a hidden region does not speak. The New card dialog and the delete confirmation keep their own, as today.

## Keys

One handler in the card page takes Escape and Alt+PageUp/PageDown. It acts only when the event is not already used and focus is in the card region or on the board (FR-006, 0090/FR-016).

## Components

`card-page.svelte` (932 lines) is split: `card-top-bar`, `card-title`, `card-properties`, `card-description`, `card-leave-question`, and the existing comment, attachment, and activity sections. The page no longer uses `Dialog`.
