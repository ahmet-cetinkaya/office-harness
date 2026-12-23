---
status: shipped
plan: specs/changes/archive/0104-task-panel/PLAN.md
shape: full
capability: task-page
supersedes: 0090/FR-001, 0090/FR-003, 0090/FR-007, 0090/FR-009, 0090/FR-010, 0090/FR-013, 0090/FR-016, 0090/SC-003, 0090/SC-008, 0090/A4, 0027/FR-005, 0029/FR-004, 0029/FR-005, 0033/FR-001, 0033/FR-004, 0033/FR-005
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
---

# 0104: The task page as a panel at the right of the board

## Intent

A task opens today in a dialog over the board. The dialog hides the board, puts the talk about the task below a long description, needs an Edit step for the description, and ends in a row of buttons. The owner chose a panel at the right of the window: the board stays in view and in use, another task is one click away, and the latest comments come first. The person clicks a text and writes, and no typed text is lost on the way to another card, another view, or the end of the app. In a small window the task fills the window.

## Context

- The card page, its safety rules, and its limits are in [Task page](../../../living/task-page/SPEC.md) (0090). The board is in [Task board](../../../living/task-board/SPEC.md), the regions of the window are in [Window accessibility](../../../living/window-accessibility/SPEC.md) (0033), and the agent region is in [Agent panel](../../../living/agent-panel/SPEC.md) (0031).
- This change builds on the board columns that keep at least 280 px and scroll inside the board area (0027/FR-004).
- The window already changes its layout at 1300 and 960 px (0033/FR-004). The card page changes its form at 900 px, a third width. From 900 to 959 px the window shows one region at a time, and the card page then shares the middle region with the board.
- The card page is no longer a dialog, so the dialog rules of 0045 no longer apply to it. They still apply to the confirmations that open from it.

## Terms

| Term | Meaning |
| --- | --- |
| Card page, comment, activity, attachment, property row, markdown editor | As defined in 0090. |
| Kept, card, column, place | As defined in 0027. |
| Region, focus mark, CSS px | As defined in 0033. All widths here are in CSS px. |
| Description | The body of 0090, by the name that the app shows. |
| Side panel | The form of the card page in a window that is 900 px wide or more: at the right edge, with the board beside it. |
| Full page | The form of the card page in a window that is less than 900 px wide: it fills the window above the status bar. |
| Open card | The card that the card page shows. |
| Unsaved text | A description or a title that differs from the kept one, a typed comment that is not posted, or a typed change of a comment that is not saved. |
| Leave the card | Show another card in the card page, close the card page, or open an agent while the card page shows (FR-003). |

## User stories

### US1: The person reads a task beside the board (Priority: P1)

The person opens a task, keeps the board in view, and goes from task to task.

**Why this priority:** it is the choice of the owner and the reason for this change.

**Independent test:** in a window 1440 px wide with a selected agent, open a card, click a second card, move a third one to another column, and close the panel. The board stays in use, and the agent region comes back as it was.

**Scenarios:**

1. Given a window 1440 px wide with an agent in the agent region, When the person clicks a card, Then the side panel shows it in the place of the agent region and the board stays beside it.
2. Given an open side panel, When the person clicks another card, Then the same panel shows that card.
3. Given an open side panel, When the person closes it, Then the agent region shows the same agent, tab, and width as before.
4. Given a window 800 px wide, When the person opens a card, Then the full page shows.
5. Given an open side panel, When the person makes the window 800 px wide and then 1440 px again, Then the same card shows as a full page and then as a side panel, and typed text stays.
6. Given an open side panel, When the person opens an agent by a shortcut, Then the panel closes under FR-010 and the agent shows with focus in its terminal.

### US2: The latest talk comes first (Priority: P1)

The person opens a task to see what is new. The last comments are near the top, and old comments and old activity stay out of the way.

**Why this priority:** the owner asked for this order, and it is what the person reads most.

**Independent test:** a card with 8 comments, a description, 3 attachments, and 14 activity entries shows its last 3 comments above the description and 5 activity entries at the end, and one action shows the rest of each.

**Scenarios:**

1. Given a card with 8 comments, When it opens, Then comments 6, 7, and 8 show in this order below "Show 5 earlier comments".
2. Given that card, When the person activates "Show 5 earlier comments", Then all 8 show, oldest first.
3. Given a card with 14 activity entries, When it opens, Then the newest 5 show, one line each, with "Show more"; "Show more" shows all 14, and "Show less" shows 5 again.
4. Given an empty comment field of one line, When it gets focus, Then it grows and shows its formatting tools and its Comment button.
5. Given a card with no comment, no description, and no attachment, When it opens, Then "Add a comment", "Write a description", and "Attach" stand in their places.

### US3: The person writes in place and loses nothing (Priority: P1)

The person clicks the description and writes. Leaving the text saves it. When a save fails, the text stays.

**Why this priority:** the board stays in reach while the person writes, so a stray click must not cost text.

**Independent test:** type in a description, click another card, and come back: the text is kept. Repeat with an office that gives no answer: the first card stays, with the text and the reason.

**Scenarios:**

1. Given a description, When the person clicks it and types, Then "Unsaved changes", "Save", and "Undo changes" show.
2. Given an unsaved description, When focus goes to the comment field, Then the description is saved and "Saved" shows.
3. Given an unsaved description, When the person clicks another card, Then the description is saved and the other card shows, with no question.
4. Given an unsaved description and no answer from the office, When the person clicks another card, Then the first card stays, the text stays, and the question of FR-010 shows.
5. Given an agent that changed the card while the person wrote, When the description is saved, Then nothing is overwritten and the person chooses "Save mine over it", "Take theirs", or "Copy mine".
6. Given a typed comment that is not posted, When the person presses Escape, Then the card page stays and asks.
7. Given a typed comment that is not posted, When the person goes to the Office view and back to Tasks, Then the same card and the same comment text show.
8. Given unsaved text, When the person closes the app window, Then the window stays and asks first.
9. Given a title with focus, When the person presses Enter, types, and presses Escape, Then the old title shows and the card page stays open.

### US4: The panel works from the keyboard and with a screen reader (Priority: P2)

The person reaches the board and the panel by key, and a screen reader hears both.

**Why this priority:** every action of the app works from the keyboard (0001/FR-028); this story keeps that true for a panel that is not a dialog.

**Independent test:** with the keyboard alone, open a card, go to the board and back with the region keys, show the next card, edit the title, and close. Focus ends on the open card.

**Scenarios:**

1. Given a card with focus, When the person presses Enter, Then the card page shows it and focus is on its title.
2. Given focus in the side panel, When the person presses Shift+F6 and then F6, Then focus goes to the board region and back to the title of the card page.
3. Given focus on a card of the board and an open side panel, When the person presses Down, Then focus goes to the next card and the panel still shows the open card.
4. Given focus on the title of the card page, When the person presses Alt+PageDown, Then the next card of the column shows with focus on its title.
5. Given focus in the description, When the person presses Alt+PageDown, Then the open card stays.
6. Given an open menu in the card page, When the person presses Escape twice, Then the menu closes first and the card page second.
7. Given the Actions list of a card, When the person picks Edit, Then the card page shows that card with focus in its description.

### US5: Agents, drags, and files work around the open panel (Priority: P2)

Agents change cards while the person reads one, and the person drags cards and files with the panel open.

**Why this priority:** the board changes on its own while agents work, and it stays in use while the panel is open.

**Independent test:** with a card open, an agent comments on it, moves it, and deletes it. The panel follows within 2 seconds each time, and focus and the scroll place of the board stay.

**Scenarios:**

1. Given an open card, When an agent moves it to Done, Then Status and the place in the top bar change within 2 seconds, and focus does not move.
2. Given an open card with unsaved text, When an agent deletes the card, Then the card page says who deleted it and offers to copy the text.
3. Given an open side panel, When the person drags a card to another column, Then the card moves and the panel shows the same open card.
4. Given an open side panel, When the person drops a file on it, Then the file becomes an attachment of the open card; a file dropped on the board does not.

## Requirements

### ADDED

- **FR-001** (US1): WHILE the Tasks view shows an open card and the window is at least 900 px wide, THE SYSTEM SHALL show the card page as a side panel that is not modal, at the right edge of the window, with a width of 46% of the window, at least 440 px and at most 620 px; SHALL keep the board beside it, at least 360 px wide and in use; SHALL NOT show the agent region; and WHEN the card page closes or another view shows, SHALL show the agent region again with the same agent, agent tab, width, tray, and unsaved settings as before.
- **FR-002** (US1): WHILE the Tasks view shows an open card and the window is less than 900 px wide, THE SYSTEM SHALL show the card page as a full page in the place of the board, the view tabs, and the navigation; and WHEN the window crosses 900 px, SHALL change the form of the card page and keep the open card, the unsaved text, and the focus.
- **FR-003** (US1): WHEN the person opens an agent (0031/FR-004) while the card page shows, THE SYSTEM SHALL close the card page under FR-010 and then show the agent as 0031/FR-004 says; IF the person chooses to keep writing, THEN THE SYSTEM SHALL keep the card page and not open the agent.
- **FR-004** (US1, US4): WHILE a card page shows beside the board, THE SYSTEM SHALL mark the open card on the board by more than color, and to assistive technology as the current card; WHEN the person shows a card in the card page, SHALL scroll the board area only as far as the open card needs to be in view; and WHEN the person moves focus on the board with the keys of 0090/FR-016, SHALL keep the open card.
- **FR-005** (US4): WHEN the person shows a card in the card page, THE SYSTEM SHALL put focus on the title of the card page without starting an edit, or, for the Edit action or F2 on the card, in its description as soon as it is read; WHEN the person closes the card page, SHALL put focus on the open card, or, when it is not on the board or not under the project choice, on its neighbour in the column or that column's New card; and SHALL make the card page a region that is named by the title of the card, that Tab reaches after the board, and that the region keys reach (0033/FR-001) with focus on its title.
- **FR-006** (US4): WHEN the person presses Escape with focus in the card page or on the board, THE SYSTEM SHALL do the first of these that applies: close the open dialog, menu, or list; take Escape on the question of FR-010 as "Keep writing"; restore the title or the property in edit; close the card page under FR-010. WHILE focus is elsewhere in the window, THE SYSTEM SHALL NOT close the card page on Escape.
- **FR-007** (US4): WHILE the side panel shows, THE SYSTEM SHALL keep both the board and the card page readable to assistive technology; and in both forms of the card page, SHALL speak each announcement of the board and of the card page exactly once, one after another.
- **FR-008** (US3): THE SYSTEM SHALL let the person click or focus the description and write in it, with no Edit step; WHILE it is unsaved, SHALL show "Save" and "Undo changes" below it; SHALL save it WHEN focus goes from the description and its own controls to another place in the window, WHEN the person activates Save, and WHEN the person presses Ctrl+Enter (Cmd+Enter on macOS) in it; SHALL send nothing when the description is not changed (0090/FR-004); and WHEN the person activates "Undo changes", SHALL show the kept description and send nothing.
- **FR-009** (US3): IF the office does not keep the description (0028/FR-002, 0029/FR-001, 0029/FR-005), THEN THE SYSTEM SHALL keep the typed text in place and open for writing and show the reason beside it: for no answer or a failed store, with "Try again" and "Copy text"; for a broken rule, with the rule and "Copy text"; and for a card that another window or an agent changed, with who changed it, the description that the office keeps now or the note that it is the same as before, and "Save mine over it", which replaces only the description, "Take theirs", which drops the typed text and sends nothing, and "Copy mine", which copies the typed text and keeps the choice open. WHILE this choice is open, THE SYSTEM SHALL NOT save the description by itself. A change that the person makes to the open card in the same window SHALL NOT count as a change by another.
- **FR-010** (US3): WHEN the person leaves the card with unsaved text, THE SYSTEM SHALL first save an unsaved title and description, unless the choice of FR-009 is open, and SHALL NOT send a title that the office refused for a change by another; IF unsaved text is left after that, THEN THE SYSTEM SHALL stay on the card, say which text is not saved, and ask, with "Keep writing", which has the first focus and goes back to that text, and "Discard", which drops the unsaved text and goes on. WHEN the person closes the app window with unsaved text, THE SYSTEM SHALL keep the window open and ask the same at once, naming the card, and "Keep writing" SHALL show that card. For a close of the card page or the window, THE SYSTEM SHALL also offer "Save and close" WHEN the title and the description are the only unsaved text and the office has not refused them for a rule or a change by another, and SHALL close only after the office kept them. A close of the app window with no unsaved text SHALL close it as before, also when the window content does not respond; and IF the question does not show within 3 seconds of a close, THEN the next close SHALL close the window.
- **FR-011** (US3): WHEN the person shows another view or a file tab, or the window loses its connection to the office, THE SYSTEM SHALL keep the open card and all unsaved text without a question, and WHEN the Tasks view shows again, SHALL show the same card with the same unsaved text and its save state.
- **FR-012** (US5): WHEN another window, an agent, or the office changes the open card, THE SYSTEM SHALL show the change in the card page within 2 seconds, and SHALL NOT replace unsaved text, move the focus, or scroll the board; and WHEN another window or an agent deletes the open card, SHALL say in the card page that the task was deleted, and by whom for an agent, turn off every action but Close and the copy, offer to copy the unsaved text when there is any, and close only when the person closes it.
- **FR-013** (US5): WHEN the person drags a card on the board, THE SYSTEM SHALL move it as 0027/FR-007 says and SHALL NOT open or close the card page or show another card in it; IF a card is dropped on the card page, THEN THE SYSTEM SHALL change nothing, the texts of the card page included; and IF a file is dropped outside the card page, THEN THE SYSTEM SHALL NOT attach it and SHALL NOT open it in the window.

### MODIFIED

- **0090/FR-001** (US1): WHEN the person clicks any part of a card other than its Actions button and its action list, THE SYSTEM SHALL open the card page of that card, or, WHILE a card page shows beside the board, show that card in it under 0104/FR-010, and SHALL NOT do so when the press starts a drag of the card or ends a text selection inside it; a click on the open card SHALL change nothing but the focus, which goes to the title of the card page; the keyboard ways to open a card of 0027/FR-005 stay. (modified by 0104)
- **0090/FR-003** (US2, US3): WHEN the person opens a card, THE SYSTEM SHALL show the card page with, in this order: a top bar with the actions Previous card and Next card, the place of the card as "n of m in" and the name of its column, the save state, a menu with Delete, and Close; the title as its heading; the property rows Status, Assignee, Project, Last changed (changer and time), and Created (time), each with an icon, its name in muted text, and its value at the right with no box around it, an empty value as text; the comments with the comment field; the rendered description; the attachments; and the activity. THE SYSTEM SHALL show the text of the empty state in place: "Add a comment" in the comment field, "Write a description" in the description, and "Attach" for the attachments; SHALL keep the top bar in view while the rest scrolls; SHALL show no row of actions at the end; SHALL count in "n of m" only the cards that the project choice shows, and for an open card that it hides, show the column alone and turn off Previous card and Next card; and SHALL show as save state "Unsaved changes", "Saving", "Saved", "Not saved", or "Changed elsewhere", and nothing before the first edit. The title, the description, and the properties are edited in place under 0104/FR-008 and 0090/FR-013, and the rules of 0029/FR-001, 0029/FR-002, and 0029/FR-005 apply. (modified by 0104)
- **0090/FR-007** (US2): WHEN the person posts a comment on a card, by its Comment button or by Ctrl+Enter (Cmd+Enter on macOS) in the comment field, THE SYSTEM SHALL keep it only IF its text meets the text rules of a note with at most 4,000 characters and is not blank, and the card holds fewer than 500 comments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing, name the rule, and keep the typed text; THE SYSTEM SHALL show the last 3 comments of a card, oldest first, and above them, when there are more, "Show N earlier comments", which shows all of them, SHALL always show a comment with an unsaved change, and SHALL NOT hide a comment that shows when a new one arrives; SHALL show each comment with its author and its time on a line that the office writes outside the rendered text, so that no comment text can show as an author, and its rendered text (FR-005), in every open window within 2 seconds; SHALL show the comment field as one line that grows WHEN it gets focus and stays grown WHILE it has focus or text; SHALL let the person edit and delete their own comments and delete an agent's comment after a confirmation that names the author; SHALL show the actions of a comment WHILE the pointer or the keyboard focus is on that comment, and always on a device without hover; SHALL NOT let a comment change the card version or count as a change of the card for 0028/FR-001; and SHALL announce a comment that the person posted in a window once in that window (0027/FR-010) and no comment of an agent. (modified by 0104)
- **0090/FR-009** (US2): THE SYSTEM SHALL keep for each card its activity: one entry for its creation, each change of its title, body, status, project, or assignee (an office clear of 0029/FR-003 included), each attachment added or removed, each copy of an attachment that an agent got (FR-012), and each comment removed, each with what changed (for a move, the old and the new column; for the body, only that it changed), who did it (the person, an agent by its name then, or the office), and the time; SHALL show in the card page the newest 5 entries, newest first, on one line each, and, when there are more or an entry is cut to fit its line, "Show more", which shows up to the last 500 entries in full, and then "Show less"; and SHALL start the activity of a card made before this change with one entry that says that its earlier history was not kept. (modified by 0104)
- **0090/FR-010** (US5): WHEN the person adds files to a card by the file picker, a drop on the card page, or a paste, THE SYSTEM SHALL keep each file only IF it is a regular file, its type is an allowed type by its name and, for images and PDF, by its content, it is at most 10 MB, the card then holds at most 20 attachments, and the office then holds at most 1 GB of attachments; IF a rule breaks, THEN THE SYSTEM SHALL keep nothing of that file and name the file and the rule; THE SYSTEM SHALL show each attachment as a chip with an icon, its name in visible form, and its size, and WHEN the person activates the chip, SHALL show its type, author, and time with its actions; SHALL show an image inside the app with no script and nothing loaded from elsewhere, a text file (a `.md` file included) as plain text under 0016/FR-009 and never in the markdown frame of 0039, offer for a PDF to open it with the system program for its type or to save a copy, and offer for a zip file only to save a copy; SHALL NOT read or check the content of a text or zip file beyond its type; SHALL let the person remove an attachment after a confirmation; and SHALL NOT let an attachment added or removed change the card version or the changer of the card. (modified by 0104)
- **0090/FR-013** (US3): WHEN the person activates the value of the Status, Assignee, or Project row, or clicks the title or presses Enter on it, THE SYSTEM SHALL let the person change it in place, and SHALL keep each choice as one change under the rules of 0027/FR-007, 0029/FR-001, 0029/FR-002, and 0029/FR-005, with Escape restoring the value before the change; SHALL save a changed title on Enter and WHEN focus leaves it; and IF the office does not keep the title, THEN THE SYSTEM SHALL keep the typed title in place with the reason, show the title that the office keeps now when another changed it, and send the typed title again on Enter, over that one; and WHEN the office refused the title for a change by another, SHALL send it on Enter only, never because focus left it or the person leaves the card. (modified by 0104)
- **0090/FR-016** (US4): WHILE a card has focus, THE SYSTEM SHALL move focus with Up and Down to the previous and next card of the column, with Left and Right to the card at the nearest place of the previous and next column, and with Home and End to the first and last card of the column; and WHILE focus is in the card page and not in a text field, SHALL show the previous and next card of the column on Alt+PageUp and Alt+PageDown, under 0104/FR-010, and change nothing at an end of the column; these keys are listed with the fixed widget keys of 0036. (modified by 0104)
- **0090/SC-003:** The card page shows the top bar, the title, 5 property rows, the comments, the description, the attachments, and the activity in the order of FR-003 in 1 of 1 checks, and 0 Edit, Delete, or Close buttons at its end; with the keyboard alone the person opens a card, edits its title and description, and closes the page with 0 pointer actions, and focus is on the card after close. (modified by 0104)
- **0090/SC-008:** After a card is made, moved, its assignee changed by a board agent, its body edited, an attachment added and removed, and a comment removed, the card page shows the newest 5 of 7 entries, and all 7 after "Show more", newest first, each with the change, the actor, and the time, and the body entry holds no body text; a card made before this change starts with the "not kept" entry (1 of 1). (modified by 0104)
- **0090/A4:** The card page opens at the right of the board as a side panel, or as a full page in a window that is less than 900 px wide (0104/FR-001, 0104/FR-002). (modified by 0104)
- **0027/FR-005** (US4): WHEN the person opens a card, by Enter on the focused card, by a click anywhere on the card (0090/FR-001), or from the card's action list, THE SYSTEM SHALL show it in the card page (0090/FR-003), and, WHEN the person presses Escape as 0104/FR-006 says or closes the page, SHALL close it under 0104/FR-010 and put focus on the card as 0104/FR-005 says. (modified by 0090, 0104)
- **0029/FR-004** (US3): WHEN the person deletes a card, from the board or from its card page, THE SYSTEM SHALL ask the person to confirm, naming the card, the number of its comments and attachments (0090/FR-011), and, when its card page holds unsaved text, that this text goes too; SHALL change nothing on Escape or Cancel, the card page and its text included; WHEN the person confirms, THE SYSTEM SHALL remove the card with its comments, activity, and attachments, close its card page, and move focus to the next card of the column, or the previous one, or the column's New card; and IF the office does not keep the delete, THEN THE SYSTEM SHALL keep the card page and its text. (modified by 0090, 0104)
- **0029/FR-005** (US3): IF a change of this spec is to a card that anyone (another window or an agent) changed or deleted after the sending window saw it, THEN THE SYSTEM SHALL refuse it with the reason that the card changed, or was deleted, under 0028/FR-001 and 0028/FR-002; for a title or a description that the person types, the window saw the card as it was when the person began to type that text, or as a later change that the person made in the same window left it, while that text of the card stayed the same as the typed one started from. (modified by 0090, 0104)
- **0033/FR-001** (US4): THE SYSTEM SHALL order keyboard focus in the window as the navigation region, the view tabs, the header of the middle view, the middle view, the card page WHILE it shows beside the board (0104/FR-001), the agent region WHILE it shows, and the status bar; and WHILE keyboard focus is outside a terminal, WHEN the user presses F6 or Shift+F6, THE SYSTEM SHALL move focus to the next or previous region that shows, the card page included. (modified by 0104)
- **0033/FR-004** (US1): WHILE the window is 1300 CSS px wide or more, THE SYSTEM SHALL show the three regions; WHILE it is 960 to 1299 CSS px wide, SHALL show the navigation region as icons, each with its accessible name, its label on focus and on hover, and its count as text, and with no short Needs you list (0031/FR-002) and no Floors list (0032/FR-004), which stay reachable from the Needs you view and the Office view; and WHILE it is less than 960 CSS px wide, SHALL show one region at a time, the middle region by default, the agent region in full when the user opens an agent, with a Back action and the focus shortcut that return to the middle region, and the navigation region as a drawer that opens and closes from the keyboard; EXCEPT that WHILE the card page shows, the agent region does not show at any width and the card page takes its place, inside the middle region from 900 to 959 CSS px (0104/FR-001), and below 900 CSS px the card page takes the place of the middle region, the view tabs, and the navigation (0104/FR-002). (modified by 0104)
- **0033/FR-005** (US1): THE SYSTEM SHALL show the window at every width down to 360 CSS px, 200% zoom included, with no sideways scrolling of the window and no clipped text, except inside a terminal, which keeps its columns, inside the board area, which scrolls to its columns (0027/FR-004), and except an activity entry that ends in a cut mark and shows in full after "Show more" (0090/FR-009); SHALL show no text smaller than 12 CSS px; SHALL lower the number of desks per member row of a team floor as the middle region gets narrower; and SHALL give the board view the full width of the window when one region shows at a time and no card page shows beside the board (0027/FR-004). (modified by 0104)
- **0028 and 0029, term "Saw":** A window saw a card when it last showed that card as the office keeps it. A card is changed by anyone when a window or an agent changes it (0029, 0030). The office's clear of a gone assignee or project (0029/FR-003) is not a change for this rule. For a title or a description that the person types, 0029/FR-005 as modified says which state the window saw. (modified by 0104)
- **0031, term "Agent whose Terminal tab shows in the focused window"**: The selected agent, while the agent region shows on the Terminal tab and the window has the system focus. At a width where one region shows at a time (0033), and while a card page shows (0104), this holds only while the agent region shows. Where an earlier spec says "the agent whose terminal is open in the focused window", it means this agent. (modified by 0104)

### REMOVED

- None. The "Change title" button of 0090 (Deviation 6) goes with 0090/FR-013 as modified: the title takes focus without an edit, so a click on it can start one.

### PRESERVED

- **PB-1:** A description that the person did not change is never sent and stays byte for byte (0090/FR-004), and the kept notes of old cards are not rewritten (0090/FR-006).
- **PB-2:** The markdown safety rules hold in the description, the comments, the conflict text of FR-009, and a paste (0090/FR-005).
- **PB-3:** The limits stay: 200 characters for a title, 8,192 for a description, 4,000 for a comment, 500 comments, 20 attachments of 10 MB, 1 GB for the office (0027/FR-006, 0090/FR-007, 0090/FR-010).
- **PB-4:** A change of a card that another window or an agent changed first is refused and never overwrites by itself (0028/FR-001, 0029/FR-005).
- **PB-5:** The formatting tools, the list on `/`, and the mentions work as before in the description and in comments (0090/FR-014, 0090/FR-015).
- **PB-6:** What agents may read and do on a card, and the attachment storage, stay (0090/FR-008, 0090/FR-011, 0090/FR-012).
- **PB-7:** The board keeps its moves by drag, by Alt+Arrow, and by the action list, its F2 and Delete keys, its project choice, and its column widths (0027/FR-004, 0027/FR-007, 0029/FR-007, 0029/FR-008).
- **PB-8:** An agent runs on while its region does not show, and its output is there when the region shows again. Its events notify the person as for any agent whose terminal does not show (0003/FR-006).
- **PB-9:** The New card dialog, its fields, and its rules stay as they are (0027/FR-006, 0029/FR-009).

## User experience

- **Flow:** the person clicks a card. The panel opens at the right, the card is marked on the board, and focus is on the large title. The person reads the properties and the last comments, writes a comment in the field below them, or clicks the description and writes. Leaving the text saves it. Previous card and Next card in the top bar, or a click on the board, show another card. Close, or Escape, brings back the agent region.
- **Look:** the owner approved the side panel of the mockup for this change. A quiet top bar; a large title; property rows without boxes; thin lines between the sections; no field borders until a text has focus; comments with a small picture of the author; attachments as chips; activity in small muted text. The panel has a line at its left edge and no shadow over the board.
- **States:**

  | State | What shows | Covered by |
  | --- | --- | --- |
  | Loading | The title and the properties at once, and "Loading the task" for the rest | Edge cases |
  | Read failed | "The task could not be read" with Retry | Edge cases |
  | Empty sections | "Add a comment", "Write a description", "Attach" | 0090/FR-003 |
  | Unsaved, saving, saved | The save state in the top bar; "Save" and "Undo changes" below the description while it is unsaved | FR-008, 0090/FR-003 |
  | Not saved | The reason beside the text, with "Try again" where it applies and "Copy text" | FR-009 |
  | Changed elsewhere | Who changed it, their text, and the three choices | FR-009 |
  | Question before leaving | "Save and close" where it applies, "Keep writing", "Discard" | FR-010 |
  | Deleted elsewhere | Who deleted it, and the copy offer | FR-012 |
  | 500 comments reached | Posting is off, with the reason; typed text stays | 0090/FR-007 |
  | Older activity removed | The note of 0090 after "Show more" | 0090/FR-009 |

- **Accessibility:** the card page is a named region, not a dialog, and does not trap Tab. The title is a heading, and each section has a name. Icon buttons have names, and Previous card and Next card say when they are off. The question, a failed save, and a conflict are announced once. An action that shows on hover also shows on keyboard focus. Contrast, focus mark, and text size follow 0033/FR-005, 0033/FR-007, and 0033/FR-008 in both themes. The full page reflows at 360 px and at 200% zoom with no sideways scroll.

## Success criteria

- **SC-001:** With a card open, at window widths of 900, 959, 960, 1299, 1300, and 1920 px, the panel is 440, 441, 442, 598, 598, and 620 px wide (1 px more or less), the board is at least 360 px wide, the agent region does not show, and the window does not scroll sideways (6 of 6). At 899, 760, and 360 px the full page shows (3 of 3).
- **SC-002:** After 10 rounds of open and close, the agent region shows the same agent, agent tab, and width, and a typed but unsaved agent setting is still there (10 of 10).
- **SC-003:** With a card open, 10 clicks on 10 other cards show each of them in the panel, and 5 drags to another column move 5 of 5 cards with 0 changes of the open card.
- **SC-004:** A card with 8 comments and 14 activity entries shows 3 comments and 5 entries when it opens, and 8 and 14 after one action each. A new comment of an agent shows within 2 seconds and hides 0 comments. In a window 1440 by 900 px, a card with 3 one-line comments and a long description shows its title, its properties, and its comments with no scroll.
- **SC-005:** An unsaved description is kept after each of 7 ways out: a click on another card, Previous card, Next card, Close, Escape, another view, and focus on the comment field (7 of 7, with 0 questions). Opening 10 cards and clicking into each description with no change sends 0 changes.
- **SC-006:** With an office that gives no answer to a save, each of 5 ways out (another card, Next card, Close, Escape, and opening an agent) keeps the card and the typed description and shows the reason and the question (5 of 5). "Keep writing" returns to the text, and "Discard" goes on (1 of 1 each).
- **SC-007:** After an agent changes the description of an open card with unsaved text, the save overwrites nothing; "Save mine over it" keeps the person's description and every other field as the agent left it; "Take theirs" shows the agent's text and sends 0 changes; "Copy mine" puts the typed text on the clipboard and keeps the choice open (3 of 3). When the person changes the status between the agent's change and the save, the save overwrites nothing either (1 of 1).
- **SC-008:** A typed comment and a failed description survive 10 of 10 changes of the view and 1 of 1 loss and return of the connection. A close of the app window with each of the 4 kinds of unsaved text asks first (4 of 4), and with none asks nothing.
- **SC-009:** With the keyboard alone, the person opens a card, reaches the panel and the board by F6 and Shift+F6 and by Tab, shows the next and the previous card, changes the title and a property, posts a comment, saves the description, and closes the panel, with 0 pointer actions; focus is where FR-005 says after each open and close (10 of 10).
- **SC-010:** Escape closes an open menu, restores a title in edit, and restores a property in edit, each with the card page still open (3 of 3), and then closes the page. The 4 arrow keys, Home, and End on the board change the open card 0 of 6 times, and Alt+PageDown in the title edit, the description, and the comment field shows another card 0 of 3 times.
- **SC-011:** An accessibility check of the side panel and of the full page, in both themes, finds 0 serious or critical violations, and with the side panel open assistive technology finds both the board and the card page. A move on the board and a save in the panel are each announced once (2 of 2; the Linux residual of 0027/A13 applies).
- **SC-012:** An agent moves, edits, and comments on the open card: 10 of 10 changes show within 2 seconds, and focus and the scroll place of the board stay. After an agent deletes it, the page names the agent, and the copied text equals the unsaved text (1 of 1).
- **SC-013:** Of 4 files, the 2 dropped on the panel are attached to the open card, and the 2 dropped on the board and on the navigation are not attached and leave the window as it was. A card dropped on the description changes 0 characters of it.
- **SC-014:** With a card open and the Terminal tab of an agent selected in the agent region that does not show, 5 of 5 events of that agent notify the person as for an agent whose terminal does not show.

## Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| The rest of the card is still being read. | Boundary | The title and the properties show from the board; "Loading the task" shows for the rest, and the description takes no text yet. For Edit, focus goes to the description when it is read, unless the person moved the focus. |
| The card cannot be read. | Failure | "The task could not be read" with Retry. Close and another card work. |
| The person types on while a save is on its way. | Concurrent | The new text stays and is unsaved; the next save sends it. |
| The person types and then restores the same text by hand. | Boundary | It counts as not changed: nothing is sent, and leaving asks nothing. |
| An agent changes only the status while the person writes the description. | Concurrent | Status changes in place. The save is refused, as one rule covers the whole card (0028/A1); the page says that the description is the same as before. |
| The card changes again while the choice of FR-009 is open. | Concurrent | The page shows the newest kept description. "Save mine over it" that meets a newer change is refused and asks again. |
| An agent changes the description while it has focus and no unsaved text. | Concurrent | The new text shows, and focus stays in the description. |
| The person chooses a second card while the first save waits for its answer. | Concurrent | The last choice counts; the first card stays until the answer, at most 2 seconds (0028/FR-002). |
| Both a failed description and a typed comment are unsaved. | Boundary | One question names both. "Save and close" is not offered. |
| The description breaks a rule (too long). | Invalid | The rule shows, the text stays, and leaving asks without "Save and close". |
| The person switches to another program while writing. | Boundary | Nothing is saved and nothing is lost; the text stays unsaved in the window. |
| The clipboard is not available. | Failure | The page says so, and the text stays. |
| The open card leaves the project choice. | Boundary | The card page stays; the top bar shows the column alone, and Previous card and Next card are off. |
| The open card moves to another column. | Concurrent | Status, the place, and Previous card and Next card follow the new column. |
| The card with focus on the board is the open card, and an agent deletes it. | Concurrent | Focus goes to the neighbour (0029/FR-004), and the card page shows that the task was deleted. |
| Focus is in the card page when the open card is deleted elsewhere. | Concurrent | Focus stays in the page, on its message when the control with focus is gone. |
| The person deletes another card while a card is open. | Boundary | The confirmation names that card, and the card page stays. |
| The connection returns and the open card is gone. | Failure | The page shows the deleted state with the copy offer. |
| The person closes the window while the connection is lost and text is unsaved. | Failure | The question shows. "Save and close" that gets no answer keeps the window open, and "Keep writing" keeps the text until the connection is back. |
| The office rejects the access of the window. | Unauthorized | The state of 0001 shows. The unsaved text stays in the window and shows after access is back (FR-011). |
| The person selects text in the panel and releases the pointer over a card. | Boundary | No card opens. |
| A title of 200 characters, or a long word. | Boundary | It wraps inside the panel; nothing scrolls sideways. |
| The window content does not respond. | Failure | With no unsaved text the window closes as before. With unsaved text the first close waits for the question, and a second close after 3 seconds closes the window. |
| The window closes from another view while text is unsaved. | Boundary | The question names the card; "Keep writing" shows the Tasks view with it. |
| Two windows show the same card. | Concurrent | Each has its own unsaved text; the first save is kept, and the second meets FR-009. |

## Assumptions

- **A1:** The owner chose the side panel, and the decisions on order, saving, and focus came with the request. The entries below are defaults of this spec that the owner can correct.
- **A2:** The width of the panel follows the window; the person cannot drag it. 46%, 440 px, and 620 px come from the approved look. With them the board keeps 360 px at every width from 900 px.
- **A3:** The full page leaves only the status bar in view. To change the view, the person closes the page first.
- **A4:** Opening an agent closes the card page, because the person asked to see that agent and both use the same place.
- **A5:** Leaving the title saves it, as leaving the description does, so both texts follow one rule. After a conflict on the title, a second Enter saves over the other title, which shows beside it; a title is short enough to need no three choices.
- **A6:** A comment is never posted by itself. Only the person posts it.
- **A7:** The formatting tools of the description and of a comment show while that text has focus, so the page stays quiet.
- **A8:** Unsaved text lives in the window and is not stored. A crash or a forced end of the app loses it.
- **A9:** Closing the view tab of Tasks counts as showing another view: the card and its text are there when Tasks opens again.
- **A10:** A new comment of an agent does not change which comments show, so that a text does not leave while the person reads it. Another card, or a new open, shows the last 3 again.
- **A11:** The type, the author, the time, and the actions of an attachment show when its chip is activated, because a chip has no room for them. The approved look shows the name and the size only.
- **A12:** In a window that is less than 500 px wide the place text may leave the top bar, as in the approved look; assistive technology still gets it.
- **A13:** On close from the board, focus goes to the open card, also when another card had it, so one rule covers every close.

## Out of scope

- On macOS, the question of FR-010 on Cmd+Q, Quit, and a logout, which end the app without a close of its window. Added by the code review of this change.
- Unsaved text of any other form, such as an agent setting or the New card dialog: closing the app window asks only about the text of the card page.
- The New card dialog. It stays a dialog with boxed fields and may look out of place beside the new panel; a later change can bring it in line.
- A drag to change the width of the panel, a choice between a panel and a dialog, and an address for a card.
- More than one open card in a window, and keeping the open card across a restart of the app.
- A merge of two descriptions, and a history of its text.
- A change of what the office keeps, of the limits, or of what agents can do on a card.
- Split: proposed 0104 (the panel, its order, and its keys: US1, US2, US4, US5) and a second change (writing in place and unsaved text: US3), in that order; kept as one because the request is one spec, and because a panel that is not modal without the rules of US3 would lose typed text.
