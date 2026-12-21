# Task page

## Intent

A card of the task board opens from anywhere on it, reads well at a glance, and opens as a page with a title, property rows, and a body that is markdown and is edited with a markdown editor, while every safety rule of the board stays as it is. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Change specs merged here, in part:

- [0090-task-page](../changes/active/0090-task-page/SPEC.md), phase P1 (US1 to US4, FR-001 to FR-006). P1 is merged. The phases P2 (comments, activity, and attachments) and P3 (page extras) follow, and the change stays under `changes/active/` until the last one.

0090 modifies entries of [Task board](task-board.md); the final text of each is there.

## How to read this file

- An id such as `0090/FR-001` names the requirement `FR-001` of change 0090.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry. Ids of 0090 that this file does not hold yet (FR-007 and the later ones, US5 and the later stories, A5 to A8, A10, A12, and A13) come with the later phases, and a text here that names one is to be read with that in mind.
- Requirements removed by a later change: none.
- Modified requirements: none in this file. The entries that 0090 modifies in other files are in [Task board](task-board.md).

Changes of other capabilities that this file names:

- 0001: [Server and terminal](server-and-terminal.md)
- 0002: [Agent hierarchy and directives](agent-hierarchy.md)
- 0011: [Agent panel](agent-panel.md)
- 0015: [Upward reports](agent-reports.md)
- 0027, 0028, 0029, 0030: [Task board](task-board.md)
- 0036: [Keyboard shortcuts](keyboard-shortcuts.md)
- 0039: [File preview in a tab](file-browser.md)
- 0076: [Office mascots in the small icons](office-scene.md)
- 0083: [Theme palettes](app-appearance.md)

## Change 0090: The task as a page, with a markdown body (phase P1)

### Intent

A card of the task board (0027 to 0030) holds a title, a plain-text note, a status, a project, and an assignee. It opens only from its title, in a dialog that reads like a form. This part of the change gives the board a card that opens from anywhere on it and reads well at a glance, a task that opens as a page (title, property rows, body), and a body that is markdown and is edited with a markdown editor, and keeps every safety rule of the board as it is. The comments, the activity, and the attachments of a card come with the later phases of the change.

### Requirements

- **0090/FR-001** (US1): WHEN the person clicks any part of a card other than its Actions button and its action list, THE SYSTEM SHALL open the card page of that card, and SHALL NOT open it when the press starts a drag of the card or ends a text selection inside it; the keyboard ways to open a card of 0027/FR-005 stay.
- **0090/FR-002** (US2): THE SYSTEM SHALL show on each card its title, the excerpt of its body when it has one, its assignee's name with the picture of that agent (or its initials), its project under All projects (0029/FR-008), the number of its comments and of its attachments when not 0, and its changer with the time of its last change; SHALL show a hover state and a focus ring around the whole card; SHALL keep a contrast of at least 4.5:1 for text and 3:1 for the focus ring and the card edge in the Light and the Dark theme; and SHALL show every part as text or with a text equivalent for assistive technology, never by color alone.
- **0090/FR-003** (US3): WHEN the person opens a card, THE SYSTEM SHALL show the card page with, in this order: the title as its heading; the property rows Status, Assignee, Project, Last changed (changer and time), and Created (time); the rendered body; and the sections Attachments, Comments, and Activity as their stories ship, each with a text for its empty state; SHALL make the title, the body, and the properties editable in the page with Save and Cancel, under the rules of 0029/FR-001, 0029/FR-002, and 0029/FR-005; SHALL show a change of the card by another window or an agent within 2 seconds while the page is open; and WHEN the person closes the page with an unsaved edit, SHALL ask whether to discard it.
- **0090/FR-004** (US4): THE SYSTEM SHALL let the person edit the body with a markdown editor that shows the formatting while the person types, SHALL keep the body as markdown text under the text rules of a note, SHALL send no body change when the person did not change the body, and SHALL keep a body that the person did not edit byte for byte as it was.
- **0090/FR-005** (US4): THE SYSTEM SHALL render the body and every comment as markdown and, in the rendered text, in the markdown editor, and in text that the person pastes into the editor: SHALL show raw HTML, scripts, and event attributes as text and keep no HTML from a paste; SHALL run no script and load no resource from the network or the disk; SHALL show every image as its text and its address, never as a picture, and send an image paste to the attachment flow (FR-010), never into the text; SHALL make a link only of an address with the scheme `http`, `https`, or `mailto`, show its address on hover and focus, and WHEN the person activates it, open it with the system browser or mail program and never navigate the app window; SHALL show every other address as text; SHALL show a single line break as a line break; SHALL show each bidirectional format character and zero-width character of a text that an agent wrote in visible form, without a change of the kept text; and SHALL keep the direction characters of one text from changing the order of another text (0027/FR-003). The desktop app's own process SHALL open with the system program only an address with the scheme `http`, `https`, or `mailto`, whatever the page asks it to open, and SHALL refuse every other address.
- **0090/FR-006** (US4): THE SYSTEM SHALL keep the note of every card made before this change unchanged as its body, byte for byte, SHALL rewrite no kept note, and SHALL show every word of a plain-text note (each run of letters) in the rendered body in the order of the kept text; the shown text MAY differ from the kept text where markdown marks apply.

0090 also modifies entries of 0027 and 0029; their final text is in [Task board](task-board.md). The requirements FR-007 to FR-016 of 0090 (comments, activity, attachments, and page extras) come with the later phases.

### Preserved behaviors

- **0090/PB-1:** The board rules stay as they are: the four columns, the card cap, the text rules of a title and a note, the conflict rule of windows and agents, the project filter, the changer, and the announcements (0027/FR-001 to 0027/FR-010 as modified here, 0028/FR-001 to 0028/FR-006, 0029/FR-001 to 0029/FR-010, 0030/FR-003 to 0030/FR-006).
- **0090/PB-2:** A board change, a comment, an activity entry, and an attachment add no Needs you item and no notification (0027/PB-2). An agent that needs the person sends a report (0015/FR-007), which may name the card.
- **0090/PB-3:** A card, a comment, a mention, or an attachment types nothing into any terminal, sets no task text, and sends no directive (0027/PB-1, 0030/PB-3, 0011/FR-002, 0012).
- **0090/PB-4:** No office data, comments and attachments included, leaves the machine (0001/FR-005); the rendered text and the editor load nothing from the network (FR-005).
- **0090/PB-5:** The agent requests `board.list`, `board.get`, `board.create`, `board.update`, `board.move`, and `board.delete` keep their fields and answers; this change only adds fields to answers and adds requests.
- **0090/PB-6:** Every action of this change works from the keyboard (0001/FR-028), and the fixed widget keys of a card (`F2`, `Delete`, `Alt+Arrow`, `Enter`, `Escape`) stay (0036).
- **0090/PB-7:** The markdown file preview of 0039 keeps its isolated frame and its rules (0039/FR-006); this change does not use it for the body.

### Terms

| Term | Meaning |
| --- | --- |
| Board, card, column, status, window, kept, text rules of a title, text rules of a note | As defined in 0027. |
| Board agent, card version, changer, board change | As defined in 0030. |
| Saw | As defined in 0028. |
| Assignee, card project | As defined in 0029. |
| Card page | What opens when the person opens a card: the card shown as a page with its title, its property rows, its body, and its attachments, comments, and activity (FR-003). It replaces the card details of 0027 and the edit form of 0029 for an existing card. |
| Property row | One line of the card page that shows one field of the card with its name: Status, Assignee, Project, Last changed, Created. |
| Body | The note of a card (0027), read and written as markdown (FR-004). It keeps the text rules of a note. |
| Markdown | CommonMark with these extensions of GitHub Flavored Markdown: tables, task list items, strikethrough, and autolinks. |
| Rendered body | The body shown as formatted text under the rendering rules of FR-005. |
| Markdown editor | The editor of the body and of a comment, which shows formatting while the person types and keeps the text as markdown (FR-004, A3). |
| Excerpt | The first words of the body on a card, as plain text without markdown marks, at most two lines (FR-002). |
| Visible form | As defined in 0015: each control character, escape code, and bidirectional format character replaced with a visible sign (0015/FR-003). In this change it also covers zero-width characters, and a line feed and a tab of a body or a comment stay as they are. |

### User experience

- **Flow:** the person opens the Tasks view. Each card shows its title, an excerpt, the assignee with a picture, the project chip under All projects, and its last change. A click anywhere on a card, or Enter, opens the card page in the middle of the window: the title as a large heading, then the property rows as a two-column list of name and value, then the body. Edit makes the title and the body editable with the markdown editor in place; Save and Cancel sit at the end of the body. The page closes with Escape or Close.
- **States:**
  - Card: plain, hover, focus, being dragged, kept but not visible under this project (0029/FR-010).
  - Page loading: "Loading the task"; page failed: "The task could not be read" with Retry.
  - Body: rendered; empty ("No description. Add one"); in edit; refused (field and rule named); conflict (reason, typed text kept).
  - Discard question for an unsaved edit.
- **Accessibility:** the whole card is a pointer target, and its title stays the one keyboard stop of the card with the card's description (0027 today). The page is a dialog with the title as its name; focus goes to the title on open and back to the card on close. Each section has a heading. The editor is a labelled multi-line text box that does not trap Tab. Rendered links say that they open outside the app. Every state shows as text (0001/FR-028). Text contrast is at least 4.5:1 in both themes (FR-002). The page reflows at 360 px width and at 200% zoom with no sideways scroll.
- **Themes:** every new element takes its colors from the theme tokens of the app (0083), in the Light and the Dark mode, with no fixed color.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
| --- | --- | --- | --- |
| Card (extends 0027, 0029, 0030) | One task on the board. | adds: creation time, time of the last change; the note is read as markdown (the body) | As in 0027. |

The comment count and the attachment count of a card, and the entities Comment, Activity entry, and Attachment, come with the later phases.

### Success criteria

- **0090/SC-001:** On 10 cards, a click on 5 different parts of each (title, excerpt, assignee line, counts, empty space) opens the page 50 of 50 times; a click on the Actions button opens the page 0 of 10 times; 10 pointer drags to another column move 10 of 10 cards and open 0 pages; 10 text selections inside cards open 0 pages.
- **0090/SC-002:** A card with a body, an assignee, a project, 2 comments, and 1 attachment shows all 6 parts of FR-002; a card with only a title shows its title and last change and 0 counts; in the Light and the Dark theme, the title, the excerpt, the assignee name, the project, the counts, and the last change measure at least 4.5:1 against the card, and the focus ring and the card edge at least 3:1 against what is next to them (8 of 8 measures in each theme); the board shows 0 sideways scroll at 360 px and at 200% zoom.
- **0090/SC-003:** The page of a card shows the title, 5 property rows, the body, and the 3 sections in the order of FR-003 in 1 of 1 checks; with the keyboard alone the person opens a card, edits its title and body, saves, and closes the page with 0 pointer actions, and focus is on the card after close.
- **0090/SC-004:** A body with each of the 9 elements of US4/S2 renders each one (9 of 9); `board.get` answers the kept markdown byte for byte (1 of 1); opening and closing the editor of a card with no edit sends 0 body changes, and a body that an agent wrote stays byte for byte the same after the person changes only the title (1 of 1).
- **0090/SC-005:** Each of 10 hostile texts (a `script` element, an `img` with `onerror`, an `iframe`, a `javascript:` link, a `data:` link, a `file:` link, an image from `https`, a `style` element, an HTML comment that hides text, and a bidi override) is shown as a body, as a comment, and in the editor: 30 of 30 run nothing, raw markup shows as text, and the request record of the web view shows 0 requests to the network and 0 to the disk; a paste of the same 10 as HTML into the editor keeps 0 HTML elements (10 of 10); an `https` link opens in the system browser and the app window keeps its page (1 of 1); a request of the page to open a `file:` and a `javascript:` address is refused by the desktop app's own process (2 of 2).
- **0090/SC-006:** 20 notes made before this change, with single line breaks, lines that start with `-`, `#`, or `1.`, and text with `*` and `_`, keep 20 of 20 kept texts byte for byte, and for 20 of 20 every run of letters of the kept text appears in the rendered text in the same order.

### Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| A card has no body, no comments, no attachments. | Empty | Each section shows its empty text; the card shows no excerpt and no counts (FR-002, FR-003). |
| A body holds only markdown marks (for example `---` or `#`). | Boundary | It renders as the element it is; the excerpt shows nothing for it. |
| A body of 8,192 characters with a large table. | Boundary | It renders; the table scrolls inside its own box and the page does not scroll sideways. |
| A body or a comment holds raw HTML, a script, or a hostile link. | Invalid | Shown as text, nothing runs, nothing loads (FR-005). |
| A body holds a link to an attachment of the card, or an image. | Boundary | Shown as text with its address, never as a picture (FR-005, A9). |
| The person edits the body while an agent edits it. | Concurrent | The first kept change wins; the other is refused under 0028/FR-001 with the typed text kept. |
| The card is deleted while its page is open. | Concurrent | The page says that the card was deleted (by whom when an agent), offers to copy the typed text, and closes on the person's choice. |
| A body or a comment of an agent holds a bidi override or a zero-width character. | Invalid | Shown in visible form; the kept text is not changed (FR-005). |

### Assumptions

- **0090/A1:** The body keeps the text rules of a note, with at most 8,192 characters, so the agent requests and the limits of 0027 stay. Long progress talk goes into comments.
- **0090/A2:** A single line break shows as a line break (as on common code hosts), so that plain notes made before this change read as before without a rewrite (FR-006).
- **0090/A3:** The editor shows formatting while the person types (a what-you-see editor) and keeps markdown text; a markdown source view is not part of this change. The library choice is in [research.md](../changes/active/0090-task-page/research.md). The plan checks that the editor keeps the marks of lines that the person did not touch; it cannot, and Notes from Deviations records that as a deviation of FR-004.
- **0090/A4:** The card page opens in the middle of the window over the board, as the dialogs of the app do (0045); the owner picks the final place from the mockup of the plan.
- **0090/A7:** Comments, activity, and attachments of a card are read when its page opens, like the note today (0027 D6); `board.list` adds only the two counts and, for the person's windows, the start of the note (Notes from Deviations).
- **0090/A9:** An attached image shows in the Attachments section, not inside the body; a link from the body to an attachment is a later change.
- **0090/A11:** Times show as relative text ("5 minutes ago") with the full date and time for assistive technology and on hover.

### Out of scope

- Links between cards, sub-tasks, labels, due dates, priorities, and custom properties.
- A history of the body text (versions and diffs), and Undo.
- Linking a card to a task session of 0052.
- Images inside the body, and links from the body to attachments (A9).
- Search of bodies, comments, and attachments.
- Split: proposed 0090 (card, page, and markdown body: US1 to US4), 0091 (comments and activity: US5, US6), 0092 (attachments: US7), and 0093 (page extras: US8 to US11), shipped in that order; kept as one at the owner's request for one spec with stories that ship in phases. The plan ships one phase per pull request in the order P1 (US1 to US4), P2 (US5, US6), P2 (US7), P3 (US8 to US11).

The Out of scope lines of the later phases are added with them.

### Notes from Deviations

- **0090/FR-004, Deviation 1:** an edit of the body may rewrite the marks of lines that the person did not touch; an untouched body is never sent and stays byte for byte. Found by the plan checks: the pinned editor has no `preserveSource` option. The rewrite covers marks only: in the round trip of 30 texts, no run of letters was lost.
- **0090/FR-002, A7, Deviation 4:** the board list and the card change event carry `body_start`, the first 300 characters of the note, cut on a character boundary, for the person's windows only; the full note stays out of the list, and the agent `board.list` and its answers do not change (0090/PB-5: a field is only added). Reason: FR-002 asks for an excerpt on each card, and the list carried no note to make it from. Decided on the owner's behalf, 2026-12-20.
- **Phase P1 and the counts.** Until the later phases ship, a card has no comments and no attachments, so the counts of FR-002 and the sections Attachments, Comments, and Activity of FR-003 do not show yet. The parts of SC-002 and SC-003 that name them are proven when those phases ship.
- **Edge cases, user stories, and the clarifications** are in the change spec.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0090-task-page - 2026-12-20 - phase P1 only (FR-001 to FR-006); the change is not archived yet, and its phases P2 and P3 follow; modified entries of 0027 and 0029, whose final text is in [Task board](task-board.md)
