# Task board

## Intent

One plain task board per office, with the columns To do, Doing, Blocked, and Done, that keeps its cards across restarts, shows each change in every open window, and never shows a change that the office did not keep. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0027-task-board](../changes/archive/0027-task-board/SPEC.md)
- [0028-safe-board-changes](../changes/archive/0028-safe-board-changes/SPEC.md)

The two changes shipped together. The QA report of both is [qa-report.md](../changes/archive/0027-task-board/qa-report.md).

## How to read this file

- An id such as `0027/FR-004` names the requirement `FR-004` of change 0027.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: none.
- The user stories, the user experience, and the Clarifications of each change are in its archived spec.

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003, 0011: [Agent panel](../agent-panel/SPEC.md)
- 0005: [Office scene](../office-scene/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)

## Change 0027: Task board

### Intent

The person keeps the plan of the office in their head or in another tool: which tasks wait, which run now, which are stuck, and which are finished. This change adds one plain task board per office with four columns: To do, Doing, Blocked, and Done. The person makes cards, each with a title and an optional note, opens a card to read it in full, and moves cards between the columns. The board is kept with the office, survives restarts, shows each change in every open window, and can be used with the keyboard alone and with a screen reader.

This is the first of four changes that ship in this order: 0027 the board, 0028 safe changes (two windows, a server that is not reachable), 0029 card editing (edit, project, assignee, delete, and the project filter), and 0030 board access for CEO and team lead agents.

### Terms

| Term | Meaning |
|---|---|
| Person, office, agent, desktop app, background server, office token | As defined in 0001. The person is the user of 0001. |
| Panel, office scene | As defined in 0003 and 0005. |
| Board | The one task board of an office. It has four columns and holds the cards. |
| Column | One of the four fixed lists of the board, in this order: To do, Doing, Blocked, Done. |
| Status | The column of a card: `todo`, `doing`, `blocked`, or `done`, shown as To do, Doing, Blocked, and Done. |
| Card | One task on the board, with a title, a note, and a status. |
| Place | The position of a card in its column, counted from 1 at the top. A card that enters a column takes the last place. The person cannot reorder cards inside a column in this change. |
| Board view | The desktop app view that shows the board (FR-001). |
| Card details | The part of the board view that shows one card in full: its title, its note, and its status, as plain text (FR-005). |
| Window | One open desktop app window. Each window shows the board as the office keeps it. |
| Kept | The background server has stored the change, so it survives a restart. |
| Text rules of a title | After the white space at its ends, line breaks included, is removed: not blank, at most 200 characters, no control characters (Unicode general category Cc), and no invisible or direction-changing format characters (the zero-width characters and the bidi controls), as 0025/FR-001 refuses them in a name. |
| Text rules of a note | After each carriage return, with or without a line feed after it, is changed to one line feed: at most 8,192 characters (an empty note is allowed), and no control characters other than line feed and tab. |
| Card cap | 200 cards: the highest number of cards that the board holds. |

### Data flow and trust boundary

- **Boundary:** the person's desktop app connection, which presents the office token (0001/FR-007). The agent's connection (0002) gets no board request (PB-4).
- **Into the office:** from the person, a new card and a move. The office checks every field when it receives the change (FR-006).
- **Out of the office, to the person:** the board in every open window (FR-009).
- **Kept by the background server:** the board and every card, readable only by the OS user who owns the office (FR-008).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | An agent reads or changes the board. | The agent's connection has no board request; any such request is refused and recorded (PB-4). |
  | A title or note carries control characters, escape codes, or invisible characters that change what the person sees. | The text rules refuse them when the office receives the change (FR-006); the board shows every text as plain text and applies nothing in it (FR-003). |
  | A text holds direction marks that reorder the text around it. | The direction of one text never changes the order of another text (FR-003). |
  | Other users of the machine read the card texts. | The board is kept readable only by the office owner (FR-008). |
  | A loop or a mistake fills the board until the office slows down. | The card cap bounds the board at 200 cards (FR-006). |

  The threats of two windows that change one card, and of a change that is not kept, are in 0028.

### Requirements

- **0027/FR-001** (US1): THE SYSTEM SHALL keep one board per office with the four columns To do, Doing, Blocked, and Done in this fixed order, and SHALL show it in one board view of the desktop app that the person opens from the panel and from the office scene, and leaves for the panel, with one action each, keyboard included.
- **0027/FR-002** (US1): WHILE the board view waits for the board, THE SYSTEM SHALL say that it loads the board and show no column count; WHEN it has the board, THE SYSTEM SHALL show each column with its name and its number of cards, a column with no cards with the text that it has no cards, and, when the board has no cards, the text that the board has no cards and the offer New card.
- **0027/FR-003** (US1): THE SYSTEM SHALL show every title and note exactly as kept, as plain text, without applying any control character, terminal escape code, or markup in it, and SHALL keep the direction characters of one text from changing the order of any other text on the screen.
- **0027/FR-004** (US1): THE SYSTEM SHALL show each card in the column of its status, in the order of its place, with its title, and SHALL wrap a long title and a long word with no space inside the card so that the board view does not scroll sideways at 360 px width or at 200% zoom.
- **0027/FR-005** (US1): WHEN the person opens a card's details, by Enter on the focused card, by a click, or from the card's action list, THE SYSTEM SHALL show its full title, its full note, and its status as plain text, and, WHEN the person presses Escape or closes the details, SHALL close them and return focus to the card.
- **0027/FR-006** (US1): WHEN the person saves a new card with New card in a column, THE SYSTEM SHALL keep it at the last place of the column of its status, which starts as the column where the person pressed New card, or To do, only IF its title meets the text rules of a title, its note meets the text rules of a note, and the board holds fewer cards than the card cap; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing and name each failing field and its rule, or the card cap and its value, and keep the typed text in the form.
- **0027/FR-007** (US1): WHEN the person moves a card by pointer drop, or with the keyboard to the previous column, to the next column, or to any column from the card's action list, THE SYSTEM SHALL keep the new column as the card's status at the last place of that column, keep the places of the other cards in order, and keep focus on the moved card; IF the target is the card's own column, or a keyboard move would take a card past the first or last column, THEN THE SYSTEM SHALL change nothing and say that the card is already there.
- **0027/FR-008** (US2): THE SYSTEM SHALL keep the board and every card with its fields, and the place of every card, across server and machine restarts, readable only by the OS user who owns the office, and SHALL let only a client that presents a valid office token (0001/FR-007) read or change the board.
- **0027/FR-009** (US2): THE SYSTEM SHALL show each kept change in every open window within 2 seconds, with no reload.
- **0027/FR-010** (US1): WHEN the office keeps a change that the person made in a window, THE SYSTEM SHALL announce it once to assistive technology in that window within 1 second: for a move, the card's title, its column, and its place as "n of m"; for a new card, the card's title and its column; and SHALL NOT announce changes made in other windows.

### Preserved behaviors

- **0027/PB-1:** The agent panel stays as before: the agent list shows the name, project, status, last output line, and task line of every agent (0003/FR-002), and the task line comes only from a received directive or the person's own edit (0011/FR-002, 0011/FR-003). A card or a move of it changes no task text and types nothing into any terminal.
- **0027/PB-2:** The Needs-you queue stays as before: it adds, orders, and removes items only for the attention events of 0008 (0008/FR-001 to 0008/FR-005). A board change adds no Needs you item and no notification (0003/FR-006).
- **0027/PB-3:** Scheduled directives stay as before: schedules, their runs, their holds and limits, and the schedules view (0025/FR-001 to 0025/FR-014) do not read or change the board, and a board change does not make, change, or run a schedule.
- **0027/PB-4:** The agent's connection to the office gets no new request. An agent request to read or change the board is refused and recorded as every request outside the allowlist is (0002/FR-009, 0025/PB-5). 0030 changes this for CEO and team lead agents.
- **0027/PB-5:** office-harness sends no office data, the board included, outside the user's machine (0001/FR-005).
- **0027/PB-6:** Every desktop app action is available from the keyboard, the actions of this change included (0001/FR-028), and the column of a card shows as text, never color alone.
- **0027/PB-7:** When the desktop app opens, it opens the panel or the office scene as the last view says (0003/FR-008). The board view is not a last view (A8).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Board | The one task board of an office. | the four columns in fixed order, the order of the cards in each column | One per office. Kept with the office (FR-008). |
| Card | One task on the board. | title, note (optional), status, place | Unique id. Belongs to the board; in exactly one column at exactly one place. The board holds at most 200 cards. |

### Success criteria

- **0027/SC-001:** In a new office, the person opens the board view with 1 action from the panel and with 1 action from the office scene; the view shows 4 columns, each with the count 0 and the empty text, and the New card offer; while the board loads, 0 counts show.
- **0027/SC-002:** With the keyboard alone, the person makes a card, opens and closes its details, and moves it through all 4 columns, seeing it at the last place each time, with 0 pointer actions; a pointer drop of 5 of 5 cards lands each in the dropped column; a move to the card's own column, or past the last column, changes 0 cards and says that the card is already there.
- **0027/SC-003:** The live region holds the title, column, and place as "n of m" for 10 of 10 keyboard moves within 1 second, and a change made in a second window gives 0 announcements in the first. Screen readers on Linux do not receive live-region text from the platform web view (the 2026-11-28 update of the QA reports of 0003, 0005, and 0007); on that platform this criterion is verified by the live-region text in an automated test, and a screen reader check stays a residual that the QA report states.
- **0027/SC-004:** With 200 cards (50 per column, each title 200 characters, each note 8,192 characters), the board view shows all 200 within 3 seconds after it opens, and each of 20 moves shows in a second window within 2 seconds.
- **0027/SC-005:** 200 cards in 4 columns survive 5 server restarts and 1 machine restart with 100% of their fields, columns, and places unchanged.
- **0027/SC-006:** A title of 0 characters, of 201 characters, of 200 characters with one control character, or of only zero-width characters, and a note of 8,193 characters or with an escape character, are refused 5 of 5 with the field and the rule named and 0 cards added; a title of 200 characters and a note of 8,192 characters with line feeds and tabs are kept and shown with 0 applied codes.
- **0027/SC-007:** With 200 cards on the board, a new card is refused with the card cap and its value, and 0 cards are added.
- **0027/SC-008:** The person makes and moves 10 cards: the agents' terminals receive 0 inputs, task texts change 0 times, and Needs you and the notifications get 0 new entries. The existing tests of 0003, 0008, and 0025 pass unchanged (PB-1 to PB-4, PB-7); a client without the office token gets 0 cards 3 of 3 times (FR-008); an agent request for the board is refused and recorded 3 of 3 times (PB-4); the board view reflows at 360 px width and at 200% zoom with 0 sideways scrolling (FR-004).

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The board has no cards, or a column has none. | Empty | The empty texts and New card show (FR-002). |
| The title is blank, only spaces and line breaks, or only invisible characters. | Empty | Nothing is kept; the title field and its rule are named (FR-006). |
| The title is over 200 characters, or holds a control character, an invisible character, or an escape code. | Invalid | Nothing is kept; the field and its rule are named; the typed text stays in the form (FR-006). |
| The note is over 8,192 characters, or holds a control character other than line feed and tab. | Invalid | Nothing is kept; the field and its rule are named (FR-006). |
| The note has Windows line ends. | Boundary | Each carriage return with its line feed counts and shows as one line feed (Terms). |
| A title of exactly 200 characters, or a word of 200 characters with no space. | Boundary | Kept; the full title wraps inside the card with no sideways scrolling (FR-004). |
| A text holds direction marks or characters from right-to-left scripts. | Boundary | Shown without changing the order of any other text (FR-003). |
| A text holds characters that look like markup or a link. | Invalid | Shown as plain text; nothing is applied or opened (FR-003). |
| The board holds 200 cards. | Boundary | A new card is refused with the card cap and its value (FR-006). |
| A keyboard move past the last column, or a move to the card's own column. | Boundary | Nothing changes; the window says that the card is already there (FR-007). |
| The details of a card with a note of 8,192 characters. | Boundary | The full note shows as plain text and the details scroll only up and down (FR-005). |
| The background server stops without a clean stop. | Failure | At the next start, the board shows every kept change and none that was not kept (FR-008). |
| A client without a valid office token asks for the board. | Unauthorized | Refused; the client gets no card (FR-008, 0001/FR-007). |
| An agent asks the office to read or change the board. | Unauthorized | Refused and recorded (PB-4). |
| A column holds many cards. | Boundary | The column shows every card in its order, and scrolls only up and down (FR-002, FR-004). |
| Two windows change one card, or the server is not reachable during a change. | Concurrent, failure | See 0028. |

### Assumptions

- **0027/A1:** Only the person makes and moves cards in this change, through the desktop app. Safe handling of two windows and of a lost server comes in 0028, editing and delete in 0029, and agent access in 0030.
- **0027/A2:** A card has a title, an optional note, and a status that is one of the four columns.
- **0027/A3:** The four columns are fixed in name, order, and count. A reason for a blocked card goes in the note.
- **0027/A4:** A card that enters a column goes to the last place, by pointer drop too. The person cannot order cards inside a column in this change, so a move is predictable and two windows never disagree about a place.
- **0027/A5:** The card shows its title; the note and the status show in the card details, so the board stays short to scan.
- **0027/A6:** The card cap of 200 is four times the 50 cards per column that SC-004 measures, and keeps a mistake from filling the board without end. It is fixed, not a setting.
- **0027/A7:** The title limit of 200 characters keeps a card readable; the note limit of 8,192 characters matches the directive and task text limit (0011/FR-003). Characters are counted as Unicode code points, so one emoji can count as more than one character. A title refuses invisible format characters, so an emoji joined with a zero-width joiner is refused in a title.
- **0027/A8:** The board view is not part of the last view of 0003/FR-008; the desktop app still opens the panel or the scene. This keeps 0003 unchanged.
- **0027/A9:** The board shows every card of the office. A card has no project in this change; 0029 adds the project and makes the project switcher of the panel (0003/FR-005) filter the board.
- **0027/A10:** The look of the board stays the existing plain style of the desktop app until the owner picks a look from mockups.
- **0027/A11:** The time of a card's last change is not shown. A fixed or relative time is an addition for a later change.
- **0027/A12:** Board changes add no entry to the action record, which holds the actions on agents (0001/FR-011).
- **0027/A13:** The platform web view on Linux sends no screen reader event for live-region text, so SC-003 is verified on Linux by the live-region text in an automated test. The residual is stated in the QA report.

## Change 0028: Safe board changes

### Intent

The board of 0027 works for one person in one window with a server that always answers. This change makes the board trustworthy when that is not so: a change that the office does not keep never leaves a card in a place that the office does not hold, and two windows that change one card at once never lose a change without a word.

### Terms

| Term | Meaning |
|---|---|
| Card, column, status, board view, window, kept, text rules | As defined in 0027. |
| Saw | A window saw a card when it last showed that card as the office keeps it. A card is changed by anyone when a window or an agent changes it (0029, 0030). The office's clear of a gone assignee or project (0029/FR-003) is not a change for this rule. For an open edit form, the window saw the card as the form opened it (0029/FR-005). |
| Not kept | A change that the office refused, could not store, or did not answer within 2 seconds (FR-002). |

### Data flow and trust boundary

- **Boundary:** the person's desktop app connection with the office token (0001/FR-007), as in 0027.
- **Into the office:** from the person, a new card and a move, as in 0027; the office decides in the order that it receives them (FR-001).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | Two windows move one card at once, and one move is lost without a word. | A change to a card that changed after the window saw it is refused with the reason (FR-001). |
  | A move looks done in the window but the office did not keep it. | A change that is not kept puts the card back where it was and says why (FR-002). |
  | A retry of a save makes a second card. | Saving the same new card again keeps one card (FR-005). |

### Requirements

- **0028/FR-001** (US1): THE SYSTEM SHALL apply the changes to one board one at a time, in the order that the office receives them; IF a change is to a card that anyone (another window or an agent) changed after the sending window saw that card, THEN THE SYSTEM SHALL refuse the change with the reason that the card changed, and who changed it when it was not a window, and THE SYSTEM SHALL NOT count a move of another card as a change of this card.
- **0028/FR-002** (US1): IF the office does not keep a new card or a move, because a rule of 0027/FR-006 refuses it, the card changed (FR-001), or the office could not store it, or IF the window gets no answer from the background server within 2 seconds after the person made the change, THEN THE SYSTEM SHALL, within those 2 seconds, show the card of that change as it was before, in its column and place, and not at all for a new card, and say in that window which change was not kept, or not confirmed, and why.
- **0028/FR-003** (US1): IF a change is not kept, THEN THE SYSTEM SHALL keep the text that the person typed in an open form and change no other card.
- **0028/FR-004** (US1): WHEN the window reaches the background server again after a change that was not confirmed, THE SYSTEM SHALL show the board as the office keeps it.
- **0028/FR-005** (US1): WHEN the person saves again the same new card form after a save that was not confirmed, THE SYSTEM SHALL keep one card for it, not two.
- **0028/FR-006** (US1): WHEN the office refuses a change or FR-002 reports one as not confirmed, THE SYSTEM SHALL announce it once to assistive technology in that window within 1 second with the change and its reason, and SHALL NOT announce it in other windows.

### Preserved behaviors

- **0028/PB-1:** The board of 0027 stays as before when no change fails: the view, the text rules, the card cap, the move, the keeping across restarts, the live update, and the announcements of kept changes (0027/FR-001 to 0027/FR-010).
- **0028/PB-2:** The agent panel, the Needs-you queue, and scheduled directives stay as before (0027/PB-1 to 0027/PB-3). A refused change adds no Needs you item and no notification.
- **0028/PB-3:** The agent's connection gets no board request (0027/PB-4), until 0030 ships; office-harness sends no board data off the machine (0027/PB-5).
- **0028/PB-4:** Every action of this change is available from the keyboard, and each message shows as text (0001/FR-028).

### Key entities

None new. A card of 0027 is the entity; its state is what the office keeps.

### Success criteria

- **0028/SC-001:** With the background server stopped, 5 of 5 moves end with the card back in its old column and place within 2 seconds and a text that says the server is not reachable; after the server starts again, the board holds 0 of those moves.
- **0028/SC-002:** In 20 trials in which two windows move the same card to two different columns at the same moment, 20 of 20 end with the card in exactly 1 column, the same in both windows within 2 seconds, and exactly 1 window says that the card changed in another window; 0 cards are lost or doubled.
- **0028/SC-003:** After a new card gets no answer and the person saves the same form again, the board holds 1 card with that title in 5 of 5 trials.
- **0028/SC-004:** 3 of 3 refused changes (a rule, a conflict, a store that fails) put the card back within 2 seconds, keep the typed text, and change 0 other cards; the live region holds each reason once within 1 second (the Linux residual of 0027, A13, applies).
- **0028/SC-005:** The tests of 0027 pass unchanged (PB-1 to PB-3).

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Two windows move the same card at once. | Concurrent | The first move that the office receives is kept; the other is refused with the reason; both windows show the kept column (FR-001). |
| Two windows move different cards into one column at once. | Concurrent | Both are kept, one after the other, in the order that the office receives them; every window shows the same order within 2 seconds; no card is lost or doubled (FR-001, 0027/FR-009). |
| The window gets no answer for a new card, and the person saves again. | Failure | The board holds one card with that title (FR-005). |
| The background server is not reachable, or stops during a change. | Failure | With no answer within 2 seconds, the card shows where it was before and the window says that the change was not confirmed and why; when the server is back, the window shows the board as the office keeps it (FR-002, FR-004). |
| The office cannot store a change, for example because the disk is full. | Failure | The same as above, with the reason that the office could not store it (FR-002). |
| A refused change while a form is open. | Invalid | The form keeps the typed text (FR-003). |

### Assumptions

- **0028/A1:** A change to a card is refused when anyone (another window or an agent) changed the card after the window saw it; moving another card does not change this card. This is one rule for the whole card, not per field.
- **0028/A2:** The window that gets no answer treats the change as not confirmed; the office may have kept it, and the window shows the truth when the server is back (FR-004).
- **0028/A3:** "The same new card form" is one save action of one form; the office recognizes a repeat of it, so a retry never makes a second card. A title that the person retyped or edited after the failed save is a new save, and makes a second card.

## Out of scope

Out of scope of 0027:

- Safe handling of two windows and of a lost server (0028), editing, project, assignee, and delete (0029), and board access for agents (0030).
- A card that sends a directive, starts an agent, or sets an agent's task line (PB-1).
- A cost or token view per card, the meeting room (0004), work across machines (0006), and scheduled temps.
- More than one board per office, columns that the person names, adds, or removes, and limits per column.
- Ordering cards inside a column, Undo of a delete, field-level merging of two windows' changes, and the time of the last change (A4, A11).
- Labels, due dates, priorities, sub-tasks, checklists, comments, attachments, and links between cards.
- A card history, an archive of Done cards, and a search of the board.
- Import, export, and copying of the board.
- Notifications and Needs you items for board changes (PB-2).
- A visual design of the board beyond the existing elements of the desktop app (A10).
- Split: editing, project, assignee, and delete moved to 0029; safe handling of two windows and a lost server moved to 0028; agent access moved to 0030.

Out of scope of 0028:

- Field-level merging of two windows' changes, and Undo.
- A retry that the office makes for the person; the person saves again.
- Changes of editing and agents (0029, 0030) beyond using these rules.

## Notes from Deviations

- **Both changes: no requirement is deferred or changed.** The QA report lists eight findings fixed or accepted and eight defects (D-1 to D-8) fixed with tests.
- **Scene button (0027/FR-001).** The button that opens the board from the office scene sits in the top row of the app, beside "To the panel", because the scene region holds every desk as a button. Both buttons are named "Task board".
- **Conflict card and cap entry (0028/FR-001, 0028/FR-002, 0027/FR-006).** The desktop core does not pass the stored card of a `Conflict` answer or the cap entry to the webview. The board reloads the list and shows the stored card, and the cap value 200 is in the message text.
- **Real-window residuals.** The cold machine start with 200 cards (0027/SC-005) was not run; the owner waived it on 2026-11-29 and accepted the 5 real restarts of 200 cards as the evidence (a recorded waiver, not a pass). The pointer drop and the 360 px width are proven by the browser e2e only, and the owner accepted that evidence on 2026-11-29. The Linux screen reader check is a residual (0027/A13), and the macOS and Windows hand rows are waived by the owner.
- **0028 has no deviation of its own.** The evidence is in the QA report of both changes, and the archived 0027 spec lists its deviations.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0027-task-board - 2026-11-29
- 0028-safe-board-changes - 2026-11-29
