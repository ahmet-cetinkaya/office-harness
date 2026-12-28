---
status: approved
shape: full
capability: office-scene
supersedes: 0051/FR-008, 0064/A10, 0064/FR-006, 0064/FR-007, 0064/PB-2, 0064/SC-008, 0114/FR-004, 0114/FR-007, 0114/SC-007
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-28
---

# 0115: A cork board shows the tasks of a team

## Intent

The Office view shows who works, but not how much work a team has. The person has to open the Tasks view and read the assignee of each card. This change hangs a cork board on the back wall of each team floor. Each task of the team is a colored paper note on it, in columns as in the Tasks view, and a team with many tasks has a crowded board.

## Terms

| Term       | Meaning                                                                                                                                                                   |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cork board | The board on the back wall of a team floor that holds one paper note for each task of the team.                                                                           |
| Team task  | A card of the Tasks view whose assignee is the lead or a member of the team.                                                                                              |
| Note       | One small paper on a cork board. It has a color, two lines that stand for writing, and no words.                                                                          |
| Grid       | The places for notes in one column, beside and under each other, with no note over another.                                                                               |
| Crowded    | A column with more notes than its grid has places.                                                                                                                        |
| Loose note | A note of a crowded column beyond the places of the grid.                                                                                                                 |
| Free wall  | The part of the back wall from the start of the wall pieces (past the floor sign and the lead room) to 15 CSS px before the right wall, in CSS px as the wall shows them. |

## User stories

- **US1 (P1): See the work of a team at a glance.** The person looks at a floor and sees how much work waits, runs, is blocked, and is done. _Why first:_ it is the wish itself. _Independent test:_ a reader of one still picture says which of 3 teams has the most work and which has a blocked task.
  - **S1:** Given a team with 5 tasks to do, 3 in work, 1 blocked, and 3 done, when the Office view shows, then its cork board has 12 notes in four columns with 5, 3, 1, and 3 notes.
  - **S2:** Given a team with 14 tasks to do, when the Office view shows, then the first notes of the first column stand in its grid, and only the ones beyond it are pinned at random, over and between the others.
- **US2 (P2): Go from the board to the tasks.** The person presses the board and reads the tasks. _Why second:_ the notes hold no words. _Independent test:_ one press on the board shows the Tasks view.
  - **S1:** Given a cork board, when the person presses it, then the Tasks view shows.
- **US3 (P2): The same facts without seeing the board.** _Why:_ color and place alone would leave out some persons. _Independent test:_ a screen reader says the four numbers of each team floor.
  - **S1:** Given a team floor, when a screen reader reads its caption, then it says "Tasks: 5 to do, 3 doing, 1 blocked, 3 done".

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show on the cork board of a team floor one note for each team task, except as FR-003 says for done tasks, in four columns in the order To do, Doing, Blocked, Done, each in the order of that column in the Tasks view. A card without an assignee, and a card of an agent that is not the lead or a member of a team, SHALL show on no cork board. The project choice and the search SHALL change no cork board.
- **FR-002** (US1): THE SYSTEM SHALL hang one cork board at the right end of the free wall of each team floor, above every head, sign, and focus mark of the back row, with the same size on every team floor of one width, also WHILE the team has no task. The size SHALL follow the free wall:
  - Less than 90 CSS px: no cork board.
  - From 90 to less than 244.5 CSS px: the cork board alone, as wide as the free wall, at most 187.5 CSS px. The name board of 0114/FR-005 gives way to it, and the caption holds the names (0114/FR-004).
  - From 244.5 CSS px: the name board, 120 CSS px wide as today, and the cork board with a gap of 10.5 CSS px between them. The cork board takes the rest, so it is 114 to 187.5 CSS px wide.
  - Wider: window strips stand in the space that is left, by the rule of 0064/FR-007. So the cork board comes first, the name board second, and the other window strips last.

  The CEO floor and the No team floor SHALL have no cork board.

- **FR-003** (US1): THE SYSTEM SHALL show of the done tasks only the last ones of the Done column that fit into its grid, so that old done tasks fill no board. The numbers of FR-006 count all of them.
- **FR-004** (US1): THE SYSTEM SHALL place the first notes of each column, in the order of the column in the Tasks view, in its grid, each with a turn of at most 4 degrees. WHILE a column is crowded, THE SYSTEM SHALL keep its grid full and in order, and SHALL pin only the loose notes at places that look random, spread over the whole column, over and between the notes of the grid, each with a turn of at most 16 degrees. The turn of every note SHALL come from the id of its card alone, and the place of a loose note from the id of its card and the size of the column alone, so that they are the same in every window of the same width and after every start. A note SHALL lie over the notes that come before it in the column. WHEN a card leaves the grid, the next ones SHALL move up into it. One loose note SHALL hide no other note completely.
- **FR-005** (US1): THE SYSTEM SHALL give the notes of each column their own color: yellow for To do, blue for Doing, red for Blocked, and green for Done, the same in both themes and WHILE a forced-colors mode is on. The column a note hangs in SHALL say the same as its color.
- **FR-006** (US3): THE SYSTEM SHALL say the number of team tasks in each column to assistive technology with the caption of each team floor, also WHERE the floor has no cork board, and SHALL show the same text in the tooltip of the cork board. A change of these numbers SHALL be said in no live region.
- **FR-007** (US2): WHEN the person presses a cork board, THE SYSTEM SHALL show the Tasks view as it was last seen, with its project choice as it is; IF the chosen project holds none of the tasks of that team WHILE the team has some, THEN THE SYSTEM SHALL change the choice to All projects, so that the person sees the tasks on the board, and SHALL say so in one line of the Tasks view, with the names of the project and the team, until the person leaves the view or chooses a project. A desk, a mascot, a plate, or a sign in front of the board SHALL get the press instead, and a secondary click on the board SHALL open the menu of the floor, as on the wall. The cork board SHALL be a shortcut for the pointer only: no tab stop, so that the building stays one (0005/FR-008), and with no role and no name for assistive technology, which reads the numbers once, in the caption (FR-006). "Tasks" in the navigation opens the same view with the keyboard.
- **FR-008** (US1): WHEN a card is made, moved, given to another agent, or deleted, or an agent moves to another team, THE SYSTEM SHALL show it on the cork boards within 2 seconds, as in the Tasks view (0027/FR-009), without motion, also WHILE "reduce motion" is on. The change itself SHALL draw the picture, and SHALL paint again only the cork boards whose notes change: one, or two when the task moves to another team.

### MODIFIED

Each entry has its full text. What changes, in short: the cork board is the one prop that takes a press (0064/FR-006, 0064/SC-008); the window strips and the name board share the wall with it (0064/FR-007, 0064/PB-2, 0114/FR-007, 0114/SC-007); its notes come and go with the tasks and hold no words (0051/FR-008, 0064/A10); and the caption holds the numbers for assistive technology (0114/FR-004).

- **0064/FR-006** (US1, US2, US3): THE SYSTEM SHALL keep every prop out of the accessibility tree and out of the tab order; SHALL, at every point of the scene, give a pointer hover or click to the same desk, or to no desk, and show the same pointer shape, as with the props hidden, so that the pointer still reaches the desk whose mascot, desk, or plate is in front (0051/FR-002), with the cork board of a team floor as the one exception: WHERE no desk, mascot, plate, or sign is in front of it, a hover shows the pointer shape of a link and the tooltip of 0115/FR-006, and a primary click does what 0115/FR-007 says, while a secondary click does the same as on the wall beside it; and SHALL leave the tab stop of the building, the keys of 0005/FR-008, Next waiting (0051/FR-003), and bring into view (0051/FR-004) as they are. (modified by 0115)
- **0064/FR-007** (US1): WHILE the Office view shows the Isometric style, WHERE the back wall of a room holds 2 or more window strips, THE SYSTEM SHALL show one wall board in place of the second window strip from the left, or, WHERE the back wall of a team floor holds, besides the window of the lead room, only one window strip and that strip has its full width, in place of that strip, centred where that strip stands, on a team floor with the size of that strip with its sill and the names of 0114/FR-005, and on every other floor with the size it has today, so that the back wall reads window and board, or window, board, and window where it holds a third strip, and SHALL keep the other window strips, the picture, and the open shelf at their 0051 places; WHERE the back wall of a team floor holds a cork board (0115/FR-002), THE SYSTEM SHALL place the window strips of that wall, and the picture between them, only between the start of the wall pieces and the cork board, by the same rule as on a shorter wall, so that a strip without room there is left out, and SHALL show the name board only WHERE a strip of full width stands there, so that the name board gives way to the cork board on a wall with room for only one of them; WHERE the back wall holds fewer window strips than that, or FR-005 leaves the wall board out, or the wall board would not be a visible prop, THE SYSTEM SHALL show the window strips of the 0051 set and no wall board; and THE SYSTEM SHALL decide the wall board only from the window strips of the back wall and from the check of FR-005 and the visible prop rule against what the floor already shows, the room props of the arrangement included, so that it follows a change of width as they do and shows the same after a restart, in every window of the same width, and in both themes, and SHALL NOT let it change the kind or the place of a room prop of the arrangement. (modified by 0114) (modified by 0115)
- **0064/PB-2:** Every floor, room, lead room, desk, plate, and object of the 0051 set keeps, at every width and team size, the size and the place it has with the props hidden (A14), except the window strip that a shown wall board takes the place of (FR-007), which shows with the props hidden; the cork board of a team floor, and the places that the window strips and the picture beside it take (0115/FR-002, FR-007), are the same with the props hidden; a project frame adds height between the floors, and the back wall of 0114/FR-007 adds the same height to each team floor of one width, on top; neither moves anything inside a room; so the scroll, the CEO floor that stays in view and its height limit (0005/FR-003), the Floors list (0032/FR-004), and bring into view (0051/FR-004) work as before. (modified by 0114) (modified by 0115)
- **0064/SC-008:** With 30 agents, the accessibility tree holds 0 props, the building is still one tab stop, and the keys of 0005/FR-008 and 6 uses of Next waiting reach the same desks in the same order as before this change; and 20 of 20 pointer points on props other than a cork board give the same desk, or no desk, and the same pointer shape on hover and on click as with the props hidden; and on a cork board, 5 of 5 points with nothing in front of it open the Tasks view on a primary click and the menu of the floor on a secondary click. (modified by 0115)
- **0064/A10:** A prop shows no readable word but the two names on a name board (0114/FR-005), which are the person's own words, so the scene needs no translation and shows no brand by accident; marks painted on a board, a book, or a note of a cork board (0115) are not words. (modified by 0114) (modified by 0115)
- **0051/FR-008** (0051 US1; 0064 US1, US2, US3; 0092 US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, the mascots, and the room props and desk props of 0064) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades, in the light theme and in the dark theme, in the day look and in the night look (0092/FR-002); and SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object. In addition, for the props of 0064, THE SYSTEM SHALL show a room prop that hangs on a wall with at least its front and one edge in different shades, which for such a prop takes the place of the top, front, and sides of the rule above because a thin object on a wall shows little of its top and sides, and which changes that rule for no other object; SHALL show on no prop a logo, a wordmark, a brand, or a readable word, the two names on a name board (0114/FR-005) excepted; SHALL ship no image or model file for a prop that is taken from another party; SHALL animate no prop: a prop does not move, flash, or change with an agent's status, a Needs you item, the pointer, or keyboard focus, its shades change only with the theme and the look (0092/FR-001), and a lamp changes only between lit and unlit, only when the look changes (0092/FR-001), and the notes on a cork board change only when the tasks of its team or the size of the board change, without motion (0115/FR-008); SHALL draw no frame because of a prop while nothing else changes (FR-007), except to show a change of those notes; and IF a prop cannot be made, THEN THE SYSTEM SHALL leave that prop out and leave the rest of the scene unchanged. (modified by 0064; modified by 0092: "change with the time" is removed from the list of what a prop does not change with, and the shades and the lamps follow the look of the phase) (modified by 0114) (modified by 0115)
- **0114/FR-004** (US2): THE SYSTEM SHALL show under each team floor the caption with, in this order, the floor number, the team, the project label, the number of agents that show on the floor, as today, and, WHILE the floor has a Needs you item, the number of its items, as today and as in the Floors list (0032/FR-004). Under the floor of a team without a project the caption SHALL have no project, and nothing in its place. Under the CEO floor and the No team floor the caption SHALL have the floor's name in place of the team and no project. IF the caption is wider than its floor, THEN THE SYSTEM SHALL cut the team and the project first, each with an ellipsis, SHALL share the free width between them by their lengths, so that the longer name shows more of itself and loses more, and only when no width is left for them SHALL cut the number of agents, SHALL never cut a name of 8 letters or fewer, SHALL keep at least the first 3 letters of each, and SHALL give both in full to assistive technology and in a tooltip. The caption of a team floor SHALL also hold the numbers of 0115/FR-006 for assistive technology only; the caption that the person sees SHALL stay without them. (modified by 0115)
- **0114/FR-007** (US3): WHERE the back wall of the team floors holds a cork board (0115/FR-002), or a window strip that a name board may replace (0064/FR-007), THE SYSTEM SHALL draw the back wall of every team floor of that width higher, by the same height, so that its cork board, its name board, and its window strips hang above every head, sign, and focus mark of the back row. The top of each side wall SHALL rise from its front to the top of the back wall at the corner, so that wall meets wall. The lead room with its own window and every place inside the room SHALL stay as they are. WHILE the back wall is higher, the floor sign SHALL end at the lead room and cover no window strip. (modified by 0115)
- **0114/SC-007:** With 1 to 14 agents in a team, at every width where the back wall has room for a cork board and a name board (0115/FR-002), the name board shows on 14 of 14 floors with 0 heads, signs, or focus marks over it, and the desks and the furniture stand where they stood in the room (difference 0 px). (modified by 0115)

Words around these entries that follow them when this change ships: in 0064, the Wall board row of the User experience and the three Edge cases about the back wall (fewer than 2 window strips, a change of width, and a board over a sign, a mark, or a mascot); in 0114, the Edge case of a floor that is too narrow for a board.

### PRESERVED

- **PB-1:** Every place inside a room, the lead room with its window, the bookshelf, and the room props stay where they are.
- **PB-2:** The name board shows the same names, in the same size, and is painted again for no change of a task (0114/SC-005).
- **PB-3:** The CEO floor and the No team floor look as before.
- **PB-4:** The building asks the server for nothing new. It uses the cards that the window holds for the Tasks view.

## User experience

- **Wide (1440 px window):** name board left, cork board right, both above the heads. The higher wall of 0114 gets about 7 CSS px higher again, so that the focus mark of a desk stays below the cork board. A third window strip gives way to the cork board; in very wide windows the strips move closer together.
- **Narrow (1080 px window):** the cork board hangs in the place of the window beside the lead room, which a head covers today. The wall is higher there, so each team floor gets about 50 CSS px taller.
- **Between (about 1190 to 1260 px, with the agent region open as at the start):** the wall has room for one board only. The cork board shows, and the caption under the floor holds the names.
- **Very narrow (a free wall of less than 90 CSS px):** no cork board and no tooltip. A screen reader still gets the numbers from the caption; the eye finds the tasks of the team in the Tasks view only.
- **States:** before the cards are read, and when they cannot be read: a cork board without notes, and no numbers. No task: a cork board without notes, and "Tasks: 0 to do, 0 doing, 0 blocked, 0 done".
- **Keyboard:** nothing new to reach; "Tasks" in the navigation opens the same view.
- **Colors:** the same cork and paper in the light and the dark theme; at night the board gets darker with the room (0092). A forced-colors mode changes no color of the board.

## Success criteria

- **SC-001:** With teams of 0, 4, 12, and 40 tasks, at window widths 1080, 1440, and 2400 px, in both themes, each cork board shows the notes of FR-001 and FR-003 (24 of 24 boards). In an office that also has a card of a temp, a card without an assignee, and a team with more done tasks than its grid holds, the numbers of each caption are the numbers of cards of the team, the done ones all counted.
- **SC-002:** With 1 to 14 agents in a team, at every width where the board shows, 0 heads, signs, and focus marks stand over it. On both sides of each limit of FR-002 the wall holds the boards that FR-002 names.
- **SC-003:** With 40 tasks on a board, a change of one card moves 0 of the other loose notes, except one that moves up into the grid, and two windows of the same width show the same picture. The loose notes of a column reach into each quarter of the column, with 10 loose notes and with 200 tasks. With 1 loose note in a column, 100 percent of the notes show at least in part; with 5, all notes show at least in part in 98 of 100 columns or more, in a window 1080 px wide or wider.
- **SC-004:** On the reference computer (0051/A8), with 200 cards on 10 cork boards, 10 to do and 10 doing on each: 95 percent of the scroll frames take 17 ms or less, the median frame is at most 10 percent above that of the build before this change with the same office, and a scroll paints 0 boards again. A still office draws at most 12 frames a second, and 0 with "reduce motion" on (0051/SC-009). A change of one card paints only the boards that it touches: 1, or 2 when the card moves to another team. One board with 200 notes shows them all.
- **SC-005:** An accessibility check finds the four numbers once on each team floor, and no cork board, and the number of tab stops is as before.

## Edge cases

- A card whose assignee is a temp, the CEO, or an agent without a team: on no cork board.
- A card of another project than that of the team: on the board of the team of its assignee, because the board shows the work of the team.
- An agent moves to another team: its cards move with it.
- An archived or deleted agent: its cards have no assignee on a team, so they hang nowhere.
- Exactly as many notes as the grid has places: the grid. One more: only that one is loose.
- 200 cards in one column, the most the office keeps (0027): all notes hang inside the column; the loose ones cover many others.
- The width of the window changes: the grid can get more or fewer places, so a note can become loose or move into the grid.
- The card list comes again after a lost connection: the board shows the last known notes until then.

## Assumptions

- **A1:** The Tasks view has no filter for a team, so a press shows it as it is. Setting the project choice would change the other views too, and a team can have cards of more than one project; so the choice changes only when it would hide every task of the team (FR-007).
- **A2:** "The last ones of the Done column" are the newest, because a card that enters a column takes its last place (0027/A4). A rule with days would need a clock and could still crowd the board.
- **A3:** The notes are about 11 by 10 CSS px, so words on them would not be readable.

## Out of scope

- A filter for a team in the Tasks view.
- The titles of the tasks on the notes, and a press on one note.
- A cork board for the CEO, the No team floor, and the cards without an assignee.
- An animation when a note comes or goes.
