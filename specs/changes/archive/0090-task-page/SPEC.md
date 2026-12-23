---
status: shipped
shape: full
capability: task-page
plan: specs/changes/archive/0090-task-page/PLAN.md
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# 0090: The task as a page, with a markdown body, comments, activity, and attachments

## Intent

A card of the task board (0027 to 0030) holds a title, a plain-text note, a status, a project, and an assignee. It opens only from its title, in a dialog that reads like a form, and the person and the agents have no place on the card to talk about the work, to see what happened to it, or to keep the files that belong to it. The owner asks for a board that works like the page-style task tools that people know: a card that opens from anywhere on it and reads well at a glance, a task that opens as a page (title, property rows, body, comments, activity), a body that is markdown and is edited with a markdown editor, comments where the person and the agents post progress and status updates, and files attached to a task. This change gives the board all of that, in stories that ship in phases, and keeps every safety rule of the board as it is.

## Context

- The board, its text rules, its conflict rule, and its agent access are in the living spec [Task board](../../../living/task-board/SPEC.md) (0027, 0028, 0029, 0030). 0027 put comments, attachments, a card history, and a visual design out of scope; this change brings them in.
- The note of a card (0027, Terms) is the body of this change: the same field, now read as markdown. The board list does not carry the full note; the card page reads it when it opens (0027 D6). For the person's windows only, `board.list` and `board.card_changed` carry the start of the note, its first 300 characters, from which the card makes its excerpt (Deviation 4). The agent requests `board.list` and `board.get` keep the split of 0027 ([agent API](../../../../docs/agent-api.md)).
- Only a board agent (CEO or team lead) may read or change the board today (0030/FR-001, 0030/FR-002). Members do the work and cannot post on a card; US5 and decision Q1 (Clarifications) address this.
- The app already renders markdown files in an isolated frame that runs nothing and loads nothing (0039/FR-006). The card body is not a file of an agent and is shown inside the page, so it needs its own rendering rules (FR-005).
- The office keeps its state in the data folder ([operations](../../../../docs/operations.md#data-folder)), readable only by the OS user who owns the office. Attachments are kept there (FR-011).
- A report for the person reaches Needs you (0015/FR-007); a board change adds no Needs you item (0027/PB-2). This change keeps both rules (PB-2).
- Tasks of 0052 (a task session per delegated task) are a different thing from cards; this change does not link them (Out of scope).
- The living spec [Task board](../../../living/task-board/SPEC.md) has 487 lines, past the limit of 400. This change starts a new living spec, `specs/living/task-page/SPEC.md`, for its own entries; its MODIFIED entries are applied in the files that hold them.
- An agent's text is cleaned of secret values only in the places that 0026/FR-012 lists, and board text is not one of them today. Comments of the card assignee agent reach every board agent, so this change adds the board text to that list (0026/FR-012 as modified).
- The office backup of 0061 lists each kind of office data as carried or not carried, and a check fails on a kind in neither list (0061/SC-009). Comments, activity, and attachments are new kinds; this change marks them not carried and tells the person so (0061 as modified).
- The pending change 0074 also modifies 0002/FR-008 and 0007/FR-007. Order: 0074 ships first. The phase of this change that ships these two entries (P2) takes their text as 0074 left it in the living file and adds only the clauses of 0090 marked below; if 0090 ships first, 0074 does the same with its own clauses. No clause of the other change is dropped.
- The library research for the editor and the renderer is in [research.md](research.md).

## Terms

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
| Comment | A text that the person or an agent adds to a card, with its author and its time (FR-007, FR-008). |
| Author | Who added a comment: the person, or an agent by the name that it had when it added the comment. |
| Card assignee agent | The agent that is the assignee of a card at the moment of a request. |
| Activity | The list of what happened to one card: its creation, each change of a field, each move, each attachment added or removed, and each comment removed, with who did it and when (FR-009). |
| Attachment | A file that the person or an agent added to a card, kept by the office (FR-010 to FR-012). |
| Allowed type | A file type that the office accepts as an attachment (A6). |
| Excerpt | The first words of the body on a card, as plain text without markdown marks, at most two lines (FR-002). |
| Visible form | As defined in 0015: each control character, escape code, and bidirectional format character replaced with a visible sign (0015/FR-003). In this change it also covers zero-width characters, and a line feed and a tab of a body or a comment stay as they are. |
| Mention | The name of an agent in a comment, picked from the list that opens on `@` (FR-015). It is a marked name, not a request to the agent. |
| Copy folder | The folder `.office-attachments` inside an agent's working folder, where the office puts the copies of attachments that the agent asks for (FR-012). |

## User stories

### US1: The person opens a card by a click anywhere on it (Priority: P1)

Today only the title of a card opens it. The person clicks the card, misses the title, and nothing happens.

**Why this priority:** the smallest change with the largest effect on daily use; it ships first and alone if needed.

**Independent test:** on a board with 3 cards, the person clicks the empty space of a card, its excerpt, and its assignee line: each click opens the card page. A drag of a card to another column opens nothing. A click on the Actions button opens the action list, not the page.

**Scenarios:**

1. Given a card, When the person clicks any part of it other than the Actions button and its list, Then the card page opens.
2. Given a card, When the person presses the pointer on it and drags it to another column, Then the card moves (0027/FR-007) and no page opens.
3. Given a card whose text the person selects with the pointer, When the person releases the pointer, Then no page opens and the selection stays.
4. Given the focused card, When the person presses Enter, Then the card page opens, as today (0027/FR-005).

### US2: Cards read well at a glance (Priority: P1)

The person scans the board and needs to see what a task is about, who has it, and whether people talk about it, without opening it.

**Why this priority:** the owner's direct ask, and the board is the first thing the person sees in the Tasks view.

**Independent test:** a card with a body, an assignee, a project, 2 comments, and 1 attachment shows its title, an excerpt of its body, the assignee with its picture, the project under All projects, the counts 2 comments and 1 attachment, and who changed it last and when; a card with only a title shows only its title and its last change. Both show in the Light and the Dark theme with readable contrast.

**Scenarios:**

1. Given a card with a body, When the board shows it, Then the card shows the excerpt of the body below the title, without markdown marks.
2. Given a card with comments or attachments, When the board shows it, Then the card shows their counts as text with an icon; a count of 0 is not shown.
3. Given a card with an assignee, When the board shows it, Then the card shows the assignee's name with the picture of that agent (its mascot, 0076), or its initials when it has none.
4. Given the pointer on a card or the keyboard focus on it, When the person looks at the board, Then the card shows that it can be opened (a hover state, and a visible focus ring around the whole card).
5. Given a board at 360 px width or at 200% zoom, When it shows cards with long titles and bodies, Then nothing scrolls sideways (0027/FR-004).

### US3: The task opens as a page (Priority: P1)

The card details and the edit form of today read like a form. The person wants to read and change a task the way a page-style task tool shows it: the title on top, the fields as rows below it, then the body, then the talk about the task.

**Why this priority:** the owner's direct ask; the page is the place where US4 to US7 show.

**Independent test:** the person opens a card: the page shows its title as the heading, the property rows Status, Assignee, Project, Last changed, and Created, then the rendered body, then the Attachments, Comments, and Activity sections, each with its empty state when it has no entries. Edit makes the title and the body editable in the same page; Save keeps them; Escape closes the page and puts focus back on the card.

**Scenarios:**

1. Given a card, When the person opens it, Then the card page shows, in this order: the title, the property rows, the body, Attachments, Comments, and Activity.
2. Given a card with no body, When the page shows, Then the body area says that the task has no description and offers to add one.
3. Given the card page, When the person chooses Edit, Then the title, the body, and the Status, Assignee, and Project rows become editable in the page, with Save and Cancel.
4. Given an edit that the office refuses (a text rule, a conflict), When the person saves, Then the page names the field and the rule, or the reason of the conflict, and keeps the typed text (0029/FR-001, 0028/FR-003).
5. Given the card page, When the person presses Escape or chooses Close with no unsaved edit, Then the page closes and focus returns to the card; with an unsaved edit, the page asks whether to discard it.
6. Given the card page is open, When another window or an agent changes the card, Then the page shows the new values within 2 seconds, and an open edit keeps the typed text and is refused on save under the conflict rule (0028/FR-001).

### US4: The body is markdown, edited with a markdown editor (Priority: P1)

The person and the agents write task descriptions with headings, lists, checklists, code, and links. A plain-text note shows them as raw marks.

**Why this priority:** the owner's first ask, and the body is what the person and the agents read most.

**Independent test:** the person writes a body with a heading, a bulleted list, a task list, a code block, a table, and a link, using the editor's formatting; after Save the page shows each one formatted; `board.get` answers the same markdown text that the editor kept. A body with `<script>` and `<img src=x onerror=...>` shows both as text and runs nothing. The link opens in the system browser.

**Scenarios:**

1. Given the body in edit, When the person types markdown or uses the formatting of the editor, Then the editor shows the formatting while the person types and keeps the body as markdown text.
2. Given a kept body, When the page shows it, Then the rendered body shows headings, emphasis, lists, task list items, quotes, code, tables, horizontal rules, and links.
3. Given a body with raw HTML, a script, or an event attribute, When the page shows it, Then the page shows that markup as text and runs nothing.
4. Given a link with the scheme `http`, `https`, or `mailto`, When the person activates it, Then the system browser or mail program opens it, and the app window does not navigate; a link with any other scheme shows as text and is not a link.
5. Given a body with an image that points to a network address, a file, or anything else, When the page shows it, Then the page loads nothing and shows the image's text and its address, and the address is a link only under the scheme rule of S4.
6. Given a card made before this change with a plain-text note, When the page shows it, Then the kept text is not changed and every word of it shows in the same order; the look may differ where the note holds markdown marks (for example `*x*` shows as emphasis, and a line that starts with `1.` shows as a numbered list).
7. Given an agent, When it sends a body with `board.create` or `board.update`, Then the office keeps the markdown text under the same text rules, and the page renders it.
8. Given a body with raw HTML, a script, or an image, When the person opens it in the editor, Then the editor shows that markup as text and runs and loads nothing; When the person pastes HTML into the editor, Then it becomes markdown or plain text and no HTML is kept; When the person pastes an image, Then it goes to the attachment flow (US7) and nothing goes into the body.
9. Given a body or a comment that an agent wrote with bidirectional format characters or zero-width characters, When the page or the editor shows it, Then each of them shows in visible form, and the kept text is not changed.

### US5: People and agents comment on a task (Priority: P2)

Progress and status talk about a task is today scattered across terminals and reports. The owner wants it on the task, where the person and the agents post progress and status updates.

**Why this priority:** high value, but it needs new office data and new agent requests, so it ships after the P1 page.

**Independent test:** the person adds a comment on a card; a board agent and the card's assignee agent each add one with the agent requests; all three show under Comments, oldest first, with author and time, in every open window within 2 seconds; a member that is not the assignee is refused and the refusal is recorded; the card's version does not change, so an open edit of the body in another window still saves.

**Scenarios:**

1. Given the card page, When the person writes a comment and posts it, Then it shows at the end of Comments with the author "You" and the time, and the comment count on the card rises by one.
2. Given a board agent or the card assignee agent, When it asks to add a comment, Then the office keeps it with the agent as author, under the holds and the rate limit for board changes, and answers the agent.
3. Given a member that is not the card assignee agent, or an agent without a role that is not, When it asks to read the card or comment on it, Then the office refuses it with the reason and records the refusal.
4. Given an agent comment, When it is kept, Then it types nothing into any terminal, sets no task text, adds no Needs you item, and is not announced (0030/A6).
5. Given the person's own comment, When the person edits or deletes it, Then the comment changes or goes, and Activity records a delete; given an agent's comment, When the person deletes it after a confirmation, Then it goes and Activity records the delete with the person as actor.
6. Given an agent, When it asks to read a card, Then the answer carries the card's comments.
7. Given a member that is the card assignee agent of some cards, When it asks for its cards, Then the office answers only the cards of which it is the assignee, without their bodies, as `board.list` answers a board agent.

### US6: The page shows the activity of the task (Priority: P2)

The person opens a task and needs to see what happened to it: who moved it, who changed its assignee, who added a file. Today a card shows only its last changer.

**Why this priority:** it makes agent work on the board traceable; it shares the office data work of US5.

**Independent test:** the person makes a card, a board agent moves it to Doing and changes its assignee, and the person edits its body: Activity lists 4 entries, newest first, each with what changed, who did it, and when.

**Scenarios:**

1. Given a card, When it is made, moved, edited, or its assignee or project changes, Then Activity adds one entry with what changed, who did it (the person, an agent by its name then, or the office), and when.
2. Given an edit of the body, When Activity shows it, Then the entry says that the body changed and does not hold the text.
3. Given a card made before this change, When the page shows Activity, Then it starts with one entry that says that the history before this change was not kept.

### US7: Files are attached to a task (Priority: P2)

Screenshots, logs, and documents that belong to a task live in folders and chats today.

**Why this priority:** the owner's ask, but it needs storage, limits, and file safety, so it ships after comments.

**Independent test:** the person attaches a PNG and a log file by the file picker and a second PNG by drop: the Attachments section lists 3 files with name, type, and size; the PNG shows as a picture inside the app; the log shows as plain text; a 30 MB file and a `.sh` file are refused with the rule named; a board agent attaches a file from its working folder and gets a copy of the PNG into the copy folder of its working folder.

**Scenarios:**

1. Given the card page, When the person adds files by the file picker, a drop, or a paste, Then each file of an allowed type within the limits is kept and listed with its name, type, size, author, and time.
2. Given a file that breaks a rule (type, size, the count per card, the office total), When the person adds it, Then it is refused with the rule named and nothing of it is kept.
3. Given an image attachment, When the person opens it, Then the app shows it inside the page; given a text attachment, a `.md` file included, Then the app shows it as plain text; given a PDF, Then the app offers to open it with the system program for that type or to save a copy; given a zip file, Then the app offers only to save a copy.
4. Given an attachment, When the person removes it after a confirmation, Then the file is gone from the office, the list, and the count, and Activity records it.
5. Given a board agent or the card assignee agent, When it asks to attach a file from inside its working folder, Then the office keeps a copy under the same rules; a path outside its working folder is refused and recorded.
6. Given a board agent or the card assignee agent, When it asks for an attachment, Then the office puts a copy of it into the copy folder of the agent's working folder, under a name that the office makes, and answers its path; a copy that would overwrite a file or pass a link is refused.
7. Given a card with attachments, When the person deletes the card, Then the confirmation names the number of comments and attachments that go with it, and after it the files are gone from the office.

### US8: Properties are changed in place (Priority: P3)

**Why this priority:** a faster way to do what US3 already allows.

**Independent test:** on the card page, the person changes Status, Assignee, and Project by choosing a new value in each row, with no Edit step; each change is kept at once and shows in Activity.

**Scenarios:**

1. Given the card page, When the person activates the value of Status, Assignee, or Project, Then a list of the values opens in the row, and a choice is kept as one change.
2. Given the title, When the person activates it, Then it becomes editable in place; Enter keeps it and Escape restores it.

### US9: The editor has a formatting toolbar and slash commands (Priority: P3)

**Why this priority:** the editor of US4 is usable with markdown typing alone; this makes formatting easy to find.

**Independent test:** in the body editor, the person makes text bold with the toolbar and with `Ctrl+B`, and types `/` at the start of a line, picks "Task list", and gets a task list item, all with the keyboard alone.

**Scenarios:**

1. Given the editor, When the person selects text and chooses a toolbar action or its shortcut, Then the formatting applies.
2. Given an empty line, When the person types `/`, Then a list of blocks opens (headings, lists, task list, quote, code block, divider, table); arrow keys and Enter pick one; Escape closes the list and keeps the `/`.

### US10: The person mentions an agent in a comment (Priority: P3)

**Why this priority:** it points a comment at an agent; useful once comments exist.

**Independent test:** the person types `@` in a comment, picks an agent from the list, and posts the comment: the comment shows the agent's name as a mention; `board.get` answers the comment with the id of the mentioned agent; no directive, no terminal input, no task text, and no Needs you item comes from it.

**Scenarios:**

1. Given a comment in edit, When the person types `@`, Then a list of the agents of the office opens, filtered by the typed letters.
2. Given a posted comment with mentions, by the person or by an agent, When the office keeps it, Then each mention shows as the agent's name, the agent read of the card (FR-008) answers the ids of the mentioned agents with the comment, and the office sends nothing to any agent: no directive, no terminal input, no task text, and no Needs you item.
3. Given a mentioned agent that is not a board agent and not the card assignee agent, When it asks to read the card, Then it is refused as FR-008 says; a mention gives no access.

### US11: The board works fully from the keyboard (Priority: P3)

**Why this priority:** every action already works from the keyboard (0027/PB-6); this makes moving around the board fast.

**Independent test:** with the keyboard alone, the person moves focus from a card to the card below it and to the column on its right with the arrow keys, opens a card, goes to the next card of the column from the page, and returns.

**Scenarios:**

1. Given the focused card, When the person presses Up or Down, Then focus moves to the previous or next card of the column; Left or Right moves it to the nearest card of the previous or next column; Home and End go to the first and last card of the column.
2. Given the card page, When the person presses the keys for the next or previous card, Then the page shows that card, and closing the page puts focus on it.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person clicks any part of a card other than its Actions button and its action list, THE SYSTEM SHALL open the card page of that card, and SHALL NOT open it when the press starts a drag of the card or ends a text selection inside it; the keyboard ways to open a card of 0027/FR-005 stay.
- **FR-002** (US2): THE SYSTEM SHALL show on each card its title, the excerpt of its body when it has one, its assignee's name with the picture of that agent (or its initials), its project under All projects (0029/FR-008), the number of its comments and of its attachments when not 0, and its changer with the time of its last change; SHALL show a hover state and a focus ring around the whole card; SHALL keep a contrast of at least 4.5:1 for text and 3:1 for the focus ring and the card edge in the Light and the Dark theme; and SHALL show every part as text or with a text equivalent for assistive technology, never by color alone.
- **FR-003** (US3): WHEN the person opens a card, THE SYSTEM SHALL show the card page with, in this order: the title as its heading; the property rows Status, Assignee, Project, Last changed (changer and time), and Created (time); the rendered body; and the sections Attachments, Comments, and Activity as their stories ship, each with a text for its empty state; SHALL make the title, the body, and the properties editable in the page with Save and Cancel, under the rules of 0029/FR-001, 0029/FR-002, and 0029/FR-005; SHALL show a change of the card by another window or an agent within 2 seconds while the page is open; and WHEN the person closes the page with an unsaved edit, SHALL ask whether to discard it.
- **FR-004** (US4): THE SYSTEM SHALL let the person edit the body with a markdown editor that shows the formatting while the person types, SHALL keep the body as markdown text under the text rules of a note, SHALL send no body change when the person did not change the body, and SHALL keep a body that the person did not edit byte for byte as it was.
- **FR-005** (US4): THE SYSTEM SHALL render the body and every comment as markdown and, in the rendered text, in the markdown editor, and in text that the person pastes into the editor: SHALL show raw HTML, scripts, and event attributes as text and keep no HTML from a paste; SHALL run no script and load no resource from the network or the disk; SHALL show every image as its text and its address, never as a picture, and send an image paste to the attachment flow (FR-010), never into the text; SHALL make a link only of an address with the scheme `http`, `https`, or `mailto`, show its address on hover and focus, and WHEN the person activates it, open it with the system browser or mail program and never navigate the app window; SHALL show every other address as text; SHALL show a single line break as a line break; SHALL show each bidirectional format character and zero-width character of a text that an agent wrote in visible form, without a change of the kept text; and SHALL keep the direction characters of one text from changing the order of another text (0027/FR-003). The desktop app's own process SHALL open with the system program only an address with the scheme `http`, `https`, or `mailto`, whatever the page asks it to open, and SHALL refuse every other address.
- **FR-006** (US4): THE SYSTEM SHALL keep the note of every card made before this change unchanged as its body, byte for byte, SHALL rewrite no kept note, and SHALL show every word of a plain-text note (each run of letters) in the rendered body in the order of the kept text; the shown text MAY differ from the kept text where markdown marks apply.
- **FR-007** (US5): WHEN the person posts a comment on a card, THE SYSTEM SHALL keep it only IF its text meets the text rules of a note with at most 4,000 characters and is not blank, and the card holds fewer than 500 comments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing, name the rule, and keep the typed text; THE SYSTEM SHALL show the comments of a card oldest first, each with its author and its time on a line that the office writes outside the rendered text, so that no comment text can show as an author, and its rendered text (FR-005), in every open window within 2 seconds; SHALL let the person edit and delete their own comments and delete an agent's comment after a confirmation that names the author; SHALL NOT let a comment change the card version or count as a change of the card for 0028/FR-001; and SHALL announce a comment that the person posted in a window once in that window (0027/FR-010) and no comment of an agent.
- **FR-008** (US5): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, read the card with its comments (each with the ids of the agents that it mentions) and add a comment to it on its own connection, and SHALL let the card assignee agent list the cards of which it is the assignee, without their bodies; each under the rules of FR-007, the holds of 0007, and the rate limit for board changes (0007/FR-007, each kept comment one board change); IF any other agent asks to read or list a card or to comment on it, an archived agent asks (0044/FR-004), or an agent asks to edit or delete a comment, THEN THE SYSTEM SHALL refuse it, tell the agent the reason, and record the refusal (0002/FR-009); and an agent comment SHALL type nothing into any terminal, set no task text, and add no Needs you item and no notification.
- **FR-009** (US6): THE SYSTEM SHALL keep for each card its activity: one entry for its creation, each change of its title, body, status, project, or assignee (an office clear of 0029/FR-003 included), each attachment added or removed, each copy of an attachment that an agent got (FR-012), and each comment removed, each with what changed (for a move, the old and the new column; for the body, only that it changed), who did it (the person, an agent by its name then, or the office), and the time; SHALL show it newest first in the card page, at most the last 500 entries; and SHALL start the activity of a card made before this change with one entry that says that its earlier history was not kept.
- **FR-010** (US7): WHEN the person adds files to a card by the file picker, a drop, or a paste, THE SYSTEM SHALL keep each file only IF it is a regular file, its type is an allowed type by its name and, for images and PDF, by its content, it is at most 10 MB, the card then holds at most 20 attachments, and the office then holds at most 1 GB of attachments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing of that file and name the file and the rule; THE SYSTEM SHALL list each attachment with its name in visible form, type, size, author, and time; SHALL show an image inside the app with no script and nothing loaded from elsewhere, a text file (a `.md` file included) as plain text under 0016/FR-009 and never in the markdown frame of 0039, offer for a PDF to open it with the system program for its type or to save a copy, and offer for a zip file only to save a copy; SHALL NOT read or check the content of a text or zip file beyond its type; SHALL let the person remove an attachment after a confirmation; and SHALL NOT let an attachment added or removed change the card version or the changer of the card.
- **FR-011** (US7): THE SYSTEM SHALL keep each attachment in the data folder of the office, readable only by the OS user who owns the office, never in a working folder of an agent or in a repository (a copy that an agent gets under FR-012 is the agent's file, not the kept attachment); SHALL keep the place of a file independent of its name, so that no name, path part, or link in it changes where the file is kept; SHALL keep either the whole file or nothing; WHEN a card is deleted, SHALL delete its comments, activity, and attachment files, and the confirmation of 0029/FR-004 SHALL name the number of comments and attachments; and IF a kept file is missing, THEN THE SYSTEM SHALL show that the file is missing and let the person remove the entry.
- **FR-012** (US7): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, list the attachments of the card, add a regular file from inside its own working folder as an attachment under the rules of FR-010, and get a copy of an attachment, each under the holds of 0007 and the rate limit for board changes (each kept attachment and each copy one board change); THE SYSTEM SHALL put a copy only in the copy folder of the agent's working folder, which it makes when it is missing, under a name that it makes from the attachment id and the name in visible form with every path separator and every leading dot replaced, and SHALL answer the path; THE SYSTEM SHALL write nothing else in a working folder and nothing in a CLI's configuration (0001/FR-021); IF the file to add resolves outside the agent's working folder or is not a regular file, a part of the path to the copy (the copy folder included) is a link or is not a folder, a file of the copy's name exists, or the agent may not read the card (FR-008), THEN THE SYSTEM SHALL refuse it, write nothing, tell the agent the reason, and record the refusal. Every board agent and the card assignee agent can read every attachment of the card; the office does not scan an attachment for secret values.
- **FR-013** (US8): WHEN the person activates the value of the Status, Assignee, or Project row or the title in the card page, THE SYSTEM SHALL let the person change it in place, and SHALL keep each choice as one change under the rules of 0027/FR-007, 0029/FR-001, 0029/FR-002, and 0029/FR-005, with Escape restoring the value before the change.
- **FR-014** (US9): THE SYSTEM SHALL give the markdown editor a formatting toolbar for bold, italic, strikethrough, inline code, link, headings, lists, task list, quote, and code block, each with a keyboard shortcut and an accessible name, and a block list that opens on `/` at the start of a line, works with the arrow keys, Enter, and Escape, and announces the active choice.
- **FR-015** (US10): WHEN the person types `@` in a comment, THE SYSTEM SHALL offer the agents of the office by name; WHEN a comment with mentions is kept, by the person or by an agent, THE SYSTEM SHALL show each mention as the agent's name, keep the ids of the mentioned agents with the comment, and answer them in the agent read of the card (FR-008); and SHALL send nothing to a mentioned agent: no directive, no terminal input, no task text, no Needs you item, and no notification, and a mention SHALL give no access to a card.
- **FR-016** (US11): WHILE a card has focus, THE SYSTEM SHALL move focus with Up and Down to the previous and next card of the column, with Left and Right to the card at the nearest place of the previous and next column, and with Home and End to the first and last card of the column; and in the card page SHALL offer keys to show the previous and next card of the column, listed with the fixed widget keys of 0036.

### MODIFIED

Each entry below changes only what this change changes; the rest of its text is taken word for word from its living file on 2026-12-20. For 0002/FR-008 and 0007/FR-007, the order with the pending 0074 is in Context: the change that ships second adds its own clauses to the text that the first left, and drops none.

- **0027/FR-003** (US1): THE SYSTEM SHALL show every title exactly as kept, as plain text, without applying any control character, terminal escape code, or markup in it, SHALL show every note as the rendered body under 0090/FR-005, and SHALL keep the direction characters of one text from changing the order of any other text on the screen. (modified by 0090)
- **0027/FR-005** (US1): WHEN the person opens a card, by Enter on the focused card, by a click anywhere on the card (0090/FR-001), or from the card's action list, THE SYSTEM SHALL show its card page (0090/FR-003), and, WHEN the person presses Escape or closes the page, SHALL close it and return focus to the card. (modified by 0090)
- **0027/PB-4:** The agent's connection to the office gets no board request, except from an agent whose role is CEO or team lead (0030/FR-001), and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012). Any other agent request to read or change the board is refused and recorded as every request outside the allowlist is (0002/FR-009, 0025/PB-5). (modified by 0030, 0090)
- **0029/FR-004** (US2): WHEN the person deletes a card, THE SYSTEM SHALL ask the person to confirm, naming the card and the number of its comments and attachments (0090/FR-011), and change nothing on Escape or Cancel; WHEN the person confirms, THE SYSTEM SHALL remove the card with its comments, activity, and attachments and move focus to the next card of the column, or the previous one, or the column's New card. (modified by 0090)
- **0030/FR-001** (US1): THE SYSTEM SHALL let an agent whose role is CEO or team lead read the board, with the version of each card, and make, edit, move, and delete cards, and comment on cards and add and get their attachments (0090/FR-008, 0090/FR-012), on its own connection, under the rules of 0027, 0028, 0029, and 0090, without the confirmation of a delete that the person gets. (modified by 0090)
- **0030/FR-002** (US1): IF an agent whose role is member, or that has no role, asks to read or change the board, except to list the cards of which it is the card assignee agent, and to read such a card, comment on it, and add and get its attachments (0090/FR-008, 0090/FR-012), or IF any agent asks while it or the office is on hold, or asks for a board change beyond the rate limit for board changes (0007/FR-007), THEN THE SYSTEM SHALL refuse the request, tell the agent the reason in its answer, record the refusal (0002/FR-009), and change no card. (modified by 0090)
- **0002/FR-008** (US1, US2, US4): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), and change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0090)
- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, and the row added by 0035, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept comment, each kept attachment, and each copy of an attachment that an agent gets from a card (0090), each kept schedule change by an agent, and each kept definition change of an agent by an agent (0037) as one action, and a read of the board, of a card, or of schedules as none. (modified by 0026, 0030, 0035, 0037, 0090)
- **0028/PB-3:** The agent's connection gets no board request (0027/PB-4), except from a board agent (0030/FR-001) and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012); office-harness sends no board data off the machine (0027/PB-5). (modified by 0030, 0090)
- **0029/PB-3:** The agent's connection gets no board request (0027/PB-4), except from a board agent (0030/FR-001) and from the card assignee agent for its own cards (0090/FR-008, 0090/FR-012); office-harness sends no board data off the machine (0027/PB-5). (modified by 0030, 0090)
- **0030/PB-3:** An agent request other than the board request of a board agent, or the card request of the card assignee agent for its own cards (0090/FR-008, 0090/FR-012), is refused and recorded as before (0002/FR-009, 0025/PB-5). A board change, a comment, or an attachment by an agent types nothing into any terminal and sets no task text. (modified by 0090)
- **0026/FR-012** (US5): BEFORE the office stores or sends agent-supplied text, THE SYSTEM SHALL replace each exact occurrence of any stored secret value, also an occurrence that is split across two chunks of terminal output, by the placeholder `[secret NAME]`. This covers every place below, and no place is left to a caller's judgment:
  - (a) stored recent output of a session and the replay shown when the person attaches;
  - (b) action record texts, including the entries of the 0017 sweep and the entries of directives, reports, refusals, and reads;
  - (c) the stored display text of every process identity and every helper identity (0017), where the hash of the whole command line is computed from the original command line before the replacement, so that the sweep still matches the process;
  - (d) notification texts, Needs you items, and reports (0015), including the report line typed into a parent's terminal;
  - (e) the stored task text of an agent (0011);
  - (f) a directive (0012): its entry in a target's queue, the text typed into the target's terminal, and its record entries;
  - (g) the name, objective, and startup prompt that an agent gives to a new agent or a temp (0002, 0020), as stored and as typed, and the finished temp records (0020);
  - (h) events and answers that the office sends to a client and that carry text from (a) to (g) or (i);
  - (i) the title and the body of a card, a comment, and the name of an attachment that an agent sends (0030, 0090), and the old and new values of the activity entries made from them.

  It does not cover the live stream to an attached terminal (A3), text that the person typed in the desktop app, the content of an attachment file (0090/FR-012), or text that the office stored before the secret was saved (A13). (modified by 0090)
- **0061, Context, table of carried data, new row (no ID):** `| Comments, activity, and attachments of cards (0090) | No | Not in this format version. A restored office has its cards without them, starts with no attachment files and an attachment total of 0, and the export and import results say so (FR-008). |`
- **0061/FR-008** (US1, US2): THE SYSTEM SHALL record each export and each import in the action record with the person as actor and the number of records of each kind, without any command or value, and one create entry for each agent that an import creates, with the person as actor (0001/FR-011), and SHALL record a refused import with its reason; WHEN an export completes, THE SYSTEM SHALL show the person, as plain text, that the comments, activity, and attachments of cards are not in the file (0090); and WHEN an import completes, THE SYSTEM SHALL show the person, as plain text, that no secret and no grant came and how many nameless placeholders the texts hold, that no comment, activity entry, or attachment of a card came (0090), the environment variables without a value, the schedules that came in off because a target, parent, or maker is not carried, each with its off reason, the cards, task sessions, and schedules that came in without a link that the file marks "not carried", and the agents that came in held, with the holds that the office set marked as such. (modified by 0090)
- **0027/A5:** The card shows its title and the parts of 0090/FR-002, an excerpt of the body among them; the full body and the status show in the card page (0090/FR-003). (modified by 0090)
- **0027/A11:** The time of a card's last change shows on the card and in the card page as relative text, with the full date and time for assistive technology and on hover (0090/A11). (modified by 0090)
- **0027, Edge cases, "A text holds characters that look like markup or a link" (no ID):** `| A text holds characters that look like markup or a link. | Invalid | A title shows as plain text; a note shows as the rendered body under 0090/FR-005, where nothing runs or loads and only an http, https, or mailto link opens, on the person's activation (FR-003). |`
- **0027, Edge cases, "The details of a card with a note of 8,192 characters" (no ID):** `| The card page of a card with a body of 8,192 characters. | Boundary | The full body shows as the rendered body and the page scrolls only up and down (FR-005, 0090/FR-003). |`
- **0027, Edge cases, "An agent that is not a board agent asks the office to read or change the board" (no ID):** `| An agent that is not a board agent asks the office to read or change the board. | Unauthorized | Refused and recorded, except the card requests of the card assignee agent for its own cards (PB-4, 0030/FR-002, 0090/FR-008). |`
- **0027, Out of scope, "Ordering cards inside a column ..." (no ID):** "Ordering cards inside a column, Undo of a delete, and field-level merging of two windows' changes (A4)."
- **0027, Out of scope, "Labels, due dates, ..." (no ID):** "Labels, due dates, priorities, sub-tasks, checklist fields, and links between cards; comments and attachments come in 0090, and a task list in a body (0090) is text, not a field."
- **0027, Out of scope, "A card history, ..." (no ID):** "An archive of Done cards, and a search of the board; the history of a card is its activity (0090/FR-009)."
- **0027, Out of scope, "A visual design of the board ..." (no ID):** "A visual design of the board beyond the existing elements of the desktop app and the card parts of 0090/FR-002 (A10)."
- **0029, Out of scope, "Labels, due dates, ..." (no ID):** "Labels, due dates, priorities, sub-tasks, and links between cards; comments come in 0090."
- **0029, Out of scope, "A visual design of the form or the board ..." (no ID):** "A visual design of the form or the board beyond the existing elements and the card page of 0090."
- **0030, Out of scope, first line (no ID):** "Board access for a member agent or an agent without a role, except the card requests of the card assignee agent for its own cards (0090/FR-008, 0090/FR-012), and any agent action on the board other than reading it, making, editing, moving, and deleting cards, and the comment and attachment requests of 0090."
- **0030, Out of scope, third line (no ID):** "A record of agent edits and moves in the action record; only deletes are recorded. The history of a card is its activity, kept with the card (0090/FR-009), not in the action record."

### PRESERVED

- **PB-1:** The board rules stay as they are: the four columns, the card cap, the text rules of a title and a note, the conflict rule of windows and agents, the project filter, the changer, and the announcements (0027/FR-001 to 0027/FR-010 as modified here, 0028/FR-001 to 0028/FR-006, 0029/FR-001 to 0029/FR-010, 0030/FR-003 to 0030/FR-006).
- **PB-2:** A board change, a comment, an activity entry, and an attachment add no Needs you item and no notification (0027/PB-2). An agent that needs the person sends a report (0015/FR-007), which may name the card.
- **PB-3:** A card, a comment, a mention, or an attachment types nothing into any terminal, sets no task text, and sends no directive (0027/PB-1, 0030/PB-3, 0011/FR-002, 0012).
- **PB-4:** No office data, comments and attachments included, leaves the machine (0001/FR-005); the rendered text and the editor load nothing from the network (FR-005).
- **PB-5:** The agent requests `board.list`, `board.get`, `board.create`, `board.update`, `board.move`, and `board.delete` keep their fields and answers; this change only adds fields to answers and adds requests.
- **PB-6:** Every action of this change works from the keyboard (0001/FR-028), and the fixed widget keys of a card (`F2`, `Delete`, `Alt+Arrow`, `Enter`, `Escape`) stay (0036).
- **PB-7:** The markdown file preview of 0039 keeps its isolated frame and its rules (0039/FR-006); this change does not use it for the body.

## User experience

- **Flow:** the person opens the Tasks view. Each card shows its title, an excerpt, the assignee with a picture, the project chip under All projects, the counts of comments and attachments, and its last change. A click anywhere on a card, or Enter, opens the card page in the middle of the window: the title as a large heading, then the property rows as a two-column list of name and value, then the body, then Attachments, Comments (with a comment box at the end), and Activity. Edit makes the title and the body editable with the markdown editor in place; Save and Cancel sit at the end of the body. The page closes with Escape or Close. The plan adds a fixed design and an HTML mockup with options (page in the middle, page at the side, full view) for the owner to choose from before the build.
- **States:**
  - Card: plain, hover, focus, being dragged, kept but not visible under this project (0029/FR-010).
  - Page loading: "Loading the task"; page failed: "The task could not be read" with Retry.
  - Body: rendered; empty ("No description. Add one"); in edit; refused (field and rule named); conflict (reason, typed text kept).
  - Comments: none ("No comments yet"); list; posting; refused (rule named); the cap reached (500, posting off with the reason).
  - Attachments: none ("No files"); list; adding (per file); refused (file and rule named); file missing; preview open.
  - Activity: list; earlier history not kept (first entry).
  - Discard question for an unsaved edit.
- **Accessibility:** the whole card is a pointer target, and its title stays the one keyboard stop of the card with the card's description (0027 today). The page is a dialog with the title as its name; focus goes to the title on open and back to the card on close. Each section has a heading. The editor is a labelled multi-line text box that does not trap Tab (Tab leaves it; a key named in the toolbar indents). Toolbar and block list are operable from the keyboard and announce their state. Rendered links say that they open outside the app. Every state shows as text (0001/FR-028). Text contrast is at least 4.5:1 in both themes (FR-002). The page reflows at 360 px width and at 200% zoom with no sideways scroll.
- **Themes:** every new element takes its colors from the theme tokens of the app (0083), in the Light and the Dark mode, with no fixed color.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
| --- | --- | --- | --- |
| Card (extends 0027, 0029, 0030) | One task on the board. | adds: creation time, time of the last change, comment count, attachment count; the note is read as markdown (the body) | As in 0027. Owns its comments, activity, and attachments; they go with it on delete. |
| Comment | One comment on a card. | text (markdown, at most 4,000 characters), author (person or agent name then), time, edited time, ids of the mentioned agents | Unique id. Belongs to one card, at most 500 per card. Does not change the card version. |
| Activity entry | One thing that happened to a card. | kind (created, title, body, status, project, assignee, attachment added, attachment removed, comment removed), old and new value where it applies (not the body text), actor (person, agent name then, office), time | Belongs to one card; the last 500 are shown. |
| Attachment | One file of a card. | name in visible form, type, size, author, time, kept file | Unique id. Belongs to one card, at most 20 per card, at most 10 MB; at most 1 GB for the office. The kept file is in the data folder. |

## Success criteria

- **SC-001:** On 10 cards, a click on 5 different parts of each (title, excerpt, assignee line, counts, empty space) opens the page 50 of 50 times; a click on the Actions button opens the page 0 of 10 times; 10 pointer drags to another column move 10 of 10 cards and open 0 pages; 10 text selections inside cards open 0 pages.
- **SC-002:** A card with a body, an assignee, a project, 2 comments, and 1 attachment shows all 6 parts of FR-002; a card with only a title shows its title and last change and 0 counts; in the Light and the Dark theme, the title, the excerpt, the assignee name, the project, the counts, and the last change measure at least 4.5:1 against the card, and the focus ring and the card edge at least 3:1 against what is next to them (8 of 8 measures in each theme); the board shows 0 sideways scroll at 360 px and at 200% zoom.
- **SC-003:** The page of a card shows the title, 5 property rows, the body, and the 3 sections in the order of FR-003 in 1 of 1 checks; with the keyboard alone the person opens a card, edits its title and body, saves, and closes the page with 0 pointer actions, and focus is on the card after close.
- **SC-004:** A body with each of the 9 elements of US4/S2 renders each one (9 of 9); `board.get` answers the kept markdown byte for byte (1 of 1); opening and closing the editor of a card with no edit sends 0 body changes, and a body that an agent wrote stays byte for byte the same after the person changes only the title (1 of 1).
- **SC-005:** Each of 10 hostile texts (a `script` element, an `img` with `onerror`, an `iframe`, a `javascript:` link, a `data:` link, a `file:` link, an image from `https`, a `style` element, an HTML comment that hides text, and a bidi override) is shown as a body, as a comment, and in the editor: 30 of 30 run nothing, raw markup shows as text, and the request record of the web view shows 0 requests to the network and 0 to the disk; a paste of the same 10 as HTML into the editor keeps 0 HTML elements (10 of 10); an `https` link opens in the system browser and the app window keeps its page (1 of 1); a request of the page to open a `file:` and a `javascript:` address is refused by the desktop app's own process (2 of 2).
- **SC-006:** 20 notes made before this change, with single line breaks, lines that start with `-`, `#`, or `1.`, and text with `*` and `_`, keep 20 of 20 kept texts byte for byte, and for 20 of 20 every run of letters of the kept text appears in the rendered text in the same order.
- **SC-007:** The person, a board agent, and a card assignee agent each post a comment: 3 of 3 show in a second window within 2 seconds with author and time; an open body edit in that second window still saves (1 of 1, no conflict); a comment of 4,001 characters, a blank comment, and the 501st comment are refused with the rule named (3 of 3); 3 requests of a member that is not the assignee are refused and recorded (3 of 3); agent comments add 0 Needs you items, 0 notifications, 0 terminal inputs, and 0 announcements.
- **SC-008:** After a card is made, moved, its assignee changed by a board agent, its body edited, an attachment added and removed, and a comment removed, Activity holds 7 entries, newest first, each with the change, the actor, and the time, and the body entry holds no body text; a card made before this change starts with the "not kept" entry (1 of 1).
- **SC-009:** Of 6 attachments (PNG, JPEG, PDF, text, log, zip), 6 of 6 are kept and listed; the PNG and JPEG show inside the app, the text and log as plain text; a file of 10 MB plus 1 byte, a `.sh` file, an SVG, a `.png` whose content is not an image, the 21st file of a card, and a file past the office total are refused with the rule named (6 of 6) and leave 0 files in the data folder; a file named `../../x.png` is kept inside the attachment place (1 of 1).
- **SC-010:** An agent adds a file from its working folder (kept), and from a path outside it, through a link that points outside it, and from a named pipe (3 of 3 refused and recorded), and gets a copy of an attachment (1 of 1, in the copy folder, path in the answer, one activity entry); copies of attachments named `../x`, `.git/hooks/pre-commit`, and `.claude/settings.json` land in the copy folder under names with no separator and no leading dot (3 of 3), and 0 files change outside the copy folder; a copy that would overwrite a file and a copy whose copy folder is a link are refused (2 of 2); of 21 comments, attachments, and copies of one agent in 60 seconds the 21st is refused by the rate limit (1 of 1). Deleting a card with 3 comments and 2 attachments names "3 comments and 2 attachments" in the confirmation and leaves 0 of its files in the data folder.
- **SC-011:** With the keyboard alone, the person changes Status, Assignee, and Project in place (US8), makes a word bold with the toolbar and a line a task list with `/` (US9; the kept markdown holds `**word**` and a line that starts with `- [ ] `), mentions an agent (US10), and walks the board with the arrow keys, Home, and End (US11), each with 0 pointer actions; a posted comment that mentions 2 agents sends 0 directives, 0 terminal inputs, and 0 task text changes, and the agent read of the card answers both ids (2 of 2).
- **SC-012:** The tests of 0027, 0028, 0029, and 0030 pass with the modified entries, and the tests of 0002, 0007, 0026, 0039, and 0061 pass unchanged except for the rows of the modified entries; an agent comment and an agent body that hold a granted secret value are kept and answered with `[secret NAME]` (2 of 2); the export and the import results name comments, activity, and attachments as not carried (2 of 2).
- **SC-013:** A change of an open card by another window and by an agent shows in the page within 2 seconds (10 of 10 each); a file whose keeping fails half way (the disk full) leaves 0 bytes of it in the data folder (1 of 1); a kept file removed by hand shows as missing and its entry can be removed (1 of 1).
- **SC-014:** With a screen reader, the toolbar actions, the block list on `/`, and its active choice are announced by name (3 of 3 kinds); on a board of 3 columns with 5 cards each, Up, Down, Left, Right, Home, and End move focus as FR-016 says (6 of 6 keys), and the next and previous keys of the page show the next and previous card (2 of 2).

## Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| A card has no body, no comments, no attachments. | Empty | Each section shows its empty text; the card shows no excerpt and no counts (FR-002, FR-003). |
| A body holds only markdown marks (for example `---` or `#`). | Boundary | It renders as the element it is; the excerpt shows nothing for it. |
| A body of 8,192 characters with a large table. | Boundary | It renders; the table scrolls inside its own box and the page does not scroll sideways. |
| A body or a comment holds raw HTML, a script, or a hostile link. | Invalid | Shown as text, nothing runs, nothing loads (FR-005). |
| A body holds a link to an attachment of the card, or an image. | Boundary | Shown as text with its address, never as a picture (FR-005, A9). |
| The person edits the body while an agent comments on the card. | Concurrent | Both are kept; a comment does not change the card version (FR-007). |
| The person edits the body while an agent edits it. | Concurrent | The first kept change wins; the other is refused under 0028/FR-001 with the typed text kept. |
| The card is deleted while its page is open. | Concurrent | The page says that the card was deleted (by whom when an agent), offers to copy the typed text, and closes on the person's choice. |
| The assignee of a card changes while that agent comments. | Boundary | Each request is judged by the assignee at that request (0030/A1). |
| An agent that wrote comments is renamed or deleted. | Boundary | The comments keep the name it had (as the changer, 0030/FR-005). |
| A file of an allowed name has other content (a script named `.png`). | Invalid | Refused by its content (FR-010). |
| A file name has path parts, control characters, or bidi marks. | Invalid | The file is kept in its own place; the name shows in visible form (FR-010, FR-011). |
| The disk is full while a file is kept. | Failure | Nothing of the file stays; the person sees the reason (FR-011). |
| A kept file is removed from the data folder by hand. | Failure | The entry shows that the file is missing and can be removed (FR-011). |
| An agent asks to add `/home/user/.ssh/id_rsa`. | Unauthorized | Refused, outside the working folder, and recorded (FR-012). |
| An agent comments 21 times in 60 seconds. | Failure | The 21st is refused by the rate limit and recorded (FR-008). |
| An agent asks for a copy of an attachment named `../x`, `.git/hooks/pre-commit`, or `.claude/settings.json`. | Invalid | The copy lands in the copy folder under a name with no separator and no leading dot; nothing outside the copy folder changes (FR-012). |
| The copy folder or a part of the path to it is a link. | Unauthorized | Refused, nothing written, and recorded (FR-012). |
| An agent asks to add a named pipe or a device file from its working folder. | Invalid | Refused: not a regular file (FR-012). |
| A comment of an agent starts with a line that reads like an author ("You, 5 minutes ago"). | Invalid | The office writes the author line outside the rendered text, so the comment shows as text under the agent's name (FR-007). |
| A body or a comment of an agent holds a bidi override or a zero-width character. | Invalid | Shown in visible form; the kept text is not changed (FR-005). |
| The card assignee agent is archived. | Boundary | Its requests are refused as every request of an archived agent is (0044/FR-004, FR-008). |
| A card is deleted after an agent got copies of its attachments. | Boundary | The copies in the agent's copy folder stay; they are the agent's files, and the office does not delete them. |
| A member that is not the assignee asks to read a card. | Unauthorized | Refused and recorded (FR-008). |
| A mentioned agent is renamed or deleted. | Boundary | The mention shows the name that the agent has now, or the name that it had with a note that it was deleted; nothing is sent (FR-015). |
| The server is not reachable when the person posts a comment or adds a file. | Failure | The comment or file is not shown as kept; the typed text stays and the reason shows (0028/FR-002). |
| The office restores a backup. | Boundary | Comments, activity, and attachments are not carried in this change, and the export and import results say so; the attachment total starts at 0 (A8, 0061/FR-008 as modified). |

## Assumptions

- **A1:** The body keeps the text rules of a note, with at most 8,192 characters, so the agent requests and the limits of 0027 stay. Long progress talk goes into comments.
- **A2:** A single line break shows as a line break (as on common code hosts), so that plain notes made before this change read as before without a rewrite (FR-006). Decision Q5.
- **A3:** The editor shows formatting while the person types (a what-you-see editor) and keeps markdown text; a markdown source view is not part of this change. The library choice is in [research.md](research.md). Decision Q3. The plan checks that the editor keeps the marks of lines that the person did not touch (research.md, check 1); if it cannot, the plan records that as a deviation of FR-004.
- **A4:** The card page opens in the middle of the window over the board, as the dialogs of the app do (0045); the owner picks the final place from the mockup of the plan.
- **A5:** The card assignee agent may list the cards of which it is the assignee, and read only those cards, their comments, and their attachments, and add comments and attachments and get copies; it may not edit, move, or delete a card. Its comments and attachments reach every board agent, outside the agent tree of 0002; this is accepted, because the work of a task belongs on the task and the member still cannot change the card. Decision Q1.
- **A6:** Allowed types: images (PNG, JPEG, GIF, WebP), PDF, text (`txt`, `md`, `log`, `csv`, `json`, `yaml`, `yml`, `toml`, `diff`, `patch`), and `zip`. SVG, HTML, and programs or scripts of any kind are not allowed. A zip file is offered only as "Save a copy", never opened with a system program. Limits: 10 MB per file, 20 files per card, 1 GB per office. Decision Q2.
- **A7:** Comments, activity, and attachments of a card are read when its page opens, like the note today (0027 D6); `board.list` adds only the two counts and, for the person's windows, the start of the note (Deviation 4).
- **A8:** The office backup of 0061 does not carry comments, activity, or attachments in this change; a restored office has cards without them, and the export and import results tell the person so (0061/FR-008 as modified), so nothing is lost without notice. A later format version of the backup carries them; it is a follow-up item of this change.
- **A9:** An attached image shows in the Attachments section, not inside the body; a link from the body to an attachment is a later change.
- **A10:** A mention sends nothing to the mentioned agent. A directive from a comment would set the agent's task text (0011/FR-002) and would need a person sender that the directive rules of 0012 do not have, and a directive from an agent's comment would pass the tree rules of 0002. The person who wants an agent to act sends a directive as today.
- **A12:** Text that an agent writes on the board is cleaned of secret values before it is kept (0026/FR-012 as modified). The content of an attachment file is not scanned: an agent's attachment is readable by every board agent and by the card assignee agent, as a file in the agent's working folder is readable by the agent.
- **A13:** The copy folder is a fixed folder of the working folder, so that a copy never lands in a CLI's configuration, a repository's own data, or a file that the agent did not ask for; the agent asks for the copy, and the copy is the agent's file from then on.
- **A11:** Times show as relative text ("5 minutes ago") with the full date and time for assistive technology and on hover.

## Out of scope

- Links between cards, sub-tasks, labels, due dates, priorities, and custom properties.
- Reactions on comments, threads of replies, and comment edits by agents.
- A history of the body text (versions and diffs), and Undo.
- Linking a card to a task session of 0052.
- Images inside the body, and links from the body to attachments (A9).
- Search of bodies, comments, and attachments.
- Carrying comments, activity, and attachments in the office backup (A8).
- Opening an attachment inside the app for types other than images and text.
- Notifications and Needs you items for comments (PB-2; decision Q4).
- A directive, a notification, or access to a card from a mention (FR-015, A10).
- Split: proposed 0090 (card, page, and markdown body: US1 to US4), 0091 (comments and activity: US5, US6), 0092 (attachments: US7), and 0093 (page extras: US8 to US11), shipped in that order; kept as one at the owner's request for one spec with stories that ship in phases. The plan ships one phase per pull request in the order P1 (US1 to US4), P2 (US5, US6), P2 (US7), P3 (US8 to US11).

## Clarifications

### Session 2026-12-20

- Q: One spec or four? Answer: one spec with stories that ship in phases, as the owner asked; the split proposal is recorded under Out of scope.
- Q: Where does the activity of a card come from? Answer: from the board changes that the office already checks; the office action record of 0001/FR-011 keeps only what it keeps today. Decided on the owner's behalf, owner may overturn.
- Q: How does a card get the excerpt of FR-002 when the board list carries no note? Answer: `board.list` and `board.card_changed` carry `body_start`, the first 300 characters of the note cut on a character boundary, on the person's connection only; the agent `board.list` does not change. Decided on the owner's behalf during PR A, 2026-12-20 (Deviation 4).

### Decisions 2026-12-20

Each of these was an open question of the first draft; each was decided by gate on the owner's behalf, 2026-12-20.

- **Q1: Who may post on a card?** Board agents (CEO and team leads), and the card's assignee agent for its own card only (FR-008, FR-012, A5). Reason: progress belongs on the task, and the member still cannot change, move, or delete the card. Accepted with it: the text of a member reaches every board agent (A5).
- **Q2: Which files may be attached, and how large?** The allowed types of A6, 10 MB per file, 20 per card, 1 GB per office, and a zip file only as "Save a copy" (FR-010). Reason: it covers screenshots, logs, and documents, and the app opens nothing that can run.
- **Q3: How should the editor feel?** What you see is what you get, with markdown kept (FR-004, A3). Reason: closest to the request. The editor obeys FR-005, and the plan checks that untouched lines keep their marks.
- **Q4: Should an agent's comment ever reach Needs you?** Never; an agent that needs the person sends a report as today (PB-2). Reason: one way for an agent to reach the person, and Needs you stays calm.
- **Q5: How do the plain-text notes of today become markdown?** They are read as markdown with line breaks kept, and nothing is rewritten (FR-006, A2). Reason: no migration step, and agents keep reading clean text; a few old notes show differently, which FR-006 allows.
- **A8: the backup does not carry comments, activity, or attachments.** Accepted for this change, on the condition that the export and import results tell the person (0061/FR-008 as modified), with a follow-up item to carry them in the next backup format.
- **Split:** one spec, with one pull request per phase in the order P1 (US1 to US4), P2 (US5, US6), P2 (US7), P3 (US8 to US11); each phase ships the MODIFIED entries of its own stories.

## Deviations

- **Deviation 1 (FR-004):** an edit of the body may rewrite the marks of lines that the person did not touch; an untouched body is never sent and stays byte for byte. Found by the plan checks (research.md, "Plan checks", check 1): the pinned editor has no `preserveSource` option. The rewrite covers marks only: in the round trip of 30 texts, no run of letters was lost (check 9).
- **Deviation 3 (FR-009):** the activity of a card keeps only its last 500 entries; older entries, its creation entry included, are removed, and the card page says "Older entries were removed; the last 500 are shown." when that happened. Accepted by the plan gate on the owner's behalf, 2026-12-20. Reason: storage stays bounded under the rate limit for agent board changes, and the page shows at most 500 entries anyway. Deviations 1 and 2 are written here only if the plan checks find them (PLAN.md, T2).
- **Deviation 4 (Context, A7, FR-002):** the board list and the card change event carry `body_start`, the first 300 characters of the note, cut on a character boundary, for the person's windows only; the full note stays out of the list, and the agent `board.list` and its answers do not change (PB-5: a field is only added). Reason: FR-002 asks for an excerpt on each card, and the list carried no note to make it from. Found in PR A (T7); decided on the owner's behalf, 2026-12-20.
- **Deviation 5 (FR-015):** an edit of a comment keeps the mention of an agent that was deleted since, so the comment still shows its name with the note that it was deleted (Edge cases). The plan (D15) kept only the ids of agents that exist, which still holds for a new comment. Decided on the owner's behalf on 2026-12-22: the spec's edge case for a deleted agent asks for it. Found in PR D (T20).
- **Deviation 6 (FR-013):** the title changes through a "Change title" button beside it, not by activating the title itself. Reason: the title is the heading of the page and takes the first focus, so a press on it must not start an edit. Found in PR D (T20), 2026-12-22; the owner may overturn it.

## Follow-ups

- **Backup of the card work (A8):** carry the comments, the activity, and the attachments of the cards in the next format version of the office backup (0061/FR-008). Until then the export and import results tell the person that they are not in the backup.
