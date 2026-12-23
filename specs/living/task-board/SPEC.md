# Task board

## Intent

One plain task board per office, with the columns To do, Doing, Blocked, and Done, that keeps its cards across restarts, shows each change in every open window, and never shows a change that the office did not keep. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0027-task-board](../../changes/archive/0027-task-board/SPEC.md)
- [0028-safe-board-changes](../../changes/archive/0028-safe-board-changes/SPEC.md)
- [0029-card-editing](../../changes/archive/0029-card-editing/SPEC.md)
- [0030-board-agent-access](../../changes/archive/0030-board-agent-access/SPEC.md)

0027 and 0028 shipped together; their QA report is [qa-report.md](../../changes/archive/0027-task-board/qa-report.md). 0029 and 0030 shipped together; their QA report is [qa-report.md](../../changes/archive/0029-card-editing/qa-report.md).

## How to read this file

- An id such as `0027/FR-004` names the requirement `FR-004` of change 0027.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: the preserved statements below. 0030 changed three of them for board agents and 0031 changed 0027/FR-001 and 0027/PB-7 for the new window, and each entry carries a note.

  | Requirement | Modified by |
  |---|---|
  | 0027/PB-4 | 0030, 0090 (phase P2) |
  | 0028/PB-3 | 0030, 0090 (phase P2) |
  | 0029/PB-3 | 0030, 0090 (phase P2) |
  | 0027/PB-7 | 0031 |
  | 0027/FR-005, 0029/FR-004, 0029/FR-005, and the term Saw | 0104 |
  | 0027/FR-004, 0027/SC-008, and the edge case of a column that holds many cards | layout fix after 0090 shipped: the columns keep their width |
  | 0027/FR-001 | 0031 |
  | 0027/FR-003, 0027/FR-005, 0027/A5, 0027/A11, and the edge cases and Out of scope lines that name markup, the 8,192-character page, the time of the last change, and a visual design | 0090 (phase P1) |
  | 0029/FR-004, 0030/FR-001, 0030/FR-002, 0030/PB-3, and the edge case, the Out of scope lines, and the boundary lines that name comments, activity, attachments, or agent access to a card | 0090 (phase P2) |
- The user stories, the user experience, and the Clarifications of each change are in its archived spec.
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](../agent-panel/SPEC.md) give. An older entry that keeps its text is to be read with them.

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003, 0011, 0031: [Agent panel](../agent-panel/SPEC.md)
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

- **Boundary:** the person's desktop app connection, which presents the office token (0001/FR-007). The agent's connection (0002) gets no board request, except from a board agent (PB-4, 0030).
- **Into the office:** from the person, a new card and a move. The office checks every field when it receives the change (FR-006).
- **Out of the office, to the person:** the board in every open window (FR-009).
- **Kept by the background server:** the board and every card, readable only by the OS user who owns the office (FR-008).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | An agent reads or changes the board. | Only an agent whose role is CEO or team lead may (0030/FR-001); any other such request is refused and recorded (PB-4). |
  | A title or note carries control characters, escape codes, or invisible characters that change what the person sees. | The text rules refuse them when the office receives the change (FR-006); the board shows every text as plain text and applies nothing in it (FR-003). |
  | A text holds direction marks that reorder the text around it. | The direction of one text never changes the order of another text (FR-003). |
  | Other users of the machine read the card texts. | The board is kept readable only by the office owner (FR-008). |
  | A loop or a mistake fills the board until the office slows down. | The card cap bounds the board at 200 cards (FR-006). |

  The threats of two windows that change one card, and of a change that is not kept, are in 0028.

### Requirements

- **0027/FR-001** (US1): THE SYSTEM SHALL keep one board per office with the four columns To do, Doing, Blocked, and Done in this fixed order, and SHALL show it in one board view of the desktop app that the person opens from the Tasks row of the navigation region or the Tasks view tab, and leaves for any other middle view, with one action each, keyboard included. (modified by 0031)
- **0027/FR-002** (US1): WHILE the board view waits for the board, THE SYSTEM SHALL say that it loads the board and show no column count; WHEN it has the board, THE SYSTEM SHALL show each column with its name and its number of cards, a column with no cards with the text that it has no cards, and, when the board has no cards, the text that the board has no cards and the offer New card.
- **0027/FR-003** (US1): THE SYSTEM SHALL show every title exactly as kept, as plain text, without applying any control character, terminal escape code, or markup in it, SHALL show every note as the rendered body under 0090/FR-005, and SHALL keep the direction characters of one text from changing the order of any other text on the screen. (modified by 0090)
- **0027/FR-004** (US1): THE SYSTEM SHALL show each card in the column of its status, in the order of its place, with its title, and SHALL wrap a long title and a long word with no space inside the card so that no card and no column scrolls sideways. THE SYSTEM SHALL keep each column at least 280 px wide, or as wide as the board area where that is narrower, share the free width of a wider window equally between the columns, and, WHILE the columns do not fit, scroll them sideways inside the board area only, never the page, with that area reachable by keyboard under the name "Board columns"; and WHEN a card outside the view takes focus or a card is dragged to an edge of the area, THE SYSTEM SHALL scroll the area to it. (modified by a layout fix after 0090 shipped)
- **0027/FR-005** (US4): WHEN the person opens a card, by Enter on the focused card, by a click anywhere on the card (0090/FR-001), or from the card's action list, THE SYSTEM SHALL show it in the card page (0090/FR-003), and, WHEN the person presses Escape as 0104/FR-006 says or closes the page, SHALL close it under 0104/FR-010 and put focus on the card as 0104/FR-005 says. (modified by 0090, 0104)
- **0027/FR-006** (US1): WHEN the person saves a new card with New card in a column, THE SYSTEM SHALL keep it at the last place of the column of its status, which starts as the column where the person pressed New card, or To do, only IF its title meets the text rules of a title, its note meets the text rules of a note, and the board holds fewer cards than the card cap; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing and name each failing field and its rule, or the card cap and its value, and keep the typed text in the form.
- **0027/FR-007** (US1): WHEN the person moves a card by pointer drop, or with the keyboard to the previous column, to the next column, or to any column from the card's action list, THE SYSTEM SHALL keep the new column as the card's status at the last place of that column, keep the places of the other cards in order, and keep focus on the moved card; IF the target is the card's own column, or a keyboard move would take a card past the first or last column, THEN THE SYSTEM SHALL change nothing and say that the card is already there.
- **0027/FR-008** (US2): THE SYSTEM SHALL keep the board and every card with its fields, and the place of every card, across server and machine restarts, readable only by the OS user who owns the office, and SHALL let only a client that presents a valid office token (0001/FR-007) read or change the board.
- **0027/FR-009** (US2): THE SYSTEM SHALL show each kept change in every open window within 2 seconds, with no reload.
- **0027/FR-010** (US1): WHEN the office keeps a change that the person made in a window, THE SYSTEM SHALL announce it once to assistive technology in that window within 1 second: for a move, the card's title, its column, and its place as "n of m"; for a new card, the card's title and its column; and SHALL NOT announce changes made in other windows.

### Preserved behaviors

- **0027/PB-1:** The agent panel stays as before: the agent list shows the name, project, status, last output line, and task line of every agent (0003/FR-002), and the task line comes only from a received directive or the person's own edit (0011/FR-002, 0011/FR-003). A card or a move of it changes no task text and types nothing into any terminal.
- **0027/PB-2:** The Needs-you queue stays as before: it adds, orders, and removes items only for the attention events of 0008 (0008/FR-001 to 0008/FR-005). A board change adds no Needs you item and no notification (0003/FR-006).
- **0027/PB-3:** Scheduled directives stay as before: schedules, their runs, their holds and limits, and the schedules view (0025/FR-001 to 0025/FR-014) do not read or change the board, and a board change does not make, change, or run a schedule.
- **0027/PB-4:** The agent's connection to the office gets no board request, except from an agent whose role is CEO or team lead (0030/FR-001), and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012). Any other agent request to read or change the board is refused and recorded as every request outside the allowlist is (0002/FR-009, 0025/PB-5). (modified by 0030, 0090)
- **0027/PB-5:** office-harness sends no office data, the board included, outside the user's machine (0001/FR-005).
- **0027/PB-6:** Every desktop app action is available from the keyboard, the actions of this change included (0001/FR-028), and the column of a card shows as text, never color alone.
- **0027/PB-7:** When the desktop app opens, it opens the Office view or the Agents view as the last view says (0003/FR-008). The board view is not a last view (A8). (modified by 0031)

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
- **0027/SC-008:** The person makes and moves 10 cards: the agents' terminals receive 0 inputs, task texts change 0 times, and Needs you and the notifications get 0 new entries. The existing tests of 0003, 0008, and 0025 pass unchanged (PB-1 to PB-4, PB-7); a client without the office token gets 0 cards 3 of 3 times (FR-008); an agent request for the board is refused and recorded 3 of 3 times (PB-4; from 0030 this holds for an agent that is not a board agent); the board view reflows at 360 px width and at 200% zoom with 0 sideways scrolling of the page or of a column; only the board area scrolls sideways (FR-004).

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
| A text holds characters that look like markup or a link. | Invalid | A title shows as plain text; a note shows as the rendered body under 0090/FR-005, where nothing runs or loads and only an http, https, or mailto link opens, on the person's activation (FR-003). (modified by 0090) |
| The board holds 200 cards. | Boundary | A new card is refused with the card cap and its value (FR-006). |
| A keyboard move past the last column, or a move to the card's own column. | Boundary | Nothing changes; the window says that the card is already there (FR-007). |
| The card page of a card with a body of 8,192 characters. | Boundary | The full body shows as the rendered body and the page scrolls only up and down (FR-005, 0090/FR-003). (modified by 0090) |
| The background server stops without a clean stop. | Failure | At the next start, the board shows every kept change and none that was not kept (FR-008). |
| A client without a valid office token asks for the board. | Unauthorized | Refused; the client gets no card (FR-008, 0001/FR-007). |
| An agent that is not a board agent asks the office to read or change the board. | Unauthorized | Refused and recorded, except the card requests of the card assignee agent for its own cards (PB-4, 0030/FR-002, 0090/FR-008, 0090/FR-012). |
| A column holds many cards. | Boundary | The column shows every card in its order, and it and its cards scroll only up and down (FR-002, FR-004). |
| Two windows change one card, or the server is not reachable during a change. | Concurrent, failure | See 0028. |

### Assumptions

- **0027/A1:** Only the person makes and moves cards in this change, through the desktop app. Safe handling of two windows and of a lost server comes in 0028, editing and delete in 0029, and agent access in 0030.
- **0027/A2:** A card has a title, an optional note, and a status that is one of the four columns.
- **0027/A3:** The four columns are fixed in name, order, and count. A reason for a blocked card goes in the note.
- **0027/A4:** A card that enters a column goes to the last place, by pointer drop too. The person cannot order cards inside a column in this change, so a move is predictable and two windows never disagree about a place.
- **0027/A5:** The card shows its title and the parts of 0090/FR-002, an excerpt of the body among them; the full body and the status show in the card page (0090/FR-003). (modified by 0090)
- **0027/A6:** The card cap of 200 is four times the 50 cards per column that SC-004 measures, and keeps a mistake from filling the board without end. It is fixed, not a setting.
- **0027/A7:** The title limit of 200 characters keeps a card readable; the note limit of 8,192 characters matches the directive and task text limit (0011/FR-003). Characters are counted as Unicode code points, so one emoji can count as more than one character. A title refuses invisible format characters, so an emoji joined with a zero-width joiner is refused in a title.
- **0027/A8:** The board view is not part of the last view of 0003/FR-008; the desktop app still opens the panel or the scene. This keeps 0003 unchanged. Since 0031 the app opens the Office view or the Agents view, and the Tasks view is a middle view that is not a last view.
- **0027/A9:** The board shows every card of the office. A card has no project in this change; 0029 adds the project and makes the project switcher of the panel (0003/FR-005) filter the board.
- **0027/A10:** The look of the board stays the existing plain style of the desktop app until the owner picks a look from mockups.
- **0027/A11:** The time of a card's last change shows on the card and in the card page as relative text, with the full date and time for assistive technology and on hover (0090/A11). (modified by 0090)
- **0027/A12:** Board changes add no entry to the action record, which holds the actions on agents (0001/FR-011), except a delete of a card by a board agent (0030/FR-006).
- **0027/A13:** The platform web view on Linux sends no screen reader event for live-region text, so SC-003 is verified on Linux by the live-region text in an automated test. The residual is stated in the QA report.

## Change 0028: Safe board changes

### Intent

The board of 0027 works for one person in one window with a server that always answers. This change makes the board trustworthy when that is not so: a change that the office does not keep never leaves a card in a place that the office does not hold, and two windows that change one card at once never lose a change without a word.

### Terms

| Term | Meaning |
|---|---|
| Card, column, status, board view, window, kept, text rules | As defined in 0027. |
| Saw | A window saw a card when it last showed that card as the office keeps it. A card is changed by anyone when a window or an agent changes it (0029, 0030). The office's clear of a gone assignee or project (0029/FR-003) is not a change for this rule. For a title or a description that the person types, 0029/FR-005 as modified says which state the window saw. (modified by 0104) |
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
- **0028/PB-3:** The agent's connection gets no board request (0027/PB-4), except from a board agent (0030/FR-001) and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012); office-harness sends no board data off the machine (0027/PB-5). (modified by 0030, 0090)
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

## Change 0029: Card editing

### Intent

The task board of 0027 holds cards with a title, an optional note, and a status. This change lets the person edit a card, name its project and one assignee agent, and delete a card after a plain confirmation. A card keeps its text when its agent or project goes away. The project switcher of the panel also filters the board, and the board view shows and changes the same project choice.

### Terms

| Term | Meaning |
|---|---|
| Card, column, status, board view, window, kept, text rules of a title, text rules of a note, card details | As defined in 0027. |
| Saw | As defined in 0028. For a title or a description that the person types, 0029/FR-005 as modified says which state the window saw. (modified by 0104) |
| Project, agent, temp | As defined in 0001 and 0020. A temp is an agent and can be an assignee. |
| Assignee | The one agent of the office that the person names for a card, or none. |
| Card project | The one project of the office that the person names for a card, or none. |
| Project choice | What the project switcher of the panel shows as picked: one project, or All projects (0003/FR-005). |
| Visible card | A card that the board view shows under the project choice (FR-008). |

### Data flow and trust boundary

- **Boundary:** the person's desktop app connection with the office token (0001/FR-007), as in 0027. The agent's connection gets no board request (0027/PB-4), except from a board agent (0030).
- **Into the office:** from the person, an edit of a card, a project, an assignee, a status, and a delete. The office checks every field when it receives the change (FR-001, FR-002).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | A card names a project or an agent that does not exist, or one that went away. | The office checks that they exist when it receives the change, and clears them when they go away (FR-002, FR-003). |
  | A delete by one wrong key loses a card. | A delete asks the person to confirm it (FR-004). |
  | An edit overwrites what another window just changed. | The conflict rule of 0028/FR-001 refuses it with the reason (FR-005). |

### Requirements

- **0029/FR-001** (US1): WHEN the person saves an edit of a card, THE SYSTEM SHALL keep the new title, note, and status only IF they meet the text rules and the four columns, put a card whose status changed at the last place of the new column, and, IF a rule breaks, THEN THE SYSTEM SHALL keep nothing, name each failing field and its rule, and leave the card as it was.
- **0029/FR-002** (US1): WHEN the person saves a card with a project or an assignee that the person changed, THE SYSTEM SHALL keep it only IF the project is a project of the office and the assignee is an agent of the office; IF one does not exist, THEN THE SYSTEM SHALL keep nothing and name the field and the reason that it does not exist; for a project or an assignee that the person did not change and that no longer exists, THE SYSTEM SHALL keep the card with none for that field; and THE SYSTEM SHALL show the project and the assignee by their current names, as text, on the card.
- **0029/FR-003** (US1): WHEN an agent that is the assignee of cards is deleted, or removed because it was a temp that ended (0020/FR-006), THE SYSTEM SHALL clear the assignee of those cards, and WHEN a project is deleted, THE SYSTEM SHALL clear the project of its cards, in both cases keeping every other field, the column, and the place, and showing the result in every window within 2 seconds.
- **0029/FR-004** (US3): WHEN the person deletes a card, from the board or from its card page, THE SYSTEM SHALL ask the person to confirm, naming the card, the number of its comments and attachments (0090/FR-011), and, when its card page holds unsaved text, that this text goes too; SHALL change nothing on Escape or Cancel, the card page and its text included; WHEN the person confirms, THE SYSTEM SHALL remove the card with its comments, activity, and attachments, close its card page, and move focus to the next card of the column, or the previous one, or the column's New card; and IF the office does not keep the delete, THEN THE SYSTEM SHALL keep the card page and its text. (modified by 0090, 0104)
- **0029/FR-005** (US3): IF a change of this spec is to a card that anyone (another window or an agent) changed or deleted after the sending window saw it, THEN THE SYSTEM SHALL refuse it with the reason that the card changed, or was deleted, under 0028/FR-001 and 0028/FR-002; for a title or a description that the person types, the window saw the card as it was when the person began to type that text, or as a later change that the person made in the same window left it, while that text of the card stayed the same as the typed one started from. (modified by 0090, 0104)
- **0029/FR-006** (US1, US2): WHEN the office keeps, refuses, or does not confirm an edit or a delete that the person made in a window, THE SYSTEM SHALL announce it once to assistive technology in that window within 1 second with the card's title and the change, or the reason for a refusal; IF the focused card is deleted in another window, THEN THE SYSTEM SHALL move focus as FR-004 does and announce once that the card was deleted in another window; the delete by an agent is announced by 0030/FR-006.
- **0029/FR-007** (US1): THE SYSTEM SHALL show the project choice in the board view and let the person change it there, as one choice shared with the project switcher of the panel (0003/FR-005), so that a change in either shows in the other and the last view of 0003/FR-008 keeps it; and WHEN the board view opens from the office scene, THE SYSTEM SHALL use the current choice, which is All projects when none was picked.
- **0029/FR-008** (US1): WHEN the choice is one project, THE SYSTEM SHALL show only the cards of that project and hide the cards with no project; WHEN it is All projects, THE SYSTEM SHALL show every card; and THE SYSTEM SHALL count only the visible cards in each column count and in each place "n of m".
- **0029/FR-009** (US1): THE SYSTEM SHALL add a project field to the new card form of 0027, WHEN the choice is one project start the project of a new card as that project, and, IF a refusal names the card cap (0027/FR-006), THE SYSTEM SHALL say that the board holds the cap in all projects, not only in the picked one.
- **0029/FR-010** (US1): WHEN a change by the person in this window, or a change in another window, by an agent, or by the office, takes a card out of the project choice, THE SYSTEM SHALL show a text in this window that the card is kept but not visible under this project, and THE SYSTEM SHALL NOT announce that text to assistive technology for a change that the person did not make in this window.

### Preserved behaviors

- **0029/PB-1:** The living spec `task-board` of 0027 stays as before: the board, the move, the card details, the conflict refusal, the not-kept handling, and the announcements work as they do (0027/FR-001 to 0027/FR-010, 0028/FR-001 to 0028/FR-006).
- **0029/PB-2:** The agent panel, the Needs-you queue, and scheduled directives stay as before (0027/PB-1 to 0027/PB-3). An assignee or a project on a card changes no task text, types nothing into any terminal, and adds no Needs you item.
- **0029/PB-3:** The agent's connection gets no board request (0027/PB-4), except from a board agent (0030/FR-001) and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012); office-harness sends no board data off the machine (0027/PB-5). (modified by 0030, 0090)
- **0029/PB-4:** Every action of this change is available from the keyboard, and the project and the assignee show as text (0001/FR-028).
- **0029/PB-5:** The agent list of the panel and its filtering by the project switcher stay as before (0003/FR-005): the shared project choice changes what the board view shows, and a pick in the panel filters the agent list as it did.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Card (extends 0027) | One task on the board. | adds: project (optional), assignee (optional) | Refers to at most one project and at most one agent, each by id. |

### Success criteria

- **0029/SC-001:** With the keyboard alone, the person edits a card's title, note, project, assignee, and status, and each step is kept and shows in a second window within 2 seconds.
- **0029/SC-002:** A title, note, project, or assignee that breaks a rule is refused 5 of 5 with the field and the rule named, and the card is unchanged.
- **0029/SC-003:** When the person deletes an agent that is the assignee of 3 cards, within 2 seconds the 3 cards show no assignee in every window, and 100% of their other fields, columns, and places are unchanged; the same holds for a deleted project and for a temp that ends.
- **0029/SC-004:** With the keyboard alone, the person deletes a card: it stays after Escape in 5 of 5 trials, and leaves every open window within 2 seconds after the confirmation.
- **0029/SC-005:** In 10 trials, an edit of a card that another window changed or deleted is refused 10 of 10 with the reason that the card changed or was deleted in another window.
- **0029/SC-006:** The live region holds the title and the change for 10 of 10 edits and deletes within 1 second (the Linux residual of 0027, A13, applies). The tests of 0027 pass unchanged (PB-1 to PB-3); the agents' terminals receive 0 inputs from 10 assignments.
- **0029/SC-007:** With 3 projects and 35 cards (10 in each of the 3 projects and 5 with no project), picking a project shows exactly its cards, and the column counts add up to the visible cards, in 3 of 3 picks; All projects shows 35 of 35 cards; a card with no project shows under All projects only; a card saved under another project says it is kept but not visible in 5 of 5 trials.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The title or note breaks its text rules on edit. | Invalid | Nothing is kept; the field and rule are named (FR-001). |
| The assignee or project is deleted while the form is open. | Concurrent | The save is refused with the field and the reason (FR-002). |
| The assignee is a temp that ends. | Boundary | The card has no assignee; other fields stay (FR-003). |
| A card is deleted in another window while this one edits it. | Concurrent | The save is refused with the reason that the card was deleted (FR-005). |
| The person presses delete twice, fast. | Boundary | One confirmation shows; one card is deleted after the person confirms (FR-004). |
| A card's project is deleted while the project choice is that project. | Boundary | The card has no project and leaves the visible cards; the window says it is kept but not visible (FR-003, FR-010). |
| The project choice is a project with no cards. | Empty | Every column shows the count 0 and the text that it has no cards (0027/FR-002). |
| The server is not reachable during an edit or a delete. | Failure | The card stays as it was; the window says the change was not kept (0028/FR-002). |

### Assumptions

- **0029/A1:** The board does not check that the assignee belongs to the card's project; a person can give a task of one project to an agent of another.
- **0029/A2:** A card follows its project and its assignee by id; when one goes away the card keeps its text and loses only that link, because the task is still the person's.
- **0029/A3:** A delete has no Undo; the confirmation guards it. Undo is a later addition.
- **0029/A4:** A change of status in the form puts the card at the last place of the new column, as a move does (0027, A4).
- **0029/A5:** The project switcher filters the board, by owner decision of 2026-11-28. The simplest honest rule: a picked project shows only its cards, so a card with no project shows under All projects only. The filter is a view of one window; it changes no card. A board agent reads the whole board (0030).

## Change 0030: Board agent access

### Intent

The person works on the task board of 0027, 0028, and 0029. This change lets the agents that run the work, the CEO and the team leads, read the board and change its cards under the same rules as the person. A member agent cannot. Each card shows who made its last change, and the person learns of an agent's delete, so that the person can tell an agent's change from their own.

### Terms

| Term | Meaning |
|---|---|
| Board, card, window, kept, board view | As defined in 0027. |
| Role, CEO, team lead, member | As defined in 0002/FR-001. |
| Hold, rate limit, agent-made action | As defined in 0007. Each kept board change by an agent is one agent-made action; a read of the board is not. |
| Board agent | An agent whose role is CEO or team lead. Only a board agent may read or change the board. |
| Card version | The way an agent shows what it saw (0028, Terms), as a window shows it by what it last displayed: a number that the office keeps for each card. It rises by one with each kept change to that card by a window or an agent; a move of another card does not raise it, and neither does the office's clear of a gone assignee or project (0029/FR-003). A read of the board gives the version of each card. |
| Changer | Who made the last change of a card: the person, a board agent by the name that it had at that change, or the office when it cleared an assignee or a project (0029/FR-003). A later rename or delete of the agent does not change it. A card that was made before this change shows the person. |
| Board change | A new card, an edit, a move, or a delete of a card. A read is not a board change. |

### Data flow and trust boundary

- **Boundary:** the connection of an agent (0002), whose role the office knows. The person's connection stays as in 0027.
- **Into the office:** from a board agent, a request to read the board, and board changes that name the card version that the agent read. The office checks the role, the hold, the rate limit, the version, and every field when it receives the request (FR-001 and FR-002, FR-004).
- **Out of the office:** to a board agent, the board with the card versions in its answer; to the person, each change in every open window (FR-003).
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | A member agent, or an agent without a role, reads or changes the board, for example to hide a blocked task. | Refused with the reason and recorded (FR-002). |
  | A board agent loops over the board, or acts while it or the office is on hold. | The hold and a rate limit for board changes apply; the refusal is recorded (FR-002). |
  | An agent changes a card from an old view of it and overwrites a newer change. | A board change that names an older card version is refused with the reason (FR-004). |
  | An agent changes a card and the person cannot tell who did it. | Each card records and shows the changer (FR-005). |
  | An agent deletes a card and leaves no trace. | A delete by an agent is recorded in the action record and announced in every open window (FR-006). |

### Requirements

- **0030/FR-001** (US1): THE SYSTEM SHALL let an agent whose role is CEO or team lead read the board, with the version of each card, and make, edit, move, and delete cards, and comment on cards and add and get their attachments (0090/FR-008, 0090/FR-012), on its own connection, under the rules of 0027, 0028, 0029, and 0090, without the confirmation of a delete that the person gets. (modified by 0090)
- **0030/FR-002** (US1): IF an agent whose role is member, or that has no role, asks to read or change the board, except to list the cards of which it is the card assignee agent, and to read such a card, comment on it, and add and get its attachments (0090/FR-008, 0090/FR-012), or IF any agent asks while it or the office is on hold, or asks for a board change beyond the rate limit for board changes (0007/FR-007), THEN THE SYSTEM SHALL refuse the request, tell the agent the reason in its answer, record the refusal (0002/FR-009), and change no card. (modified by 0090)
- **0030/FR-003** (US1): THE SYSTEM SHALL show each board change by a board agent in every open window within 2 seconds, with no reload, and without an announcement, except for a delete (FR-006).
- **0030/FR-004** (US1): IF a board change by an agent names a card version older than the current version of the card, or names a card that was deleted, THEN THE SYSTEM SHALL refuse the change with the reason that the card changed, or was deleted, and tell the agent in its answer.
- **0030/FR-005** (US1): THE SYSTEM SHALL record on each card the changer of its last change, and show it as text on the card in every window.
- **0030/FR-006** (US2): WHEN a board agent deletes a card, THE SYSTEM SHALL record the delete in the action record with the agent as actor, the card's title, and the time, show it in the agent's details, and announce once in every open window that the agent deleted the card, naming its title; and move focus as 0029/FR-004 does; this is the one announcement of an agent's delete, and 0029/FR-006 covers the delete by a window only.

### Modified requirements of other capabilities

The final text of each is in the living file of its capability, with a note that 0030 modified it.

| Requirement | Final text is under |
|---|---|
| 0002/FR-008 | [Agent hierarchy and directives](../agent-hierarchy/SPEC.md), Change 0002, Requirements |
| 0007/FR-007 | [Hold and limits](../hold-and-limits/SPEC.md), Change 0007, Requirements |
| 0007/FR-009 | [Hold and limits](../hold-and-limits/SPEC.md), Change 0007, Requirements |
| 0001/FR-011 | [Server and terminal](../server-and-terminal/SPEC.md), Change 0001, Requirements |

The table of rate limits under Assumption A3 of 0007 gains one row: board changes by one agent (added by 0030), 20 per rolling 60 seconds by default.

### Preserved behaviors

- **0030/PB-1:** The board of 0027, 0028, and 0029 stays as before for the person: every requirement there works as it did (0027/FR-001 to 0027/FR-010, 0028/FR-001 to 0028/FR-006, 0029/FR-001 to 0029/FR-010).
- **0030/PB-2:** The tree rules, the holds, and the rate limits of 0002 and 0007 stay as before for every other action: a third refusal within 60 seconds puts the agent on hold (0007/FR-008). The agent panel, the Needs-you queue, and scheduled directives stay as before (0027/PB-1 to 0027/PB-3).
- **0030/PB-3:** An agent request other than the board request of a board agent, or the card request of the card assignee agent for its own cards (0090/FR-008, 0090/FR-012), is refused and recorded as before (0002/FR-009, 0025/PB-5). A board change, a comment, or an attachment by an agent types nothing into any terminal and sets no task text. (modified by 0090)
- **0030/PB-4:** office-harness sends no office data, the board included, outside the user's machine (0001/FR-005).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Card (extends 0027 and 0029) | One task on the board. | adds: changer of the last change, version | The changer is the person, an agent's name at the change, or the office, as text. The version rises with each kept change. |
| Action record entry (extends 0001) | One recorded action. | adds: delete of a board card, with the card's title | Belongs to the office; shows in the details of the actor agent. |

### Success criteria

- **0030/SC-001:** A board agent reads the board and makes, edits, moves, and deletes 1 card each: 5 of 5 are kept under the rules of the person and show in an open window within 2 seconds with the agent as the changer, 0 announcements except for the delete, 0 Needs you items, and 0 inputs in any terminal.
- **0030/SC-002:** 5 of 5 requests of a member agent and 2 of 2 of an agent without a role to read or change the board are refused with the reason, and 7 refusals are recorded; 0 cards change.
- **0030/SC-003:** 3 of 3 requests of a board agent are refused with the reason and recorded: one while the agent is on hold, one while the office is on hold, and the 21st board change within 60 seconds under the default limit of 20; 0 cards change; a change of the limit in the settings applies to the next board change.
- **0030/SC-004:** In 20 trials in which a board agent changes a card with a version older than the card's version, 20 of 20 are refused with the reason, and 0 cards are lost or doubled; a change with the current version is kept 5 of 5.
- **0030/SC-005:** Each of 5 cards changed by an agent shows that agent's name as the changer; after the agent is renamed or deleted, 5 of 5 cards show the name that it had; a card made before this change shows the person, and a card whose assignee the office cleared shows the office.
- **0030/SC-006:** 5 of 5 deletes by a board agent are in the action record with the agent, the card's title, and the time, and each open window announces each once within 2 seconds.
- **0030/SC-007:** The tests of 0027, 0028, and 0029 pass unchanged (PB-1 to PB-3), and the tests of 0002 and 0007 pass with the modified requirements.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A member agent, or an agent without a role, asks for the board. | Unauthorized | Refused with the reason and recorded (FR-002). |
| A board agent asks while it or the office is on hold, or beyond the rate limit for board changes. | Failure | Refused with the reason and recorded (FR-002). |
| A board agent reads the board many times. | Boundary | Reads are not counted against the limit (FR-002). |
| A board agent changes a card with an old version. | Concurrent | Refused with the reason (FR-004). |
| A board agent changes a card that was deleted. | Concurrent | Refused with the reason (FR-004). |
| A board agent and a window change the same card at once. | Concurrent | The first change that the office receives is kept; the other is refused with the reason (0028/FR-001, FR-004). |
| A board agent deletes a card that a window shows. | Concurrent | The window shows the card gone within 2 seconds, moves focus as after a delete, and announces once (FR-006). |
| The agent that made the last change is renamed or deleted. | Boundary | The card keeps the name it had at the change (FR-005). |
| The office cleared an assignee or a project. | Boundary | The changer is the office (FR-005). |
| The role of an agent changes between two requests. | Boundary | Each request is judged by the role at that request. |

### Assumptions

- **0030/A1:** The role is the one the agent has when it asks. A refusal follows 0002/FR-009: the agent gets the reason in its answer and the refusal is recorded.
- **0030/A2:** A board agent has no Undo; there is none for the person either (0029, A3). An agent that deletes a card by mistake makes the card again, and the person sees the delete in the action record.
- **0030/A3:** A board agent may assign a card to any agent of the office and set any project of the office, as the person may; a lead is not limited to its own descendants. The owner confirmed this on 2026-11-28.
- **0030/A4:** The changer is the person, the agent's name at the change, or the office, as text. A card made before this change shows the person.
- **0030/A5:** The project filter of 0029 (FR-008) is a view of one window. A board agent reads and changes the whole board, whatever project the person picked.
- **0030/A6:** An agent's change shows on the card and does not interrupt a screen reader user, so that a lead that changes many cards does not flood the person; a delete is announced because the card leaves the board and the person could not otherwise find it.
- **0030/A7:** The rate limit of 20 board changes per rolling 60 seconds is a default that the person can change in the office settings, as the other limits of 0007.
- **0030/A8:** An agent names the card version that it read; an agent that makes a new card names no version.
- **0030/A9:** A lead that deletes many cards gives one announcement per card in each window; the limit of 20 board changes per 60 seconds bounds it, and the person accepts it as the price of seeing every agent delete.
- **0030/A10:** The action record entry of a delete stays in the action record kept with the office after the agent is deleted; the details of the agent are gone, so it shows only while the agent exists.
- **0030/A11:** The conflict rule is one rule for windows and agents: a change is refused when anyone changed the card after the sender saw it (0028/FR-001). A window shows what it saw by what it displayed, an agent by the card version it read.

## Out of scope

Out of scope of 0027:

- Safe handling of two windows and of a lost server (0028), editing, project, assignee, and delete (0029), and board access for agents (0030).
- A card that sends a directive, starts an agent, or sets an agent's task line (PB-1).
- A cost or token view per card, the meeting room (0004), work across machines (0006), and scheduled temps.
- More than one board per office, columns that the person names, adds, or removes, and limits per column.
- Ordering cards inside a column, Undo of a delete, and field-level merging of two windows' changes (A4). (modified by 0090)
- Labels, due dates, priorities, sub-tasks, checklist fields, and links between cards; comments and attachments come in 0090, and a task list in a body (0090) is text, not a field. (modified by 0090)
- An archive of Done cards, and a search of the board; the history of a card is its activity (0090/FR-009). (modified by 0090)
- Import, export, and copying of the board.
- Notifications and Needs you items for board changes (PB-2).
- A visual design of the board beyond the existing elements of the desktop app and the card parts of 0090/FR-002 (A10). (modified by 0090)
- Split: editing, project, assignee, and delete moved to 0029; safe handling of two windows and a lost server moved to 0028; agent access moved to 0030.

Out of scope of 0028:

- Field-level merging of two windows' changes, and Undo.
- A retry that the office makes for the person; the person saves again.
- Changes of editing and agents (0029, 0030) beyond using these rules.

Out of scope of 0029:

- Undo of a delete, and ordering of cards inside a column (0027).
- Agent access to the board (0030).
- Labels, due dates, priorities, sub-tasks, and links between cards; comments come in 0090. (modified by 0090)
- A visual design of the form or the board beyond the existing elements and the card page of 0090. (modified by 0090)

Out of scope of 0030:

- Board access for a member agent or an agent without a role, except the card requests of the card assignee agent for its own cards (0090/FR-008, 0090/FR-012), and any agent action on the board other than reading it, making, editing, moving, and deleting cards, and the comment and attachment requests of 0090. (modified by 0090)
- A tree rule for the board: a lead changes the cards of the whole office, not only of its descendants (A3).
- A record of agent edits and moves in the action record; only deletes are recorded. The history of a card is its activity, kept with the card (0090/FR-009), not in the action record. (modified by 0090)

## Notes from Deviations

- **0027 and 0028: no requirement is deferred or changed.** The QA report lists eight findings fixed or accepted and eight defects (D-1 to D-8) fixed with tests.
- **Tasks view (0027/FR-001, modified by 0031).** The board opens from the Tasks row or the Tasks view tab of the window. The panel button and the scene button of 0027 no longer exist.
- **Conflict card and cap entry (0028/FR-001, 0028/FR-002, 0027/FR-006).** The desktop core first did not pass the stored card of a `Conflict` answer or the cap entry to the webview, so the board reloaded the list. The core now passes the answer's fields unchanged: the board shows the stored card of a `Conflict` at once, names an agent that changed it, and reads the cap from the cap entry.
- **Real-window residuals.** The cold machine start with 200 cards (0027/SC-005) was not run; the owner waived it on 2026-11-29 and accepted the 5 real restarts of 200 cards as the evidence (a recorded waiver, not a pass). The pointer drop and the 360 px width are proven by the browser e2e only, and the owner accepted that evidence on 2026-11-29. The Linux screen reader check is a residual (0027/A13), and the macOS and Windows hand rows are waived by the owner.
- **0029/SC-007: count correction.** The criterion read "30 cards (10 each, 5 with no project)" and "30 of 30", which do not add up (10 x 3 + 5 = 35). The text now reads 35 cards and 35 of 35, as the test checks. This corrects a count error and changes no behavior.
- **0029 and 0030: no requirement is deferred or changed.** The real run found no product defect. Three rows of their QA report are PARTIAL: 0029/SC-006 (no counted 10-of-10 trial of the live-region text within 1 second; each kind was read in the real run and in the browser tests), 0030/PB-4 (no traffic capture; a search of the board code finds no network client), and 0001/FR-011 (the agent details dialog was not opened; the request that it reads, `agent.actions`, was checked). The Linux screen reader check stays a residual (0027/A13), and the macOS and Windows hand rows are waived by the owner (2026-11-28).
- **0028 has no deviation of its own.** The evidence is in the QA report of both changes, and the archived 0027 spec lists its deviations.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0027-task-board - 2026-11-29
- 0028-safe-board-changes - 2026-11-29
- 0029-card-editing - 2026-11-30
- 0030-board-agent-access - 2026-11-30
- 0090-task-page - 2026-12-22 - modified the entries named under Modified requirements; its new entries are in [Task page](../task-page/SPEC.md)
- 0104-task-panel - 2026-12-23 - modified 0027/FR-005, 0029/FR-004, 0029/FR-005, and the term Saw; its new entries are in [Task page](../task-page/SPEC.md)
