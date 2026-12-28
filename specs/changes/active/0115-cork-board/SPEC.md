---
status: draft
shape: full
capability: office-scene
---

# 0115: A cork board shows the tasks of a team

## Intent

The Office view shows who works, but not how much work a team has. The person has to open the Tasks view and read the assignee of each card. This change hangs a cork board on the back wall of each team floor. Each task of the team is a colored paper note on it, in columns as in the Tasks view, and a team with many tasks has a crowded board.

## Terms

| Term       | Meaning                                                                                          |
| ---------- | ------------------------------------------------------------------------------------------------ |
| Cork board | The board on the back wall of a team floor that holds one paper note for each task of the team.  |
| Team task  | A card of the Tasks view whose assignee is the lead or a member of the team.                     |
| Note       | One small paper on a cork board. It has a color, two lines that stand for writing, and no words. |
| Grid       | The places for notes in one column, beside and under each other, with no note over another.      |
| Crowded    | A column with more notes than its grid has places.                                               |
| Loose note | A note of a crowded column beyond the places of the grid.                                        |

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
- **FR-002** (US1): THE SYSTEM SHALL hang one cork board at the right end of the back wall of each team floor, above every head, sign, and focus mark of the back row, with the same size on every team floor of one width, also WHILE the team has no task. WHERE the wall has room for both, the name board of 0114/FR-005 SHALL hang to its left with its size of today; WHERE it has room for only one of them, the cork board SHALL hang alone, and the caption holds the names (0114/FR-004). WHERE the wall is too short for a cork board, THE SYSTEM SHALL show none. The CEO floor and the No team floor SHALL have none.
- **FR-003** (US1): THE SYSTEM SHALL show of the done tasks only the last ones of the Done column that fit into its grid, so that old done tasks fill no board. The numbers of FR-006 count all of them.
- **FR-004** (US1): THE SYSTEM SHALL place the first notes of each column, in the order of the column in the Tasks view, in its grid, each with a turn of at most 4 degrees. WHILE a column is crowded, THE SYSTEM SHALL keep its grid full and in order, and SHALL pin only the loose notes at places that look random, inside the column, over and between the notes of the grid, each with a turn of at most 16 degrees. The turn of every note, and the place of a loose note, SHALL come from the id of its card alone, so that they are the same in every window and after every start. WHEN a card leaves the grid, the next ones SHALL move up into it. One loose note SHALL hide no other note completely.
- **FR-005** (US1): THE SYSTEM SHALL give the notes of each column their own color: yellow for To do, blue for Doing, red for Blocked, and green for Done, the same in both themes. The column a note hangs in SHALL say the same as its color.
- **FR-006** (US3): THE SYSTEM SHALL say the number of team tasks in each column to assistive technology with the caption of each team floor, also WHERE the floor has no cork board, and SHALL show the same text in the tooltip of the cork board. A change of these numbers SHALL be said in no live region.
- **FR-007** (US2): WHEN the person presses a cork board, THE SYSTEM SHALL show the Tasks view as it was last seen, with its project choice as it is; IF the chosen project holds none of the tasks of that team WHILE the team has some, THEN THE SYSTEM SHALL change the choice to All projects, so that the person sees the tasks on the board. The cork board SHALL be no tab stop, so that the building stays one (0005/FR-008). "Tasks" in the navigation opens the same view with the keyboard.
- **FR-008** (US1): WHEN a card is made, moved, given to another agent, or deleted, or an agent moves to another team, THE SYSTEM SHALL show it on the cork boards with the next picture, without motion.

### MODIFIED

- **0114/FR-007:** the back wall is also higher WHERE it holds a cork board, so in narrow windows too.
- **0064/FR-007:** on a team floor the window strips and the name board stand between the start of the wall pieces and the cork board; a strip that has no room beside the cork board is left out.
- **0064/A10:** a note shows no readable word; its lines are marks.

### PRESERVED

- **PB-1:** Every place inside a room, the lead room with its window, the bookshelf, and the room props stay where they are (0064/PB-2, 0114/FR-007).
- **PB-2:** The name board shows the same names, in the same size, and is painted again for no change of a task (0114/SC-005).
- **PB-3:** The CEO floor and the No team floor look as before.
- **PB-4:** The building asks the server for nothing new. It uses the cards that the window holds for the Tasks view.

## User experience

- **Wide (1440 px window):** name board left, cork board right, both above the heads. The higher wall of 0114 gets about 7 CSS px higher again, so that the focus mark of a desk stays below the cork board. A third window strip gives way to the cork board; in very wide windows the strips move closer together.
- **Narrow (1080 px window):** the cork board hangs in the place of the window beside the lead room, which a head covers today. The wall is higher there, so each team floor gets about 50 CSS px taller.
- **Between (about 1190 to 1260 px):** the wall has room for one board only. The cork board shows, and the caption under the floor holds the names.
- **Very narrow:** no cork board when the wall has less than about 90 CSS px for it. The caption still says the numbers.
- **States:** before the cards are read, and when they cannot be read: a cork board without notes, and no numbers. No task: a cork board without notes, and "Tasks: 0 to do, 0 doing, 0 blocked, 0 done".
- **Keyboard:** nothing new to reach; "Tasks" in the navigation opens the same view.
- **Colors:** the same cork and paper in the light and the dark theme; at night the board gets darker with the room (0092).

## Success criteria

- **SC-001:** With teams of 0, 4, 12, and 40 tasks, at window widths 1080, 1440, and 2400 px, in both themes, each cork board shows the notes of FR-001 and FR-003 (24 of 24 boards).
- **SC-002:** With 1 to 14 agents in a team, at every width where the board shows, 0 heads, signs, and focus marks stand over it.
- **SC-003:** With 40 tasks on a board, a change of one card moves 0 of the other loose notes, except one that moves up into the grid, and two windows show the same picture. With 1 loose note in a column, 100 percent of the notes show at least in part; with 5, all notes show at least in part in 98 of 100 columns or more, in a window 1080 px wide or wider.
- **SC-004:** With 10 cork boards of 40 notes, 0114/SC-005 holds: 95 percent of the scroll frames take 17 ms or less, a still office draws at most 12 frames a second, and the median frame is at most 10 percent above the value without cork boards. A scroll paints 0 boards again.
- **SC-005:** An accessibility check finds the four numbers on each team floor, and the number of tab stops is as before.

## Edge cases

- A card whose assignee is a temp, the CEO, or an agent without a team: on no cork board.
- A card of another project than that of the team: on the board of the team of its assignee, because the board shows the work of the team.
- An agent moves to another team: its cards move with it.
- An archived or deleted agent: its cards have no assignee on a team, so they hang nowhere.
- Exactly as many notes as the grid has places: the grid. One more: only that one is loose.
- 200 cards in one column, the most the office keeps: all notes hang inside the column; the loose ones cover many others.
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
