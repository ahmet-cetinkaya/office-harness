# Task page

## Intent

A card of the task board opens from anywhere on it, reads well at a glance, and opens as a page with a title, property rows, and a body that is markdown and is edited with a markdown editor, while every safety rule of the board stays as it is. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Change specs merged here:

- [0090-task-page](../../changes/archive/0090-task-page/SPEC.md), whole.
- [0105-attachments-in-project-folder](../../changes/archive/0105-attachments-in-project-folder/SPEC.md), whole, with its [QA report](../../changes/archive/0105-attachments-in-project-folder/qa-report.md).

0090 modifies entries of [Task board](../task-board/SPEC.md); the final text of each is there.

## How to read this file

- An id such as `0090/FR-001` names the requirement `FR-001` of change 0090.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0090/FR-012, its term Copy folder, 0090/A13, and the lines of US7 and of the edge cases that name the folder of the agent, by 0105. The entries that 0090 modifies in other files are in [Task board](../task-board/SPEC.md).

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0015: [Upward reports](../agent-reports/SPEC.md)
- 0027, 0028, 0029, 0030: [Task board](../task-board/SPEC.md)
- 0036: [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md)
- 0039: [File preview in a tab](../file-browser/SPEC.md)
- 0076: [Office mascots in the small icons](../office-scene/SPEC.md)
- 0097: [Folder of a project](../organization-view/SPEC.md)
- 0083: [Theme palettes](../app-appearance/SPEC.md)

## Change 0090: The task as a page, with a markdown body, comments, activity, and attachments

### Intent

A card of the task board (0027 to 0030) holds a title, a plain-text note, a status, a project, and an assignee. It opens only from its title, in a dialog that reads like a form. This part of the change gives the board a card that opens from anywhere on it and reads well at a glance, a task that opens as a page (title, property rows, body), and a body that is markdown and is edited with a markdown editor, and keeps every safety rule of the board as it is. The page holds the comments, the activity, and the attachments of the card, its fields change in their place, and the board works from the keyboard.

### User stories 7 to 11

**US7: Files are attached to a task (Priority: P2).** Screenshots, logs, and documents that belong to a task live in folders and chats today. The person adds files to a card by the file picker, a drop, or a paste, and sees each one with its name, type, size, author, and time. An image shows inside the page, and a text file shows as plain text. A PDF opens with the system program or is saved as a copy, and a zip file is only saved as a copy. A file that breaks a rule is refused with the rule named. The person removes an attachment after a confirmation. A board agent or the card assignee agent adds a file from the folder that it works in and gets a copy of an attachment in the copy folder there. Deleting a card names the comments and attachments that go with it.

**US8: Properties are changed in place (Priority: P3).** On the card page the person changes Status, Assignee, and Project in their rows, and the title in its place, with no Edit step. Each choice is one change. Escape restores the value.

**US9: The editor has a formatting toolbar and slash commands (Priority: P3).** The person formats with a toolbar, with its keys, or with the list of blocks that opens on `/`, all with the keyboard alone.

**US10: The person mentions an agent in a comment (Priority: P3).** `@` offers the agents by name. The kept comment shows each mention as the name of the agent and answers its id to agents. Nothing is sent, and a mention gives no access.

**US11: The board works fully from the keyboard (Priority: P3).** The arrow keys, Home, and End move the focus between cards, and the page goes to the next and the previous card of the column.

The scenarios of each story are in the change spec.

### Requirements

- **0090/FR-001** (US1): WHEN the person clicks any part of a card other than its Actions button and its action list, THE SYSTEM SHALL open the card page of that card, and SHALL NOT open it when the press starts a drag of the card or ends a text selection inside it; the keyboard ways to open a card of 0027/FR-005 stay.
- **0090/FR-002** (US2): THE SYSTEM SHALL show on each card its title, the excerpt of its body when it has one, its assignee's name with the picture of that agent (or its initials), its project under All projects (0029/FR-008), the number of its comments and of its attachments when not 0, and its changer with the time of its last change; SHALL show a hover state and a focus ring around the whole card; SHALL keep a contrast of at least 4.5:1 for text and 3:1 for the focus ring and the card edge in the Light and the Dark theme; and SHALL show every part as text or with a text equivalent for assistive technology, never by color alone.
- **0090/FR-003** (US3): WHEN the person opens a card, THE SYSTEM SHALL show the card page with, in this order: the title as its heading; the property rows Status, Assignee, Project, Last changed (changer and time), and Created (time); the rendered body; and the sections Attachments, Comments, and Activity as their stories ship, each with a text for its empty state; SHALL make the title, the body, and the properties editable in the page with Save and Cancel, under the rules of 0029/FR-001, 0029/FR-002, and 0029/FR-005; SHALL show a change of the card by another window or an agent within 2 seconds while the page is open; and WHEN the person closes the page with an unsaved edit, SHALL ask whether to discard it.
- **0090/FR-004** (US4): THE SYSTEM SHALL let the person edit the body with a markdown editor that shows the formatting while the person types, SHALL keep the body as markdown text under the text rules of a note, SHALL send no body change when the person did not change the body, and SHALL keep a body that the person did not edit byte for byte as it was.
- **0090/FR-005** (US4): THE SYSTEM SHALL render the body and every comment as markdown and, in the rendered text, in the markdown editor, and in text that the person pastes into the editor: SHALL show raw HTML, scripts, and event attributes as text and keep no HTML from a paste; SHALL run no script and load no resource from the network or the disk; SHALL show every image as its text and its address, never as a picture, and send an image paste to the attachment flow (FR-010), never into the text; SHALL make a link only of an address with the scheme `http`, `https`, or `mailto`, show its address on hover and focus, and WHEN the person activates it, open it with the system browser or mail program and never navigate the app window; SHALL show every other address as text; SHALL show a single line break as a line break; SHALL show each bidirectional format character and zero-width character of a text that an agent wrote in visible form, without a change of the kept text; and SHALL keep the direction characters of one text from changing the order of another text (0027/FR-003). The desktop app's own process SHALL open with the system program only an address with the scheme `http`, `https`, or `mailto`, whatever the page asks it to open, and SHALL refuse every other address.
- **0090/FR-006** (US4): THE SYSTEM SHALL keep the note of every card made before this change unchanged as its body, byte for byte, SHALL rewrite no kept note, and SHALL show every word of a plain-text note (each run of letters) in the rendered body in the order of the kept text; the shown text MAY differ from the kept text where markdown marks apply.

- **0090/FR-007** (US5): WHEN the person posts a comment on a card, THE SYSTEM SHALL keep it only IF its text meets the text rules of a note with at most 4,000 characters and is not blank, and the card holds fewer than 500 comments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing, name the rule, and keep the typed text; THE SYSTEM SHALL show the comments of a card oldest first, each with its author and its time on a line that the office writes outside the rendered text, so that no comment text can show as an author, and its rendered text (FR-005), in every open window within 2 seconds; SHALL let the person edit and delete their own comments and delete an agent's comment after a confirmation that names the author; SHALL NOT let a comment change the card version or count as a change of the card for 0028/FR-001; and SHALL announce a comment that the person posted in a window once in that window (0027/FR-010) and no comment of an agent.
- **0090/FR-008** (US5): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, read the card with its comments (each with the ids of the agents that it mentions) and add a comment to it on its own connection, and SHALL let the card assignee agent list the cards of which it is the assignee, without their bodies; each under the rules of FR-007, the holds of 0007, and the rate limit for board changes (0007/FR-007, each kept comment one board change); IF any other agent asks to read or list a card or to comment on it, an archived agent asks (0044/FR-004), or an agent asks to edit or delete a comment, THEN THE SYSTEM SHALL refuse it, tell the agent the reason, and record the refusal (0002/FR-009); and an agent comment SHALL type nothing into any terminal, set no task text, and add no Needs you item and no notification.
- **0090/FR-009** (US6): THE SYSTEM SHALL keep for each card its activity: one entry for its creation, each change of its title, body, status, project, or assignee (an office clear of 0029/FR-003 included), each attachment added or removed, each copy of an attachment that an agent got (FR-012), and each comment removed, each with what changed (for a move, the old and the new column; for the body, only that it changed), who did it (the person, an agent by its name then, or the office), and the time; SHALL show it newest first in the card page, at most the last 500 entries; and SHALL start the activity of a card made before this change with one entry that says that its earlier history was not kept.
- **0090/FR-010** (US7): WHEN the person adds files to a card by the file picker, a drop, or a paste, THE SYSTEM SHALL keep each file only IF it is a regular file, its type is an allowed type by its name and, for images and PDF, by its content, it is at most 10 MB, the card then holds at most 20 attachments, and the office then holds at most 1 GB of attachments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing of that file and name the file and the rule; THE SYSTEM SHALL list each attachment with its name in visible form, type, size, author, and time; SHALL show an image inside the app with no script and nothing loaded from elsewhere, a text file (a `.md` file included) as plain text under 0016/FR-009 and never in the markdown frame of 0039, offer for a PDF to open it with the system program for its type or to save a copy, and offer for a zip file only to save a copy; SHALL NOT read or check the content of a text or zip file beyond its type; SHALL let the person remove an attachment after a confirmation; and SHALL NOT let an attachment added or removed change the card version or the changer of the card.
- **0090/FR-011** (US7): THE SYSTEM SHALL keep each attachment in the data folder of the office, readable only by the OS user who owns the office, never in a working folder of an agent or in a repository (a copy that an agent gets under FR-012 is the agent's file, not the kept attachment); SHALL keep the place of a file independent of its name, so that no name, path part, or link in it changes where the file is kept; SHALL keep either the whole file or nothing; WHEN a card is deleted, SHALL delete its comments, activity, and attachment files, and the confirmation of 0029/FR-004 SHALL name the number of comments and attachments; and IF a kept file is missing, THEN THE SYSTEM SHALL show that the file is missing and let the person remove the entry.
- **0090/FR-012** (US7): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, list the attachments of the card, add a regular file from inside its folder now (0105 Terms) as an attachment under the rules of FR-010, and get a copy of an attachment, each under the holds of 0007 and the rate limit for board changes (each kept attachment and each copy one board change); THE SYSTEM SHALL put a copy only in the copy folder of the agent's folder now, which it makes when it is missing, together with one file `.gitignore` in it that keeps git from listing the copies, under a name that it makes from the attachment id and the name in visible form with every path separator and every leading dot replaced, and SHALL answer the path; THE SYSTEM SHALL make that `.gitignore` only when it makes the copy folder itself and never over a file, so that a copy folder that the office makes appears with its complete `.gitignore` or not at all, SHALL make the two under another name of the office first, a folder that holds at most the `.gitignore` and that a stop of the office may leave, SHALL never replace a folder or file that is there, and SHALL write nothing else in a working folder or a project folder and nothing in a CLI's configuration (0001/FR-021); IF the file to add resolves outside the agent's folder now or inside the data folder of the office, the copy folder resolves inside that data folder (for both, except the worktree there that holds the agent's folder now), the file to add is not a regular file, a part of the path to the copy (the copy folder included) is a link or is not a folder, a file of the copy's name exists, the agent has no folder now, or the agent may not read the card (FR-008), THEN THE SYSTEM SHALL refuse it, write nothing, tell the agent the reason, and record the refusal; the reason for the data folder is one fixed text that does not tell whether the file exists. Every board agent and the card assignee agent can read every attachment of the card; the office does not scan an attachment for secret values. (modified by 0105)
- **0090/FR-013** (US8): WHEN the person activates the value of the Status, Assignee, or Project row or the title in the card page, THE SYSTEM SHALL let the person change it in place, and SHALL keep each choice as one change under the rules of 0027/FR-007, 0029/FR-001, 0029/FR-002, and 0029/FR-005, with Escape restoring the value before the change.
- **0090/FR-014** (US9): THE SYSTEM SHALL give the markdown editor a formatting toolbar for bold, italic, strikethrough, inline code, link, headings, lists, task list, quote, and code block, each with a keyboard shortcut and an accessible name, and a block list that opens on `/` at the start of a line, works with the arrow keys, Enter, and Escape, and announces the active choice.
- **0090/FR-015** (US10): WHEN the person types `@` in a comment, THE SYSTEM SHALL offer the agents of the office by name; WHEN a comment with mentions is kept, by the person or by an agent, THE SYSTEM SHALL show each mention as the agent's name, keep the ids of the mentioned agents with the comment, and answer them in the agent read of the card (FR-008); and SHALL send nothing to a mentioned agent: no directive, no terminal input, no task text, no Needs you item, and no notification, and a mention SHALL give no access to a card.
- **0090/FR-016** (US11): WHILE a card has focus, THE SYSTEM SHALL move focus with Up and Down to the previous and next card of the column, with Left and Right to the card at the nearest place of the previous and next column, and with Home and End to the first and last card of the column; and in the card page SHALL offer keys to show the previous and next card of the column, listed with the fixed widget keys of 0036.

0090 also modifies entries of 0002, 0007, 0026, 0027, 0028, 0029, 0030, and 0061; the final text of those of the task board is in [Task board](../task-board/SPEC.md), and the others are in their own living files.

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
| Comment | A text that the person or an agent adds to a card, with its author and its time (FR-007, FR-008). |
| Author | Who added a comment: the person, or an agent by the name that it had when it added the comment. |
| Card assignee agent | The agent that is the assignee of a card at the moment of a request. |
| Attachment | A file that the person or an agent added to a card, kept by the office (FR-010 to FR-012). |
| Allowed type | A file type that the office accepts as an attachment (A6). |
| Folder now | The folder that an agent works in: for a folder agent, the folder of its running session, else the folder of its project; for every other agent, its own working folder, which is the worktree for an agent with one. An agent with none of these has no folder now. (0105) |
| Copy folder | The folder `.office-attachments` inside the agent's folder now, where the office puts the copies of attachments that the agent asks for (FR-012). |
| Activity | The list of what happened to one card: its creation, each change of a field, each move, each attachment added or removed, and each comment removed, with who did it and when (FR-009). |
| Card page | What opens when the person opens a card: the card shown as a page with its title, its property rows, its body, and its attachments, comments, and activity (FR-003). It replaces the card details of 0027 and the edit form of 0029 for an existing card. |
| Property row | One line of the card page that shows one field of the card with its name: Status, Assignee, Project, Last changed, Created. |
| Body | The note of a card (0027), read and written as markdown (FR-004). It keeps the text rules of a note. |
| Markdown | CommonMark with these extensions of GitHub Flavored Markdown: tables, task list items, strikethrough, and autolinks. |
| Rendered body | The body shown as formatted text under the rendering rules of FR-005. |
| Markdown editor | The editor of the body and of a comment, which shows formatting while the person types and keeps the text as markdown (FR-004, A3). |
| Excerpt | The first words of the body on a card, as plain text without markdown marks, at most two lines (FR-002). |
| Visible form | As defined in 0015: each control character, escape code, and bidirectional format character replaced with a visible sign (0015/FR-003). In this change it also covers zero-width characters, and a line feed and a tab of a body or a comment stay as they are. |

### User experience

- **Flow:** the person opens the Tasks view. Each card shows its title, an excerpt, the assignee with a picture, the project chip under All projects, the count of its comments when not 0, and its last change. A click anywhere on a card, or Enter, opens the card page in the middle of the window: the title as a large heading, then the property rows as a two-column list of name and value, then the body, then Comments (with a comment box at the end) and Activity. Edit makes the title and the body editable with the markdown editor in place; Save and Cancel sit at the end of the body. The page closes with Escape or Close.
- **States:**
  - Card: plain, hover, focus, being dragged, kept but not visible under this project (0029/FR-010).
  - Page loading: "Loading the task"; page failed: "The task could not be read" with Retry.
  - Body: rendered; empty ("No description. Add one"); in edit; refused (field and rule named); conflict (reason, typed text kept).
  - Comments: none ("No comments yet"); list; posting; refused (rule named); the cap reached (500, posting off with the reason).
  - Activity: list; earlier history not kept (first entry); older entries removed ("Older entries were removed; the last 500 are shown.").
  - Discard question for an unsaved edit.
- **Accessibility:** the whole card is a pointer target, and its title stays the one keyboard stop of the card with the card's description (0027 today). The page is a dialog with the title as its name; focus goes to the title on open and back to the card on close. Each section has a heading. The editor is a labelled multi-line text box that does not trap Tab. Rendered links say that they open outside the app. Every state shows as text (0001/FR-028). Text contrast is at least 4.5:1 in both themes (FR-002). The page reflows at 360 px width and at 200% zoom with no sideways scroll.
- **Themes:** every new element takes its colors from the theme tokens of the app (0083), in the Light and the Dark mode, with no fixed color.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
| --- | --- | --- | --- |
| Card (extends 0027, 0029, 0030) | One task on the board. | adds: creation time, time of the last change, comment count, attachment count; the note is read as markdown (the body) | As in 0027. Owns its comments and activity; they go with it on delete. |
| Comment | One comment on a card. | text (markdown, at most 4,000 characters), author (person or agent name then), time, edited time, ids of the mentioned agents | Unique id. Belongs to one card, at most 500 per card. Does not change the card version. |
| Activity entry | One thing that happened to a card. | kind (created, title, body, status, project, assignee, comment removed, attachment added, attachment removed, attachment copied), old and new value where it applies (not the body text), actor (person, agent name then, office), time | Belongs to one card; the last 500 are shown. |
| Attachment | One file of a card. | name in visible form, type, size, author, time, kept file | Unique id. Belongs to one card, at most 20 per card, at most 10 MB; at most 1 GB for the office. The kept file is in the data folder. |

The card keeps a comment count and an attachment count.

### Success criteria

- **0090/SC-001:** On 10 cards, a click on 5 different parts of each (title, excerpt, assignee line, counts, empty space) opens the page 50 of 50 times; a click on the Actions button opens the page 0 of 10 times; 10 pointer drags to another column move 10 of 10 cards and open 0 pages; 10 text selections inside cards open 0 pages.
- **0090/SC-002:** A card with a body, an assignee, a project, 2 comments, and 1 attachment shows all 6 parts of FR-002; a card with only a title shows its title and last change and 0 counts; in the Light and the Dark theme, the title, the excerpt, the assignee name, the project, the counts, and the last change measure at least 4.5:1 against the card, and the focus ring and the card edge at least 3:1 against what is next to them (8 of 8 measures in each theme); the board shows 0 sideways scroll at 360 px and at 200% zoom.
- **0090/SC-003:** The page of a card shows the title, 5 property rows, the body, and the 3 sections in the order of FR-003 in 1 of 1 checks; with the keyboard alone the person opens a card, edits its title and body, saves, and closes the page with 0 pointer actions, and focus is on the card after close.
- **0090/SC-004:** A body with each of the 9 elements of US4/S2 renders each one (9 of 9); `board.get` answers the kept markdown byte for byte (1 of 1); opening and closing the editor of a card with no edit sends 0 body changes, and a body that an agent wrote stays byte for byte the same after the person changes only the title (1 of 1).
- **0090/SC-005:** Each of 10 hostile texts (a `script` element, an `img` with `onerror`, an `iframe`, a `javascript:` link, a `data:` link, a `file:` link, an image from `https`, a `style` element, an HTML comment that hides text, and a bidi override) is shown as a body, as a comment, and in the editor: 30 of 30 run nothing, raw markup shows as text, and the request record of the web view shows 0 requests to the network and 0 to the disk; a paste of the same 10 as HTML into the editor keeps 0 HTML elements (10 of 10); an `https` link opens in the system browser and the app window keeps its page (1 of 1); a request of the page to open a `file:` and a `javascript:` address is refused by the desktop app's own process (2 of 2).
- **0090/SC-006:** 20 notes made before this change, with single line breaks, lines that start with `-`, `#`, or `1.`, and text with `*` and `_`, keep 20 of 20 kept texts byte for byte, and for 20 of 20 every run of letters of the kept text appears in the rendered text in the same order.
- **0090/SC-007:** The person, a board agent, and a card assignee agent each post a comment: 3 of 3 show in a second window within 2 seconds with author and time; an open body edit in that second window still saves (1 of 1, no conflict); a comment of 4,001 characters, a blank comment, and the 501st comment are refused with the rule named (3 of 3); 3 requests of a member that is not the assignee are refused and recorded (3 of 3); agent comments add 0 Needs you items, 0 notifications, 0 terminal inputs, and 0 announcements.
- **0090/SC-008:** After a card is made, moved, its assignee changed by a board agent, its body edited, an attachment added and removed, and a comment removed, Activity holds 7 entries, newest first, each with the change, the actor, and the time, and the body entry holds no body text; a card made before this change starts with the "not kept" entry (1 of 1).
- **0090/SC-009:** Of 6 attachments (PNG, JPEG, PDF, text, log, zip), 6 of 6 are kept and listed; the PNG and JPEG show inside the app, the text and log as plain text; a file of 10 MB plus 1 byte, a `.sh` file, an SVG, a `.png` whose content is not an image, the 21st file of a card, and a file past the office total are refused with the rule named (6 of 6) and leave 0 files in the data folder; a file named `../../x.png` is kept inside the attachment place (1 of 1).
- **0090/SC-010:** An agent adds a file from its working folder (kept), and from a path outside it, through a link that points outside it, and from a named pipe (3 of 3 refused and recorded), and gets a copy of an attachment (1 of 1, in the copy folder, path in the answer, one activity entry); copies of attachments named `../x`, `.git/hooks/pre-commit`, and `.claude/settings.json` land in the copy folder under names with no separator and no leading dot (3 of 3), and 0 files change outside the copy folder; a copy that would overwrite a file and a copy whose copy folder is a link are refused (2 of 2); of 21 comments, attachments, and copies of one agent in 60 seconds the 21st is refused by the rate limit (1 of 1). Deleting a card with 3 comments and 2 attachments names "3 comments and 2 attachments" in the confirmation and leaves 0 of its files in the data folder.
- **0090/SC-011:** With the keyboard alone, the person changes Status, Assignee, and Project in place (US8), makes a word bold with the toolbar and a line a task list with `/` (US9; the kept markdown holds `**word**` and a line that starts with `- [ ] `), mentions an agent (US10), and walks the board with the arrow keys, Home, and End (US11), each with 0 pointer actions; a posted comment that mentions 2 agents sends 0 directives, 0 terminal inputs, and 0 task text changes, and the agent read of the card answers both ids (2 of 2).
- **0090/SC-012:** The tests of 0027, 0028, 0029, and 0030 pass with the modified entries, and the tests of 0002, 0007, 0026, 0039, and 0061 pass unchanged except for the rows of the modified entries; an agent comment and an agent body that hold a granted secret value are kept and answered with `[secret NAME]` (2 of 2); the export and the import results name comments, activity, and attachments as not carried (2 of 2).
- **0090/SC-013:** A change of an open card by another window and by an agent shows in the page within 2 seconds (10 of 10 each); a file whose keeping fails half way (the disk full) leaves 0 bytes of it in the data folder (1 of 1); a kept file removed by hand shows as missing and its entry can be removed (1 of 1).
- **0090/SC-014:** With a screen reader, the toolbar actions, the block list on `/`, and its active choice are announced by name (3 of 3 kinds); on a board of 3 columns with 5 cards each, Up, Down, Left, Right, Home, and End move focus as FR-016 says (6 of 6 keys), and the next and previous keys of the page show the next and previous card (2 of 2).

### Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| A card has no body, no comments, no attachments. | Empty | Each section shows its empty text; the card shows no excerpt and no counts (FR-002, FR-003). |
| A body holds only markdown marks (for example `---` or `#`). | Boundary | It renders as the element it is; the excerpt shows nothing for it. |
| A body of 8,192 characters with a large table. | Boundary | It renders; the table scrolls inside its own box and the page does not scroll sideways. |
| The person edits the body while an agent comments on the card. | Concurrent | Both are kept; a comment does not change the card version (FR-007). |
| A body or a comment holds raw HTML, a script, or a hostile link. | Invalid | Shown as text, nothing runs, nothing loads (FR-005). |
| A body holds a link to an attachment of the card, or an image. | Boundary | Shown as text with its address, never as a picture (FR-005, A9). |
| The assignee of a card changes while that agent comments. | Boundary | Each request is judged by the assignee at that request (0030/A1). |
| An agent that wrote comments is renamed or deleted. | Boundary | The comments keep the name it had (as the changer, 0030/FR-005). |
| The person edits the body while an agent edits it. | Concurrent | The first kept change wins; the other is refused under 0028/FR-001 with the typed text kept. |
| The card is deleted while its page is open. | Concurrent | The page says that the card was deleted (by whom when an agent), offers to copy the typed text, and closes on the person's choice. |
| A body or a comment of an agent holds a bidi override or a zero-width character. | Invalid | Shown in visible form; the kept text is not changed (FR-005). |
| An agent comments 21 times in 60 seconds. | Failure | The 21st is refused by the rate limit and recorded (FR-008). |
| A comment of an agent starts with a line that reads like an author ("You, 5 minutes ago"). | Invalid | The office writes the author line outside the rendered text, so the comment shows as text under the agent's name (FR-007). |
| The card assignee agent is archived. | Boundary | Its requests are refused as every request of an archived agent is (0044/FR-004, FR-008). |
| A member that is not the assignee asks to read a card. | Unauthorized | Refused and recorded (FR-008). |
| A file of an allowed name has other content (a script named `.png`). | Invalid | Refused by its content (FR-010). |
| A file name has path parts, control characters, or bidi marks. | Invalid | The file is kept in its own place; the name shows in visible form (FR-010, FR-011). |
| The disk is full while a file is kept. | Failure | Nothing of the file stays; the person sees the reason (FR-011). |
| A kept file is removed from the data folder by hand. | Failure | The entry shows that the file is missing and can be removed (FR-011). |
| An agent asks to add `/home/user/.ssh/id_rsa`. | Unauthorized | Refused, outside the agent's folder now, and recorded (FR-012). |
| An agent asks for a copy of an attachment named `../x`, `.git/hooks/pre-commit`, or `.claude/settings.json`. | Invalid | The copy lands in the copy folder under a name with no separator and no leading dot; nothing outside the copy folder changes (FR-012). |
| The copy folder or a part of the path to it is a link. | Unauthorized | Refused, nothing written, and recorded (FR-012). |
| An agent asks to add a named pipe or a device file from its folder now. | Invalid | Refused: not a regular file (FR-012). |
| A card is deleted after an agent got copies of its attachments. | Boundary | The copies in the agent's copy folder stay; they are the agent's files, and the office does not delete them. |
| The server is not reachable when the person posts a comment or adds a file. | Failure | The comment or file is not shown as kept; the typed text stays and the reason shows (0028/FR-002). |
| The office restores a backup. | Boundary | Comments, activity, and attachments are not carried in this change, and the export and import results say so; the attachment total starts at 0 (A8, 0061/FR-008 as modified). |
| A mentioned agent is renamed or deleted. | Boundary | The mention shows the name that the agent has now, or the name that it had with a note that it was deleted; nothing is sent (FR-015). |

### Assumptions

- **0090/A1:** The body keeps the text rules of a note, with at most 8,192 characters, so the agent requests and the limits of 0027 stay. Long progress talk goes into comments.
- **0090/A2:** A single line break shows as a line break (as on common code hosts), so that plain notes made before this change read as before without a rewrite (FR-006).
- **0090/A3:** The editor shows formatting while the person types (a what-you-see editor) and keeps markdown text; a markdown source view is not part of this change. The library choice is in [research.md](../../changes/archive/0090-task-page/research.md). The plan checks that the editor keeps the marks of lines that the person did not touch; it cannot, and Notes from Deviations records that as a deviation of FR-004.
- **0090/A4:** The card page opens in the middle of the window over the board, as the dialogs of the app do (0045); the owner picks the final place from the mockup of the plan.
- **0090/A5:** The card assignee agent may list the cards of which it is the assignee, and read only those cards and their comments, and add comments; it may not edit, move, or delete a card. Its comments reach every board agent, outside the agent tree of 0002; this is accepted, because the work of a task belongs on the task and the member still cannot change the card. Decision Q1.

- **0090/A6:** Allowed types: images (PNG, JPEG, GIF, WebP), PDF, text (`txt`, `md`, `log`, `csv`, `json`, `yaml`, `yml`, `toml`, `diff`, `patch`), and `zip`. SVG, HTML, and programs or scripts of any kind are not allowed. A zip file is offered only as "Save a copy", never opened with a system program. Limits: 10 MB per file, 20 files per card, 1 GB per office. Decision Q2.
- **0090/A7:** Comments, activity, and attachments of a card are read when its page opens, like the note today (0027 D6); `board.list` adds only the two counts and, for the person's windows, the start of the note (Notes from Deviations).
- **0090/A8:** The office backup of 0061 does not carry comments, activity, or attachments in this change; a restored office has cards without them, and the export and import results tell the person so (0061/FR-008 as modified), so nothing is lost without notice. A later format version of the backup carries them; it is a follow-up item of this change.
- **0090/A9:** An attached image shows in the Attachments section, not inside the body; a link from the body to an attachment is a later change.
- **0090/A10:** A mention sends nothing to the mentioned agent. A directive from a comment would set the agent's task text (0011/FR-002) and would need a person sender that the directive rules of 0012 do not have, and a directive from an agent's comment would pass the tree rules of 0002. The person who wants an agent to act sends a directive as today.
- **0090/A11:** Times show as relative text ("5 minutes ago") with the full date and time for assistive technology and on hover.
- **0090/A12:** Text that an agent writes on the board is cleaned of secret values before it is kept (0026/FR-012 as modified).
- **0090/A13:** The copy folder is a fixed folder of the agent's folder now, so that a copy never lands in a CLI's configuration, a repository's own data, or a file that the agent did not ask for; the agent asks for the copy, and the copy is the agent's file from then on.

### Out of scope

- Links between cards, sub-tasks, labels, due dates, priorities, and custom properties.
- A history of the body text (versions and diffs), and Undo.
- Linking a card to a task session of 0052.
- Images inside the body, and links from the body to attachments (A9).
- Search of bodies, comments, and attachments.
- Reactions on comments, threads of replies, and comment edits by agents.
- Carrying comments, activity, and attachments in the office backup (A8).
- Opening an attachment inside the app for types other than images and text.
- Notifications and Needs you items for comments (PB-2; decision Q4).
- Split: proposed 0090 (card, page, and markdown body: US1 to US4), 0091 (comments and activity: US5, US6), 0092 (attachments: US7), and 0093 (page extras: US8 to US11), shipped in that order; kept as one at the owner's request for one spec with stories that ship in phases. The plan ships one phase per pull request in the order P1 (US1 to US4), P2 (US5, US6), P2 (US7), P3 (US8 to US11).

- A directive, a notification, or access to a card from a mention (FR-015, A10).

### Notes from Deviations

- **Deviation 5 (FR-015):** an edit of a comment keeps the mention of an agent that was deleted since, as the edge case of a deleted agent asks; the plan kept only the ids of agents that exist. A new comment still keeps only the ids of agents that exist. Decided on the owner's behalf on 2026-12-22: the edge case for a deleted agent asks for it.
- **Deviation 6 (FR-013):** the title changes through a "Change title" button beside it, not by activating the title itself, because the heading takes the first focus of the page.
- The formatting toolbar and its keys: Bold `Ctrl+B`, Italic `Ctrl+I`, Strikethrough `Ctrl+Alt+X`, Inline code `Ctrl+E`, Link `Ctrl+K`, H1 to H3 heading `Ctrl+Alt+1` to `Ctrl+Alt+3`, Numbered list `Ctrl+Alt+7`, Bullet list `Ctrl+Alt+8`, Task list `Ctrl+Alt+9`, Quote `Ctrl+Shift+B`, Code block `Ctrl+Alt+C`; on macOS `Cmd` stands for `Ctrl`. A comment has the toolbar and no list on `/`.
- **0090/FR-004, Deviation 1:** an edit of the body may rewrite the marks of lines that the person did not touch; an untouched body is never sent and stays byte for byte. Found by the plan checks: the pinned editor has no `preserveSource` option. The rewrite covers marks only: in the round trip of 30 texts, no run of letters was lost.
- **0090/FR-002, A7, Deviation 4:** the board list and the card change event carry `body_start`, the first 300 characters of the note, cut on a character boundary, for the person's windows only; the full note stays out of the list, and the agent `board.list` and its answers do not change (0090/PB-5: a field is only added). Reason: FR-002 asks for an excerpt on each card, and the list carried no note to make it from. Decided on the owner's behalf, 2026-12-20.
- **0090/FR-009, Deviation 3:** the activity of a card keeps only its last 500 entries; older entries, its creation entry included, are removed, and the card page says "Older entries were removed; the last 500 are shown." when that happened. Accepted by the plan gate on the owner's behalf, 2026-12-20. Reason: storage stays bounded under the rate limit for agent board changes, and the page shows at most 500 entries anyway.
- **0090/FR-007, announcements.** Only the window that posted a comment announces it, once, and the event of the office that follows adds no announcement; no comment of an agent is announced.
- **Edge cases, user stories, and the clarifications** are in the change spec.

## Change 0105: Attachments for an agent that works in its project folder

Its one requirement is 0090/FR-012 above. In these entries, "today" and "before" are the time before 0105.

### Preserved behaviors

- **0105/PB-1:** An agent with a working folder or a worktree of its own adds from the same folder and gets its copies in the same place as before, except in the data folder of the office (0090/FR-012 as modified).
- **0105/PB-2:** The rules of the file stay for every agent: no path and no link that leaves the folder, only a regular file, no copy over a file (0090/SC-010).
- **0105/PB-3:** The kept attachment stays in the data folder of the office, never in a repository (0090/FR-011).

### Success criteria

- **0105/SC-001:** A folder agent adds a file of its project folder (1 of 1 kept) and gets a copy of an attachment (1 of 1, in the copy folder of the project folder, path in the answer); a path outside the project folder, a link that leaves it, and a named pipe are refused and recorded (3 of 3). With a project folder that holds the data folder of the office, an add of a text file in the data folder, by its path, through a link inside the project folder whose name has an allowed ending, and by a path that names no file there, is refused with the reason of the data folder and recorded (3 of 3), and so is a copy whose copy folder would be in the data folder (1 of 1); the same holds for an agent with such a working folder of its own. An agent whose own worktree is in the data folder, and a temp that works in the worktree of its lead there, still add and copy (4 of 4).
- **0105/SC-002:** While a folder agent runs and its project gets another folder (0097), its next add and its next copy use the folder of its session (2 of 2); after its next start they use the new folder (2 of 2).
- **0105/SC-003:** In a git repository with no copy folder, after one copy `git status` lists 0 new files. With a copy folder that was there before, with or without a `.gitignore`, a copy changes 0 other files in it (2 of 2). A server that stops between any two steps of making the copy folder leaves no copy folder without a complete `.gitignore` (0 of all steps), and an empty folder of the person with the name of the copy folder stays (1 of 1).
- **0105/SC-004:** An agent with neither a working folder nor a project is refused with the reason (1 of 1).

### Edge cases

- Two agents of one project use the same copy folder. Each copy has the id of its attachment in its name. When one agent has already copied an attachment, the same request of the other is refused because the file is there, as today for two requests of one agent.
- The office cannot write the `.gitignore`: the request is refused with the reason, no copy is made, and no copy folder appears.
- Two agents ask for a first copy at the same time: one copy folder appears, complete, and both copies land in it.
- A part of the path is swapped while the office answers, so that it leads into the data folder of the office: the office decides on the file and the folder that it has opened, not on their names, and refuses.
- The project folder does not exist: the request is refused with the reason of today for a working folder that cannot be opened.

### Assumptions

- **0105/A1:** Outside the data folder of the office, the project folder gives the agent nothing new: its CLI runs there and can read it. The data folder is different: the server can read it, but the session of an agent cannot see its private part (0080/FR-002), so the office refuses it here. The board shows an attached file to everyone who can read the card, as for every other agent (0090/A12).
- **0105/A2:** Agents of one project can read each other's copies, as they can read every file of that folder.
- **0105/A3:** The refusal of a second copy says only that a file of that name is there. The file belongs to the agent that asked first, which may still be writing it or may have changed it.
- **0105/A4:** The `.gitignore` also applies in the own worktree of an agent. Copies there no longer count as changes that are not committed (0010/FR-005) and go with a removed worktree. The office keeps the attachment itself.
- **0105/A5 (known limit):** A hard link to a file of the data folder, and a mount of the data folder under another path, are not recognised. A hidden session can make neither, and 0080/A7 (8) and (9) name both as open.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0090-task-page - 2026-12-22 - all requirements (FR-001 to FR-016); modified entries of 0027, 0028, 0029, and 0030, whose final text is in [Task board](../task-board/SPEC.md), and of 0002, 0007, 0026, and 0061, in their own living files
- 0105-attachments-in-project-folder - 2026-12-23 - modified 0090/FR-012 and 0090/A13
