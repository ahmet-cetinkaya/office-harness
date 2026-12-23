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

Every control of the group (Save, Undo changes, Try again, Copy text, the three choices) cancels `pointerdown`, as `editor-toolbar.svelte` does. A WebKit view does not focus a clicked button: without this, focus would fall to the page and save the text before "Undo changes" runs. The browser tests run in Chromium, which focuses buttons, so they check that `pointerdown` is cancelled, and the built app is checked too.

## The version a text was seen at

The store keeps, for each typed title and description, the text and the card version that it started from. The version moves forward only when a change that the person makes in this window is kept, and the text of the card still equals the starting text (0029/FR-005 as modified). A change by an agent or another window never moves it, so that save is refused and the person chooses.

A title that was refused for a change by another is marked, and only Enter sends it again (0090/FR-013).

## The question

`card-leave-question` is a confirmation dialog, mounted once in `app.svelte` outside the window layout and the lost-connection page, together with the listener for `office://close-requested`. It shows from every view and without a connection.

## File drops

`tauri.conf.json` sets `dragDropEnabled: false`: with the framework's own drop handler on, the page gets no file drop, so the drop to attach of 0090 never worked in the app; this fixes it. Nothing in the app listens for the native drop event. `app.svelte` then cancels every file drag that no drop target took (`dropEffect = "none"`), so a drop beside the card page attaches nothing and opens nothing. The navigation guard stays the second line.

## Closing the app window

The Rust side holds the window, so a page that does not respond can never make it impossible to close. The page does not use `onCloseRequested`: with that listener the framework blocks every close and only the page can end the window.

- `set_unsaved_text(bool)`: the page sends it on each change of the answer, and `false` when it loads.
- The window event `CloseRequested`: with nothing unsaved the window closes as today. With unsaved text Rust stops the close and sends its own event `office://close-requested`; the page asks.
- `confirm_close_question()`: the page calls it when the question shows. Without it within 3 seconds, the next close request closes the window.
- `close_window()`: used by "Discard" and "Save and close".

Three rules keep the way out:

1. A confirmation counts for one close request only. Each close request sends the event again, and the page confirms again, also when the question shows already.
2. The 3 seconds run from the first close request without a confirmation; further requests do not start them again.
3. `close_window` ends the window with `destroy()`, or sets the unsaved mark to false first. `window.close()` would send a new close request, which the handler would stop again.

The three commands get their lines in `build.rs`, `main.rs`, and `capabilities/default.json`, like every own command. No built-in window permission is added. A wait for a save is limited by the 2 seconds of 0028/FR-002.

## Announcements

The Tasks view mounts one `BoardAnnouncer` outside both the board and the card region, because below 900 px the board is not shown and a hidden region does not speak. The New card dialog and the delete confirmation keep their own, as today.

## Keys

One handler in the card page takes Escape and Alt+PageUp/PageDown. It acts only when the event is not already used and focus is in the card region or on the board (FR-006, 0090/FR-016).

## Components

`card-page.svelte` (932 lines) is split: `card-top-bar`, `card-title`, `card-properties`, `card-description`, and the existing comment, attachment, and activity sections; `card-leave-question` stands outside the page (above). The page no longer uses `Dialog`.
